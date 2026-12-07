use crate::ResourceUrl;

/// What a URL locates, as a use case returns it. It gives its canonical URL: the preferred one
/// among the URLs it is found at.
///
/// ```
/// use htmx_rust::{Resource, ResourceUrl, ResourceUrlAsText, UrlPattern};
///
/// pub struct AppointmentUrl { appointment: u64 }
///
/// impl ResourceUrl for AppointmentUrl {
///     type Parameters = (u64,);
///
///     const URL_PATTERN: UrlPattern<(u64,)> = UrlPattern::ROOT.segment("appointments").parameter::<u64>();
///
///     fn from_parameters((appointment,): (u64,)) -> Self {
///         Self { appointment }
///     }
///
///     fn parameters(&self) -> (&u64,) {
///         (&self.appointment,)
///     }
/// }
///
/// pub struct Appointment { appointment: u64 }
///
/// impl Resource for Appointment {
///     type CanonicalUrl = AppointmentUrl;
///
///     fn canonical_url(&self) -> AppointmentUrl {
///         AppointmentUrl { appointment: self.appointment }
///     }
/// }
///
/// let appointment = Appointment { appointment: 3 };
/// assert_eq!(appointment.canonical_url().display().to_string(), "/appointments/3");
/// ```
pub trait Resource {
    type CanonicalUrl: ResourceUrl;

    fn canonical_url(&self) -> Self::CanonicalUrl;
}
