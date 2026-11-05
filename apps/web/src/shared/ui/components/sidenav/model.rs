use leptos::prelude::*;

const TOGGLE_CODE: &str = "KeyB";

pub struct KeyPress<'a> {
    pub code: &'a str,
    pub ctrl: bool,
    pub meta: bool,
    pub shift: bool,
    pub alt: bool,
}

#[derive(Clone, Copy)]
pub struct SidenavViewModel {
    open: RwSignal<bool>,
}

impl SidenavViewModel {
    #[must_use]
    pub fn new() -> Self {
        Self { open: RwSignal::new(true) }
    }

    #[must_use]
    pub fn is_open(self) -> bool {
        self.open.get()
    }

    #[must_use]
    pub fn is_open_untracked(self) -> bool {
        self.open.get_untracked()
    }

    pub fn toggle(self) {
        self.open.update(|v| *v = !*v);
    }

    pub fn handle_key(self, key: &KeyPress) -> bool {
        let is_shortcut = (key.ctrl || key.meta) && !key.shift && !key.alt && key.code == TOGGLE_CODE;
        if is_shortcut {
            self.toggle();
        }
        is_shortcut
    }
}

impl Default for SidenavViewModel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctrl(code: &str) -> KeyPress<'_> {
        KeyPress {
            code,
            ctrl: true,
            meta: false,
            shift: false,
            alt: false,
        }
    }

    #[test]
    fn ctrl_b_toggles() {
        let model = SidenavViewModel::new();

        assert!(model.handle_key(&ctrl("KeyB")));
        assert!(!model.is_open_untracked());
    }

    #[test]
    fn ctrl_shift_b_is_ignored() {
        let model = SidenavViewModel::new();

        assert!(!model.handle_key(&KeyPress {
            shift: true,
            ..ctrl("KeyB")
        }));
        assert!(model.is_open_untracked());
    }
}
