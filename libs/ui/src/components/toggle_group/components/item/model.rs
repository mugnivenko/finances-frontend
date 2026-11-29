use leptos::prelude::*;

use crate::components::toggle_group::ToggleGroupViewModel;

#[derive(Clone, Copy)]
pub struct ToggleGroupItemViewModel {
    group: ToggleGroupViewModel,
    value: StoredValue<String>,
}

impl ToggleGroupItemViewModel {
    #[must_use]
    pub fn new(group: ToggleGroupViewModel, value: String) -> Self {
        assert!(group.contains(&value), "ToggleGroupItem: no value \"{value}\" in values");

        Self {
            group,
            value: StoredValue::new(value),
        }
    }

    #[must_use]
    pub fn is_selected(self) -> bool {
        self.value.with_value(|value| self.group.is_selected(value))
    }

    pub fn select(self) {
        self.group.select(self.value.get_value());
    }

    #[must_use]
    pub fn is_tab_stop(self) -> bool {
        self.value.with_value(|value| self.group.is_tab_stop(value))
    }

    #[must_use]
    pub fn is_focused(self) -> bool {
        self.value.with_value(|value| self.group.is_focused(value))
    }

    #[must_use]
    pub fn is_disabled(self) -> bool {
        self.value.with_value(|value| self.group.is_disabled(value))
    }

    pub fn focus(self) {
        self.group.focus(self.value.get_value());
    }

    pub fn focus_next(self) {
        self.value.with_value(|value| self.group.focus_next(value));
    }

    pub fn focus_previous(self) {
        self.value.with_value(|value| self.group.focus_previous(value));
    }

    pub fn focus_first(self) {
        self.group.focus_first();
    }

    pub fn focus_last(self) {
        self.group.focus_last();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::toggle_group::{ToggleGroupOptions, ToggleGroupValue};
    use crate::testing::owner;

    fn group() -> ToggleGroupViewModel {
        let value = RwSignal::new(None);
        let entry = |value: &str, disabled: bool| ToggleGroupValue {
            value: value.to_owned(),
            disabled,
        };
        ToggleGroupViewModel::new(
            vec![entry("day", false), entry("week", false), entry("month", true)],
            ToggleGroupOptions::default(),
            value.into(),
            Callback::new(move |next| value.set(Some(next))),
        )
    }

    #[test]
    #[should_panic(expected = "ToggleGroupItem: no value \"year\" in values")]
    fn unlisted_value_panics() {
        let _owner = owner();
        let group = group();

        let _ = ToggleGroupItemViewModel::new(group, "year".to_owned());
    }

    #[test]
    fn disabled_item_reports_disabled() {
        let _owner = owner();

        let month = ToggleGroupItemViewModel::new(group(), "month".to_owned());

        assert!(month.is_disabled());
    }

    #[test]
    fn selecting_item_selects_it_in_group() {
        let _owner = owner();
        let group = group();
        let week = ToggleGroupItemViewModel::new(group, "week".to_owned());

        week.select();

        assert_eq!(group.selected().as_deref(), Some("week"));
    }

    #[test]
    fn selected_item_reports_selected() {
        let _owner = owner();
        let week = ToggleGroupItemViewModel::new(group(), "week".to_owned());

        week.select();

        assert!(week.is_selected());
    }

    #[test]
    fn focusing_item_makes_it_active() {
        let _owner = owner();
        let week = ToggleGroupItemViewModel::new(group(), "week".to_owned());

        week.focus();

        assert!(week.is_focused());
    }

    #[test]
    fn focus_next_moves_to_following_item() {
        let _owner = owner();
        let group = group();
        let day = ToggleGroupItemViewModel::new(group, "day".to_owned());
        let week = ToggleGroupItemViewModel::new(group, "week".to_owned());

        day.focus_next();

        assert!(week.is_focused());
    }

    #[test]
    fn focus_next_leaves_selection() {
        let _owner = owner();
        let group = group();
        let day = ToggleGroupItemViewModel::new(group, "day".to_owned());

        day.focus_next();

        assert_eq!(group.selected(), None);
    }
}
