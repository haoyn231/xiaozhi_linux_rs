use crate::config::Config;
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize)]
struct ActivationResponse {
    activation: Option<ActivationInfo>,
}

#[derive(Debug, Deserialize)]
struct ActivationInfo {
    code: Option<String>,
}

pub enum ActivationResult {
    Activated,
    NeedActivation(String), // 包含 6 位验证码
    Error(String),
}

pub async fn check_device_activation(config: &Config) -> ActivationResult {
    // 构造 HTTP URL
    // 从配置文件读取
    let http_url = config.ota_url.as_ref();

    let client = Client::new();

    log::info!("Checking activation status via HTTP: {}", http_url);

    // 构造请求体
    let body = json!({
        "uuid": config.client_id,
        "application": {
            "name": env!("APP_NAME"),
            "version": env!("APP_VERSION")
        },
        "ota": {},
        "board": {
            "type": env!("BOARD_TYPE"),
            "name": env!("BOARD_NAME")
        }
    });

    // 构造请求
    // 参考 C++ control_center.cpp 中的 headers
    // 不包含 Authorization 和 Protocol-Version
    // The golang server requires both Device-Id and Client-Id headers.
    let response = client
        .post(http_url)
        .header("Device-Id", &config.device_id)
        .header("Client-Id", &config.client_id)
        .header("Content-Type", "application/json")
        .header("User-Agent", "weidongshan1")
        .header("Accept-Language", "zh-CN")
        .json(&body)
        .send()
        .await;

    match response {
        Ok(resp) => {
            if resp.status().is_success() {
                // 解析 JSON
                match resp.json::<ActivationResponse>().await {
                    Ok(data) => {
                        // 检查是否有 "activation.code" 字段
                        if let Some(code) = data.activation.and_then(|a| a.code) {
                            return ActivationResult::NeedActivation(code);
                        }
                        // 如果没有 activation 字段，或者字段为空，视为已激活
                        return ActivationResult::Activated;
                    }
                    Err(e) => ActivationResult::Error(format!("JSON parse error: {}", e)),
                }
            } else {
                ActivationResult::Error(format!("HTTP Error: {}", resp.status()))
            }
        }
        Err(e) => ActivationResult::Error(format!("Request failed: {}", e)),
    }
}
