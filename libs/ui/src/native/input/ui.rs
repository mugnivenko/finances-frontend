use leptos::ev::Event;
use leptos::html;
use leptos::prelude::*;
use strum::IntoStaticStr;
use tw_merge::tw_merge;

use super::InputViewModel;

#[derive(Default, Clone, Copy, PartialEq, Eq, IntoStaticStr)]
#[strum(serialize_all = "lowercase")]
pub enum InputType {
    #[default]
    Text,
    Email,
    Password,
    Tel,
    Url,
    Search,
    Color,
    Hidden,
}

#[component]
pub fn Input(
    // Styling
    #[prop(into, optional)] class: String,

    // Common HTML attributes
    #[prop(default = InputType::default())] r#type: InputType,
    #[prop(into, optional)] placeholder: Option<String>,
    #[prop(into, optional)] name: Option<String>,
    #[prop(into, optional)] id: Option<String>,
    #[prop(into, optional)] title: Option<String>,
    #[prop(into, optional)] label: Option<String>,
    #[prop(into, optional)] autocomplete: Option<String>,
    #[prop(into, optional)] enterkeyhint: Option<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] readonly: Signal<bool>,
    #[prop(into, optional)] required: Signal<bool>,
    #[prop(optional)] autofocus: bool,
    #[prop(optional)] minlength: Option<u16>,

    // Number input attributes
    #[prop(into, optional)] min: Option<String>,
    #[prop(into, optional)] max: Option<String>,
    #[prop(into, optional)] step: Option<String>,

    // Two-way binding (like bind:value)
    #[prop(into, optional)] value: Signal<String>,
    #[prop(into, optional)] on_change: Option<Callback<String>>,

    // Ref for direct DOM access
    #[prop(optional)] node_ref: NodeRef<html::Input>,
) -> impl IntoView {
    let model = InputViewModel::new(value, on_change, disabled, readonly);
    let merged_class = tw_merge!("input-field", class);
    let type_str: &'static str = r#type.into();
    let change = move |event: Event| model.change(event_target_value(&event));

    view! {
        <input
            type=type_str
            class=merged_class
            placeholder=placeholder
            name=name
            id=id
            title=title
            aria-label=label
            autocomplete=autocomplete
            enterkeyhint=enterkeyhint
            prop:disabled=move || model.is_disabled()
            prop:readOnly=move || model.is_readonly()
            prop:required=required
            autofocus=autofocus
            minlength=minlength
            min=min
            max=max
            step=step
            prop:value=move || model.text()
            on:input=change
            node_ref=node_ref
        />
    }
}
