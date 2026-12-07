use std::sync::{Arc, Mutex};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::CONTENT_TYPE, request::Parts},
};
use htmx_rust::{
    Answer, DrawnInOutlet, Get, Html, NoUrl, RelatedUrl, Resource, ResourceUrl, UpLink, UrlPattern,
    UrlRoutes, View, ViewWithOutlet, relation::Up,
};
use proptest::prelude::*;
use tower::ServiceExt;

const WHO_ASKS: &str = "who-asks";

/// A clinic that knows the doctor of each appointment it is given, and keeps what its use
/// cases were asked for, with who the request said was asking.
#[derive(Clone)]
struct Clinic {
    appointments_with_their_doctor: Vec<(u64, Option<u64>)>,
    asked_for: Arc<Mutex<Vec<(String, String)>>>,
}

impl Clinic {
    fn with_appointments(appointments_with_their_doctor: &[(u64, Option<u64>)]) -> Self {
        Self {
            appointments_with_their_doctor: appointments_with_their_doctor.to_vec(),
            asked_for: Arc::default(),
        }
    }

    fn keep_asked_for(&self, asked_for: String, request: &Parts) {
        let who_asks = request
            .headers
            .get(WHO_ASKS)
            .map(|who_asks| who_asks.to_str().unwrap().to_owned())
            .unwrap_or_default();
        self.asked_for.lock().unwrap().push((asked_for, who_asks));
    }

    fn asked_for(&self) -> Vec<(String, String)> {
        self.asked_for.lock().unwrap().clone()
    }
}

struct HomeUrl;

impl ResourceUrl for HomeUrl {
    type Parameters = ();

    const URL_PATTERN: UrlPattern = UrlPattern::ROOT;

    fn from_parameters((): ()) -> Self {
        Self
    }

    fn parameters(&self) {}
}

impl Get for HomeUrl {
    type State = Clinic;
    type Resource = Home;
    type View = HomeView;

    async fn get(self, request: &Parts, clinic: &Clinic) -> Home {
        clinic.keep_asked_for("home".to_owned(), request);
        Home
    }

    fn present(home: Home) -> Answer<HomeView> {
        Answer::ok(HomeView(home))
    }
}

struct Home;

impl Resource for Home {
    type CanonicalUrl = HomeUrl;

    fn canonical_url(&self) -> HomeUrl {
        HomeUrl
    }
}

impl UpLink for Home {
    type Url = NoUrl;
}

struct HomeView(Home);

fn document_of_the_home(head: &Html, body: &str) -> Html {
    Html::trusted(format!(
        "<html><head>{}</head><body>{body}</body></html>",
        head.as_str()
    ))
}

impl View for HomeView {
    fn draw_head(&self) -> Html {
        Html::trusted("<title>Seaside</title>")
    }

    fn draw(&self) -> Html {
        document_of_the_home(&self.draw_head(), "<p>Welcome</p>")
    }
}

impl ViewWithOutlet for HomeView {
    fn draw_around(&self, drawn_in_outlet: &DrawnInOutlet) -> Html {
        document_of_the_home(
            &drawn_in_outlet.head,
            &format!("<main>{}</main>", drawn_in_outlet.content.as_str()),
        )
    }
}

struct DoctorUrl {
    doctor: u64,
}

impl ResourceUrl for DoctorUrl {
    type Parameters = (u64,);

    const URL_PATTERN: UrlPattern<(u64,)> = UrlPattern::ROOT.segment("doctors").parameter::<u64>();

    fn from_parameters((doctor,): (u64,)) -> Self {
        Self { doctor }
    }

    fn parameters(&self) -> (&u64,) {
        (&self.doctor,)
    }
}

impl Get for DoctorUrl {
    type State = Clinic;
    type Resource = Doctor;
    type View = DoctorView;

    async fn get(self, request: &Parts, clinic: &Clinic) -> Doctor {
        clinic.keep_asked_for(format!("doctor {}", self.doctor), request);
        Doctor {
            doctor: self.doctor,
        }
    }

    fn present(doctor: Doctor) -> Answer<DoctorView> {
        Answer::ok(DoctorView(doctor))
    }
}

struct Doctor {
    doctor: u64,
}

impl Resource for Doctor {
    type CanonicalUrl = DoctorUrl;

    fn canonical_url(&self) -> DoctorUrl {
        DoctorUrl {
            doctor: self.doctor,
        }
    }
}

impl RelatedUrl<Up> for Doctor {
    type Url = HomeUrl;

    fn related_url(&self, _: Up) -> Option<HomeUrl> {
        Some(HomeUrl)
    }
}

struct DoctorView(Doctor);

impl View for DoctorView {
    fn draw_head(&self) -> Html {
        Html::trusted(format!("<title>Doctor {}</title>", self.0.doctor))
    }

    fn draw(&self) -> Html {
        Html::trusted(format!("<h1>Doctor {}</h1>", self.0.doctor))
    }
}

impl ViewWithOutlet for DoctorView {
    fn draw_around(&self, drawn_in_outlet: &DrawnInOutlet) -> Html {
        Html::trusted(format!(
            "<h1>Doctor {}</h1><section>{}</section>",
            self.0.doctor,
            drawn_in_outlet.content.as_str()
        ))
    }
}

struct AppointmentUrl {
    appointment: u64,
}

impl ResourceUrl for AppointmentUrl {
    type Parameters = (u64,);

    const URL_PATTERN: UrlPattern<(u64,)> =
        UrlPattern::ROOT.segment("appointments").parameter::<u64>();

    fn from_parameters((appointment,): (u64,)) -> Self {
        Self { appointment }
    }

