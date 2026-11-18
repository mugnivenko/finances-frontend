use lucide_leptos::Check;
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use tw_merge::tw_merge;

use super::CommandItemViewModel;
use crate::shared::ui::{CommandViewModel, ListOption};

#[component]
pub fn CommandItems(#[prop(default = false)] reserve_check_space: bool) -> impl IntoView {
    let model = expect_context::<CommandViewModel>();
    let items = move || model.visible();
    let key = |option: &ListOption| option.value.clone();
    let item = move |ListOption { value, label }: ListOption| {
        view! { <CommandItem value reserve_check_space>{label}</CommandItem> }
    };

    view! { <For each=items key=key children=item /> }
}

#[component]
pub fn CommandItem(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(into)] value: String,
    #[prop(default = false)] reserve_check_space: bool,
) -> impl IntoView {
    let item = CommandItemViewModel::new(expect_context::<CommandViewModel>(), value);
    let class = tw_merge!(
        "group relative flex gap-2 items-center px-2 h-8 text-sm rounded-sm cursor-default select-none outline-none data-[disabled=true]:pointer-events-none data-[disabled=true]:opacity-50 data-[active=true]:bg-muted hover:bg-accent hover:text-accent-foreground",
        class
    );
    let hidden = move || !item.is_visible();
    let visible_flag = move || item.is_visible().to_string();
    let active = move || item.is_active().to_string();
    let aria_selected = move || item.is_selected().to_string();
    let pick = move |_: MouseEvent| item.select();

    view! {
        <div
            id=item.id()
            class=class
            class:hidden=hidden
            role="option"
            tabindex="-1"
            data-visible=visible_flag
            data-active=active
            aria-selected=aria_selected
            on:click=pick
        >
            {children()}
            <CommandItemCheck reserve_space=reserve_check_space />
        </div>
    }
}

#[component]
fn CommandItemCheck(reserve_space: bool) -> impl IntoView {
    let class = if reserve_space {
        "ml-auto size-4 text-muted-foreground opacity-0 group-aria-selected:opacity-100"
    } else {
        "ml-auto size-4 text-muted-foreground hidden group-aria-selected:block"
    };

    view! { <Check attr:class=class /> }
}
