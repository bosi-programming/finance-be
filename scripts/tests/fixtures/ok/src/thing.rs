#[cfg(test)]
mod tests;

pub(crate) struct Thing {
    pub(crate) value: u32,
}

impl Thing {
    pub(crate) fn new() -> Self {
        Self { value: 0 }
    }
}
