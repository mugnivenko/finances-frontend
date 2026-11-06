use std::sync::Arc;

use leptos::prelude::*;

use super::deep_signal::DeepSignal;
use super::submit::FieldSubmitState;
use crate::api::AsyncCheck;
use crate::{AsyncValidator, ValidationError, ValidationStatus, Validator};

type SubmissionErrors = Arc<dyn Fn() -> Vec<ValidationError> + Send + Sync>;

#[derive(Clone, Copy)]
pub struct ValidationState {
    sync_errors: Memo<Vec<ValidationError>>,
    async_checks: StoredValue<Vec<AsyncCheck>>,
    submission_errors: StoredValue<SubmissionErrors>,
}

impl ValidationState {
    #[must_use]
    pub fn new<T: Clone + PartialEq + Send + Sync + 'static>(
        value: DeepSignal<T>,
        validators: Vec<Validator<T>>,
        async_validators: Vec<AsyncValidator<T>>,
        submit_state: FieldSubmitState<T>,
    ) -> Self {
        let sync_errors = Memo::new(move |_| {
            value.with(|current| validators.iter().filter_map(|validator| validator(current)).collect())
        });
        let sync_valid_value = Signal::derive(move || sync_errors.with(Vec::is_empty).then(|| value.get()));
        let async_checks = async_validators
            .into_iter()
            .map(|validator| validator.start(sync_valid_value))
            .collect();
        let submission_errors: SubmissionErrors = Arc::new(move || submit_state.errors(value));

        Self {
            sync_errors,
            async_checks: StoredValue::new(async_checks),
            submission_errors: StoredValue::new(submission_errors),
        }
    }

    #[must_use]
    pub fn errors(self) -> Vec<ValidationError> {
        let submission_errors = self.submission_errors.get_value();
        let mut errors = self.sync_errors.get();
        errors.extend(submission_errors());
        errors.extend(self.async_checks.get_value().into_iter().filter_map(AsyncCheck::error));
        errors
    }

    #[must_use]
    pub fn pending(self) -> bool {
        self.async_checks.get_value().into_iter().any(AsyncCheck::pending)
    }

    #[must_use]
    pub fn self_status(self) -> ValidationStatus {
        if !self.errors().is_empty() {
            ValidationStatus::Invalid
        } else if self.pending() {
            ValidationStatus::Unknown
        } else {
            ValidationStatus::Valid
        }
    }
}
