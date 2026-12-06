use std::{
    any::type_name,
    error::Error,
    fmt::{self, Write},
    ops::ControlFlow,
    panic::Location,
};

use axum::{
    Router,
    extract::{Request, State},
    http::{StatusCode, request::Parts},
    response::{IntoResponse, Redirect, Response},
    routing::{self, MethodRouter},
};

use crate::{Get, UrlPath, UrlPathParameters};

/// The routes of the URL types an app answers, from which the library builds the app's router.
pub struct UrlRoutes<S> {
    routes: Vec<UrlRouteGivenToAxum<S>>,
}

/// A URL type the app answers: its path, with the type of each parameter where the parameter
/// goes, and the line of the app that added it.
#[derive(Debug, Clone)]
struct UrlRoute {
    url_type_name: &'static str,
    path: String,
    source_location: &'static Location<'static>,
}

struct UrlRouteGivenToAxum<S> {
    route: UrlRoute,
    axum_path: String,
    method_router: MethodRouter<S>,
}

impl<S> UrlRoutes<S>
where
    S: Clone + Send + Sync + 'static,
{
    pub fn new() -> Self {
        Self { routes: Vec::new() }
    }

    /// GET at a URL of `U` is answered by the controller and the presenter of `U`.
    ///
    /// Which route answers a request that two could is axum's to say, not the library's.
    ///
    /// ```
    /// # use axum::http::request::Parts;
    /// # use htmx_rust::{Answer, Get, Html, ResourceUrl, UrlPath, UrlRoutes, View};
    /// # struct ReportsView;
    /// # impl View for ReportsView {
    /// #     fn draw(&self) -> Html {
    /// #         Html::trusted("<h1>Reports</h1>")
    /// #     }
    /// # }
    /// struct ReportsUrl;
    ///
    /// impl ResourceUrl for ReportsUrl {
    ///     type Parameters = ();
    ///
    ///     const PATH: UrlPath = UrlPath::ROOT.segment("doctors").segment("reports");
    /// #
    /// #     fn from_parameters((): ()) -> Self {
    /// #         Self
    /// #     }
    /// #
    /// #     fn parameters(&self) {}
    /// }
    /// # impl Get for ReportsUrl {
    /// #     type State = ();
    /// #     type Resource = ();
    /// #     type View = ReportsView;
    /// #
    /// #     async fn get(self, _request: &Parts, _state: &()) {}
    /// #
    /// #     fn present((): ()) -> Answer<ReportsView> {
    /// #         Answer::ok(ReportsView)
    /// #     }
    /// # }
    ///
    /// let routes = UrlRoutes::new().route_get_to::<ReportsUrl>();
    /// ```
    ///
    /// A `U` whose path holds a text segment that is empty, `.` or `..` does not compile.
    /// `cargo build`, `cargo test` and `cargo run` say so; `cargo check` does not:
    ///
    /// ```compile_fail,E0080
    /// # use axum::http::request::Parts;
    /// # use htmx_rust::{Answer, Get, Html, ResourceUrl, UrlPath, UrlRoutes, View};
    /// # struct ReportsView;
    /// # impl View for ReportsView {
    /// #     fn draw(&self) -> Html {
    /// #         Html::trusted("<h1>Reports</h1>")
    /// #     }
    /// # }
    /// struct ReportsUrl;
    ///
    /// impl ResourceUrl for ReportsUrl {
    ///     type Parameters = ();
    ///
    ///     const PATH: UrlPath = UrlPath::ROOT.segment("doctors").segment("..");
    /// #
    /// #     fn from_parameters((): ()) -> Self {
    /// #         Self
    /// #     }
    /// #
    /// #     fn parameters(&self) {}
    /// }
    /// # impl Get for ReportsUrl {
    /// #     type State = ();
    /// #     type Resource = ();
    /// #     type View = ReportsView;
    /// #
    /// #     async fn get(self, _request: &Parts, _state: &()) {}
    /// #
    /// #     fn present((): ()) -> Answer<ReportsView> {
    /// #         Answer::ok(ReportsView)
    /// #     }
    /// # }
    ///
    /// let routes = UrlRoutes::new().route_get_to::<ReportsUrl>();
    /// ```
    #[track_caller]
    pub fn route_get_to<U>(mut self) -> Self
    where
        U: Get<State = S> + 'static,
    {
        const {
            if U::PATH.holds_a_text_segment_that_is_empty_or_dots() {
                panic!(
                    "the path of this URL type holds a text segment that is empty, `.` or `..`, which a segment never is"
                );
            }
        }
        self.routes.push(UrlRouteGivenToAxum {
            route: UrlRoute {
                url_type_name: type_name::<U>(),
                path: path_with_the_type_of_each_parameter(&U::PATH),
                source_location: Location::caller(),
            },
            axum_path: axum_path(&U::PATH),
            method_router: routing::get(answer_get::<U>),
        });
        self
    }

    /// A plain axum router that answers at every route added.
    ///
    /// What axum would refuse with a panic is returned as an error that names the URL types
    /// and the lines that added them.
    pub fn router(self) -> Result<Router<S>, UrlRoutesAtOnePlace> {
        let mut router = Router::new().without_v07_checks();
        let mut routed = Vec::<(String, UrlRoute)>::new();
        for UrlRouteGivenToAxum {
            route,
            axum_path,
            method_router,
        } in self.routes
        {
            if let Some((_, first)) = routed
                .iter()
                .find(|(earlier_axum_path, _)| *earlier_axum_path == axum_path)
            {
                return Err(UrlRoutesAtOnePlace {
                    first: first.clone(),
                    second: route,
                });
            }
            router = router.route(&axum_path, method_router);
            routed.push((axum_path, route));
        }
        Ok(router)
    }
}

