use std::sync::Arc;

use derive_where::derive_where;
use leptos::prelude::*;

use super::deep_signal::DeepSignal;
use super::node::FieldNode;
use super::structure::AnyFieldNode;
use crate::ValidationError;

type SubmissionErrors<T> = Option<(T, Vec<ValidationError>)>;

pub struct SubmissionError {
    target: Option<Arc<dyn AnyFieldNode>>,
    error: ValidationError,
}

impl SubmissionError {
    #[must_use]
    pub fn form(error: ValidationError) -> Self {
        Self { target: None, error }
    }

    #[must_use]
    pub fn field<T: Clone + PartialEq + Send + Sync + 'static>(field: FieldNode<T>, error: ValidationError) -> Self {
        Self {
            target: Some(Arc::new(field)),
            error,
        }
    }

    pub(crate) fn land(self, submitted: &dyn AnyFieldNode) {
        match self.target {
            Some(target) => target.add_submission_error(self.error),
            None => submitted.add_submission_error(self.error),
        }
    }
}

#[derive_where(Clone, Copy)]
pub struct FieldSubmitState<T: Send + Sync + 'static> {
    submitting: RwSignal<bool>,
    submission_errors: RwSignal<SubmissionErrors<T>>,
}

impl<T: Clone + PartialEq + Send + Sync + 'static> FieldSubmitState<T> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            submitting: RwSignal::new(false),
            submission_errors: RwSignal::new(None),
        }
    }

    #[must_use]
    pub fn submitting(self) -> bool {
        self.submitting.get()
    }

    #[must_use]
    pub fn submission_errors(self, value: DeepSignal<T>) -> Vec<ValidationError> {
        match self.submission_errors.get() {
            Some((submitted, errors)) if value.with(|current| *current == submitted) => errors,
            _ => Vec::new(),
        }
    }

    pub fn set_submitting(self, submitting: bool) {
        self.submitting.set(submitting);
    }

    pub fn add_submission_error(self, submitted: T, error: ValidationError) {
        self.submission_errors.update(|current| match current {
            Some((value, errors)) if *value == submitted => errors.push(error),
            _ => *current = Some((submitted, vec![error])),
        });
    }

    pub fn clear_submission_errors(self) {
        self.submission_errors.set(None);
    }
}
