use axum::http::request::Parts;
use htmx_rust::{Answer, Get, Html, Resource, ResourceUrl, UrlPath, View};
use maud::{DOCTYPE, html};

use crate::Clinic;

pub struct HomeUrl;

impl ResourceUrl for HomeUrl {
    type Parameters = ();

    const PATH: UrlPath = UrlPath::ROOT;

    fn from_parameters((): ()) -> Self {
        Self
    }

    fn parameters(&self) {}
}

impl Get for HomeUrl {
    type State = Clinic;
    type Resource = Home;
    type View = HomeView;

    async fn get(self, _request: &Parts, clinic: &Clinic) -> Home {
        clinic.home().await
    }

    fn present(home: Home) -> Answer<HomeView> {
        Answer::ok(HomeView(home))
    }
}

pub struct Home {
    pub clinic: &'static str,
}

impl Resource for Home {
    type CanonicalUrl = HomeUrl;

    fn canonical_url(&self) -> HomeUrl {
        HomeUrl
    }
}

pub struct HomeView(Home);

impl View for HomeView {
    fn draw(&self) -> Html {
        html! {
            (DOCTYPE)
            html lang="en" {
                head {
                    meta charset="utf-8";
                    meta name="viewport" content="width=device-width, initial-scale=1";
                    title { (self.0.clinic) }
                }
                body {
                    main {
                        h1 { (self.0.clinic) }
                    }
                }
            }
        }
        .into()
    }
}
