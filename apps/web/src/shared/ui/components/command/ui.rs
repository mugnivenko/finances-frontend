use leptos::ev::{Event, KeyboardEvent};
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::ToggleEvent;
use tw_merge::tw_merge;

use super::{CommandDialogViewModel, CommandKey, CommandViewModel};
use crate::shared::lib::{held_modifiers, is_typing, key_code};
use crate::shared::ui::DialogContent;

mod components {
    use leptos::prelude::*;
    use leptos_ui::clx;

    clx! {CommandHeader, div, "flex flex-col gap-2 text-center hidden sm:text-left"}
    clx! {CommandTitle, h2, "text-lg font-semibold leading-none"}
    clx! {CommandDescription, p, "text-sm text-muted-foreground"}
    clx! {CommandGroup, div, "overflow-hidden p-1 text-foreground [&:not(:has([data-visible=true]))]:hidden"}
    clx! {CommandItemLink, a, "data-[selected=true]:text-accent-foreground [&_svg:not([class*='text-'])]:text-muted-foreground relative flex cursor-default hover:cursor-pointer items-center gap-2 px-2 py-1.5 text-sm outline-hidden select-none data-[disabled=true]:pointer-events-none data-[disabled=true]:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 data-[selected=true]:border-input data-[selected=true]:bg-muted/50 hover:bg-muted h-9 rounded-md border border-transparent font-medium"}
    clx! {CommandGroupLabel, div, "text-muted-foreground px-2 py-1.5 text-xs font-medium"}
    clx! {CommandEmpty, div, "hidden py-6 text-sm text-center group-[:not(:has([data-visible=true]))]/list:block"}
    clx! {CommandFooter, footer, "flex gap-4 items-center px-4 h-10 text-xs font-medium rounded-b-xl border-t text-muted-foreground border-t-border bg-muted"}
}

pub use components::{
    CommandDescription, CommandEmpty, CommandFooter, CommandGroup, CommandGroupLabel, CommandHeader, CommandItemLink, CommandTitle,
};

#[component]
pub fn Command(model: CommandViewModel, children: Children, #[prop(into, optional)] class: String) -> impl IntoView {
    provide_context(model);

    let class = tw_merge!(
        "flex overflow-hidden flex-col w-full h-full bg-transparent rounded-none text-popover-foreground",
        class
    );
    let keydown = move |event: KeyboardEvent| {
        if model.handle_key(key_code(&event)) != CommandKey::Ignored {
            event.prevent_default();
        }
    };

    view! {
        <div class=class tabindex="-1" on:keydown=keydown>
            {children()}
        </div>
    }
}

#[component]
pub fn CommandList(children: Children, #[prop(into, optional)] class: String) -> impl IntoView {
    let model = expect_context::<CommandViewModel>();
    let class = tw_merge!(
        "group/list overflow-y-auto overflow-x-hidden max-h-[300px] scroll-py-1 no__scrollbar min-h-[min(calc(var(--items)*2rem_+_0.5rem),300px)] scroll-pt-2 scroll-pb-1.5",
        class
    );

    view! {
        <div class=class id=model.id() role="listbox" style:--items=move || model.item_count().to_string()>
            {children()}
        </div>
    }
}

#[component]
pub fn CommandDialog(model: CommandDialogViewModel, children: Children, #[prop(into, optional)] class: String) -> impl IntoView {
    let node_ref = NodeRef::<html::Dialog>::new();

    let class = tw_merge!(
        "p-2 bg-clip-padding rounded-xl border-none ring-4 ring-neutral-200/80 shadow-2xl",
        class
    );

    let listener = window_event_listener(leptos::ev::keydown, move |event| {
        if !model.handle_key(key_code(&event), held_modifiers(&event), is_typing()) {
            return;
        }
        event.prevent_default();
        if let Some(element) = node_ref.get_untracked() {
            let _ = element.show_modal();
        }
    });
    on_cleanup(move || listener.remove());

    Effect::watch(
        move || model.selected(),
        move |_, _, _| {
            if let Some(element) = node_ref.get_untracked() {
                element.close();
            }
        },
        false,
    );

    let toggle = move |event: Event| model.handle_toggle(&event.unchecked_into::<ToggleEvent>().new_state());

    view! {
        <DialogContent node_ref=node_ref class=class on:toggle=toggle>
            {children()}
        </DialogContent>
    }
}
