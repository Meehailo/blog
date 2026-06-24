#[cfg(target_arch = "wasm32")]
mod wasm_app {
    use gloo_net::http::{Request, Response};
    use serde::{Deserialize, Serialize};
    use wasm_bindgen::prelude::*;

    const DEFAULT_SERVER_URL: &str = "http://localhost:8080";
    const TOKEN_STORAGE_KEY: &str = "blog_token";

    #[derive(Debug, Serialize)]
    struct RegisterRequest {
        username: String,
        email: String,
        password: String,
    }

    #[derive(Debug, Serialize)]
    struct LoginRequest {
        username: String,
        password: String,
    }

    #[derive(Debug, Serialize)]
    struct CreatePostRequest {
        title: String,
        content: String,
    }

    #[derive(Debug, Serialize)]
    struct UpdatePostRequest {
        title: String,
        content: String,
    }

    #[derive(Debug, Deserialize, Serialize)]
    struct AuthResponse {
        token: String,
        user: User,
    }

    #[derive(Debug, Deserialize, Serialize)]
    struct User {
        id: i64,
        username: String,
        email: String,
        created_at: String,
    }

    #[derive(Debug, Deserialize, Serialize)]
    struct Post {
        id: i64,
        title: String,
        content: String,
        author_id: i64,
        created_at: String,
        updated_at: String,
    }

    #[derive(Debug, Deserialize, Serialize)]
    struct ListPostsResponse {
        posts: Vec<Post>,
        total: i64,
        limit: i64,
        offset: i64,
    }

    #[wasm_bindgen]
    pub struct BlogApp {
        server_url: String,
        token: Option<String>,
    }

    #[wasm_bindgen]
    impl BlogApp {
        #[wasm_bindgen(constructor)]
        pub fn new() -> BlogApp {
            BlogApp {
                server_url: DEFAULT_SERVER_URL.to_string(),
                token: get_token_from_storage(),
            }
        }

        #[wasm_bindgen]
        pub fn with_server_url(server_url: String) -> BlogApp {
            BlogApp {
                server_url: server_url.trim_end_matches('/').to_string(),
                token: get_token_from_storage(),
            }
        }

        pub fn is_authenticated(&self) -> bool {
            self.token.is_some()
        }

        pub fn logout(&mut self) -> Result<(), JsValue> {
            self.token = None;
            remove_token_from_storage()
        }

        pub async fn register(
            &mut self,
            username: String,
            email: String,
            password: String,
        ) -> Result<JsValue, JsValue> {
            validate_not_empty(&username, "username")?;
            validate_not_empty(&email, "email")?;
            validate_not_empty(&password, "password")?;

            let response = Request::post(&format!("{}/api/auth/register", self.server_url))
                .json(&RegisterRequest {
                    username,
                    email,
                    password,
                })
                .map_err(js_error)?
                .send()
                .await
                .map_err(js_error)?;

            let auth_response: AuthResponse = parse_json_response(response).await?;
            self.token = Some(auth_response.token.clone());
            save_token_to_storage(&auth_response.token)?;
            to_js_value(&auth_response)
        }

        pub async fn login(
            &mut self,
            username: String,
            password: String,
        ) -> Result<JsValue, JsValue> {
            validate_not_empty(&username, "username")?;
            validate_not_empty(&password, "password")?;

            let response = Request::post(&format!("{}/api/auth/login", self.server_url))
                .json(&LoginRequest { username, password })
                .map_err(js_error)?
                .send()
                .await
                .map_err(js_error)?;

            let auth_response: AuthResponse = parse_json_response(response).await?;
            self.token = Some(auth_response.token.clone());
            save_token_to_storage(&auth_response.token)?;
            to_js_value(&auth_response)
        }

        pub async fn load_posts(&self) -> Result<JsValue, JsValue> {
            let response =
                Request::get(&format!("{}/api/posts?limit=50&offset=0", self.server_url))
                    .send()
                    .await
                    .map_err(js_error)?;

            let posts_response: ListPostsResponse = parse_json_response(response).await?;
            to_js_value(&posts_response)
        }

