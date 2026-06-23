mod application;
mod data;
mod domain;
mod infrastructure;
mod presentation;
mod server;

use std::sync::Arc;

use anyhow::Context;
use application::{auth_service::AuthService, blog_service::BlogService};
use data::{post_repository::PostgresPostRepository, user_repository::PostgresUserRepository};
use infrastructure::{database, jwt::JwtService, logging};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    logging::init();

    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL is missing")?;
    let jwt_secret = std::env::var("JWT_SECRET").context("JWT_SECRET is missing")?;

    let database_pool = database::create_pool(&database_url).await?;
    database::run_migrations(&database_pool).await?;

    let jwt_service = JwtService::new(&jwt_secret);
    let user_repository = PostgresUserRepository::new(database_pool.clone());
    let post_repository = PostgresPostRepository::new(database_pool);

    let auth_service = Arc::new(AuthService::new(user_repository, jwt_service.clone()));
    let blog_service = Arc::new(BlogService::new(post_repository));

    let http_auth_service = Arc::clone(&auth_service);
    let http_blog_service = Arc::clone(&blog_service);
    let http_jwt_service = jwt_service.clone();

    let grpc_auth_service = Arc::clone(&auth_service);
    let grpc_blog_service = Arc::clone(&blog_service);
    let grpc_jwt_service = jwt_service;

    tokio::select! {
        http_result = server::run_http_server(http_auth_service, http_blog_service, http_jwt_service) => {
            http_result.context("HTTP server stopped with error")?;
        }
        grpc_result = server::run_grpc_server(grpc_auth_service, grpc_blog_service, grpc_jwt_service) => {
            grpc_result.context("gRPC server stopped with error")?;
        }
    }

    Ok(())
}
