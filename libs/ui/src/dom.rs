use keyboard_types::{Code, Modifiers};
use leptos::prelude::document;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, KeyboardEvent};

#[must_use]
pub fn key_code(event: &KeyboardEvent) -> Code {
    event.code().parse().unwrap_or(Code::Unidentified)
}

#[must_use]
pub fn held_modifiers(event: &KeyboardEvent) -> Modifiers {
    let mut modifiers = Modifiers::empty();
    modifiers.set(Modifiers::CONTROL, event.ctrl_key());
    modifiers.set(Modifiers::META, event.meta_key());
    modifiers.set(Modifiers::SHIFT, event.shift_key());
    modifiers.set(Modifiers::ALT, event.alt_key());
    modifiers
}

pub fn is_typing() -> bool {
    let Some(element) = document().active_element() else {
        return false;
    };
    let tag_name = element.tag_name();
    let is_text_input = tag_name.eq_ignore_ascii_case("input") || tag_name.eq_ignore_ascii_case("textarea");
    let is_content_editable = element.dyn_ref::<HtmlElement>().is_some_and(HtmlElement::is_content_editable);

    is_text_input || is_content_editable
}
