use std::fmt::Display;
use std::fmt::Write;
use std::hash::Hash;

use leptos::prelude::*;
use strum::IntoEnumIterator;
use tw_merge::tw_merge;

use super::components::{DataGridColumn, DataGridColumnViewModel, ROW_HEIGHT};
use super::{DataGridViewModel, SELECT_COLUMN_WIDTH, SortDirection};

mod components {
    use leptos::prelude::*;
    use leptos_ui::clx;

    clx! {GridWrapper, div, "flex relative flex-col w-full"}
    clx! {GridCellContent, span, "line-clamp-1"}
}

pub use components::{GridCellContent, GridWrapper};

#[derive(Debug, Clone, Default)]
pub struct StyledGridCell {
    pub class: &'static str,
    pub value: String,
}

impl StyledGridCell {
    #[must_use]
    pub fn new(class: &'static str, value: String) -> Self {
        Self { class, value }
    }
}

pub trait DataGridRow: Clone + Send + Sync + 'static {
    type Id: Copy + Eq + Hash + Send + Sync + 'static;
    type Column: DataGridColumn + Display + IntoEnumIterator;

    fn id(&self) -> Self::Id;

    fn matches_filter(&self, filter: &str) -> bool;

    fn value(&self, column: Self::Column) -> String;

    fn render_cell(&self, column: Self::Column) -> AnyView;
}

#[must_use]
pub fn grid_style<C: DataGridColumn>(grid: DataGridViewModel<C>) -> String {
    let selection = if grid.has_selection() {
        format!("--header-select-size: {SELECT_COLUMN_WIDTH}; --col-select-size: {SELECT_COLUMN_WIDTH}; ")
    } else {
        String::new()
    };
    C::pinnable_columns().iter().fold(
        format!("{selection}max-height: calc(100vh - 16rem); "),
        |mut style, (column, width)| {
            let name = column.name();
            let _ = write!(style, "--header-{name}-size: {width}; --col-{name}-size: {width}; ");
            style
        },
    )
}

fn aria_sort(direction: SortDirection) -> &'static str {
    match direction {
        SortDirection::None => "none",
        SortDirection::Asc => "ascending",
        SortDirection::Desc => "descending",
    }
}

#[component]
pub fn Grid(
    children: Children,
    #[prop(into)] rowcount: Signal<i32>,
    colcount: i32,
    #[prop(into)] style: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let class = tw_merge!("grid overflow-auto relative rounded-md border focus:outline-none", class);

    view! {
        <div
            role="grid"
            class=class
            aria-label="Data grid"
            aria-rowcount=move || rowcount.get().to_string()
            aria-colcount=colcount.to_string()
            tabindex="0"
            style=style
        >
            {children()}
        </div>
    }
}

#[component]
pub fn GridBody(children: Children, #[prop(into)] style: Signal<String>, #[prop(optional, into)] class: String) -> impl IntoView {
    let class = tw_merge!("grid relative", class);

    view! {
        <div role="rowgroup" class=class aria-label="Grid Body" tabindex="0" style=move || style.get()>
            {children()}
        </div>
    }
}

#[component]
pub fn GridRow(
    children: Children,
    rowindex: usize,
    #[prop(into)] index: Signal<usize>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let class = tw_merge!("flex absolute w-full border-b", class);
    let style = move || {
        format!(
            "height: {ROW_HEIGHT}px; transform: translateY({}px); content-visibility: auto; contain-intrinsic-size: auto {ROW_HEIGHT}px;",
            index.get() * ROW_HEIGHT
        )
    };

    view! {
        <div
            role="row"
            aria-rowindex=rowindex.to_string()
            aria-selected="false"
            data-index=move || index.get().to_string()
            class=class
            tabindex="-1"
            style=style
        >
            {children()}
        </div>
    }
}

#[component]
pub fn GridCellWrapper(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let class = tw_merge!("py-1.5 px-2 text-sm text-left cursor-default outline-none size-full", class);

    view! {
        <div class=class tabindex="-1">
            {children()}
        </div>
    }
}

#[component]
pub fn GridHeaderCell(
    children: Children,
    colindex: i32,
    #[prop(into)] column: String,
    #[prop(optional, into)] class: String,
    #[prop(optional)] visible: Option<Signal<bool>>,
    #[prop(optional, into)] sort: Signal<SortDirection>,
) -> impl IntoView {
    let class = tw_merge!("relative border-r opacity-100 bg-background data-[visible=false]:hidden", class);
    let style = move || format!("width: calc(var(--header-{column}-size) * 1px);");
    let shown = move || visible.is_none_or(|visible| visible.get()).to_string();
    let sorted = move || aria_sort(sort.get());

    view! {
        <div
            role="columnheader"
            aria-sort=sorted
            aria-colindex=colindex.to_string()
            class=class
            data-visible=shown
            tabindex="-1"
            style=style
        >
            {children()}
        </div>
    }
}

