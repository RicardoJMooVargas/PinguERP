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

    /// Advances the local HLC state past a remote HLC timestamp (`<ms>-<counter>-<device_id>`)
    /// so subsequent local events preserve causal ordering.
    pub fn observe(remote_hlc: &str) {
        let mut parts = remote_hlc.splitn(3, '-');
        let Some(ms_str) = parts.next() else {
            return;
        };
        let Some(cnt_str) = parts.next() else {
            return;
        };
        let Ok(remote_ms) = ms_str.parse::<i64>() else {
            return;
        };
        let Ok(remote_cnt) = cnt_str.parse::<u32>() else {
            return;
        };

        let mut guard = HLC_STATE.lock().unwrap_or_else(|e| e.into_inner());
        if remote_ms > guard.0 {
            guard.0 = remote_ms;
            guard.1 = remote_cnt;
        } else if remote_ms == guard.0 && remote_cnt > guard.1 {
            guard.1 = remote_cnt;
        }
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

    #[test]
    fn hlc_observe_advances_past_remote() {
        let far_future = "9999999999999-0042-remote";
        Hlc::observe(far_future);
        let local = Hlc::next("D01");
        assert!(
            local.as_str() > far_future,
            "expected {local} > {far_future}"
        );
    }
}
