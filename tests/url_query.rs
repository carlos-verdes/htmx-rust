use htmx_rust::{ResourceUrl, ResourceUrlAsText, UrlLongerThanHttpHolds, UrlPattern};
use proptest::prelude::*;

#[derive(Debug, Clone, PartialEq)]
struct DoctorsUrl {
    name: Option<String>,
    page: Option<u64>,
}

impl ResourceUrl for DoctorsUrl {
    type Parameters = (Option<String>, Option<u64>);

    const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
        .segment("doctors")
        .query_parameter::<Option<String>>("name")
        .query_parameter::<Option<u64>>("page");

    fn from_parameters((name, page): Self::Parameters) -> Self {
        Self { name, page }
    }

    fn parameters(&self) -> (&Option<String>, &Option<u64>) {
        (&self.name, &self.page)
    }
}

fn doctors_url(name: Option<&str>, page: Option<u64>) -> DoctorsUrl {
    DoctorsUrl {
        name: name.map(str::to_owned),
        page,
    }
}

fn doctors_url_of_query(query: &str) -> Option<DoctorsUrl> {
    DoctorsUrl::from_path_and_query("/doctors", Some(query))
}

#[derive(Debug, PartialEq)]
struct DoctorAppointmentsOfADayUrl {
    day: String,
    doctor: u64,
    page: Option<u64>,
}

impl ResourceUrl for DoctorAppointmentsOfADayUrl {
    type Parameters = (String, u64, Option<u64>);

    const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
        .segment("doctors")
        .query_parameter::<String>("day")
        .parameter::<u64>()
        .segment("appointments")
        .query_parameter::<Option<u64>>("page");

    fn from_parameters((day, doctor, page): Self::Parameters) -> Self {
        Self { day, doctor, page }
    }

    fn parameters(&self) -> (&String, &u64, &Option<u64>) {
        (&self.day, &self.doctor, &self.page)
    }
}

fn doctor_appointments_of_a_day_url(
    doctor: u64,
    day: &str,
    page: Option<u64>,
) -> DoctorAppointmentsOfADayUrl {
    DoctorAppointmentsOfADayUrl {
        day: day.to_owned(),
        doctor,
        page,
    }
}

#[test]
fn a_url_prints_its_query_after_its_path_in_the_order_its_parameters_are_added() {
    assert_eq!(
        doctors_url(Some("smith"), Some(2))
            .path_and_query()
            .unwrap()
            .to_string(),
        "/doctors?name=smith&page=2"
    );
    assert_eq!(
        doctor_appointments_of_a_day_url(7, "monday", Some(2))
            .path_and_query()
            .unwrap()
            .to_string(),
        "/doctors/7/appointments?day=monday&page=2"
    );
}

#[test]
fn a_url_prints_nothing_for_a_parameter_it_leaves_out() {
    assert_eq!(
        doctors_url(None, None)
            .path_and_query()
            .unwrap()
            .to_string(),
        "/doctors"
    );
    assert_eq!(
        doctors_url(None, Some(2))
            .path_and_query()
            .unwrap()
            .to_string(),
        "/doctors?page=2"
    );
    assert_eq!(
        doctors_url(Some("smith"), None)
            .path_and_query()
            .unwrap()
            .to_string(),
        "/doctors?name=smith"
    );
}

#[test]
fn a_url_prints_its_query_as_a_form_sends_it() {
    assert_eq!(
        doctors_url(Some("John Smith & Sons/é=?+~*-._"), None)
            .path_and_query()
            .unwrap()
            .to_string(),
        "/doctors?name=John+Smith+%26+Sons%2F%C3%A9%3D%3F%2B%7E*-._"
    );
}

#[test]
fn a_url_prints_a_parameter_every_url_writes_even_when_its_text_is_empty() {
    assert_eq!(
        doctor_appointments_of_a_day_url(7, "", None)
            .path_and_query()
            .unwrap()
            .to_string(),
        "/doctors/7/appointments?day="
    );
}

#[test]
fn a_path_and_a_query_written_as_the_url_type_says_read_as_that_url() {
    assert_eq!(
        doctors_url_of_query("name=smith&page=2"),
        Some(doctors_url(Some("smith"), Some(2)))
    );
    assert_eq!(
        DoctorAppointmentsOfADayUrl::from_path_and_query(
            "/doctors/7/appointments",
            Some("day=monday&page=2")
        ),
        Some(doctor_appointments_of_a_day_url(7, "monday", Some(2)))
    );
}

#[test]
fn a_query_reads_as_the_same_url_in_any_order() {
    assert_eq!(
        doctors_url_of_query("page=2&name=smith"),
        Some(doctors_url(Some("smith"), Some(2)))
    );
}

#[test]
fn a_parameter_a_url_may_leave_out_reads_as_left_out_when_the_query_does_not_write_it() {
    assert_eq!(
        DoctorsUrl::from_path("/doctors"),
        Some(doctors_url(None, None))
    );
    assert_eq!(doctors_url_of_query(""), Some(doctors_url(None, None)));
    assert_eq!(
        doctors_url_of_query("page=2"),
        Some(doctors_url(None, Some(2)))
    );
}

