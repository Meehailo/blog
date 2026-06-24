use tonic::{metadata::MetadataValue, transport::Channel, Request};

use crate::{error::BlogClientError, AuthResponse, ListPostsResponse, Post, User};

pub mod proto {
    tonic::include_proto!("blog");
}

use proto::{
    blog_service_client::BlogServiceClient, CreatePostRequest, DeletePostRequest, GetPostRequest,
    ListPostsRequest, LoginRequest, RegisterRequest, UpdatePostRequest,
};

pub struct GrpcBlogClient {
    client: BlogServiceClient<Channel>,
}

impl GrpcBlogClient {
    pub async fn connect(server_url: String) -> Result<Self, BlogClientError> {
        let endpoint = normalize_grpc_endpoint(&server_url);
        let client = BlogServiceClient::connect(endpoint).await?;
        Ok(Self { client })
    }

    pub async fn register(
        &mut self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let response = self
            .client
            .register(RegisterRequest {
                username: username.to_string(),
                email: email.to_string(),
                password: password.to_string(),
            })
            .await?
            .into_inner();

        auth_response_from_proto(response)
    }

    pub async fn login(
        &mut self,
        username: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let response = self
            .client
            .login(LoginRequest {
                username: username.to_string(),
                password: password.to_string(),
            })
            .await?
            .into_inner();

        auth_response_from_proto(response)
    }

    pub async fn create_post(
        &mut self,
        token: Option<&str>,
        title: &str,
        content: &str,
    ) -> Result<Post, BlogClientError> {
        let request = authenticated_request(
            CreatePostRequest {
                title: title.to_string(),
                content: content.to_string(),
            },
            token,
        )?;

        let response = self.client.create_post(request).await?.into_inner();
        post_response_from_proto(response)
    }

    pub async fn get_post(&mut self, post_id: i64) -> Result<Post, BlogClientError> {
        let response = self
            .client
            .get_post(GetPostRequest { id: post_id })
            .await?
            .into_inner();

        post_response_from_proto(response)
    }

    pub async fn update_post(
        &mut self,
        token: Option<&str>,
        post_id: i64,
        title: &str,
        content: &str,
    ) -> Result<Post, BlogClientError> {
        let request = authenticated_request(
            UpdatePostRequest {
                id: post_id,
                title: title.to_string(),
                content: content.to_string(),
            },
            token,
        )?;

        let response = self.client.update_post(request).await?.into_inner();
        post_response_from_proto(response)
    }

    pub async fn delete_post(
        &mut self,
        token: Option<&str>,
        post_id: i64,
    ) -> Result<(), BlogClientError> {
        let request = authenticated_request(DeletePostRequest { id: post_id }, token)?;
        self.client.delete_post(request).await?;
        Ok(())
    }

    pub async fn list_posts(
        &mut self,
        limit: i64,
        offset: i64,
    ) -> Result<ListPostsResponse, BlogClientError> {
        let response = self
            .client
            .list_posts(ListPostsRequest { limit, offset })
            .await?
            .into_inner();

        Ok(ListPostsResponse {
            posts: response.posts.into_iter().map(post_from_proto).collect(),
            total: response.total,
            limit: response.limit,
            offset: response.offset,
        })
    }
}

fn normalize_grpc_endpoint(server_url: &str) -> String {
    if server_url.starts_with("http://") || server_url.starts_with("https://") {
        server_url.to_string()
    } else {
        format!("http://{server_url}")
    }
}

fn authenticated_request<RequestMessage>(
    message: RequestMessage,
    token: Option<&str>,
) -> Result<Request<RequestMessage>, BlogClientError> {
    let token = token.ok_or(BlogClientError::MissingToken)?;
    let mut request = Request::new(message);
    let metadata_value: MetadataValue<_> = format!("Bearer {token}").parse()?;
    request
        .metadata_mut()
        .insert("authorization", metadata_value);
    Ok(request)
}

fn auth_response_from_proto(
    response: proto::AuthResponse,
) -> Result<AuthResponse, BlogClientError> {
    let user = response.user.ok_or(BlogClientError::MissingResponseData)?;

    Ok(AuthResponse {
        token: response.token,
        user: user_from_proto(user),
    })
}

fn post_response_from_proto(response: proto::PostResponse) -> Result<Post, BlogClientError> {
    response
        .post
        .map(post_from_proto)
        .ok_or(BlogClientError::MissingResponseData)
}

fn user_from_proto(user: proto::User) -> User {
    User {
        id: user.id,
        username: user.username,
        email: user.email,
        created_at: user.created_at,
    }
}

fn post_from_proto(post: proto::Post) -> Post {
    Post {
        id: post.id,
        title: post.title,
        content: post.content,
        author_id: post.author_id,
        created_at: post.created_at,
        updated_at: post.updated_at,
    }
}
