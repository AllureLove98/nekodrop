// SPDX-License-Identifier: GPL-2.0-only
// Protocol parsing and brand recognition derived from ZenShare / CatShare (MIT):
// Copyright 2025 Midori Kochiya
// Copyright 2026 HumanMus1c

//! Windows WinRT BLE Active Scan worker for MTA v1 discovery and v2 deduplication.

use crate::protocol::{
    is_v2_adv_service_data, parse_service_data_16, MtaV1Accumulator, MtaV1Sighting, RawBleFrame,
    UUID_SVC_9999_U128,
};
use crate::Result;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead};
use std::sync::mpsc::{self, SyncSender};
use std::thread;
use std::time::{Duration, Instant};
use uuid::Uuid;
use windows::core::GUID;
use windows::Devices::Bluetooth::Advertisement::{
    BluetoothLEAdvertisementReceivedEventArgs, BluetoothLEAdvertisementWatcher,
    BluetoothLEScanningMode,
};
use windows::Devices::Bluetooth::GenericAttributeProfile::GattCommunicationStatus;
use windows::Devices::Bluetooth::{BluetoothCacheMode, BluetoothLEDevice};
use windows::Foundation::TypedEventHandler;
use windows::Storage::Streams::{DataReader, IBuffer};
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

const MIN_RSSI: i16 = -90;
const PEER_TTL: Duration = Duration::from_secs(15);
const V2_CACHE_TTL: Duration = Duration::from_secs(120);
const V1_CACHE_TTL: Duration = Duration::from_secs(60);
const PROBE_TIMEOUT: Duration = Duration::from_secs(4);
const MAX_CONCURRENT_PROBES: usize = 2;

enum Input {
    Command(Value),
    Adv {
        ble_address: u64,
        rssi: i16,
        local_name: Option<String>,
        service_uuids: Vec<Uuid>,
        service_data_16_raw: Vec<Vec<u8>>,
    },
    Probed {
        ble_address: u64,
        is_v2: bool,
        sighting: MtaV1Sighting,
    },
    Quit,
}

fn read_buffer_bytes(buf: &IBuffer) -> windows::core::Result<Vec<u8>> {
    let len = buf.Length()? as usize;
    if len == 0 {
        return Ok(Vec::new());
    }
    let mut out = vec![0u8; len];
    DataReader::FromBuffer(buf)?.ReadBytes(&mut out)?;
    Ok(out)
}

fn start_watcher(tx: SyncSender<Input>) -> windows::core::Result<BluetoothLEAdvertisementWatcher> {
    let watcher = BluetoothLEAdvertisementWatcher::new()?;
    watcher.SetScanningMode(BluetoothLEScanningMode::Active)?;
    let _ = watcher.SetAllowExtendedAdvertisements(true);
    watcher.Received(&TypedEventHandler::<
        BluetoothLEAdvertisementWatcher,
        BluetoothLEAdvertisementReceivedEventArgs,
    >::new(move |_, args| {
        let Some(e) = args else {
            return Ok(());
        };
        let rssi = e.RawSignalStrengthInDBm().unwrap_or(-127);
        if rssi < MIN_RSSI {
            return Ok(());
        }
        let ble_address = e.BluetoothAddress()?;
        let adv = e.Advertisement()?;
        let local_name = adv
            .LocalName()
            .ok()
            .map(|s| s.to_string_lossy())
            .filter(|s| !s.trim().is_empty());

        let mut service_uuids = Vec::new();
        if let Ok(uuids) = adv.ServiceUuids() {
            for g in uuids {
                service_uuids.push(Uuid::from_u128(g.to_u128()));
            }
        }

        let mut service_data_16_raw = Vec::new();
        if let Ok(sections) = adv.GetSectionsByType(0x16) {
            for sec in sections {
                if let Ok(buf) = sec.Data() {
                    if let Ok(bytes) = read_buffer_bytes(&buf) {
                        if bytes.len() >= 2 {
                            service_data_16_raw.push(bytes);
                        }
                    }
                }
            }
        }

        if !service_uuids.is_empty() || !service_data_16_raw.is_empty() {
            let _ = tx.try_send(Input::Adv {
                ble_address,
                rssi,
                local_name,
                service_uuids,
                service_data_16_raw,
            });
        }
        Ok(())
    }))?;
    watcher.Start()?;
    Ok(watcher)
}

/// Checks whether `ble_address` exposes GATT service `0x9999` (MTA v2).
/// Times out cleanly so unresponsive devices (e.g. #316) still surface as MTA v1.
fn probe_has_v2_gatt(ble_address: u64) -> bool {
    let (done_tx, done_rx) = mpsc::sync_channel(1);
    thread::spawn(move || {
        if unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_err() {
            let _ = done_tx.send(false);
            return;
        }
        let found = (|| -> windows::core::Result<bool> {
            let dev = BluetoothLEDevice::FromBluetoothAddressAsync(ble_address)?.get()?;
            let res = dev
                .GetGattServicesForUuidWithCacheModeAsync(
                    GUID::from_u128(UUID_SVC_9999_U128),
                    BluetoothCacheMode::Uncached,
                )?
                .get()?;
            if res.Status()? == GattCommunicationStatus::Success {
                return Ok(res.Services()?.Size()? > 0);
            }
            Ok(false)
        })()
        .unwrap_or(false);
        let _ = done_tx.send(found);
    });
    done_rx.recv_timeout(PROBE_TIMEOUT).unwrap_or(false)
}

