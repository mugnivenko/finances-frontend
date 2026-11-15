use leptos::prelude::*;
use strum::IntoEnumIterator;

use domain::expenses::categories::ExpenseCategory;

use super::CategoryRow;
use crate::pages::expenses::categories::list::CategoryColumn;
use crate::shared::ui::{Table, TableBody, TableHead, TableHeader, TableRow, TableWrapper};

#[component]
pub fn CategoriesTable(categories: Vec<ExpenseCategory>) -> impl IntoView {
    let headers = CategoryColumn::iter()
        .map(|column| view! { <TableHead>{column.to_string()}</TableHead> })
        .collect_view();
    let rows = categories
        .into_iter()
        .map(|category| view! { <CategoryRow category /> })
        .collect_view();

    view! {
        <TableWrapper>
            <Table>
                <TableHeader>
                    <TableRow>{headers}</TableRow>
                </TableHeader>
                <TableBody>{rows}</TableBody>
            </Table>
        </TableWrapper>
    }
}
