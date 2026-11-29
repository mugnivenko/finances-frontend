use leptos::mount::{UnmountHandle, mount_to};
use leptos::prelude::*;
use leptos::tachys::view::Mountable;
use leptos::task::tick;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use wasm_bindgen_test::wasm_bindgen_test;

use ui::{ToggleGroup, ToggleGroupItem, ToggleGroupValue};

use crate::helpers::dom::{focused, press};
use crate::setup::dom::container;

fn render(selected: Option<&str>, disabled: &[&str]) -> (HtmlElement, UnmountHandle<impl Mountable>) {
    let value = RwSignal::new(selected.map(str::to_owned));
    let values = ["day", "week", "month"]
        .into_iter()
        .map(|value| ToggleGroupValue {
            value: value.to_owned(),
            disabled: disabled.contains(&value),
        })
        .collect::<Vec<_>>();
    let root = container();

    let handle = mount_to(root.clone(), move || {
        view! {
            <ToggleGroup
                values=values
                value=value
                on_change=move |next| value.set(Some(next))
                label="Period"
            >
                <ToggleGroupItem value="day">"Day"</ToggleGroupItem>
                <ToggleGroupItem value="week">"Week"</ToggleGroupItem>
                <ToggleGroupItem value="month">"Month"</ToggleGroupItem>
            </ToggleGroup>
        }
    });

    (root, handle)
}

fn group(root: &HtmlElement) -> Element {
    root.query_selector("[role=radiogroup]").unwrap().unwrap()
}

fn items(root: &HtmlElement) -> Vec<HtmlElement> {
    let list = root.query_selector_all("[role=radio]").unwrap();
    (0..list.length()).map(|index| list.item(index).unwrap().unchecked_into()).collect()
}

#[wasm_bindgen_test]
fn root_is_radiogroup() {
    let (root, _handle) = render(None, &[]);

    let role = group(&root).get_attribute("role");

    assert_eq!(role, Some("radiogroup".to_owned()));
}

#[wasm_bindgen_test]
fn root_is_named_by_label() {
    let (root, _handle) = render(None, &[]);

    let name = group(&root).get_attribute("aria-label");

    assert_eq!(name, Some("Period".to_owned()));
}

#[wasm_bindgen_test]
fn selected_item_is_checked() {
    let (root, _handle) = render(Some("week"), &[]);

    let items = items(&root);
    let checked = items[1].get_attribute("aria-checked");

    assert_eq!(checked, Some("true".to_owned()));
}

#[wasm_bindgen_test]
fn unselected_item_is_not_checked() {
    let (root, _handle) = render(Some("week"), &[]);

    let items = items(&root);
    let checked = items[0].get_attribute("aria-checked");

    assert_eq!(checked, Some("false".to_owned()));
}

#[wasm_bindgen_test]
fn first_item_is_tab_stop_without_selection() {
    let (root, _handle) = render(None, &[]);

    let items = items(&root);

    assert_eq!(items[0].get_attribute("tabindex"), Some("0".to_owned()));
    assert_eq!(items[1].get_attribute("tabindex"), Some("-1".to_owned()));
    assert_eq!(items[2].get_attribute("tabindex"), Some("-1".to_owned()));
}

#[wasm_bindgen_test]
fn selected_item_is_tab_stop() {
    let (root, _handle) = render(Some("week"), &[]);

    let items = items(&root);

    assert_eq!(items[0].get_attribute("tabindex"), Some("-1".to_owned()));
    assert_eq!(items[1].get_attribute("tabindex"), Some("0".to_owned()));
    assert_eq!(items[2].get_attribute("tabindex"), Some("-1".to_owned()));
}

#[wasm_bindgen_test]
async fn click_checks_item() {
    let (root, _handle) = render(Some("week"), &[]);
    let items = items(&root);

    items[2].click();
    tick().await;

    assert_eq!(items[2].get_attribute("aria-checked"), Some("true".to_owned()));
}

