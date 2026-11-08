use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct DisclosureViewModel {
    id: StoredValue<String>,
    open: RwSignal<bool>,
}

impl DisclosureViewModel {
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: StoredValue::new(id.into()),
            open: RwSignal::new(false),
        }
    }

    #[must_use]
    pub fn id(self) -> String {
        self.id.get_value()
    }

    #[must_use]
    pub fn is_open(self) -> bool {
        self.open.get()
    }

    pub fn handle_toggle(self, new_state: &str) {
        self.open.set(new_state == "open");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;

    #[test]
    fn follows_toggle_state() {
        let _owner = owner();
        let disclosure = DisclosureViewModel::new("disclosure");
        assert!(!disclosure.is_open());

        disclosure.handle_toggle("open");
        assert!(disclosure.is_open());

        disclosure.handle_toggle("closed");
        assert!(!disclosure.is_open());
    }
}
