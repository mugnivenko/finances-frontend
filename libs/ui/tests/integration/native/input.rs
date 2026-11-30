use fake::Fake;
use fake::faker::lorem::en::Word;
use leptos::mount::{UnmountHandle, mount_to};
use leptos::prelude::*;
use leptos::tachys::view::Mountable;
use leptos::task::tick;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Event, HtmlElement, HtmlInputElement};
use wasm_bindgen_test::wasm_bindgen_test;

use ui::{Input, InputType};

use crate::setup::dom::container;

fn word() -> String {
    Word().fake()
}

fn render(initial: String) -> (HtmlElement, RwSignal<String>, UnmountHandle<impl Mountable>) {
    let value = RwSignal::new(initial);
    let root = container();

    let handle = mount_to(root.clone(), move || {
        view! { <Input value=value on_change=move |next| value.set(next) /> }
    });

    (root, value, handle)
}

fn input(root: &HtmlElement) -> HtmlInputElement {
    root.query_selector("input")
        .expect("failed to query")
        .expect("no element found")
        .unchecked_into()
}

fn type_text(element: &HtmlInputElement, text: &str) {
    element.set_value(text);
    element
        .dispatch_event(&Event::new("input").expect("failed to create event"))
        .expect("failed to dispatch event");
}

#[wasm_bindgen_test]
async fn shows_value() {
    let text = word();
    let (root, _value, _handle) = render(text.clone());

    tick().await;
    let shown = input(&root).value();

    assert_eq!(shown, text);
}

#[wasm_bindgen_test]
fn typing_updates_value() {
    let text = word();
    let (root, value, _handle) = render(String::new());
    let element = input(&root);

    type_text(&element, &text);

    assert_eq!(value.get_untracked(), text);
}

#[wasm_bindgen_test]
async fn value_change_updates_input() {
    let text = word();
    let (root, value, _handle) = render(String::new());

    value.set(text.clone());
    tick().await;

    assert_eq!(input(&root).value(), text);
}

#[wasm_bindgen_test]
fn default_type_is_text() {
    let (root, _value, _handle) = render(String::new());

    let kind = input(&root).type_();

    assert_eq!(kind, "text");
}

#[wasm_bindgen_test]
fn type_is_rendered() {
    let root = container();

    let _handle = mount_to(root.clone(), move || view! { <Input r#type=InputType::Email /> });

    assert_eq!(input(&root).type_(), "email");
}

#[wasm_bindgen_test]
fn disabled_input_is_disabled() {
    let root = container();

    let _handle = mount_to(root.clone(), move || view! { <Input disabled=true /> });

    assert!(input(&root).disabled());
}

#[wasm_bindgen_test]
fn readonly_input_is_readonly() {
    let root = container();

    let _handle = mount_to(root.clone(), move || view! { <Input readonly=true /> });

    assert!(input(&root).read_only());
}

#[wasm_bindgen_test]
fn readonly_typing_keeps_value() {
    let text = word();
    let value = RwSignal::new(text.clone());
    let root = container();
    let _handle = mount_to(root.clone(), move || {
        view! { <Input value=value on_change=move |next| value.set(next) readonly=true /> }
    });
    let element = input(&root);

    type_text(&element, &word());

    assert_eq!(value.get_untracked(), text);
}

#[wasm_bindgen_test]
fn required_input_is_required() {
    let root = container();

    let _handle = mount_to(root.clone(), move || view! { <Input required=true /> });

    assert!(input(&root).required());
}

#[wasm_bindgen_test]
fn label_names_input() {
    let root = container();

    let _handle = mount_to(root.clone(), move || view! { <Input label="Name" /> });

    assert_eq!(input(&root).get_attribute("aria-label"), Some("Name".to_owned()));
}

#[wasm_bindgen_test]
fn enterkeyhint_is_rendered() {
    let root = container();

    let _handle = mount_to(root.clone(), move || view! { <Input enterkeyhint="search" /> });

    assert_eq!(input(&root).get_attribute("enterkeyhint"), Some("search".to_owned()));
}

#[wasm_bindgen_test]
fn missing_label_omits_aria_label() {
    let root = container();

    let _handle = mount_to(root.clone(), move || view! { <Input /> });

    assert!(!input(&root).has_attribute("aria-label"));
}
