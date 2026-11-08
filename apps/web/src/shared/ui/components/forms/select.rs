use leptos::prelude::*;

use forms::{FieldNode, FieldState};

use crate::shared::ui::{Label, ListOption, Select};

use super::{FieldErrors, errors_id};

#[component]
pub fn FormSelect(
    field: FieldNode<String>,
    #[prop(into)] items: Signal<Vec<ListOption>>,
    #[prop(into, optional)] placeholder: String,
) -> impl IntoView {
    let id = field.name();
    let label = field.label();
    let error_message_id = errors_id(&id);
    let invalid = move || field.shows_errors();
    let unselected = move || field.value().is_empty();
    let write = Callback::new(move |value: String| field.set(value));
    let touch = Callback::new(move |()| field.mark_as_touched());
    let options = move || {
        items
            .get()
            .into_iter()
            .map(|ListOption { value, label }| {
                let compared = value.clone();
                let selected = move || field.value() == compared;
                view! { <option value=value prop:selected=selected>{label}</option> }
            })
            .collect_view()
    };

    view! {
        <div class="flex flex-col gap-2">
            <Label html_for=id.clone()>{label}</Label>
            <Select
                id=id.clone()
                name=id
                invalid=invalid
                error_message_id=error_message_id
                on_change=write
                on_blur=touch
            >
                <option value="" disabled prop:selected=unselected>
                    {placeholder}
                </option>
                {options}
            </Select>
            <FieldErrors field />
        </div>
    }
}
