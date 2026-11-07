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
}

impl ValidationState {
    #[must_use]
    pub fn new<T: Clone + PartialEq + Send + Sync + 'static>(
        value: DeepSignal<T>,
        sync_rules: Vec<Validator<T>>,
        async_rules: Vec<AsyncValidator<T>>,
        submit_state: FieldSubmitState<T>,
    ) -> Self {
        let submission_errors: SubmissionErrors = Arc::new(move || submit_state.submission_errors(value));
        let sync_errors = Memo::new(move |_| {
            let mut errors: Vec<ValidationError> =
                value.with(|current| sync_rules.iter().filter_map(|rule| rule(current)).collect());
            errors.extend(submission_errors());
            errors
        });
        let sync_valid_value = Signal::derive(move || sync_errors.with(Vec::is_empty).then(|| value.get()));
        let async_checks = async_rules
            .into_iter()
            .map(|rule| rule.start(sync_valid_value))
            .collect();

        Self {
            sync_errors,
            async_checks: StoredValue::new(async_checks),
        }
    }

    #[must_use]
    pub fn errors(self) -> Vec<ValidationError> {
        let mut errors = self.sync_errors.get();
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
