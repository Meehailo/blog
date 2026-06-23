use thiserror::Error;

#[derive(Debug, Error)]
pub enum BlogClientError {
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("grpc status error: {0}")]
    GrpcStatus(#[from] tonic::Status),

    #[error("grpc transport error: {0}")]
    GrpcTransport(#[from] tonic::transport::Error),

    #[error("invalid grpc metadata value: {0}")]
    InvalidMetadataValue(#[from] tonic::metadata::errors::InvalidMetadataValue),

    #[error("response does not contain expected data")]
    MissingResponseData,

    #[error("token is missing; run login or register first")]
    MissingToken,

    #[error("resource not found: {0}")]
    NotFound(String),

    #[error("unauthorized")]
    Unauthorized,

    #[error("invalid request: {0}")]
    InvalidRequest(String),

    #[error("unexpected server response: {0}")]
    UnexpectedResponse(String),

    #[error("invalid transport configuration")]
    InvalidTransport,
}
