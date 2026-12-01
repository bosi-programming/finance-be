use std::sync::Arc;

use crate::AppStates;
use crate::fakes::FakeAppStateRepository;

pub(crate) struct TestAppStates {
    pub(crate) app_states: AppStates,
    pub(crate) repository: Arc<FakeAppStateRepository>,
}

impl TestAppStates {
    pub(crate) fn new() -> Self {
        let repository = Arc::new(FakeAppStateRepository::default());
        Self {
            app_states: AppStates::new(repository.clone()),
            repository,
        }
    }
}