fn emit_peer(peers: &mut HashMap<String, Instant>, sighting: &MtaV1Sighting) {
    let is_new = peers
        .insert(sighting.peer_id.clone(), sighting.seen_at)
        .is_none();
    if is_new {
        println!(
            "{}",
            json!({
                "event": "peer",
                "id": sighting.peer_id,
                "name": sighting.name,
                "model": sighting.model,
                "unsupported": true
            })
        );
    }
}

pub fn run_with_args(args: &[String]) -> Result<()> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    let _opts = nekodrop_plugin_sdk::PluginLaunchOptions::parse(args);

    let (tx, rx) = mpsc::sync_channel(512);
    let input = tx.clone();
    thread::spawn(move || {
        for line in io::stdin()
            .lock()
            .lines()
            .map_while(std::result::Result::ok)
        {
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                if input.send(Input::Command(v)).is_err() {
                    return;
                }
            }
        }
        let _ = input.send(Input::Quit);
    });

    let mut watcher: Option<BluetoothLEAdvertisementWatcher> = None;
    let mut acc = MtaV1Accumulator::new();
    let mut peers = HashMap::<String, Instant>::new();
    let mut v2_addrs = HashMap::<u64, Instant>::new();
    let mut v1_verified = HashMap::<u64, Instant>::new();
    let mut probing = HashSet::<u64>::new();
    let (mut looking, mut paused) = (false, false);
    let mut retry = Instant::now();

    loop {
        let now = Instant::now();
        if (!looking || paused) && watcher.is_some() {
            let _ = watcher.take().unwrap().Stop();
            acc.clear();
            for (id, _) in peers.drain() {
                println!("{}", json!({"event":"peer_gone","id":id}));
            }
        }

        if looking && !paused && watcher.is_none() && now >= retry {
            match start_watcher(tx.clone()) {
                Ok(w) => watcher = Some(w),
                Err(e) => {
                    eprintln!("MTA v1 scan: {e}");
                    retry = now + Duration::from_secs(4);
                }
            }
        }

        v2_addrs.retain(|_, at| now.saturating_duration_since(*at) <= V2_CACHE_TTL);
        v1_verified.retain(|_, at| now.saturating_duration_since(*at) <= V1_CACHE_TTL);
        peers.retain(|id, at| {
            let keep = now.saturating_duration_since(*at) <= PEER_TTL;
            if !keep {
                println!("{}", json!({"event":"peer_gone","id":id}));
            }
            keep
        });

        match rx.recv_timeout(Duration::from_secs(1)) {
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) | Ok(Input::Quit) => break,
            Ok(Input::Adv {
                ble_address,
                rssi,
                local_name,
                service_uuids,
                service_data_16_raw,
            }) if watcher.is_some() => {
                let parsed_sd: Vec<(u16, &[u8])> = service_data_16_raw
                    .iter()
                    .filter_map(|s| parse_service_data_16(s))
                    .collect();

                if is_v2_adv_service_data(&parsed_sd) {
                    v2_addrs.insert(ble_address, now);
                    v1_verified.remove(&ble_address);
                    continue;
                }

                let frame = RawBleFrame {
                    ble_address,
                    rssi,
                    local_name: local_name.as_deref(),
                    service_uuids: &service_uuids,
                    service_data_16: &parsed_sd,
                };
                let Some(sighting) = acc.ingest(&frame, now) else {
                    continue;
                };

                if v2_addrs.contains_key(&ble_address) {
                    continue;
                }

                if v1_verified.contains_key(&ble_address) {
                    emit_peer(&mut peers, &sighting);
                    continue;
                }

                if probing.contains(&ble_address) || probing.len() >= MAX_CONCURRENT_PROBES {
                    continue;
                }
                probing.insert(ble_address);
                let tx_probe = tx.clone();
                thread::spawn(move || {
                    let is_v2 = probe_has_v2_gatt(ble_address);
                    let _ = tx_probe.send(Input::Probed {
                        ble_address,
                        is_v2,
                        sighting,
                    });
                });
            }
            Ok(Input::Probed {
                ble_address,
                is_v2,
                mut sighting,
            }) => {
                probing.remove(&ble_address);
                let at = Instant::now();
                sighting.seen_at = at;
                if is_v2 {
                    eprintln!(
                        "mtav1: {} exposes GATT 0x9999 (MTA v2), skipping duplicate v1 peer",
                        sighting.peer_id
                    );
                    v2_addrs.insert(ble_address, at);
                    v1_verified.remove(&ble_address);
                } else {
                    v1_verified.insert(ble_address, at);
                    if watcher.is_some() {
                        emit_peer(&mut peers, &sighting);
                    }
                }
            }
            Ok(Input::Command(v)) => {
                let id = v["id"].as_str().unwrap_or_default().to_owned();
                match v["do"].as_str().unwrap_or_default() {
                    "look" => looking = v["on"] == true,
                    "radio_yield" => paused = v["on"] == true,
                    "send" => {
                        println!(
                            "{}",
                            json!({
                                "event": "send",
                                "id": id,
                                "state": "failed",
                                "reason": "mta_v1_receive_only"
                            })
                        );
                    }
                    "config" | "service_state" => {}
                    "quit" => break,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    if let Some(w) = watcher {
        let _ = w.Stop();
    }
    Ok(())
}
