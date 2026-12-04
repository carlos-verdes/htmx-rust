use std::{any::type_name, error::Error, fmt, panic::Location};

use axum::{
    Router,
    extract::{Request, State},
    routing::{self, MethodRouter},
};

use crate::{Answer, Get};

/// The routes of the URL types an app answers, from which the library builds the app's router.
pub struct UrlRoutes<S> {
    routes: Vec<(UrlRoute, MethodRouter<S>)>,
}

/// A URL type the app answers: its path, and the line of the app that added it.
#[derive(Debug, Clone)]
struct UrlRoute {
    url_type_name: &'static str,
    path: String,
    source_location: &'static Location<'static>,
}

impl<S> UrlRoutes<S>
where
    S: Clone + Send + Sync + 'static,
{
    pub fn new() -> Self {
        Self { routes: Vec::new() }
    }

    /// GET at the path of `U` is answered by the controller and the presenter of `U`.
    #[track_caller]
    pub fn route_get_to<U>(mut self) -> Self
    where
        U: Get<State = S, Parameters = ()> + 'static,
    {
        let route = UrlRoute {
            url_type_name: type_name::<U>(),
            path: U::PATH.to_string(),
            source_location: Location::caller(),
        };
        self.routes.push((route, routing::get(answer_get::<U>)));
        self
    }

    /// A plain axum router that answers at every route added.
    pub fn router(self) -> Result<Router<S>, OverlappingUrlRoutes> {
        let mut router = Router::new().without_v07_checks();
        let mut routed = Vec::<UrlRoute>::new();
        for (route, method_router) in self.routes {
            if let Some(first) = routed.iter().find(|earlier| earlier.path == route.path) {
                return Err(OverlappingUrlRoutes {
                    first: first.clone(),
                    second: route,
                });
            }
            router = router.route(&route.path, method_router);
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

async fn answer_get<U: Get>(State(state): State<U::State>, request: Request) -> Answer<U::View> {
    let (request, _body) = request.into_parts();
    U::present(U::get(&request, &state).await)
}

/// Two routes answer GET at one path, so a request there has no single answer.
#[derive(Debug)]
pub struct OverlappingUrlRoutes {
    first: UrlRoute,
    second: UrlRoute,
}

impl fmt::Display for OverlappingUrlRoutes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "two URL routes answer GET at paths that overlap: {} and {}",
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

impl Error for OverlappingUrlRoutes {}
