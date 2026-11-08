use leptos::prelude::*;

use crate::shared::ui::CommandViewModel;

#[derive(Clone, Copy)]
pub struct CommandItemViewModel {
    command: CommandViewModel,
    value: StoredValue<String>,
}

impl CommandItemViewModel {
    #[must_use]
    pub fn new(command: CommandViewModel, value: String) -> Self {
        Self {
            command,
            value: StoredValue::new(value),
        }
    }

    #[must_use]
    pub fn id(self) -> String {
        self.value.with_value(|value| self.command.item_id(value))
    }

    #[must_use]
    pub fn is_visible(self) -> bool {
        self.value.with_value(|value| self.command.is_visible(value))
    }

    #[must_use]
    pub fn is_active(self) -> bool {
        self.value.with_value(|value| self.command.is_active(value))
    }

    #[must_use]
    pub fn is_selected(self) -> bool {
        self.value.with_value(|value| self.command.is_selected(value))
    }

    pub fn select(self) {
        self.command.select_value(self.value.get_value());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;
    use crate::shared::ui::{CommandOptions, ListOption};

    fn option(value: &str, label: &str) -> ListOption {
        ListOption {
            value: value.to_owned(),
            label: label.to_owned(),
        }
    }

    #[test]
    fn follows_command_state() {
        let _owner = owner();
        let items = Signal::stored(vec![
            option("USD", "US Dollar"),
            option("EUR", "Euro"),
            option("GBP", "British Pound"),
        ]);
        let command = CommandViewModel::new("currencies", items, CommandOptions::default());
        let item = CommandItemViewModel::new(command, "EUR".to_owned());

        assert_eq!(item.id(), "currencies-EUR");
        assert!(!item.is_active());

        command.move_down();
        command.move_down();
        assert!(item.is_active());

        item.select();
        assert!(item.is_selected());

        command.set_query("g".to_owned());
        assert!(!item.is_visible());
    }
}
