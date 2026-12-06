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

use crate::{Get, UrlPath};

/// The routes of the URL types an app answers, from which the library builds the app's router.
pub struct UrlRoutes<S> {
    routes: Vec<(UrlRoute, MethodRouter<S>)>,
    first_text_segment_refused: Option<TextSegmentRefused>,
}

/// A URL type the app answers: its path as axum writes a route, and the line of the app that
/// added it.
#[derive(Debug, Clone)]
struct UrlRoute {
    url_type_name: &'static str,
    axum_route: String,
    source_location: &'static Location<'static>,
}

impl<S> UrlRoutes<S>
where
    S: Clone + Send + Sync + 'static,
{
    pub fn new() -> Self {
        Self {
            routes: Vec::new(),
            first_text_segment_refused: None,
        }
    }

    /// GET at a URL of `U` is answered by the controller and the presenter of `U`.
    ///
    /// The library decides neither precedence nor exclusivity between routes: axum does. A
    /// text beside a parameter, such as `/doctors/new` and `/doctors/{doctor}`, are two routes,
    /// and axum says which one answers `/doctors/new`.
    #[track_caller]
    pub fn route_get_to<U>(mut self) -> Self
    where
        U: Get<State = S> + 'static,
    {
        let route = UrlRoute {
            url_type_name: type_name::<U>(),
            axum_route: axum_route(&U::PATH),
            source_location: Location::caller(),
        };
        if let Some(text_segment) = U::PATH.text_segment_that_is_empty_or_dots() {
            self.first_text_segment_refused
                .get_or_insert_with(|| TextSegmentRefused {
                    route: route.clone(),
                    text_segment,
                });
        }
        self.routes.push((route, routing::get(answer_get::<U>)));
        self
    }

    /// A plain axum router that answers at every route added.
    ///
    /// What axum would refuse with a panic is returned as an error that names the URL types
    /// and the lines that added them.
    pub fn router(self) -> Result<Router<S>, UrlRoutesError> {
        if let Some(text_segment_refused) = self.first_text_segment_refused {
            return Err(UrlRoutesError::TextSegmentRefused(text_segment_refused));
        }
        let mut router = Router::new().without_v07_checks();
        let mut routed = Vec::<UrlRoute>::new();
        for (route, method_router) in self.routes {
            if let Some(first) = routed
                .iter()
                .find(|earlier| earlier.axum_route == route.axum_route)
            {
                return Err(UrlRoutesError::UrlRouteRepeated(UrlRouteRepeated {
                    first: first.clone(),
                    second: route,
                }));
            }
            router = router.route(&route.axum_route, method_router);
            routed.push(route);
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

/// A path as axum writes a route: each parameter is its position between braces, so two paths
/// with a parameter at the same place give the same route.
fn axum_route<Parameters>(path: &UrlPath<Parameters>) -> String {
    fmt::from_fn(|output| {
        path.write_with_each_parameter_written_by(output, &|position, output| {
            write!(output, "{{{position}}}")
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
    if url.is_printed_as(path) {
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

/// Why the routes an app added cannot be one router.
#[derive(Debug)]
pub enum UrlRoutesError {
    UrlRouteRepeated(UrlRouteRepeated),
    TextSegmentRefused(TextSegmentRefused),
}

impl fmt::Display for UrlRoutesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UrlRouteRepeated(url_route_repeated) => url_route_repeated.fmt(formatter),
            Self::TextSegmentRefused(text_segment_refused) => text_segment_refused.fmt(formatter),
        }
    }
}

impl Error for UrlRoutesError {}

/// The path of a route holds a text segment that is empty, `.` or `..`, which a segment never
/// is.
#[derive(Debug)]
pub struct TextSegmentRefused {
    route: UrlRoute,
    text_segment: &'static str,
}

impl fmt::Display for TextSegmentRefused {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} holds the text segment `{}`: a segment is never empty, `.` or `..`",
            self.route, self.text_segment
        )
    }
}

impl Error for TextSegmentRefused {}

/// Two URL types give axum the same route for GET, which axum refuses: their paths are the
/// same but for the types of their parameters.
#[derive(Debug)]
pub struct UrlRouteRepeated {
    first: UrlRoute,
    second: UrlRoute,
}

impl fmt::Display for UrlRouteRepeated {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "two URL types answer GET at one route, which axum refuses: {} and {}",
            self.first, self.second
        )
    }
}

impl fmt::Display for UrlRoute {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "`{}` at `{}` ({})",
            self.url_type_name, self.axum_route, self.source_location
        )
    }
}

impl Error for UrlRouteRepeated {}
