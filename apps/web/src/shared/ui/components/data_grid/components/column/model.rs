use std::cmp::Ordering;
use std::hash::Hash;

use heck::ToKebabCase;
use leptos::prelude::*;

use crate::shared::ui::{DataGridViewModel, SortDirection};

pub const DEFAULT_COLUMN_WIDTH: i32 = 150;

pub trait PinnableColumn: Eq + Hash + Copy + Send + Sync + 'static {
    fn pinnable_columns() -> &'static [(Self, i32)];

    fn width(self) -> i32 {
        Self::pinnable_columns()
            .iter()
            .find(|(candidate, _)| *candidate == self)
            .map_or(DEFAULT_COLUMN_WIDTH, |(_, width)| *width)
    }
}

pub trait SortableColumn<R>: Copy {
    fn compare(self, first: &R, second: &R) -> Option<Ordering>;

    fn sort_rows(self, rows: &mut [R], direction: SortDirection) {
        match direction {
            SortDirection::None => {}
            SortDirection::Asc => rows.sort_by(|first, second| self.compare(first, second).unwrap_or(Ordering::Equal)),
            SortDirection::Desc => rows.sort_by(|first, second| self.compare(second, first).unwrap_or(Ordering::Equal)),
        }
    }
}

pub trait DataGridColumn: PinnableColumn + AsRef<str> {
    fn colindex(self) -> i32;

    fn is_disabled(self) -> bool {
        false
    }

    fn name(self) -> String {
        self.as_ref().to_kebab_case()
    }
}

#[derive(Clone, Copy)]
pub struct DataGridColumnViewModel<C: DataGridColumn> {
    grid: DataGridViewModel<C>,
    column: C,
}

impl<C: DataGridColumn> DataGridColumnViewModel<C> {
    #[must_use]
    pub fn new(grid: DataGridViewModel<C>, column: C) -> Self {
        Self { grid, column }
    }

    #[must_use]
    pub fn column(self) -> C {
        self.column
    }

    #[must_use]
    pub fn colindex(self) -> i32 {
        self.column.colindex()
    }

    #[must_use]
    pub fn name(self) -> String {
        self.column.name()
    }

    #[must_use]
    pub fn width(self) -> i32 {
        self.column.width()
    }

    #[must_use]
    pub fn menu_id(self, pinned: bool) -> String {
        self.grid.menu_id(self.column, pinned)
    }

    #[must_use]
    pub fn is_pinned(self) -> bool {
        self.grid.is_pinned(self.column)
    }

    pub fn pin(self) {
        self.grid.pin(self.column);
    }

    pub fn unpin(self) {
        self.grid.unpin(self.column);
    }

    #[must_use]
    pub fn can_hide(self) -> bool {
        !self.column.is_disabled()
    }

    pub fn hide(self) {
        self.grid.hide(self.column);
    }

    #[must_use]
    pub fn is_scrolling(self) -> bool {
        self.grid.is_scrolling(self.column)
    }

    #[must_use]
    pub fn left_position(self) -> i32 {
        self.grid.left_position(self.column)
    }

    #[must_use]
    pub fn sort(self) -> Option<RwSignal<SortDirection>> {
        self.grid.sort(self.column)
    }

    #[must_use]
    pub fn sort_direction(self) -> SortDirection {
        self.sort().map(|sort| sort.get()).unwrap_or_default()
    }

    #[must_use]
    pub fn is_sorted(self) -> bool {
        self.sort_direction() != SortDirection::None
    }

    pub fn clear_sort(self) {
        if let Some(sort) = self.sort() {
            sort.set(SortDirection::None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;
    use crate::shared::ui::{DataGridOptions, SELECT_COLUMN_WIDTH};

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
                Self::Kind => "Account Kind",
                Self::Currency => "Currency",
            }
        }
    }

    impl PinnableColumn for Column {
        fn pinnable_columns() -> &'static [(Self, i32)] {
            &[(Self::Name, 200), (Self::Kind, 120)]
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

    impl SortableColumn<(String, i32)> for Column {
        fn compare(self, first: &(String, i32), second: &(String, i32)) -> Option<Ordering> {
            match self {
                Self::Name => Some(first.0.cmp(&second.0)),
                Self::Kind => Some(first.1.cmp(&second.1)),
                Self::Currency => None,
            }
        }
    }

    fn grid() -> DataGridViewModel<Column> {
        DataGridViewModel::new(DataGridOptions {
            id: "accounts".to_owned(),
            selection: true,
        })
    }

    fn rows() -> Vec<(String, i32)> {
        vec![("b".to_owned(), 1), ("a".to_owned(), 3), ("c".to_owned(), 2)]
    }

    #[test]
    fn sorts_rows_by_direction() {
        let mut ascending = rows();
        Column::Name.sort_rows(&mut ascending, SortDirection::Asc);
        assert_eq!(ascending[0].0, "a");

        let mut descending = rows();
        Column::Kind.sort_rows(&mut descending, SortDirection::Desc);
        assert_eq!(descending[0].1, 3);

        let mut unsortable = rows();
        Column::Currency.sort_rows(&mut unsortable, SortDirection::Asc);
        assert_eq!(unsortable, rows());
    }

    #[test]
    fn name_is_kebab_case() {
        assert_eq!(Column::Kind.name(), "account-kind");
    }

    #[test]
    fn widths_fall_back_to_default() {
        assert_eq!(Column::Name.width(), 200);
        assert_eq!(Column::Currency.width(), DEFAULT_COLUMN_WIDTH);
    }

    #[test]
    fn pinning_moves_column_out_of_scrolling_area() {
        let _owner = owner();
        let grid = grid();
        let kind = DataGridColumnViewModel::new(grid, Column::Kind);

        kind.pin();

        assert!(kind.is_pinned());
        assert!(!kind.is_scrolling());
        assert_eq!(kind.left_position(), SELECT_COLUMN_WIDTH);

        kind.unpin();
        assert!(kind.is_scrolling());
    }

    #[test]
    fn sort_can_be_cleared() {
        let _owner = owner();
        let grid = grid();
        let kind = DataGridColumnViewModel::new(grid, Column::Kind);

        kind.sort().unwrap().set(SortDirection::Asc);
        assert!(kind.is_sorted());

        kind.clear_sort();
        assert_eq!(kind.sort_direction(), SortDirection::None);
    }

    #[test]
    fn disabled_column_cannot_hide() {
        let _owner = owner();
        let grid = grid();

        assert!(!DataGridColumnViewModel::new(grid, Column::Name).can_hide());
        assert!(DataGridColumnViewModel::new(grid, Column::Kind).can_hide());
    }
}
