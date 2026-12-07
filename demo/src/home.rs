use axum::http::request::Parts;
use htmx_rust::{
    Answer, DrawnInOutlet, Get, Html, NoUrl, RelatedUrl, Resource, ResourceUrl, ResourceUrlAsText,
    UpLink, UrlPattern, View, ViewWithOutlet,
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

impl UpLink for Home {
    type Url = NoUrl;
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
    fn draw_document(&self, head: &Html, drawn_in_outlet: &Markup) -> Html {
        let home = &self.0;
        html! {
            (DOCTYPE)
            html lang="en" {
                head {
                    meta charset="utf-8";
                    meta name="viewport" content="width=device-width, initial-scale=1";
                    (head)
                }
                body {
                    header {
                        a href=(home.canonical_url().display()) { (home.clinic) }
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
                    }
                    main { (drawn_in_outlet) }
                }
            }
        }
        .into()
    }
}

impl View for HomeView {
    fn draw_head(&self) -> Html {
        let home = &self.0;
        title_and_canonical_link(home.clinic, home.canonical_url().display())
    }

    fn draw(&self) -> Html {
        self.draw_document(
            &self.draw_head(),
            &html! {
                h1 { (self.0.clinic) }
                p { "Find a doctor by specialty." }
            },
        )
    }
}

impl ViewWithOutlet for HomeView {
    fn draw_around(&self, drawn_in_outlet: &DrawnInOutlet) -> Html {
        self.draw_document(&drawn_in_outlet.head, &html! { (drawn_in_outlet.content) })
    }
}
