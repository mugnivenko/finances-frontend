use super::{ValidationError, ValidationStatus};

pub trait FieldState {
    type Value;

    #[must_use]
    fn value(&self) -> Self::Value;

    #[must_use]
    fn errors(&self) -> Vec<ValidationError>;

    #[must_use]
    fn status(&self) -> ValidationStatus;

    #[must_use]
    fn valid(&self) -> bool {
        self.status() == ValidationStatus::Valid
    }

    #[must_use]
    fn invalid(&self) -> bool {
        self.status() == ValidationStatus::Invalid
    }

    #[must_use]
    fn shows_errors(&self) -> bool {
        self.touched() && self.invalid()
    }

    #[must_use]
    fn pending(&self) -> bool;

    #[must_use]
    fn submitting(&self) -> bool;

    #[must_use]
    fn touched(&self) -> bool;

    #[must_use]
    fn dirty(&self) -> bool;

    fn mark_as_touched(&self);

    fn reset(&self, value: Option<Self::Value>);
}
