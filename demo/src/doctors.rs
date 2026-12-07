use axum::http::request::Parts;
use htmx_rust::{
    Answer, Get, Html, RelatedUrl, Resource, ResourceUrl, ResourceUrlAsText, UrlPattern, View,
    relation::{Next, Previous, Up},
};
use maud::html;

use crate::{
    clinic::Clinic, doctor::Doctor, head::title_and_canonical_link, home::HomeUrl,
    page_number::PageNumber, specialty::Specialty,
};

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

impl RelatedUrl<Up> for DoctorsFound {
    type Url = HomeUrl;

    fn related_url(&self, _: Up) -> Option<HomeUrl> {
        Some(HomeUrl)
    }
}

impl RelatedUrl<Next> for DoctorsFound {
    type Url = DoctorsUrl;

    fn related_url(&self, _: Next) -> Option<DoctorsUrl> {
        let next_page = self.searched.page.next().filter(|_| self.more_follow)?;
        Some(DoctorsUrl::of(self.searched.on_page(next_page)))
    }
}

impl RelatedUrl<Previous> for DoctorsFound {
    type Url = DoctorsUrl;

    fn related_url(&self, _: Previous) -> Option<DoctorsUrl> {
        let previous_page = self.searched.page.previous()?;
        Some(DoctorsUrl::of(self.searched.on_page(previous_page)))
    }
}

pub struct DoctorsFoundView(DoctorsFound);

impl DoctorsFoundView {
    fn name_of_what_was_searched(&self) -> &'static str {
        self.0
            .searched
            .specialty
            .map_or("All doctors", Specialty::name)
    }
}

impl View for DoctorsFoundView {
    fn draw_head(&self) -> Html {
        let found = &self.0;
        title_and_canonical_link(
            &format!(
                "{}, page {}",
                self.name_of_what_was_searched(),
                found.searched.page
            ),
            found.canonical_url().display(),
        )
    }

    fn draw(&self) -> Html {
        let found = &self.0;
        let previous = found.related_url(Previous);
        let next = found.related_url(Next);
        html! {
            h1 { (self.name_of_what_was_searched()) }
            p { "Page " (found.searched.page) }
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
        }
        .into()
    }
}
