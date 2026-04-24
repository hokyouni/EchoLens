# EchoLens

EchoLens 是一个基于 Tauri v2、Vue 3 和 Rust 的桌面实时字幕应用。它可以采集系统音频或麦克风音频，经可选 VAD 处理后，把 PCM 音频流通过 WebSocket 发送到阿里云 DashScope Gummy，并在透明字幕浮层中实时显示字幕与翻译。

> [!IMPORTANT]
> 当前版本 **仅支持 macOS**。
>
> 原因不是简单的“没适配完”而已：EchoLens 的系统音频采集、透明字幕浮层、全屏应用上层显示，以及部分窗口行为都依赖 macOS 平台能力和私有 API 链路。GitHub Actions 的 release 也只会生成 macOS 构建产物。

## 核心能力

- 实时字幕：将系统音频或麦克风输入转为实时字幕。
- 实时翻译：支持源语言识别与目标语言翻译输出。
- 透明浮层：字幕显示在独立透明窗口中，可置顶、拖动、缩放、点击穿透。
- 全屏辅助：macOS 下支持把字幕浮层压在全屏应用上方。
- 音频链路：支持系统输出与麦克风输入，macOS 下可切换 ScreenCaptureKit / BlackHole 后端。
- 智能分段：可开启 VAD，减少尾音拖沓与空白片段。
- 字幕样式：可调整字体、字号、颜色、透明度、圆角、换行、显示翻译等。
- 日志导出：支持导出字幕记录为 `SRT` 或 `JSON`。
- 调试可视化：内置 overlay / engine 调试视图，方便排查窗口状态与链路问题。

## 技术栈

- 前端：Vue 3 + TypeScript + Vite + Pinia
- 桌面壳：Tauri v2
- 后端：Rust + Tokio + Tauri commands
- 音频：CPAL、ScreenCaptureKit、WebRTC VAD
- 实时识别：DashScope Gummy WebSocket

## 为什么目前只支持 macOS

EchoLens 的关键体验并不是普通桌面窗口：

- 字幕浮层需要在 macOS 全屏 Space 上方继续显示。
- 系统音频采集依赖 macOS 平台能力。
- 窗口会在 setup 阶段被转换为 `NSPanel`，并结合 `FullScreenAuxiliary`、`CanJoinAllSpaces` 等行为工作。

这意味着即使代码里存在部分跨平台分支，当前真正经过设计与调试的发布目标仍然只有 macOS。

## 快速开始

### 1. 安装依赖

确保本机已安装：

- Node.js 20+
- Rust stable toolchain
- Xcode Command Line Tools
- Tauri v2 构建所需环境

然后安装前端依赖：

```bash
npm install
```

### 2. 启动开发模式

```bash
npm run tauri dev
```

前端单独调试也可以运行：

```bash
npm run dev
```

### 3. 配置 DashScope API Key

启动应用后，在设置页填入 DashScope API Key。Key 会保存在系统 Keychain，而不是写入仓库文件。

## 常用命令

```bash
npm run dev
npm run build
npm run test
npm run tauri dev
npm run tauri build
cd src-tauri && cargo test
```

## 项目结构

```text
src/                     Vue 前端与三窗口路由
src/caption-window/      字幕浮层窗口 UI
src/control-window/      控制窗口与设置页面
src/stores/              前端状态管理
src/tests/               Vitest 测试
src-tauri/src/           Rust 引擎、命令、窗口与 overlay 逻辑
src-tauri/icons/         应用图标
```

## Release 流程

仓库内置了 GitHub Actions 发布工作流：

- 工作流文件：`.github/workflows/release.yml`
- 触发方式：
  - 手动触发 `workflow_dispatch`
  - 推送版本标签，例如 `v0.3.9`
- 发布目标：
  - `aarch64-apple-darwin`（Apple Silicon）
  - `x86_64-apple-darwin`（Intel Mac）

### 发布约定

1. 先同步版本号：
   - `package.json`
   - `src-tauri/Cargo.toml`
   - `src-tauri/tauri.conf.json`
2. 提交代码并打标签，例如：

```bash
git tag v0.3.9
git push origin master --tags
```

3. GitHub Actions 会自动构建 macOS release 并上传到 GitHub Releases。

### 可选的 macOS 签名 / 公证 Secrets

如果后续要做签名或 notarization，可以在 GitHub Secrets 里配置这些变量，workflow 会自动透传：

- `APPLE_CERTIFICATE`
- `APPLE_CERTIFICATE_PASSWORD`
- `APPLE_SIGNING_IDENTITY`
- `APPLE_ID`
- `APPLE_PASSWORD`
- `APPLE_TEAM_ID`
- `APPLE_API_ISSUER`
- `APPLE_API_KEY`
- `APPLE_API_KEY_PATH`

未配置时，workflow 仍可用于生成基础 macOS release 产物。

## 测试

前端改动建议至少跑：

```bash
npm run test
```

Rust / Tauri 改动建议至少跑：

```bash
cd src-tauri && cargo test
```

窗口行为、像素换算、透明浮层或全屏辅助相关改动，除了自动化测试，最好再做一次真实 macOS 手测。
