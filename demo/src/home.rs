use axum::http::request::Parts;
use htmx_rust::{
    Answer, Get, Html, Related, Relation, Resource, ResourceUrl, ResourceUrlAsText, Url,
    UrlPattern, View,
};
use maud::html;

use crate::{
    clinic::Clinic,
    doctors::{self, DOCTORS, DoctorsSearch, DoctorsUrl},
    document::document,
    specialty::Specialty,
};

pub struct HomeUrl;

impl ResourceUrl for HomeUrl {
    type Parameters = ();

    const URL_PATTERN: UrlPattern = UrlPattern::ROOT;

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
    pub specialties: &'static [Specialty],
}

impl Resource for Home {
    type CanonicalUrl = HomeUrl;

    fn canonical_url(&self) -> HomeUrl {
        HomeUrl
    }
}

impl Related for Home {
    fn get_related_url(&self, relation: Relation) -> Option<Url> {
        match relation {
            doctors::DOCTORS => Some(DoctorsUrl::of(DoctorsSearch::first_page_of(None)).into()),
            _ => None,
        }
    }
}

pub struct HomeView(Home);

impl View for HomeView {
    fn draw(&self) -> Html {
        let home = &self.0;
        document(
            home.clinic,
            home.canonical_url().display(),
            html! {
                h1 { (home.clinic) }
                nav {
                    ul {
                        @if let Some(all_doctors) = home.get_related_url(DOCTORS) {
                            li { a href=(all_doctors) { "All doctors" } }
                        }
                        @for specialty in home.specialties {
                            @if let Some(its_doctors) = specialty.get_related_url(DOCTORS) {
                                li { a href=(its_doctors) { (specialty.name()) } }
                            }
                        }
                    }
                }
            },
        )
    }
}
