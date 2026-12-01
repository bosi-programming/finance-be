use domain::Budget;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Plan {
    pub(crate) salary: f64,
    pub(crate) budgets: Vec<Budget>,
}
