use leptos::prelude::*;

use crate::pages::accounts::list::AccountsViewModel;
use crate::shared::ui::Button;

#[component]
pub fn AccountsError(model: AccountsViewModel) -> impl IntoView {
    let retry = move |_| model.retry();

    view! {
        <div class="flex flex-col gap-3 items-center py-16 text-center rounded-md border">
            <p class="text-sm text-muted-foreground">{model.error_message()}</p>
            <Button on:click=retry>"Try again"</Button>
        </div>
    }
}
