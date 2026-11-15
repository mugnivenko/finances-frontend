use leptos::prelude::*;

use crate::shared::model::AppRoute;
use crate::shared::ui::{Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator};

#[component]
pub fn AccountsBreadcrumbs() -> impl IntoView {
    view! {
        <Breadcrumb class="mb-4">
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href=AppRoute::Home.path()>{AppRoute::Home.label()}</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>{AppRoute::Accounts.label()}</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
