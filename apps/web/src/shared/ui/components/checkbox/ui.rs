use lucide_leptos::Check;
use leptos::ev::Event;
use leptos::prelude::*;
use tw_merge::tw_merge;

#[component]
pub fn Checkbox(
    #[prop(into, optional)] class: String,
    #[prop(into, optional)] checked: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(optional)] on_checked_change: Option<Callback<bool>>,
    #[prop(into, optional, default = "Checkbox".to_owned())] aria_label: String,
) -> impl IntoView {
    let class = tw_merge!(
        "peer col-start-1 row-start-1 size-4 shrink-0 appearance-none rounded-[4px] border border-input shadow-xs outline-none transition-shadow dark:bg-input/30 checked:border-primary checked:bg-primary dark:checked:bg-primary focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 disabled:cursor-not-allowed disabled:opacity-50",
        class
    );
    let change = move |event: Event| {
        if let Some(callback) = on_checked_change {
            callback.run(event_target_checked(&event));
        }
    };

    view! {
        <span class="grid place-items-center size-4 shrink-0">
            <input
                r#type="checkbox"
                class=class
                aria-label=aria_label
                prop:checked=checked
                prop:disabled=disabled
                on:change=change
            />
            <Check attr:class="hidden col-start-1 row-start-1 pointer-events-none size-3.5 text-primary-foreground peer-checked:block" />
        </span>
    }
}
