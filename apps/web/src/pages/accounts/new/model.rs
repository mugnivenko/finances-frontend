use leptos::prelude::*;

#[derive(Clone, Default)]
pub struct NewAccountForm;

#[derive(Clone, Copy)]
pub struct NewAccountViewModel {
    form: RwSignal<NewAccountForm>,
}

impl NewAccountViewModel {
    #[must_use]
    pub fn new() -> Self {
        Self {
            form: RwSignal::new(NewAccountForm),
        }
    }

    #[must_use]
    pub fn form(self) -> NewAccountForm {
        self.form.get()
    }
}

impl Default for NewAccountViewModel {
    fn default() -> Self {
        Self::new()
    }
}
