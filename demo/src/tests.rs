use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use crate::{
    clinic::Clinic,
    doctor::Doctor,
    router_of,
    specialty::Specialty::{Cardiology, Dermatology},
};

/// A page holds three doctors: the cardiologists fill one page and start another, the
/// dermatologists fill one page, and no doctor is a paediatrician.
const DOCTORS: [Doctor; 7] = [
    Doctor::new(1, "Amal Haddad", Cardiology),
    Doctor::new(2, "Bruno Costa", Dermatology),
    Doctor::new(3, "Chen Wei", Cardiology),
    Doctor::new(4, "Dana Novak", Dermatology),
    Doctor::new(5, "Elif Kaya", Cardiology),
    Doctor::new(6, "Farah Khan", Dermatology),
    Doctor::new(7, "Goran Petrov", Cardiology),
];

#[derive(Debug, PartialEq)]
struct Link {
    relation: Option<String>,
    url: String,
    text: String,
}

fn link(url: &str, text: &str) -> Link {
    Link {
        relation: None,
        url: url.to_owned(),
        text: text.to_owned(),
    }
}

fn link_with_relation(relation: &str, url: &str, text: &str) -> Link {
    Link {
        relation: Some(relation.to_owned()),
        ..link(url, text)
    }
}

fn links_drawn_in(html: &str) -> Vec<Link> {
    html.split("<a ")
        .skip(1)
        .map(|from_its_attributes| {
            let (attributes, from_its_text) = from_its_attributes.split_once('>').unwrap();
            let attribute = |name: &str| {
                let (_, from_its_value) = attributes.split_once(&format!("{name}=\""))?;
                let (value, _) = from_its_value.split_once('"')?;
                Some(value.replace("&amp;", "&"))
            };
            Link {
                relation: attribute("rel"),
                url: attribute("href").unwrap(),
                text: from_its_text.split_once("</a>").unwrap().0.to_owned(),
            }
        })
        .collect()
}

