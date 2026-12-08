use axum::http::request::Parts;

use crate::{DrawnInside, Get, Html, NoUrl, RelatedUrl, ViewWithOutlet, relation::Up};

/// The URL type of the `up` link of what GET at a URL of `U` returns.
type UpUrlOf<U> = <<U as Get>::Resource as RelatedUrl<Up>>::Url;

/// A URL an `up` link can give: GET there is answered with a view that has an outlet, by use
/// cases called on the same state. Only the library implements it, for every such URL type and
/// for [`NoUrl`].
///
/// The library calls the controller of the URL an `up` link gives itself, with the request
/// that was sent: a layer the app put on the route of that URL alone does not run. What guards
/// a URL is its controller's to check, or a layer over every route whose way up leads to it.
///
/// An `up` link to a URL answered with a view that has no outlet does not compile:
///
/// ```compile_fail,E0277
/// # use axum::http::request::Parts;
/// # use htmx_rust::{
/// #     Answer, Get, Html, NoUrl, RelatedUrl, Resource, ResourceUrl,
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
/// # impl RelatedUrl<Up> for Home {
/// #     type Url = NoUrl;
/// #
/// #     fn related_url(&self, _: Up) -> Option<NoUrl> {
/// #         None
/// #     }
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
///
/// The URL types on the way up are known to the compiler, each one once: a URL type that is on
/// its own way up, such as a folder drawn inside the folder it is in, does not compile once it
/// is routed. `cargo build`, `cargo test` and `cargo run` say so; `cargo check` does not:
///
/// ```compile_fail,E0391
/// # use axum::http::request::Parts;
/// # use htmx_rust::{
/// #     Answer, DrawnInside, Get, Html, RelatedUrl, Resource, ResourceUrl, UrlPattern,
/// #     UrlRoutes, View, ViewWithOutlet, relation::Up,
/// # };
/// #
/// # pub struct FolderUrl;
/// #
/// # impl ResourceUrl for FolderUrl {
/// #     type Parameters = ();
/// #
/// #     const URL_PATTERN: UrlPattern = UrlPattern::ROOT.segment("folder");
/// #
/// #     fn from_parameters((): ()) -> Self {
/// #         Self
/// #     }
/// #
/// #     fn parameters(&self) {}
/// # }
/// #
/// # pub struct Folder;
/// #
/// # impl Resource for Folder {
/// #     type CanonicalUrl = FolderUrl;
/// #
/// #     fn canonical_url(&self) -> FolderUrl {
/// #         FolderUrl
/// #     }
/// # }
/// #
/// impl RelatedUrl<Up> for Folder {
///     type Url = FolderUrl;
///
///     fn related_url(&self, _: Up) -> Option<FolderUrl> {
///         None
///     }
/// }
/// #
/// # pub struct FolderView;
/// #
/// # impl View for FolderView {
/// #     fn draw_head(&self) -> Html {
/// #         Html::default()
/// #     }
/// #
/// #     fn draw(&self) -> Html {
/// #         Html::default()
/// #     }
/// # }
/// #
/// # impl ViewWithOutlet for FolderView {
/// #     fn draw_around(&self, drawn_inside: &DrawnInside) -> Html {
/// #         drawn_inside.content.clone()
/// #     }
/// # }
/// #
/// # impl Get for FolderUrl {
/// #     type State = ();
/// #     type Resource = Folder;
/// #     type View = FolderView;
/// #
/// #     async fn get(self, _request: &Parts, _state: &()) -> Folder {
/// #         Folder
/// #     }
/// #
/// #     fn present(_folder: Folder) -> Answer<FolderView> {
/// #         Answer::ok(FolderView)
/// #     }
/// # }
///
/// let routes = UrlRoutes::<()>::new().route_get_to::<FolderUrl>();
/// ```
///
/// The compiler follows the whole way up when it builds the app: for a way up of more than
/// some 25 URL types it asks the app for a higher `recursion_limit`.
#[diagnostic::on_unimplemented(
    message = "an `up` link cannot give a `{Self}`",
    note = "GET at the URL an `up` link gives is answered with a view that has an outlet (`ViewWithOutlet`), by use cases called on the same state"
)]
pub trait UpUrl<State>: sealed::UpUrl<State> + Sized + Send {
    /// What the view shown at this URL draws around `drawn_inside`, inside the views its own
    /// `up` links lead to.
    fn draw_views_around(
        self,
        drawn_inside: DrawnInside,
        request: &Parts,
        state: &State,
    ) -> impl Future<Output = Html> + Send;
}

mod sealed {
    use crate::{Get, NoUrl, ViewWithOutlet};

    pub trait UpUrl<State> {}

    impl<U: Get<View: ViewWithOutlet>> UpUrl<U::State> for U {}

    impl<State> UpUrl<State> for NoUrl {}
}

/// The view the presenter of `U` gives for what its controller's use case returns at `url`,
/// with the `up` link of what was returned.
pub(crate) fn view_and_up_url_at<U: Get>(
    url: U,
    request: &Parts,
    state: &U::State,
) -> impl Future<Output = (U::View, Option<UpUrlOf<U>>)> + Send {
    let asked_of_the_controller = url.get(request, state);
    async {
        let resource = asked_of_the_controller.await;
        let up_url = resource.related_url(Up);
        (U::present(resource).into_view(), up_url)
    }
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
        drawn_inside: DrawnInside,
        request: &Parts,
        state: &U::State,
    ) -> Html {
        let (up_url, content) = {
            let (view, up_url) = view_and_up_url_at(self, request, state).await;
            (up_url, view.draw_around(&drawn_inside))
        };
        match up_url {
            None => content,
            Some(up_url) => {
                let drawn_inside_the_view_at_up = DrawnInside {
                    head_of_innermost_view: drawn_inside.head_of_innermost_view,
                    content,
                };
                up_url
                    .draw_views_around(drawn_inside_the_view_at_up, request, state)
                    .await
            }
        }
    }
}

impl<State: Sync> UpUrl<State> for NoUrl {
    async fn draw_views_around(self, _: DrawnInside, _: &Parts, _: &State) -> Html {
        match self {}
    }
}
