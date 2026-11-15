use leptos::prelude::*;

use crate::shared::model::AppRoute;
use crate::shared::ui::Button;

#[component]
pub fn AccountsHeader() -> impl IntoView {
    view! {
        <div class="flex justify-between items-center mb-4">
            <h1 class="text-xl font-semibold">{AppRoute::Accounts.label()}</h1>
            <Button href=AppRoute::NewAccount.path()>{AppRoute::NewAccount.label()}</Button>
        </div>
    }
}
