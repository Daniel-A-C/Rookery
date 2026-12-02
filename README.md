# Rookery

[![CI](https://github.com/Daniel-A-C/Rookery/actions/workflows/ci.yml/badge.svg)](https://github.com/Daniel-A-C/Rookery/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/Daniel-A-C/Rookery?label=download)](https://github.com/Daniel-A-C/Rookery/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Windows-lightgrey)](#download--install)

> **Living Worlds & Ambient Simulations for Your Desktop**  
> *Open-Source (MIT) • Cross-Platform (macOS & Windows) • Rust + wgpu + Tauri v2 • Ultra-Lightweight*

**Rookery** is an open-source runtime engine and desktop host for interactive, procedural animations and slow-burn ambient simulations (**Realms**) that live quietly behind your desktop icons.

---

## Download & Install

Grab the latest pre-built installer directly from **[GitHub Releases](https://github.com/Daniel-A-C/Rookery/releases/latest)**:

- **macOS (Apple Silicon & Intel Universal)**: Download `Rookery_*_universal.dmg`, open it, and drag **Rookery** into **Applications**.
- **Windows (64-bit)**: Download `Rookery_*_x64-setup.exe` or `Rookery_*_x64_en-US.msi` and run the installer.

> **First-Launch Note (Unsigned Open-Source Build)**  
> Rookery is distributed as an unsigned open-source build:
> - **macOS**: If macOS says *"Apple could not verify Rookery"*, open **System Settings → Privacy & Security** and click **Open Anyway**, or run:
>   ```sh
>   xattr -cr /Applications/Rookery.app
>   ```
> - **Windows**: If Windows SmartScreen appears, click **More info → Run anyway**.

Once launched, Rookery lives quietly in your menu bar / system tray. Click the wing icon or press **`⌘⌥⇧M`** (`Ctrl+Alt+Shift+M` on Windows) to open the control popover at your cursor.

---

## Realms Catalog (9 Included)

### Built-in Native GPU Realms (`wgpu`)

| Realm | Archetype | Description |
| :--- | :--- | :--- |
| **🌲 The Living ASCII Rookery** | Cozy Ecosystem | Procedural layered ASCII forest that grows over days, with 9 tree species, autonomous flocks, birdhouses, wooden plant signs, woodland fauna, and horizontal panning. |
| **🎏 Tranquil Koi Pond** | Cozy Ecosystem | Painterly Japanese water garden with refracted riverbed pebbles, articulated Nishikigoi koi, blooming lotuses, gentle rain, floating paper lanterns, and a bamboo *shishi-odoshi* fountain. |
| **🌌 Cosmic Nebula** | Generative Physics | Deep-space stellar nursery with evolving interstellar dust flow regimes, gravitational vortices, protostar ignition, supernovae, comets, meteor showers, and JWST/Hubble palettes. |
| **🛰️ Orbital Haven** | Slow-Burn Idle | *HELIOS-09* orbital space station with multi-camera CCTV feeds (Single, Main+PiP, 2×2 Grid), autonomous docking ships, roving service bots, room activities, and Y2K themes. |
| **🌧️ Shinjuku Rain** | Ambient Cityscape | Rain-slicked Tokyo night street with neon signage reflections, passing commuter trains, umbrella pedestrians, wind gusts, and distant thunder. |
| **🏙️ Gothic Metropolis** | Generative Cityscape | Towering noir skyline with elevated transit trains, drifting airships, sweeping searchlights, traffic waves, and dynamic camera orbits. |

### Bundled Open-SDK Realms (`apps/`)

| Realm | Archetype | Description |
| :--- | :--- | :--- |
| **✨ Aurora Waves** | Web Canvas SDK | Silky procedural northern lights flowing across a deep starfield with interactive luminous ripples and shooting stars. |
| **🎞️ Dynamic Wallpaper** | Web Canvas SDK | Unobtrusive ambient media player that loops GIFs and video files from your personal drop folder (`Open Media Folder` in the popover). |
| **🪲 Twilight Fireflies** | Custom WGSL Shader | Gentle glowing procedural fireflies dancing in an evening breeze, demonstrating custom WGSL shaders loaded via `rookery.toml`. |

---

## Features

### 🎛️ Open App SDK, Hotkeys & Day-Night Scheduler
- **`rookery.toml` Manifest Specification**: Declarative config defining app metadata, theming, dynamic UI controls (sliders, selects, stats, action buttons), and performance budgets.
- **Playlist & Day/Night Scheduler**: Rotate through realms on an interval (5–60 mins) or shift automatically across morning, afternoon, evening, and night worlds.
- **Zero-Tear Hot-Switching**: Instantly switch realms across all active displays without tearing or window recreation.
- **Customizable Global Hotkeys**:
  - **Menu at Cursor**: `CommandOrControl+Alt+Shift+M`
  - **Direct Desktop Interaction Mode**: `CommandOrControl+Alt+Shift+P`
  - **Favorite Realms Quick-Jump**: `CommandOrControl+Alt+Shift+1` through `9`

### ⚡ Performance & Resource Governance
- **Strict Budgets**: `< 120 MB` peak RAM, `< 1.5%` background CPU usage, verified in CI via `rookery-bench`.
- **Smart Occlusion Detection**: Automatically pauses rendering to `0 FPS` when covered by maximized or fullscreen windows.
- **Power-Aware Pacing**: Dynamically throttles frame rates (or pauses) on battery / low-power mode.

### 📸 Sharing, Export & Updates
- **One-Click Capture**: Export clean, icon-free PNG snapshots, 5-second animated GIF loops, and 60 FPS H.264 MP4 videos directly to `~/Pictures/Rookery`.
- **Shareable Seeds & State URIs**: Copy `rookery://tree/seed-<hex>` or full state URIs to share worlds with friends.
- **In-App Updates**: Signed GitHub Releases with automatic update checks and one-click upgrades.

---

## Architecture & Documentation

- **[Project Vision & Roadmap (`docs/VISION.md`)](docs/VISION.md)**
- **[Host Architecture & Developer Guide (`docs/architecture/host.md`)](docs/architecture/host.md)**
- **[Living ASCII Rookery Architecture (`docs/architecture/rookery-app.md`)](docs/architecture/rookery-app.md)**
- **[Performance Benchmarking & Packaging (`docs/architecture/bench-and-packaging.md`)](docs/architecture/bench-and-packaging.md)**
- **[Catalog, Open App SDK & Scheduler (`docs/architecture/catalog-and-sdk.md`)](docs/architecture/catalog-and-sdk.md)**

---

## Building from Source

Requires [Rust](https://rustup.rs/) (toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml)) and [Node.js 22+](https://nodejs.org/).

### Local macOS App Install (`/Applications/Rookery.app`)

```sh
# 1. Install frontend dependencies (first time only)
npm install

# 2. Build Rookery.app and install it to /Applications/Rookery.app
make install

# 3. Launch Rookery (or open it from Spotlight / Raycast / Applications)
make open
```

### Development & Verification Commands

```sh
make dev        # Run in development mode with live reload
make build      # Build target/release/bundle/macos/Rookery.app without installing
make test       # Run workspace unit tests
make check      # Format + run the full local CI verification suite
```

## License

Licensed under the [MIT License](LICENSE).
