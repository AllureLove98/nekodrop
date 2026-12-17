// SPDX-License-Identifier: GPL-2.0-only
// Protocol parsing and brand recognition derived from ZenShare / CatShare (MIT):
// Copyright 2025 Midori Kochiya
// Copyright 2026 HumanMus1c

//! Deterministic offline self-test for `nekodrop-mtav1`.

use crate::protocol::{
    brand_name, is_v2_adv_service_data, MtaV1Accumulator, RawBleFrame, ADV_SERVICE_UUID,
    SCAN_RESPONSE_LEN,
};
use crate::Result;
use std::time::{Duration, Instant};

pub fn run() -> Result<()> {
    let mut acc = MtaV1Accumulator::new();
    let t0 = Instant::now();

    let mut sr = vec![0u8; SCAN_RESPONSE_LEN];
    sr[8..10].copy_from_slice(&0x80F1u16.to_be_bytes());
    let name = b"vivo X200";
    sr[10..10 + name.len()].copy_from_slice(name);
    sr[SCAN_RESPONSE_LEN - 1] = 0x01;

    let prefix = [0x01, 0x02, 0x03, 0x04, 0x05, 0x06];
    if acc
        .ingest(
            &RawBleFrame {
                ble_address: 0x1020_3040_5060,
                rssi: -60,
                local_name: None,
                service_uuids: &[ADV_SERVICE_UUID],
                service_data_16: &[(0x0116, &prefix)],
            },
            t0,
        )
        .is_some()
    {
        return Err("expected partial adv without scan response to wait".into());
    }

    let s = acc
        .ingest(
            &RawBleFrame {
                ble_address: 0x1020_3040_5060,
                rssi: -58,
                local_name: None,
                service_uuids: &[],
                service_data_16: &[(0xFFFF, &sr)],
            },
            t0 + Duration::from_millis(10),
        )
        .ok_or("expected merged vivo MTA v1 sighting")?;

    if s.peer_id != "mtav1:80f1" || s.name != "vivo X200" || s.brand != "vivo" || !s.supports_5ghz {
        return Err(format!("unexpected sighting: {s:?}").into());
    }
    if brand_name(81) != "Honor" || brand_name(50) != "Meizu" {
        return Err("brand mapping mismatch".into());
    }
    if !is_v2_adv_service_data(&[(0x3333, b"v2")]) || is_v2_adv_service_data(&[(0x0116, &prefix)]) {
        return Err("v2 service data check failed".into());
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn offline_selftest_passes() {
    run().unwrap();
}
