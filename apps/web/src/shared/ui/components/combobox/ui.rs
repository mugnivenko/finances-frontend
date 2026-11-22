use leptos::ev::Event;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::ToggleEvent;
use lucide_leptos::{ChevronsUpDown, Search};
use tw_merge::tw_merge;

use super::ComboboxViewModel;
use crate::shared::ui::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItems, CommandList, CommandOptions, ListOption, Popover, PopoverAlign,
    PopoverContent, PopoverTrigger,
};

#[component]
pub fn Combobox(
    #[prop(into)] id: String,
    #[prop(into)] items: Signal<Vec<ListOption>>,
    #[prop(into, optional)] placeholder: String,
    #[prop(into, optional)] search_placeholder: String,
    #[prop(into, optional)] empty: String,
    #[prop(into, optional)] class: String,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] error_message_id: Option<String>,
    #[prop(optional)] on_select: Option<Callback<String>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let model = ComboboxViewModel::new(id, items, CommandOptions::default());
    let node_ref = NodeRef::<html::Div>::new();
    let trigger_class = tw_merge!(
        "justify-between w-[200px] aria-invalid:border-destructive aria-invalid:ring-destructive/20",
        class
    );
    let aria_invalid = move || invalid.get().to_string();
    let label = move || model.selected_label().unwrap_or_else(|| placeholder.clone());
    let toggle = move |event: Event| {
        let new_state = event.unchecked_into::<ToggleEvent>().new_state();
        model.handle_toggle(&new_state);
        if let (true, Some(callback)) = (new_state == "closed", on_close) {
            callback.run(());
        }
    };

    Effect::watch(
        move || model.selected(),
        move |selected, _, _| {
            if let Some(element) = node_ref.get_untracked() {
                let _ = element.hide_popover();
            }
            if let (Some(value), Some(callback)) = (selected, on_select) {
                callback.run(value.clone());
            }
        },
        false,
    );

    view! {
        <Popover model=model.popover()>
            <PopoverTrigger
                class=trigger_class
                attr:aria-invalid=aria_invalid
                attr:aria-errormessage=error_message_id.clone()
                attr:aria-describedby=error_message_id
            >
                <span class="truncate">{label}</span>
                <ChevronsUpDown attr:class="ml-auto opacity-50 size-4" />
            </PopoverTrigger>
            <PopoverContent node_ref=node_ref align=PopoverAlign::Start class="p-0 min-h-0 w-[anchor-size(width)]" on:toggle=toggle>
                <Command model=model.command()>
                    <div class="flex gap-2 items-center px-2 border-b">
                        <Search attr:class="size-4 text-muted-foreground shrink-0" />
                        <CommandInput attr:placeholder=search_placeholder />
                    </div>
                    <CommandList>
                        <CommandEmpty>{empty}</CommandEmpty>
                        <CommandGroup>
                            <CommandItems reserve_check_space=true />
                        </CommandGroup>
                    </CommandList>
                </Command>
            </PopoverContent>
        </Popover>
    }
}
