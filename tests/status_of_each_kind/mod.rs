use axum::http::StatusCode;
use htmx_rust::actionable_error::ErrorKind;

pub const STATUS_OF_EACH_KIND: [(ErrorKind, StatusCode); 10] = [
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
