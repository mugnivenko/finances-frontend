use std::sync::Arc;

use leptos::prelude::*;

use super::deep_signal::DeepSignal;
use crate::ValidationStatus;

pub trait AnyFieldNode: Send + Sync {
    fn status(&self) -> ValidationStatus;
    fn pending(&self) -> bool;
    fn touched(&self) -> bool;
    fn dirty(&self) -> bool;
    fn mark_as_touched(&self);
    fn reset_state(&self);
}

pub struct FieldNodeStructure<T: Send + Sync + 'static> {
    value: DeepSignal<T>,
    children: StoredValue<Vec<Arc<dyn AnyFieldNode>>>,
}

impl<T: Send + Sync + 'static> Clone for FieldNodeStructure<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Send + Sync + 'static> Copy for FieldNodeStructure<T> {}

impl<T: Send + Sync + 'static> FieldNodeStructure<T> {
    #[must_use]
    pub fn new(value: DeepSignal<T>) -> Self {
        Self {
            value,
            children: StoredValue::new(Vec::new()),
        }
    }

    #[must_use]
    pub fn value(self) -> DeepSignal<T> {
        self.value
    }

    pub fn add_child(self, child: impl AnyFieldNode + 'static) {
        self.children.update_value(|children| children.push(Arc::new(child)));
    }

    pub fn for_each_child(self, visit: impl Fn(&(dyn AnyFieldNode + 'static))) {
        for child in self.children.get_value() {
            visit(child.as_ref());
        }
    }

    pub fn reduce_children<Accumulated>(
        self,
        initial: Accumulated,
        step: impl Fn(&dyn AnyFieldNode, Accumulated) -> Accumulated,
        short_circuit: impl Fn(&Accumulated) -> bool,
    ) -> Accumulated {
        let mut accumulated = initial;
        for child in self.children.get_value() {
            if short_circuit(&accumulated) {
                break;
            }
            accumulated = step(child.as_ref(), accumulated);
        }
        accumulated
    }
}
