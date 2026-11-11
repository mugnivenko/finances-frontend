use std::collections::{HashMap, HashSet};

use leptos::prelude::*;

use super::components::DataGridColumn;

pub const SELECT_COLUMN_WIDTH: i32 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortDirection {
    #[default]
    None,
    Asc,
    Desc,
}

pub struct DataGridOptions {
    pub id: String,
    pub selection: bool,
}

#[derive(Clone, Copy)]
pub struct DataGridViewModel<C: DataGridColumn> {
    id: StoredValue<String>,
    selection: bool,
    pinned: RwSignal<HashSet<C>>,
    visible: RwSignal<HashSet<C>>,
    sorts: StoredValue<HashMap<C, RwSignal<SortDirection>>>,
}

impl<C: DataGridColumn> DataGridViewModel<C> {
    #[must_use]
    pub fn new(options: DataGridOptions) -> Self {
        let columns = C::pinnable_columns().iter().map(|(column, _)| *column);

        Self {
            id: StoredValue::new(options.id),
            selection: options.selection,
            pinned: RwSignal::new(HashSet::new()),
            visible: RwSignal::new(columns.clone().collect()),
            sorts: StoredValue::new(columns.map(|column| (column, RwSignal::new(SortDirection::None))).collect()),
        }
    }

    #[must_use]
    pub fn id(self) -> String {
        self.id.get_value()
    }

    #[must_use]
    pub fn has_selection(self) -> bool {
        self.selection
    }

    #[must_use]
    pub fn menu_id(self, column: C, pinned: bool) -> String {
        let placement = if pinned { "pinned" } else { "scrolling" };
        format!("{}-{}-{placement}-menu", self.id(), column.name())
    }

    #[must_use]
    pub fn is_pinned(self, column: C) -> bool {
        self.pinned.with(|pinned| pinned.contains(&column))
    }

    pub fn pin(self, column: C) {
        self.pinned.update(|pinned| {
            pinned.insert(column);
        });
    }

    pub fn unpin(self, column: C) {
        self.pinned.update(|pinned| {
            pinned.remove(&column);
        });
    }

    #[must_use]
    pub fn is_visible(self, column: C) -> bool {
        self.visible.with(|visible| visible.contains(&column))
    }

    pub fn hide(self, column: C) {
        if column.is_disabled() {
            return;
        }
        self.visible.update(|visible| {
            visible.remove(&column);
        });
    }

    pub fn show(self, column: C) {
        self.visible.update(|visible| {
            visible.insert(column);
        });
    }

    #[must_use]
    pub fn is_scrolling(self, column: C) -> bool {
        !self.is_pinned(column) && self.is_visible(column)
    }

    #[must_use]
    pub fn pinned_visible_columns(self) -> Vec<(C, i32)> {
        C::pinnable_columns()
            .iter()
            .filter(|(column, _)| self.is_pinned(*column) && self.is_visible(*column))
            .copied()
            .collect()
    }

    #[must_use]
    pub fn left_position(self, column: C) -> i32 {
        let pinned_before: i32 = C::pinnable_columns()
            .iter()
            .take_while(|(candidate, _)| *candidate != column)
            .filter(|(candidate, _)| self.is_pinned(*candidate))
            .map(|(_, width)| width)
            .sum();
        let selection_width = if self.selection { SELECT_COLUMN_WIDTH } else { 0 };
        pinned_before + selection_width
    }

    #[must_use]
    pub fn sort(self, column: C) -> Option<RwSignal<SortDirection>> {
        self.sorts.with_value(|sorts| sorts.get(&column).copied())
    }

    #[must_use]
    pub fn active_sort(self) -> Option<(C, SortDirection)> {
        C::pinnable_columns().iter().find_map(|(column, _)| {
            let direction = self.sort(*column)?.get();
            (direction != SortDirection::None).then_some((*column, direction))
        })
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
        Kind,
        Currency,
    }

    impl AsRef<str> for Column {
        fn as_ref(&self) -> &'static str {
            match self {
                Self::Name => "Name",
                Self::Kind => "Kind",
                Self::Currency => "Currency",
            }
        }
    }

    impl PinnableColumn for Column {
        fn pinnable_columns() -> &'static [(Self, i32)] {
            &[(Self::Name, 200), (Self::Kind, 120), (Self::Currency, 100)]
        }
    }

    impl DataGridColumn for Column {
        fn colindex(self) -> i32 {
            self as i32 + 2
        }

        fn is_disabled(self) -> bool {
            self == Self::Name
        }
    }

    fn grid(selection: bool) -> DataGridViewModel<Column> {
        DataGridViewModel::new(DataGridOptions {
            id: "accounts".to_owned(),
            selection,
        })
    }

    #[test]
    fn pinned_columns_start_at_edge_without_selection() {
        let _owner = owner();
        let grid = grid(false);
        grid.pin(Column::Name);
        grid.pin(Column::Currency);

        assert!(!grid.has_selection());
        assert_eq!(grid.left_position(Column::Name), 0);
        assert_eq!(grid.left_position(Column::Currency), 200);
    }

    #[test]
    fn pinned_columns_offset_after_select_column() {
        let _owner = owner();
        let grid = grid(true);
        grid.pin(Column::Name);
        grid.pin(Column::Currency);

        assert_eq!(grid.left_position(Column::Name), SELECT_COLUMN_WIDTH);
        assert_eq!(grid.left_position(Column::Currency), SELECT_COLUMN_WIDTH + 200);
        assert_eq!(grid.pinned_visible_columns(), vec![(Column::Name, 200), (Column::Currency, 100)]);
        assert!(!grid.is_scrolling(Column::Name));
    }

    #[test]
    fn disabled_columns_cannot_be_hidden() {
        let _owner = owner();
        let grid = grid(true);

        grid.hide(Column::Name);
        grid.hide(Column::Kind);

        assert!(grid.is_visible(Column::Name));
        assert!(!grid.is_visible(Column::Kind));

        grid.show(Column::Kind);
        assert!(grid.is_visible(Column::Kind));
    }

    #[test]
    fn active_sort_reports_first_sorted_column() {
        let _owner = owner();
        let grid = grid(true);
        assert_eq!(grid.active_sort(), None);

        grid.sort(Column::Kind).unwrap().set(SortDirection::Desc);

        assert_eq!(grid.active_sort(), Some((Column::Kind, SortDirection::Desc)));
    }

    #[test]
    fn menu_ids_are_unique_per_placement() {
        let _owner = owner();
        let grid = grid(true);

        assert_ne!(grid.menu_id(Column::Kind, true), grid.menu_id(Column::Kind, false));
    }
}
