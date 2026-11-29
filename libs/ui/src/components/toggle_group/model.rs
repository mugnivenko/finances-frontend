use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum ToggleGroupVariant {
    #[default]
    Default,
    Outline,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum ToggleGroupOrientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToggleGroupValue {
    pub value: String,
    pub disabled: bool,
}

#[derive(Clone, Copy)]
pub struct ToggleGroupOptions {
    pub variant: ToggleGroupVariant,
    pub orientation: ToggleGroupOrientation,
    pub spacing: i32,
    pub disabled: bool,
}

impl Default for ToggleGroupOptions {
    fn default() -> Self {
        Self {
            variant: ToggleGroupVariant::default(),
            orientation: ToggleGroupOrientation::default(),
            spacing: 1,
            disabled: false,
        }
    }
}

#[derive(Clone, Copy)]
pub struct ToggleGroupViewModel {
    options: ToggleGroupOptions,
    values: StoredValue<Vec<ToggleGroupValue>>,
    value: Signal<Option<String>>,
    on_change: Callback<String>,
    active: RwSignal<Option<String>>,
}

impl ToggleGroupViewModel {
    #[must_use]
    pub fn new(
        values: Vec<ToggleGroupValue>,
        options: ToggleGroupOptions,
        value: Signal<Option<String>>,
        on_change: Callback<String>,
    ) -> Self {
        Self {
            options,
            values: StoredValue::new(values),
            value,
            on_change,
            active: RwSignal::new(None),
        }
    }

    #[must_use]
    #[allow(dead_code)]
    pub fn selected(self) -> Option<String> {
        self.value.get()
    }

    #[must_use]
    pub fn is_selected(self, value: &str) -> bool {
        self.value.with(|selected| selected.as_deref() == Some(value))
    }

    #[must_use]
    pub fn contains(self, value: &str) -> bool {
        self.values.with_value(|values| values.iter().any(|entry| entry.value == value))
    }

    #[must_use]
    pub fn is_disabled(self, value: &str) -> bool {
        self.options.disabled || self.values.with_value(|values| values.iter().any(|entry| entry.value == value && entry.disabled))
    }

    pub fn select(self, value: String) {
        if self.is_disabled(&value) {
            return;
        }
        if !self.value.with_untracked(|selected| selected.as_deref() == Some(value.as_str())) {
            self.on_change.run(value.clone());
        }
        self.active.set(Some(value));
    }

    #[must_use]
    pub fn is_tab_stop(self, value: &str) -> bool {
        let enabled = self.enabled();
        let known = |candidate: Option<String>| candidate.filter(|candidate| enabled.contains(candidate));
        let stop = known(self.active.get())
            .or_else(|| known(self.value.get()))
            .or_else(|| enabled.first().cloned());
        stop.as_deref() == Some(value)
    }

    #[must_use]
    pub fn is_focused(self, value: &str) -> bool {
        self.active.with(|active| active.as_deref() == Some(value))
    }

    pub fn focus(self, value: String) {
        self.active.set(Some(value));
    }

    pub fn focus_next(self, from: &str) {
        self.step(from, true);
    }

    pub fn focus_previous(self, from: &str) {
        self.step(from, false);
    }

    pub fn focus_first(self) {
        self.active.set(self.enabled().first().cloned());
    }

    pub fn focus_last(self) {
        self.active.set(self.enabled().last().cloned());
    }

    fn enabled(self) -> Vec<String> {
        if self.options.disabled {
            return Vec::new();
        }
        self.values.with_value(|values| values.iter().filter(|entry| !entry.disabled).map(|entry| entry.value.clone()).collect())
    }

    fn step(self, from: &str, forward: bool) {
        let enabled = self.enabled();
        let Some(index) = enabled.iter().position(|value| value == from) else {
            return;
        };
        let count = enabled.len();
        let next = if forward { (index + 1) % count } else { (index + count - 1) % count };
        self.active.set(enabled.get(next).cloned());
    }

    #[must_use]
    pub fn variant(self) -> ToggleGroupVariant {
        self.options.variant
    }

    #[must_use]
    pub fn orientation(self) -> ToggleGroupOrientation {
        self.options.orientation
    }

    #[must_use]
    pub fn is_grouped(self) -> bool {
        self.options.spacing == 0
    }

    #[must_use]
    pub fn spacing(self) -> i32 {
        self.options.spacing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::owner;

    fn entries(values: &[&str], disabled: &[&str]) -> Vec<ToggleGroupValue> {
        values
            .iter()
            .map(|value| ToggleGroupValue {
                value: (*value).to_owned(),
                disabled: disabled.contains(value),
            })
            .collect()
    }

    fn controlled(values: Vec<ToggleGroupValue>, options: ToggleGroupOptions) -> ToggleGroupViewModel {
        let value = RwSignal::new(None);
        ToggleGroupViewModel::new(values, options, value.into(), Callback::new(move |next| value.set(Some(next))))
    }

    fn group(values: &[&str]) -> ToggleGroupViewModel {
        controlled(entries(values, &[]), ToggleGroupOptions::default())
    }

    fn group_with_disabled(values: &[&str], disabled: &[&str]) -> ToggleGroupViewModel {
        controlled(entries(values, disabled), ToggleGroupOptions::default())
    }

    fn disabled_group(values: &[&str]) -> ToggleGroupViewModel {
        controlled(
            entries(values, &[]),
            ToggleGroupOptions {
                disabled: true,
                ..ToggleGroupOptions::default()
            },
        )
    }

    #[test]
    fn starts_with_nothing_selected() {
        let _owner = owner();

        let model = group(&["day", "week"]);

        assert_eq!(model.selected(), None);
    }

    #[test]
    fn shows_value_from_consumer() {
        let _owner = owner();
        let value = RwSignal::new(Some("week".to_owned()));

        let model = ToggleGroupViewModel::new(Vec::new(), ToggleGroupOptions::default(), value.into(), Callback::new(|_| {}));

        assert!(model.is_selected("week"));
    }

    #[test]
    fn select_only_requests_change() {
        let _owner = owner();
        let requested = RwSignal::new(None);
        let model = ToggleGroupViewModel::new(
            entries(&["week"], &[]),
            ToggleGroupOptions::default(),
            Signal::stored(None),
            Callback::new(move |next| requested.set(Some(next))),
        );

        model.select("week".to_owned());

        assert_eq!(requested.get_untracked(), Some("week".to_owned()));
        assert_eq!(model.selected(), None);
    }

    #[test]
    fn selecting_selected_item_requests_nothing() {
        let _owner = owner();
        let calls = RwSignal::new(0);
        let model = ToggleGroupViewModel::new(
            entries(&["week"], &[]),
            ToggleGroupOptions::default(),
            Signal::stored(Some("week".to_owned())),
            Callback::new(move |_| calls.update(|calls| *calls += 1)),
        );

        model.select("week".to_owned());

        assert_eq!(calls.get_untracked(), 0);
    }

    #[test]
    fn selecting_replaces_previous_value() {
        let _owner = owner();
        let model = group(&["day", "week"]);

        model.select("day".to_owned());
        model.select("week".to_owned());

        assert_eq!(model.selected(), Some("week".to_owned()));
    }

    #[test]
    fn selecting_makes_item_active() {
        let _owner = owner();
        let model = group(&["day", "week"]);

        model.select("week".to_owned());

        assert!(model.is_focused("week"));
    }

    #[test]
    fn first_item_is_tab_stop_when_nothing_selected() {
        let _owner = owner();
        let model = group(&["day", "week", "month"]);

        assert!(model.is_tab_stop("day"));
        assert!(!model.is_tab_stop("week"));
        assert!(!model.is_tab_stop("month"));
    }

    #[test]
    fn selected_item_is_tab_stop() {
        let _owner = owner();
        let model = group(&["day", "week", "month"]);

        model.select("week".to_owned());

        assert!(!model.is_tab_stop("day"));
        assert!(model.is_tab_stop("week"));
        assert!(!model.is_tab_stop("month"));
    }

    #[test]
    fn focusing_makes_item_active() {
        let _owner = owner();
        let model = group(&["day", "week"]);

        model.focus("week".to_owned());

        assert!(model.is_focused("week"));
    }

    #[test]
    fn focusing_leaves_selection() {
        let _owner = owner();
        let model = group(&["day", "week"]);

        model.focus("week".to_owned());

        assert_eq!(model.selected(), None);
    }

    #[test]
    fn next_wraps_to_first_without_selecting() {
        let _owner = owner();
        let model = group(&["day", "week", "month"]);
        model.select("month".to_owned());

        model.focus_next("month");

        assert!(model.is_focused("day"));
        assert_eq!(model.selected(), Some("month".to_owned()));
    }

    #[test]
    fn previous_wraps_to_last_without_selecting() {
        let _owner = owner();
        let model = group(&["day", "week", "month"]);

        model.focus_previous("day");

        assert!(model.is_focused("month"));
        assert_eq!(model.selected(), None);
    }

    #[test]
    fn last_jumps_to_end() {
        let _owner = owner();
        let model = group(&["day", "week", "month"]);

        model.focus_last();

        assert!(model.is_focused("month"));
    }

    #[test]
    fn first_jumps_to_start() {
        let _owner = owner();
        let model = group(&["day", "week", "month"]);
        model.focus_last();

        model.focus_first();

        assert!(model.is_focused("day"));
    }

    #[test]
    fn last_leaves_selection() {
        let _owner = owner();
        let model = group(&["day", "week", "month"]);
        model.select("week".to_owned());

        model.focus_last();

        assert_eq!(model.selected(), Some("week".to_owned()));
    }

    #[test]
    fn first_leaves_selection() {
        let _owner = owner();
        let model = group(&["day", "week", "month"]);
        model.select("week".to_owned());

        model.focus_first();

        assert_eq!(model.selected(), Some("week".to_owned()));
    }

    #[test]
    fn unknown_active_falls_back_to_selected_tab_stop() {
        let _owner = owner();
        let model = group(&["day", "week", "month"]);
        model.select("week".to_owned());

        model.focus("year".to_owned());

        assert!(model.is_tab_stop("week"));
    }

    #[test]
    fn active_item_is_tab_stop_over_selected() {
        let _owner = owner();
        let model = group(&["day", "week", "month"]);
        model.select("week".to_owned());

        model.focus_next("week");

        assert!(!model.is_tab_stop("day"));
        assert!(!model.is_tab_stop("week"));
        assert!(model.is_tab_stop("month"));
    }

    #[test]
    fn contains_listed_value() {
        let _owner = owner();

        let model = group(&["day", "week"]);

        assert!(model.contains("week"));
    }

    #[test]
    fn does_not_contain_unlisted_value() {
        let _owner = owner();

        let model = group(&["day", "week"]);

        assert!(!model.contains("year"));
    }

    #[test]
    fn disabled_item_is_reported() {
        let _owner = owner();

        let model = group_with_disabled(&["day", "week"], &["week"]);

        assert!(model.is_disabled("week"));
        assert!(!model.is_disabled("day"));
    }

    #[test]
    fn disabled_group_disables_every_item() {
        let _owner = owner();

        let model = disabled_group(&["day", "week"]);

        assert!(model.is_disabled("day"));
        assert!(model.is_disabled("week"));
    }

    #[test]
    fn disabled_item_ignores_select() {
        let _owner = owner();
        let model = group_with_disabled(&["day", "week"], &["week"]);

        model.select("week".to_owned());

        assert_eq!(model.selected(), None);
    }

    #[test]
    fn disabled_group_ignores_select() {
        let _owner = owner();
        let model = disabled_group(&["day", "week"]);

        model.select("week".to_owned());

        assert_eq!(model.selected(), None);
    }

    #[test]
    fn tab_stop_skips_disabled_first_item() {
        let _owner = owner();

        let model = group_with_disabled(&["day", "week"], &["day"]);

        assert!(!model.is_tab_stop("day"));
        assert!(model.is_tab_stop("week"));
    }

    #[test]
    fn next_skips_disabled_item() {
        let _owner = owner();
        let model = group_with_disabled(&["day", "week", "month"], &["week"]);

        model.focus_next("day");

        assert!(model.is_focused("month"));
    }

    #[test]
    fn previous_skips_disabled_item() {
        let _owner = owner();
        let model = group_with_disabled(&["day", "week", "month"], &["week"]);

        model.focus_previous("month");

        assert!(model.is_focused("day"));
    }

    #[test]
    fn first_skips_disabled_item() {
        let _owner = owner();
        let model = group_with_disabled(&["day", "week", "month"], &["day"]);

        model.focus_first();

        assert!(model.is_focused("week"));
    }

    #[test]
    fn last_skips_disabled_item() {
        let _owner = owner();
        let model = group_with_disabled(&["day", "week", "month"], &["month"]);

        model.focus_last();

        assert!(model.is_focused("week"));
    }

    #[test]
    fn defaults_to_spaced_horizontal_items() {
        let _owner = owner();
        let model = group(&[]);

        assert_eq!(model.spacing(), 1);
        assert!(!model.is_grouped());
        assert_eq!(model.orientation(), ToggleGroupOrientation::Horizontal);
        assert_eq!(model.variant(), ToggleGroupVariant::Default);
    }

    #[test]
    fn zero_spacing_groups_items() {
        let _owner = owner();
        let model = controlled(
            Vec::new(),
            ToggleGroupOptions {
                spacing: 0,
                ..ToggleGroupOptions::default()
            },
        );

        let grouped = model.is_grouped();

        assert!(grouped);
    }
}