    fn parameters(&self) -> (&u64,) {
        (&self.appointment,)
    }
}

impl Get for AppointmentUrl {
    type State = Clinic;
    type Resource = Appointment;
    type View = AppointmentView;

    async fn get(self, request: &Parts, clinic: &Clinic) -> Appointment {
        clinic.keep_asked_for(format!("appointment {}", self.appointment), request);
        let doctor = clinic
            .appointments_with_their_doctor
            .iter()
            .find(|(appointment, _)| *appointment == self.appointment)
            .and_then(|(_, doctor)| *doctor);
        Appointment {
            appointment: self.appointment,
            doctor,
        }
    }

    fn present(appointment: Appointment) -> Answer<AppointmentView> {
        Answer::ok(AppointmentView(appointment))
    }
}

/// An appointment, with its doctor once one has taken it.
struct Appointment {
    appointment: u64,
    doctor: Option<u64>,
}

impl Resource for Appointment {
    type CanonicalUrl = AppointmentUrl;

    fn canonical_url(&self) -> AppointmentUrl {
        AppointmentUrl {
            appointment: self.appointment,
        }
    }
}

impl RelatedUrl<Up> for Appointment {
    type Url = DoctorUrl;

    fn related_url(&self, _: Up) -> Option<DoctorUrl> {
        self.doctor.map(|doctor| DoctorUrl { doctor })
    }
}

struct AppointmentView(Appointment);

impl View for AppointmentView {
    fn draw_head(&self) -> Html {
        Html::trusted(format!("<title>Appointment {}</title>", self.0.appointment))
    }

    fn draw(&self) -> Html {
        Html::trusted(format!("<p>Appointment {}</p>", self.0.appointment))
    }
}

fn app_of(clinic: &Clinic) -> Router {
    UrlRoutes::new()
        .route_get_to::<HomeUrl>()
        .route_get_to::<DoctorUrl>()
        .route_get_to::<AppointmentUrl>()
        .router()
        .unwrap()
        .with_state(clinic.clone())
}

async fn html_answered_to_get(app: &Router, path: &str) -> String {
    let request = Request::get(path)
        .header(WHO_ASKS, "a patient")
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(CONTENT_TYPE).unwrap(),
        "text/html; charset=utf-8"
    );
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    String::from_utf8(body.to_vec()).unwrap()
}

#[tokio::test]
async fn a_view_is_drawn_in_the_outlet_of_the_view_at_its_up_and_that_one_at_its_own_up() {
    let app = app_of(&Clinic::with_appointments(&[(3, Some(7))]));

    let html = html_answered_to_get(&app, "/appointments/3").await;

    assert_eq!(
        html,
        "<html><head><title>Appointment 3</title></head><body><main>\
         <h1>Doctor 7</h1><section><p>Appointment 3</p></section>\
         </main></body></html>"
    );
}

#[tokio::test]
async fn the_view_requested_is_drawn_with_nothing_in_its_outlet_and_gives_the_head() {
    let app = app_of(&Clinic::with_appointments(&[]));

    let html = html_answered_to_get(&app, "/doctors/7").await;

    assert_eq!(
        html,
        "<html><head><title>Doctor 7</title></head><body><main>\
         <h1>Doctor 7</h1>\
         </main></body></html>"
    );
}

#[tokio::test]
async fn what_never_gives_an_up_is_answered_with_what_its_view_draws() {
    let app = app_of(&Clinic::with_appointments(&[]));

    let html = html_answered_to_get(&app, "/").await;

    assert_eq!(
        html,
        "<html><head><title>Seaside</title></head><body><p>Welcome</p></body></html>"
    );
}

#[tokio::test]
async fn what_gives_no_up_for_its_state_is_answered_with_what_its_view_draws() {
    let clinic = Clinic::with_appointments(&[(4, None)]);
    let app = app_of(&clinic);

    let html = html_answered_to_get(&app, "/appointments/4").await;

    assert_eq!(html, "<p>Appointment 4</p>");
    assert_eq!(
        clinic.asked_for(),
        [("appointment 4".to_owned(), "a patient".to_owned())]
    );
}

#[tokio::test]
async fn each_controller_on_the_way_up_receives_the_url_given_and_the_request_sent() {
    let clinic = Clinic::with_appointments(&[(3, Some(7))]);
    let app = app_of(&clinic);

    html_answered_to_get(&app, "/appointments/3").await;

    assert_eq!(
        clinic.asked_for(),
        [
            ("appointment 3".to_owned(), "a patient".to_owned()),
            ("doctor 7".to_owned(), "a patient".to_owned()),
            ("home".to_owned(), "a patient".to_owned()),
        ]
    );
}

proptest! {
    #[test]
    fn an_appointment_is_drawn_inside_its_doctor_inside_the_home_whatever_their_numbers(
        appointment: u64,
        doctor: u64,
    ) {
        let app = app_of(&Clinic::with_appointments(&[(appointment, Some(doctor))]));
        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();

        let html = runtime.block_on(html_answered_to_get(&app, &format!("/appointments/{appointment}")));

        let appointment_view = AppointmentView(Appointment { appointment, doctor: Some(doctor) });
        let drawn_in_doctor = DrawnInOutlet {
            head: appointment_view.draw_head(),
            content: appointment_view.draw(),
        };
        let drawn_in_home = DrawnInOutlet {
            content: DoctorView(Doctor { doctor }).draw_around(&drawn_in_doctor),
            head: drawn_in_doctor.head,
        };
        prop_assert_eq!(html, String::from(HomeView(Home).draw_around(&drawn_in_home)));
    }
}
