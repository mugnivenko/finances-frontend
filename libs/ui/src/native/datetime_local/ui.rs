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
    #[prop(into, optional)] label: String,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    let model = DatetimeLocalViewModel::new(value, on_change, time_zone);
    let class = tw_merge!(
        "flex h-9 w-fit min-w-0 rounded-md border border-input bg-transparent px-3 py-1 text-base shadow-xs outline-none md:text-sm dark:bg-input/30 dark:[color-scheme:dark] focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50",
        class
    );
    let change = move |event: Event| model.change(&event_target_value(&event));

    view! {
        <input
            r#type="datetime-local"
            data-name="DatetimeLocal"
            class=class
            aria-label=label
            prop:value=move || model.text()
            prop:disabled=disabled
            on:change=change
        />
    }
}
