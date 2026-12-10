use std::{error::Error, fmt};

use http::uri::PathAndQuery;

use crate::{UrlParameters, UrlPattern, url_pattern::UrlPatternTheCompilerAccepts};

/// A type whose values are the URLs of one kind, such as the URLs of a doctor's appointments.
///
/// It describes its URLs once, in a pattern, and they are printed and read from that
/// description:
///
/// ```
/// use htmx_rust::{PathAndQuery, ResourceUrl, ResourceUrlAsText, UrlPattern};
///
/// #[derive(Debug, PartialEq)]
/// pub struct DoctorAppointmentUrl { doctor: u64, appointment: u64 }
///
/// impl ResourceUrl for DoctorAppointmentUrl {
///     type Parameters = (u64, u64);
///
///     const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
///         .segment("doctors")
///         .parameter::<u64>()
///         .segment("appointments")
///         .parameter::<u64>();
///
///     fn from_parameters((doctor, appointment): Self::Parameters) -> Self {
///         Self { doctor, appointment }
///     }
///
///     fn parameters(&self) -> (&u64, &u64) {
///         (&self.doctor, &self.appointment)
///     }
/// }
///
/// let url = DoctorAppointmentUrl { doctor: 7, appointment: 3 };
/// assert_eq!(url.path_and_query(), Ok(PathAndQuery::from_static("/doctors/7/appointments/3")));
/// assert_eq!(DoctorAppointmentUrl::from_path("/doctors/7/appointments/3"), Some(url));
/// assert_eq!(DoctorAppointmentUrl::from_path("/doctors/seven/appointments/3"), None);
/// ```
///
/// A pattern whose parameters are not the ones the URL type holds, in the same order, does not
/// compile:
///
/// ```compile_fail,E0308
/// # use htmx_rust::{ResourceUrl, UrlPattern};
/// pub struct DoctorUrl { doctor: u64 }
///
/// impl ResourceUrl for DoctorUrl {
///     type Parameters = (u64,);
///
///     const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
///         .segment("doctors")
///         .parameter::<u64>()
///         .segment("appointments")
///         .parameter::<u64>();
///
///     fn from_parameters((doctor,): Self::Parameters) -> Self {
///         Self { doctor }
///     }
///
///     fn parameters(&self) -> (&u64,) {
///         (&self.doctor,)
///     }
/// }
/// ```
///
/// Neither does a parameter whose type is not a [`UrlParameter`](crate::UrlParameter):
///
/// ```compile_fail,E0277
/// # use htmx_rust::UrlPattern;
/// pub struct DoctorUrn(u64);
///
/// const DOCTOR: UrlPattern<(DoctorUrn,)> = UrlPattern::ROOT.segment("doctors").parameter::<DoctorUrn>();
/// ```
///
/// Neither does a URL type whose pattern holds a text segment that is empty, `.` or `..`, once a
/// URL of it is printed, read or routed. `cargo build`, `cargo test` and `cargo run` say so;
/// `cargo check` does not:
///
/// ```compile_fail,E0080
/// # use htmx_rust::{ResourceUrl, ResourceUrlAsText, UrlPattern};
/// pub struct ReportsUrl;
///
/// impl ResourceUrl for ReportsUrl {
///     type Parameters = ();
///
///     const URL_PATTERN: UrlPattern = UrlPattern::ROOT.segment("doctors").segment("..").segment("reports");
///
///     fn from_parameters((): ()) -> Self {
///         Self
///     }
///
///     fn parameters(&self) {}
/// }
///
/// let link_to_the_reports = ReportsUrl.path_and_query();
/// ```
///
/// The same description names the parameters its URLs write in their query. A parameter whose
/// type is an `Option` may be left out, and the URL prints its query as a form sends it:
///
/// ```
/// use htmx_rust::{PathAndQuery, ResourceUrl, ResourceUrlAsText, UrlPattern};
///
/// #[derive(Debug, PartialEq)]
/// pub struct DoctorsUrl { name: Option<String>, page: Option<u64> }
///
/// impl ResourceUrl for DoctorsUrl {
///     type Parameters = (Option<String>, Option<u64>);
///
///     const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
///         .segment("doctors")
///         .query_parameter::<Option<String>>("name")
///         .query_parameter::<Option<u64>>("page");
///
///     fn from_parameters((name, page): Self::Parameters) -> Self {
///         Self { name, page }
///     }
///
///     fn parameters(&self) -> (&Option<String>, &Option<u64>) {
///         (&self.name, &self.page)
///     }
/// }
///
/// let url = DoctorsUrl { name: Some("John Smith".to_owned()), page: Some(2) };
/// assert_eq!(url.path_and_query(), Ok(PathAndQuery::from_static("/doctors?name=John+Smith&page=2")));
/// assert_eq!(
///     DoctorsUrl::from_path_and_query("/doctors", Some("page=2&name=John+Smith&mode=dark")),
///     Some(url)
/// );
/// assert_eq!(
///     DoctorsUrl::from_path_and_query("/doctors", Some("name=&page=")),
///     Some(DoctorsUrl { name: None, page: None })
/// );
/// assert_eq!(DoctorsUrl::from_path_and_query("/doctors", Some("page=two")), None);
/// ```
///
/// A URL type whose pattern holds two query parameters of one name does not compile either, once
/// a URL of it is printed, read or routed:
///
/// ```compile_fail,E0080
/// # use htmx_rust::{ResourceUrl, ResourceUrlAsText, UrlPattern};
/// pub struct DoctorsUrl { name: Option<String>, surname: Option<String> }
///
/// impl ResourceUrl for DoctorsUrl {
///     type Parameters = (Option<String>, Option<String>);
///
///     const URL_PATTERN: UrlPattern<Self::Parameters> = UrlPattern::ROOT
///         .segment("doctors")
///         .query_parameter::<Option<String>>("name")
///         .query_parameter::<Option<String>>("name");
///
///     fn from_parameters((name, surname): Self::Parameters) -> Self {
///         Self { name, surname }
///     }
///
///     fn parameters(&self) -> (&Option<String>, &Option<String>) {
///         (&self.name, &self.surname)
///     }
/// }
///
/// let link_to_the_doctors = DoctorsUrl { name: None, surname: None }.path_and_query();
/// ```
pub trait ResourceUrl: Sized {
    /// The types of the parameters of [`Self::URL_PATTERN`], in the order they are added to it.
    type Parameters: UrlParameters;

