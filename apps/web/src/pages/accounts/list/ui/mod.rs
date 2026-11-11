mod components;

use leptos::prelude::*;

use components::{AccountsBreadcrumbs, AccountsEmpty, AccountsError, AccountsHeader, AccountsTable};
use crate::pages::accounts::list::AccountsViewModel;

#[component]
pub fn AccountsPage(model: AccountsViewModel) -> impl IntoView {
    let loaded = move || !model.is_failed().get();
    let has_accounts = move || !model.is_empty().get();
    let error_state = move || view! { <AccountsError model /> };
    let empty_state = || view! { <AccountsEmpty /> };

    view! {
        <AccountsBreadcrumbs />
        <AccountsHeader />
        <Show when=loaded fallback=error_state>
            <Show when=has_accounts fallback=empty_state>
                <AccountsTable model />
            </Show>
        </Show>
    }
}
