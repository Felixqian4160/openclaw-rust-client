//! OpenClaw CLI 主程序
//! 使用方法: openclaw-cli --message "你好" --channel cli

use clap::Parser;
use std::io::{self, Write};

#[derive(Parser, Debug)]
#[command(name = "openclaw-cli")]
#[command(about = "OpenClaw CLI客户端", long_about = None)]
struct Args {
    /// 发送的消息
    #[arg(short, long, default_value = "")]
    message: String,
    
    /// 频道 (cli, telegram, discord等)
    #[arg(short, long, default_value = "cli")]
    channel: String,
    
    /// Gateway地址
    #[arg(short, long, default_value = "http://127.0.0.1:19001")]
    gateway: String,
    
    /// API密钥(可选)
    #[arg(short, long)]
    api_key: Option<String>,
    
    /// 交互模式
    #[arg(short, long, default_value = "false")]
    interactive: bool,
    
    /// 检查状态
    #[arg(long, default_value = "false")]
    status: bool,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    
    println!("🦀 OpenClaw CLI Client");
    println!("=====================\n");
    
    // 检查状态
    if args.status {
        match check_status(&args.gateway).await {
            Ok(status) => {
                println!("✅ Gateway状态: {}", status);
            }
            Err(e) => {
                println!("❌ 状态检查失败: {}", e);
            }
        }
        return;
    }
    
    // 交互模式
    if args.interactive {
        println!("输入消息发送，按Ctrl+C退出\n");
        
        loop {
            print!("> ");
            io::stdout().flush().unwrap();
            
            let mut input = String::new();
            if io::stdin().read_line(&mut input).is_err() {
                break;
            }
            
            let input = input.trim();
            if input.is_empty() {
                continue;
            }
            
            if input == "/quit" || input == "/exit" {
                println!("👋 再见!");
                break;
            }
            
            match send_message(&args.gateway, input, &args.channel).await {
                Ok(response) => {
                    println!("🤖 {}\n", response);
                }
                Err(e) => {
                    println!("❌ 错误: {}\n", e);
                }
            }
        }
    }
    // 单次消息模式
    else if !args.message.is_empty() {
        match send_message(&args.gateway, &args.message, &args.channel).await {
            Ok(response) => {
                println!("{}", response);
            }
            Err(e) => {
                eprintln!("错误: {}", e);
                std::process::exit(1);
            }
        }
    }
    // 无参数
    else {
        println!("请使用 --message 或 --interactive");
        println!("示例:");
        println!("  openclaw-cli --message \"你好\"");
        println!("  openclaw-cli --interactive");
        println!("  openclaw-cli --status");
    }
}

/// 检查Gateway状态
async fn check_status(gateway: &str) -> Result<String, Box<dyn std::error::Error>> {
    let url = format!("{}/status", gateway);
    let response = reqwest::get(&url).await?;
    let status = response.text().await?;
    Ok(status)
}

/// 发送消息
async fn send_message(gateway: &str, message: &str, channel: &str) -> Result<String, Box<dyn std::error::Error>> {
    let url = format!("{}/chat", gateway);
    
    let client = reqwest::Client::new();
    
    let request = serde_json::json!({
        "message": message,
        "channel": channel
    });
    
    let response = client.post(&url).json(&request).send().await?;
    
    let result: serde_json::Value = response.json().await?;
    
    if let Some(error) = result.get("error") {
        return Err(format!("API错误: {}", error).into());
    }
    
    if let Some(msg) = result.get("message") {
        return Ok(msg.to_string());
    }
    
    Ok(result.to_string())
}
