use leptos::prelude::*;

use super::deep_signal::DeepSignal;
use crate::ValidationError;

type SubmissionErrors<T> = Option<(T, Vec<ValidationError>)>;

pub struct FieldSubmitState<T: Send + Sync + 'static> {
    submitting: RwSignal<bool>,
    submission_errors: RwSignal<SubmissionErrors<T>>,
}

impl<T: Send + Sync + 'static> Clone for FieldSubmitState<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Send + Sync + 'static> Copy for FieldSubmitState<T> {}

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
    pub fn errors(self, value: DeepSignal<T>) -> Vec<ValidationError> {
        match self.submission_errors.get() {
            Some((submitted, errors)) if value.with(|current| *current == submitted) => errors,
            _ => Vec::new(),
        }
    }

    pub fn clear_errors(self) {
        self.submission_errors.set(None);
    }

    pub fn set_submitting(self, submitting: bool) {
        self.submitting.set(submitting);
    }

    pub fn set_submission_errors(self, submitted: T, errors: Vec<ValidationError>) {
        self.submission_errors.set(Some((submitted, errors)));
    }
}
