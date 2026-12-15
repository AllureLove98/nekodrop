// SPDX-License-Identifier: GPL-2.0-only
use serde_json::Value;
use std::{collections::HashMap, time::Instant};

pub fn enabled() -> bool {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn SystemParametersInfoW(action: u32, param: u32, out: *mut i32, flags: u32) -> i32;
        }
        let mut yes = 1;
        // SPI_GETCLIENTAREAANIMATION reads a BOOL, no system setting is changed.
        unsafe {
            SystemParametersInfoW(0x1042, 0, &mut yes, 0);
        }
        yes != 0
    }
    #[cfg(not(windows))]
    {
        true
    }
}
pub fn ease(u: f32) -> f32 {
    1. - (1. - u.clamp(0., 1.)).powi(4)
}
pub fn breathe(t: f32) -> f32 {
    1.02 - 0.08 * (std::f32::consts::TAU * t / 2.4).cos()
}
#[derive(Clone)]
struct Track {
    since: Instant,
    from: f32,
    to: f32,
}
impl Track {
    fn at(&self, now: Instant) -> f32 {
        self.from
            + (self.to - self.from) * ease(now.duration_since(self.since).as_secs_f32() / 0.25)
    }
    fn aim(&mut self, to: f32, now: Instant) {
        if self.to != to {
            self.from = if to < self.to { to } else { self.at(now) };
            self.to = to;
            self.since = now
        }
    }
}
#[derive(Clone)]
pub struct Peer {
    pub completed: Instant,
    done: bool,
    position_start: Instant,
    from: (f32, f32),
    to: (f32, f32),
    pub born: Instant,
    pub offer: Instant,
    id: String,
    rx: Track,
    tx: Track,
}
pub fn pop(t: f32) -> f32 {
    if t < 0.16 {
        ease(t / 0.16)
    } else {
        1. - ease((t - 0.16) / 0.26)
    }
}
impl Peer {
    pub fn position(&self, r: f32, still: bool) -> (f32, f32) {
        let p = if still {
            1.
        } else {
            ease(self.position_start.elapsed().as_secs_f32() / 0.42)
        };
        (
            r * (self.from.0 + (self.to.0 - self.from.0) * p),
            r * (self.from.1 + (self.to.1 - self.from.1) * p),
        )
    }

    pub fn value(&self, rx: bool, still: bool) -> f32 {
        let track = if rx { &self.rx } else { &self.tx };
        if still {
            track.to
        } else {
            track.at(Instant::now())
        }
    }
}
pub type Tracks = HashMap<String, Peer>;
pub fn sync(tracks: &mut Tracks, devices: &[Value]) {
    let now = Instant::now();
    tracks.retain(|id, _| devices.iter().any(|v| v["id"] == id.as_str()));
    for (i, v) in devices.iter().enumerate() {
        let target = crate::radar::node(i, devices.len(), 1.);
        let new = || Track {
            since: now,
            from: 0.,
            to: 0.,
        };
        let p = tracks
            .entry(v["id"].as_str().unwrap_or("").into())
            .or_insert_with(|| Peer {
                born: now,
                completed: now,
                done: false,
                position_start: now,
                from: target,
                to: target,
                offer: now,
                id: String::new(),
                rx: new(),
                tx: new(),
            });
        if target != p.to {
            p.from = p.position(1., false);
            p.to = target;
            p.position_start = now
        }
        let done = v["state"] == "sent";
        if done && !p.done {
            p.completed = now
        }
        p.done = done;
        let req = v["ask"]["id"].as_str().unwrap_or("");
        if p.id != req {
            p.offer = now;
            p.id = req.into();
            p.rx = new()
        }
        let progress = |v: &Value| v.as_f64().unwrap_or(0.).clamp(0., 1.) as f32;
        p.rx.aim(progress(&v["ask"]["progress"]), now);
        p.tx.aim(progress(&v["progress"]), now);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn monotone_retarget() {
        let t = Instant::now();
        let mut a = Track {
            since: t,
            from: 0.,
            to: 0.4,
        };
        let next = t + std::time::Duration::from_millis(80);
        let before = a.at(next);
        a.aim(0.9, next);
        assert_eq!(before, a.at(next));
        assert!(before > 0.12 && before < 0.4);
        for n in 1..500 {
            let v = a.at(next + std::time::Duration::from_millis(n));
            assert!(v >= before && v <= 0.9);
        }
        a.aim(0., next);
        assert_eq!(a.at(next), 0.);
    }
}
