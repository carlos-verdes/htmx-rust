use std::fmt::{self, Write};

use axum::http::Uri;
use htmx_rust::{
    Related, Relation, ResourceUrl, ResourceUrlAsText, UntypedUrl, UrlPattern, UrlThatPrintsNoUri,
};
use proptest::prelude::*;
use support::UrnThatFailsToPrint;

mod support;

macro_rules! a_url_type_with_one_number_at {
    ($url_type:ident, $path:expr) => {
        struct $url_type {
            number: u64,
        }

        impl ResourceUrl for $url_type {
            type Parameters = (u64,);

            const URL_PATTERN: UrlPattern<(u64,)> = $path;

            fn from_parameters((number,): (u64,)) -> Self {
                Self { number }
            }

            fn parameters(&self) -> (&u64,) {
                (&self.number,)
            }
        }
    };
}

a_url_type_with_one_number_at!(
    DoctorUrl,
    UrlPattern::ROOT.segment("doctors").parameter::<u64>()
);
a_url_type_with_one_number_at!(
    AppointmentUrl,
    UrlPattern::ROOT.segment("appointments").parameter::<u64>()
);
a_url_type_with_one_number_at!(
    AppointmentCancellationUrl,
    UrlPattern::ROOT
        .segment("appointments")
        .parameter::<u64>()
        .segment("cancellation")
);

struct DoctorsUrl;

impl ResourceUrl for DoctorsUrl {
    type Parameters = ();

    const URL_PATTERN: UrlPattern = UrlPattern::ROOT.segment("doctors");

    fn from_parameters((): ()) -> Self {
        Self
    }

    fn parameters(&self) {}
}

struct Doctor;

impl Related for Doctor {
    fn get_related_url(&self, relation: Relation) -> Option<UntypedUrl> {
        match relation {
            Relation::UP => Some(DoctorsUrl.into()),
            _ => None,
        }
    }
}

struct Specialty;

impl Related for Specialty {}

const CANCEL: Relation = Relation::named("cancel");

struct DoctorAppointment {
    number: u64,
    doctor: u64,
    next_of_its_doctor: Option<u64>,
    is_cancelled: bool,
}

const APPOINTMENT_3_OF_DOCTOR_7: DoctorAppointment = DoctorAppointment {
    number: 3,
    doctor: 7,
    next_of_its_doctor: None,
    is_cancelled: false,
};

impl Related for DoctorAppointment {
    fn get_related_url(&self, relation: Relation) -> Option<UntypedUrl> {
        match relation {
            Relation::UP => Some(
                DoctorUrl {
                    number: self.doctor,
                }
                .into(),
            ),
            Relation::NEXT => self
                .next_of_its_doctor
                .map(|number| AppointmentUrl { number }.into()),
            crate::CANCEL => (!self.is_cancelled).then(|| {
                AppointmentCancellationUrl {
                    number: self.number,
                }
                .into()
            }),
            _ => None,
        }
    }
}

fn printed(url: Option<UntypedUrl>) -> Option<String> {
    url.map(|url| url.to_string())
}

fn printed_up_url_of(resource: &dyn Related) -> Option<String> {
    printed(resource.get_related_url(Relation::UP))
}

#[test]
fn a_resource_gives_the_url_of_a_relation_only_when_its_state_allows_one() {
    let appointment_followed_by_another = DoctorAppointment {
        next_of_its_doctor: Some(4),
        ..APPOINTMENT_3_OF_DOCTOR_7
    };
    let last_appointment_of_its_doctor = DoctorAppointment {
        next_of_its_doctor: None,
        ..APPOINTMENT_3_OF_DOCTOR_7
    };

    assert_eq!(
        printed(appointment_followed_by_another.get_related_url(Relation::NEXT)).as_deref(),
        Some("/appointments/4")
    );
    assert_eq!(
        last_appointment_of_its_doctor.get_related_url(Relation::NEXT),
        None
    );
}

#[test]
fn one_resource_gives_two_relations_whose_urls_are_of_different_url_types() {
    let appointment_followed_by_another = DoctorAppointment {
        next_of_its_doctor: Some(4),
        ..APPOINTMENT_3_OF_DOCTOR_7
    };

    assert_eq!(
        appointment_followed_by_another.get_related_url(Relation::UP),
        Some(DoctorUrl { number: 7 }.into())
    );
    assert_eq!(
        appointment_followed_by_another.get_related_url(Relation::NEXT),
        Some(AppointmentUrl { number: 4 }.into())
    );
}

