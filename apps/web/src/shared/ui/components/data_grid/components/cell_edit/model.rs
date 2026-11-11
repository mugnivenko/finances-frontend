use keyboard_types::Code;
use leptos::prelude::*;

use crate::shared::ui::DataGridColumn;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CellEditKey<C> {
    Saved(usize, C, String),
    Cancelled,
    Ignored,
}

#[derive(Clone, Copy)]
pub struct CellEditViewModel<C: DataGridColumn> {
    editing: RwSignal<Option<(usize, C)>>,
    value: RwSignal<String>,
}

impl<C: DataGridColumn> CellEditViewModel<C> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            editing: RwSignal::new(None),
            value: RwSignal::new(String::new()),
        }
    }

    #[must_use]
    pub fn is_editing(self, row: usize, column: C) -> bool {
        self.editing.get() == Some((row, column))
    }

    #[must_use]
    pub fn value(self) -> String {
        self.value.get()
    }

    pub fn set_value(self, value: String) {
        self.value.set(value);
    }

    pub fn start(self, row: usize, column: C, value: String) {
        self.value.set(value);
        self.editing.set(Some((row, column)));
    }

    pub fn finish(self) -> Option<(usize, C, String)> {
        let (row, column) = self.editing.get_untracked()?;
        self.editing.set(None);
        Some((row, column, self.value.get_untracked()))
    }

    pub fn cancel(self) {
        self.editing.set(None);
    }

    #[must_use]
    pub fn handle_key(self, code: Code) -> CellEditKey<C> {
        match code {
            Code::Enter | Code::NumpadEnter => match self.finish() {
                Some((row, column, value)) => CellEditKey::Saved(row, column, value),
                None => CellEditKey::Ignored,
            },
            Code::Escape if self.editing.get_untracked().is_some() => {
                self.cancel();
                CellEditKey::Cancelled
            }
            _ => CellEditKey::Ignored,
        }
    }
}

impl<C: DataGridColumn> Default for CellEditViewModel<C> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;
    use crate::shared::ui::PinnableColumn;

    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
    enum Column {
        Name,
    }

    impl AsRef<str> for Column {
        fn as_ref(&self) -> &'static str {
            "Name"
        }
    }

    impl PinnableColumn for Column {
        fn pinnable_columns() -> &'static [(Self, i32)] {
            &[(Self::Name, 200)]
        }
    }

    impl DataGridColumn for Column {
        fn colindex(self) -> i32 {
            2
        }
    }

    #[test]
    fn finishing_returns_edited_value_once() {
        let _owner = owner();
        let edit = CellEditViewModel::<Column>::new();

        edit.start(3, Column::Name, "Cash".to_owned());
        assert!(edit.is_editing(3, Column::Name));
        edit.set_value("Wallet".to_owned());

        assert_eq!(edit.finish(), Some((3, Column::Name, "Wallet".to_owned())));
        assert!(!edit.is_editing(3, Column::Name));
        assert_eq!(edit.finish(), None);
    }

    #[test]
    fn enter_saves_and_escape_cancels() {
        let _owner = owner();
        let edit = CellEditViewModel::<Column>::new();

        edit.start(1, Column::Name, "Cash".to_owned());
        assert_eq!(edit.handle_key(Code::Enter), CellEditKey::Saved(1, Column::Name, "Cash".to_owned()));
        assert_eq!(edit.handle_key(Code::Enter), CellEditKey::Ignored);

        edit.start(1, Column::Name, "Cash".to_owned());
        assert_eq!(edit.handle_key(Code::KeyA), CellEditKey::Ignored);
        assert_eq!(edit.handle_key(Code::Escape), CellEditKey::Cancelled);
        assert_eq!(edit.handle_key(Code::Escape), CellEditKey::Ignored);
    }

    #[test]
    fn cancelling_discards_edit() {
        let _owner = owner();
        let edit = CellEditViewModel::<Column>::new();
        edit.start(0, Column::Name, "Cash".to_owned());

        edit.cancel();

        assert_eq!(edit.finish(), None);
    }
}
