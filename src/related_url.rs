use crate::ResourceUrl;

/// A URL that what a use case returned, a resource or an error, gives with a relation: the next
/// page of what a search found, the doctor of an appointment. `Relation` is the type of that
/// relation: one of [`relation`](crate::relation), or a type of the app.
///
/// ```
/// use htmx_rust::{RelatedUrl, ResourceUrl, ResourceUrlAsText, UrlPattern, relation::Up};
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
/// ```compile_fail,E0308
/// # use htmx_rust::{RelatedUrl, ResourceUrl, UrlPattern, relation::{Next, Up}};
/// # pub struct DoctorsUrl;
/// # impl ResourceUrl for DoctorsUrl {
/// #     type Parameters = ();
/// #     const URL_PATTERN: UrlPattern = UrlPattern::ROOT.segment("doctors");
/// #     fn from_parameters((): ()) -> Self { Self }
/// #     fn parameters(&self) {}
/// # }
/// pub struct Doctor;
///
/// impl RelatedUrl<Up> for Doctor {
///     type Url = DoctorsUrl;
///
///     fn related_url(&self, _: Up) -> Option<DoctorsUrl> {
///         Some(DoctorsUrl)
///     }
/// }
///
/// let next = Doctor.related_url(Next);
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` gives no URL by the relation `{Relation}`",
    note = "what a GET returns says whether it gives an `up` link: it implements `RelatedUrl<Up>`, with `type Url = NoUrl;` when it never gives one"
)]
pub trait RelatedUrl<Relation> {
    type Url: ResourceUrl;

    /// The URL that is `relation` to what gives it, when its state allows one.
    fn related_url(&self, relation: Relation) -> Option<Self::Url>;
}
