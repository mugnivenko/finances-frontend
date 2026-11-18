use lucide_leptos::{ChevronRight, PanelLeft};
use leptos::prelude::*;

use super::super::SidebarViewModel;
use super::super::model::{ITEMS, NavItem};
use crate::shared::model::AppRoute;
use crate::shared::ui::{
    ButtonSize, ButtonVariant, Sheet, SheetContent, SheetDirection, SheetTrigger, Sidenav, SidenavContent, SidenavGroup,
    SidenavGroupContent, SidenavHeader, SidenavLink, SidenavMenu, SidenavMenuItem, SidenavMenuSub, SidenavMenuSubButton,
    SidenavMenuSubItem,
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
                    <PanelLeft attr:class="size-4" />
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
        .map(|item| match item {
            NavItem::Link(route) => view! { <SidebarItem model route /> }.into_any(),
            NavItem::Group(label, links) => view! { <SidebarGroup model label links /> }.into_any(),
        })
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
fn SidebarItem(model: SidebarViewModel, route: AppRoute) -> impl IntoView {
    let close_mobile = move |_| model.close_mobile();

    view! {
        <SidenavMenuItem on:click=close_mobile>
            <SidenavLink href=route.path()>{route.label()}</SidenavLink>
        </SidenavMenuItem>
    }
}

#[component]
fn SidebarGroup(model: SidebarViewModel, label: &'static str, links: &'static [AppRoute]) -> impl IntoView {
    let close_mobile = move |_| model.close_mobile();
    let links = links
        .iter()
        .map(|route| {
            view! {
                <SidenavMenuSubItem on:click=close_mobile>
                    <SidenavMenuSubButton href=route.path()>{route.label()}</SidenavMenuSubButton>
                </SidenavMenuSubItem>
            }
        })
        .collect_view();

    view! {
        <SidenavMenuItem>
            <details class="group/collapsible" open>
                <summary class="flex items-center gap-2 p-2 h-8 w-full text-sm rounded-md list-none cursor-pointer select-none outline-hidden ring-sidenav-ring focus-visible:ring-2 hover:bg-sidenav-accent hover:text-sidenav-accent-foreground [&::-webkit-details-marker]:hidden">
                    <span class="flex-1 truncate">{label}</span>
                    <ChevronRight attr:class="size-4 shrink-0 transition-transform duration-200 group-open/collapsible:rotate-90" />
                </summary>
                <SidenavMenuSub>{links}</SidenavMenuSub>
            </details>
        </SidenavMenuItem>
    }
}
