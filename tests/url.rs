use std::fmt::Display;

use htmx_rust::{ResourceUrl, ResourceUrlAsText, UrlParameter, UrlPattern};
use proptest::prelude::*;

#[derive(Debug, Clone, PartialEq)]
struct DoctorUrn(u64);

impl UrlParameter for DoctorUrn {
    fn from_url_text(segment: &str) -> Option<Self> {
        segment.parse().ok().map(Self)
    }

    fn url_text(&self) -> impl Display {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq)]
struct AppointmentUrn(String);

impl UrlParameter for AppointmentUrn {
    fn from_url_text(segment: &str) -> Option<Self> {
        Some(Self(segment.to_owned()))
    }

    fn url_text(&self) -> impl Display {
        &self.0
    }
}

#[derive(Debug, PartialEq)]
struct HomeUrl;

impl ResourceUrl for HomeUrl {
    type Parameters = ();

    const URL_PATTERN: UrlPattern = UrlPattern::ROOT;

    fn from_parameters((): ()) -> Self {
        Self
    }

    fn parameters(&self) {}
}

#[derive(Debug, PartialEq)]
struct DoctorsUrl;

impl ResourceUrl for DoctorsUrl {
    type Parameters = ();

    const URL_PATTERN: UrlPattern = UrlPattern::ROOT.segment("doctors");

    fn from_parameters((): ()) -> Self {
        Self
    }

    fn parameters(&self) {}
}

#[derive(Debug, PartialEq)]
struct DoctorAppointmentUrl(DoctorUrn, AppointmentUrn);

impl ResourceUrl for DoctorAppointmentUrl {
    type Parameters = (DoctorUrn, AppointmentUrn);

    const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
        .segment("doctors")
        .parameter::<DoctorUrn>()
        .segment("appointments")
        .parameter::<AppointmentUrn>();

