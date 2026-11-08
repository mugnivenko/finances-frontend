use std::future::Future;

use derive_where::derive_where;
use leptos::prelude::untrack;

use super::deep_signal::DeepSignal;
use super::logic::LogicNode;
use super::metadata::{FieldMetadataState, MetadataKey};
use super::state::FieldNodeState;
use super::structure::{AnyFieldNode, FieldNodeStructure};
use super::submit::{FieldSubmitState, SubmissionError};
use super::validation::ValidationState;
use crate::{FieldState, ValidationError, ValidationStatus};

#[derive_where(Clone, Copy)]
pub struct FieldNode<T: Send + Sync + 'static> {
    structure: FieldNodeStructure<T>,
    node_state: FieldNodeState,
    validation_state: ValidationState,
    submit_state: FieldSubmitState<T>,
    metadata_state: FieldMetadataState,
}

impl<T: Clone + PartialEq + Send + Sync + 'static> FieldNode<T> {
    fn new(name: String, label: String, value: DeepSignal<T>, logic_node: LogicNode<T>) -> Self {
        let logic = logic_node.logic;
        let submit_state = FieldSubmitState::new();

        Self {
            structure: FieldNodeStructure::new(value),
            node_state: FieldNodeState::new(name, label),
            validation_state: ValidationState::new(value, logic.sync_errors, logic.async_errors, submit_state),
            submit_state,
            metadata_state: FieldMetadataState::new(logic.metadata),
        }
    }

    #[must_use]
    pub fn root(name: &str, initial: T, logic: LogicNode<T>) -> Self {
        Self::new(name.to_owned(), name.to_owned(), DeepSignal::root(initial), logic)
    }

    #[must_use]
    pub fn child<Parent: Clone + PartialEq + Send + Sync + 'static>(
        parent: FieldNode<Parent>,
        key: &str,
        label: &str,
        get: impl Fn(&Parent) -> T + Send + Sync + 'static,
        set: impl Fn(&mut Parent, T) + Send + Sync + 'static,
        logic: LogicNode<T>,
    ) -> Self {
        let name = format!("{}.{key}", parent.name());
        let value = DeepSignal::project(parent.structure.value(), get, set);
        let node = Self::new(name, label.to_owned(), value, logic);
        parent.structure.add_child(node);
        node
    }

    #[must_use]
    pub fn name(self) -> String {
        self.node_state.name()
    }

    #[must_use]
    pub fn label(self) -> String {
        self.node_state.label()
    }

    #[must_use]
    pub fn metadata<Key: MetadataKey>(self) -> Key::Value {
        self.metadata_state.get::<Key>()
    }

    pub fn set(self, value: T) {
        self.structure.value().set(value);
        self.node_state.mark_as_dirty();
    }

    pub async fn submit<Fut>(self, action: impl FnOnce(T) -> Fut) -> bool
    where
        Fut: Future<Output = Result<(), Vec<SubmissionError>>>,
    {
        FieldState::mark_as_touched(&self);
        FieldNode::clear_submission_errors(self);

        let (blocked, value) = untrack(|| (self.invalid() || self.submitting(), self.value()));
        if blocked {
            return false;
        }

        self.submit_state.set_submitting(true);
        let result = action(value).await;
        self.submit_state.set_submitting(false);

        match result {
            Ok(()) => true,
            Err(errors) => {
                for error in errors {
                    error.land(&self);
                }
                false
            }
        }
    }

    fn add_submission_error(self, error: ValidationError) {
        self.submit_state
            .add_submission_error(self.structure.value().get_untracked(), error);
    }

    fn clear_submission_errors(self) {
        self.submit_state.clear_submission_errors();
        self.structure.for_each_child(AnyFieldNode::clear_submission_errors);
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
            |child, status| match (status, child.status()) {
                (ValidationStatus::Invalid, _) | (_, ValidationStatus::Invalid) => ValidationStatus::Invalid,
                (ValidationStatus::Unknown, _) | (_, ValidationStatus::Unknown) => ValidationStatus::Unknown,
                (ValidationStatus::Valid, ValidationStatus::Valid) => ValidationStatus::Valid,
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

    fn submitting(&self) -> bool {
        self.submit_state.submitting()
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

    fn add_submission_error(&self, error: ValidationError) {
        FieldNode::add_submission_error(*self, error);
    }

    fn clear_submission_errors(&self) {
        FieldNode::clear_submission_errors(*self);
    }
}

#[cfg(test)]
mod tests {
    use super::FieldNode;
    use crate::{FieldState, LogicNode, LogicNodeBuilder, SubmissionError, ValidationError, required};

    #[derive(Clone, Default, PartialEq)]
    struct Account {
        name: String,
    }

    fn no_rules<T: Send + Sync + 'static>() -> LogicNode<T> {
        LogicNodeBuilder::new().build()
    }

    fn required_rule() -> LogicNode<String> {
        let mut logic = LogicNodeBuilder::new();
        logic.add_sync_error_rule(required());
        logic.build()
    }

    fn account_with_name() -> (FieldNode<Account>, FieldNode<String>) {
        let account = FieldNode::root("account", Account::default(), no_rules());
        let name = FieldNode::child(
            account,
            "name",
            "Name",
            |model: &Account| model.name.clone(),
            |model: &mut Account, name| model.name = name,
            required_rule(),
        );
        (account, name)
    }

    #[test]
    fn invalid_until_required_value_is_set() {
        let field = FieldNode::root("name", String::new(), required_rule());
        assert!(field.invalid());

        field.set("Cash".to_owned());
        assert!(field.valid());
    }

    #[test]
    fn set_marks_dirty() {
        let field = FieldNode::root("name", String::new(), no_rules());

        field.set("Cash".to_owned());

        assert!(field.dirty());
    }

    #[test]
    fn reset_sets_value_and_clears_state() {
        let field = FieldNode::root("name", "Cash".to_owned(), no_rules());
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

    #[tokio::test]
    async fn invalid_submit_marks_touched_and_skips_action() {
        let (account, name) = account_with_name();
        let mut submitted = false;

        let accepted = account
            .submit(|_| {
                submitted = true;
                async { Ok(()) }
            })
            .await;

        assert!(!accepted);
        assert!(!submitted);
        assert!(name.touched());
    }

    #[tokio::test]
    async fn valid_submit_passes_value_to_action() {
        let (account, name) = account_with_name();
        name.set("Cash".to_owned());
        let mut submitted = None;

        let accepted = account
            .submit(|value| {
                submitted = Some(value.name);
                async { Ok(()) }
            })
            .await;

        assert!(accepted);
        assert_eq!(submitted.as_deref(), Some("Cash"));
        assert!(!account.submitting());
    }

    #[tokio::test]
    async fn form_submission_error_lands_on_submitted_node_until_edited() {
        let (account, name) = account_with_name();
        name.set("Cash".to_owned());

        let accepted = account
            .submit(|_| async { Err(vec![SubmissionError::form(ValidationError::Server("down".to_owned()))]) })
            .await;

        assert!(!accepted);
        assert_eq!(account.errors(), vec![ValidationError::Server("down".to_owned())]);

        name.set("Card".to_owned());
        assert!(account.valid());
    }

    #[tokio::test]
    async fn field_submission_error_lands_on_that_field_until_edited() {
        let (account, name) = account_with_name();
        name.set("Cash".to_owned());

        account
            .submit(|_| async move { Err(vec![SubmissionError::field(name, ValidationError::Server("taken".to_owned()))]) })
            .await;

        assert_eq!(name.errors(), vec![ValidationError::Server("taken".to_owned())]);
        assert!(account.errors().is_empty());
        assert!(account.invalid());

        name.set("Card".to_owned());
        assert!(name.valid());
    }
}
