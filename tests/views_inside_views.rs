use std::sync::{Arc, Mutex};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, request::Parts},
};
use htmx_rust::{
    Answer, Get, Html, MOST_VIEWS_ONE_INSIDE_ANOTHER, Outlet, Related, Relation, Resource,
    ResourceUrl, UntypedUrl, UrlPattern, UrlRoutes, View,
};
use proptest::prelude::*;
use tower::ServiceExt;

const WHO_ASKS: &str = "who-asks";
const A_PATIENT: &str = "a patient";

#[derive(Clone)]
struct Clinic {
    appointments: Vec<Appointment>,
    visiting_doctors: Vec<u64>,
    folders: Vec<Folder>,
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
            folders: Vec::new(),
            use_cases_asked: Arc::default(),
        }
    }

    fn with_folders(folders: impl IntoIterator<Item = Folder>) -> Self {
        Self {
            folders: folders.into_iter().collect(),
            ..Self::with_appointments(&[])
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

impl Related for Home {}

impl Resource for Home {
    type CanonicalUrl = HomeUrl;

    fn canonical_url(&self) -> HomeUrl {
        HomeUrl
    }
}

struct HomeView(Home);

impl View for HomeView {
    fn title(&self) -> String {
        "Seaside".to_owned()
    }

    fn draw(&self, outlet: &Outlet) -> Html {
        Html::trusted(format!(
            "<html><head><title>{}</title></head><body><main>{}</main></body></html>",
            outlet.title_of_innermost_view(),
            outlet.drawn_inside().map_or("<p>Welcome</p>", Html::as_str)
        ))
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

impl Related for Doctor {
    fn get_related_url(&self, relation: Relation) -> Option<UntypedUrl> {
        match relation {
            Relation::UP => (!self.only_visits_the_clinic).then(|| HomeUrl.into()),
            _ => None,
        }
    }
}

impl Resource for Doctor {
    type CanonicalUrl = DoctorUrl;

    fn canonical_url(&self) -> DoctorUrl {
        DoctorUrl {
            doctor: self.doctor,
        }
    }
}

struct DoctorView(Doctor);

impl View for DoctorView {
    fn title(&self) -> String {
        format!("Doctor {}", self.0.doctor)
    }

    fn draw(&self, outlet: &Outlet) -> Html {
        Html::trusted(format!(
            "<h1>Doctor {}</h1><section>{}</section>",
            self.0.doctor,
            outlet
                .drawn_inside()
                .map_or("<p>No appointment chosen</p>", Html::as_str)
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

impl Related for Appointment {
    fn get_related_url(&self, relation: Relation) -> Option<UntypedUrl> {
        match relation {
            Relation::UP => self.doctor.map(|doctor| DoctorUrl { doctor }.into()),
            _ => None,
        }
    }
}

impl Resource for Appointment {
    type CanonicalUrl = AppointmentUrl;

    fn canonical_url(&self) -> AppointmentUrl {
        AppointmentUrl {
            appointment: self.appointment,
        }
    }
}

struct AppointmentView(Appointment);

impl View for AppointmentView {
    fn title(&self) -> String {
        format!("Appointment {}", self.0.appointment)
    }

    fn draw(&self, _outlet: &Outlet) -> Html {
        Html::trusted(format!("<p>Appointment {}</p>", self.0.appointment))
    }
}

struct FolderUrl {
    name: String,
    shelf: Option<String>,
}

fn folder_url(name: &str) -> UntypedUrl {
    FolderUrl {
        name: name.to_owned(),
        shelf: None,
    }
    .into()
}

fn folder_asked_for(name: &str, shelf: Option<&str>) -> String {
    match shelf {
        Some(shelf) => format!("folder {name} on shelf {shelf}"),
        None => format!("folder {name}"),
    }
}

impl ResourceUrl for FolderUrl {
    type Parameters = (String, Option<String>);

    const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
        .segment("folders")
        .parameter::<String>()
        .query_parameter::<Option<String>>("shelf");

    fn from_parameters((name, shelf): Self::Parameters) -> Self {
        Self { name, shelf }
    }

    fn parameters(&self) -> (&String, &Option<String>) {
        (&self.name, &self.shelf)
    }
}

impl Get for FolderUrl {
    type State = Clinic;
    type Resource = Folder;
    type View = FolderView;

    async fn get(self, request: &Parts, clinic: &Clinic) -> Folder {
        clinic.keep_use_case_asked(folder_asked_for(&self.name, self.shelf.as_deref()), request);
        clinic
            .folders
            .iter()
            .find(|folder| folder.name == self.name)
            .cloned()
            .unwrap_or(Folder {
                name: self.name,
                is_in: None,
                is_closed: false,
            })
    }

    fn present(folder: Folder) -> Answer<FolderView> {
        Answer::ok(FolderView(folder))
    }
}

#[derive(Clone)]
struct Folder {
    name: String,
    is_in: Option<UntypedUrl>,
    is_closed: bool,
}

fn closed_folder(name: &str) -> Folder {
    Folder {
        name: name.to_owned(),
        is_in: None,
        is_closed: true,
    }
}

fn folder_in(name: &str, is_in: UntypedUrl) -> Folder {
    Folder {
        name: name.to_owned(),
        is_in: Some(is_in),
        is_closed: false,
    }
}

fn folders_numbered_from_1_each_in_the_one_before(folders: usize) -> Vec<Folder> {
    let folder_1_in_no_folder = Folder {
        name: 1.to_string(),
        is_in: None,
        is_closed: false,
    };
    let each_other_folder_in_the_one_before = (2..=folders)
        .map(|number| folder_in(&number.to_string(), folder_url(&(number - 1).to_string())));
    std::iter::once(folder_1_in_no_folder)
        .chain(each_other_folder_in_the_one_before)
        .collect()
}

fn url_of_a_view_that_draws_nothing_of_what_is_inside_it() -> UntypedUrl {
    AppointmentUrl { appointment: 3 }.into()
}

impl Related for Folder {
    fn get_related_url(&self, relation: Relation) -> Option<UntypedUrl> {
        match relation {
            Relation::UP => self.is_in.clone(),
            _ => None,
        }
    }
}

impl Resource for Folder {
    type CanonicalUrl = FolderUrl;

    fn canonical_url(&self) -> FolderUrl {
        FolderUrl {
            name: self.name.clone(),
            shelf: None,
        }
    }
}

struct FolderView(Folder);

impl View for FolderView {
    fn title(&self) -> String {
        format!("Folder {}", self.0.name)
    }

    fn draw(&self, outlet: &Outlet) -> Html {
        let folder = &self.0;
        let drawn_inside = outlet.drawn_inside();
        Html::trusted(if folder.is_closed {
            let empty_or_full = if drawn_inside.is_some() {
                "full"
            } else {
                "empty"
            };
            format!("<div>Closed folder {}, {empty_or_full}</div>", folder.name)
        } else {
            format!(
                "<div>Folder {}{}</div>",
                folder.name,
                drawn_inside.map_or("", Html::as_str)
            )
        })
    }
}

struct UrlTheAppRoutesNothingTo;

impl ResourceUrl for UrlTheAppRoutesNothingTo {
    type Parameters = ();

    const URL_PATTERN: UrlPattern = UrlPattern::ROOT.segment("archive");

    fn from_parameters((): ()) -> Self {
        Self
    }

    fn parameters(&self) {}
}

fn app_of(clinic: &Clinic) -> Router {
    UrlRoutes::new()
        .route_get_to::<HomeUrl>()
        .route_get_to::<DoctorUrl>()
        .route_get_to::<AppointmentUrl>()
        .route_get_to::<FolderUrl>()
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

async fn status_and_html_answered_to(app: &Router, request: Request<Body>) -> (StatusCode, String) {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

async fn status_and_html_answered_to_get(app: &Router, path: &str) -> (StatusCode, String) {
    status_and_html_answered_to(app, Request::get(path).body(Body::empty()).unwrap()).await
}

async fn html_answered_to_get(app: &Router, path: &str) -> String {
    let (status, html) = status_and_html_answered_to_get(app, path).await;
    assert_eq!(status, StatusCode::OK);
    html
}

const ANSWER_500_WITH_NOTHING_DRAWN: (StatusCode, &str) = (StatusCode::INTERNAL_SERVER_ERROR, "");

async fn assert_get_answers_500_with_nothing_drawn(app: &Router, path: &str) {
    let (status, html) = status_and_html_answered_to_get(app, path).await;
    assert_eq!((status, html.as_str()), ANSWER_500_WITH_NOTHING_DRAWN);
}

#[test]
fn an_outlet_gives_what_is_drawn_inside_it_each_time_it_is_asked() {
    let appointment_drawn = Html::trusted("<p>Appointment 3</p>");
    let outlet = Outlet::with(appointment_drawn.clone(), "Appointment 3");

    assert_eq!(outlet.drawn_inside(), Some(&appointment_drawn));
    assert_eq!(outlet.drawn_inside(), Some(&appointment_drawn));
    assert_eq!(outlet.title_of_innermost_view(), "Appointment 3");
}

#[test]
fn an_outlet_with_nothing_inside_gives_nothing_and_the_title_of_its_view() {
    let outlet = Outlet::with_nothing_inside("Doctor 7");

    assert_eq!(outlet.drawn_inside(), None);
    assert_eq!(outlet.title_of_innermost_view(), "Doctor 7");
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
async fn the_view_requested_draws_the_default_content_of_its_outlet_and_gives_the_title() {
    let app = app_of(&Clinic::with_appointments(&[]));

    let html = html_answered_to_get(&app, "/doctors/7").await;

    assert_eq!(
        html,
        "<html><head><title>Doctor 7</title></head><body><main>\
         <h1>Doctor 7</h1><section><p>No appointment chosen</p></section>\
         </main></body></html>"
    );
}

#[tokio::test]
async fn what_never_gives_an_up_is_answered_with_what_its_view_draws_and_its_own_title() {
    let app = app_of(&Clinic::with_appointments(&[]));

    let html = html_answered_to_get(&app, "/").await;

    assert_eq!(
        html,
        "<html><head><title>Seaside</title></head><body><main><p>Welcome</p></main></body></html>"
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
        [asked_for("appointment 5"), asked_for("doctor 9")]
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
    status_and_html_answered_to(&app, request_of_a_patient).await;

    assert_eq!(
        clinic.use_cases_asked(),
        [
            asked_by_a_patient_for("appointment 3"),
            asked_by_a_patient_for("doctor 7"),
            asked_by_a_patient_for("home"),
        ]
    );
}

#[tokio::test]
async fn a_view_is_drawn_inside_views_of_its_own_url_type() {
    let app = app_of(&Clinic::with_folders(
        folders_numbered_from_1_each_in_the_one_before(3),
    ));

    let html = html_answered_to_get(&app, "/folders/3").await;

    assert_eq!(
        html,
        "<div>Folder 1<div>Folder 2<div>Folder 3</div></div></div>"
    );
}

#[tokio::test]
async fn a_folder_inside_itself_answers_500_once_the_most_views_are_drawn() {
    let clinic = Clinic::with_folders([folder_in("loop", folder_url("loop"))]);
    let app = app_of(&clinic);

    assert_get_answers_500_with_nothing_drawn(&app, "/folders/loop").await;

    assert_eq!(
        clinic.use_cases_asked(),
        vec![asked_for("folder loop"); MOST_VIEWS_ONE_INSIDE_ANOTHER]
    );
}

#[tokio::test]
async fn an_up_the_app_routes_nothing_to_answers_500() {
    let app = app_of(&Clinic::with_folders([folder_in(
        "old",
        UrlTheAppRoutesNothingTo.into(),
    )]));

    assert_get_answers_500_with_nothing_drawn(&app, "/folders/old").await;
}

#[tokio::test]
async fn an_up_that_prints_a_path_that_reads_as_no_url_answers_500() {
    let folder_with_no_name = folder_url("");
    let app = app_of(&Clinic::with_folders([folder_in(
        "lost",
        folder_with_no_name,
    )]));

    assert_get_answers_500_with_nothing_drawn(&app, "/folders/lost").await;
}

#[tokio::test]
async fn a_view_on_the_way_up_that_does_not_draw_what_is_inside_it_answers_500() {
    let clinic = Clinic::with_folders([folder_in(
        "notes",
        url_of_a_view_that_draws_nothing_of_what_is_inside_it(),
    )]);
    let app = app_of(&clinic);

    assert_get_answers_500_with_nothing_drawn(&app, "/folders/notes").await;
}

#[tokio::test]
async fn an_up_to_a_url_type_of_another_url_routes_answers_500_though_their_routers_are_merged() {
    let clinic = Clinic::with_appointments(&[appointment_of_doctor(3, 7)]);
    let router_of_the_home_and_the_doctors = UrlRoutes::new()
        .route_get_to::<HomeUrl>()
        .route_get_to::<DoctorUrl>()
        .router()
        .unwrap();
    let router_of_the_appointments = UrlRoutes::new()
        .route_get_to::<AppointmentUrl>()
        .router()
        .unwrap();
    let app = router_of_the_home_and_the_doctors
        .merge(router_of_the_appointments)
        .with_state(clinic);

    assert_get_answers_500_with_nothing_drawn(&app, "/appointments/3").await;
    assert_eq!(
        status_and_html_answered_to_get(&app, "/doctors/7").await.0,
        StatusCode::OK
    );
}

#[tokio::test]
async fn a_view_on_the_way_up_that_asks_what_is_inside_it_and_does_not_draw_it_answers_500() {
    let clinic =
        Clinic::with_folders([folder_in("notes", folder_url("box")), closed_folder("box")]);
    let app = app_of(&clinic);

    assert_eq!(
        html_answered_to_get(&app, "/folders/box").await,
        "<div>Closed folder box, empty</div>"
    );
    assert_get_answers_500_with_nothing_drawn(&app, "/folders/notes").await;
}

fn answered<Answered>(request_answered: impl Future<Output = Answered>) -> Answered {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(request_answered)
}

proptest! {
    #[test]
    fn an_appointment_is_drawn_inside_its_doctor_inside_the_home_whatever_their_numbers(
        appointment: u64,
        doctor: u64,
    ) {
        let app = app_of(&Clinic::with_appointments(&[appointment_of_doctor(appointment, doctor)]));

        let html = answered(html_answered_to_get(&app, &format!("/appointments/{appointment}")));

        prop_assert_eq!(
            html,
            format!(
                "<html><head><title>Appointment {appointment}</title></head><body><main>\
                 <h1>Doctor {doctor}</h1><section><p>Appointment {appointment}</p></section>\
                 </main></body></html>"
            )
        );
    }

    #[test]
    fn folders_one_inside_another_are_all_drawn_when_they_are_no_more_than_the_most_views(
        folders in 1..=MOST_VIEWS_ONE_INSIDE_ANOTHER,
    ) {
        let app = app_of(&Clinic::with_folders(folders_numbered_from_1_each_in_the_one_before(folders)));

        let html = answered(html_answered_to_get(&app, &format!("/folders/{folders}")));

        let folders_drawn_from_the_outermost = (1..=folders)
            .map(|number| format!("<div>Folder {number}"))
            .chain((1..=folders).map(|_| "</div>".to_owned()))
            .collect::<String>();
        prop_assert_eq!(html, folders_drawn_from_the_outermost);
    }

    #[test]
    fn more_folders_one_inside_another_than_the_most_views_answer_500(
        folders in MOST_VIEWS_ONE_INSIDE_ANOTHER + 1..=2 * MOST_VIEWS_ONE_INSIDE_ANOTHER,
    ) {
        let app = app_of(&Clinic::with_folders(folders_numbered_from_1_each_in_the_one_before(folders)));

        let (status, html) = answered(status_and_html_answered_to_get(&app, &format!("/folders/{folders}")));

        prop_assert_eq!((status, html.as_str()), ANSWER_500_WITH_NOTHING_DRAWN);
    }

    #[test]
    fn the_controller_at_an_up_receives_the_url_given_with_its_query_and_nothing_of_the_query_sent(
        name_of_the_folder_around in "outer [a-z0-9 ?&=%+#/.]{0,12}",
        its_shelf in proptest::option::of("[a-z0-9 ?&=%+#/.]{1,12}"),
    ) {
        let url_of_the_folder_around = FolderUrl {
            name: name_of_the_folder_around.clone(),
            shelf: its_shelf.clone(),
        };
        let clinic = Clinic::with_folders([folder_in("inner", url_of_the_folder_around.into())]);
        let app = app_of(&clinic);

        answered(html_answered_to_get(&app, "/folders/inner?shelf=sent"));

        prop_assert_eq!(
            clinic.use_cases_asked(),
            [
                asked_for("folder inner on shelf sent"),
                asked_for(&folder_asked_for(&name_of_the_folder_around, its_shelf.as_deref())),
            ]
        );
    }
}
