use leptos::ev::Event;
use leptos::prelude::*;
use tw_merge::tw_merge;

use crate::shared::ui::CommandViewModel;

#[component]
pub fn CommandInput(#[prop(into, optional)] class: String, #[prop(into, optional)] label: String) -> impl IntoView {
    let model = expect_context::<CommandViewModel>();
    let class = tw_merge!(
        "flex py-3 w-full h-10 text-sm bg-transparent rounded-md disabled:opacity-50 disabled:cursor-not-allowed placeholder:text-muted-foreground outline-hidden",
        class
    );
    let list_id = model.id();
    let value = move || model.query();
    let active_descendant = move || model.active_value().map(|value| model.item_id(&value));
    let search = move |event: Event| model.set_query(event_target_value(&event));

    view! {
        <input
            class=class
            autocomplete="off"
            spellcheck="false"
            aria-autocomplete="list"
            role="combobox"
            aria-expanded="true"
            aria-controls=list_id
            aria-activedescendant=active_descendant
            aria-label=label
            r#type="text"
            prop:value=value
            on:input=search
            data-1p-ignore="true"
            data-bwignore="true"
            data-lpignore="true"
        />
    }
}
