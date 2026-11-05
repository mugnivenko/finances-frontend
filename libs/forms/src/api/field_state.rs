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
    fn pending(&self) -> bool;

    #[must_use]
    fn touched(&self) -> bool;

    #[must_use]
    fn dirty(&self) -> bool;

    fn mark_as_touched(&self);

    fn reset(&self, value: Option<Self::Value>);

    fn submit(&self, action: impl FnOnce(Self::Value)) -> bool
    where
        Self: Sized,
    {
        self.mark_as_touched();

        if self.invalid() {
            return false;
        }

        action(self.value());
        true
    }
}
