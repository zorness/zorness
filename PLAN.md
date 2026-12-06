# zorness — DeepSeek Harness Desktop on Android (plan only, no code)

Project: **zorness**
Goal: Port DeepSeek Harness desktop (the Electron-hosted `dsh` CLI) to Android.
Status: Planning complete. No code written yet.
Chosen UI approach: **GPUI full rewrite** — rebuild DSH desktop UI natively in Rust/GPUI (original web UI not preserved; rewritten natively, following the zed-industries/zed approach).

---

## Decisions made (from this session)

| Decision | Choice |
|----------|--------|
| UI approach | **GPUI full rewrite** — native Rust/GPUI UI over ACP; zed-industries/zed |
| Rendering engine | GPUI (zed-industries); draws own UI via GPU, not a web engine |
| IPC / transport | **Unix domain socket + ACP protocol** |

| Target devices | **arm64** phones first |
| Node.js runtime | **Cross-compile Node from source** (Android NDK toolchain) |
| Distribution channel | **Sideloaded APK** |
| ACP scope | Full parity (chat, goals, tools, plugins, settings, sessions, profiles) |

---

## Why GPUI full rewrite

Keeping the original DSH Web UI unchanged is **not feasible** on Android without Android WebView or Servo — both rejected by the user:

- **Android WebView** — rejected ("slow as fuck")
- **Servo** — rejected ("Not servo obviously")
- **Tauri / deskify** — both use Android WebView under the hood; same slowness problem
- **GPUI / CPUI** — custom Rust UI frameworks; do **not** parse HTML/CSS/JS; require a full rewrite in Rust

GPUI (from Zed / zed-industries) is GPU-accelerated, supports Android via `gpui-mobile` (Vulkan/GL via wgpu, cosmic-text + swash) — rewrite the DSH desktop UI natively in Rust/GPUI rather than embedding a browser.

---

## 1. What "DSH desktop" actually is (from the repo)

Source: https://github.com/deepseek-ai/deepseek-harness (apps/)

| Package | Name | Role |
|---------|------|------|
| `apps/desktop` | `@deepseek-ai/dsh-desktop` | Electron desktop shell; Electron 44, electron-builder, electron-updater |
| `apps/desktop-host` | `@deepseek-ai/dsh-desktop-host` | Private Node-mode host process for the Electron app |
| `apps/cli` | `@deepseek-ai/dsh` | dsh CLI launcher; engines Node ^24.22.3 || >=26.13.1 |
| `apps/web` | `@deepseek-ai/dsh-web-frontend` | Vite-built web UI; served by `dsh web` |

Desktop = Electron shell + Node host + `dsh` CLI + web UI. The `desktop` profile name is reserved for the Electron host; the CLI rejects boot/config for it.

Option B (GPUI rewrite) replaces Electron + WebView with:
- **Android UI**: GPUI (Rust), full rewrite of DSH desktop UI
- **Host process**: `dsh` CLI running headless/acp mode (Node.js, cross-compiled)
- **Transport**: Unix domain socket + ACP protocol between GPUI UI and dsh host

---

## 2. Architecture sketch (Option B / GPUI rewrite)

```
┌─────────────────────────────────────────┐
│  Android app (GPUI UI, Rust)            │
│  • Chat, goals, tools, plugins, settings│
│  • Sessions, profiles, full parity      │
│  • GPU-rendered via wgpu (Vulkan/GL)    │
└─────────────────────┬───────────────────┘
                      │ Unix domain socket
│                     │ ACP protocol (JSON-RPC)
┌─────────────────────┼───────────────────┐
│  DSH host (Node.js ≥24.22 on Android)   │
│  • dsh headless / dsh acp               │
│  • desktop-host process                  │
│  • plugins, sessions, tools              │
└─────────────────────────────────────────┘
```

---

## 3. IPC detail: Unix domain socket + ACP

| Aspect | Details |
|--------|---------|
| **Mechanism** | Socket file on device filesystem (e.g. `/data/local/tmp/zorness.sock`) |
| **Protocol** | DSH ACP (Agent Communication Protocol), JSON-RPC over the socket |
| **Latency** | Low — no TCP overhead, no localhost networking |
| **Bidirectional** | Yes — both UI and host send/receive |
| **Lifecycle coupling** | Weak — independent processes; UI can restart without killing host |
| **Android permissions** | No network permission needed; socket file in app-private storage |
| **Socket lifecycle** | Bind on host start, unlink on clean shutdown; stale file cleanup on crash |

Why not stdio pipe: stdio ties the host lifecycle to the UI process (host dies when UI dies). Unix domain socket decouples them — the dsh host can keep running as a background service while the GPUI UI restarts independently.

Why not localhost HTTP: adds TCP overhead, needs port allocation, requires network permissions on Android.

---

## 4. Recommended roadmap (phased)

**Phase 0 — Runtime prototype.** Cross-compile Node.js ≥24.22 for `aarch64-linux-android` from source (Android NDK). Verify `node --version` on Android.

**Phase 1 — GPUI Android skeleton.** Build a minimal GPUI app on Android (gpui-mobile), verify it renders on arm64 device.

**Phase 2 — dsh host + Unix domain socket + ACP.** Run `dsh headless` / `dsh acp` on Android, expose ACP over Unix domain socket. Verify JSON-RPC round-trip between GPUI UI and Node host.

**Phase 3 — GPUI UI implementation.** Port DSH desktop UI features to GPUI: chat, goals, tools, plugins, settings, sessions, profiles.

**Phase 4 — Android shell.** Foreground service so dsh host keeps running in background. Android permissions, user-accessible file storage vs app-private `$DSH_HOME`.

**Phase 5 — Packaging.** Signing, sideload APK packaging.

**Phase 6 — Parity.** Desktop API replacements (auto-updater, native menus/tray → Android equivalents; broad file-system access → scoped storage).

---

## 5. Key risks

- **Node.js on Android:** cross-compiling from source is complex (NDK toolchain, Android patches for Node).
- **`engines.node`** is enforced by DSH at startup (^24.22.3 || >=26.13.1).
- Native addons in DSH packages may not build/run on Android.
- GPUI Android support via gpui-mobile is community-maintained; verify stability on target devices.
- Android background-execution limits → foreground service needed.
- Storage model: app-private `$DSH_HOME` vs user-visible files.
- ACP protocol implementation over Unix domain socket on Android needs verification.

---

## 6. Decisions already made

- UI approach: GPUI full rewrite (zed-industries/zed)
- IPC/transport: Unix domain socket + ACP protocol
- Target devices: arm64 phones first
- Node.js runtime: Cross-compile Node from source
- Distribution channel: Sideloaded APK
- ACP scope: Full parity

No code written yet. Plan is complete.
