mod authorization_server;
mod protected_resource;
#[cfg(test)]
mod tests;

pub(crate) use authorization_server::authorization_server;
pub(crate) use protected_resource::protected_resource;