impl<S> Default for UrlRoutes<S>
where
    S: Clone + Send + Sync + 'static,
{
    fn default() -> Self {
        Self::new()
    }
}

/// A path as axum writes one: each parameter is its position between braces, so two paths that
/// are the same but for the types of their parameters are written the same.
fn axum_path<Parameters>(path: &UrlPath<Parameters>) -> String {
    fmt::from_fn(|output| {
        path.write_with_each_parameter_written_by(output, &|position, output| {
            write!(output, "{{{position}}}")
        })
    })
    .to_string()
}

/// A path as an error shows it: the name of the type of each parameter between braces.
fn path_with_the_type_of_each_parameter<Parameters: UrlPathParameters>(
    path: &UrlPath<Parameters>,
) -> String {
    fmt::from_fn(|output| {
        path.write_with_each_parameter_written_by(output, &|position, output| {
            output.write_char('{')?;
            Parameters::write_type_name_of_parameter_at(position, output)?;
            output.write_char('}')
        })
    })
    .to_string()
}

/// Answers GET at a path axum routed to `U` with what the controller and the presenter of `U`
/// give, unless the library answers before them.
async fn answer_get<U: Get>(State(state): State<U::State>, request: Request) -> Response {
    let (request, _body) = request.into_parts();
    let url = match url_or_answer_before_the_controller::<U>(&request) {
        ControlFlow::Continue(url) => url,
        ControlFlow::Break(answer_before_the_controller) => return answer_before_the_controller,
    };
    U::present(url.get(&request, &state).await).into_response()
}

/// The URL of `U` the request asks for, when its path is the text that URL prints. Otherwise
/// the library answers: `404` when the path does not read as a URL of `U`, and `308` to the
/// text the URL prints when the path is another spelling of it, or `500` when a parameter of
/// the URL fails to print.
fn url_or_answer_before_the_controller<U: Get>(request: &Parts) -> ControlFlow<Response, U> {
    let path = request.uri.path();
    let Some(url) = U::from_path(path) else {
        return ControlFlow::Break(StatusCode::NOT_FOUND.into_response());
    };
    if url.prints_exactly(path) {
        return ControlFlow::Continue(url);
    }
    let mut printed_url = String::new();
    let printed = match request.uri.query() {
        Some(query) => write!(printed_url, "{}?{query}", url.display()),
        None => write!(printed_url, "{}", url.display()),
    };
    ControlFlow::Break(match printed {
        Ok(()) => Redirect::permanent(&printed_url).into_response(),
        Err(fmt::Error) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    })
}

/// Two routes answer GET at one place, which axum refuses: their paths are the same but for
/// the types of their parameters.
#[derive(Debug)]
pub struct UrlRoutesAtOnePlace {
    first: UrlRoute,
    second: UrlRoute,
}

impl fmt::Display for UrlRoutesAtOnePlace {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "two URL types answer GET at one place, which axum refuses: {} and {}",
            self.first, self.second
        )
    }
}

impl fmt::Display for UrlRoute {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "`{}` at `{}` ({})",
            self.url_type_name, self.path, self.source_location
        )
    }
}

impl Error for UrlRoutesAtOnePlace {}
