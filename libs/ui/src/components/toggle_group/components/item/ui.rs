use keyboard_types::Code;
use leptos::ev::{FocusEvent, KeyboardEvent, MouseEvent};
use leptos::html;
use leptos::prelude::*;
use tw_merge::tw_merge;

use super::ToggleGroupItemViewModel;
use crate::dom::{held_modifiers, key_code};
use crate::components::toggle_group::{ToggleGroupOrientation, ToggleGroupVariant, ToggleGroupViewModel};

#[component]
pub fn ToggleGroupItem(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(into)] value: String,
) -> impl IntoView {
    let group = expect_context::<ToggleGroupViewModel>();
    let item = ToggleGroupItemViewModel::new(group, value);
    let node = NodeRef::<html::Button>::new();

    Effect::new(move || {
        if let (true, Some(button)) = (item.is_focused(), node.get()) {
            let _ = button.focus();
        }
    });

    let rounded = match (group.is_grouped(), group.orientation()) {
        (true, ToggleGroupOrientation::Horizontal) => "rounded-none first:rounded-l-md last:rounded-r-md",
        (true, ToggleGroupOrientation::Vertical) => "rounded-none first:rounded-t-md last:rounded-b-md",
        (false, _) => "rounded-md",
    };
    let border = match (group.variant(), group.is_grouped(), group.orientation()) {
        (ToggleGroupVariant::Outline, true, ToggleGroupOrientation::Horizontal) => "border border-l-0 first:border-l",
        (ToggleGroupVariant::Outline, true, ToggleGroupOrientation::Vertical) => "border border-t-0 first:border-t",
        (ToggleGroupVariant::Outline, false, _) => "border",
        (ToggleGroupVariant::Default, _, _) => "",
    };
    let width = (group.orientation() == ToggleGroupOrientation::Vertical).then_some("w-full");
    let class = tw_merge!(
        "inline-flex flex-1 gap-2 justify-center items-center px-2 min-w-0 h-9 text-sm font-medium whitespace-nowrap bg-transparent shadow-none outline-none focus:z-10 focus-visible:z-10 disabled:opacity-50 disabled:pointer-events-none data-[state=on]:bg-accent data-[state=on]:text-accent-foreground [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4 [&_svg]:shrink-0 transition-[color,box-shadow] aria-invalid:ring-destructive/20 aria-invalid:border-destructive shrink-0 dark:aria-invalid:ring-destructive/40 hover:bg-muted hover:text-muted-foreground focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px]",
        rounded,
        border,
        width,
        class
    );
    let tabindex = move || if item.is_tab_stop() { "0" } else { "-1" };
    let checked = move || item.is_selected().to_string();
    let state = move || if item.is_selected() { "on" } else { "off" };
    let select = move |_: MouseEvent| item.select();
    let focus = move |_: FocusEvent| item.focus();
    let navigate = move |event: KeyboardEvent| {
        if !held_modifiers(&event).is_empty() {
            return;
        }
        match (group.orientation(), key_code(&event)) {
            (ToggleGroupOrientation::Horizontal, Code::ArrowRight) | (ToggleGroupOrientation::Vertical, Code::ArrowDown) => {
                item.focus_next();
            }
            (ToggleGroupOrientation::Horizontal, Code::ArrowLeft) | (ToggleGroupOrientation::Vertical, Code::ArrowUp) => {
                item.focus_previous();
            }
            (_, Code::Home) => item.focus_first(),
            (_, Code::End) => item.focus_last(),
            _ => return,
        }
        event.prevent_default();
    };

    view! {
        <button
            node_ref=node
            type="button"
            data-name="ToggleGroupItem"
            class=class
            role="radio"
            tabindex=tabindex
            disabled=item.is_disabled()
            data-disabled=item.is_disabled().then_some("")
            aria-checked=checked
            data-state=state
            on:click=select
            on:focus=focus
            on:keydown=navigate
        >
            {children()}
        </button>
    }
}
