use leptos::prelude::*;
use strum::IntoEnumIterator;

use domain::expenses::categories::ExpenseCategory;

use crate::pages::expenses::categories::list::CategoryColumn;
use crate::shared::ui::{TableCell, TableRow};

#[component]
pub fn CategoryRow(category: ExpenseCategory) -> impl IntoView {
    let cells = CategoryColumn::iter()
        .map(move |column| {
            let text = column.cell_text(&category);
            view! { <TableCell>{text}</TableCell> }
        })
        .collect_view();

    view! { <TableRow>{cells}</TableRow> }
}
