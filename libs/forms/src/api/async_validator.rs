use std::future::Future;
use std::rc::Rc;

use leptos::prelude::*;

use super::ValidationError;

#[derive(Clone, Copy)]
pub struct AsyncCheck {
    pending: Signal<bool>,
    error: Signal<Option<ValidationError>>,
}

impl AsyncCheck {
    #[must_use]
    pub fn pending(self) -> bool {
        self.pending.get()
    }

    #[must_use]
    pub fn error(self) -> Option<ValidationError> {
        self.error.get()
    }
}

type Factory<T> = Box<dyn FnOnce(Signal<Option<T>>) -> AsyncCheck>;

pub struct AsyncValidator<T: Send + Sync + 'static> {
    factory: Factory<T>,
}

impl<T: Send + Sync + 'static> AsyncValidator<T> {
    pub(crate) fn start(self, value: Signal<Option<T>>) -> AsyncCheck {
        (self.factory)(value)
    }
}

pub fn validate_async<T, Params, Output, Error, Fut>(
    params: impl Fn(&T) -> Option<Params> + Send + Sync + 'static,
    loader: impl Fn(Params) -> Fut + 'static,
    on_success: impl Fn(Output) -> Option<ValidationError> + 'static,
    on_error: impl Fn(Error) -> Option<ValidationError> + 'static,
) -> AsyncValidator<T>
where
    T: Clone + Send + Sync + 'static,
    Params: Clone + PartialEq + Send + Sync + 'static,
    Output: 'static,
    Error: 'static,
    Fut: Future<Output = Result<Output, Error>> + 'static,
{
    AsyncValidator {
        factory: Box::new(move |value: Signal<Option<T>>| {
            let request = Memo::new(move |_| value.with(|current| current.as_ref().and_then(&params)));
            let loader = Rc::new(loader);
            let on_success = Rc::new(on_success);
            let on_error = Rc::new(on_error);

            let resource = LocalResource::new(move || {
                let current = request.get();
                let loader = Rc::clone(&loader);
                let on_success = Rc::clone(&on_success);
                let on_error = Rc::clone(&on_error);

                async move {
                    let error = match current.clone() {
                        None => None,
                        Some(params) => match loader(params).await {
                            Ok(output) => on_success(output),
                            Err(error) => on_error(error),
                        },
                    };
                    (current, error)
                }
            });

            let pending = Signal::derive(move || {
                let current = request.get();
                current.is_some()
                    && resource.with(|resolved| {
                        resolved
                            .as_ref()
                            .is_none_or(|(resolved_request, _)| *resolved_request != current)
                    })
            });
            let error = Signal::derive(move || {
                if pending.get() {
                    return None;
                }
                resource.with(|resolved| resolved.as_ref().and_then(|(_, error)| error.clone()))
            });

            AsyncCheck { pending, error }
        }),
    }
}
