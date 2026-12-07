use std::num::NonZeroU64;

use axum::http::request::Parts;
use htmx_rust::{
    Answer, Get, Html, RelatedUrl, Resource, ResourceUrl, ResourceUrlAsText, UrlPattern, View,
    relation::{Next, Previous},
};
use maud::html;

use crate::{clinic::Clinic, doctor::Doctor, document::document, specialty::Specialty};

const FIRST_PAGE: NonZeroU64 = NonZeroU64::MIN;

pub struct DoctorsUrl {
    specialty: Option<Specialty>,
    page: Option<NonZeroU64>,
}

impl DoctorsUrl {
    pub fn of_the_first_page(specialty: Option<Specialty>) -> Self {
        Self {
            specialty,
            page: None,
        }
    }

    fn of_page(specialty: Option<Specialty>, page: NonZeroU64) -> Self {
        Self {
            specialty,
            page: (page != FIRST_PAGE).then_some(page),
        }
    }
}

impl ResourceUrl for DoctorsUrl {
    type Parameters = (Option<Specialty>, Option<NonZeroU64>);

    const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
        .segment("doctors")
        .query_parameter::<Option<Specialty>>("specialty")
        .query_parameter::<Option<NonZeroU64>>("page");

    fn from_parameters((specialty, page): Self::Parameters) -> Self {
        Self { specialty, page }
    }

    fn parameters(&self) -> (&Option<Specialty>, &Option<NonZeroU64>) {
        (&self.specialty, &self.page)
    }
}

impl Get for DoctorsUrl {
    type State = Clinic;
    type Resource = DoctorsFound;
    type View = DoctorsFoundView;

    async fn get(self, _request: &Parts, clinic: &Clinic) -> DoctorsFound {
        clinic
            .find_doctors(self.specialty, self.page.unwrap_or(FIRST_PAGE))
            .await
    }

    fn present(found: DoctorsFound) -> Answer<DoctorsFoundView> {
        Answer::ok(DoctorsFoundView(found))
    }
}

pub struct DoctorsFound {
    pub specialty: Option<Specialty>,
    pub page: NonZeroU64,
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
        let next_page = self.page.checked_add(1).filter(|_| self.more_follow)?;
        Some(DoctorsUrl::of_page(self.specialty, next_page))
    }
}

impl RelatedUrl<Previous> for DoctorsFound {
    type Url = DoctorsUrl;

    fn related_url(&self, _: Previous) -> Option<DoctorsUrl> {
        let previous_page = NonZeroU64::new(self.page.get().checked_sub(1)?)?;
        Some(DoctorsUrl::of_page(self.specialty, previous_page))
    }
}

/// What [`Home`](crate::home::Home) gives the search of every doctor with.
#[derive(Clone, Copy)]
pub struct AllDoctors;

pub struct DoctorsFoundView(DoctorsFound);

impl View for DoctorsFoundView {
    fn draw(&self) -> Html {
        let found = &self.0;
        let searched = found.specialty.map_or("All doctors", Specialty::name);
        document(
            searched,
            html! {
                h1 { (searched) }
                p { "Page " (found.page) }
                @if found.doctors.is_empty() {
                    p { "No doctors." }
                }
                ul {
                    @for doctor in &found.doctors {
                        li {
                            a href=(doctor.canonical_url().display()) { (doctor.name) }
                            ", " (doctor.specialty.name())
                        }
                    }
                }
                nav {
                    @if let Some(previous) = found.related_url(Previous) {
                        a rel="prev" href=(previous.display()) { "Previous" }
                    }
                    @if let Some(next) = found.related_url(Next) {
                        a rel="next" href=(next.display()) { "Next" }
                    }
                }
            },
        )
    }
}
