use leptos::prelude::Owner;

pub fn owner() -> Owner {
    let owner = Owner::new();
    owner.set();
    owner
}
