use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct InputViewModel {
    value: Signal<String>,
    on_change: Option<Callback<String>>,
    disabled: Signal<bool>,
    readonly: Signal<bool>,
}

impl InputViewModel {
    #[must_use]
    pub fn new(
        value: Signal<String>,
        on_change: Option<Callback<String>>,
        disabled: Signal<bool>,
        readonly: Signal<bool>,
    ) -> Self {
        Self {
            value,
            on_change,
            disabled,
            readonly,
        }
    }

    #[must_use]
    pub fn text(self) -> String {
        self.value.get()
    }

    #[must_use]
    pub fn is_disabled(self) -> bool {
        self.disabled.get()
    }

    #[must_use]
    pub fn is_readonly(self) -> bool {
        self.readonly.get()
    }

    pub fn change(self, text: String) {
        let Some(on_change) = self.on_change else {
            return;
        };
        if self.disabled.get_untracked() || self.readonly.get_untracked() {
            return;
        }
        if self.value.with_untracked(|value| *value != text) {
            on_change.run(text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::owner;
    use fake::faker::lorem::en::Word;
    use fake::{Fake, Faker};

    fn word() -> String {
        Word().fake()
    }

    #[derive(Default)]
    struct Setup {
        value: String,
        disabled: bool,
        readonly: bool,
    }

    fn input(setup: Setup) -> (InputViewModel, RwSignal<Vec<String>>) {
        let requested = RwSignal::new(Vec::new());
        let model = InputViewModel::new(
            Signal::stored(setup.value),
            Some(Callback::new(move |next| requested.update(|requested| requested.push(next)))),
            Signal::stored(setup.disabled),
            Signal::stored(setup.readonly),
        );
        (model, requested)
    }

    #[test]
    fn value_is_text() {
        let _owner = owner();
        let value = word();
        let (model, _) = input(Setup { value: value.clone(), ..Setup::default() });

        let shown = model.text();

        assert_eq!(shown, value);
    }

    #[test]
    fn state_is_exposed() {
        let _owner = owner();
        let (disabled, readonly) = (Faker.fake::<bool>(), Faker.fake::<bool>());
        let (model, _) = input(Setup { disabled, readonly, ..Setup::default() });

        let state = (model.is_disabled(), model.is_readonly());

        assert_eq!(state, (disabled, readonly));
    }

    #[test]
    fn change_requests_text() {
        let _owner = owner();
        let typed = word();
        let (model, requested) = input(Setup::default());

        model.change(typed.clone());

        assert_eq!(requested.get_untracked(), vec![typed]);
    }

    #[test]
    fn same_text_requests_nothing() {
        let _owner = owner();
        let value = word();
        let (model, requested) = input(Setup { value: value.clone(), ..Setup::default() });

        model.change(value);

        assert_eq!(requested.get_untracked(), Vec::<String>::new());
    }

    #[test]
    fn disabled_change_requests_nothing() {
        let _owner = owner();
        let (model, requested) = input(Setup { disabled: true, ..Setup::default() });

        model.change(word());

        assert_eq!(requested.get_untracked(), Vec::<String>::new());
    }

    #[test]
    fn readonly_change_requests_nothing() {
        let _owner = owner();
        let (model, requested) = input(Setup { readonly: true, ..Setup::default() });

        model.change(word());

        assert_eq!(requested.get_untracked(), Vec::<String>::new());
    }

    #[test]
    fn change_without_callback_is_ignored() {
        let _owner = owner();
        let model = InputViewModel::new(
            Signal::stored(String::new()),
            None,
            Signal::stored(false),
            Signal::stored(false),
        );

        model.change(word());

        assert_eq!(model.text(), "");
    }
}
