use leptos::prelude::*;

use crate::shared::model::AppRoute;
use crate::shared::ui::Button;

#[component]
pub fn CategoriesHeader() -> impl IntoView {
    view! {
        <div class="flex justify-between items-center mb-4">
            <h1 class="text-xl font-semibold">{AppRoute::ExpenseCategories.label()}</h1>
            <Button href=AppRoute::NewExpenseCategory.path()>{AppRoute::NewExpenseCategory.label()}</Button>
        </div>
    }
}
