/// What a presenter gives for a request.
pub struct Answer<V> {
    view: V,
}

impl<V> Answer<V> {
    /// `200`, with a view of the resource.
    pub fn ok(view: V) -> Self {
        Self { view }
    }

    pub(crate) fn into_view(self) -> V {
        self.view
    }
}
