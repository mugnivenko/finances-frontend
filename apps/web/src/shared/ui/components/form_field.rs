use forms::{FieldNode, FieldState, ValidationError};
use leptos::ev::Event;
use leptos::prelude::*;

use super::label::Label;

const INPUT_CLASS: &str = "flex h-9 w-full min-w-0 rounded-md border border-input bg-transparent px-3 py-1 text-base shadow-xs transition-[color,box-shadow] outline-none placeholder:text-muted-foreground disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 md:text-sm focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px] aria-invalid:ring-destructive/20 aria-invalid:border-destructive";

#[component]
pub fn FormField(field: FieldNode<String>) -> impl IntoView {
    let id = field.name();
    let label = field.label();

    view! {
        <div class="flex flex-col gap-2">
            <Label html_for=id>{label}</Label>
            <FormInput field />
            <FieldErrors field />
        </div>
    }
}

#[component]
pub fn FormInput(field: FieldNode<String>) -> impl IntoView {
    let name = field.name();
    let id = field.name();
    let error_message_id = errors_id(&id);
    let value = move || field.value();
    let invalid = move || (field.touched() && field.invalid()).to_string();
    let write = move |event: Event| field.set(event_target_value(&event));
    let touch = move |_| field.mark_as_touched();

    view! {
        <input
            id=id
            name=name
            class=INPUT_CLASS
            prop:value=value
            aria-invalid=invalid
            aria-errormessage=error_message_id
            on:input=write
            on:blur=touch
        />
    }
}

#[component]
pub fn FieldErrors<T: Clone + PartialEq + Send + Sync + 'static>(field: FieldNode<T>) -> impl IntoView {
    let id = errors_id(&field.name());
    let messages = move || {
        let errors = if field.touched() { field.errors() } else { Vec::new() };
        errors.iter().map(error_message).map(|message| view! { <li>{message}</li> }).collect_view()
    };

    view! { <ul id=id class="text-sm text-destructive">{messages}</ul> }
}

fn errors_id(name: &str) -> String {
    format!("{name}-errors")
}

fn error_message(error: &ValidationError) -> String {
    match error {
        ValidationError::Required => "Required".to_owned(),
        ValidationError::MinLength(min) => format!("At least {min} characters"),
        ValidationError::MaxLength(max) => format!("At most {max} characters"),
        ValidationError::Custom(message) => (*message).to_owned(),
        ValidationError::Server(message) => message.clone(),
    }
}
