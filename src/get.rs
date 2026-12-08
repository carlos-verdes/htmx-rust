use axum::http::request::Parts;

use crate::{Answer, Resource, ResourceUrl, View};

/// What answers GET at a URL: its controller and its presenter.
///
/// A URL type whose use case returns what is not a [`Resource`] does not compile:
///
/// ```compile_fail,E0277
/// use axum::http::request::Parts;
/// use htmx_rust::{Answer, Get, Html, Outlet, ResourceUrl, UrlPattern, View};
///
/// pub struct DoctorsUrl;
///
/// impl ResourceUrl for DoctorsUrl {
///     type Parameters = ();
///
///     const URL_PATTERN: UrlPattern = UrlPattern::ROOT.segment("doctors");
///
///     fn from_parameters((): ()) -> Self {
///         Self
///     }
///
///     fn parameters(&self) {}
/// }
///
/// pub struct Doctors;
///
/// pub struct DoctorsView(Doctors);
///
/// impl View for DoctorsView {
///     fn title(&self) -> String {
///         "Doctors".to_owned()
///     }
///
///     fn draw(&self, _outlet: &Outlet) -> Html {
///         Html::trusted("<h1>Doctors</h1>")
///     }
/// }
///
/// impl Get for DoctorsUrl {
///     type State = ();
///     type Resource = Doctors;
///     type View = DoctorsView;
///
///     async fn get(self, _request: &Parts, _state: &()) -> Doctors {
///         Doctors
///     }
///
///     fn present(doctors: Doctors) -> Answer<DoctorsView> {
///         Answer::ok(DoctorsView(doctors))
///     }
/// }
/// ```
pub trait Get: ResourceUrl {
    /// What the app's use cases are called on.
    type State;
    /// What the use case returns.
    type Resource: Resource;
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
