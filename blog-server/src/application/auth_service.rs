use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use rand_core::OsRng;

use crate::{
    data::user_repository::PostgresUserRepository,
    domain::{
        error::{AppError, AppResult},
        user::{AuthResponse, LoginRequest, PublicUser, RegisterRequest},
    },
    infrastructure::jwt::JwtService,
};

#[derive(Clone)]
pub struct AuthService {
    user_repository: PostgresUserRepository,
    jwt_service: JwtService,
}

impl AuthService {
    pub fn new(user_repository: PostgresUserRepository, jwt_service: JwtService) -> Self {
        Self {
            user_repository,
            jwt_service,
        }
    }

    pub async fn register(&self, request: RegisterRequest) -> AppResult<AuthResponse> {
        validate_auth_fields(&request.username, &request.password)?;

        let password_hash = hash_password(&request.password)?;
        let user = self
            .user_repository
            .create_user(&request.username, &request.email, &password_hash)
            .await?;

        let token = self.jwt_service.generate_token(user.id, &user.username)?;

        Ok(AuthResponse {
            token,
            user: PublicUser::from(user),
        })
    }

    pub async fn login(&self, request: LoginRequest) -> AppResult<AuthResponse> {
        validate_auth_fields(&request.username, &request.password)?;

        let user = self
            .user_repository
            .find_by_username(&request.username)
            .await?
            .ok_or(AppError::InvalidCredentials)?;

        verify_password(&request.password, &user.password_hash)?;

        let token = self.jwt_service.generate_token(user.id, &user.username)?;

        Ok(AuthResponse {
            token,
            user: PublicUser::from(user),
        })
    }
}

fn validate_auth_fields(username: &str, password: &str) -> AppResult<()> {
    if username.trim().is_empty() {
        return Err(AppError::Validation(
            "username must not be empty".to_string(),
        ));
    }

    if password.len() < 6 {
        return Err(AppError::Validation(
            "password must contain at least 6 characters".to_string(),
        ));
    }

    Ok(())
}

fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|_| AppError::PasswordHash)?
        .to_string();

    Ok(password_hash)
}

fn verify_password(password: &str, password_hash: &str) -> AppResult<()> {
    let parsed_hash = PasswordHash::new(password_hash).map_err(|_| AppError::InvalidCredentials)?;

    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .map_err(|_| AppError::InvalidCredentials)
}
