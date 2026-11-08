use leptos::prelude::*;

use forms::{FieldNode, FieldState, ValidationError};

#[component]
pub fn FieldErrors<T: Clone + PartialEq + Send + Sync + 'static>(field: FieldNode<T>) -> impl IntoView {
    let id = errors_id(&field.name());
    let messages = move || {
        let errors = if field.touched() { field.errors() } else { Vec::new() };
        errors
            .iter()
            .map(error_message)
            .map(|message| view! { <li>{message}</li> })
            .collect_view()
    };

    view! { <ul id=id class="text-sm text-destructive">{messages}</ul> }
}

#[component]
pub fn FormErrors<T: Clone + PartialEq + Send + Sync + 'static>(form: FieldNode<T>) -> impl IntoView {
    let messages = move || {
        form.errors()
            .iter()
            .map(error_message)
            .map(|message| view! { <li>{message}</li> })
            .collect_view()
    };

    view! { <ul role="alert" class="text-sm text-destructive">{messages}</ul> }
}

pub fn errors_id(name: &str) -> String {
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
