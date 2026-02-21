//! OpenClaw Rust Client Library
//! 轻量级客户端，连接到本地OpenClaw Gateway

use serde::{Deserialize, Serialize};

/// OpenClaw客户端配置
#[derive(Debug, Clone)]
pub struct Config {
    /// Gateway地址
    pub gateway_url: String,
    /// WebSocket URL
    pub ws_url: String,
    /// API密钥(如果需要)
    pub api_key: Option<String>,
    /// 超时时间(秒)
    pub timeout: u64,
    /// 客户端名称
    pub client_name: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            gateway_url: "http://127.0.0.1:19001".to_string(),
            ws_url: "ws://127.0.0.1:19001".to_string(),
            api_key: None,
            timeout: 30,
            client_name: "rust-client".to_string(),
        }
    }
}

/// 聊天请求
#[derive(Debug, Serialize, Deserialize)]
pub struct ChatRequest {
    pub message: String,
    pub channel: String,
}

/// 聊天响应
#[derive(Debug, Serialize, Deserialize)]
pub struct ChatResponse {
    pub message: Option<String>,
    pub error: Option<String>,
}

/// Gateway状态响应
#[derive(Debug, Serialize, Deserialize)]
pub struct StatusResponse {
    pub status: Option<String>,
    pub version: Option<String>,
}

/// 客户端错误
#[derive(Debug, Clone)]
pub enum ClientError {
    Network(String),
    Connection(String),
    Api(String),
    Json(String),
}

impl std::fmt::Display for ClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ClientError::Network(e) => write!(f, "网络错误: {}", e),
            ClientError::Connection(e) => write!(f, "连接失败: {}", e),
            ClientError::Api(e) => write!(f, "API错误: {}", e),
            ClientError::Json(e) => write!(f, "JSON错误: {}", e),
        }
    }
}

impl std::error::Error for ClientError {}

pub type Result<T> = std::result::Result<T, ClientError>;

/// OpenClaw客户端trait
pub trait OpenClawClient: Send + Sync {
    /// 发送聊天消息
    fn chat(&self, message: &str, channel: &str) -> impl std::future::Future<Output = Result<String>> + Send;
    
    /// 检查连接状态
    fn is_connected(&self) -> bool;
}
