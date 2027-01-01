use std::fmt;

use actionable_error::{Error, ErrorKind, ErrorStatus};
use axum::http::StatusCode;

/// What a controller returns in the place of its resource: it says what happened, and gives
/// all the information the app can provide to fix it. Today it is the error of a use case
/// that failed, and `?` makes one from an [`Error`]; it gives no related URL yet, and it is
/// never a rejected form. It is found at no URL, so it is no [`Resource`](crate::Resource).
///
/// What draws a failure reaches only what is safe to show a user and helps them recover:
/// what the failure displays (`Display`), which holds nothing of an internal error, its
/// [kind](Failure::kind), and [whether and when to retry](Failure::error_status). What the error
/// holds for a developer ([`Error::message`], its context, operation, source and location)
/// cannot be reached from a failure.
///
/// ```
/// use htmx_rust::{Failure, actionable_error::{Error, ErrorKind, ErrorStatus}};
///
/// fn find_doctor(doctor: u64) -> Result<&'static str, Error> {
///     Err(Error::not_found(format!("doctor {doctor} was not found")))
/// }
///
/// fn name_of_doctor(doctor: u64) -> Result<&'static str, Failure> {
///     Ok(find_doctor(doctor)?)
/// }
///
/// let failure = name_of_doctor(99).unwrap_err();
///
/// assert_eq!(failure.status_code(), 404);
/// assert_eq!(failure.to_string(), "doctor 99 was not found");
/// assert_eq!(failure.kind(), ErrorKind::NotFound);
/// assert_eq!(failure.error_status(), ErrorStatus::Permanent);
/// ```
///
/// The error a failure holds is out of reach:
///
/// ```compile_fail,E0616
/// use htmx_rust::{Failure, actionable_error::Error};
///
/// let failure = Failure::from(Error::internal("no row for doctor 7 in table doctors"));
///
/// failure.error.message();
/// ```
pub struct Failure {
    error: Error,
}

impl Failure {
    /// The kind of the error, which says what a user can do about it.
    pub fn kind(&self) -> ErrorKind {
        self.error.kind()
    }

    /// Whether the same request is worth sending again: not when the error is permanent, after
    /// the wait the use case gave when it is temporary, and later when every retry already made
    /// failed.
    ///
    /// ```
    /// use std::time::Duration;
    ///
    /// use htmx_rust::{Failure, actionable_error::{Error, ErrorStatus}};
    ///
    /// let in_a_minute = Duration::from_secs(60);
    /// let failure = Failure::from(Error::unavailable("the clinic is closed").with_retry_after(in_a_minute));
    ///
    /// assert_eq!(failure.error_status(), ErrorStatus::Temporary { retry_after: Some(in_a_minute) });
    /// ```
    pub fn error_status(&self) -> ErrorStatus {
        self.error.status()
    }

    /// The status of the answer to a request whose use case gave this failure, which the kind
    /// of its error decides:
    ///
    /// | Kind of the error | Status |
    /// | --- | --- |
    /// | `InvalidInput` | `400` |
    /// | `Unauthorized` | `401` |
    /// | `Forbidden` | `403` |
    /// | `NotFound` | `404` |
    /// | `Conflict` | `409` |
    /// | `BusinessRuleViolation` | `422` |
    /// | `RateLimited` | `429` |
    /// | `Internal` | `500` |
    /// | `Unavailable`, `Busy` | `503` |
    ///
    /// HTTP requires a `WWW-Authenticate` header of an answer of `401`: "The server generating
    /// a 401 response MUST send a WWW-Authenticate header field (Section 11.6.1) containing at
    /// least one challenge applicable to the target resource"
    /// ([RFC 9110, section 15.5.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-15.5.2)).
    /// The library adds none, because it does not know how the app signs in: the layer of the
    /// app that signs in adds it to each `401`.
    pub fn status_code(&self) -> StatusCode {
        match self.error.kind() {
            ErrorKind::InvalidInput => StatusCode::BAD_REQUEST,
            ErrorKind::Unauthorized => StatusCode::UNAUTHORIZED,
            ErrorKind::Forbidden => StatusCode::FORBIDDEN,
            ErrorKind::NotFound => StatusCode::NOT_FOUND,
            ErrorKind::Conflict => StatusCode::CONFLICT,
            ErrorKind::BusinessRuleViolation => StatusCode::UNPROCESSABLE_ENTITY,
            ErrorKind::RateLimited => StatusCode::TOO_MANY_REQUESTS,
            ErrorKind::Internal => StatusCode::INTERNAL_SERVER_ERROR,
            ErrorKind::Unavailable | ErrorKind::Busy => StatusCode::SERVICE_UNAVAILABLE,
        }
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self { error }
    }
}

/// What the error prints for a user, which holds nothing of an internal error.
///
/// ```
/// use htmx_rust::{Failure, actionable_error::Error};
///
/// let failure = Failure::from(Error::internal("no row for doctor 7 in table doctors"));
///
/// assert_eq!(failure.to_string(), "Internal server error");
/// ```
impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.error, formatter)
    }
}

/// Only what a failure gives what draws it, and `..` for what the error holds for a developer,
/// which is left out.
///
/// ```
/// use htmx_rust::{Failure, actionable_error::Error};
///
/// let failure = Failure::from(Error::internal("no row for doctor 7 in table doctors"));
///
/// assert_eq!(
///     format!("{failure:?}"),
///     "Failure { kind: \u{1F4A5} Internal Error, error_status: \u{1F6D1} Permanent, \
///      retry_after: None, displays: \"Internal server error\", .. }"
/// );
/// ```
impl fmt::Debug for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Failure")
            .field("kind", &self.kind())
            .field("error_status", &self.error_status())
            .field("retry_after", &self.error.retry_after())
            .field("displays", &self.to_string())
            .finish_non_exhaustive()
    }
}
