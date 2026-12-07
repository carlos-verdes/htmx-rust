use axum::http::request::Parts;
use htmx_rust::{
    Answer, Get, Html, RelatedUrl, Resource, ResourceUrl, ResourceUrlAsText, UrlPattern, View,
};
use maud::html;

use crate::{
    clinic::Clinic,
    doctors::{DoctorsSearch, DoctorsUrl},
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

#[derive(Clone, Copy)]
pub struct AllDoctors;

impl RelatedUrl<AllDoctors> for Home {
    type Url = DoctorsUrl;

    fn related_url(&self, _: AllDoctors) -> Option<DoctorsUrl> {
        Some(DoctorsUrl::of(DoctorsSearch::first_page_of(None)))
    }
}

#[derive(Clone, Copy)]
pub struct DoctorsOf(pub Specialty);

impl RelatedUrl<DoctorsOf> for Home {
    type Url = DoctorsUrl;

    fn related_url(&self, DoctorsOf(specialty): DoctorsOf) -> Option<DoctorsUrl> {
        self.specialties
            .contains(&specialty)
            .then(|| DoctorsUrl::of(DoctorsSearch::first_page_of(Some(specialty))))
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
                        @if let Some(all_doctors) = home.related_url(AllDoctors) {
                            li { a href=(all_doctors.display()) { "All doctors" } }
                        }
                        @for specialty in home.specialties {
                            @if let Some(its_doctors) = home.related_url(DoctorsOf(*specialty)) {
                                li { a href=(its_doctors.display()) { (specialty.name()) } }
                            }
                        }
                    }
                }
            },
        )
    }
}
