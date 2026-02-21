use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

fn main() {
    println!("🦀 OpenClaw CLI Client");
    println!("=====================\n");
    
    // 连接到本地OpenClaw Gateway
    let addr = "127.0.0.1:19001";
    
    match TcpStream::connect_timeout(
        &addr.parse().unwrap(),
        Duration::from_secs(5)
    ) {
        Ok(mut stream) => {
            println!("✅ 已连接到 OpenClaw Gateway\n");
            
            loop {
                print!("> ");
                std::io::stdout().flush().unwrap();
                
                let mut input = String::new();
                std::io::stdin().read_line(&mut input).unwrap();
                let input = input.trim();
                
                if input.is_empty() {
                    continue;
                }
                
                if input == "/quit" || input == "/exit" {
                    println!("👋 再见！");
                    break;
                }
                
                // 发送消息
                let request = format!(
                    "POST /chat HTTP/1.1\r\n\
                     Host: 127.0.0.1:19001\r\n\
                     Content-Type: application/json\r\n\
                     Content-Length: {}\r\n\
                     Connection: close\r\n\
                     \r\n\
                     {{\"message\":\"{}\",\"channel\":\"cli\"}}",
                    input.len() + 30,
                    input
                );
                
                stream.write_all(request.as_bytes()).unwrap();
                
                // 读取响应
                let mut response = String::new();
                stream.read_to_string(&mut response).unwrap();
                
                // 提取JSON部分
                if let Some(json_start) = response.find("\r\n\r\n") {
                    let json = &response[json_start+4..];
                    println!("🤖 回复: {}\n", json);
                }
            }
        }
        Err(e) => {
            println!("❌ 连接失败: {}", e);
            println!("请确保 OpenClaw Gateway 正在运行");
        }
    }
}
