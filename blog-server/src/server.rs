use std::{net::SocketAddr, sync::Arc};

use actix_cors::Cors;
use actix_web::{http::header, web, App, HttpServer};
use tonic::transport::Server;

use crate::{
    application::{auth_service::AuthService, blog_service::BlogService},
    infrastructure::jwt::JwtService,
    presentation::{grpc_service::BlogGrpcService, http_handlers},
};

const HTTP_BIND_ADDRESS: &str = "0.0.0.0";
const HTTP_PORT: u16 = 8080;
const GRPC_BIND_ADDRESS: &str = "0.0.0.0:50051";
const CORS_MAX_AGE_SECONDS: usize = 3600;
const DEFAULT_CORS_ALLOWED_ORIGIN: &str = "http://localhost:8000";
const CORS_ALLOWED_ORIGIN_ENV: &str = "CORS_ALLOWED_ORIGIN";

pub async fn run_http_server(
    auth_service: Arc<AuthService>,
    blog_service: Arc<BlogService>,
    jwt_service: JwtService,
) -> std::io::Result<()> {
    tracing::info!(address = %format!("{HTTP_BIND_ADDRESS}:{HTTP_PORT}"), "starting HTTP server");

    HttpServer::new(move || {
        App::new()
            .wrap(build_cors())
            .app_data(web::Data::from(Arc::clone(&auth_service)))
            .app_data(web::Data::from(Arc::clone(&blog_service)))
            .app_data(web::Data::new(jwt_service.clone()))
            .configure(http_handlers::configure_routes)
    })
    .bind((HTTP_BIND_ADDRESS, HTTP_PORT))?
    .run()
    .await
}

pub async fn run_grpc_server(
    auth_service: Arc<AuthService>,
    blog_service: Arc<BlogService>,
    jwt_service: JwtService,
) -> Result<(), tonic::transport::Error> {
    let socket_address: SocketAddr = GRPC_BIND_ADDRESS
        .parse()
        .expect("GRPC_BIND_ADDRESS must be a valid socket address");

    tracing::info!(address = %socket_address, "starting gRPC server");

    let grpc_service = BlogGrpcService::new(auth_service, blog_service, jwt_service);

    Server::builder()
        .add_service(grpc_service.into_server())
        .serve(socket_address)
        .await
}

fn build_cors() -> Cors {
    let allowed_origin = std::env::var(CORS_ALLOWED_ORIGIN_ENV)
        .unwrap_or_else(|_| DEFAULT_CORS_ALLOWED_ORIGIN.to_string());

    Cors::default()
        .allowed_origin(&allowed_origin)
        .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"])
        .allowed_headers(vec![
            header::AUTHORIZATION,
            header::ACCEPT,
            header::CONTENT_TYPE,
        ])
        .max_age(CORS_MAX_AGE_SECONDS)
}
