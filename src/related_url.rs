use crate::ResourceUrl;

/// A URL a resource gives beside its canonical one, by what that URL is to the resource: the
/// next page of what a search found, the doctor of an appointment. `Relation` is the type of
/// that relation: one of [`relation`](crate::relation), or a type of the app.
///
/// ```
/// use htmx_rust::{RelatedUrl, ResourceUrl, ResourceUrlAsText, UrlPath, relation::Up};
///
/// pub struct DoctorUrl { doctor: u64 }
///
/// impl ResourceUrl for DoctorUrl {
///     type Parameters = (u64,);
///
///     const PATH: UrlPath<(u64,)> = UrlPath::ROOT.segment("doctors").parameter::<u64>();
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
/// pub struct Appointment { doctor: u64 }
///
/// impl RelatedUrl<Up> for Appointment {
///     type Url = DoctorUrl;
///
///     fn related_url(&self, _: Up) -> Option<DoctorUrl> {
///         Some(DoctorUrl { doctor: self.doctor })
///     }
/// }
///
/// let up = Appointment { doctor: 7 }.related_url(Up);
/// assert_eq!(up.map(|doctor_url| doctor_url.display().to_string()).as_deref(), Some("/doctors/7"));
/// ```
///
/// A resource asked for a relation it does not have does not compile:
///
/// ```compile_fail,E0599
/// use htmx_rust::{RelatedUrl, relation::Next};
///
/// pub struct Appointment { doctor: u64 }
///
/// let next = Appointment { doctor: 7 }.related_url(Next);
/// ```
pub trait RelatedUrl<Relation> {
    type Url: ResourceUrl;

    /// The URL that is `relation` to this resource, when its state allows one.
    fn related_url(&self, relation: Relation) -> Option<Self::Url>;
}
