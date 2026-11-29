use leptos::prelude::*;
use lucide_leptos::ChevronRight;
use tw_merge::tw_merge;

use super::MenuButton;

#[component]
pub fn DropdownMenuSub(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let class = tw_merge!(
        "group/sub relative inline-flex gap-2 items-center py-1.5 px-2 w-full text-sm rounded-sm cursor-pointer text-popover-foreground hover:bg-accent hover:text-accent-foreground focus-within:bg-accent [&_svg:not([class*='size-'])]:size-4",
        class
    );

    view! {
        <li role="none" class=class>
            {children()}
        </li>
    }
}

#[component]
pub fn DropdownMenuSubTrigger(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let class = tw_merge!("flex justify-between items-center w-full outline-none", class);

    view! {
        <button r#type="button" role="menuitem" aria-haspopup="menu" class=class>
            <span class="flex gap-2 items-center">{children()}</span>
            <ChevronRight attr:class="opacity-70 size-4" />
        </button>
    }
}

#[component]
pub fn DropdownMenuSubContent(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let class = tw_merge!(
        "absolute -top-1 left-[calc(100%+8px)] z-[100] p-1 min-w-[160px] rounded-md border bg-card shadow-lg invisible opacity-0 -translate-x-2 pointer-events-none transition-all duration-200 ease-out group-hover/sub:visible group-hover/sub:opacity-100 group-hover/sub:translate-x-0 group-hover/sub:pointer-events-auto group-focus-within/sub:visible group-focus-within/sub:opacity-100 group-focus-within/sub:translate-x-0 group-focus-within/sub:pointer-events-auto",
        class
    );

    view! {
        <ul role="menu" class=class>
            {children()}
        </ul>
    }
}

#[component]
pub fn DropdownMenuSubItem(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let class = tw_merge!("px-3 py-2 transition-all duration-150 hover:translate-x-[2px]", class);

    view! {
        <li role="none">
            <MenuButton class=class>{children()}</MenuButton>
        </li>
    }
}
