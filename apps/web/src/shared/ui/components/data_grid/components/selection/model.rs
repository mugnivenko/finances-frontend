use std::collections::HashSet;
use std::hash::Hash;

use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct DataGridSelectionViewModel<Id: Copy + Eq + Hash + Send + Sync + 'static> {
    row_ids: Signal<Vec<Id>>,
    selected: RwSignal<HashSet<Id>>,
}

impl<Id: Copy + Eq + Hash + Send + Sync + 'static> DataGridSelectionViewModel<Id> {
    #[must_use]
    pub fn new(row_ids: Signal<Vec<Id>>) -> Self {
        Self {
            row_ids,
            selected: RwSignal::new(HashSet::new()),
        }
    }

    #[must_use]
    pub fn is_selected(self, id: Id) -> bool {
        self.selected.with(|selected| selected.contains(&id))
    }

    pub fn set_selected(self, id: Id, selected: bool) {
        self.selected.update(|ids| {
            if selected {
                ids.insert(id);
            } else {
                ids.remove(&id);
            }
        });
    }

    #[must_use]
    pub fn selected_count(self) -> usize {
        self.row_ids.with(|rows| {
            self.selected
                .with(|selected| rows.iter().filter(|id| selected.contains(id)).count())
        })
    }

    #[must_use]
    pub fn all_selected(self) -> bool {
        let rows = self.row_ids.with(Vec::len);
        rows > 0 && self.selected_count() == rows
    }

    pub fn select_all(self, selected: bool) {
        let ids = if selected {
            self.row_ids.with(|rows| rows.iter().copied().collect())
        } else {
            HashSet::new()
        };
        self.selected.set(ids);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;

    #[test]
    fn all_selected_once_every_row_is_selected() {
        let _owner = owner();
        let selection = DataGridSelectionViewModel::new(Signal::stored(vec![1, 2]));
        assert!(!selection.all_selected());

        selection.set_selected(1, true);
        assert!(!selection.all_selected());
        assert_eq!(selection.selected_count(), 1);

        selection.set_selected(2, true);
        assert!(selection.all_selected());
    }

    #[test]
    fn select_all_toggles_every_row() {
        let _owner = owner();
        let selection = DataGridSelectionViewModel::new(Signal::stored(vec![1, 2, 3]));

        selection.select_all(true);
        assert!(selection.is_selected(3));

        selection.select_all(false);
        assert_eq!(selection.selected_count(), 0);
    }

    #[test]
    fn empty_grid_is_never_all_selected() {
        let _owner = owner();
        let selection = DataGridSelectionViewModel::<i32>::new(Signal::stored(Vec::new()));

        selection.select_all(true);

        assert!(!selection.all_selected());
    }
}
