use serde::{Deserialize, Serialize};

use crate::math::round_div;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundingMode {
    None,
    Nearest,
    Ceil,
    Floor,
}

impl RoundingMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            RoundingMode::None => "none",
            RoundingMode::Nearest => "nearest",
            RoundingMode::Ceil => "ceil",
            RoundingMode::Floor => "floor",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "nearest" => RoundingMode::Nearest,
            "ceil" => RoundingMode::Ceil,
            "floor" => RoundingMode::Floor,
            _ => RoundingMode::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundingTarget {
    WithTax,
    WithoutTax,
    UnitWithTax,
    UnitWithoutTax,
}

impl RoundingTarget {
    pub fn as_str(&self) -> &'static str {
        match self {
            RoundingTarget::WithTax => "with_tax",
            RoundingTarget::WithoutTax => "without_tax",
            RoundingTarget::UnitWithTax => "unit_with_tax",
            RoundingTarget::UnitWithoutTax => "unit_without_tax",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "without_tax" => RoundingTarget::WithoutTax,
            "unit_with_tax" => RoundingTarget::UnitWithTax,
            "unit_without_tax" => RoundingTarget::UnitWithoutTax,
            _ => RoundingTarget::WithTax,
        }
    }
}

pub fn round_to_step(v: i64, step: i64, mode: RoundingMode) -> i64 {
    if mode == RoundingMode::None || step <= 0 {
        return v;
    }
    match mode {
        RoundingMode::None => v,
        RoundingMode::Nearest => {
            let mult = round_div(v as i128, step as i128);
            ((mult as i128) * (step as i128)) as i64
        }
        RoundingMode::Ceil => {
            let rem = (v as i128).rem_euclid(step as i128);
            if rem == 0 {
                v
            } else {
                ((v as i128) + ((step as i128) - rem)) as i64
            }
        }
        RoundingMode::Floor => {
            let rem = (v as i128).rem_euclid(step as i128);
            ((v as i128) - rem) as i64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_modes_positive_and_negative() {
        assert_eq!(round_to_step(1_820_871, 50_000, RoundingMode::Ceil), 1_850_000);
        assert_eq!(round_to_step(1_820_871, 50_000, RoundingMode::Floor), 1_800_000);
        assert_eq!(round_to_step(1_820_871, 50_000, RoundingMode::Nearest), 1_800_000);
        assert_eq!(round_to_step(1_825_000, 50_000, RoundingMode::Nearest), 1_850_000);
        assert_eq!(round_to_step(1_850_000, 50_000, RoundingMode::Ceil), 1_850_000);
        assert_eq!(round_to_step(1_820_871, 50_000, RoundingMode::None), 1_820_871);
        assert_eq!(round_to_step(1_820_871, 0, RoundingMode::Ceil), 1_820_871);

        // Negatives
        assert_eq!(round_to_step(-20_000, 50_000, RoundingMode::Ceil), 0);
        assert_eq!(round_to_step(-20_000, 50_000, RoundingMode::Floor), -50_000);
        assert_eq!(round_to_step(-25_000, 50_000, RoundingMode::Nearest), -50_000);
        assert_eq!(round_to_step(-24_999, 50_000, RoundingMode::Nearest), 0);
    }
}
