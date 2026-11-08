use leptos::prelude::*;

use crate::shared::ui::{CommandOptions, CommandViewModel, ListOption, PopoverViewModel};

#[derive(Clone, Copy)]
pub struct ComboboxViewModel {
    popover: PopoverViewModel,
    command: CommandViewModel,
}

impl ComboboxViewModel {
    #[must_use]
    pub fn new(id: impl Into<String>, items: Signal<Vec<ListOption>>, options: CommandOptions) -> Self {
        let id = id.into();

        Self {
            command: CommandViewModel::new(format!("{id}.list"), items, options),
            popover: PopoverViewModel::new(id),
        }
    }

    #[must_use]
    pub fn popover(self) -> PopoverViewModel {
        self.popover
    }

    #[must_use]
    pub fn command(self) -> CommandViewModel {
        self.command
    }

    #[must_use]
    pub fn selected(self) -> Option<String> {
        self.command.selected()
    }

    #[must_use]
    pub fn selected_label(self) -> Option<String> {
        self.command.selected_label()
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

    fn currencies() -> ComboboxViewModel {
        let items = Signal::stored(vec![option("USD", "US Dollar"), option("EUR", "Euro")]);
        ComboboxViewModel::new("currency", items, CommandOptions::default())
    }

    #[test]
    fn list_id_differs_from_popover_id() {
        let _owner = owner();
        let combobox = currencies();

        assert_eq!(combobox.popover().id(), "currency");
        assert_eq!(combobox.command().id(), "currency.list");
    }

    #[test]
    fn resets_query_on_open() {
        let _owner = owner();
        let combobox = currencies();
        combobox.command().set_query("eu".to_owned());

        combobox.handle_toggle("closed");
        assert_eq!(combobox.command().query(), "eu");

        combobox.handle_toggle("open");
        assert!(combobox.command().query().is_empty());
    }

    #[test]
    fn exposes_selected_value() {
        let _owner = owner();
        let combobox = currencies();
        assert_eq!(combobox.selected(), None);

        combobox.command().select_value("EUR".to_owned());
        assert_eq!(combobox.selected().as_deref(), Some("EUR"));
        assert_eq!(combobox.selected_label().as_deref(), Some("Euro"));
    }
}
