use std::sync::Arc;

use leptos::prelude::*;

type Write<T> = Arc<dyn Fn(T) + Send + Sync>;

pub struct DeepSignal<T: Send + Sync + 'static> {
    read: Memo<T>,
    write: StoredValue<Write<T>>,
}

impl<T: Send + Sync + 'static> Clone for DeepSignal<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Send + Sync + 'static> Copy for DeepSignal<T> {}

impl<T: Clone + PartialEq + Send + Sync + 'static> DeepSignal<T> {
    #[must_use]
    pub fn root(initial: T) -> Self {
        let value = RwSignal::new(initial);
        let write: Write<T> = Arc::new(move |next| value.set(next));

        Self {
            read: Memo::new(move |_| value.get()),
            write: StoredValue::new(write),
        }
    }

    #[must_use]
    pub fn project<Parent: Clone + PartialEq + Send + Sync + 'static>(
        parent: DeepSignal<Parent>,
        get: impl Fn(&Parent) -> T + Send + Sync + 'static,
        set: impl Fn(&mut Parent, T) + Send + Sync + 'static,
    ) -> Self {
        let write: Write<T> = Arc::new(move |next| {
            let mut model = parent.get_untracked();
            set(&mut model, next);
            parent.set(model);
        });

        Self {
            read: Memo::new(move |_| parent.with(&get)),
            write: StoredValue::new(write),
        }
    }

    #[must_use]
    pub fn get(self) -> T {
        self.read.get()
    }

    #[must_use]
    pub fn get_untracked(self) -> T {
        self.read.get_untracked()
    }

    pub fn with<Output>(self, read: impl FnOnce(&T) -> Output) -> Output {
        self.read.with(read)
    }

    pub fn set(self, value: T) {
        let write = self.write.get_value();
        write(value);
    }
}
