#!/bin/bash
# OpenClaw Rust Client Build Script
# 在Windows上运行前需要安装Rust: https://rustup.rs/

set -e

echo "🦀 OpenClaw Rust Client 构建脚本"
echo "================================"

# 检查Rust是否安装
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust未安装"
    echo "请先安装Rust: https://rustup.rs/"
    exit 1
fi

echo "✅ Rust已安装"

# 进入项目目录
cd "$(dirname "$0")"

# 构建
echo "📦 编译中..."
cargo build --release

echo "✅ 编译完成!"
echo ""
echo "使用方法:"
echo "  ./target/release/openclaw-cli --interactive  # 交互模式"
echo "  ./target/release/openclaw-cli --message \"你好\"  # 发送消息"
echo "  ./target/release/openclaw-cli --status  # 检查状态"
