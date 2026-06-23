use actix_web::{web, HttpMessage, HttpRequest, HttpResponse};
use serde::Deserialize;

use crate::{
    application::{auth_service::AuthService, blog_service::BlogService},
    domain::{
        error::AppError,
        post::{CreatePostRequest, UpdatePostRequest},
        user::{LoginRequest, RegisterRequest},
    },
    presentation::middleware::AuthenticatedUser,
};

#[derive(Debug, Deserialize)]
pub struct PaginationQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

const DEFAULT_POSTS_LIMIT: i64 = 10;
const DEFAULT_POSTS_OFFSET: i64 = 0;

pub fn configure_public_routes(config: &mut web::ServiceConfig) {
    config
        .route("/health", web::get().to(health))
        .service(
            web::scope("/api/auth")
                .route("/register", web::post().to(register))
                .route("/login", web::post().to(login)),
        )
        .service(
            web::scope("/api/posts")
                .route("", web::get().to(list_posts))
                .route("/{post_id}", web::get().to(get_post)),
        );
}

pub fn configure_protected_routes(config: &mut web::ServiceConfig) {
    config.service(
        web::scope("/api/posts")
            .route("", web::post().to(create_post))
            .route("/{post_id}", web::put().to(update_post))
            .route("/{post_id}", web::delete().to(delete_post)),
    );
}

pub async fn health() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({ "status": "ok" }))
}

pub async fn register(
    auth_service: web::Data<AuthService>,
    request: web::Json<RegisterRequest>,
) -> HttpResponse {
    match auth_service.register(request.into_inner()).await {
        Ok(response) => HttpResponse::Created().json(response),
        Err(error) => app_error_to_http_response(error),
    }
}

pub async fn login(
    auth_service: web::Data<AuthService>,
    request: web::Json<LoginRequest>,
) -> HttpResponse {
    match auth_service.login(request.into_inner()).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(error) => app_error_to_http_response(error),
    }
}

pub async fn create_post(
    http_request: HttpRequest,
    blog_service: web::Data<BlogService>,
    request: web::Json<CreatePostRequest>,
) -> HttpResponse {
    let authenticated_user = match authenticated_user_from_request(&http_request) {
        Ok(authenticated_user) => authenticated_user,
        Err(response) => return response,
    };

    match blog_service
        .create_post(authenticated_user.user_id, request.into_inner())
        .await
    {
        Ok(post) => HttpResponse::Created().json(post),
        Err(error) => app_error_to_http_response(error),
    }
}

pub async fn get_post(
    blog_service: web::Data<BlogService>,
    post_id: web::Path<i64>,
) -> HttpResponse {
    match blog_service.get_post(post_id.into_inner()).await {
        Ok(post) => HttpResponse::Ok().json(post),
        Err(error) => app_error_to_http_response(error),
    }
}

pub async fn update_post(
    http_request: HttpRequest,
    blog_service: web::Data<BlogService>,
    post_id: web::Path<i64>,
    request: web::Json<UpdatePostRequest>,
) -> HttpResponse {
    let authenticated_user = match authenticated_user_from_request(&http_request) {
        Ok(authenticated_user) => authenticated_user,
        Err(response) => return response,
    };

    match blog_service
        .update_post(post_id.into_inner(), authenticated_user.user_id, request.into_inner())
        .await
    {
        Ok(post) => HttpResponse::Ok().json(post),
        Err(error) => app_error_to_http_response(error),
    }
}

pub async fn delete_post(
    http_request: HttpRequest,
    blog_service: web::Data<BlogService>,
    post_id: web::Path<i64>,
) -> HttpResponse {
    let authenticated_user = match authenticated_user_from_request(&http_request) {
        Ok(authenticated_user) => authenticated_user,
        Err(response) => return response,
    };

    match blog_service
        .delete_post(post_id.into_inner(), authenticated_user.user_id)
        .await
    {
        Ok(()) => HttpResponse::NoContent().finish(),
        Err(error) => app_error_to_http_response(error),
    }
}

pub async fn list_posts(
    blog_service: web::Data<BlogService>,
    query: web::Query<PaginationQuery>,
) -> HttpResponse {
    let limit = query.limit.unwrap_or(DEFAULT_POSTS_LIMIT);
    let offset = query.offset.unwrap_or(DEFAULT_POSTS_OFFSET);

    match blog_service.list_posts(limit, offset).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(error) => app_error_to_http_response(error),
    }
}

fn authenticated_user_from_request(http_request: &HttpRequest) -> Result<AuthenticatedUser, HttpResponse> {
    http_request
        .extensions()
        .get::<AuthenticatedUser>()
        .cloned()
        .ok_or_else(|| HttpResponse::Unauthorized().body("authenticated user is missing"))
}

fn app_error_to_http_response(error: AppError) -> HttpResponse {
    let error_message = error.to_string();

    match error {
        AppError::UserAlreadyExists => HttpResponse::Conflict().body(error_message),
        AppError::InvalidCredentials | AppError::Jwt(_) => {
            HttpResponse::Unauthorized().body(error_message)
        }
        AppError::UserNotFound | AppError::PostNotFound => HttpResponse::NotFound().body(error_message),
        AppError::Forbidden => HttpResponse::Forbidden().body(error_message),
        AppError::Validation(message) => HttpResponse::BadRequest().body(message),
        AppError::Database(database_error) => {
            tracing::error!(error = %database_error, "database error in http handler");
            HttpResponse::InternalServerError().body("database error")
        }
        AppError::PasswordHash => HttpResponse::InternalServerError().body("password hashing error"),
    }
}
