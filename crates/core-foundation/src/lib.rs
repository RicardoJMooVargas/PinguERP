pub mod clock;
pub mod ids;
pub mod math;
pub mod rounding;
pub mod units;

pub use clock::{now_ms, Hlc};
pub use ids::new_id;
pub use math::{apply_bps, div_scaled, mul_scaled, proportional, round_div, SCALE};
pub use rounding::{round_to_step, RoundingMode, RoundingTarget};
pub use units::{unit_cost_for_usage, UnitError};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocRef {
    pub module: String,
    pub kind: Option<String>,
    pub id: String,
    pub icon: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub updated_at: i64,
}
