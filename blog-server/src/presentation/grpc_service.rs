use std::sync::Arc;

use tonic::{Request, Response, Status};

use crate::{
    application::{auth_service::AuthService, blog_service::BlogService as ApplicationBlogService},
    domain::{
        error::AppError,
        post::{
            CreatePostRequest as DomainCreatePostRequest, Post,
            UpdatePostRequest as DomainUpdatePostRequest,
        },
        user::{
            LoginRequest as DomainLoginRequest, PublicUser,
            RegisterRequest as DomainRegisterRequest,
        },
    },
    infrastructure::jwt::{Claims, JwtService},
};

pub mod proto {
    tonic::include_proto!("blog");
}

use proto::{
    blog_service_server::{BlogService, BlogServiceServer},
    AuthResponse, CreatePostRequest, DeletePostRequest, DeletePostResponse, GetPostRequest,
    ListPostsRequest, ListPostsResponse, LoginRequest, PostResponse, RegisterRequest,
    UpdatePostRequest, User,
};

pub struct BlogGrpcService {
    auth_service: Arc<AuthService>,
    blog_service: Arc<ApplicationBlogService>,
    jwt_service: JwtService,
}

impl BlogGrpcService {
    pub fn new(
        auth_service: Arc<AuthService>,
        blog_service: Arc<ApplicationBlogService>,
        jwt_service: JwtService,
    ) -> Self {
        Self {
            auth_service,
            blog_service,
            jwt_service,
        }
    }

    pub fn into_server(self) -> BlogServiceServer<Self> {
        BlogServiceServer::new(self)
    }

    fn claims_from_metadata<RequestMessage>(
        &self,
        request: &Request<RequestMessage>,
    ) -> Result<Claims, Status> {
        let authorization_header = request
            .metadata()
            .get("authorization")
            .ok_or_else(|| Status::unauthenticated("authorization metadata is missing"))?
            .to_str()
            .map_err(|_| Status::unauthenticated("authorization metadata is invalid"))?;

        let token = authorization_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| {
                Status::unauthenticated("authorization metadata must use Bearer token")
            })?;

        self.jwt_service
            .verify_token(token)
            .map_err(|_| Status::unauthenticated("invalid token"))
    }
}

#[tonic::async_trait]
impl BlogService for BlogGrpcService {
    async fn register(
        &self,
        request: Request<RegisterRequest>,
    ) -> Result<Response<AuthResponse>, Status> {
        let request = request.into_inner();
        let response = self
            .auth_service
            .register(DomainRegisterRequest {
                username: request.username,
                email: request.email,
                password: request.password,
            })
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(AuthResponse {
            token: response.token,
            user: Some(user_to_proto(response.user)),
        }))
    }

    async fn login(
        &self,
        request: Request<LoginRequest>,
    ) -> Result<Response<AuthResponse>, Status> {
        let request = request.into_inner();
        let response = self
            .auth_service
            .login(DomainLoginRequest {
                username: request.username,
                password: request.password,
            })
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(AuthResponse {
            token: response.token,
            user: Some(user_to_proto(response.user)),
        }))
    }

    async fn create_post(
        &self,
        request: Request<CreatePostRequest>,
    ) -> Result<Response<PostResponse>, Status> {
        let claims = self.claims_from_metadata(&request)?;
        let request = request.into_inner();

        let post = self
            .blog_service
            .create_post(
                claims.user_id,
                DomainCreatePostRequest {
                    title: request.title,
                    content: request.content,
                },
            )
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(PostResponse {
            post: Some(post_to_proto(post)),
        }))
    }

    async fn get_post(
        &self,
        request: Request<GetPostRequest>,
    ) -> Result<Response<PostResponse>, Status> {
        let request = request.into_inner();
        let post = self
            .blog_service
            .get_post(request.id)
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(PostResponse {
            post: Some(post_to_proto(post)),
        }))
    }

    async fn update_post(
        &self,
        request: Request<UpdatePostRequest>,
    ) -> Result<Response<PostResponse>, Status> {
        let claims = self.claims_from_metadata(&request)?;
        let request = request.into_inner();

        let post = self
            .blog_service
            .update_post(
                request.id,
                claims.user_id,
                DomainUpdatePostRequest {
                    title: request.title,
                    content: request.content,
                },
            )
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(PostResponse {
            post: Some(post_to_proto(post)),
        }))
    }

    async fn delete_post(
        &self,
        request: Request<DeletePostRequest>,
    ) -> Result<Response<DeletePostResponse>, Status> {
        let claims = self.claims_from_metadata(&request)?;
        let request = request.into_inner();

        self.blog_service
            .delete_post(request.id, claims.user_id)
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(DeletePostResponse { success: true }))
    }

    async fn list_posts(
        &self,
        request: Request<ListPostsRequest>,
    ) -> Result<Response<ListPostsResponse>, Status> {
        let request = request.into_inner();
        let limit = if request.limit == 0 {
            10
        } else {
            request.limit
        };
        let offset = request.offset;

        let response = self
            .blog_service
            .list_posts(limit, offset)
            .await
            .map_err(app_error_to_status)?;

        Ok(Response::new(ListPostsResponse {
            posts: response.posts.into_iter().map(post_to_proto).collect(),
            total: response.total,
            limit: response.limit,
            offset: response.offset,
        }))
    }
}

fn user_to_proto(user: PublicUser) -> User {
    User {
        id: user.id,
        username: user.username,
        email: user.email,
        created_at: user.created_at.to_rfc3339(),
    }
}

fn post_to_proto(post: Post) -> proto::Post {
    proto::Post {
        id: post.id,
        title: post.title,
        content: post.content,
        author_id: post.author_id,
        created_at: post.created_at.to_rfc3339(),
        updated_at: post.updated_at.to_rfc3339(),
    }
}

fn app_error_to_status(error: AppError) -> Status {
    let error_message = error.to_string();

    match error {
        AppError::InvalidCredentials | AppError::Jwt(_) => Status::unauthenticated(error_message),
        AppError::UserAlreadyExists => Status::already_exists(error_message),
        AppError::PostNotFound => Status::not_found(error_message),
        AppError::Forbidden => Status::permission_denied(error_message),
        AppError::Validation(message) => Status::invalid_argument(message),
        AppError::Database(database_error) => {
            tracing::error!(error = %database_error, "database error in grpc service");
            Status::internal("database error")
        }
        AppError::PasswordHash => Status::internal("password hashing error"),
    }
}
