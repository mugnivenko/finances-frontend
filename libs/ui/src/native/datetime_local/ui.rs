use jiff::Zoned;
use jiff::tz::TimeZone;
use leptos::ev::Event;
use leptos::prelude::*;
use tw_merge::tw_merge;

use super::DatetimeLocalViewModel;

#[component]
pub fn DatetimeLocal(
    #[prop(into)] value: Signal<Option<Zoned>>,
    #[prop(into)] on_change: Callback<Option<Zoned>>,
    #[prop(default = TimeZone::system())] time_zone: TimeZone,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] label: Option<String>,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    let model = DatetimeLocalViewModel::new(value, on_change, time_zone);
    let class = tw_merge!("input-field w-fit", class);
    let change = move |event: Event| model.change(&event_target_value(&event));

    view! {
        <input
            r#type="datetime-local"
            class=class
            aria-label=label
            prop:value=move || model.text()
            prop:disabled=disabled
            on:change=change
        />
    }
}