#[component]
pub fn GridCell(
    children: Children,
    colindex: i32,
    #[prop(into)] column: String,
    #[prop(optional, into)] class: String,
    #[prop(optional)] visible: Option<Signal<bool>>,
    #[prop(optional, into)] active: Signal<bool>,
    #[prop(optional, into)] current: Signal<bool>,
    #[prop(optional, into)] in_range: Signal<bool>,
) -> impl IntoView {
    let class = tw_merge!(
        "relative border-r opacity-100 bg-background select-none data-[visible=false]:hidden aria-selected:*:ring-2 aria-selected:*:ring-ring aria-selected:*:ring-inset aria-current:*:bg-neutral-400/20",
        class
    );
    let style = move || format!("width: calc(var(--col-{column}-size) * 1px);");
    let shown = move || visible.is_none_or(|visible| visible.get()).to_string();
    let selected = move || active.get().to_string();
    let highlighted = move || (current.get() || in_range.get()).to_string();

    view! {
        <div
            role="gridcell"
            aria-colindex=colindex.to_string()
            aria-selected=selected
            aria-current=highlighted
            class=class
            data-visible=shown
            tabindex="-1"
            style=style
        >
            {children()}
        </div>
    }
}

#[component]
pub fn GridSelectHeaderCell(children: Children) -> impl IntoView {
    view! {
        <div
            role="columnheader"
            aria-colindex="1"
            tabindex="-1"
            class="relative sticky left-0 z-[51] bg-background w-[calc(var(--header-select-size)*1px)]"
        >
            {children()}
        </div>
    }
}

#[component]
pub fn GridSelectCell(children: Children) -> impl IntoView {
    view! {
        <div
            role="gridcell"
            aria-colindex="1"
            tabindex="-1"
            class="sticky left-0 z-[51] bg-background w-[calc(var(--col-select-size)*1px)]"
        >
            {children()}
        </div>
    }
}

#[component]
pub fn GridPinnedHeaderCell(children: Children, left: i32, width: i32) -> impl IntoView {
    view! {
        <div
            role="columnheader"
            tabindex="-1"
            class="relative sticky z-[51] bg-background"
            style=format!("left: {left}px; width: {width}px;")
        >
            {children()}
        </div>
    }
}

#[component]
pub fn GridPinnedCell<C: DataGridColumn>(children: Children, column: DataGridColumnViewModel<C>) -> impl IntoView {
    let style = move || format!("left: {}px; width: {}px;", column.left_position(), column.width());

    view! {
        <div
            role="gridcell"
            aria-colindex=column.colindex().to_string()
            tabindex="-1"
            class="relative sticky z-[51] border-r opacity-100 bg-background"
            style=style
        >
            {children()}
        </div>
    }
}

#[component]
pub fn DataGridToolbar(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let class = tw_merge!("flex gap-4 justify-between items-center mb-4", class);

    view! {
        <div role="toolbar" aria-orientation="horizontal" class=class>
            {children()}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;
    use crate::shared::ui::{DataGridOptions, PinnableColumn};

    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, strum::EnumIter)]
    enum Column {
        Name,
        Kind,
    }

    impl AsRef<str> for Column {
        fn as_ref(&self) -> &'static str {
            match self {
                Self::Name => "Name",
                Self::Kind => "Account Kind",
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
    }

    fn grid(selection: bool) -> DataGridViewModel<Column> {
        DataGridViewModel::new(DataGridOptions {
            id: "accounts".to_owned(),
            selection,
        })
    }

    #[test]
    fn grid_style_declares_size_variables() {
        let _owner = owner();
        let style = grid_style(grid(true));

        assert!(style.contains("--col-select-size: 60;"));
        assert!(style.contains("--col-name-size: 200;"));
        assert!(style.contains("--header-account-kind-size: 120;"));
    }

    #[test]
    fn grid_style_skips_select_column_without_selection() {
        let _owner = owner();
        let style = grid_style(grid(false));

        assert!(!style.contains("--col-select-size"));
        assert!(style.contains("--col-name-size: 200;"));
    }
}
