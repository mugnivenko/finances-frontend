use leptos::mount::mount_to;
use leptos::prelude::*;
use leptos::web_sys::{Element, HtmlElement};
use wasm_bindgen_test::wasm_bindgen_test;

use ui::{Input, InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupText};

use crate::setup::dom::container;

fn group(root: &HtmlElement) -> Element {
    root.query_selector("input[aria-label=Amount]")
        .expect("failed to query")
        .expect("no element found")
        .parent_element()
        .expect("input has no parent")
}

fn addon(root: &HtmlElement) -> Element {
    group(root)
        .query_selector(":scope > [data-align]")
        .expect("failed to query")
        .expect("no element found")
}

#[wasm_bindgen_test]
fn group_has_no_role() {
    let root = container();

    let _handle = mount_to(root.clone(), move || view! { <InputGroup><Input label="Amount" /></InputGroup> });

    assert!(!group(&root).has_attribute("role"));
}

#[wasm_bindgen_test]
fn input_is_direct_child() {
    let root = container();

    let _handle = mount_to(root.clone(), move || view! { <InputGroup><Input label="Amount" /></InputGroup> });

    assert!(group(&root).parent_element().is_some_and(|parent| parent.is_same_node(Some(&root))));
}

#[wasm_bindgen_test]
fn default_addon_is_inline_start() {
    let root = container();

    let _handle = mount_to(root.clone(), move || {
        view! {
            <InputGroup>
                <InputGroupAddon>"$"</InputGroupAddon>
                <Input label="Amount" />
            </InputGroup>
        }
    });

    assert_eq!(addon(&root).get_attribute("data-align"), Some("inline-start".to_owned()));
}

#[wasm_bindgen_test]
fn addon_align_is_rendered() {
    let root = container();

    let _handle = mount_to(root.clone(), move || {
        view! {
            <InputGroup>
                <Input label="Amount" />
                <InputGroupAddon align=InputGroupAddonAlign::BlockEnd>"$"</InputGroupAddon>
            </InputGroup>
        }
    });

    assert_eq!(addon(&root).get_attribute("data-align"), Some("block-end".to_owned()));
}

#[wasm_bindgen_test]
fn addon_has_no_role() {
    let root = container();

    let _handle = mount_to(root.clone(), move || {
        view! {
            <InputGroup>
                <InputGroupAddon>"$"</InputGroupAddon>
                <Input label="Amount" />
            </InputGroup>
        }
    });

    assert!(!addon(&root).has_attribute("role"));
}

#[wasm_bindgen_test]
fn text_is_hidden_from_assistive_technology() {
    let root = container();

    let _handle = mount_to(root.clone(), move || {
        view! {
            <InputGroup>
                <InputGroupAddon>
                    <InputGroupText>"USD"</InputGroupText>
                </InputGroupAddon>
                <Input label="Amount" />
            </InputGroup>
        }
    });
    let text = addon(&root)
        .query_selector("span")
        .expect("failed to query")
        .expect("no element found");

    assert_eq!(
        (text.text_content(), text.get_attribute("aria-hidden")),
        (Some("USD".to_owned()), Some("true".to_owned()))
    );
}
