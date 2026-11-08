use domain::accounts::AccountRepository;
use leptos::prelude::*;

use super::super::CreateAccountViewModel;
use super::components::{AccountForm, NewAccountBreadcrumbs};
use crate::shared::lib::Notifier;

#[component]
pub fn NewAccountPage<Repository: AccountRepository + Clone + Send + Sync + 'static, Notifications: Notifier>(
    model: CreateAccountViewModel<Repository, Notifications>,
) -> impl IntoView {
    view! {
        <NewAccountBreadcrumbs />
        <h1 class="mb-4 text-xl font-semibold">"New account"</h1>
        <AccountForm model />
    }
}
