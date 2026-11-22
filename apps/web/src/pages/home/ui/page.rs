use leptos::prelude::*;

use crate::pages::home::HomeViewModel;
use crate::shared::ui::Button;

#[component]
pub fn HomePage(model: HomeViewModel) -> impl IntoView {
    view! {
        <h1>"Welcome to Leptos!"</h1>
        <Button on:click=move |_| model.increment()>"Click Me: " {model.count()}</Button>
    }
}
