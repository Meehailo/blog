use actix_web::{http::header, HttpRequest};

use crate::{
    domain::error::{AppError, AppResult},
    infrastructure::jwt::JwtService,
};

#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub user_id: i64,
}

pub fn authenticated_user_from_request(
    http_request: &HttpRequest,
    jwt_service: &JwtService,
) -> AppResult<AuthenticatedUser> {
    let token = bearer_token_from_request(http_request)?;
    let claims = jwt_service.verify_token(token)?;

    Ok(AuthenticatedUser {
        user_id: claims.user_id,
    })
}

fn bearer_token_from_request(http_request: &HttpRequest) -> AppResult<&str> {
    let authorization_header = http_request
        .headers()
        .get(header::AUTHORIZATION)
        .ok_or(AppError::InvalidCredentials)?;

    let authorization_value = authorization_header
        .to_str()
        .map_err(|_| AppError::InvalidCredentials)?;

    authorization_value
        .strip_prefix("Bearer ")
        .filter(|token| !token.trim().is_empty())
        .ok_or(AppError::InvalidCredentials)
}
