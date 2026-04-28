# EchoLens

Realtime desktop captions for macOS.

EchoLens listens to system audio or microphone input, streams short PCM chunks to Alibaba Cloud DashScope Gummy, and renders live captions in a transparent floating overlay. It is built for meetings, videos, livestreams, and any workflow where captions should stay visible above the active app.

> EchoLens currently targets macOS only. System audio capture, fullscreen overlays, and several window behaviors depend on macOS APIs.

## Highlights

- Realtime captions from system audio or microphone input.
- Optional translation output from DashScope Gummy.
- Transparent caption overlay with drag, resize, always-on-top, and click-through modes.
- Fullscreen-friendly macOS overlay behavior.
- Optional VAD to reduce silent audio traffic.
- Caption style controls for font size, colors, opacity, line count, blur, and layout.
- Caption history export as SRT or JSON.
- API key storage through the system keychain.

## Requirements

- macOS
- Node.js 20+
- Rust stable toolchain
- Xcode Command Line Tools
- A DashScope API key with Gummy realtime recognition access

For system audio capture, EchoLens supports the native ScreenCaptureKit path. A BlackHole-based backend is also available for users who already route audio through a virtual audio device.

## Getting Started

Install dependencies:

```bash
npm install
```

Run the desktop app in development mode:

```bash
npm run tauri dev
```

Open settings in EchoLens and save your DashScope API key. The key is stored in the macOS keychain and is not written to repository files.

## Usage

1. Choose an audio source: system output or microphone.
2. Configure the source language, optional translation target, and caption style.
3. Start captioning from the control window.
4. Position the overlay where it should appear.
5. Enable click-through mode when you want mouse events to pass to the app underneath.

Caption records are kept locally during the session and can be exported from the log view.

## Privacy

EchoLens processes audio locally until it sends recognition audio chunks to DashScope Gummy for transcription and translation. API keys are stored through the system keychain. Review DashScope's service terms and data handling policies before using EchoLens with sensitive audio.

## Releases

The repository includes a GitHub Actions release workflow for macOS builds. Release artifacts are created from version tags such as `v0.3.9`.

## Development

Common commands:

```bash
npm run dev
npm run build
npm run test
npm run tauri dev
npm run tauri build
cd src-tauri && cargo test
```

Project layout:

```text
src/                     Vue frontend for the control and caption windows
src/caption-window/      Caption overlay UI
src/control-window/      Control window, settings, logs, and style editor
src/stores/              Pinia state stores
src-tauri/src/           Rust engine, audio, window, overlay, and Tauri commands
src-tauri/icons/         Bundle icons
```
