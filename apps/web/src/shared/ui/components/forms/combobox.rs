use leptos::prelude::*;

use forms::{FieldNode, FieldState};

use crate::shared::ui::{Combobox, Label, ListOption};

use super::{FieldErrors, errors_id};

#[component]
pub fn FormCombobox(
    field: FieldNode<String>,
    #[prop(into)] items: Signal<Vec<ListOption>>,
    #[prop(into, optional)] placeholder: String,
    #[prop(into, optional)] search_placeholder: String,
    #[prop(into, optional)] empty: String,
) -> impl IntoView {
    let label = field.label();
    let invalid = move || field.shows_errors();
    let error_message_id = errors_id(&field.name());
    let select = Callback::new(move |value: String| {
        field.set(value);
        field.mark_as_touched();
    });
    let touch = Callback::new(move |()| field.mark_as_touched());

    view! {
        <div class="flex flex-col gap-2">
            <Label>{label}</Label>
            <Combobox
                id=field.name()
                class="w-full"
                invalid=invalid
                error_message_id=error_message_id
                items=items
                placeholder=placeholder
                search_placeholder=search_placeholder
                empty=empty
                on_select=select
                on_close=touch
            />
            <FieldErrors field />
        </div>
    }
}
