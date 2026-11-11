use leptos::ev::{Event, KeyboardEvent, MouseEvent};
use leptos::html;
use leptos::prelude::*;

use super::{CellEditKey, CellEditViewModel};
use crate::shared::lib::key_code;
use crate::shared::ui::{DataGridColumn, GridCellContent};

#[component]
pub fn EditableCellContent<C: DataGridColumn>(
    row: usize,
    column: C,
    #[prop(into)] value: String,
    #[prop(optional)] on_save: Option<Callback<(usize, C, String)>>,
) -> impl IntoView {
    let edit = expect_context::<CellEditViewModel<C>>();
    let value = StoredValue::new(value);
    let editing = move || edit.is_editing(row, column);
    let save = move || {
        if let (Some(saved), Some(callback)) = (edit.finish(), on_save) {
            callback.run(saved);
        }
    };
    let input = NodeRef::<html::Input>::new();
    input.on_load(|element| {
        let _ = element.focus();
    });
    let start = move |_: MouseEvent| edit.start(row, column, value.get_value());
    let write = move |event: Event| edit.set_value(event_target_value(&event));
    let keydown = move |event: KeyboardEvent| match edit.handle_key(key_code(&event)) {
        CellEditKey::Saved(row, column, value) => {
            event.prevent_default();
            if let Some(callback) = on_save {
                callback.run((row, column, value));
            }
        }
        CellEditKey::Cancelled => event.prevent_default(),
        CellEditKey::Ignored => {}
    };
    let display = move || {
        view! {
            <GridCellContent class="cursor-text" on:dblclick=start>
                {value.get_value()}
            </GridCellContent>
        }
    };

    view! {
        <Show when=editing fallback=display>
            <input
                node_ref=input
                r#type="text"
                class="p-0 w-full h-full text-sm bg-transparent border-none outline-none focus:ring-0"
                prop:value=move || edit.value()
                on:input=write
                on:blur=move |_| save()
                on:keydown=keydown
            />
        </Show>
    }
}
