use axum::http::request::Parts;
use htmx_rust::{
    Answer, Get, Html, Related, Relation, Resource, ResourceUrl, ResourceUrlAsText, Url,
    UrlPattern, View,
};
use maud::html;

use crate::{
    clinic::Clinic, doctor::Doctor, document::document, page_number::PageNumber,
    specialty::Specialty,
};

pub const DOCTORS: Relation = Relation::named("doctors");

#[derive(Clone, Copy)]
pub struct DoctorsSearch {
    pub specialty: Option<Specialty>,
    pub page: PageNumber,
}

impl DoctorsSearch {
    pub fn first_page_of(specialty: Option<Specialty>) -> Self {
        Self {
            specialty,
            page: PageNumber::FIRST,
        }
    }

    fn on_page(self, page: PageNumber) -> Self {
        Self { page, ..self }
    }
}

pub struct DoctorsUrl {
    specialty: Option<Specialty>,
    page: Option<PageNumber>,
}

impl DoctorsUrl {
    pub fn of(search: DoctorsSearch) -> Self {
        Self {
            specialty: search.specialty,
            page: (search.page != PageNumber::FIRST).then_some(search.page),
        }
    }

    fn search(&self) -> DoctorsSearch {
        DoctorsSearch {
            specialty: self.specialty,
            page: self.page.unwrap_or(PageNumber::FIRST),
        }
    }
}

impl Related for Specialty {
    fn get_related_url(&self, relation: Relation) -> Option<Url> {
        match relation {
            self::DOCTORS => Some(DoctorsUrl::of(DoctorsSearch::first_page_of(Some(*self))).into()),
            _ => None,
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
        clinic.find_doctors(self.search()).await
    }

    fn present(found: DoctorsFound) -> Answer<DoctorsFoundView> {
        Answer::ok(DoctorsFoundView(found))
    }
}

pub struct DoctorsFound {
    pub searched: DoctorsSearch,
    pub doctors: Vec<Doctor>,
    pub more_follow: bool,
}

impl Resource for DoctorsFound {
    type CanonicalUrl = DoctorsUrl;

    fn canonical_url(&self) -> DoctorsUrl {
        DoctorsUrl::of(self.searched)
    }
}

impl Related for DoctorsFound {
    fn get_related_url(&self, relation: Relation) -> Option<Url> {
        let page = self.searched.page;
        let related_page = match relation {
            Relation::NEXT => page.next().filter(|_| self.more_follow),
            Relation::PREVIOUS => page.previous(),
            _ => None,
        }?;
        Some(DoctorsUrl::of(self.searched.on_page(related_page)).into())
    }
}

pub struct DoctorsFoundView(DoctorsFound);

impl View for DoctorsFoundView {
    fn draw(&self) -> Html {
        let found = &self.0;
        let searched = found
            .searched
            .specialty
            .map_or("All doctors", Specialty::name);
        let page = found.searched.page;
        let previous = found.get_related_url(Relation::PREVIOUS);
        let next = found.get_related_url(Relation::NEXT);
        document(
            &format!("{searched}, page {page}"),
            found.canonical_url().display(),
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
                                li { a rel=(Relation::PREVIOUS) href=(previous) { "Previous" } }
                            }
                            @if let Some(next) = next {
                                li { a rel=(Relation::NEXT) href=(next) { "Next" } }
                            }
                        }
                    }
                }
            },
        )
    }
}
