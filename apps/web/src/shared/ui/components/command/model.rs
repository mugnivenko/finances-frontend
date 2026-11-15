use keyboard_types::{Code, Modifiers};
use leptos::prelude::*;

use crate::shared::ui::ListOption;

#[derive(Clone, Copy)]
pub struct CommandOptions {
    pub should_filter: bool,
}

impl Default for CommandOptions {
    fn default() -> Self {
        Self { should_filter: true }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandKey {
    Moved,
    Selected,
    Ignored,
}

#[derive(Clone, Copy)]
pub struct CommandViewModel {
    id: StoredValue<String>,
    items: Signal<Vec<ListOption>>,
    query: RwSignal<String>,
    active: RwSignal<Option<usize>>,
    selected: RwSignal<Option<String>>,
    options: CommandOptions,
}

impl CommandViewModel {
    #[must_use]
    pub fn new(id: impl Into<String>, items: Signal<Vec<ListOption>>, options: CommandOptions) -> Self {
        Self {
            id: StoredValue::new(id.into()),
            items,
            query: RwSignal::new(String::new()),
            active: RwSignal::new(None),
            selected: RwSignal::new(None),
            options,
        }
    }

    #[must_use]
    pub fn selected(self) -> Option<String> {
        self.selected.get()
    }

    #[must_use]
    pub fn selected_label(self) -> Option<String> {
        let selected = self.selected.get()?;
        self.items
            .with(|items| items.iter().find(|item| item.value == selected).map(|item| item.label.clone()))
    }

    #[must_use]
    pub fn is_selected(self, value: &str) -> bool {
        self.selected.with(|selected| selected.as_deref() == Some(value))
    }

    pub fn select_value(self, value: String) {
        self.selected.set(Some(value));
    }

    #[must_use]
    pub fn id(self) -> String {
        self.id.get_value()
    }

    #[must_use]
    pub fn item_id(self, value: &str) -> String {
        format!("{}-{value}", self.id())
    }

    #[must_use]
    pub fn query(self) -> String {
        self.query.get()
    }

    pub fn set_query(self, query: String) {
        self.query.set(query);
        self.active.set(None);
    }

    pub fn reset(self) {
        self.set_query(String::new());
    }

    #[must_use]
    pub fn visible(self) -> Vec<ListOption> {
        let query = self.query.get();
        self.items
            .with(|items| items.iter().filter(|item| self.matches(&query, item)).cloned().collect())
    }

    #[must_use]
    pub fn item_count(self) -> usize {
        self.items.with(Vec::len)
    }

    #[must_use]
    pub fn is_visible(self, value: &str) -> bool {
        let query = self.query.get();
        self.items.with(|items| {
            items
                .iter()
                .find(|item| item.value == value)
                .is_some_and(|item| self.matches(&query, item))
        })
    }

    #[must_use]
    pub fn is_active(self, value: &str) -> bool {
        self.active_value().is_some_and(|active| active == value)
    }

    #[must_use]
    pub fn active_value(self) -> Option<String> {
        let active = self.active.get()?;
        self.visible().into_iter().nth(active).map(|item| item.value)
    }

    pub fn move_down(self) {
        let count = self.visible_untracked().len();
        if count == 0 {
            return;
        }
        self.active.update(|active| {
            *active = Some(active.map_or(0, |index| (index + 1).min(count - 1)));
        });
    }

    pub fn move_up(self) {
        self.active.update(|active| *active = active.map(|index| index.saturating_sub(1)));
    }

    #[must_use]
    pub fn select(self) -> bool {
        let Some(active) = self.active.get_untracked() else {
            return false;
        };
        let Some(item) = self.visible_untracked().into_iter().nth(active) else {
            return false;
        };
        self.select_value(item.value);
        true
    }

    #[must_use]
    pub fn handle_key(self, code: Code) -> CommandKey {
        match code {
            Code::ArrowDown => {
                self.move_down();
                CommandKey::Moved
            }
            Code::ArrowUp => {
                self.move_up();
                CommandKey::Moved
            }
            Code::Enter if self.select() => CommandKey::Selected,
            _ => CommandKey::Ignored,
        }
    }

    fn visible_untracked(self) -> Vec<ListOption> {
        let query = self.query.get_untracked();
        self.items
            .with_untracked(|items| items.iter().filter(|item| self.matches(&query, item)).cloned().collect())
    }

    fn matches(self, query: &str, item: &ListOption) -> bool {
        let query = query.trim().to_lowercase();
        !self.options.should_filter
            || query.is_empty()
            || item.value.to_lowercase().contains(&query)
            || item.label.to_lowercase().contains(&query)
    }
}

#[derive(Clone, Copy)]
pub struct CommandDialogViewModel {
    command: CommandViewModel,
}

impl CommandDialogViewModel {
    #[must_use]
    pub fn new(command: CommandViewModel) -> Self {
        Self { command }
    }

    #[must_use]
    pub fn selected(self) -> Option<String> {
        self.command.selected()
    }

    #[must_use]
    pub fn handle_key(self, code: Code, modifiers: Modifiers, typing: bool) -> bool {
        let command_key = modifiers == Modifiers::CONTROL || modifiers == Modifiers::META;

        match code {
            Code::KeyK => command_key,
            Code::Slash => modifiers.is_empty() && !typing,
            _ => false,
        }
    }

    pub fn handle_toggle(self, new_state: &str) {
        if new_state == "open" {
            self.command.reset();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;

    fn option(value: &str, label: &str) -> ListOption {
        ListOption {
            value: value.to_owned(),
            label: label.to_owned(),
        }
    }

    fn currencies(options: CommandOptions) -> CommandViewModel {
        let items = Signal::stored(vec![
            option("USD", "US Dollar"),
            option("EUR", "Euro"),
            option("GBP", "British Pound"),
        ]);
        CommandViewModel::new("currencies", items, options)
    }

    #[test]
    fn query_filters_case_insensitively() {
        let _owner = owner();
        let model = currencies(CommandOptions::default());

        model.set_query("eu".to_owned());

        assert_eq!(model.visible(), vec![option("EUR", "Euro")]);
    }

    #[test]
    fn query_matches_label() {
        let _owner = owner();
        let model = currencies(CommandOptions::default());

        model.set_query("dollar".to_owned());

        assert_eq!(model.visible(), vec![option("USD", "US Dollar")]);
    }

    #[test]
    fn selected_label_follows_selected_value() {
        let _owner = owner();
        let model = currencies(CommandOptions::default());
        assert_eq!(model.selected_label(), None);

        model.select_value("GBP".to_owned());

        assert_eq!(model.selected_label().as_deref(), Some("British Pound"));
    }

    #[test]
    fn server_side_search_shows_everything() {
        let _owner = owner();
        let model = currencies(CommandOptions { should_filter: false });

        model.set_query("eu".to_owned());

        assert_eq!(model.visible().len(), 3);
    }

    #[test]
    fn empty_when_nothing_matches() {
        let _owner = owner();
        let model = currencies(CommandOptions::default());

        model.set_query("xyz".to_owned());

        assert_eq!(model.visible(), Vec::<ListOption>::new());
    }

    #[test]
    fn nothing_is_active_until_navigated() {
        let _owner = owner();
        let model = currencies(CommandOptions::default());

        assert_eq!(model.active_value(), None);
        assert_eq!(model.handle_key(Code::Enter), CommandKey::Ignored);
    }

    #[test]
    fn arrows_move_within_visible_items() {
        let _owner = owner();
        let model = currencies(CommandOptions::default());

        assert_eq!(model.handle_key(Code::ArrowDown), CommandKey::Moved);
        assert_eq!(model.active_value().as_deref(), Some("USD"));

        model.move_down();
        model.move_down();
        model.move_down();
        assert_eq!(model.active_value().as_deref(), Some("GBP"));

        model.move_up();
        assert_eq!(model.active_value().as_deref(), Some("EUR"));
    }

    #[test]
    fn query_clears_active_item() {
        let _owner = owner();
        let model = currencies(CommandOptions::default());
        model.move_down();

        model.set_query("g".to_owned());

        assert_eq!(model.active_value(), None);
    }

    #[test]
    fn enter_selects_active_item() {
        let _owner = owner();
        let model = currencies(CommandOptions::default());
        model.move_down();

        assert_eq!(model.handle_key(Code::Enter), CommandKey::Selected);
        assert_eq!(model.selected().as_deref(), Some("USD"));
        assert!(model.is_selected("USD"));
    }

    #[test]
    fn clicked_value_becomes_selected() {
        let _owner = owner();
        let model = currencies(CommandOptions::default());

        model.select_value("GBP".to_owned());

        assert_eq!(model.selected().as_deref(), Some("GBP"));
    }

    #[test]
    fn dialog_opens_on_command_k_and_slash() {
        let _owner = owner();
        let dialog = CommandDialogViewModel::new(currencies(CommandOptions::default()));

        assert!(dialog.handle_key(Code::KeyK, Modifiers::META, false));
        assert!(dialog.handle_key(Code::KeyK, Modifiers::CONTROL, true));
        assert!(!dialog.handle_key(Code::KeyK, Modifiers::empty(), false));
        assert!(dialog.handle_key(Code::Slash, Modifiers::empty(), false));
        assert!(!dialog.handle_key(Code::Slash, Modifiers::empty(), true));
    }

    #[test]
    fn dialog_resets_command_on_open() {
        let _owner = owner();
        let model = currencies(CommandOptions::default());
        let dialog = CommandDialogViewModel::new(model);
        model.set_query("eu".to_owned());

        dialog.handle_toggle("closed");
        assert_eq!(model.query(), "eu");

        dialog.handle_toggle("open");
        assert_eq!(model.query(), "");
    }
}
