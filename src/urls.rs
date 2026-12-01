use std::{any::type_name, error::Error, fmt, panic::Location};

use axum::{
    Router,
    extract::{Request, State},
    routing::{self, MethodRouter},
};

use crate::{Answer, Get, UrlPath};

/// The URLs an app answers, from which the library builds the app's router.
pub struct Urls<S> {
    answering_get: Vec<GetAt<S>>,
}

struct GetAt<S> {
    path: UrlPath,
    added: Added,
    answer: MethodRouter<S>,
}

impl<S> Urls<S>
where
    S: Clone + Send + Sync + 'static,
{
    pub fn new() -> Self {
        Self {
            answering_get: Vec::new(),
        }
    }

    /// Adds what answers GET at `U`.
    #[track_caller]
    pub fn get<U>(mut self) -> Self
    where
        U: Get<State = S> + 'static,
    {
        self.answering_get.push(GetAt {
            path: U::PATH,
            added: Added {
                url_type: type_name::<U>(),
                at: Location::caller(),
            },
            answer: routing::get(answer_get::<U>),
        });
        self
    }

    /// A plain axum router that answers at every URL added.
    pub fn router(self) -> Result<Router<S>, AnsweredTwice> {
        let mut router = Router::new();
        let mut answered = Vec::<(UrlPath, Added)>::new();
        for GetAt {
            path,
            added,
            answer,
        } in self.answering_get
        {
            if let Some((_, first)) = answered.iter().find(|(earlier, _)| *earlier == path) {
                return Err(AnsweredTwice {
                    path,
                    first: *first,
                    second: added,
                });
            }
            answered.push((path, added));
            router = router.route(path.as_str(), answer);
        }
        Ok(router)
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

/// GET at one path was added twice, so a request there has no single answer.
#[derive(Debug, PartialEq, Eq)]
pub struct AnsweredTwice {
    path: UrlPath,
    first: Added,
    second: Added,
}

/// A URL type, and the line of the app that added it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Added {
    url_type: &'static str,
    at: &'static Location<'static>,
}

impl fmt::Display for AnsweredTwice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "GET at `{}` is answered by {} and by {}",
            self.path, self.first, self.second
        )
    }
}

impl fmt::Display for Added {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "`{}`, added at {}", self.url_type, self.at)
    }
}

impl Error for AnsweredTwice {}
