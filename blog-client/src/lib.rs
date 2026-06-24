pub mod error;
pub mod grpc_client;
pub mod http_client;

use serde::{Deserialize, Serialize};

use crate::{error::BlogClientError, grpc_client::GrpcBlogClient, http_client::HttpBlogClient};

#[derive(Debug, Clone)]
pub enum Transport {
    Http(String),
    Grpc(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub author_id: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListPostsResponse {
    pub posts: Vec<Post>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegisterRequest<'a> {
    pub username: &'a str,
    pub email: &'a str,
    pub password: &'a str,
}

#[derive(Debug, Clone, Serialize)]
pub struct LoginRequest<'a> {
    pub username: &'a str,
    pub password: &'a str,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreatePostRequest<'a> {
    pub title: &'a str,
    pub content: &'a str,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdatePostRequest<'a> {
    pub title: &'a str,
    pub content: &'a str,
}

pub struct BlogClient {
    transport: Transport,
    http_client: Option<HttpBlogClient>,
    grpc_client: Option<GrpcBlogClient>,
    token: Option<String>,
}

impl BlogClient {
    pub async fn new(transport: Transport) -> Result<Self, BlogClientError> {
        let http_client = match &transport {
            Transport::Http(base_url) => Some(HttpBlogClient::new(base_url.clone())),
            Transport::Grpc(_) => None,
        };

        let grpc_client = match &transport {
            Transport::Grpc(server_url) => Some(GrpcBlogClient::connect(server_url.clone()).await?),
            Transport::Http(_) => None,
        };

        Ok(Self {
            transport,
            http_client,
            grpc_client,
            token: None,
        })
    }

    pub fn transport(&self) -> &Transport {
        &self.transport
    }

    pub fn set_token(&mut self, token: impl Into<String>) {
        self.token = Some(token.into());
    }

    pub fn get_token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    pub async fn register(
        &mut self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let response = match (&mut self.http_client, &mut self.grpc_client) {
            (Some(client), None) => client.register(username, email, password).await?,
            (None, Some(client)) => client.register(username, email, password).await?,
            _ => return Err(BlogClientError::InvalidTransport),
        };

        self.token = Some(response.token.clone());
        Ok(response)
    }

    pub async fn login(
        &mut self,
        username: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let response = match (&mut self.http_client, &mut self.grpc_client) {
            (Some(client), None) => client.login(username, password).await?,
            (None, Some(client)) => client.login(username, password).await?,
            _ => return Err(BlogClientError::InvalidTransport),
        };

        self.token = Some(response.token.clone());
        Ok(response)
    }

    pub async fn create_post(
        &mut self,
        title: &str,
        content: &str,
    ) -> Result<Post, BlogClientError> {
        match (&mut self.http_client, &mut self.grpc_client) {
            (Some(client), None) => {
                client
                    .create_post(self.token.as_deref(), title, content)
                    .await
            }
            (None, Some(client)) => {
                client
                    .create_post(self.token.as_deref(), title, content)
                    .await
            }
            _ => Err(BlogClientError::InvalidTransport),
        }
    }

    pub async fn get_post(&mut self, post_id: i64) -> Result<Post, BlogClientError> {
        match (&mut self.http_client, &mut self.grpc_client) {
            (Some(client), None) => client.get_post(post_id).await,
            (None, Some(client)) => client.get_post(post_id).await,
            _ => Err(BlogClientError::InvalidTransport),
        }
    }

    pub async fn update_post(
        &mut self,
        post_id: i64,
        title: &str,
        content: &str,
    ) -> Result<Post, BlogClientError> {
        match (&mut self.http_client, &mut self.grpc_client) {
            (Some(client), None) => {
                client
                    .update_post(self.token.as_deref(), post_id, title, content)
                    .await
            }
            (None, Some(client)) => {
                client
                    .update_post(self.token.as_deref(), post_id, title, content)
                    .await
            }
            _ => Err(BlogClientError::InvalidTransport),
        }
    }

    pub async fn delete_post(&mut self, post_id: i64) -> Result<(), BlogClientError> {
        match (&mut self.http_client, &mut self.grpc_client) {
            (Some(client), None) => client.delete_post(self.token.as_deref(), post_id).await,
            (None, Some(client)) => client.delete_post(self.token.as_deref(), post_id).await,
            _ => Err(BlogClientError::InvalidTransport),
        }
    }

    pub async fn list_posts(
        &mut self,
        limit: i64,
        offset: i64,
    ) -> Result<ListPostsResponse, BlogClientError> {
        match (&mut self.http_client, &mut self.grpc_client) {
            (Some(client), None) => client.list_posts(limit, offset).await,
            (None, Some(client)) => client.list_posts(limit, offset).await,
            _ => Err(BlogClientError::InvalidTransport),
        }
    }
}
