use leptos::prelude::*;

use crate::shared::ui::{Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator};
use crate::widgets::header::{BreadcrumbsViewModel, Crumb};

#[component]
pub fn Breadcrumbs(model: BreadcrumbsViewModel) -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <For
                    each=move || model.trail().into_iter().enumerate()
                    key=|(index, crumb)| (*index, crumb.clone())
                    children=|(index, crumb)| view! { <CrumbItem crumb first=index == 0/> }
                />
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
fn CrumbItem(crumb: Crumb, first: bool) -> impl IntoView {
    view! {
        {(!first).then(|| view! { <BreadcrumbSeparator /> })}
        <BreadcrumbItem>
            <CrumbContent crumb/>
        </BreadcrumbItem>
    }
}

#[component]
fn CrumbContent(crumb: Crumb) -> impl IntoView {
    match crumb.href {
        Some(href) => view! { <BreadcrumbLink attr:href=href>{crumb.label}</BreadcrumbLink> }.into_any(),
        None => view! { <BreadcrumbPage>{crumb.label}</BreadcrumbPage> }.into_any(),
    }
}