    fn from_parameters((doctor_urn, appointment_urn): Self::Parameters) -> Self {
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
fn the_url_of_the_root_prints_a_slash() {
    assert_eq!(HomeUrl.display().to_string(), "/");
}

#[test]
fn a_url_prints_its_segments_in_order_with_each_parameter_in_its_place() {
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
fn a_path_that_does_not_start_with_a_slash_reads_as_no_url() {
    assert_eq!(HomeUrl::from_path(""), None);
    assert_eq!(DoctorsUrl::from_path("doctors"), None);
    assert_eq!(
        DoctorAppointmentUrl::from_path("doctors/7/appointments/3"),
        None
    );
}

#[test]
fn a_path_with_fewer_segments_than_the_url_type_says_reads_as_no_url() {
    assert_eq!(DoctorsUrl::from_path("/"), None);
    assert_eq!(DoctorAppointmentUrl::from_path("/"), None);
    assert_eq!(DoctorAppointmentUrl::from_path("/doctors/7"), None);
    assert_eq!(
        DoctorAppointmentUrl::from_path("/doctors/7/appointments"),
        None
    );
}

#[test]
fn a_path_with_more_segments_than_the_url_type_says_reads_as_no_url() {
    assert_eq!(HomeUrl::from_path("/doctors"), None);
    assert_eq!(DoctorsUrl::from_path("/doctors/"), None);
    assert_eq!(
        DoctorAppointmentUrl::from_path("/doctors/7/appointments/3/notes"),
        None
    );
    assert_eq!(
        DoctorAppointmentUrl::from_path("/doctors/7/appointments/3/"),
        None
    );
    assert_eq!(
        DoctorAppointmentUrl::from_path("//doctors/7/appointments/3"),
        None
    );
}

#[test]
fn a_path_with_another_text_in_a_text_segment_reads_as_no_url() {
    assert_eq!(DoctorsUrl::from_path("/patients"), None);
    assert_eq!(
        DoctorAppointmentUrl::from_path("/patients/7/appointments/3"),
        None
    );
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
fn a_path_with_a_parameter_no_link_can_hold_reads_as_no_url() {
    for segment_a_browser_removes_from_a_link in ["", ".", "..", "%2E", "%2e%2E"] {
        let path = format!("/doctors/7/appointments/{segment_a_browser_removes_from_a_link}");

        assert_eq!(DoctorAppointmentUrl::from_path(&path), None, "{path}");
    }
}

#[test]
fn a_parameter_that_is_empty_or_dots_prints_a_segment_that_reads_as_no_url() {
    for appointment in ["", ".", ".."] {
        let printed = doctor_appointment_url(7, appointment).display().to_string();

        assert_eq!(printed, "/doctors/7/appointments/%FF", "{appointment:?}");
        assert_eq!(DoctorAppointmentUrl::from_path(&printed), None);
    }
}

#[test]
fn a_parameter_with_dots_and_more_prints_its_dots() {
    for appointment in ["...", ".3", "..3", "3.", "3..", "._."] {
        assert_eq!(
            doctor_appointment_url(7, appointment).display().to_string(),
            format!("/doctors/7/appointments/{appointment}")
        );
    }
}

#[test]
fn a_parameter_that_gives_its_dots_one_at_a_time_prints_as_one_that_gives_them_at_once() {
    struct EachCharacterAlone<'text>(&'text str);

    impl Display for EachCharacterAlone<'_> {
        fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            self.0
                .chars()
                .try_for_each(|character| write!(formatter, "{character}"))
        }
    }

    #[derive(Debug, PartialEq)]
    struct PrescriptionName(String);

    impl UrlParameter for PrescriptionName {
        fn from_url_text(segment: &str) -> Option<Self> {
            Some(Self(segment.to_owned()))
        }

        fn url_text(&self) -> impl Display {
            EachCharacterAlone(&self.0)
        }
    }

    struct PrescriptionNameUrl(PrescriptionName);

    impl ResourceUrl for PrescriptionNameUrl {
        type Parameters = (PrescriptionName,);

        const URL_PATTERN: UrlPattern<Self::Parameters> =
            UrlPattern::ROOT.parameter::<PrescriptionName>();

        fn from_parameters((prescription_name,): Self::Parameters) -> Self {
            Self(prescription_name)
        }

        fn parameters(&self) -> (&PrescriptionName,) {
            (&self.0,)
        }
    }

    let printed = |name: &str| {
        PrescriptionNameUrl(PrescriptionName(name.to_owned()))
            .display()
            .to_string()
    };

    assert_eq!(printed(""), "/%FF");
    assert_eq!(printed("."), "/%FF");
    assert_eq!(printed(".."), "/%FF");
    assert_eq!(printed("..."), "/...");
    assert_eq!(printed("..3 a"), "/..3%20a");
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

        const URL_PATTERN: UrlPattern = UrlPattern::ROOT.segment("opening hours");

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
fn a_parameter_of_only_spaces_is_printed_escaped_and_read_back() {
    let url = doctor_appointment_url(7, "   ");

    assert_eq!(
        url.display().to_string(),
        "/doctors/7/appointments/%20%20%20"
    );
    assert_eq!(
        DoctorAppointmentUrl::from_path("/doctors/7/appointments/%20%20%20"),
        Some(url)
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

fn a_text_of_a_parameter() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        Just(String::new()),
        Just(".".to_owned()),
        Just("..".to_owned()),
    ]
}

fn another_spelling_of_a_number() -> impl Strategy<Value = String> {
    (any::<bool>(), 0usize..3, any::<u32>()).prop_map(|(plus_sign, leading_zeros, number)| {
        let plus_sign = if plus_sign { "+" } else { "" };
        format!("{plus_sign}{}{number}", "0".repeat(leading_zeros))
    })
}

fn a_written_segment() -> impl Strategy<Value = String> {
    "([a-zA-Z0-9:@.~+-]|%[0-9A-Fa-f]{2}){0,6}"
}

const SLASHES_IN_THE_PATH_OF_A_DOCTOR_APPOINTMENT: usize = 4;

proptest! {
    #[test]
    fn a_url_printed_and_read_back_is_the_same_url_or_none_when_a_parameter_is_empty_or_dots(
        doctor: u64,
        appointment in a_text_of_a_parameter(),
    ) {
        let url = doctor_appointment_url(doctor, &appointment);

        let read_back = DoctorAppointmentUrl::from_path(&url.display().to_string());

        if matches!(appointment.as_str(), "" | "." | "..") {
            prop_assert_eq!(read_back, None);
        } else {
            prop_assert_eq!(read_back, Some(url));
        }
    }

    #[test]
    fn a_url_with_four_parameters_printed_and_read_back_is_the_same_url(
        clinic: u64,
        doctor: u64,
        appointment: u64,
        prescription: u64,
    ) {
        let url = PrescriptionUrl { clinic, doctor, appointment, prescription };

        let printed = url.display().to_string();

        prop_assert_eq!(PrescriptionUrl::from_path(&printed), Some(url));
    }

    #[test]
    fn a_path_that_reads_as_a_url_prints_a_path_that_reads_as_the_same_url(
        doctor in another_spelling_of_a_number(),
        appointment in a_written_segment(),
    ) {
        let path = format!("/doctors/{doctor}/appointments/{appointment}");

        if let Some(url) = DoctorAppointmentUrl::from_path(&path) {
            let printed = url.display().to_string();

            prop_assert_eq!(DoctorAppointmentUrl::from_path(&printed), Some(url), "{}", printed);
        }
    }

    #[test]
    fn a_parameter_never_adds_a_segment(appointment in a_text_of_a_parameter()) {
        let printed = doctor_appointment_url(7, &appointment).display().to_string();

        prop_assert_eq!(
            printed.matches('/').count(),
            SLASHES_IN_THE_PATH_OF_A_DOCTOR_APPOINTMENT,
            "{}",
            printed
        );
    }

    #[test]
    fn a_parameter_prints_only_characters_a_path_can_hold(
        appointment in a_text_of_a_parameter(),
    ) {
        let printed = doctor_appointment_url(7, &appointment).display().to_string();

        prop_assert!(
            printed.chars().all(|character| character.is_ascii_alphanumeric()
                || "/-._~!$&'()*+,;=:@%".contains(character)),
            "{}",
            printed
        );
    }
}

#[test]
fn a_url_prints_its_path_as_its_own_text_and_no_other_spelling_that_reads_as_it() {
    let url = doctor_appointment_url(7, "a/b");

    assert!(url.prints_its_path_as("/doctors/7/appointments/a%2Fb"));
    assert!(HomeUrl.prints_its_path_as("/"));

    for another_spelling in [
        "/doctors/007/appointments/a%2Fb",
        "/doctors/7/appointments/a%2fb",
        "/doctors/7/appointments/%61%2Fb",
        "/%64octors/7/appointments/a%2Fb",
    ] {
        assert_eq!(
            DoctorAppointmentUrl::from_path(another_spelling).as_ref(),
            Some(&url),
            "{another_spelling}"
        );
        assert!(
            !url.prints_its_path_as(another_spelling),
            "{another_spelling}"
        );
    }
}

proptest! {
    #[test]
    fn a_url_with_no_query_prints_its_path_as_a_text_only_when_that_text_equals_what_it_displays(
        doctor in any::<u64>(),
        appointment in a_text_of_a_parameter(),
        any_text in ".*",
        characters_kept in 0_usize..40,
        text_added in ".{0,3}",
    ) {
        let url = doctor_appointment_url(doctor, &appointment);
        let printed = url.display().to_string();
        let printed_cut_short = printed.chars().take(characters_kept).collect::<String>();
        let printed_and_more = format!("{printed}{text_added}");

        for text in [&printed, &printed_cut_short, &printed_and_more, &any_text] {
            prop_assert_eq!(url.prints_its_path_as(text), *text == printed, "{}", text);
        }
    }
}

#[test]
fn a_pattern_is_copied_compared_and_debugged_whatever_the_types_of_its_parameters() {
    fn is_copied_compared_and_debugged(_: impl Copy + Eq + std::fmt::Debug) {}

    is_copied_compared_and_debugged(DoctorAppointmentUrl::URL_PATTERN);
}

#[derive(Debug, PartialEq)]
struct PrescriptionUrl {
    clinic: u64,
    doctor: u64,
    appointment: u64,
    prescription: u64,
}

impl ResourceUrl for PrescriptionUrl {
    type Parameters = (u64, u64, u64, u64);

    const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
        .segment("clinics")
        .parameter::<u64>()
        .segment("doctors")
        .parameter::<u64>()
        .segment("appointments")
        .parameter::<u64>()
        .segment("prescriptions")
        .parameter::<u64>();

    fn from_parameters((clinic, doctor, appointment, prescription): Self::Parameters) -> Self {
        Self {
            clinic,
            doctor,
            appointment,
            prescription,
        }
    }

    fn parameters(&self) -> (&u64, &u64, &u64, &u64) {
        (
            &self.clinic,
            &self.doctor,
            &self.appointment,
            &self.prescription,
        )
    }
}

#[test]
fn each_of_four_parameters_is_printed_and_read_at_its_own_place() {
    let url = PrescriptionUrl {
        clinic: 1,
        doctor: 2,
        appointment: 3,
        prescription: 4,
    };

    assert_eq!(
        url.display().to_string(),
        "/clinics/1/doctors/2/appointments/3/prescriptions/4"
    );
    assert_eq!(
        PrescriptionUrl::from_path("/clinics/1/doctors/2/appointments/3/prescriptions/4"),
        Some(url)
    );
}
