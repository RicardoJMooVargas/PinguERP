use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

static HLC_STATE: Mutex<(i64, u32)> = Mutex::new((0, 0));

pub struct Hlc;

impl Hlc {
    pub fn next(device_id: &str) -> String {
        let mut guard = HLC_STATE.lock().unwrap_or_else(|e| e.into_inner());
        let now = now_ms();
        if now > guard.0 {
            guard.0 = now;
            guard.1 = 0;
        } else {
            guard.1 = guard.1.saturating_add(1);
            if guard.1 > 9999 {
                guard.0 += 1;
                guard.1 = 0;
            }
        }
        format!("{:013}-{:04}-{}", guard.0, guard.1, device_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hlc_is_monotonic() {
        let a = Hlc::next("D01");
        let b = Hlc::next("D01");
        assert!(b > a, "expected {b} > {a}");
    }
}
