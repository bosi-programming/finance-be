use axum::routing::MethodRouter;

use crate::ApiState;

pub(crate) struct Route {
    pub(crate) method: &'static str,
    pub(crate) path: &'static str,
    pub(crate) handler: MethodRouter<ApiState>,
}

impl Route {
    pub(crate) fn new(
        method: &'static str,
        path: &'static str,
        handler: MethodRouter<ApiState>,
    ) -> Self {
        Self {
            method,
            path,
            handler,
        }
    }
}
