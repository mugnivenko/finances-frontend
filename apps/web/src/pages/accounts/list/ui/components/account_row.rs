use leptos::prelude::*;
use strum::IntoEnumIterator;

use domain::accounts::AccountSummary;

use crate::pages::accounts::list::AccountColumn;
use crate::shared::ui::{TableCell, TableRow};

#[component]
pub fn AccountRow(account: AccountSummary) -> impl IntoView {
    let cells = AccountColumn::iter()
        .map(move |column| {
            let text = column.cell_text(&account);
            view! { <TableCell>{text}</TableCell> }
        })
        .collect_view();

    view! { <TableRow>{cells}</TableRow> }
}
