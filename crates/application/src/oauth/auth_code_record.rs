use domain::UserId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthCodeRecord {
    pub client_id: String,
    pub user_id: UserId,
    pub code_challenge: String,
    pub redirect_uri: String,
}