#[test]
fn a_relation_of_the_app_is_given_like_one_of_the_library() {
    let appointment_not_cancelled = DoctorAppointment {
        is_cancelled: false,
        ..APPOINTMENT_3_OF_DOCTOR_7
    };
    let cancelled_appointment = DoctorAppointment {
        is_cancelled: true,
        ..APPOINTMENT_3_OF_DOCTOR_7
    };

    assert_eq!(
        printed(appointment_not_cancelled.get_related_url(CANCEL)).as_deref(),
        Some("/appointments/3/cancellation")
    );
    assert_eq!(cancelled_appointment.get_related_url(CANCEL), None);
}

#[test]
fn a_resource_gives_no_url_by_a_relation_it_does_not_have() {
    assert_eq!(Doctor.get_related_url(Relation::NEXT), None);
    assert_eq!(Doctor.get_related_url(CANCEL), None);
}

#[test]
fn a_resource_that_writes_no_related_url_gives_none_by_any_relation() {
    for relation in [Relation::UP, Relation::NEXT, CANCEL] {
        assert_eq!(Specialty.get_related_url(relation), None);
    }
}

#[test]
fn code_written_once_reads_a_relation_of_every_resource() {
    assert_eq!(
        printed_up_url_of(&APPOINTMENT_3_OF_DOCTOR_7).as_deref(),
        Some("/doctors/7")
    );
    assert_eq!(printed_up_url_of(&Doctor).as_deref(), Some("/doctors"));
    assert_eq!(printed_up_url_of(&Specialty), None);
}

#[test]
fn a_relation_prints_its_name_as_a_view_writes_it_in_rel() {
    let printed_relations = [
        Relation::NEXT,
        Relation::PREVIOUS,
        Relation::FIRST,
        Relation::LAST,
        Relation::UP,
        CANCEL,
    ]
    .map(|relation| relation.to_string());

    assert_eq!(
        printed_relations,
        ["next", "prev", "first", "last", "up", "cancel"]
    );
}

#[test]
fn a_relation_is_its_name_whoever_declares_it() {
    assert_eq!(Relation::named("up"), Relation::UP);
    assert_ne!(Relation::named("cancel"), Relation::UP);
}

struct DoctorUrlThatFailsToPrint(UrnThatFailsToPrint);

impl ResourceUrl for DoctorUrlThatFailsToPrint {
    type Parameters = (UrnThatFailsToPrint,);

    const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
        .segment("doctors")
        .parameter::<UrnThatFailsToPrint>();

    fn from_parameters((doctor,): Self::Parameters) -> Self {
        Self(doctor)
    }

    fn parameters(&self) -> (&UrnThatFailsToPrint,) {
        (&self.0,)
    }
}

#[test]
fn a_url_made_from_one_that_fails_to_print_is_made_without_a_panic_and_fails_to_print() {
    let url = UntypedUrl::from(DoctorUrlThatFailsToPrint(UrnThatFailsToPrint(7)));

    assert_eq!(write!(String::new(), "{url}"), Err(fmt::Error));
}

#[test]
fn a_url_made_from_one_that_fails_to_print_gives_no_uri() {
    let url = UntypedUrl::from(DoctorUrlThatFailsToPrint(UrnThatFailsToPrint(7)));

    assert_eq!(Uri::try_from(&url), Err(UrlThatPrintsNoUri));
}

struct AppointmentsOfADoctorUrl {
    doctor: String,
    reason: Option<String>,
}

impl ResourceUrl for AppointmentsOfADoctorUrl {
    type Parameters = (String, Option<String>);

    const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
        .segment("doctors")
        .parameter::<String>()
        .segment("appointments")
        .query_parameter::<Option<String>>("reason");

    fn from_parameters((doctor, reason): Self::Parameters) -> Self {
        Self { doctor, reason }
    }

    fn parameters(&self) -> (&String, &Option<String>) {
        (&self.doctor, &self.reason)
    }
}

proptest! {
    #[test]
    fn a_url_prints_what_the_url_of_the_url_type_it_was_made_from_prints(
        doctor: String,
        reason: Option<String>,
    ) {
        let url = AppointmentsOfADoctorUrl { doctor, reason };
        let printed_by_its_url_type = url.display().to_string();

        prop_assert_eq!(UntypedUrl::from(url).to_string(), printed_by_its_url_type);
    }

    #[test]
    fn the_uri_of_a_url_is_what_the_url_of_the_url_type_it_was_made_from_prints(
        doctor: String,
        reason: Option<String>,
    ) {
        let url = AppointmentsOfADoctorUrl { doctor, reason };
        let printed_by_its_url_type = url.display().to_string();

        let uri = Uri::try_from(&UntypedUrl::from(url));

        prop_assert_eq!(uri.map(|uri| uri.to_string()), Ok(printed_by_its_url_type));
    }
}
