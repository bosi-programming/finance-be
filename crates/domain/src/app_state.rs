use serde::{Deserialize, Serialize};

use crate::{Budget, SchemaVersion};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppState {
    pub version: SchemaVersion,
    pub salary: f64,
    pub budgets: Vec<Budget>,
}
