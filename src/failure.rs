use actionable_error::{Error, ErrorKind};
use axum::http::StatusCode;

/// What a controller returns in the place of its resource: it says what happened, and gives
/// all the information the app can provide to fix it. Today it is the error of a use case
/// that failed, and `?` makes one from an [`Error`]; it gives no related URL yet, and it is
/// never a rejected form. It is found at no URL, so it is no [`Resource`](crate::Resource).
///
/// ```
/// use htmx_rust::{Failure, actionable_error::Error};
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
/// assert_eq!(failure.error().to_string(), "doctor 99 was not found");
/// ```
#[derive(Debug)]
pub struct Failure {
    error: Error,
}

impl Failure {
    /// The error the use case gave. A view shows a user only what it displays (`Display`),
    /// which holds nothing of an internal error. Nothing else it holds for a developer
    /// (`Debug`, [`Error::message`], its context, operation, location or source) reaches a
    /// user.
    ///
    /// ```
    /// use htmx_rust::{Failure, actionable_error::Error};
    ///
    /// let failure = Failure::from(Error::internal("no row for doctor 7 in table doctors"));
    ///
    /// assert_eq!(failure.error().to_string(), "Internal server error");
    /// ```
    pub fn error(&self) -> &Error {
        &self.error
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
