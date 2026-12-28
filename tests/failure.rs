use axum::http::StatusCode;
use htmx_rust::{
    Failure,
    actionable_error::{Error, ErrorKind},
};

const STATUS_OF_EACH_KIND: [(ErrorKind, StatusCode); 10] = [
    (ErrorKind::InvalidInput, StatusCode::BAD_REQUEST),
    (ErrorKind::Unauthorized, StatusCode::UNAUTHORIZED),
    (ErrorKind::Forbidden, StatusCode::FORBIDDEN),
    (ErrorKind::NotFound, StatusCode::NOT_FOUND),
    (ErrorKind::Conflict, StatusCode::CONFLICT),
    (
        ErrorKind::BusinessRuleViolation,
        StatusCode::UNPROCESSABLE_ENTITY,
    ),
    (ErrorKind::RateLimited, StatusCode::TOO_MANY_REQUESTS),
    (ErrorKind::Internal, StatusCode::INTERNAL_SERVER_ERROR),
    (ErrorKind::Unavailable, StatusCode::SERVICE_UNAVAILABLE),
    (ErrorKind::Busy, StatusCode::SERVICE_UNAVAILABLE),
];

#[test]
fn a_failure_gives_the_status_of_the_kind_of_its_error() {
    for (kind, status_of_the_kind) in STATUS_OF_EACH_KIND {
        let failure = Failure::from(Error::new(kind, "it failed"));

        assert_eq!(failure.status_code(), status_of_the_kind, "{kind}");
    }
}