#[wasm_bindgen_test]
async fn click_unchecks_previous_item() {
    let (root, _handle) = render(Some("week"), &[]);
    let items = items(&root);

    items[2].click();
    tick().await;

    assert_eq!(items[1].get_attribute("aria-checked"), Some("false".to_owned()));
}

#[wasm_bindgen_test]
async fn arrow_right_moves_focus_to_next_item() {
    let (root, _handle) = render(Some("week"), &[]);
    let items = items(&root);
    items[1].focus().unwrap();

    press(&items[1], "ArrowRight");
    tick().await;

    assert_eq!(focused(), Some(items[2].clone().into()));
}

#[wasm_bindgen_test]
async fn arrow_right_does_not_check() {
    let (root, _handle) = render(Some("week"), &[]);
    let items = items(&root);
    items[1].focus().unwrap();

    press(&items[1], "ArrowRight");
    tick().await;

    assert_eq!(items[2].get_attribute("aria-checked"), Some("false".to_owned()));
}

#[wasm_bindgen_test]
async fn arrow_right_on_last_wraps_to_first() {
    let (root, _handle) = render(None, &[]);
    let items = items(&root);
    items[2].focus().unwrap();

    press(&items[2], "ArrowRight");
    tick().await;

    assert_eq!(focused(), Some(items[0].clone().into()));
}

#[wasm_bindgen_test]
async fn arrow_left_on_first_wraps_to_last() {
    let (root, _handle) = render(None, &[]);
    let items = items(&root);
    items[0].focus().unwrap();

    press(&items[0], "ArrowLeft");
    tick().await;

    assert_eq!(focused(), Some(items[2].clone().into()));
}

#[wasm_bindgen_test]
async fn arrow_down_is_ignored_when_horizontal() {
    let (root, _handle) = render(None, &[]);
    let items = items(&root);
    items[0].focus().unwrap();

    press(&items[0], "ArrowDown");
    tick().await;

    assert_eq!(focused(), Some(items[0].clone().into()));
}

#[wasm_bindgen_test]
async fn end_moves_focus_to_last_item() {
    let (root, _handle) = render(None, &[]);
    let items = items(&root);
    items[0].focus().unwrap();

    press(&items[0], "End");
    tick().await;

    assert_eq!(focused(), Some(items[2].clone().into()));
}

#[wasm_bindgen_test]
async fn home_moves_focus_to_first_item() {
    let (root, _handle) = render(None, &[]);
    let items = items(&root);
    items[2].focus().unwrap();

    press(&items[2], "Home");
    tick().await;

    assert_eq!(focused(), Some(items[0].clone().into()));
}

#[wasm_bindgen_test]
fn disabled_item_has_disabled_attribute() {
    let (root, _handle) = render(None, &["month"]);
    let items = items(&root);

    let disabled = items[2].has_attribute("disabled");

    assert!(disabled);
}

#[wasm_bindgen_test]
async fn click_on_disabled_item_does_not_check() {
    let (root, _handle) = render(None, &["month"]);
    let items = items(&root);

    items[2].click();
    tick().await;

    assert_eq!(items[2].get_attribute("aria-checked"), Some("false".to_owned()));
}

#[wasm_bindgen_test]
async fn arrow_right_skips_disabled_item() {
    let (root, _handle) = render(None, &["week"]);
    let items = items(&root);
    items[0].focus().unwrap();

    press(&items[0], "ArrowRight");
    tick().await;

    assert_eq!(focused(), Some(items[2].clone().into()));
}

#[wasm_bindgen_test]
async fn moved_focus_takes_tab_stop() {
    let (root, _handle) = render(Some("week"), &[]);
    let items = items(&root);
    items[1].focus().unwrap();

    press(&items[1], "ArrowRight");
    tick().await;

    assert_eq!(items[2].get_attribute("tabindex"), Some("0".to_owned()));
}
