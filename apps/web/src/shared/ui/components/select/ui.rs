use leptos::ev::Event;
use leptos::prelude::*;
use lucide_leptos::ChevronDown;
use tw_merge::tw_merge;

#[component]
pub fn Select(
    children: Children,
    #[prop(into, optional)] class: String,
    #[prop(into, optional)] id: Option<String>,
    #[prop(into, optional)] name: Option<String>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] error_message_id: Option<String>,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] on_blur: Option<Callback<()>>,
) -> impl IntoView {
    let class = tw_merge!("select-field col-start-1 row-start-1", class);
    let aria_invalid = move || invalid.get().to_string();
    let change = move |event: Event| {
        if let Some(callback) = on_change {
            callback.run(event_target_value(&event));
        }
    };
    let blur = move |_| {
        if let Some(callback) = on_blur {
            callback.run(());
        }
    };

    view! {
        <div class="grid">
            <select
                id=id
                name=name
                class=class
                aria-invalid=aria_invalid
                aria-errormessage=error_message_id.clone()
                aria-describedby=error_message_id
                on:change=change
                on:blur=blur
            >
                {children()}
            </select>
            <ChevronDown attr:class="col-start-1 row-start-1 justify-self-end self-center mr-3 opacity-50 pointer-events-none size-4" />
        </div>
    }
}
