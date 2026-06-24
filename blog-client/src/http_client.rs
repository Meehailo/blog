use reqwest::StatusCode;
use serde::de::DeserializeOwned;

use crate::{
    error::BlogClientError, AuthResponse, CreatePostRequest, ListPostsResponse, LoginRequest, Post,
    RegisterRequest, UpdatePostRequest,
};

#[derive(Clone)]
pub struct HttpBlogClient {
    base_url: String,
    client: reqwest::Client,
}

impl HttpBlogClient {
    pub fn new(base_url: String) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            client: reqwest::Client::new(),
        }
    }

    pub async fn register(
        &self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let response = self
            .client
            .post(format!("{}/api/auth/register", self.base_url))
            .json(&RegisterRequest {
                username,
                email,
                password,
            })
            .send()
            .await?;

        parse_json_response(response).await
    }

    pub async fn login(
        &self,
        username: &str,
        password: &str,
    ) -> Result<AuthResponse, BlogClientError> {
        let response = self
            .client
            .post(format!("{}/api/auth/login", self.base_url))
            .json(&LoginRequest { username, password })
            .send()
            .await?;

        parse_json_response(response).await
    }

    pub async fn create_post(
        &self,
        token: Option<&str>,
        title: &str,
        content: &str,
    ) -> Result<Post, BlogClientError> {
        let response = self
            .client
            .post(format!("{}/api/posts", self.base_url))
            .bearer_auth(required_token(token)?)
            .json(&CreatePostRequest { title, content })
            .send()
            .await?;

        parse_json_response(response).await
    }

    pub async fn get_post(&self, post_id: i64) -> Result<Post, BlogClientError> {
        let response = self
            .client
            .get(format!("{}/api/posts/{}", self.base_url, post_id))
            .send()
            .await?;

        parse_json_response(response).await
    }

    pub async fn update_post(
        &self,
        token: Option<&str>,
        post_id: i64,
        title: &str,
        content: &str,
    ) -> Result<Post, BlogClientError> {
        let response = self
            .client
            .put(format!("{}/api/posts/{}", self.base_url, post_id))
            .bearer_auth(required_token(token)?)
            .json(&UpdatePostRequest { title, content })
            .send()
            .await?;

        parse_json_response(response).await
    }

    pub async fn delete_post(
        &self,
        token: Option<&str>,
        post_id: i64,
    ) -> Result<(), BlogClientError> {
        let response = self
            .client
            .delete(format!("{}/api/posts/{}", self.base_url, post_id))
            .bearer_auth(required_token(token)?)
            .send()
            .await?;

        parse_empty_response(response).await
    }

    pub async fn list_posts(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<ListPostsResponse, BlogClientError> {
        let response = self
            .client
            .get(format!("{}/api/posts", self.base_url))
            .query(&[("limit", limit), ("offset", offset)])
            .send()
            .await?;

        parse_json_response(response).await
    }
}

fn required_token(token: Option<&str>) -> Result<&str, BlogClientError> {
    token.ok_or(BlogClientError::MissingToken)
}

async fn parse_json_response<ResponseModel: DeserializeOwned>(
    response: reqwest::Response,
) -> Result<ResponseModel, BlogClientError> {
    let status = response.status();

    if status.is_success() {
        return Ok(response.json::<ResponseModel>().await?);
    }

    let body = response.text().await.unwrap_or_default();
    Err(map_status_error(status, body))
}

async fn parse_empty_response(response: reqwest::Response) -> Result<(), BlogClientError> {
    let status = response.status();

    if status.is_success() {
        return Ok(());
    }

    let body = response.text().await.unwrap_or_default();
    Err(map_status_error(status, body))
}

fn map_status_error(status: StatusCode, body: String) -> BlogClientError {
    match status {
        StatusCode::UNAUTHORIZED => BlogClientError::Unauthorized,
        StatusCode::NOT_FOUND => BlogClientError::NotFound(body),
        StatusCode::BAD_REQUEST | StatusCode::CONFLICT | StatusCode::FORBIDDEN => {
            BlogClientError::InvalidRequest(body)
        }
        _ => BlogClientError::UnexpectedResponse(format!("status={status}, body={body}")),
    }
}
