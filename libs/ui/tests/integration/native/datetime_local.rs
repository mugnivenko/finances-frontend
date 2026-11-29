use fake::{Fake, Faker};
use jiff::Zoned;
use jiff::civil::DateTime;
use jiff::tz::{Offset, TimeZone};
use leptos::mount::{UnmountHandle, mount_to};
use leptos::prelude::*;
use leptos::tachys::view::Mountable;
use leptos::task::tick;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Event, HtmlElement, HtmlInputElement};
use wasm_bindgen_test::wasm_bindgen_test;

use ui::DatetimeLocal;

use crate::setup::dom::container;

fn minute() -> DateTime {
    Faker
        .fake::<DateTime>()
        .with()
        .second(0)
        .subsec_nanosecond(0)
        .build()
        .expect("invalid datetime")
}

fn zone() -> TimeZone {
    TimeZone::fixed(Faker.fake::<Offset>())
}

fn utc(at: DateTime) -> Zoned {
    at.to_zoned(TimeZone::UTC).expect("invalid UTC datetime")
}

fn text(at: DateTime) -> String {
    format!("{:04}-{:02}-{:02}T{:02}:{:02}", at.year(), at.month(), at.day(), at.hour(), at.minute())
}

fn render(
    initial: Option<Zoned>,
    time_zone: TimeZone,
) -> (HtmlElement, RwSignal<Option<Zoned>>, UnmountHandle<impl Mountable>) {
    let value = RwSignal::new(initial);
    let root = container();

    let handle = mount_to(root.clone(), move || {
        view! { <DatetimeLocal value=value on_change=move |next| value.set(next) time_zone=time_zone /> }
    });

    (root, value, handle)
}

fn input(root: &HtmlElement) -> HtmlInputElement {
    root.query_selector("input[type=datetime-local]")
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
    let at = minute();
    let (root, _value, _handle) = render(Some(utc(at)), TimeZone::UTC);

    tick().await;
    let shown = input(&root).value();

    assert_eq!(shown, text(at));
}

#[wasm_bindgen_test]
fn empty_value_is_empty() {
    let (root, _value, _handle) = render(None, zone());

    let shown = input(&root).value();

    assert_eq!(shown, "");
}

#[wasm_bindgen_test]
async fn shows_value_in_time_zone() {
    let at = minute();
    let time_zone = zone();
    let expected = text(utc(at).with_time_zone(time_zone.clone()).datetime());
    let (root, _value, _handle) = render(Some(utc(at)), time_zone);

    tick().await;
    let shown = input(&root).value();

    assert_eq!(shown, expected);
}

#[wasm_bindgen_test]
fn change_updates_value() {
    let at = minute();
    let (root, value, _handle) = render(None, TimeZone::UTC);
    let element = input(&root);

    type_text(&element, &text(at));

    assert_eq!(value.get_untracked(), Some(utc(at)));
}

#[wasm_bindgen_test]
fn change_reads_text_in_time_zone() {
    let local = minute();
    let time_zone = zone();
    let expected = local.to_zoned(time_zone.clone()).expect("invalid local datetime").timestamp();
    let (root, value, _handle) = render(None, time_zone);
    let element = input(&root);

    type_text(&element, &text(local));

    assert_eq!(value.get_untracked().map(|value| value.timestamp()), Some(expected));
}

#[wasm_bindgen_test]
fn clearing_input_clears_value() {
    let (root, value, _handle) = render(Some(utc(minute())), zone());
    let element = input(&root);

    type_text(&element, "");

    assert_eq!(value.get_untracked(), None);
}

#[wasm_bindgen_test]
async fn value_change_updates_input() {
    let at = minute();
    let (root, value, _handle) = render(None, TimeZone::UTC);

    value.set(Some(utc(at)));
    tick().await;

    assert_eq!(input(&root).value(), text(at));
}

#[wasm_bindgen_test]
async fn default_time_zone_is_system() {
    let at = minute();
    let expected = text(utc(at).with_time_zone(TimeZone::system()).datetime());
    let root = container();

    let _handle = mount_to(root.clone(), move || {
        view! { <DatetimeLocal value=Signal::stored(Some(utc(at))) on_change=|_| {} /> }
    });
    tick().await;

    assert_eq!(input(&root).value(), expected);
}

#[wasm_bindgen_test]
fn disabled_input_is_disabled() {
    let root = container();

    let _handle = mount_to(root.clone(), move || {
        view! { <DatetimeLocal value=Signal::stored(None) on_change=|_| {} disabled=true /> }
    });

    assert!(input(&root).disabled());
}

#[wasm_bindgen_test]
fn label_names_input() {
    let root = container();

    let _handle = mount_to(root.clone(), move || {
        view! { <DatetimeLocal value=Signal::stored(None) on_change=|_| {} label="Starts at" /> }
    });

    assert_eq!(input(&root).get_attribute("aria-label"), Some("Starts at".to_owned()));
}