        pub async fn create_post(
            &self,
            title: String,
            content: String,
        ) -> Result<JsValue, JsValue> {
            validate_not_empty(&title, "title")?;
            validate_not_empty(&content, "content")?;

            let token = self.required_token()?;
            let response = Request::post(&format!("{}/api/posts", self.server_url))
                .header("Authorization", &format!("Bearer {token}"))
                .json(&CreatePostRequest { title, content })
                .map_err(js_error)?
                .send()
                .await
                .map_err(js_error)?;

            let post: Post = parse_json_response(response).await?;
            to_js_value(&post)
        }

        pub async fn update_post(
            &self,
            post_id: i32,
            title: String,
            content: String,
        ) -> Result<JsValue, JsValue> {
            validate_not_empty(&title, "title")?;
            validate_not_empty(&content, "content")?;

            let token = self.required_token()?;
            let response = Request::put(&format!("{}/api/posts/{}", self.server_url, post_id))
                .header("Authorization", &format!("Bearer {token}"))
                .json(&UpdatePostRequest { title, content })
                .map_err(js_error)?
                .send()
                .await
                .map_err(js_error)?;

            let post: Post = parse_json_response(response).await?;
            to_js_value(&post)
        }

        pub async fn delete_post(&self, post_id: i32) -> Result<JsValue, JsValue> {
            let token = self.required_token()?;
            let response = Request::delete(&format!("{}/api/posts/{}", self.server_url, post_id))
                .header("Authorization", &format!("Bearer {token}"))
                .send()
                .await
                .map_err(js_error)?;

            if !response.ok() {
                return Err(JsValue::from_str(&format!(
                    "request failed with status {}",
                    response.status()
                )));
            }

            to_js_value(&serde_json::json!({ "success": true }))
        }

        fn required_token(&self) -> Result<&str, JsValue> {
            self.token
                .as_deref()
                .ok_or_else(|| JsValue::from_str("token is missing; login or register first"))
        }
    }

    async fn parse_json_response<ResponseModel: for<'de> Deserialize<'de>>(
        response: Response,
    ) -> Result<ResponseModel, JsValue> {
        if !response.ok() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(JsValue::from_str(&format!(
                "request failed with status {status}: {body}"
            )));
        }

        response.json::<ResponseModel>().await.map_err(js_error)
    }

    fn validate_not_empty(value: &str, field_name: &str) -> Result<(), JsValue> {
        if value.trim().is_empty() {
            return Err(JsValue::from_str(&format!(
                "{field_name} must not be empty"
            )));
        }

        Ok(())
    }

    fn save_token_to_storage(token: &str) -> Result<(), JsValue> {
        let Some(storage) = local_storage()? else {
            return Ok(());
        };

        storage.set_item(TOKEN_STORAGE_KEY, token)
    }

    fn get_token_from_storage() -> Option<String> {
        local_storage()
            .ok()
            .flatten()
            .and_then(|storage| storage.get_item(TOKEN_STORAGE_KEY).ok().flatten())
    }

    fn remove_token_from_storage() -> Result<(), JsValue> {
        let Some(storage) = local_storage()? else {
            return Ok(());
        };

        storage.remove_item(TOKEN_STORAGE_KEY)
    }

    fn local_storage() -> Result<Option<web_sys::Storage>, JsValue> {
        let window =
            web_sys::window().ok_or_else(|| JsValue::from_str("window is not available"))?;
        window.local_storage()
    }

    fn to_js_value<SerializableValue: Serialize>(
        value: &SerializableValue,
    ) -> Result<JsValue, JsValue> {
        serde_wasm_bindgen::to_value(value).map_err(js_error)
    }

    fn js_error(error: impl std::fmt::Display) -> JsValue {
        JsValue::from_str(&error.to_string())
    }
}

#[cfg(target_arch = "wasm32")]
pub use wasm_app::BlogApp;

#[cfg(not(target_arch = "wasm32"))]
pub struct BlogApp;

#[cfg(not(target_arch = "wasm32"))]
impl BlogApp {
    pub fn new() -> Self {
        Self
    }

    pub fn is_authenticated(&self) -> bool {
        false
    }
}
