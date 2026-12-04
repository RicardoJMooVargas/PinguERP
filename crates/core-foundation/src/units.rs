use thiserror::Error;

use crate::math::{round_div, SCALE};

#[derive(Debug, Error)]
pub enum UnitError {
    #[error("Incompatible unit dimensions: {0} vs {1}")]
    IncompatibleDimensions(String, String),
    #[error("Invalid pack quantity or unit factor")]
    InvalidFactor,
}

pub fn unit_cost_for_usage(
    purchase_cost: i64,
    pack_qty: i64,
    purchase_factor: i64,
    usage_factor: i64,
) -> Result<i64, UnitError> {
    if pack_qty <= 0 || purchase_factor <= 0 || usage_factor <= 0 {
        return Err(UnitError::InvalidFactor);
    }
    let numerator = (purchase_cost as i128) * (usage_factor as i128) * (SCALE as i128);
    let denominator = (pack_qty as i128) * (purchase_factor as i128);
    Ok(round_div(numerator, denominator))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filament_kg_to_gram_cost() {
        // 1 kg (10_000 pack_qty, kg factor = 10_000_000) costs $299.00 (2_990_000)
        // Usage in g (factor = 10_000) => $0.2990 / g => 2990
        let res = unit_cost_for_usage(2_990_000, 10_000, 10_000_000, 10_000).unwrap();
        assert_eq!(res, 2990);
    }
}
