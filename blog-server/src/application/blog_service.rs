use crate::{
    data::post_repository::PostgresPostRepository,
    domain::{
        error::{AppError, AppResult},
        post::{CreatePostRequest, Post, PostListResponse, UpdatePostRequest},
    },
};

#[derive(Clone)]
pub struct BlogService {
    post_repository: PostgresPostRepository,
}

impl BlogService {
    pub fn new(post_repository: PostgresPostRepository) -> Self {
        Self { post_repository }
    }

    pub async fn create_post(&self, author_id: i64, request: CreatePostRequest) -> AppResult<Post> {
        validate_post_fields(&request.title, &request.content)?;

        self.post_repository
            .create_post(&request.title, &request.content, author_id)
            .await
    }

    pub async fn get_post(&self, post_id: i64) -> AppResult<Post> {
        self.post_repository
            .find_by_id(post_id)
            .await?
            .ok_or(AppError::PostNotFound)
    }

    pub async fn list_posts(&self, limit: i64, offset: i64) -> AppResult<PostListResponse> {
        let normalized_limit = limit.clamp(1, 100);
        let normalized_offset = offset.max(0);

        self.post_repository
            .list_posts(normalized_limit, normalized_offset)
            .await
    }

    pub async fn update_post(
        &self,
        post_id: i64,
        author_id: i64,
        request: UpdatePostRequest,
    ) -> AppResult<Post> {
        validate_post_fields(&request.title, &request.content)?;

        let existing_post = self.get_post(post_id).await?;
        ensure_author(existing_post.author_id, author_id)?;

        self.post_repository
            .update_post(post_id, &request.title, &request.content)
            .await
    }

    pub async fn delete_post(&self, post_id: i64, author_id: i64) -> AppResult<()> {
        let existing_post = self.get_post(post_id).await?;
        ensure_author(existing_post.author_id, author_id)?;

        self.post_repository.delete_post(post_id).await
    }
}

fn validate_post_fields(title: &str, content: &str) -> AppResult<()> {
    if title.trim().is_empty() {
        return Err(AppError::Validation("title must not be empty".to_string()));
    }

    if content.trim().is_empty() {
        return Err(AppError::Validation(
            "content must not be empty".to_string(),
        ));
    }

    Ok(())
}

fn ensure_author(post_author_id: i64, current_user_id: i64) -> AppResult<()> {
    if post_author_id != current_user_id {
        return Err(AppError::Forbidden);
    }

    Ok(())
}
