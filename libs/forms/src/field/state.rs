use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct FieldNodeState {
    name: StoredValue<String>,
    label: StoredValue<String>,
    self_touched: RwSignal<bool>,
    self_dirty: RwSignal<bool>,
}

impl FieldNodeState {
    #[must_use]
    pub fn new(name: String, label: String) -> Self {
        Self {
            name: StoredValue::new(name),
            label: StoredValue::new(label),
            self_touched: RwSignal::new(false),
            self_dirty: RwSignal::new(false),
        }
    }

    #[must_use]
    pub fn name(self) -> String {
        self.name.get_value()
    }

    #[must_use]
    pub fn label(self) -> String {
        self.label.get_value()
    }

    #[must_use]
    pub fn self_touched(self) -> bool {
        self.self_touched.get()
    }

    #[must_use]
    pub fn self_dirty(self) -> bool {
        self.self_dirty.get()
    }

    pub fn mark_as_touched(self) {
        self.self_touched.set(true);
    }

    pub fn mark_as_untouched(self) {
        self.self_touched.set(false);
    }

    pub fn mark_as_dirty(self) {
        self.self_dirty.set(true);
    }

    pub fn mark_as_pristine(self) {
        self.self_dirty.set(false);
    }
}
