# Podkaster

Desktop app built with [Tauri 2](https://tauri.app), [React](https://react.dev), and [TypeScript](https://www.typescriptlang.org), bundled with [Vite](https://vite.dev).

## Prerequisites

- [Node.js](https://nodejs.org/)
- [Rust](https://www.rust-lang.org/tools/install)
- Platform dependencies for Tauri: see [Tauri prerequisites](https://tauri.app/start/prerequisites/)

## Development

```bash
npm install
npm run tauri dev
```

## Podkaster API (VPS)

The desktop app talks to the FastAPI backend on your Hostinger VPS:

- **Default:** `http://2.24.210.96:9473`
- **Docs:** `http://2.24.210.96:9473/docs`

Override in `.env`:

```bash
PODKASTER_API_URL=http://2.24.210.96:9473
```

For local development with Docker, use `http://localhost:9473` instead.

Restart `npm run tauri dev` after changing `.env`.

## Replicate API

Copy `.env.example` to `.env` and set your token:

```bash
replicate_podkaster=r8_...
```

The Rust backend exposes Tauri commands: `replicate_status`, `replicate_run_task`, `replicate_run_pipeline`, and `replicate_run_custom`. Default models per task:

| Task | Primary model | Fallback |
|------|---------------|----------|
| `text_generation` | meta/meta-llama-3-8b-instruct | — |
| `speech_synthesis` | minimax/speech-2.8-hd | minimax/speech-2.8-turbo |
| `transcription` | openai/whisper | vaibhavs10/incredibly-fast-whisper |
| `episode_thumbnail` | black-forest-labs/flux-schnell | black-forest-labs/flux-1.1-pro |
| `series_banner` | black-forest-labs/flux-1.1-pro | black-forest-labs/flux-schnell |

Example from the frontend:

```ts
import { invoke } from "@tauri-apps/api/core";

await invoke("replicate_run_task", {
  request: {
    task: "speech_synthesis",
    input: { text: "Welcome to the show.", voice_id: "Wise_Woman" },
  },
});
```

## Build

```bash
npm run tauri build
```

## Recommended IDE setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
