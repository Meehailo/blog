use actix_web::{dev::ServiceRequest, error, web, Error, HttpMessage};
use actix_web_httpauth::extractors::bearer::BearerAuth;

use crate::infrastructure::jwt::JwtService;

#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub user_id: i64,
    pub username: String,
}

pub async fn jwt_validator(
    request: ServiceRequest,
    credentials: BearerAuth,
) -> Result<ServiceRequest, (Error, ServiceRequest)> {
    let Some(jwt_service) = request
        .app_data::<web::Data<JwtService>>()
        .map(|service_data| service_data.get_ref().clone()) else {
        return Err((error::ErrorUnauthorized("JWT service is missing"), request));
    };

    match jwt_service.verify_token(credentials.token()) {
        Ok(claims) => {
            request.extensions_mut().insert(AuthenticatedUser {
                user_id: claims.user_id,
                username: claims.username,
            });
            Ok(request)
        }
        Err(error) => {
            tracing::warn!(error = %error, "invalid JWT token");
            Err((error::ErrorUnauthorized("invalid token"), request))
        }
    }
}
