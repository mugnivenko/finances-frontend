mod components;

use leptos::prelude::*;

use crate::pages::expenses::categories::list::{CategoriesState, CategoriesViewModel};
use components::{CategoriesBreadcrumbs, CategoriesEmpty, CategoriesError, CategoriesHeader, CategoriesTable};

#[component]
pub fn CategoriesPage(model: CategoriesViewModel) -> impl IntoView {
    let content = move || match model.state().get() {
        CategoriesState::Loading => ().into_any(),
        CategoriesState::Empty => view! { <CategoriesEmpty /> }.into_any(),
        CategoriesState::Loaded(categories) => view! { <CategoriesTable categories /> }.into_any(),
        CategoriesState::Failed(_) => view! { <CategoriesError model /> }.into_any(),
    };

    view! {
        <CategoriesBreadcrumbs />
        <CategoriesHeader />
        {content}
    }
}
