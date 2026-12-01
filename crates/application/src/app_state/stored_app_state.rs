use domain::AppState;

#[derive(Debug, Clone, PartialEq)]
pub struct StoredAppState {
    pub state: AppState,
    pub updated_at: String,
}
