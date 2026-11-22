use leptos::prelude::*;

use crate::pages::not_found::NotFoundViewModel;

#[component]
pub fn NotFoundPage(model: NotFoundViewModel) -> impl IntoView {
    view! {
        <h1 class="mb-4 text-xl font-semibold">{model.title()}</h1>
        <a class="underline" href=model.home_path()>{model.home_label()}</a>
    }
}
