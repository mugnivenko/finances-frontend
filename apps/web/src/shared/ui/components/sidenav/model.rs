use keyboard_types::{Code, Modifiers};
use leptos::prelude::*;

pub struct KeyPress {
    pub code: Code,
    pub modifiers: Modifiers,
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
        self.open.update(|open| *open = !*open);
    }

    #[must_use]
    pub fn handle_key(self, key: &KeyPress) -> bool {
        match key.code {
            Code::KeyB if key.modifiers == Modifiers::CONTROL || key.modifiers == Modifiers::META => {
                self.toggle();
                true
            }
            _ => false,
        }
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
    use crate::shared::lib::testing::owner;

    #[test]
    fn ctrl_b_toggles() {
        let _owner = owner();
        let model = SidenavViewModel::new();

        assert!(model.handle_key(&KeyPress {
            code: Code::KeyB,
            modifiers: Modifiers::CONTROL,
        }));
        assert!(!model.is_open_untracked());
    }

    #[test]
    fn ctrl_shift_b_is_ignored() {
        let _owner = owner();
        let model = SidenavViewModel::new();

        assert!(!model.handle_key(&KeyPress {
            code: Code::KeyB,
            modifiers: Modifiers::CONTROL | Modifiers::SHIFT,
        }));
        assert!(model.is_open_untracked());
    }
}