async fn answer_of_get(url: &str) -> (StatusCode, String) {
    let request = Request::get(url).body(Body::empty()).unwrap();
    let response = router_of(Clinic::with_doctors("Seaside Clinic", &DOCTORS))
        .unwrap()
        .oneshot(request)
        .await
        .unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

async fn links_drawn_at(url: &str) -> Vec<Link> {
    let (status, html) = answer_of_get(url).await;
    assert_eq!(status, StatusCode::OK, "GET {url}");
    links_drawn_in(&html)
}

fn url_of_the_relation(links: &[Link], relation: &str) -> Option<String> {
    links
        .iter()
        .find(|link| link.relation.as_deref() == Some(relation))
        .map(|link| link.url.clone())
}

fn doctors_linked_to(links: Vec<Link>) -> Vec<Link> {
    links
        .into_iter()
        .filter(|link| link.relation.is_none())
        .collect()
}

async fn doctors_found_by_following_next_from(first_page: &str) -> Vec<Link> {
    let mut doctors = Vec::new();
    let mut page = Some(first_page.to_owned());
    while let Some(url) = page {
        let links = links_drawn_at(&url).await;
        page = url_of_the_relation(&links, "next");
        doctors.extend(doctors_linked_to(links));
    }
    doctors
}

#[tokio::test]
async fn the_home_links_to_the_search_of_all_doctors_and_of_each_specialty() {
    assert_eq!(
        links_drawn_at("/").await,
        [
            link("/doctors", "All doctors"),
            link("/doctors?specialty=cardiology", "Cardiology"),
            link("/doctors?specialty=dermatology", "Dermatology"),
            link("/doctors?specialty=paediatrics", "Paediatrics"),
        ]
    );
}

#[tokio::test]
async fn a_search_links_to_the_canonical_url_of_each_doctor_of_its_page_and_to_the_next_page() {
    assert_eq!(
        links_drawn_at("/doctors?specialty=cardiology").await,
        [
            link("/doctors/1", "Amal Haddad"),
            link("/doctors/3", "Chen Wei"),
            link("/doctors/5", "Elif Kaya"),
            link_with_relation("next", "/doctors?specialty=cardiology&page=2", "Next"),
        ]
    );
}

#[tokio::test]
async fn a_page_between_the_first_and_the_last_links_to_the_previous_and_to_the_next() {
    assert_eq!(
        links_drawn_at("/doctors?page=2").await,
        [
            link("/doctors/4", "Dana Novak"),
            link("/doctors/5", "Elif Kaya"),
            link("/doctors/6", "Farah Khan"),
            link_with_relation("prev", "/doctors", "Previous"),
            link_with_relation("next", "/doctors?page=3", "Next"),
        ]
    );
}

#[tokio::test]
async fn the_last_page_of_a_search_links_to_the_previous_page_and_to_no_next_one() {
    assert_eq!(
        links_drawn_at("/doctors?page=3").await,
        [
            link("/doctors/7", "Goran Petrov"),
            link_with_relation("prev", "/doctors?page=2", "Previous"),
        ]
    );
}

#[tokio::test]
async fn the_second_page_links_to_the_first_by_its_canonical_url_which_holds_no_page() {
    let links = links_drawn_at("/doctors?specialty=cardiology&page=2").await;

    assert_eq!(
        url_of_the_relation(&links, "prev").as_deref(),
        Some("/doctors?specialty=cardiology")
    );
}

#[tokio::test]
async fn the_first_page_asked_for_by_its_number_is_drawn_as_the_first_page_is() {
    assert_eq!(
        answer_of_get("/doctors?page=1").await,
        answer_of_get("/doctors").await
    );
}

#[tokio::test]
async fn following_next_from_the_first_page_finds_every_doctor_once() {
    assert_eq!(
        doctors_found_by_following_next_from("/doctors").await,
        [
            link("/doctors/1", "Amal Haddad"),
            link("/doctors/2", "Bruno Costa"),
            link("/doctors/3", "Chen Wei"),
            link("/doctors/4", "Dana Novak"),
            link("/doctors/5", "Elif Kaya"),
            link("/doctors/6", "Farah Khan"),
            link("/doctors/7", "Goran Petrov"),
        ]
    );
}

#[tokio::test]
async fn following_next_from_the_search_of_a_specialty_finds_only_its_doctors_each_once() {
    assert_eq!(
        doctors_found_by_following_next_from("/doctors?specialty=cardiology").await,
        [
            link("/doctors/1", "Amal Haddad"),
            link("/doctors/3", "Chen Wei"),
            link("/doctors/5", "Elif Kaya"),
            link("/doctors/7", "Goran Petrov"),
        ]
    );
}

#[tokio::test]
async fn a_search_whose_doctors_fill_exactly_one_page_links_to_no_other_page() {
    assert_eq!(
        links_drawn_at("/doctors?specialty=dermatology").await,
        [
            link("/doctors/2", "Bruno Costa"),
            link("/doctors/4", "Dana Novak"),
            link("/doctors/6", "Farah Khan"),
        ]
    );
}

#[tokio::test]
async fn a_search_that_finds_no_doctor_answers_200_with_no_link() {
    assert_eq!(links_drawn_at("/doctors?specialty=paediatrics").await, []);
}

#[tokio::test]
async fn a_page_past_the_last_answers_200_with_no_doctor_and_no_next_page() {
    assert_eq!(
        links_drawn_at("/doctors?page=4").await,
        [link_with_relation("prev", "/doctors?page=3", "Previous")]
    );
}

#[tokio::test]
async fn the_largest_page_number_answers_200_with_no_doctor_and_no_next_page() {
    assert_eq!(
        links_drawn_at("/doctors?page=18446744073709551615").await,
        [link_with_relation(
            "prev",
            "/doctors?page=18446744073709551614",
            "Previous"
        )]
    );
}

#[tokio::test]
async fn a_specialty_the_clinic_does_not_have_answers_404() {
    let (status, _) = answer_of_get("/doctors?specialty=astrology").await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn page_zero_answers_404() {
    let (status, _) = answer_of_get("/doctors?page=0").await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}
