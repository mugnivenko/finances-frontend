use leptos::prelude::*;

use crate::shared::model::AppRoute;
use crate::shared::ui::{Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator};

#[component]
pub fn AccountsBreadcrumbs() -> impl IntoView {
    view! {
        <Breadcrumb class="mb-4">
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href=AppRoute::Home.path()>"Home"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Accounts"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
