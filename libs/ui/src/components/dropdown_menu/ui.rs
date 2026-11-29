use leptos::context::Provider;
use leptos::ev::{Event, MouseEvent};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, ToggleEvent};
use tw_merge::tw_merge;

use super::DropdownMenuViewModel;

mod components {
    use leptos::prelude::*;
    use leptos_ui::clx;

    clx! {DropdownMenuLabel, span, "block px-2 py-1.5 text-sm font-medium data-inset:pl-8"}
    clx! {DropdownMenuLink, a, "inline-flex gap-2 items-center w-full"}
}

pub use components::{DropdownMenuLabel, DropdownMenuLink};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DropdownMenuAlign {
    #[default]
    Start,
    StartOuter,
    End,
    EndOuter,
    Center,
}

impl DropdownMenuAlign {
    fn class(self, position: DropdownMenuPosition) -> &'static str {
        let above = position == DropdownMenuPosition::Top;
        match (self, above) {
            (Self::Start, false) => "my-1.5 w-[180px] [position-area:block-end_span-inline-end] [--popover-transform-origin:left_top]",
            (Self::Start, true) => "my-1.5 w-[180px] [position-area:block-start_span-inline-end] [--popover-transform-origin:left_bottom]",
            (Self::End, false) => "my-1.5 w-[180px] [position-area:block-end_span-inline-start] [--popover-transform-origin:right_top]",
            (Self::End, true) => "my-1.5 w-[180px] [position-area:block-start_span-inline-start] [--popover-transform-origin:right_bottom]",
            (Self::Center, false) => "my-1.5 w-[anchor-size(width)] [position-area:block-end] [--popover-transform-origin:center_top]",
            (Self::Center, true) => "my-1.5 w-[anchor-size(width)] [position-area:block-start] [--popover-transform-origin:center_bottom]",
            (Self::StartOuter, _) => "mx-2 w-[180px] [position-area:inline-start_span-block-end] [--popover-transform-origin:right_top]",
            (Self::EndOuter, _) => "mx-2 w-[180px] [position-area:inline-end_span-block-end] [--popover-transform-origin:left_top]",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DropdownMenuPosition {
    #[default]
    Auto,
    Top,
    Bottom,
}

impl DropdownMenuPosition {
    fn class(self) -> &'static str {
        match self {
            Self::Auto => "",
            Self::Top | Self::Bottom => "[position-try-fallbacks:none]",
        }
    }
}

#[component]
pub fn DropdownMenu(model: DropdownMenuViewModel, children: Children) -> impl IntoView {
    view! { <Provider value=model>{children()}</Provider> }
}

#[component]
pub fn DropdownMenuTrigger(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let model = expect_context::<DropdownMenuViewModel>();
    let class = tw_merge!(
        "px-4 py-2 h-9 inline-flex justify-center items-center text-sm font-medium whitespace-nowrap rounded-md transition-colors w-fit focus-visible:outline-hidden focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50 [&_svg:not([class*='size-'])]:size-4 border bg-background border-input hover:bg-accent hover:text-accent-foreground",
        class
    );

    view! {
        <button
            r#type="button"
            class=class
            aria-haspopup="menu"
            popovertarget=model.id()
            popovertargetaction="toggle"
        >
            {children()}
        </button>
    }
}

#[component]
pub fn DropdownMenuContent(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(optional)] align: DropdownMenuAlign,
    #[prop(optional)] position: DropdownMenuPosition,
) -> impl IntoView {
    let model = expect_context::<DropdownMenuViewModel>();
    let class = tw_merge!(
        "popover-content z-50 p-1 rounded-md border bg-card shadow-md overflow-visible",
        align.class(position),
        position.class(),
        class
    );
    let toggle = move |event: Event| model.handle_toggle(&event.unchecked_into::<ToggleEvent>().new_state());
    let close_on_link = move |event: MouseEvent| {
        let clicked_link = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
            .and_then(|target| target.closest("a").ok().flatten())
            .is_some();
        let content = event.current_target().and_then(|content| content.dyn_into::<HtmlElement>().ok());
        if let (true, Some(content)) = (clicked_link, content) {
            let _ = content.hide_popover();
        }
    };

    view! {
        <div
            id=model.id()
            class=class
            role="menu"
            popover="auto"
            on:toggle=toggle
            on:click=close_on_link
        >
            {children()}
        </div>
    }
}

#[component]
pub fn DropdownMenuGroup(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let class = tw_merge!("group", class);

    view! {
        <ul role="group" class=class>
            {children()}
        </ul>
    }
}

#[component]
pub fn DropdownMenuItem(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let class = tw_merge!(
        "inline-flex gap-2 items-center w-full rounded-sm text-sm text-popover-foreground [&_svg:not([class*='size-'])]:size-4",
        class
    );

    view! {
        <li role="none" class=class>
            {children()}
        </li>
    }
}

#[component]
pub fn DropdownMenuSeparator(#[prop(optional, into)] class: String) -> impl IntoView {
    let class = tw_merge!("-mx-1 my-1 h-px bg-border", class);

    view! { <div role="separator" class=class></div> }
}
