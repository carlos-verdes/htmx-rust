use std::fmt::Display;

use htmx_rust::{ResourceUrl, UrlPath, UrlPathParameter};
use proptest::prelude::*;

#[derive(Debug, Clone, PartialEq)]
struct DoctorUrn(u64);

impl UrlPathParameter for DoctorUrn {
    fn from_url_path_segment(segment: &str) -> Option<Self> {
        segment.parse().ok().map(Self)
    }

    fn url_path_segment(&self) -> impl Display {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq)]
struct AppointmentUrn(String);

impl UrlPathParameter for AppointmentUrn {
    fn from_url_path_segment(segment: &str) -> Option<Self> {
        Some(Self(segment.to_owned()))
    }

    fn url_path_segment(&self) -> impl Display {
        &self.0
    }
}

#[derive(Debug, PartialEq)]
struct HomeUrl;

impl ResourceUrl for HomeUrl {
    type Parameters = ();

    const PATH: UrlPath = UrlPath::ROOT;

    fn from_parameters((): ()) -> Self {
        Self
    }

    fn parameters(&self) {}
}

#[derive(Debug, PartialEq)]
struct DoctorsUrl;

impl ResourceUrl for DoctorsUrl {
    type Parameters = ();

    const PATH: UrlPath = UrlPath::ROOT.segment("doctors");

    fn from_parameters((): ()) -> Self {
        Self
    }

    fn parameters(&self) {}
}

#[derive(Debug, PartialEq)]
struct DoctorAppointmentUrl(DoctorUrn, AppointmentUrn);

impl ResourceUrl for DoctorAppointmentUrl {
    type Parameters = (DoctorUrn, AppointmentUrn);

    const PATH: UrlPath<(DoctorUrn, AppointmentUrn)> = UrlPath::ROOT
        .segment("doctors")
        .parameter::<DoctorUrn>()
        .segment("appointments")
        .parameter::<AppointmentUrn>();

    fn from_parameters((doctor_urn, appointment_urn): (DoctorUrn, AppointmentUrn)) -> Self {
        Self(doctor_urn, appointment_urn)
    }

    fn parameters(&self) -> (&DoctorUrn, &AppointmentUrn) {
        (&self.0, &self.1)
    }
}

fn doctor_appointment_url(doctor: u64, appointment: &str) -> DoctorAppointmentUrl {
    DoctorAppointmentUrl(DoctorUrn(doctor), AppointmentUrn(appointment.to_owned()))
}

#[test]
fn a_url_prints_its_segments_in_order_with_each_parameter_in_its_place() {
    assert_eq!(HomeUrl.display().to_string(), "/");
    assert_eq!(DoctorsUrl.display().to_string(), "/doctors");
    assert_eq!(
        doctor_appointment_url(7, "3").display().to_string(),
        "/doctors/7/appointments/3"
    );
}

#[test]
fn a_path_written_as_the_url_type_says_reads_as_that_url() {
    assert_eq!(HomeUrl::from_path("/"), Some(HomeUrl));
    assert_eq!(DoctorsUrl::from_path("/doctors"), Some(DoctorsUrl));
    assert_eq!(
        DoctorAppointmentUrl::from_path("/doctors/7/appointments/3"),
        Some(doctor_appointment_url(7, "3"))
    );
}

#[test]
fn a_path_not_written_as_the_url_type_says_reads_as_no_url() {
    for path in [
        "",
        "/",
        "doctors/7/appointments/3",
        "/doctors/7",
        "/doctors/7/appointments",
        "/doctors/7/appointments/3/notes",
        "/doctors/7/appointments/3/",
        "/patients/7/appointments/3",
        "//doctors/7/appointments/3",
    ] {
        assert_eq!(DoctorAppointmentUrl::from_path(path), None, "{path:?}");
    }
    assert_eq!(HomeUrl::from_path(""), None);
    assert_eq!(HomeUrl::from_path("/doctors"), None);
    assert_eq!(DoctorsUrl::from_path("/"), None);
    assert_eq!(DoctorsUrl::from_path("/doctors/"), None);
}

#[test]
fn a_path_with_a_parameter_that_cannot_be_read_reads_as_no_url() {
    assert_eq!(
        DoctorAppointmentUrl::from_path("/doctors/seven/appointments/3"),
        None
    );
    assert_eq!(
        DoctorAppointmentUrl::from_path("/doctors/7/appointments/%FF"),
        None
    );
}

#[test]
fn a_parameter_is_escaped_when_printed_and_unescaped_when_read() {
    let url = doctor_appointment_url(7, "a/b c%é");

    assert_eq!(
        url.display().to_string(),
        "/doctors/7/appointments/a%2Fb%20c%25%C3%A9"
    );
    assert_eq!(
        DoctorAppointmentUrl::from_path("/doctors/7/appointments/a%2Fb%20c%25%C3%A9"),
        Some(url)
    );
}

#[test]
fn a_text_segment_is_escaped_as_a_parameter_is() {
    #[derive(Debug, PartialEq)]
    struct OpeningHoursUrl;

    impl ResourceUrl for OpeningHoursUrl {
        type Parameters = ();

        const PATH: UrlPath = UrlPath::ROOT.segment("opening hours");

        fn from_parameters((): ()) -> Self {
            Self
        }

        fn parameters(&self) {}
    }

    assert_eq!(OpeningHoursUrl.display().to_string(), "/opening%20hours");
    assert_eq!(
        OpeningHoursUrl::from_path("/opening%20hours"),
        Some(OpeningHoursUrl)
    );
}

#[test]
fn a_urn_keeps_its_colons_and_its_at_sign_in_a_segment() {
    assert_eq!(
        doctor_appointment_url(7, "3@doctor:7")
            .display()
            .to_string(),
        "/doctors/7/appointments/3@doctor:7"
    );
}

#[test]
fn another_spelling_of_a_parameter_reads_as_the_url_that_prints_the_first_one() {
    let url = DoctorAppointmentUrl::from_path("/doctors/007/appointments/%33");

    assert_eq!(url, Some(doctor_appointment_url(7, "3")));
    assert_eq!(
        url.map(|url| url.display().to_string()),
        Some("/doctors/7/appointments/3".to_owned())
    );
}

proptest! {
    #[test]
    fn a_url_printed_and_read_back_is_the_same_url(doctor: u64, appointment: String) {
        let url = doctor_appointment_url(doctor, &appointment);

        let printed = url.display().to_string();

        prop_assert_eq!(DoctorAppointmentUrl::from_path(&printed), Some(url));
    }

    #[test]
    fn a_parameter_never_adds_a_segment_nor_a_character_a_path_cannot_hold(appointment: String) {
        let printed = doctor_appointment_url(7, &appointment).display().to_string();

        prop_assert_eq!(printed.matches('/').count(), 4);
        prop_assert!(
            printed.chars().all(|character| character.is_ascii_alphanumeric()
                || "/-._~!$&'()*+,;=:@%".contains(character)),
            "{}",
            printed
        );
    }
}
