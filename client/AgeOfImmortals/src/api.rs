use std::{
    sync::{Mutex, mpsc},
    thread,
};

use bevy::prelude::Resource;
use reqwest::{Client, Method, Url};
use tokio::runtime::Builder;

use crate::models::{ApiCommand, ApiResponse, HttpMethod};

#[derive(Resource)]
pub struct ApiChannels {
    commands: mpsc::Sender<ApiCommand>,
    responses: Mutex<mpsc::Receiver<ApiResponse>>,
}

impl ApiChannels {
    pub fn send(&self, command: ApiCommand) -> Result<(), String> {
        self.commands
            .send(command)
            .map_err(|error| format!("Không gửi được yêu cầu tới API worker: {error}"))
    }

    pub fn try_receive(&self) -> Result<Vec<ApiResponse>, String> {
        let receiver = self
            .responses
            .lock()
            .map_err(|_| "Kênh phản hồi API không khả dụng.".to_string())?;
        Ok(receiver.try_iter().collect())
    }
}

pub fn start_worker() -> Result<ApiChannels, Box<dyn std::error::Error + Send + Sync>> {
    let (command_sender, command_receiver) = mpsc::channel::<ApiCommand>();
    let (response_sender, response_receiver) = mpsc::channel::<ApiResponse>();

    thread::Builder::new()
        .name("age-of-immortals-api".into())
        .spawn(move || {
            let runtime = match Builder::new_current_thread().enable_all().build() {
                Ok(runtime) => runtime,
                Err(error) => {
                    for command in command_receiver {
                        let _ = response_sender.send(ApiResponse {
                            action: command.action,
                            result: Err(format!("Không khởi tạo được HTTP runtime: {error}")),
                        });
                    }
                    return;
                }
            };
            let client = match Client::builder().build() {
                Ok(client) => client,
                Err(error) => {
                    for command in command_receiver {
                        let _ = response_sender.send(ApiResponse {
                            action: command.action,
                            result: Err(format!("Không khởi tạo được HTTP client: {error}")),
                        });
                    }
                    return;
                }
            };

            for command in command_receiver {
                let action = command.action.clone();
                let result = runtime.block_on(send_request(&client, command));
                if response_sender
                    .send(ApiResponse { action, result })
                    .is_err()
                {
                    break;
                }
            }
        })?;

    Ok(ApiChannels {
        commands: command_sender,
        responses: Mutex::new(response_receiver),
    })
}

async fn send_request(client: &Client, command: ApiCommand) -> Result<String, String> {
    let base_url =
        Url::parse(&command.base_url).map_err(|error| format!("API URL không hợp lệ: {error}"))?;
    if !matches!(base_url.scheme(), "http" | "https") {
        return Err("API URL chỉ hỗ trợ HTTP hoặc HTTPS.".into());
    }

    let endpoint = format!(
        "{}/{}",
        base_url.as_str().trim_end_matches('/'),
        command.path.trim_start_matches('/')
    );
    let method = match command.method {
        HttpMethod::Get => Method::GET,
        HttpMethod::Post => Method::POST,
    };
    let mut request = client.request(method, endpoint);
    if let Some(token) = command.token {
        request = request.bearer_auth(token);
    }
    if let Some(body) = command.body {
        request = request
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body);
    }

    let response = request
        .send()
        .await
        .map_err(|error| format!("Không kết nối được API: {error}"))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| format!("Không đọc được phản hồi API: {error}"))?;

    if !status.is_success() {
        return Err(format!("HTTP {}: {body}", status.as_u16()));
    }

    Ok(body)
}
