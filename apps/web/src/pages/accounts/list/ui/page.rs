use leptos::prelude::*;

use super::components::AccountsBreadcrumbs;
use crate::shared::model::AppRoute;
use crate::shared::ui::Button;

#[component]
pub fn AccountsPage() -> impl IntoView {
    view! {
        <AccountsBreadcrumbs />
        <div class="flex items-center justify-between mb-4">
            <h1 class="text-xl font-semibold">"Accounts"</h1>
            <Button href=AppRoute::NewAccount.path()>"New account"</Button>
        </div>
    }
}
