use axum::http::request::Parts;

use crate::{DrawnInOutlet, Get, Html, RelatedUrl, ViewWithOutlet, relation::Up};

/// The `up` link of what a use case returned, as the library follows it: the view of what
/// gives one is drawn in the outlet of the view shown at it.
///
/// What gives its `up` as a related URL has it already. What never gives one says so:
///
/// ```
/// use htmx_rust::{NoUrl, UpLink};
///
/// pub struct Home;
///
/// impl UpLink for Home {
///     type Url = NoUrl;
/// }
///
/// assert!(Home.up_url().is_none());
/// ```
///
/// What a use case returns says one or the other, or the app does not compile:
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
///
/// The URL types on the way up are known to the compiler, each one once: a URL type that is on
/// its own way up, such as a folder drawn inside the folder it is in, does not compile.
#[diagnostic::on_unimplemented(
    message = "`{Self}` does not say whether it gives an `up` link",
    note = "implement `RelatedUrl<Up>` for `{Self}`, or `UpLink` with `type Url = NoUrl;` when its view is never drawn inside another"
)]
pub trait UpLink {
    type Url;

    fn up_url(&self) -> Option<Self::Url> {
        None
    }
}

#[diagnostic::do_not_recommend]
impl<Returned: RelatedUrl<Up>> UpLink for Returned {
    type Url = Returned::Url;

    fn up_url(&self) -> Option<Self::Url> {
        self.related_url(Up)
    }
}

/// The URL type of an `up` link that is never given.
pub enum NoUrl {}

/// A URL an `up` link can give: GET there is answered with a view that has an outlet, by use
/// cases called on the same state. The library implements it for every such URL type.
///
/// An `up` link to a URL answered with a view that has no outlet does not compile:
///
/// ```compile_fail,E0277
/// # use axum::http::request::Parts;
/// # use htmx_rust::{
/// #     Answer, Get, Html, NoUrl, RelatedUrl, Resource, ResourceUrl, UpLink,
/// #     UrlPattern, View, relation::Up,
/// # };
/// #
/// # pub struct HomeUrl;
/// #
/// # impl ResourceUrl for HomeUrl {
/// #     type Parameters = ();
/// #
/// #     const URL_PATTERN: UrlPattern = UrlPattern::ROOT;
/// #
/// #     fn from_parameters((): ()) -> Self {
/// #         Self
/// #     }
/// #
/// #     fn parameters(&self) {}
/// # }
/// #
/// # pub struct Home;
/// #
/// # impl Resource for Home {
/// #     type CanonicalUrl = HomeUrl;
/// #
/// #     fn canonical_url(&self) -> HomeUrl {
/// #         HomeUrl
/// #     }
/// # }
/// #
/// # impl UpLink for Home {
/// #     type Url = NoUrl;
/// # }
/// #
/// # pub struct HomeView(Home);
/// #
/// impl View for HomeView {
///     fn draw_head(&self) -> Html {
///         Html::trusted("<title>Seaside</title>")
///     }
///
///     fn draw(&self) -> Html {
///         Html::trusted("<html><head><title>Seaside</title></head><body></body></html>")
///     }
/// }
///
/// impl Get for HomeUrl {
///     type State = ();
///     type Resource = Home;
///     type View = HomeView;
///
///     async fn get(self, _request: &Parts, _state: &()) -> Home {
///         Home
///     }
///
///     fn present(home: Home) -> Answer<HomeView> {
///         Answer::ok(HomeView(home))
///     }
/// }
///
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
/// # pub struct Doctors;
/// #
/// # impl Resource for Doctors {
/// #     type CanonicalUrl = DoctorsUrl;
/// #
/// #     fn canonical_url(&self) -> DoctorsUrl {
/// #         DoctorsUrl
/// #     }
/// # }
/// #
/// impl RelatedUrl<Up> for Doctors {
///     type Url = HomeUrl;
///
///     fn related_url(&self, _: Up) -> Option<HomeUrl> {
///         Some(HomeUrl)
///     }
/// }
///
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
/// #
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
#[diagnostic::on_unimplemented(
    message = "an `up` link cannot give a `{Self}`",
    note = "GET at the URL an `up` link gives is answered with a view that has an outlet (`ViewWithOutlet`), by use cases called on the same state"
)]
pub trait UpUrl<State>: Sized + Send {
    /// What the view shown at this URL draws around `drawn_in_outlet`, inside the views its own
    /// `up` links lead to.
    fn draw_views_around(
        self,
        drawn_in_outlet: DrawnInOutlet,
        request: &Parts,
        state: &State,
    ) -> impl Future<Output = Html> + Send;
}

#[diagnostic::do_not_recommend]
impl<U> UpUrl<U::State> for U
where
    U: Get + Send,
    U::State: Sync,
    U::View: ViewWithOutlet,
{
    async fn draw_views_around(
        self,
        drawn_in_outlet: DrawnInOutlet,
        request: &Parts,
        state: &U::State,
    ) -> Html {
        let (up_url, drawn) = {
            let resource = self.get(request, state).await;
            let up_url = resource.up_url();
            let view = U::present(resource).into_view();
            (up_url, view.draw_around(&drawn_in_outlet))
        };
        match up_url {
            None => drawn,
            Some(up_url) => {
                let drawn_in_outlet_of_up = DrawnInOutlet {
                    head: drawn_in_outlet.head,
                    content: drawn,
                };
                up_url
                    .draw_views_around(drawn_in_outlet_of_up, request, state)
                    .await
            }
        }
    }
}

impl<State: Sync> UpUrl<State> for NoUrl {
    async fn draw_views_around(self, _: DrawnInOutlet, _: &Parts, _: &State) -> Html {
        match self {}
    }
}
