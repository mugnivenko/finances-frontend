use icons::PanelLeft;
use leptos::prelude::*;

use super::super::SidebarViewModel;
use super::super::model::ITEMS;
use crate::shared::model::AppRoute;
use crate::shared::ui::{
    ButtonSize, ButtonVariant, Sheet, SheetContent, SheetDirection, SheetTrigger, Sidenav, SidenavContent, SidenavGroup,
    SidenavGroupContent, SidenavHeader, SidenavLink, SidenavMenu, SidenavMenuItem,
};

#[component]
pub fn Sidebar(model: SidebarViewModel) -> impl IntoView {
    view! {
        <Sidenav>
            <SidebarContent model />
        </Sidenav>
    }
}

#[component]
pub fn SidebarMobileSheet(model: SidebarViewModel) -> impl IntoView {
    view! {
        <Sheet model=model.mobile_sheet()>
            <div class="md:hidden">
                <SheetTrigger class="size-7" variant=ButtonVariant::Ghost size=ButtonSize::Icon>
                    <PanelLeft class="size-4" />
                    <span class="hidden">"Toggle Sidenav"</span>
                </SheetTrigger>
            </div>

            <SheetContent
                direction=SheetDirection::Left
                class="p-0 w-[18rem] bg-sidenav text-sidenav-foreground">
                <div class="flex flex-col h-full">
                    <SidebarContent model />
                </div>
            </SheetContent>
        </Sheet>
    }
}

#[component]
fn SidebarContent(model: SidebarViewModel) -> impl IntoView {
    let links = ITEMS
        .into_iter()
        .map(|(route, label)| view! { <SidebarItem model route label /> })
        .collect_view();

    view! {
        <SidenavHeader>"Finances"</SidenavHeader>
        <SidenavContent>
            <SidenavGroup>
                <SidenavGroupContent>
                    <SidenavMenu>{links}</SidenavMenu>
                </SidenavGroupContent>
            </SidenavGroup>
        </SidenavContent>
    }
}

#[component]
fn SidebarItem(model: SidebarViewModel, route: AppRoute, label: &'static str) -> impl IntoView {
    let close_mobile = move |_| model.close_mobile();

    view! {
        <SidenavMenuItem on:click=close_mobile>
            <SidenavLink href=route.path()>{label}</SidenavLink>
        </SidenavMenuItem>
    }
}
