# OpenClaw Rust Client

轻量级Rust客户端，连接本地OpenClaw Gateway。

## 功能

- ✅ HTTP REST API连接
- ✅ CLI交互界面
- ✅ 状态检查
- ✅ 单次消息发送

## 快速开始

### 1. 编译

```bash
cd rust-client
cargo build --release
```

### 2. 运行

```bash
# 交互模式
./target/release/openclaw-cli --interactive

# 发送消息
./target/release/openclaw-cli --message "你好"

# 检查状态
./target/release/openclaw-cli --status
```

### 3. Windows编译

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

## 配置

| 参数 | 默认值 | 说明 |
|------|--------|------|
| --gateway | http://127.0.0.1:19001 | Gateway地址 |
| --channel | cli | 频道 |
| --interactive | false | 交互模式 |
| --status | false | 检查状态 |

## 项目结构

```
rust-client/
├── Cargo.toml
├── README.md
├── build.sh
├── build.bat
├── src/
│   ├── lib.rs
│   └── main.rs
└── examples/
    └── simple_tcp.rs
```

## 下一步

- [ ] 添加WebSocket支持
- [ ] 添加GUI界面(egui)
- [ ] 编译为WASM
- [ ] ESP32支持
