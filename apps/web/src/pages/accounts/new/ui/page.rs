use leptos::prelude::*;

use super::components::NewAccountBreadcrumbs;

#[component]
pub fn NewAccountPage() -> impl IntoView {
    view! {
        <NewAccountBreadcrumbs />
        <h1 class="mb-4 text-xl font-semibold">"New account"</h1>
        <form class="flex flex-col gap-4 max-w-sm"></form>
    }
}
