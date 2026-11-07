use super::metadata::Metadata;
use crate::{AsyncValidator, Validator};

pub struct LogicContainer<T: Send + Sync + 'static> {
    pub(crate) sync_errors: Vec<Validator<T>>,
    pub(crate) async_errors: Vec<AsyncValidator<T>>,
    pub(crate) metadata: Metadata,
}

impl<T: Send + Sync + 'static> LogicContainer<T> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            sync_errors: Vec::new(),
            async_errors: Vec::new(),
            metadata: Metadata::default(),
        }
    }
}

impl<T: Send + Sync + 'static> Default for LogicContainer<T> {
    fn default() -> Self {
        Self::new()
    }
}

pub struct LogicNode<T: Send + Sync + 'static> {
    pub(crate) logic: LogicContainer<T>,
}
