use http::uri::PathAndQuery;

use crate::Relation;

/// What a use case returned, a resource or an error, or any part of it gives its related URLs:
/// the next page of what a search found, the doctor of an appointment, the doctors of each
/// specialty a home lists. One function gives them all, each by its [`Relation`] and only when
/// the state allows it.
///
/// ```
/// use htmx_rust::{PathAndQuery, Related, Relation, ResourceUrl, ResourceUrlAsText, UrlPattern};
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
/// pub struct DoctorAppointment { doctor: u64, next_of_its_doctor: Option<u64> }
///
/// impl Related for DoctorAppointment {
///     fn get_related_url(&self, relation: Relation) -> Option<PathAndQuery> {
///         match relation {
///             Relation::UP => DoctorUrl { doctor: self.doctor }.path_and_query().ok(),
///             Relation::NEXT => self
///                 .next_of_its_doctor
///                 .and_then(|appointment| AppointmentUrl { appointment }.path_and_query().ok()),
///             _ => None,
///         }
///     }
/// }
///
/// let last_appointment_of_doctor_7 = DoctorAppointment { doctor: 7, next_of_its_doctor: None };
///
/// let up = last_appointment_of_doctor_7.get_related_url(Relation::UP);
/// assert_eq!(up, Some(PathAndQuery::from_static("/doctors/7")));
/// assert_eq!(last_appointment_of_doctor_7.get_related_url(Relation::NEXT), None);
/// ```
///
/// What has no related URL writes none:
///
/// ```
/// use htmx_rust::{Related, Relation};
///
/// pub struct Specialty;
///
/// impl Related for Specialty {}
///
/// assert_eq!(Specialty.get_related_url(Relation::UP), None);
/// ```
pub trait Related {
    /// The URL that is `relation` to what gives it, made from its URL type, when it has that
    /// relation and its state allows one.
    fn get_related_url(&self, relation: Relation) -> Option<PathAndQuery> {
        let _ = relation;
        None
    }
}
