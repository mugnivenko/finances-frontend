use std::any::{Any, TypeId};
use std::collections::HashMap;

use leptos::prelude::*;

pub trait MetadataKey: 'static {
    type Value: Clone + Send + Sync + 'static;

    fn initial() -> Self::Value;

    fn reduce(accumulated: Self::Value, item: Self::Value) -> Self::Value;
}

pub struct Required;

impl MetadataKey for Required {
    type Value = bool;

    fn initial() -> bool {
        false
    }

    fn reduce(accumulated: bool, item: bool) -> bool {
        accumulated || item
    }
}

pub struct MinLength;

impl MetadataKey for MinLength {
    type Value = Option<usize>;

    fn initial() -> Option<usize> {
        None
    }

    fn reduce(accumulated: Option<usize>, item: Option<usize>) -> Option<usize> {
        accumulated.max(item)
    }
}

pub struct MaxLength;

impl MetadataKey for MaxLength {
    type Value = Option<usize>;

    fn initial() -> Option<usize> {
        None
    }

    fn reduce(accumulated: Option<usize>, item: Option<usize>) -> Option<usize> {
        match (accumulated, item) {
            (Some(current), Some(next)) => Some(current.min(next)),
            (current, None) => current,
            (None, next) => next,
        }
    }
}

#[derive(Default)]
pub struct Metadata {
    values: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl Metadata {
    pub fn add<Key: MetadataKey>(&mut self, item: Key::Value) {
        let reduced = Key::reduce(self.get::<Key>(), item);
        self.values.insert(TypeId::of::<Key>(), Box::new(reduced));
    }

    #[must_use]
    pub fn get<Key: MetadataKey>(&self) -> Key::Value {
        self.values
            .get(&TypeId::of::<Key>())
            .and_then(|value| value.downcast_ref::<Key::Value>())
            .cloned()
            .unwrap_or_else(Key::initial)
    }
}

#[derive(Clone, Copy)]
pub struct FieldMetadataState {
    metadata: StoredValue<Metadata>,
}

impl FieldMetadataState {
    #[must_use]
    pub fn new(metadata: Metadata) -> Self {
        Self {
            metadata: StoredValue::new(metadata),
        }
    }

    #[must_use]
    pub fn get<Key: MetadataKey>(self) -> Key::Value {
        self.metadata.with_value(Metadata::get::<Key>)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_key_returns_initial() {
        assert!(!Metadata::default().get::<Required>());
    }

    #[test]
    fn max_length_keeps_smallest_limit() {
        let mut metadata = Metadata::default();
        metadata.add::<MaxLength>(Some(100));
        metadata.add::<MaxLength>(Some(20));

        assert_eq!(metadata.get::<MaxLength>(), Some(20));
    }

    #[test]
    fn min_length_keeps_largest_limit() {
        let mut metadata = Metadata::default();
        metadata.add::<MinLength>(Some(2));
        metadata.add::<MinLength>(Some(5));

        assert_eq!(metadata.get::<MinLength>(), Some(5));
    }
}
