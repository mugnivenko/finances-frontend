use leptos::prelude::*;
use strum::IntoEnumIterator;

use domain::accounts::AccountSummary;

use super::AccountRow;
use crate::pages::accounts::list::{AccountColumn, AccountsViewModel};
use crate::shared::ui::{Table, TableBody, TableHead, TableHeader, TableRow, TableWrapper};

#[component]
pub fn AccountsTable(model: AccountsViewModel) -> impl IntoView {
    let rows = move || model.rows().get();
    let account_key = |account: &AccountSummary| account.id().to_owned();
    let account_row = |account| view! { <AccountRow account /> };
    let headers = || {
        AccountColumn::iter()
            .map(|column| view! { <TableHead>{column.to_string()}</TableHead> })
            .collect_view()
    };

    view! {
        <TableWrapper>
            <Table>
                <TableHeader>
                    <TableRow>{headers}</TableRow>
                </TableHeader>
                <TableBody>
                    <For each=rows key=account_key children=account_row />
                </TableBody>
            </Table>
        </TableWrapper>
    }
}
