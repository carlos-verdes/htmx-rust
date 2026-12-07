use htmx_rust::{
    RelatedUrl, ResourceUrl, ResourceUrlAsText, UrlPath,
    relation::{Next, Up},
};

macro_rules! a_url_type_with_one_number_at {
    ($url_type:ident, $path:expr) => {
        struct $url_type {
            number: u64,
        }

        impl ResourceUrl for $url_type {
            type Parameters = (u64,);

            const PATH: UrlPath<(u64,)> = $path;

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
    UrlPath::ROOT.segment("doctors").parameter::<u64>()
);
a_url_type_with_one_number_at!(
    AppointmentUrl,
    UrlPath::ROOT.segment("appointments").parameter::<u64>()
);
a_url_type_with_one_number_at!(
    AppointmentCancellationUrl,
    UrlPath::ROOT
        .segment("appointments")
        .parameter::<u64>()
        .segment("cancellation")
);

struct DoctorsUrl;

impl ResourceUrl for DoctorsUrl {
    type Parameters = ();

    const PATH: UrlPath = UrlPath::ROOT.segment("doctors");

    fn from_parameters((): ()) -> Self {
        Self
    }

    fn parameters(&self) {}
}

struct Doctor;

impl RelatedUrl<Up> for Doctor {
    type Url = DoctorsUrl;

    fn related_url(&self, _: Up) -> Option<DoctorsUrl> {
        Some(DoctorsUrl)
    }
}

struct Cancel;

struct Appointment {
    number: u64,
    doctor: u64,
    next_of_its_doctor: Option<u64>,
    is_cancelled: bool,
}

impl RelatedUrl<Up> for Appointment {
    type Url = DoctorUrl;

    fn related_url(&self, _: Up) -> Option<DoctorUrl> {
        Some(DoctorUrl {
            number: self.doctor,
        })
    }
}

impl RelatedUrl<Next> for Appointment {
    type Url = AppointmentUrl;

    fn related_url(&self, _: Next) -> Option<AppointmentUrl> {
        self.next_of_its_doctor
            .map(|number| AppointmentUrl { number })
    }
}

impl RelatedUrl<Cancel> for Appointment {
    type Url = AppointmentCancellationUrl;

    fn related_url(&self, _: Cancel) -> Option<AppointmentCancellationUrl> {
        (!self.is_cancelled).then_some(AppointmentCancellationUrl {
            number: self.number,
        })
    }
}

fn printed(url: Option<impl ResourceUrl>) -> Option<String> {
    url.map(|url| url.display().to_string())
}

fn printed_up_url_of(resource: &impl RelatedUrl<Up>) -> Option<String> {
    printed(resource.related_url(Up))
}

#[test]
fn a_resource_gives_the_url_of_a_relation_only_when_its_state_allows_one() {
    let appointment_followed_by_another = Appointment {
        number: 3,
        doctor: 7,
        next_of_its_doctor: Some(4),
        is_cancelled: false,
    };
    let last_appointment_of_its_doctor = Appointment {
        next_of_its_doctor: None,
        ..appointment_followed_by_another
    };

    assert_eq!(
        printed(appointment_followed_by_another.related_url(Next)).as_deref(),
        Some("/appointments/4")
    );
    assert_eq!(
        printed(last_appointment_of_its_doctor.related_url(Next)),
        None
    );
}

#[test]
fn one_resource_gives_two_relations_whose_urls_are_of_different_types() {
    let appointment_followed_by_another = Appointment {
        number: 3,
        doctor: 7,
        next_of_its_doctor: Some(4),
        is_cancelled: false,
    };

    let doctor_url: Option<DoctorUrl> = appointment_followed_by_another.related_url(Up);
    let next_appointment_url: Option<AppointmentUrl> =
        appointment_followed_by_another.related_url(Next);

    assert_eq!(printed(doctor_url).as_deref(), Some("/doctors/7"));
    assert_eq!(
        printed(next_appointment_url).as_deref(),
        Some("/appointments/4")
    );
}

#[test]
fn a_relation_of_the_app_is_given_like_one_of_the_library() {
    let appointment = Appointment {
        number: 3,
        doctor: 7,
        next_of_its_doctor: None,
        is_cancelled: false,
    };
    let cancelled_appointment = Appointment {
        is_cancelled: true,
        ..appointment
    };

    assert_eq!(
        printed(appointment.related_url(Cancel)).as_deref(),
        Some("/appointments/3/cancellation")
    );
    assert_eq!(printed(cancelled_appointment.related_url(Cancel)), None);
}

#[test]
fn code_written_once_reads_a_relation_of_every_resource_that_has_it() {
    let appointment = Appointment {
        number: 3,
        doctor: 7,
        next_of_its_doctor: None,
        is_cancelled: false,
    };

    assert_eq!(
        printed_up_url_of(&appointment).as_deref(),
        Some("/doctors/7")
    );
    assert_eq!(printed_up_url_of(&Doctor).as_deref(), Some("/doctors"));
}

#[test]
fn one_relation_of_the_library_is_asked_of_one_resource_after_another() {
    let appointment = Appointment {
        number: 3,
        doctor: 7,
        next_of_its_doctor: None,
        is_cancelled: false,
    };
    let up = Up;

    assert_eq!(
        printed(appointment.related_url(up)).as_deref(),
        Some("/doctors/7")
    );
    assert_eq!(printed(Doctor.related_url(up)).as_deref(), Some("/doctors"));
}
