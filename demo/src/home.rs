use axum::http::request::Parts;
use htmx_rust::{
    Answer, DrawnInside, Get, Html, NoUrl, RelatedUrl, Resource, ResourceUrl, ResourceUrlAsText,
    UrlPattern, View, ViewWithOutlet, relation::Up,
};
use maud::{DOCTYPE, Markup, html};

use crate::{
    clinic::Clinic,
    doctors::{DoctorsSearch, DoctorsUrl},
    head::title_and_canonical_link,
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

impl RelatedUrl<Up> for Home {
    type Url = NoUrl;

    fn related_url(&self, _: Up) -> Option<NoUrl> {
        None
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

impl HomeView {
    fn draw_links_to_each_search(&self) -> Markup {
        let home = &self.0;
        let all_doctors = DoctorsSearch::first_page_of(None);
        html! {
            nav aria-label="Doctors" {
                ul {
                    @if let Some(url_of_all_doctors) = home.related_url(AllDoctors) {
                        li { a href=(url_of_all_doctors.display()) { (all_doctors.name()) } }
                    }
                    @for specialty in home.specialties {
                        @if let Some(url_of_its_doctors) = home.related_url(DoctorsOf(*specialty)) {
                            li { a href=(url_of_its_doctors.display()) { (specialty.name()) } }
                        }
                    }
                }
            }
        }
    }
}

impl View for HomeView {
    fn draw_head(&self) -> Html {
        let home = &self.0;
        title_and_canonical_link(home.clinic, home.canonical_url().display())
    }

    fn draw(&self) -> Html {
        self.draw_around(&DrawnInside {
            head_of_innermost_view: self.draw_head(),
            content: html! {
                h1 { (self.0.clinic) }
                p { "The links above search its doctors." }
            }
            .into(),
        })
    }
}

impl ViewWithOutlet for HomeView {
    fn draw_around(&self, drawn_inside: &DrawnInside) -> Html {
        let home = &self.0;
        html! {
            (DOCTYPE)
            html lang="en" {
                head {
                    meta charset="utf-8";
                    meta name="viewport" content="width=device-width, initial-scale=1";
                    (drawn_inside.head_of_innermost_view)
                }
                body {
                    header {
                        a href=(home.canonical_url().display()) { (home.clinic) }
                        (self.draw_links_to_each_search())
                    }
                    main { (drawn_inside.content) }
                }
            }
        }
        .into()
    }
}
