use leptos::prelude::document;
use leptos::web_sys::{Element, HtmlElement, KeyboardEvent, KeyboardEventInit};

pub fn press(element: &HtmlElement, code: &str) {
    let init = KeyboardEventInit::new();
    init.set_code(code);
    init.set_key(code);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    element.dispatch_event(&event).unwrap();
}

pub fn focused() -> Option<Element> {
    document().active_element()
}
