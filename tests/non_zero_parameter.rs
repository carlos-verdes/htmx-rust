use std::num::{NonZeroI64, NonZeroU64};

use htmx_rust::{ResourceUrl, ResourceUrlAsText, UrlParameter, UrlPattern};
use proptest::prelude::*;

#[derive(Debug, PartialEq)]
struct DoctorAppointmentsUrl {
    doctor: NonZeroU64,
    page: Option<NonZeroU64>,
}

impl ResourceUrl for DoctorAppointmentsUrl {
    type Parameters = (NonZeroU64, Option<NonZeroU64>);

    const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
        .segment("doctors")
        .parameter::<NonZeroU64>()
        .segment("appointments")
        .query_parameter::<Option<NonZeroU64>>("page");

    fn from_parameters((doctor, page): Self::Parameters) -> Self {
        Self { doctor, page }
    }

    fn parameters(&self) -> (&NonZeroU64, &Option<NonZeroU64>) {
        (&self.doctor, &self.page)
    }
}

#[test]
fn zero_in_a_segment_reads_as_no_url_of_a_parameter_that_is_never_zero() {
    assert_eq!(
        DoctorAppointmentsUrl::from_path_and_query("/doctors/0/appointments", None),
        None
    );
}

#[test]
fn zero_in_the_query_reads_as_no_url_of_a_parameter_that_is_never_zero() {
    assert_eq!(
        DoctorAppointmentsUrl::from_path_and_query("/doctors/7/appointments", Some("page=0")),
        None
    );
}

proptest! {
    #[test]
    fn a_parameter_that_is_never_zero_prints_as_its_integer_does(
        doctor in any::<NonZeroU64>(),
        page in any::<NonZeroU64>(),
    ) {
        let url = DoctorAppointmentsUrl { doctor, page: Some(page) };

        prop_assert_eq!(
            url.path_and_query().unwrap().to_string(),
            format!("/doctors/{}/appointments?page={}", doctor.get(), page.get())
        );
    }

    #[test]
    fn a_url_with_parameters_that_are_never_zero_is_read_from_the_text_of_their_integers(
        doctor in any::<NonZeroU64>(),
        page in any::<Option<NonZeroU64>>(),
    ) {
        let path = format!("/doctors/{}/appointments", doctor.get());
        let query = page.map(|page| format!("page={}", page.get()));

        prop_assert_eq!(
            DoctorAppointmentsUrl::from_path_and_query(&path, query.as_deref()),
            Some(DoctorAppointmentsUrl { doctor, page })
        );
    }

    #[test]
    fn a_text_reads_as_an_integer_that_is_never_zero_when_it_reads_as_an_integer_other_than_zero(
        text in "[+-]?0{0,3}[0-9]{0,21}|\\PC{0,4}",
    ) {
        prop_assert_eq!(
            NonZeroU64::from_url_text(&text),
            u64::from_url_text(&text).and_then(NonZeroU64::new)
        );
        prop_assert_eq!(
            NonZeroI64::from_url_text(&text),
            i64::from_url_text(&text).and_then(NonZeroI64::new)
        );
    }
}
