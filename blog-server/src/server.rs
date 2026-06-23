use std::{net::SocketAddr, sync::Arc};

use actix_cors::Cors;
use actix_web::{web, App, HttpServer};
use actix_web_httpauth::middleware::HttpAuthentication;
use tonic::transport::Server;

use crate::{
    application::{auth_service::AuthService, blog_service::BlogService},
    infrastructure::jwt::JwtService,
    presentation::{grpc_service::BlogGrpcService, http_handlers, middleware::jwt_validator},
};

const HTTP_BIND_ADDRESS: &str = "0.0.0.0";
const HTTP_PORT: u16 = 8080;
const GRPC_BIND_ADDRESS: &str = "0.0.0.0:50051";
const CORS_MAX_AGE_SECONDS: usize = 3600;

pub async fn run_http_server(
    auth_service: Arc<AuthService>,
    blog_service: Arc<BlogService>,
    jwt_service: JwtService,
) -> std::io::Result<()> {
    tracing::info!(address = %format!("{HTTP_BIND_ADDRESS}:{HTTP_PORT}"), "starting HTTP server");

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"])
            .allow_any_header()
            .max_age(CORS_MAX_AGE_SECONDS);

        App::new()
            .wrap(cors)
            .app_data(web::Data::from(Arc::clone(&auth_service)))
            .app_data(web::Data::from(Arc::clone(&blog_service)))
            .app_data(web::Data::new(jwt_service.clone()))
            .configure(http_handlers::configure_public_routes)
            .service(
                web::scope("/api/posts")
                    .wrap(HttpAuthentication::bearer(jwt_validator))
                    .route("", web::post().to(http_handlers::create_post))
                    .route("/{post_id}", web::put().to(http_handlers::update_post))
                    .route("/{post_id}", web::delete().to(http_handlers::delete_post)),
            )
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
