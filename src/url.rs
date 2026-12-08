use std::{
    error::Error,
    fmt::{self, Display, Write},
};

use axum::http::Uri;

use crate::{UrlParameters, UrlPattern, url_pattern::UrlPatternTheCompilerAccepts};

/// A type whose values are the URLs of one kind, such as the URLs of a doctor's appointments.
///
/// It describes its URLs once, in a pattern, and they are printed and read from that
/// description:
///
/// ```
/// use htmx_rust::{ResourceUrl, ResourceUrlAsText, UrlPattern};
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
/// assert_eq!(url.display().to_string(), "/doctors/7/appointments/3");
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
/// let link_to_the_reports = ReportsUrl.display().to_string();
/// ```
///
/// The same description names the parameters its URLs write in their query. A parameter whose
/// type is an `Option` may be left out, and the URL prints its query as a form sends it:
///
/// ```
/// use htmx_rust::{ResourceUrl, ResourceUrlAsText, UrlPattern};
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
/// assert_eq!(url.display().to_string(), "/doctors?name=John+Smith&page=2");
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
/// let link_to_the_doctors = DoctorsUrl { name: None, surname: None }.display().to_string();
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

/// The URLs of a URL type as text: read from a path and a query, and printed, both as [`ResourceUrl::URL_PATTERN`]
/// says. The library implements it for every URL type, and a URL type cannot implement it
/// another way. One that writes `display` in its [`ResourceUrl`] does not compile:
///
/// ```compile_fail,E0407
/// # use std::fmt::Display;
/// # use htmx_rust::{ResourceUrl, UrlPattern};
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
///     fn display(&self) -> impl Display {
///         "/doctor"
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
/// Nor one that writes `prints_its_path_as`:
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
///     fn prints_its_path_as(&self, path: &str) -> bool {
///         path == "/doctor"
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

    /// What this URL prints, in a link for example: its path, and its query as a form sends
    /// it.
    fn display(&self) -> impl Display {
        UrlText(self)
    }

    /// Whether this URL prints `path` as its path, character for character: the doctor's URL
    /// that prints `/doctors/7` does not print `/doctors/007`, which reads as the same URL.
    fn prints_its_path_as(&self, path: &str) -> bool {
        let mut path_not_yet_printed = PathNotYetPrinted(path);
        write!(path_not_yet_printed, "{}", path_text(self)).is_ok()
            && path_not_yet_printed.0.is_empty()
    }
}

impl<UrlType: ResourceUrl> ResourceUrlAsText for UrlType {}

/// What is left of a path after the text written so far, which is an error when the path does
/// not go on with that text.
struct PathNotYetPrinted<'path>(&'path str);

impl Write for PathNotYetPrinted<'_> {
    fn write_str(&mut self, printed: &str) -> fmt::Result {
        self.0 = self.0.strip_prefix(printed).ok_or(fmt::Error)?;
        Ok(())
    }
}

struct UrlText<'url, UrlType>(&'url UrlType);

impl<UrlType: ResourceUrl> Display for UrlText<'_, UrlType> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        UrlPatternTheCompilerAccepts::of::<UrlType>().write(&self.0.parameters(), formatter)
    }
}

/// What `url` prints before its query.
pub(crate) fn path_text<UrlType: ResourceUrl>(url: &UrlType) -> impl Display {
    fmt::from_fn(|formatter| {
        UrlPatternTheCompilerAccepts::of::<UrlType>().write_path(&url.parameters(), formatter)
    })
}

/// A URL that no longer says its URL type: what one function gives for relations whose URLs
/// are of different URL types ([`Related`](crate::Related)). It prints what the URL it was made
/// from prints, in a link for example.
///
/// ```
/// use htmx_rust::{ResourceUrl, UntypedUrl, UrlPattern};
///
/// pub struct DoctorUrl { doctor: u64 }
///
/// impl ResourceUrl for DoctorUrl {
///     type Parameters = (u64,);
///
///     const URL_PATTERN: UrlPattern<(u64,)> = UrlPattern::ROOT.segment("doctors").parameter::<u64>();
///
///     fn from_parameters((doctor,): (u64,)) -> Self {
///         Self { doctor }
///     }
///
///     fn parameters(&self) -> (&u64,) {
///         (&self.doctor,)
///     }
/// }
///
/// let url: UntypedUrl = DoctorUrl { doctor: 7 }.into();
/// assert_eq!(url.to_string(), "/doctors/7");
/// ```
///
/// One made from a URL that fails to print, because a parameter of it does, fails to print too.
///
/// It is made only from a URL type, so no URL is written by hand. One made from text does not
/// compile:
///
/// ```compile_fail,E0277
/// # use htmx_rust::UntypedUrl;
/// let url: UntypedUrl = "/doctors/7".into();
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UntypedUrl {
    printed: Result<String, fmt::Error>,
}

impl<UrlType: ResourceUrl> From<UrlType> for UntypedUrl {
    fn from(url: UrlType) -> Self {
        let mut printed = String::new();
        Self {
            printed: write!(printed, "{}", url.display()).map(|()| printed),
        }
    }
}

impl Display for UntypedUrl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.printed.as_ref().map_err(|fmt::Error| fmt::Error)?)
    }
}

/// The URI of a request for this URL, such as the one the library makes for an `up`.
///
/// ```
/// use axum::http::Uri;
/// use htmx_rust::{ResourceUrl, UntypedUrl, UrlPattern};
///
/// pub struct DoctorUrl { doctor: u64 }
///
/// impl ResourceUrl for DoctorUrl {
///     type Parameters = (u64,);
///
///     const URL_PATTERN: UrlPattern<(u64,)> = UrlPattern::ROOT.segment("doctors").parameter::<u64>();
///
///     fn from_parameters((doctor,): (u64,)) -> Self {
///         Self { doctor }
///     }
///
///     fn parameters(&self) -> (&u64,) {
///         (&self.doctor,)
///     }
/// }
///
/// let url: UntypedUrl = DoctorUrl { doctor: 7 }.into();
/// assert_eq!(Uri::try_from(&url).unwrap(), Uri::from_static("/doctors/7"));
/// ```
impl TryFrom<&UntypedUrl> for Uri {
    type Error = UrlThatPrintsNoUri;

    fn try_from(url: &UntypedUrl) -> Result<Self, UrlThatPrintsNoUri> {
        url.printed
            .as_ref()
            .ok()
            .and_then(|printed| printed.parse().ok())
            .ok_or(UrlThatPrintsNoUri)
    }
}

/// An [`UntypedUrl`] gives no URI: the URL it was made from fails to print, or prints what is
/// no URI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UrlThatPrintsNoUri;

impl Display for UrlThatPrintsNoUri {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the URL fails to print, or prints what is no URI")
    }
}

impl Error for UrlThatPrintsNoUri {}