    /// The pattern of the URLs of this type: where they are found, and the parameters they
    /// write in their query.
    const URL_PATTERN: UrlPattern<Self::Parameters>;

    fn from_parameters(parameters: Self::Parameters) -> Self;

    fn parameters(&self) -> <Self::Parameters as UrlParameters>::Borrowed<'_>;
}

/// The URLs of a URL type as text: read from a path and a query, and printed as one, both as
/// [`ResourceUrl::URL_PATTERN`] says. The library implements it for every URL type, and a URL
/// type cannot implement it another way. One that writes `path_and_query` in its
/// [`ResourceUrl`] does not compile:
///
/// ```compile_fail,E0407
/// # use htmx_rust::{PathAndQuery, ResourceUrl, UrlLongerThanHttpHolds, UrlPattern};
/// pub struct DoctorsUrl;
///
/// impl ResourceUrl for DoctorsUrl {
///     type Parameters = ();
///
///     const URL_PATTERN: UrlPattern = UrlPattern::ROOT.segment("doctors");
///
///     fn from_parameters((): ()) -> Self {
///         Self
///     }
///
///     fn parameters(&self) {}
///
///     fn path_and_query(&self) -> Result<PathAndQuery, UrlLongerThanHttpHolds> {
///         Ok(PathAndQuery::from_static("/doctor"))
///     }
/// }
/// ```
///
/// Neither does one that writes `from_path` there:
///
/// ```compile_fail,E0407
/// # use htmx_rust::{ResourceUrl, UrlPattern};
/// # pub struct DoctorsUrl;
/// impl ResourceUrl for DoctorsUrl {
///     # type Parameters = ();
///     # const URL_PATTERN: UrlPattern = UrlPattern::ROOT.segment("doctors");
///     # fn from_parameters((): ()) -> Self { Self }
///     # fn parameters(&self) {}
///     // ...
///     fn from_path(path: &str) -> Option<Self> {
///         (path == "/doctor").then_some(Self)
///     }
/// }
/// ```
///
/// Neither does an app that implements this trait:
///
/// ```compile_fail,E0119
/// # use htmx_rust::{ResourceUrl, ResourceUrlAsText, UrlPattern};
/// pub struct DoctorsUrl;
///
/// impl ResourceUrl for DoctorsUrl {
///     type Parameters = ();
///
///     const URL_PATTERN: UrlPattern = UrlPattern::ROOT.segment("doctors");
///
///     fn from_parameters((): ()) -> Self {
///         Self
///     }
///
///     fn parameters(&self) {}
/// }
///
/// impl ResourceUrlAsText for DoctorsUrl {}
/// ```
pub trait ResourceUrlAsText: ResourceUrl {
    /// The URL written as `path`, with no query, when `path` is written as
    /// [`ResourceUrl::URL_PATTERN`] says.
    fn from_path(path: &str) -> Option<Self> {
        Self::from_path_and_query(path, None)
    }

    /// The URL written as `path` and `query`, when they are written as [`ResourceUrl::URL_PATTERN`]
    /// says. `query` is what goes after the `?`.
    ///
    /// A query reads in any order, an empty value of a parameter the URL may leave out reads
    /// as left out, and a parameter [`ResourceUrl::URL_PATTERN`] does not name is not read.
    fn from_path_and_query(path: &str, query: Option<&str>) -> Option<Self> {
        UrlPatternTheCompilerAccepts::of::<Self>()
            .parameters_in(path, query)
            .map(Self::from_parameters)
    }

    /// The path of this URL and its query as a form sends it: what a link to it holds, and what
    /// a request for it asks.
    ///
    /// `http` holds no path and query longer than 65,534 bytes, so a URL that prints more has
    /// none. A request for such a URL is answered `414` before the controller, so the URL a
    /// controller receives has one.
    fn path_and_query(&self) -> Result<PathAndQuery, UrlLongerThanHttpHolds> {
        let mut printed = String::new();
        UrlPatternTheCompilerAccepts::of::<Self>().write(&self.parameters(), &mut printed);
        PathAndQuery::try_from(printed).map_err(|_refused_for_its_length| UrlLongerThanHttpHolds)
    }
}

impl<UrlType: ResourceUrl> ResourceUrlAsText for UrlType {}

/// A URL prints more than the 65,534 bytes `http` holds in a path and query, so it has no
/// [`PathAndQuery`]. The library escapes all it prints, so its length is the one reason `http`
/// refuses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UrlLongerThanHttpHolds;

impl fmt::Display for UrlLongerThanHttpHolds {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .write_str("the URL prints more than the 65,534 bytes http holds in a path and query")
    }
}

impl Error for UrlLongerThanHttpHolds {}
