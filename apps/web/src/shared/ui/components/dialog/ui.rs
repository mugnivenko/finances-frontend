use leptos::context::Provider;
use leptos::ev::Event;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::ToggleEvent;
use tw_merge::tw_merge;

use super::DialogViewModel;
use crate::shared::ui::{Button, ButtonVariant};

#[component]
pub fn Dialog(model: DialogViewModel, children: Children) -> impl IntoView {
    view! { <Provider value=model>{children()}</Provider> }
}

#[component]
pub fn DialogTrigger(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(default = ButtonVariant::Outline)] variant: ButtonVariant,
) -> impl IntoView {
    let model = expect_context::<DialogViewModel>();

    view! {
        <Button attr:commandfor=model.id() attr:command="show-modal" class=class variant=variant>
            {children()}
        </Button>
    }
}

#[component]
pub fn DialogClose(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(default = ButtonVariant::Outline)] variant: ButtonVariant,
) -> impl IntoView {
    let model = expect_context::<DialogViewModel>();

    view! {
        <Button attr:commandfor=model.id() attr:command="close" class=class variant=variant>
            {children()}
        </Button>
    }
}

#[component]
pub fn DialogContent(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(optional)] node_ref: NodeRef<html::Dialog>,
) -> impl IntoView {
    let model = expect_context::<DialogViewModel>();
    let class = tw_merge!(
        "dialog-content grid gap-4 p-6 w-full max-w-[calc(100%-2rem)] sm:max-w-lg rounded-lg border shadow-lg bg-background text-foreground",
        class
    );
    let toggle = move |event: Event| model.handle_toggle(&event.unchecked_into::<ToggleEvent>().new_state());

    view! {
        <dialog node_ref=node_ref id=model.id() class=class closedby="any" on:toggle=toggle>
            {children()}
        </dialog>
    }
}
