@echo off
REM OpenClaw Rust Client Build Script for Windows
REM 使用前需要安装Rust: https://rustup.rs/

echo OpenClaw Rust Client Build Script
echo ===================================

REM 检查Rust是否安装
where cargo >nul 2>nul
if %ERRORLEVEL% neq 0 (
    echo [ERROR] Rust未安装
    echo 请先安装Rust: https://rustup.rs/
    exit /b 1
)

echo [OK] Rust已安装

REM 进入项目目录
cd /d "%~dp0"

REM 构建
echo [BUILD] 编译中...
cargo build --release

if %ERRORLEVEL% neq 0 (
    echo [ERROR] 编译失败
    exit /b 1
)

echo.
echo [OK] 编译完成!
echo.
echo 使用方法:
echo   target\release\openclaw-cli --interactive  ^# 交互模式
echo   target\release\openclaw-cli --message "你好"  ^# 发送消息
echo   target\release\openclaw-cli --status  ^# 检查状态
