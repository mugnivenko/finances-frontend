use leptos::prelude::*;

use crate::shared::model::AppRoute;
use crate::shared::ui::Button;

#[component]
pub fn AccountsEmpty() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3 items-center py-16 text-center rounded-md border">
            <p class="text-sm text-muted-foreground">"No accounts yet"</p>
            <Button href=AppRoute::NewAccount.path()>"Create your first account"</Button>
        </div>
    }
}