#[test]
fn an_empty_value_of_a_parameter_a_url_may_leave_out_reads_as_left_out() {
    for query_of_a_form_with_empty_fields in ["name=&page=", "name&page", "page=&name="] {
        assert_eq!(
            doctors_url_of_query(query_of_a_form_with_empty_fields),
            Some(doctors_url(None, None)),
            "{query_of_a_form_with_empty_fields}"
        );
    }
    assert_eq!(
        doctors_url_of_query("name=smith&page="),
        Some(doctors_url(Some("smith"), None))
    );
}

#[test]
fn a_parameter_the_url_type_does_not_name_is_not_read() {
    for query in [
        "mode=dark&name=smith&page=2",
        "name=smith&mode=dark&page=2",
        "name=smith&page=2&mode=dark&mode=light",
        "name=smith&&page=2&=&%FF=%FF&names=jones&nam=jones",
    ] {
        assert_eq!(
            doctors_url_of_query(query),
            Some(doctors_url(Some("smith"), Some(2))),
            "{query}"
        );
    }
}

#[test]
fn a_query_reads_as_the_same_url_however_its_names_and_values_are_escaped() {
    for query in [
        "name=John+Smith",
        "name=John%20Smith",
        "name=%4Aohn+Smith",
        "%6Eame=John+Smith",
    ] {
        assert_eq!(
            doctors_url_of_query(query),
            Some(doctors_url(Some("John Smith"), None)),
            "{query}"
        );
    }
    assert_eq!(
        doctors_url_of_query("page=02"),
        Some(doctors_url(None, Some(2)))
    );
}

#[test]
fn a_value_that_does_not_read_as_its_parameter_reads_as_no_url() {
    for query in ["page=two", "page=-2", "page=2.5", "name=%FF", "name=%E9"] {
        assert_eq!(doctors_url_of_query(query), None, "{query}");
    }
}

#[test]
fn a_parameter_written_more_than_once_reads_as_no_url() {
    for query in [
        "name=smith&name=jones",
        "page=2&page=2",
        "name=&name=smith",
        "name=smith&%6Eame=smith",
    ] {
        assert_eq!(doctors_url_of_query(query), None, "{query}");
    }
}

#[test]
fn a_query_without_a_parameter_every_url_of_the_type_writes_reads_as_no_url() {
    assert_eq!(
        DoctorAppointmentsOfADayUrl::from_path("/doctors/7/appointments"),
        None
    );
    assert_eq!(
        DoctorAppointmentsOfADayUrl::from_path_and_query("/doctors/7/appointments", Some("page=2")),
        None
    );
}

#[test]
fn an_empty_value_of_a_parameter_every_url_writes_is_read_by_the_type_of_the_parameter() {
    assert_eq!(
        DoctorAppointmentsOfADayUrl::from_path_and_query("/doctors/7/appointments", Some("day=")),
        Some(doctor_appointments_of_a_day_url(7, "", None))
    );
}

#[test]
fn a_query_that_reads_does_not_make_a_url_of_a_path_that_does_not() {
    assert_eq!(
        DoctorsUrl::from_path_and_query("/surgeons", Some("name=smith")),
        None
    );
    assert_eq!(
        DoctorAppointmentsOfADayUrl::from_path_and_query(
            "/doctors/seven/appointments",
            Some("day=monday")
        ),
        None
    );
}

#[derive(Debug, PartialEq)]
struct HomeUrl {
    page: Option<u64>,
}

impl ResourceUrl for HomeUrl {
    type Parameters = (Option<u64>,);

    const URL_PATTERN: UrlPattern<Self::Parameters> =
        UrlPattern::ROOT.query_parameter::<Option<u64>>("page");

    fn from_parameters((page,): Self::Parameters) -> Self {
        Self { page }
    }

    fn parameters(&self) -> (&Option<u64>,) {
        (&self.page,)
    }
}

#[test]
fn a_url_with_no_segment_reads_the_query_it_prints() {
    let second_page = HomeUrl { page: Some(2) };

    assert_eq!(
        second_page.path_and_query().unwrap().to_string(),
        "/?page=2"
    );
    assert_eq!(
        HomeUrl::from_path_and_query("/", Some("page=2")),
        Some(second_page)
    );
    assert_eq!(HomeUrl::from_path("/"), Some(HomeUrl { page: None }));
    assert_eq!(
        HomeUrl::from_path_and_query("/doctors", Some("page=2")),
        None
    );
}

#[derive(Debug, PartialEq)]
struct AppointmentsOfAPatientInAYearUrl {
    patient: String,
    year: u64,
    reason: Option<String>,
    page: Option<u64>,
}

impl ResourceUrl for AppointmentsOfAPatientInAYearUrl {
    type Parameters = (String, u64, Option<String>, Option<u64>);

