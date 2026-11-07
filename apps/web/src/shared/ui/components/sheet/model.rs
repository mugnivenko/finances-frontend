use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum CloseButton {
    #[default]
    Shown,
    Hidden,
}

#[derive(Clone, Copy, Default)]
pub struct SheetOptions {
    pub close_button: CloseButton,
}

#[derive(Clone, Copy)]
pub struct SheetViewModel {
    open: RwSignal<bool>,
    options: SheetOptions,
}

impl SheetViewModel {
    #[must_use]
    pub fn new(options: SheetOptions) -> Self {
        Self {
            open: RwSignal::new(false),
            options,
        }
    }

    #[must_use]
    pub fn hides_close_button(self) -> bool {
        self.options.close_button == CloseButton::Hidden
    }

    #[must_use]
    pub fn is_open(self) -> bool {
        self.open.get()
    }

    #[must_use]
    pub fn is_closed(self) -> bool {
        !self.open.get()
    }

    #[must_use]
    pub fn is_open_untracked(self) -> bool {
        self.open.get_untracked()
    }

    pub fn open(self) {
        self.open.set(true);
    }

    pub fn close(self) {
        self.open.set(false);
    }
}

impl Default for SheetViewModel {
    fn default() -> Self {
        Self::new(SheetOptions::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;

    #[test]
    fn starts_closed() {
        let _owner = owner();
        let model = SheetViewModel::default();

        assert!(!model.is_open_untracked());
    }

    #[test]
    fn open_and_close() {
        let _owner = owner();
        let model = SheetViewModel::default();

        model.open();
        assert!(model.is_open_untracked());

        model.close();
        assert!(!model.is_open_untracked());
    }

    #[test]
    fn shows_close_button_by_default() {
        let _owner = owner();
        let model = SheetViewModel::default();

        assert!(!model.hides_close_button());
    }

    #[test]
    fn hides_close_button_when_hidden() {
        let _owner = owner();
        let model = SheetViewModel::new(SheetOptions {
            close_button: CloseButton::Hidden,
        });

        assert!(model.hides_close_button());
    }
}
