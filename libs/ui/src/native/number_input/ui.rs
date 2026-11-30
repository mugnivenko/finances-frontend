use std::fmt::Display;
use std::str::FromStr;

use leptos::ev::Event;
use leptos::prelude::*;
use tw_merge::tw_merge;

use super::NumberInputViewModel;

#[component]
pub fn NumberInput<T>(
    #[prop(into)] value: Signal<Option<T>>,
    #[prop(into)] on_change: Callback<Option<T>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] readonly: Signal<bool>,
    #[prop(into, optional)] required: Signal<bool>,
    #[prop(optional)] min: Option<T>,
    #[prop(optional)] max: Option<T>,
    #[prop(into, optional)] step: Option<String>,
    #[prop(into, optional)] placeholder: Option<String>,
    #[prop(into, optional)] name: Option<String>,
    #[prop(into, optional)] id: Option<String>,
    #[prop(into, optional)] label: Option<String>,
    #[prop(into, optional)] class: String,
) -> impl IntoView
where
    T: FromStr + Display + PartialEq + Send + Sync + 'static,
{
    let model = NumberInputViewModel::new(value, on_change, disabled, readonly);
    let class = tw_merge!("input-field", class);
    let change = move |event: Event| model.change(&event_target_value(&event));

    view! {
        <input
            r#type="number"
            class=class
            inputmode="decimal"
            placeholder=placeholder
            name=name
            id=id
            aria-label=label
            min=min.map(|min| min.to_string())
            max=max.map(|max| max.to_string())
            step=step
            prop:value=move || model.text()
            prop:disabled=move || model.is_disabled()
            prop:readOnly=move || model.is_readonly()
            prop:required=required
            on:change=change
        />
    }
}
