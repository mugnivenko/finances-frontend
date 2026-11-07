use crate::field::{LogicContainer, LogicNode, MetadataKey};
use crate::{AsyncValidator, Validator};

pub struct LogicNodeBuilder<T: Send + Sync + 'static> {
    logic: LogicContainer<T>,
}

impl<T: Send + Sync + 'static> LogicNodeBuilder<T> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            logic: LogicContainer::new(),
        }
    }

    pub fn add_sync_error_rule(&mut self, rule: Validator<T>) {
        self.logic.sync_errors.push(rule);
    }

    pub fn add_async_error_rule(&mut self, rule: AsyncValidator<T>) {
        self.logic.async_errors.push(rule);
    }

    pub fn add_metadata_rule<Key: MetadataKey>(&mut self, value: Key::Value) {
        self.logic.metadata.add::<Key>(value);
    }

    #[must_use]
    pub fn build(self) -> LogicNode<T> {
        LogicNode { logic: self.logic }
    }
}

impl<T: Send + Sync + 'static> Default for LogicNodeBuilder<T> {
    fn default() -> Self {
        Self::new()
    }
}
