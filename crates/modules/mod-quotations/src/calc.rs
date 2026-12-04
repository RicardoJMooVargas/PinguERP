use pingu_foundation::{
    apply_bps, div_scaled, mul_scaled, proportional, round_div, round_to_step, RoundingMode,
    RoundingTarget, SCALE,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalcProductLineInput {
    pub qty_scaled: i64,
    pub unit_cost_snapshot: i64,
    pub tax_rate_bps: i64,
    pub unit_price_without_tax_scaled: i64,
    pub discount_bps: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalcProductLineOutput {
    pub unit_price_with_tax_scaled: i64,
    pub line_subtotal_without_tax_scaled: i64,
    pub line_tax_scaled: i64,
    pub line_total_with_tax_scaled: i64,
    pub line_cost_total_scaled: i64,
    pub line_discount_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalcMaterialLineInput {
    pub qty_used_scaled: i64,
    pub waste_bps: i64,
    pub unit_cost_in_usage_unit_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalcSupplyLineInput {
    pub qty_used_scaled: i64,
    pub unit_cost_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalcLaborLineInput {
    pub billing_mode: String,
    pub duration_minutes: i64,
    pub qty_scaled: i64,
    pub unit_rate_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalcMachineLineInput {
    pub usage_minutes: i64,
    pub power_watts_snapshot: i64,
    pub kwh_cost_snapshot_scaled: i64,
    pub depreciation_per_hour_scaled: i64,
    pub maintenance_per_hour_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalcMachineLineOutput {
    pub energy_cost_scaled: i64,
    pub wear_cost_scaled: i64,
    pub line_cost_total_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalcExternalServiceInput {
    pub qty_scaled: i64,
    pub unit_cost_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalcInput {
    pub quotation_type: String,
    pub batch_qty_scaled: i64,
    pub profit_margin_bps: i64,
    pub tax_rate_bps: i64,
    pub rounding_mode: RoundingMode,
    pub rounding_step_scaled: i64,
    pub rounding_target: RoundingTarget,
    pub product_lines: Vec<CalcProductLineInput>,
    pub materials: Vec<CalcMaterialLineInput>,
    pub supplies: Vec<CalcSupplyLineInput>,
    pub labor_lines: Vec<CalcLaborLineInput>,
    pub machine_lines: Vec<CalcMachineLineInput>,
    pub external_services: Vec<CalcExternalServiceInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalcResult {
    pub product_lines: Vec<CalcProductLineOutput>,
    pub material_line_costs: Vec<i64>,
    pub supply_line_costs: Vec<i64>,
    pub labor_line_totals: Vec<i64>,
    pub machine_lines: Vec<CalcMachineLineOutput>,
    pub external_service_costs: Vec<i64>,

    pub products_subtotal_scaled: i64,
    pub materials_cost_scaled: i64,
    pub supplies_cost_scaled: i64,
    pub labor_cost_scaled: i64,
    pub machine_energy_cost_scaled: i64,
    pub machine_wear_cost_scaled: i64,
    pub external_services_cost_scaled: i64,
    pub direct_cost_total_scaled: i64,

    pub profit_amount_scaled: i64,
    pub effective_margin_bps: i64,
    pub subtotal_before_disc_scaled: i64,
    pub discount_total_scaled: i64,
    pub calculated_total_with_tax_scaled: i64,
    pub rounding_adjustment_scaled: i64,
    pub subtotal_without_tax_scaled: i64,
    pub tax_total_scaled: i64,
    pub total_with_tax_scaled: i64,
    pub unit_cost_scaled: i64,
    pub unit_price_without_tax_scaled: i64,
    pub unit_price_with_tax_scaled: i64,
}

pub fn calculate(input: &CalcInput) -> CalcResult {
    let batch = if input.quotation_type == "production" {
        if input.batch_qty_scaled > 0 {
            input.batch_qty_scaled
        } else {
            SCALE
        }
    } else {
        SCALE
    };

    // 1. Product lines
    let mut product_outputs = Vec::with_capacity(input.product_lines.len());
    let mut products_net_sum: i64 = 0;
    let mut products_tax_sum: i64 = 0;
    let mut products_cost_sum: i64 = 0;
    let mut products_disc_sum: i64 = 0;
    let mut products_gross_sum: i64 = 0;

    for line in &input.product_lines {
        let gross = mul_scaled(line.qty_scaled, line.unit_price_without_tax_scaled);
        let disc = apply_bps(gross, line.discount_bps);
        let sub = gross - disc;
        let tax = apply_bps(sub, line.tax_rate_bps);
        let total = sub + tax;
        let unit_with_tax =
            line.unit_price_without_tax_scaled + apply_bps(line.unit_price_without_tax_scaled, line.tax_rate_bps);
        let line_cost = mul_scaled(line.qty_scaled, line.unit_cost_snapshot);

        products_gross_sum += gross;
        products_disc_sum += disc;
        products_net_sum += sub;
        products_tax_sum += tax;
        products_cost_sum += line_cost;

        product_outputs.push(CalcProductLineOutput {
            unit_price_with_tax_scaled: unit_with_tax,
            line_subtotal_without_tax_scaled: sub,
            line_tax_scaled: tax,
            line_total_with_tax_scaled: total,
            line_cost_total_scaled: line_cost,
            line_discount_scaled: disc,
        });
    }

    // 2. Materials
    let mut material_line_costs = Vec::with_capacity(input.materials.len());
    let mut materials_cost_scaled: i64 = 0;
    for m in &input.materials {
        let num = (m.qty_used_scaled as i128)
            * ((SCALE + m.waste_bps) as i128)
            * (m.unit_cost_in_usage_unit_scaled as i128);
        let line_cost = round_div(num, 100_000_000);
        materials_cost_scaled += line_cost;
        material_line_costs.push(line_cost);
    }

    // 3. Supplies
    let mut supply_line_costs = Vec::with_capacity(input.supplies.len());
    let mut supplies_cost_scaled: i64 = 0;
    for s in &input.supplies {
        let line_cost = mul_scaled(s.qty_used_scaled, s.unit_cost_scaled);
        supplies_cost_scaled += line_cost;
        supply_line_costs.push(line_cost);
    }

    // 4. Labor
    let mut labor_line_totals = Vec::with_capacity(input.labor_lines.len());
    let mut labor_cost_scaled: i64 = 0;
    for l in &input.labor_lines {
        let line_cost = if l.billing_mode == "hourly" {
            round_div((l.duration_minutes as i128) * (l.unit_rate_scaled as i128), 60)
        } else {
            mul_scaled(l.qty_scaled, l.unit_rate_scaled)
        };
        labor_cost_scaled += line_cost;
        labor_line_totals.push(line_cost);
    }

    // 5. Machines
    let mut machine_outputs = Vec::with_capacity(input.machine_lines.len());
    let mut machine_energy_cost_scaled: i64 = 0;
    let mut machine_wear_cost_scaled: i64 = 0;
    for m in &input.machine_lines {
        let energy = round_div(
            (m.power_watts_snapshot as i128)
                * (m.usage_minutes as i128)
                * (m.kwh_cost_snapshot_scaled as i128),
            60_000,
        );
        let wear = round_div(
            (m.usage_minutes as i128)
                * ((m.depreciation_per_hour_scaled + m.maintenance_per_hour_scaled) as i128),
            60,
        );
        let total = energy + wear;
        machine_energy_cost_scaled += energy;
        machine_wear_cost_scaled += wear;
        machine_outputs.push(CalcMachineLineOutput {
            energy_cost_scaled: energy,
            wear_cost_scaled: wear,
            line_cost_total_scaled: total,
        });
    }

    // 6. External services
    let mut external_service_costs = Vec::with_capacity(input.external_services.len());
    let mut external_services_cost_scaled: i64 = 0;
    for e in &input.external_services {
        let line_cost = mul_scaled(e.qty_scaled, e.unit_cost_scaled);
        external_services_cost_scaled += line_cost;
        external_service_costs.push(line_cost);
    }

    // 7. Totals before rounding
    let (
        direct_cost_total_scaled,
        net,
        tax,
        subtotal_before_disc_scaled,
        discount_total_scaled,
        products_subtotal_scaled,
    ) = if input.quotation_type == "product_sale" {
        (
            products_cost_sum,
            products_net_sum,
            products_tax_sum,
            products_gross_sum,
            products_disc_sum,
            products_net_sum,
        )
    } else {
        let direct = materials_cost_scaled
            + supplies_cost_scaled
            + labor_cost_scaled
            + machine_energy_cost_scaled
            + machine_wear_cost_scaled
            + external_services_cost_scaled;
        let profit = apply_bps(direct, input.profit_margin_bps);
        let net_val = direct + profit;
        let tax_val = apply_bps(net_val, input.tax_rate_bps);
        (direct, net_val, tax_val, net_val, 0, 0)
    };

    let calculated_total_with_tax_scaled = net + tax;

    // 8. Rounding
    let (final_net, final_tax, final_total) =
        if input.rounding_mode == RoundingMode::None || input.rounding_step_scaled <= 0 {
            (net, tax, calculated_total_with_tax_scaled)
        } else {
            let effective_target = match (input.quotation_type.as_str(), input.rounding_target) {
                ("production", t) => t,
                (_, RoundingTarget::UnitWithTax) => RoundingTarget::WithTax,
                (_, RoundingTarget::UnitWithoutTax) => RoundingTarget::WithoutTax,
                (_, t) => t,
            };
            match effective_target {
                RoundingTarget::WithTax => {
                    let ft = round_to_step(
                        calculated_total_with_tax_scaled,
                        input.rounding_step_scaled,
                        input.rounding_mode,
                    );
                    let fn_ = proportional(net, calculated_total_with_tax_scaled, ft);
                    (fn_, ft - fn_, ft)
                }
                RoundingTarget::WithoutTax => {
                    let fn_ =
                        round_to_step(net, input.rounding_step_scaled, input.rounding_mode);
                    let f_tax = proportional(tax, net, fn_);
                    (fn_, f_tax, fn_ + f_tax)
                }
                RoundingTarget::UnitWithTax => {
                    let unit = div_scaled(calculated_total_with_tax_scaled, batch);
                    let unit_rounded =
                        round_to_step(unit, input.rounding_step_scaled, input.rounding_mode);
                    let ft = mul_scaled(unit_rounded, batch);
                    let fn_ = proportional(net, calculated_total_with_tax_scaled, ft);
                    (fn_, ft - fn_, ft)
                }
                RoundingTarget::UnitWithoutTax => {
                    let unit = div_scaled(net, batch);
                    let unit_rounded =
                        round_to_step(unit, input.rounding_step_scaled, input.rounding_mode);
                    let fn_ = mul_scaled(unit_rounded, batch);
                    let f_tax = proportional(tax, net, fn_);
                    (fn_, f_tax, fn_ + f_tax)
                }
            }
        };

    let rounding_adjustment_scaled = final_total - calculated_total_with_tax_scaled;
    let profit_amount_scaled = final_net - direct_cost_total_scaled;
    let effective_margin_bps = if direct_cost_total_scaled > 0 {
        round_div(
            (profit_amount_scaled as i128) * 10_000,
            direct_cost_total_scaled as i128,
        )
    } else {
        0
    };

    let unit_cost_scaled = div_scaled(direct_cost_total_scaled, batch);
    let unit_price_without_tax_scaled = div_scaled(final_net, batch);
    let unit_price_with_tax_scaled = div_scaled(final_total, batch);

    CalcResult {
        product_lines: product_outputs,
        material_line_costs,
        supply_line_costs,
        labor_line_totals,
        machine_lines: machine_outputs,
        external_service_costs,
        products_subtotal_scaled,
        materials_cost_scaled,
        supplies_cost_scaled,
        labor_cost_scaled,
        machine_energy_cost_scaled,
        machine_wear_cost_scaled,
        external_services_cost_scaled,
        direct_cost_total_scaled,
        profit_amount_scaled,
        effective_margin_bps,
        subtotal_before_disc_scaled,
        discount_total_scaled,
        calculated_total_with_tax_scaled,
        rounding_adjustment_scaled,
        subtotal_without_tax_scaled: final_net,
        tax_total_scaled: final_tax,
        total_with_tax_scaled: final_total,
        unit_cost_scaled,
        unit_price_without_tax_scaled,
        unit_price_with_tax_scaled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_calc_required_numbers_and_ceil_rounding() {
        let mut input = CalcInput {
            quotation_type: "production".to_string(),
            batch_qty_scaled: 10_000,
            profit_margin_bps: 10_000,
            tax_rate_bps: 1600,
            rounding_mode: RoundingMode::None,
            rounding_step_scaled: 50_000,
            rounding_target: RoundingTarget::WithTax,
            product_lines: vec![],
            materials: vec![CalcMaterialLineInput {
                qty_used_scaled: 850_000,
                waste_bps: 500,
                unit_cost_in_usage_unit_scaled: 2990,
            }],
            supplies: vec![],
            labor_lines: vec![CalcLaborLineInput {
                billing_mode: "hourly".to_string(),
                duration_minutes: 30,
                qty_scaled: 10_000,
                unit_rate_scaled: 1_000_000,
            }],
            machine_lines: vec![CalcMachineLineInput {
                usage_minutes: 240,
                power_watts_snapshot: 150,
                kwh_cost_snapshot_scaled: 30_000,
                depreciation_per_hour_scaled: 0,
                maintenance_per_hour_scaled: 0,
            }],
            external_services: vec![],
        };

        let exact = calculate(&input);
        assert_eq!(exact.materials_cost_scaled, 266_858);
        assert_eq!(exact.machine_energy_cost_scaled, 18_000);
        assert_eq!(exact.labor_cost_scaled, 500_000);
        assert_eq!(exact.direct_cost_total_scaled, 784_858);
        assert_eq!(exact.subtotal_without_tax_scaled, 1_569_716);
        assert_eq!(exact.tax_total_scaled, 251_155);
        assert_eq!(exact.calculated_total_with_tax_scaled, 1_820_871);
        assert_eq!(exact.total_with_tax_scaled, 1_820_871);
        assert_eq!(
            exact.subtotal_without_tax_scaled + exact.tax_total_scaled,
            exact.total_with_tax_scaled
        );

        // Ceil rounding step 50_000 WithTax
        input.rounding_mode = RoundingMode::Ceil;
        let rounded = calculate(&input);
        assert_eq!(rounded.total_with_tax_scaled, 1_850_000);
        assert_eq!(rounded.rounding_adjustment_scaled, 29_129);
        assert_eq!(
            rounded.subtotal_without_tax_scaled + rounded.tax_total_scaled,
            rounded.total_with_tax_scaled
        );
        assert_eq!(
            rounded.profit_amount_scaled,
            rounded.subtotal_without_tax_scaled - 784_858
        );
    }

    #[test]
    fn product_sale_with_two_lines_and_discount() {
        let input = CalcInput {
            quotation_type: "product_sale".to_string(),
            batch_qty_scaled: 10_000,
            profit_margin_bps: 10_000,
            tax_rate_bps: 1600,
            rounding_mode: RoundingMode::None,
            rounding_step_scaled: 10_000,
            rounding_target: RoundingTarget::WithTax,
            product_lines: vec![
                // 2 units @ $100 net (cost $50), 10% discount, 16% tax
                // gross = 2_000_000, disc = 200_000, sub = 1_800_000, tax = 288_000, total = 2_088_000
                CalcProductLineInput {
                    qty_scaled: 20_000,
                    unit_cost_snapshot: 500_000,
                    tax_rate_bps: 1600,
                    unit_price_without_tax_scaled: 1_000_000,
                    discount_bps: 1000,
                },
                // 1 unit @ $50 net (cost $25), 0% discount, 16% tax
                // gross = 500_000, sub = 500_000, tax = 80_000, total = 580_000
                CalcProductLineInput {
                    qty_scaled: 10_000,
                    unit_cost_snapshot: 250_000,
                    tax_rate_bps: 1600,
                    unit_price_without_tax_scaled: 500_000,
                    discount_bps: 0,
                },
            ],
            materials: vec![],
            supplies: vec![],
            labor_lines: vec![],
            machine_lines: vec![],
            external_services: vec![],
        };

        let res = calculate(&input);
        assert_eq!(res.discount_total_scaled, 200_000);
        assert_eq!(res.subtotal_without_tax_scaled, 2_300_000);
        assert_eq!(res.tax_total_scaled, 368_000);
        assert_eq!(res.total_with_tax_scaled, 2_668_000);
        assert_eq!(res.direct_cost_total_scaled, 1_250_000);
        assert_eq!(res.profit_amount_scaled, 1_050_000);
        assert_eq!(
            res.subtotal_without_tax_scaled + res.tax_total_scaled,
            res.total_with_tax_scaled
        );
    }

    #[test]
    fn without_tax_rounding_case() {
        let input = CalcInput {
            quotation_type: "service".to_string(),
            batch_qty_scaled: 10_000,
            profit_margin_bps: 10_000,
            tax_rate_bps: 1600,
            rounding_mode: RoundingMode::Nearest,
            rounding_step_scaled: 50_000, // $5.00
            rounding_target: RoundingTarget::WithoutTax,
            product_lines: vec![],
            materials: vec![],
            supplies: vec![CalcSupplyLineInput {
                qty_used_scaled: 10_000,
                unit_cost_scaled: 120_000, // $12
            }],
            labor_lines: vec![CalcLaborLineInput {
                billing_mode: "fixed".to_string(),
                duration_minutes: 0,
                qty_scaled: 10_000,
                unit_rate_scaled: 500_000, // $50
            }],
            machine_lines: vec![],
            external_services: vec![],
        };
        // direct = 620_000 ($62), 100% margin => net = 1_240_000 ($124), nearest $5 => $125 = 1_250_000
        let res = calculate(&input);
        assert_eq!(res.subtotal_without_tax_scaled, 1_250_000);
        assert_eq!(
            res.subtotal_without_tax_scaled + res.tax_total_scaled,
            res.total_with_tax_scaled
        );
    }
}
