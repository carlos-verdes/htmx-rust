use std::fmt::{self, Display, Write};

use crate::{UrlPath, UrlPathParameters, url_path::UrlPathWithoutATextSegmentThatIsEmptyOrDots};

/// A type whose values are the URLs of one kind, such as the URLs of a doctor's appointments.
///
/// It describes its path once, and its URLs are printed and read from that description:
///
/// ```
/// use htmx_rust::{ResourceUrl, ResourceUrlAsText, UrlPath};
///
/// #[derive(Debug, PartialEq)]
/// pub struct DoctorAppointmentUrl { doctor: u64, appointment: u64 }
///
/// impl ResourceUrl for DoctorAppointmentUrl {
///     type Parameters = (u64, u64);
///
///     const PATH: UrlPath<Self::Parameters> = UrlPath::ROOT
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
/// A path whose parameters are not the ones the URL type holds, in the same order, does not
/// compile:
///
/// ```compile_fail,E0308
/// # use htmx_rust::{ResourceUrl, UrlPath};
/// pub struct DoctorUrl { doctor: u64 }
///
/// impl ResourceUrl for DoctorUrl {
///     type Parameters = (u64,);
///
///     const PATH: UrlPath<Self::Parameters> = UrlPath::ROOT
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
/// Neither does a parameter whose type is not a [`UrlPathParameter`](crate::UrlPathParameter):
///
/// ```compile_fail,E0277
/// # use htmx_rust::UrlPath;
/// pub struct DoctorUrn(u64);
///
/// const DOCTOR: UrlPath<(DoctorUrn,)> = UrlPath::ROOT.segment("doctors").parameter::<DoctorUrn>();
/// ```
///
/// Neither does a URL type whose path holds a text segment that is empty, `.` or `..`, once a
/// URL of it is printed, read or routed. `cargo build`, `cargo test` and `cargo run` say so;
/// `cargo check` does not:
///
/// ```compile_fail,E0080
/// # use htmx_rust::{ResourceUrl, ResourceUrlAsText, UrlPath};
/// pub struct ReportsUrl;
///
/// impl ResourceUrl for ReportsUrl {
///     type Parameters = ();
///
///     const PATH: UrlPath = UrlPath::ROOT.segment("doctors").segment("..").segment("reports");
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
pub trait ResourceUrl: Sized {
    /// The types of the parameters of [`Self::PATH`], in order.
    type Parameters: UrlPathParameters;

    /// Where the URLs of this type are found.
    const PATH: UrlPath<Self::Parameters>;

    fn from_parameters(parameters: Self::Parameters) -> Self;

    fn parameters(&self) -> <Self::Parameters as UrlPathParameters>::Borrowed<'_>;
}

/// The URLs of a URL type as text: read from a path and printed, both as [`ResourceUrl::PATH`]
/// says. The library implements it for every URL type, and a URL type cannot implement it
/// another way. One that writes `display` in its [`ResourceUrl`] does not compile:
///
/// ```compile_fail,E0407
/// # use std::fmt::Display;
/// # use htmx_rust::{ResourceUrl, UrlPath};
/// pub struct DoctorsUrl;
///
/// impl ResourceUrl for DoctorsUrl {
///     type Parameters = ();
///
///     const PATH: UrlPath = UrlPath::ROOT.segment("doctors");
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
/// # use htmx_rust::{ResourceUrl, UrlPath};
/// # pub struct DoctorsUrl;
/// impl ResourceUrl for DoctorsUrl {
///     # type Parameters = ();
///     # const PATH: UrlPath = UrlPath::ROOT.segment("doctors");
///     # fn from_parameters((): ()) -> Self { Self }
///     # fn parameters(&self) {}
///     // ...
///     fn from_path(path: &str) -> Option<Self> {
///         (path == "/doctor").then_some(Self)
///     }
/// }
/// ```
///
/// Nor one that writes `prints_exactly`:
///
/// ```compile_fail,E0407
/// # use htmx_rust::{ResourceUrl, UrlPath};
/// # pub struct DoctorsUrl;
/// impl ResourceUrl for DoctorsUrl {
///     # type Parameters = ();
///     # const PATH: UrlPath = UrlPath::ROOT.segment("doctors");
///     # fn from_parameters((): ()) -> Self { Self }
///     # fn parameters(&self) {}
///     // ...
///     fn prints_exactly(&self, path: &str) -> bool {
///         path == "/doctor"
///     }
/// }
/// ```
///
/// Neither does an app that implements this trait:
///
/// ```compile_fail,E0119
/// # use htmx_rust::{ResourceUrl, ResourceUrlAsText, UrlPath};
/// pub struct DoctorsUrl;
///
/// impl ResourceUrl for DoctorsUrl {
///     type Parameters = ();
///
///     const PATH: UrlPath = UrlPath::ROOT.segment("doctors");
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
    /// The URL written as `path`, when `path` is written as [`ResourceUrl::PATH`] says.
    fn from_path(path: &str) -> Option<Self> {
        UrlPathWithoutATextSegmentThatIsEmptyOrDots::of::<Self>()
            .parameters_in(path)
            .map(Self::from_parameters)
    }

    /// What this URL prints, in a link for example.
    fn display(&self) -> impl Display {
        UrlText(self)
    }

    /// Whether this URL prints `path`, character for character: the doctor's URL that prints
    /// `/doctors/7` does not print `/doctors/007`, which reads as the same URL.
    fn prints_exactly(&self, path: &str) -> bool {
        let mut path_not_yet_printed = PathNotYetPrinted(path);
        write!(path_not_yet_printed, "{}", self.display()).is_ok()
            && path_not_yet_printed.0.is_empty()
    }
}

impl<Url: ResourceUrl> ResourceUrlAsText for Url {}

/// What is left of a path after the text written so far, which is an error when the path does
/// not go on with that text.
struct PathNotYetPrinted<'path>(&'path str);

impl Write for PathNotYetPrinted<'_> {
    fn write_str(&mut self, printed: &str) -> fmt::Result {
        self.0 = self.0.strip_prefix(printed).ok_or(fmt::Error)?;
        Ok(())
    }
}

struct UrlText<'url, Url>(&'url Url);

impl<Url: ResourceUrl> Display for UrlText<'_, Url> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        UrlPathWithoutATextSegmentThatIsEmptyOrDots::of::<Url>()
            .write(&self.0.parameters(), formatter)
    }
}
