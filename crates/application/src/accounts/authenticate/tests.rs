use crate::fakes::TestAccounts;
use crate::{AccountsError, AccountsService};

#[tokio::test]
async fn an_unknown_token_is_unauthorized() {
    let test = TestAccounts::new();
    assert_eq!(
        test.accounts.authenticate("nope").await,
        Err(AccountsError::Unauthorized)
    );
}
