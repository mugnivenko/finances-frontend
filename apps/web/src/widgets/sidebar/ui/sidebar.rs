use leptos::prelude::*;
use lucide_leptos::{ChevronDown, House, PanelLeft, Receipt, Wallet};

use super::super::SidebarViewModel;
use super::super::model::{ITEMS, NavIcon, NavItem};
use crate::shared::model::AppRoute;
use crate::shared::ui::{
    ButtonSize, ButtonVariant, Sheet, SheetContent, SheetDirection, SheetTrigger, Sidenav, SidenavContent, SidenavGroup,
    SidenavGroupContent, SidenavHeader, SidenavLink, SidenavMenu, SidenavMenuItem, SidenavMenuSub, SidenavMenuSubButton,
    SidenavMenuSubItem, SidenavTrigger,
};

const ITEM_CLASS: &str = "h-8 gap-3 px-2 rounded-lg border border-transparent text-sm font-normal [&>svg]:size-[18px] [&>svg]:text-muted-foreground aria-[current=page]:bg-background aria-[current=page]:border-border aria-[current=page]:font-normal aria-[current=page]:text-foreground";

const GROUP_SUMMARY_CLASS: &str = "flex items-center h-8 w-full text-sm rounded-lg border border-transparent list-none cursor-pointer select-none outline-hidden ring-sidenav-ring focus-visible:ring-2 hover:bg-sidenav-accent hover:text-sidenav-accent-foreground [&::-webkit-details-marker]:hidden has-[[aria-current=page]]:bg-background has-[[aria-current=page]]:border-border has-[[aria-current=page]]:text-foreground";

const GROUP_LINK_CLASS: &str = "flex-1 h-full gap-3 px-2 rounded-lg text-sm font-normal hover:bg-transparent active:bg-transparent [&>svg]:size-[18px] [&>svg]:text-muted-foreground aria-[current=page]:bg-transparent aria-[current=page]:font-normal aria-[current=page]:text-foreground";

#[component]
pub fn Sidebar(model: SidebarViewModel) -> impl IntoView {
    view! {
        <Sidenav>
            <SidebarHeader>
                <SidebarToggle />
            </SidebarHeader>
            <SidebarNav model />
        </Sidenav>
    }
}

#[component]
pub fn SidebarToggle() -> impl IntoView {
    view! {
        <SidenavTrigger>
            <PanelLeft attr:class="size-[18px] text-muted-foreground" />
        </SidenavTrigger>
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
                    <SidebarHeader />
                    <SidebarNav model />
                </div>
            </SheetContent>
        </Sheet>
    }
}

#[component]
fn SidebarHeader(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    view! {
        <SidenavHeader class="flex-row justify-between items-center px-5 pt-5 pb-4">
            <span class="text-[15px] font-medium text-foreground">"Finances"</span>
            {children.map(|children| children())}
        </SidenavHeader>
    }
}

#[component]
fn SidebarNav(model: SidebarViewModel) -> impl IntoView {
    let links = ITEMS
        .into_iter()
        .map(|item| match item {
            NavItem::Link(route, icon) => view! { <SidebarItem model route icon /> }.into_any(),
            NavItem::Group(route, icon, links) => view! { <SidebarGroup model route icon links /> }.into_any(),
        })
        .collect_view();

    view! {
        <SidenavContent>
            <SidenavGroup class="px-3 py-0">
                <SidenavGroupContent>
                    <SidenavMenu class="gap-0.5">{links}</SidenavMenu>
                </SidenavGroupContent>
            </SidenavGroup>
        </SidenavContent>
    }
}

#[component]
fn SidebarIcon(icon: NavIcon) -> impl IntoView {
    match icon {
        NavIcon::Overview => view! { <House /> }.into_any(),
        NavIcon::Expenses => view! { <Receipt /> }.into_any(),
        NavIcon::Accounts => view! { <Wallet /> }.into_any(),
    }
}

#[component]
fn SidebarItem(model: SidebarViewModel, route: AppRoute, icon: NavIcon) -> impl IntoView {
    let close_mobile = move |_| model.close_mobile();

    view! {
        <SidenavMenuItem on:click=close_mobile>
            <SidenavLink href=route.path() class=ITEM_CLASS>
                <SidebarIcon icon />
                <span>{route.label()}</span>
            </SidenavLink>
        </SidenavMenuItem>
    }
}

#[component]
fn SidebarGroup(model: SidebarViewModel, route: AppRoute, icon: NavIcon, links: &'static [AppRoute]) -> impl IntoView {
    let close_mobile = move |_| model.close_mobile();
    let links = links
        .iter()
        .map(|route| {
            view! {
                <SidenavMenuSubItem on:click=close_mobile>
                    <SidenavMenuSubButton href=route.path() class=ITEM_CLASS>{route.label()}</SidenavMenuSubButton>
                </SidenavMenuSubItem>
            }
        })
        .collect_view();

    view! {
        <SidenavMenuItem>
            <details class="group/collapsible" open>
                <summary class=GROUP_SUMMARY_CLASS>
                    <SidenavLink href=route.path() class=GROUP_LINK_CLASS exact=true on:click=close_mobile>
                        <SidebarIcon icon />
                        <span>{route.label()}</span>
                    </SidenavLink>
                    <ChevronDown attr:class="mx-2 size-4 shrink-0 text-muted-foreground transition-transform duration-200 -rotate-90 group-open/collapsible:rotate-0" />
                </summary>
                <SidenavMenuSub class="gap-0.5 mx-0 ml-5 px-0 py-0.5 border-l-0 translate-x-0">{links}</SidenavMenuSub>
            </details>
        </SidenavMenuItem>
    }
}
