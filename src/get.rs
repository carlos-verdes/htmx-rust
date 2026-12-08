use axum::http::request::Parts;

use crate::{Answer, RelatedUrl, Resource, ResourceUrl, UpUrl, View, relation::Up};

/// What answers GET at a URL: its controller and its presenter.
///
/// A URL type whose use case returns what is not a [`Resource`] does not compile:
///
/// ```compile_fail,E0277
/// use axum::http::request::Parts;
/// use htmx_rust::{Answer, Get, Html, NoUrl, RelatedUrl, ResourceUrl, UrlPattern, View, relation::Up};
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
/// impl RelatedUrl<Up> for Doctors {
///     type Url = NoUrl;
///
///     fn related_url(&self, _: Up) -> Option<NoUrl> {
///         None
///     }
/// }
///
/// pub struct DoctorsView(Doctors);
///
/// impl View for DoctorsView {
///     fn draw_head(&self) -> Html {
///         Html::trusted("<title>Doctors</title>")
///     }
///
///     fn draw(&self) -> Html {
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
///
/// What the use case returns says whether it gives an `up` link, as a related URL: of
/// [`NoUrl`](crate::NoUrl) when it never gives one. A URL type whose use case returns what
/// says neither does not compile:
///
/// ```compile_fail,E0277
/// # use axum::http::request::Parts;
/// # use htmx_rust::{Answer, Get, Html, Resource, ResourceUrl, UrlPattern, View};
/// #
/// # pub struct DoctorsUrl;
/// #
/// # impl ResourceUrl for DoctorsUrl {
/// #     type Parameters = ();
/// #
/// #     const URL_PATTERN: UrlPattern = UrlPattern::ROOT.segment("doctors");
/// #
/// #     fn from_parameters((): ()) -> Self {
/// #         Self
/// #     }
/// #
/// #     fn parameters(&self) {}
/// # }
/// #
/// pub struct Doctors;
///
/// impl Resource for Doctors {
///     type CanonicalUrl = DoctorsUrl;
///
///     fn canonical_url(&self) -> DoctorsUrl {
///         DoctorsUrl
///     }
/// }
/// #
/// # pub struct DoctorsView(Doctors);
/// #
/// # impl View for DoctorsView {
/// #     fn draw_head(&self) -> Html {
/// #         Html::trusted("<title>Doctors</title>")
/// #     }
/// #
/// #     fn draw(&self) -> Html {
/// #         Html::trusted("<h1>Doctors</h1>")
/// #     }
/// # }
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
    type Resource: Resource + RelatedUrl<Up, Url: UpUrl<Self::State>>;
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
