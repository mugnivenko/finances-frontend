use leptos::context::Provider;
use leptos::ev::Event;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::ToggleEvent;
use leptos_ui::clx;
use tw_merge::tw_merge;

use super::PopoverViewModel;

mod components {
    use leptos::prelude::*;
    use leptos_ui::clx;

    clx! {PopoverTitle, h3, "leading-none font-medium", "mb-3"}
    clx! {PopoverDescription, p, "text-muted-foreground text-sm"}
}

pub use components::{PopoverDescription, PopoverTitle};

clx! {PopoverRoot, div, ""}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverMode {
    #[default]
    Auto,
    Manual,
    Hint,
}

impl PopoverMode {
    fn attribute(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
            Self::Hint => "hint",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverAlign {
    Start,
    StartOuter,
    End,
    EndOuter,
    #[default]
    Center,
}

impl PopoverAlign {
    fn class(self) -> &'static str {
        match self {
            Self::Start => "[position-area:block-start_span-inline-end] [--popover-transform-origin:left_bottom]",
            Self::StartOuter => "[position-area:inline-start_span-block-end] [--popover-transform-origin:right_top]",
            Self::End => "[position-area:block-start_span-inline-start] [--popover-transform-origin:right_bottom]",
            Self::EndOuter => "[position-area:inline-end_span-block-end] [--popover-transform-origin:left_top]",
            Self::Center => "[position-area:block-start] [--popover-transform-origin:center_bottom]",
        }
    }
}

#[component]
pub fn Popover(model: PopoverViewModel, children: Children) -> impl IntoView {
    view! {
        <Provider value=model>
            <PopoverRoot>{children()}</PopoverRoot>
        </Provider>
    }
}

#[component]
pub fn PopoverTrigger(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let model = expect_context::<PopoverViewModel>();
    let class = tw_merge!(
        "px-4 py-2 h-9 inline-flex justify-center items-center text-sm font-medium whitespace-nowrap rounded-md transition-colors w-fit focus-visible:outline-hidden focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50 [&_svg:not(:last-child)]:mr-2 [&_svg:not(:first-child)]:ml-2 border bg-background border-input hover:bg-accent hover:text-accent-foreground",
        class
    );

    view! {
        <button class=class popovertarget=model.id() popovertargetaction="toggle" r#type="button">
            {children()}
        </button>
    }
}

#[component]
pub fn PopoverClose(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let model = expect_context::<PopoverViewModel>();

    view! {
        <button class=class popovertarget=model.id() popovertargetaction="hide" r#type="button">
            {children()}
        </button>
    }
}

#[component]
pub fn PopoverContent(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(optional)] align: PopoverAlign,
    #[prop(optional)] mode: PopoverMode,
    #[prop(optional)] node_ref: NodeRef<html::Div>,
) -> impl IntoView {
    let model = expect_context::<PopoverViewModel>();
    let class = tw_merge!(
        "popover-content z-50 p-4 rounded-md border bg-card shadow-md my-[1ch] w-[250px] min-h-[150px]",
        align.class(),
        class
    );
    let toggle = move |event: Event| model.handle_toggle(&event.unchecked_into::<ToggleEvent>().new_state());

    view! {
        <div node_ref=node_ref class=class id=model.id() popover=mode.attribute() on:toggle=toggle>
            {children()}
        </div>
    }
}
