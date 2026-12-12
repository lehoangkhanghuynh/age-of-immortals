use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct CredentialsRequest<'a> {
    pub username: &'a str,
    pub password: &'a str,
}

#[derive(Deserialize)]
pub struct AuthTokenResponse {
    pub token: String,
}

#[derive(Clone, Debug)]
pub enum ApiAction {
    Register,
    Login,
    Get(String),
    Mutation {
        success_message: String,
        refresh_paths: Vec<String>,
    },
}

#[derive(Debug)]
pub struct ApiCommand {
    pub base_url: String,
    pub path: String,
    pub method: HttpMethod,
    pub body: Option<String>,
    pub token: Option<String>,
    pub action: ApiAction,
}

#[derive(Clone, Copy, Debug)]
pub enum HttpMethod {
    Get,
    Post,
}

#[derive(Debug)]
pub struct ApiResponse {
    pub action: ApiAction,
    pub result: Result<String, String>,
}
