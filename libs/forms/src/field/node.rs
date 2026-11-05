use super::deep_signal::DeepSignal;
use super::state::FieldNodeState;
use super::structure::{AnyFieldNode, FieldNodeStructure};
use super::validation::ValidationState;
use crate::{AsyncValidator, FieldState, ValidationError, ValidationStatus, Validator};

pub struct FieldNode<T: Send + Sync + 'static> {
    structure: FieldNodeStructure<T>,
    node_state: FieldNodeState,
    validation_state: ValidationState,
}

impl<T: Send + Sync + 'static> Clone for FieldNode<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Send + Sync + 'static> Copy for FieldNode<T> {}

impl<T: Clone + PartialEq + Send + Sync + 'static> FieldNode<T> {
    fn new(value: DeepSignal<T>, validators: Vec<Validator<T>>, async_validators: Vec<AsyncValidator<T>>) -> Self {
        Self {
            structure: FieldNodeStructure::new(value),
            node_state: FieldNodeState::new(),
            validation_state: ValidationState::new(value, validators, async_validators),
        }
    }

    #[must_use]
    pub fn root(initial: T, validators: Vec<Validator<T>>, async_validators: Vec<AsyncValidator<T>>) -> Self {
        Self::new(DeepSignal::root(initial), validators, async_validators)
    }

    #[must_use]
    pub fn child<Parent: Clone + PartialEq + Send + Sync + 'static>(
        parent: FieldNode<Parent>,
        get: impl Fn(&Parent) -> T + Send + Sync + 'static,
        set: impl Fn(&mut Parent, T) + Send + Sync + 'static,
        validators: Vec<Validator<T>>,
        async_validators: Vec<AsyncValidator<T>>,
    ) -> Self {
        let node = Self::new(
            DeepSignal::project(parent.structure.value(), get, set),
            validators,
            async_validators,
        );
        parent.structure.add_child(node);
        node
    }

    pub fn set(self, value: T) {
        self.structure.value().set(value);
        self.node_state.mark_as_dirty();
    }

    fn reset_state(self) {
        self.node_state.mark_as_untouched();
        self.node_state.mark_as_pristine();
        self.structure.for_each_child(AnyFieldNode::reset_state);
    }
}

impl<T: Clone + PartialEq + Send + Sync + 'static> FieldState for FieldNode<T> {
    type Value = T;

    fn value(&self) -> T {
        self.structure.value().get()
    }

    fn errors(&self) -> Vec<ValidationError> {
        self.validation_state.errors()
    }

    fn status(&self) -> ValidationStatus {
        self.structure.reduce_children(
            self.validation_state.self_status(),
            |child, status| {
                let child_status = child.status();
                if status == ValidationStatus::Invalid || child_status == ValidationStatus::Invalid {
                    ValidationStatus::Invalid
                } else if status == ValidationStatus::Unknown || child_status == ValidationStatus::Unknown {
                    ValidationStatus::Unknown
                } else {
                    ValidationStatus::Valid
                }
            },
            |status| *status == ValidationStatus::Invalid,
        )
    }

    fn pending(&self) -> bool {
        self.structure.reduce_children(
            self.validation_state.pending(),
            |child, pending| pending || child.pending(),
            |pending| *pending,
        )
    }

    fn touched(&self) -> bool {
        self.structure.reduce_children(
            self.node_state.self_touched(),
            |child, touched| touched || child.touched(),
            |touched| *touched,
        )
    }

    fn dirty(&self) -> bool {
        self.structure.reduce_children(
            self.node_state.self_dirty(),
            |child, dirty| dirty || child.dirty(),
            |dirty| *dirty,
        )
    }

    fn mark_as_touched(&self) {
        self.node_state.mark_as_touched();
        self.structure.for_each_child(AnyFieldNode::mark_as_touched);
    }

    fn reset(&self, value: Option<T>) {
        if let Some(value) = value {
            self.structure.value().set(value);
        }
        self.reset_state();
    }
}

impl<T: Clone + PartialEq + Send + Sync + 'static> AnyFieldNode for FieldNode<T> {
    fn status(&self) -> ValidationStatus {
        FieldState::status(self)
    }

    fn pending(&self) -> bool {
        FieldState::pending(self)
    }

    fn touched(&self) -> bool {
        FieldState::touched(self)
    }

    fn dirty(&self) -> bool {
        FieldState::dirty(self)
    }

    fn mark_as_touched(&self) {
        FieldState::mark_as_touched(self);
    }

    fn reset_state(&self) {
        FieldNode::reset_state(*self);
    }
}

#[cfg(test)]
mod tests {
    use super::FieldNode;
    use crate::{FieldState, required};

    #[derive(Clone, Default, PartialEq)]
    struct Account {
        name: String,
    }

    fn account_with_name() -> (FieldNode<Account>, FieldNode<String>) {
        let account = FieldNode::root(Account::default(), Vec::new(), Vec::new());
        let name = FieldNode::child(
            account,
            |model: &Account| model.name.clone(),
            |model: &mut Account, name| model.name = name,
            vec![required()],
            Vec::new(),
        );
        (account, name)
    }

    #[test]
    fn invalid_until_required_value_is_set() {
        let field = FieldNode::root(String::new(), vec![required()], Vec::new());
        assert!(field.invalid());

        field.set("Cash".to_owned());
        assert!(field.valid());
    }

    #[test]
    fn set_marks_dirty() {
        let field = FieldNode::root(String::new(), Vec::new(), Vec::new());

        field.set("Cash".to_owned());

        assert!(field.dirty());
    }

    #[test]
    fn reset_sets_value_and_clears_state() {
        let field = FieldNode::root("Cash".to_owned(), Vec::new(), Vec::new());
        field.set("Card".to_owned());
        field.mark_as_touched();

        field.reset(Some("Cash".to_owned()));

        assert_eq!(field.value(), "Cash");
        assert!(!field.touched());
        assert!(!field.dirty());
    }

    #[test]
    fn child_writes_into_parent_value() {
        let (account, name) = account_with_name();

        name.set("Cash".to_owned());

        assert_eq!(account.value().name, "Cash");
    }

    #[test]
    fn invalid_child_makes_parent_invalid() {
        let (account, name) = account_with_name();
        assert!(account.invalid());

        name.set("Cash".to_owned());
        assert!(account.valid());
    }

    #[test]
    fn mark_as_touched_reaches_children() {
        let (account, name) = account_with_name();

        account.mark_as_touched();

        assert!(name.touched());
    }

    #[test]
    fn dirty_child_makes_parent_dirty() {
        let (account, name) = account_with_name();

        name.set("Cash".to_owned());

        assert!(account.dirty());
    }

    #[test]
    fn invalid_submit_marks_touched_and_skips_action() {
        let (account, name) = account_with_name();
        let mut submitted = false;

        assert!(!account.submit(|_| submitted = true));
        assert!(!submitted);
        assert!(name.touched());
    }

    #[test]
    fn valid_submit_passes_value_to_action() {
        let (account, name) = account_with_name();
        name.set("Cash".to_owned());
        let mut submitted = None;

        assert!(account.submit(|value| submitted = Some(value.name)));
        assert_eq!(submitted.as_deref(), Some("Cash"));
    }
}
