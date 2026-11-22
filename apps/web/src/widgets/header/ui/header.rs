use leptos::prelude::*;

use super::breadcrumbs::Breadcrumbs;
use crate::widgets::header::BreadcrumbsViewModel;
use crate::widgets::sidebar::x::header::{SidebarMobileSheet, SidebarToggle, SidebarViewModel};

#[component]
pub fn AppHeader(sidebar: SidebarViewModel, breadcrumbs: BreadcrumbsViewModel) -> impl IntoView {
    let header_trigger_class = move || if sidebar.is_collapsed() { "hidden md:flex" } else { "hidden" };

    view! {
        <header class="flex items-center gap-2 h-12 px-4 border-b">
            <SidebarMobileSheet model=sidebar/>
            <div class=header_trigger_class>
                <SidebarToggle/>
            </div>
            <Breadcrumbs model=breadcrumbs/>
        </header>
    }
}
