mod components;

use leptos::prelude::*;

use components::{CategoriesBreadcrumbs, CategoriesEmpty, CategoriesHeader};

#[component]
pub fn CategoriesPage() -> impl IntoView {
    view! {
        <CategoriesBreadcrumbs />
        <CategoriesHeader />
        <CategoriesEmpty />
    }
}
