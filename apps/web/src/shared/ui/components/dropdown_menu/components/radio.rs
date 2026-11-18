use lucide_leptos::Check;
use leptos::context::Provider;
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use tw_merge::tw_merge;

use super::MenuButton;

#[component]
pub fn DropdownMenuRadioGroup<T>(value: RwSignal<T>, children: Children) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    view! {
        <Provider value=value>
            <ul role="group" class="group">
                {children()}
            </ul>
        </Provider>
    }
}

#[component]
pub fn DropdownMenuRadioItem<T>(value: T, children: Children, #[prop(optional, into)] class: String) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let selected = expect_context::<RwSignal<T>>();
    let value = StoredValue::new(value);
    let class = tw_merge!("group", class);
    let checked = move || value.with_value(|value| selected.with(|current| current == value)).to_string();
    let choose = move |_: MouseEvent| selected.set(value.get_value());

    view! {
        <li role="none">
            <MenuButton role="menuitemradio" class=class attr:aria-checked=checked on:click=choose>
                {children()}
                <Check attr:class="ml-auto opacity-0 size-4 text-muted-foreground group-aria-checked:opacity-100" />
            </MenuButton>
        </li>
    }
}
