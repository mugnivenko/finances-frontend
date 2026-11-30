use std::fmt::Display;
use std::str::FromStr;

use derive_where::derive_where;
use leptos::prelude::*;

#[derive_where(Clone, Copy)]
pub struct NumberInputViewModel<T: Send + Sync + 'static> {
    value: Signal<Option<T>>,
    on_change: Callback<Option<T>>,
    disabled: Signal<bool>,
    readonly: Signal<bool>,
}

impl<T> NumberInputViewModel<T>
where
    T: FromStr + Display + PartialEq + Send + Sync + 'static,
{
    #[must_use]
    pub fn new(value: Signal<Option<T>>, on_change: Callback<Option<T>>, disabled: Signal<bool>, readonly: Signal<bool>) -> Self {
        Self {
            value,
            on_change,
            disabled,
            readonly,
        }
    }

    #[must_use]
    pub fn text(self) -> String {
        self.value
            .with(|value| value.as_ref().map_or_else(String::new, ToString::to_string))
    }

    #[must_use]
    pub fn is_disabled(self) -> bool {
        self.disabled.get()
    }

    #[must_use]
    pub fn is_readonly(self) -> bool {
        self.readonly.get()
    }

    pub fn change(self, text: &str) {
        if self.disabled.get_untracked() || self.readonly.get_untracked() {
            return;
        }
        let next = text.trim().parse::<T>().ok();
        if self.value.with_untracked(|value| *value != next) {
            self.on_change.run(next);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::owner;
    use fake::faker::lorem::en::Word;
    use fake::{Fake, Faker};

    #[derive(Default)]
    struct Setup {
        value: Option<i64>,
        disabled: bool,
        readonly: bool,
    }

    fn number(setup: &Setup) -> (NumberInputViewModel<i64>, RwSignal<Vec<Option<i64>>>) {
        let requested = RwSignal::new(Vec::new());
        let model = NumberInputViewModel::new(
            Signal::stored(setup.value),
            Callback::new(move |next| requested.update(|requested| requested.push(next))),
            Signal::stored(setup.disabled),
            Signal::stored(setup.readonly),
        );
        (model, requested)
    }

    #[test]
    fn empty_value_is_empty_text() {
        let _owner = owner();
        let (model, _) = number(&Setup::default());

        let shown = model.text();

        assert_eq!(shown, "");
    }

    #[test]
    fn value_is_text() {
        let _owner = owner();
        let value = Faker.fake::<i64>();
        let (model, _) = number(&Setup {
            value: Some(value),
            ..Setup::default()
        });

        let shown = model.text();

        assert_eq!(shown, value.to_string());
    }

    #[test]
    fn state_is_exposed() {
        let _owner = owner();
        let (disabled, readonly) = (Faker.fake::<bool>(), Faker.fake::<bool>());
        let (model, _) = number(&Setup {
            disabled,
            readonly,
            ..Setup::default()
        });

        let state = (model.is_disabled(), model.is_readonly());

        assert_eq!(state, (disabled, readonly));
    }

    #[test]
    fn change_requests_parsed_value() {
        let _owner = owner();
        let typed = Faker.fake::<i64>();
        let (model, requested) = number(&Setup::default());

        model.change(&typed.to_string());

        assert_eq!(requested.get_untracked(), vec![Some(typed)]);
    }

    #[test]
    fn invalid_text_requests_none() {
        let _owner = owner();
        let (model, requested) = number(&Setup {
            value: Some(Faker.fake::<i64>()),
            ..Setup::default()
        });

        model.change(&Word().fake::<String>());

        assert_eq!(requested.get_untracked(), vec![None]);
    }

    #[test]
    fn cleared_input_requests_none() {
        let _owner = owner();
        let (model, requested) = number(&Setup {
            value: Some(Faker.fake::<i64>()),
            ..Setup::default()
        });

        model.change("");

        assert_eq!(requested.get_untracked(), vec![None]);
    }

    #[test]
    fn same_value_requests_nothing() {
        let _owner = owner();
        let value = Faker.fake::<i64>();
        let (model, requested) = number(&Setup {
            value: Some(value),
            ..Setup::default()
        });

        model.change(&value.to_string());

        assert_eq!(requested.get_untracked(), Vec::<Option<i64>>::new());
    }

    #[test]
    fn disabled_change_requests_nothing() {
        let _owner = owner();
        let (model, requested) = number(&Setup {
            disabled: true,
            ..Setup::default()
        });

        model.change(&Faker.fake::<i64>().to_string());

        assert_eq!(requested.get_untracked(), Vec::<Option<i64>>::new());
    }

    #[test]
    fn readonly_change_requests_nothing() {
        let _owner = owner();
        let (model, requested) = number(&Setup {
            readonly: true,
            ..Setup::default()
        });

        model.change(&Faker.fake::<i64>().to_string());

        assert_eq!(requested.get_untracked(), Vec::<Option<i64>>::new());
    }
}
