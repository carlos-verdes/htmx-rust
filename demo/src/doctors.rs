use axum::http::request::Parts;
use htmx_rust::{
    Answer, Get, Html, RelatedUrl, Resource, ResourceUrl, ResourceUrlAsText, UrlPattern, View,
    relation::{Next, Previous},
};
use maud::html;

use crate::{
    clinic::Clinic, doctor::Doctor, document::document, page_number::PageNumber,
    specialty::Specialty,
};

pub struct DoctorsUrl {
    specialty: Option<Specialty>,
    page: Option<PageNumber>,
}

impl DoctorsUrl {
    pub fn of_the_first_page(specialty: Option<Specialty>) -> Self {
        Self::of_page(specialty, PageNumber::FIRST)
    }

    fn of_page(specialty: Option<Specialty>, page: PageNumber) -> Self {
        Self {
            specialty,
            page: (page != PageNumber::FIRST).then_some(page),
        }
    }
}

impl ResourceUrl for DoctorsUrl {
    type Parameters = (Option<Specialty>, Option<PageNumber>);

    const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
        .segment("doctors")
        .query_parameter::<Option<Specialty>>("specialty")
        .query_parameter::<Option<PageNumber>>("page");

    fn from_parameters((specialty, page): Self::Parameters) -> Self {
        Self { specialty, page }
    }

    fn parameters(&self) -> (&Option<Specialty>, &Option<PageNumber>) {
        (&self.specialty, &self.page)
    }
}

impl Get for DoctorsUrl {
    type State = Clinic;
    type Resource = DoctorsFound;
    type View = DoctorsFoundView;

    async fn get(self, _request: &Parts, clinic: &Clinic) -> DoctorsFound {
        clinic
            .find_doctors(self.specialty, self.page.unwrap_or(PageNumber::FIRST))
            .await
    }

    fn present(found: DoctorsFound) -> Answer<DoctorsFoundView> {
        Answer::ok(DoctorsFoundView(found))
    }
}

pub struct DoctorsFound {
    pub specialty: Option<Specialty>,
    pub page: PageNumber,
    pub doctors: Vec<Doctor>,
    pub more_follow: bool,
}

impl Resource for DoctorsFound {
    type CanonicalUrl = DoctorsUrl;

    fn canonical_url(&self) -> DoctorsUrl {
        DoctorsUrl::of_page(self.specialty, self.page)
    }
}

impl RelatedUrl<Next> for DoctorsFound {
    type Url = DoctorsUrl;

    fn related_url(&self, _: Next) -> Option<DoctorsUrl> {
        let next_page = self.page.next().filter(|_| self.more_follow)?;
        Some(DoctorsUrl::of_page(self.specialty, next_page))
    }
}

impl RelatedUrl<Previous> for DoctorsFound {
    type Url = DoctorsUrl;

    fn related_url(&self, _: Previous) -> Option<DoctorsUrl> {
        let previous_page = self.page.previous()?;
        Some(DoctorsUrl::of_page(self.specialty, previous_page))
    }
}

pub struct DoctorsFoundView(DoctorsFound);

impl View for DoctorsFoundView {
    fn draw(&self) -> Html {
        let found = &self.0;
        let searched = found.specialty.map_or("All doctors", Specialty::name);
        let page = found.page;
        let previous = found.related_url(Previous);
        let next = found.related_url(Next);
        document(
            &format!("{searched}, page {page}"),
            html! {
                h1 { (searched) }
                p { "Page " (page) }
                @if found.doctors.is_empty() {
                    p { "No doctors on this page." }
                }
                ul {
                    @for doctor in &found.doctors {
                        li {
                            a href=(doctor.canonical_url().display()) { (doctor.name) }
                            ", " (doctor.specialty.name())
                        }
                    }
                }
                @if previous.is_some() || next.is_some() {
                    nav {
                        ul {
                            @if let Some(previous) = previous {
                                li { a rel="prev" href=(previous.display()) { "Previous" } }
                            }
                            @if let Some(next) = next {
                                li { a rel="next" href=(next.display()) { "Next" } }
                            }
                        }
                    }
                }
            },
        )
    }
}
