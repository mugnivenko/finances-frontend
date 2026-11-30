use fake::{Fake, Faker};
use leptos::mount::{UnmountHandle, mount_to};
use leptos::prelude::*;
use leptos::tachys::view::Mountable;
use leptos::task::tick;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Event, HtmlElement, HtmlInputElement};
use wasm_bindgen_test::wasm_bindgen_test;

use ui::NumberInput;

use crate::setup::dom::container;

fn number() -> i64 {
    Faker.fake::<i64>()
}

fn render(initial: Option<i64>) -> (HtmlElement, RwSignal<Option<i64>>, UnmountHandle<impl Mountable>) {
    let value = RwSignal::new(initial);
    let root = container();

    let handle = mount_to(root.clone(), move || {
        view! { <NumberInput value=value on_change=move |next| value.set(next) /> }
    });

    (root, value, handle)
}

fn input(root: &HtmlElement) -> HtmlInputElement {
    root.query_selector("input[type=number]")
        .expect("failed to query")
        .expect("no element found")
        .unchecked_into()
}

fn type_text(element: &HtmlInputElement, text: &str) {
    element.set_value(text);
    element
        .dispatch_event(&Event::new("change").expect("failed to create event"))
        .expect("failed to dispatch event");
}

#[wasm_bindgen_test]
async fn shows_value() {
    let amount = number();
    let (root, _value, _handle) = render(Some(amount));

    tick().await;
    let shown = input(&root).value();

    assert_eq!(shown, amount.to_string());
}

#[wasm_bindgen_test]
fn empty_value_is_empty() {
    let (root, _value, _handle) = render(None);

    let shown = input(&root).value();

    assert_eq!(shown, "");
}

#[wasm_bindgen_test]
fn change_updates_value() {
    let typed = number();
    let (root, value, _handle) = render(None);
    let element = input(&root);

    type_text(&element, &typed.to_string());

    assert_eq!(value.get_untracked(), Some(typed));
}

#[wasm_bindgen_test]
fn clearing_input_clears_value() {
    let (root, value, _handle) = render(Some(number()));
    let element = input(&root);

    type_text(&element, "");

    assert_eq!(value.get_untracked(), None);
}

#[wasm_bindgen_test]
async fn value_change_updates_input() {
    let amount = number();
    let (root, value, _handle) = render(None);

    value.set(Some(amount));
    tick().await;

    assert_eq!(input(&root).value(), amount.to_string());
}

#[wasm_bindgen_test]
fn bounds_are_rendered() {
    let (min, max) = (number(), number());
    let root = container();

    let _handle = mount_to(root.clone(), move || {
        view! { <NumberInput value=Signal::stored(None::<i64>) on_change={|_: Option<i64>| {}} min=min max=max /> }
    });
    let element = input(&root);

    assert_eq!((element.min(), element.max()), (min.to_string(), max.to_string()));
}

#[wasm_bindgen_test]
fn disabled_input_is_disabled() {
    let root = container();

    let _handle = mount_to(root.clone(), move || {
        view! { <NumberInput value=Signal::stored(None::<i64>) on_change={|_: Option<i64>| {}} disabled=true /> }
    });

    assert!(input(&root).disabled());
}

#[wasm_bindgen_test]
fn readonly_change_keeps_value() {
    let amount = number();
    let value = RwSignal::new(Some(amount));
    let root = container();
    let _handle = mount_to(root.clone(), move || {
        view! { <NumberInput value=value on_change=move |next| value.set(next) readonly=true /> }
    });
    let element = input(&root);

    type_text(&element, &Faker.fake::<i32>().to_string());

    assert_eq!(value.get_untracked(), Some(amount));
}

#[wasm_bindgen_test]
fn label_names_input() {
    let root = container();

    let _handle = mount_to(root.clone(), move || {
        view! { <NumberInput value=Signal::stored(None::<i64>) on_change={|_: Option<i64>| {}} label="Amount" /> }
    });

    assert_eq!(input(&root).get_attribute("aria-label"), Some("Amount".to_owned()));
}