    const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
        .segment("patients")
        .parameter::<String>()
        .segment("appointments")
        .parameter::<u64>()
        .query_parameter::<Option<String>>("reason")
        .query_parameter::<Option<u64>>("page");

    fn from_parameters((patient, year, reason, page): Self::Parameters) -> Self {
        Self {
            patient,
            year,
            reason,
            page,
        }
    }

    fn parameters(&self) -> (&String, &u64, &Option<String>, &Option<u64>) {
        (&self.patient, &self.year, &self.reason, &self.page)
    }
}

fn a_text_a_segment_reads_back() -> impl Strategy<Value = String> {
    any::<String>().prop_filter("a segment that is empty or dots reads as no URL", |text| {
        !["", ".", ".."].contains(&text.as_str())
    })
}

const MOST_BYTES_HTTP_HOLDS_IN_A_PATH_AND_QUERY: usize = 65_534;

#[test]
fn a_url_has_a_path_and_query_only_when_it_prints_no_more_than_http_holds() {
    let name_that_fills_what_http_holds =
        "a".repeat(MOST_BYTES_HTTP_HOLDS_IN_A_PATH_AND_QUERY - "/doctors?name=".len());
    let url_as_long_as_http_holds = doctors_url(Some(&name_that_fills_what_http_holds), None);
    let url_one_byte_longer =
        doctors_url(Some(&format!("{name_that_fills_what_http_holds}a")), None);

    assert_eq!(
        url_as_long_as_http_holds
            .path_and_query()
            .unwrap()
            .as_str()
            .len(),
        MOST_BYTES_HTTP_HOLDS_IN_A_PATH_AND_QUERY
    );
    assert_eq!(
        url_one_byte_longer.path_and_query(),
        Err(UrlLongerThanHttpHolds)
    );
}

fn a_name_a_url_reads_back() -> impl Strategy<Value = Option<String>> {
    prop::option::of(
        any::<String>().prop_filter("an empty text reads as a parameter left out", |name| {
            !name.is_empty()
        }),
    )
}

fn a_query_that_names_no_parameter_of_the_doctors() -> impl Strategy<Value = String> {
    prop::collection::vec("(mode|utm_source|nam|pages)(=[a-z+%0-9]{0,4})?", 0..3)
        .prop_map(|parameters| parameters.join("&"))
}

proptest! {
    #[test]
    fn a_query_reads_as_the_same_url_in_every_order(
        day in any::<String>(),
        doctor in any::<u64>(),
        page in any::<u64>(),
        any_order in Just([0_usize, 1, 2]).prop_shuffle(),
    ) {
        let url = DoctorAppointmentsOfADayUrl { day, doctor, page: Some(page) };
        let printed = url.path_and_query().unwrap().to_string();
        let (path, printed_query) = printed.split_once('?').unwrap_or((&printed, ""));
        let written_parameters = printed_query
            .split('&')
            .chain(["mode=dark"])
            .collect::<Vec<_>>();
        let query = any_order
            .iter()
            .filter_map(|place| written_parameters.get(*place).copied())
            .collect::<Vec<_>>()
            .join("&");

        prop_assert_eq!(
            DoctorAppointmentsOfADayUrl::from_path_and_query(path, Some(&query)),
            Some(url)
        );
    }

    #[test]
    fn the_path_and_query_of_a_url_read_back_as_that_url_when_each_of_its_parameters_reads_back(
        patient in a_text_a_segment_reads_back(),
        year in any::<u64>(),
        reason in a_name_a_url_reads_back(),
        page in any::<Option<u64>>(),
    ) {
        let url = AppointmentsOfAPatientInAYearUrl { patient, year, reason, page };
        let path_and_query = url.path_and_query().unwrap();

        prop_assert_eq!(
            AppointmentsOfAPatientInAYearUrl::from_path_and_query(
                path_and_query.path(),
                path_and_query.query()
            ),
            Some(url)
        );
    }

    #[test]
    fn a_query_prints_only_the_characters_a_form_sends(name in any::<String>()) {
        let printed = doctors_url(Some(&name), Some(2)).path_and_query().unwrap().to_string();
        let query = printed.strip_prefix("/doctors?name=").and_then(|rest| rest.strip_suffix("&page=2"));

        prop_assert!(
            query.is_some_and(|value| value
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || "*-._+%".contains(character))),
            "{}",
            printed
        );
    }

    #[test]
    fn a_url_reads_the_same_with_parameters_its_type_does_not_name_around_its_own(
        name in a_name_a_url_reads_back(),
        page in any::<Option<u64>>(),
        query_before in a_query_that_names_no_parameter_of_the_doctors(),
        query_after in a_query_that_names_no_parameter_of_the_doctors(),
    ) {
        let url = DoctorsUrl { name, page };
        let printed = url.path_and_query().unwrap().to_string();
        let own_query = printed.split_once('?').map_or("", |(_, query)| query);
        let query = format!("{query_before}&{own_query}&{query_after}");

        prop_assert_eq!(DoctorsUrl::from_path_and_query("/doctors", Some(&query)), Some(url));
    }
}
