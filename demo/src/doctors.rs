use axum::http::request::Parts;
use htmx_rust::{
    Answer, Get, Html, Outlet, PathAndQuery, Related, Relation, Resource, ResourceUrl,
    ResourceUrlAsText, UrlPattern, View,
};
use maud::html;

use crate::{
    clinic::Clinic, doctor::Doctor, home::HomeUrl, page_number::PageNumber, specialty::Specialty,
};

pub const DOCTORS: Relation = Relation::named("doctors");

#[derive(Clone, Copy)]
pub struct DoctorsSearch {
    pub specialty: Option<Specialty>,
    pub page: PageNumber,
}

impl DoctorsSearch {
    fn name(&self) -> &'static str {
        self.specialty.map_or("All doctors", Specialty::name)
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
    pub fn of_first_page_of(specialty: Option<Specialty>) -> Self {
        Self {
            specialty,
            page: None,
        }
    }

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
    fn get_related_url(&self, relation: Relation) -> Option<PathAndQuery> {
        match relation {
            self::DOCTORS => DoctorsUrl::of_first_page_of(Some(*self))
                .path_and_query()
                .ok(),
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

impl DoctorsFound {
    fn url_of_page(&self, page: PageNumber) -> Option<PathAndQuery> {
        DoctorsUrl::of(self.searched.on_page(page))
            .path_and_query()
            .ok()
    }
}

impl Related for DoctorsFound {
    fn get_related_url(&self, relation: Relation) -> Option<PathAndQuery> {
        let page = self.searched.page;
        match relation {
            Relation::UP => HomeUrl.path_and_query().ok(),
            Relation::NEXT if self.more_follow => {
                page.next().and_then(|next| self.url_of_page(next))
            }
            Relation::PREVIOUS => page
                .previous()
                .and_then(|previous| self.url_of_page(previous)),
            _ => None,
        }
    }
}

pub struct DoctorsFoundView(DoctorsFound);

impl View for DoctorsFoundView {
    fn title(&self) -> String {
        let searched = self.0.searched;
        format!("{}, page {}", searched.name(), searched.page)
    }

    fn draw(&self, _outlet: &Outlet) -> Html {
        let found = &self.0;
        let previous = found.get_related_url(Relation::PREVIOUS);
        let next = found.get_related_url(Relation::NEXT);
        html! {
            h1 { (found.searched.name()) }
            p { "Page " (found.searched.page) }
            @if found.doctors.is_empty() {
                p { "No doctors on this page." }
            }
            ul {
                @for doctor in &found.doctors {
                    li {
                        a href=[doctor.canonical_url().path_and_query().ok()] { (doctor.name) }
                        ", " (doctor.specialty.name())
                    }
                }
            }
            @if previous.is_some() || next.is_some() {
                nav aria-label="Pages" {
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
        }
        .into()
    }
}
