use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct SetSalaryInput {
    #[schemars(description = "Monthly gross salary, 0 or more")]
    pub(crate) salary: f64,
}
