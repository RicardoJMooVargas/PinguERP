pub const SCALE: i64 = 10_000;
pub const BPS_SCALE: i64 = 10_000;

/// Half-up rounding away from zero for integer division.
pub fn round_div(n: i128, d: i128) -> i64 {
    if d == 0 {
        return 0;
    }
    let neg = (n < 0) ^ (d < 0);
    let num = n.abs();
    let den = d.abs();
    let q = (num + den / 2) / den;
    if neg {
        (-q) as i64
    } else {
        q as i64
    }
}

pub fn mul_scaled(a: i64, b: i64) -> i64 {
    round_div((a as i128) * (b as i128), SCALE as i128)
}

pub fn div_scaled(a: i64, b: i64) -> i64 {
    if b == 0 {
        return 0;
    }
    round_div((a as i128) * (SCALE as i128), b as i128)
}

pub fn apply_bps(x: i64, bps: i64) -> i64 {
    round_div((x as i128) * (bps as i128), BPS_SCALE as i128)
}

pub fn proportional(part: i64, whole: i64, new_whole: i64) -> i64 {
    if whole == 0 {
        return 0;
    }
    round_div((part as i128) * (new_whole as i128), whole as i128)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_div_half_up_away_from_zero() {
        assert_eq!(round_div(5, 2), 3);
        assert_eq!(round_div(-5, 2), -3);
        assert_eq!(round_div(5, -2), -3);
        assert_eq!(round_div(-5, -2), 3);
        assert_eq!(round_div(3, 2), 2);
        assert_eq!(round_div(1, 2), 1);
        assert_eq!(round_div(-1, 2), -1);
        assert_eq!(round_div(1, 3), 0);
        assert_eq!(round_div(10, 0), 0);
    }

    #[test]
    fn scaled_math_operations() {
        // 2.5 * 3.0 = 7.5
        assert_eq!(mul_scaled(25_000, 30_000), 75_000);
        // 10.0 / 4.0 = 2.5
        assert_eq!(div_scaled(100_000, 40_000), 25_000);
        assert_eq!(div_scaled(100_000, 0), 0);
        // 16% of 100.00 = 16.00
        assert_eq!(apply_bps(1_000_000, 1600), 160_000);
        // proportional
        assert_eq!(proportional(250_000, 1_000_000, 2_000_000), 500_000);
        assert_eq!(proportional(250_000, 0, 2_000_000), 0);
    }
}
