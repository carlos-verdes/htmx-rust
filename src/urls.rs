use std::{error::Error, fmt};

use axum::{
    Router,
    extract::{Request, State},
    routing,
};

use crate::{Answer, Get, UrlPath};

/// The URLs an app answers, from which the library builds the app's router.
pub struct Urls<S> {
    router: Result<Router<S>, AnsweredTwice>,
    answering_get: Vec<UrlPath>,
}

impl<S> Urls<S>
where
    S: Clone + Send + Sync + 'static,
{
    pub fn new() -> Self {
        Self {
            router: Ok(Router::new()),
            answering_get: Vec::new(),
        }
    }

    /// Adds what answers GET at `U`.
    pub fn get<U>(self) -> Self
    where
        U: Get<State = S> + 'static,
    {
        let Self {
            router,
            mut answering_get,
        } = self;
        let router = router.and_then(|router| {
            if answering_get.contains(&U::PATH) {
                return Err(AnsweredTwice { path: U::PATH });
            }
            answering_get.push(U::PATH);
            Ok(router.route(U::PATH.as_str(), routing::get(answer_get::<U>)))
        });
        Self {
            router,
            answering_get,
        }
    }

    /// A plain axum router that answers at every URL added.
    pub fn router(self) -> Result<Router<S>, AnsweredTwice> {
        self.router
    }
}

impl<S> Default for Urls<S>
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

/// Two URL types answer GET at one path, so a request there has no single answer.
#[derive(Debug, PartialEq, Eq)]
pub struct AnsweredTwice {
    path: UrlPath,
}

impl fmt::Display for AnsweredTwice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "GET at `{}` is answered by more than one URL type",
            self.path
        )
    }
}

impl Error for AnsweredTwice {}
