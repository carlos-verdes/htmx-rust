use std::sync::{Arc, Mutex};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::CONTENT_TYPE, request::Parts},
};
use htmx_rust::{
    Answer, DrawnInside, Get, Html, NoUrl, RelatedUrl, Resource, ResourceUrl, UrlPattern,
    UrlRoutes, View, ViewWithOutlet, relation::Up,
};
use proptest::prelude::*;
use tower::ServiceExt;

const WHO_ASKS: &str = "who-asks";
const A_PATIENT: &str = "a patient";

#[derive(Clone)]
struct Clinic {
    appointments: Vec<Appointment>,
    visiting_doctors: Vec<u64>,
    use_cases_asked: Arc<Mutex<Vec<UseCaseAsked>>>,
}

#[derive(Debug, Clone, PartialEq)]
struct UseCaseAsked {
    asked_for: String,
    who_asks: Option<String>,
}

fn asked_for(asked_for: &str) -> UseCaseAsked {
    UseCaseAsked {
        asked_for: asked_for.to_owned(),
        who_asks: None,
    }
}

fn asked_by_a_patient_for(asked_for: &str) -> UseCaseAsked {
    UseCaseAsked {
        who_asks: Some(A_PATIENT.to_owned()),
        ..self::asked_for(asked_for)
    }
}

impl Clinic {
    fn with_appointments(appointments: &[Appointment]) -> Self {
        Self {
            appointments: appointments.to_vec(),
            visiting_doctors: Vec::new(),
            use_cases_asked: Arc::default(),
        }
    }

    fn where_the_doctor_only_visits(self, doctor: u64) -> Self {
        Self {
            visiting_doctors: vec![doctor],
            ..self
        }
    }

    fn keep_use_case_asked(&self, asked_for: String, request: &Parts) {
        let who_asks = request
            .headers
            .get(WHO_ASKS)
            .map(|who_asks| who_asks.to_str().unwrap().to_owned());
        self.use_cases_asked.lock().unwrap().push(UseCaseAsked {
            asked_for,
            who_asks,
        });
    }

    fn use_cases_asked(&self) -> Vec<UseCaseAsked> {
        self.use_cases_asked.lock().unwrap().clone()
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
        clinic.keep_use_case_asked("home".to_owned(), request);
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

impl RelatedUrl<Up> for Home {
    type Url = NoUrl;

    fn related_url(&self, _: Up) -> Option<NoUrl> {
        None
    }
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
    fn draw_around(&self, drawn_inside: &DrawnInside) -> Html {
        document_of_the_home(
            &drawn_inside.head_of_innermost_view,
            &format!("<main>{}</main>", drawn_inside.content.as_str()),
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
        clinic.keep_use_case_asked(format!("doctor {}", self.doctor), request);
        Doctor {
            doctor: self.doctor,
            only_visits_the_clinic: clinic.visiting_doctors.contains(&self.doctor),
        }
    }

    fn present(doctor: Doctor) -> Answer<DoctorView> {
        Answer::ok(DoctorView(doctor))
    }
}

struct Doctor {
    doctor: u64,
    only_visits_the_clinic: bool,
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
        (!self.only_visits_the_clinic).then_some(HomeUrl)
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
    fn draw_around(&self, drawn_inside: &DrawnInside) -> Html {
        Html::trusted(format!(
            "<h1>Doctor {}</h1><section>{}</section>",
            self.0.doctor,
            drawn_inside.content.as_str()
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
        clinic.keep_use_case_asked(format!("appointment {}", self.appointment), request);
        clinic
            .appointments
            .iter()
            .find(|appointment| appointment.appointment == self.appointment)
            .copied()
            .unwrap_or(Appointment {
                appointment: self.appointment,
                doctor: None,
            })
    }

    fn present(appointment: Appointment) -> Answer<AppointmentView> {
        Answer::ok(AppointmentView(appointment))
    }
}

#[derive(Clone, Copy)]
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

fn appointment_of_doctor(appointment: u64, doctor: u64) -> Appointment {
    Appointment {
        appointment,
        doctor: Some(doctor),
    }
}

async fn html_answered_to_get(app: &Router, path: &str) -> String {
    html_answered_to(app, Request::get(path).body(Body::empty()).unwrap()).await
}

async fn html_answered_to(app: &Router, request: Request<Body>) -> String {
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
    let app = app_of(&Clinic::with_appointments(&[appointment_of_doctor(3, 7)]));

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
    let clinic = Clinic::with_appointments(&[Appointment {
        appointment: 4,
        doctor: None,
    }]);
    let app = app_of(&clinic);

    let html = html_answered_to_get(&app, "/appointments/4").await;

    assert_eq!(html, "<p>Appointment 4</p>");
    assert_eq!(clinic.use_cases_asked(), [asked_for("appointment 4")]);
}

#[tokio::test]
async fn a_view_on_the_way_up_whose_resource_gives_no_up_is_the_outermost_one_drawn() {
    let clinic =
        Clinic::with_appointments(&[appointment_of_doctor(5, 9)]).where_the_doctor_only_visits(9);
    let app = app_of(&clinic);

    let html = html_answered_to_get(&app, "/appointments/5").await;

    assert_eq!(
        html,
        "<h1>Doctor 9</h1><section><p>Appointment 5</p></section>"
    );
    assert_eq!(
        clinic.use_cases_asked(),
        [asked_for("appointment 5"), asked_for("doctor 9"),]
    );
}

#[tokio::test]
async fn each_controller_on_the_way_up_receives_the_url_given_and_the_request_sent() {
    let clinic = Clinic::with_appointments(&[appointment_of_doctor(3, 7)]);
    let app = app_of(&clinic);

    let request_of_a_patient = Request::get("/appointments/3")
        .header(WHO_ASKS, A_PATIENT)
        .body(Body::empty())
        .unwrap();
    html_answered_to(&app, request_of_a_patient).await;

    assert_eq!(
        clinic.use_cases_asked(),
        [
            asked_by_a_patient_for("appointment 3"),
            asked_by_a_patient_for("doctor 7"),
            asked_by_a_patient_for("home"),
        ]
    );
}

proptest! {
    #[test]
    fn an_appointment_is_drawn_inside_its_doctor_inside_the_home_whatever_their_numbers(
        appointment: u64,
        doctor: u64,
    ) {
        let app = app_of(&Clinic::with_appointments(&[appointment_of_doctor(appointment, doctor)]));
        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();

        let html = runtime.block_on(html_answered_to_get(&app, &format!("/appointments/{appointment}")));

        prop_assert_eq!(
            html,
            format!(
                "<html><head><title>Appointment {appointment}</title></head><body><main>\
                 <h1>Doctor {doctor}</h1><section><p>Appointment {appointment}</p></section>\
                 </main></body></html>"
            )
        );
    }
}
