use axum::response::{self, IntoResponse, Response};

use crate::View;

/// What is sent back for a request.
pub struct Answer<V> {
    view: V,
}

impl<V> Answer<V> {
    /// `200`, with a view of the resource.
    pub fn ok(view: V) -> Self {
        Self { view }
    }
}

impl<V: View> IntoResponse for Answer<V> {
    fn into_response(self) -> Response {
        response::Html(String::from(self.view.draw())).into_response()
    }
}
