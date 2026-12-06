use axum::http::request::Parts;

use crate::{Answer, ResourceUrl, View};

/// What answers GET at a URL: its controller and its presenter.
pub trait Get: ResourceUrl {
    /// What the app's use cases are called on.
    type State;
    /// What the use case returns.
    type Resource;
    type View: View;

    /// The controller: receives its URL, calls one use case, and is the only piece that waits.
    fn get(
        self,
        request: &Parts,
        state: &Self::State,
    ) -> impl Future<Output = Self::Resource> + Send;

    /// The presenter: turns what the use case returned into an answer.
    fn present(resource: Self::Resource) -> Answer<Self::View>;
}
