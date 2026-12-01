# AGENTS.md — Misete

This file is the project-wide instruction and current-context document for AI coding agents working on **Misete**.

> **Mandatory maintenance rule:** Read this file before making changes. At the end of every coding task, review and update this file before reporting completion. Keep the project description, architecture, important decisions, dependency status, verified commands, current milestone, and next steps accurate. Do not leave stale instructions or claim an unverified feature is complete. If a task does not change any of those items, retain the file unchanged and explicitly say that it was reviewed. Any coding-agent prompt created for this repository must repeat this requirement.

## 1. Project overview

Misete is a Rust GUI and animation framework intended to support:

- Native desktop applications on Windows, Linux, and macOS.
- Web applications through WebAssembly and a browser-managed canvas/container.
- Android and iOS applications in a later stage.
- Custom-rendered interfaces with expressive motion, including easing, spring animations, transitions, button feedback, and celebratory effects.

The initial design target is a **single Rust package with internally modular code** (a modular monolith). Do not split the project into multiple crates unless the project owner explicitly requests it or a concrete technical reason is presented first.

Repository path currently used by the owner: `D:\leafstudiosDot\misete`.

## 2. Non-negotiable agent workflow

For every task:

1. Read this `AGENTS.md` before inspecting or editing code.
2. Inspect the relevant source files and `Cargo.toml`. Do not assume a suggested implementation from a previous conversation has already been applied.
3. Keep changes focused on the requested task. Do not silently broaden scope or rewrite unrelated modules.
4. Preserve existing public APIs unless the task explicitly asks for a breaking change. Explain necessary API changes.
5. Add or update tests for logic that can be tested without opening a real window or requiring a GPU.
6. Run the applicable checks: `cargo fmt --check`, `cargo check`, and `cargo test`. Run the relevant example when practical. If a check cannot be run, state exactly why.
7. Update this `AGENTS.md` before finishing whenever project status, architecture, dependencies, design decisions, commands, or next steps change. Update `MILESTONES.md` when milestone status or acceptance criteria change.
8. In the final report, summarize changed files, checks run and their outcomes, known limitations, and the updated milestone/status. Never report an implementation as complete merely because code was written; verify it.

**Prompt-generation requirement:** Whenever a coding-agent prompt is prepared for the owner, it must instruct the coding agent to read `AGENTS.md` first and update `AGENTS.md` before completing the task. Include `MILESTONES.md` in that instruction when the task affects roadmap progress.

## 3. Rust and code-quality rules

- Follow the Rust edition declared in `Cargo.toml` (the project was initialized with edition `2024`).
- Preserve `#![forbid(unsafe_code)]` in `src/lib.rs`. Do not introduce `unsafe` code or weaken this restriction without explicit approval and a documented technical justification.
- Prefer clear, idiomatic, well-typed Rust over clever abstractions.
- Keep platform-specific code behind platform/windowing modules. Keep reusable geometry, component, layout, animation, and state logic platform-independent.
- Avoid adding dependencies for functionality that can reasonably remain small and self-contained. However, use established libraries for substantial platform, GPU, text, or vector-rendering responsibilities rather than building those subsystems prematurely from scratch.
- Before adding a dependency, inspect the existing dependency tree and `Cargo.toml`; do not add a duplicate or upgrade unrelated packages.
- Keep examples small and runnable. A public API example should demonstrate how an application developer uses Misete, not expose unnecessary backend details.
- Use `cargo fmt` on modified Rust code. Do not use broad automated rewrites without reviewing the resulting diff.

## 4. Current architecture and boundaries

The project is intended to remain one crate with modules under `src/`:

- `core/`: fundamental UI elements, component tree, IDs, and shared geometry.
- `layout/`: layout constraints, alignment, measurement, and placement.
- `animation/`: easing, tweens, springs, and transitions.
- `input/`: normalized pointer, keyboard, and touch input.
- `renderer/`: drawing primitives and GPU-facing rendering abstractions.
- `window/`: window configuration, viewport dimensions, scaling transforms, and native/browser window integration.
- `platform/`: platform-specific integration for desktop, web, Android, and iOS.
- `text/` may be added when text shaping and font rendering become an active milestone.

Do not make the platform backend a dependency of the platform-independent core. For example, `core` should not need to import `winit` types.

### Window and canvas concepts

Keep these concepts separate:

- **`WindowConfig`**: native operating-system window hints such as title, initial dimensions, minimum dimensions, and whether the window is resizable.
- **`CanvasConfig`**: logical drawing dimensions and the canvas scaling policy. The default logical design size is **1280 × 720**.
- **`Viewport`**: the available display area in logical display units (for example, desktop logical pixels or browser CSS pixels), plus the device-pixel ratio (DPR).
- **`ViewportTransform`**: the conversion between logical canvas coordinates and viewport coordinates, including scale and offset.

Current desired defaults from the owner:

- Initial native window: **1280 × 800**.
- Minimum native window: **1024 × 760**.
- Logical canvas: **1280 × 720** (16:9).
- Default scaling: **Contain**, preserving the logical canvas aspect ratio and allowing letterboxing.
- The requested minimum size is 1024 × 760. It is close to, but not exactly, 4:3; do not silently change it to 1024 × 768.

Scaling policies have distinct behavior:

- `Contain`: uniform scale that keeps the entire logical canvas visible; may leave unused space.
- `Cover`: uniform scale that fills the viewport; may crop logical canvas edges.
- `Stretch`: independent horizontal and vertical scaling; may distort the interface and should not be the default.
- `Fixed`: preserve 1:1 logical-to-viewport scale and center the canvas; excess content may extend beyond the viewport. Confirm clipping behavior when the renderer is implemented.

Do not mix **responsive layout** with canvas scaling. Responsive layout belongs to the layout system; scaling only maps logical canvas coordinates to a viewport.

For high-DPI displays, keep viewport/CSS logical dimensions distinct from physical framebuffer dimensions. Convert pointer coordinates and framebuffer dimensions consistently; avoid applying DPR twice.

### WebAssembly boundary

In a browser, the page/CSS owner controls the canvas container dimensions. Misete should observe the container/canvas size, receive DPR and input events, and update the viewport transform. A browser application generally cannot force the user's browser window to obey a native minimum-size constraint; adapt to the available canvas instead. Do not treat native `WindowConfig` minimum dimensions as enforceable browser-window behavior.

### SVG and raster assets

SVG assets should remain vector-sharp only when Misete has an SVG parsing and vector rendering/tessellation path. Do not claim that a GPU backend automatically renders SVG. Raster images such as PNG, JPEG, and WebP may soften when enlarged.

## 5. Dependency and implementation policy

- `winit` is the selected direction for native window lifecycle and event handling. Before implementing it, verify whether it is already present in `Cargo.toml`; do not add it twice or change its version without reason.
- `wgpu` is the planned GPU rendering direction. It has not been verified as integrated at this checkpoint.
- Do not introduce a renderer dependency merely to create a blank native window.
- Keep native window creation in `window/native.rs` (or a clearly equivalent module) rather than in `core`.
- Keep GPU surface creation and rendering in `renderer/`, with a narrow integration boundary to the native window.
- The first renderer milestone should only create a surface/device and reliably clear/present a background. Do not combine that milestone with a full widget renderer.

## 6. Verified project checkpoint

This section records what has actually been reported as working. Re-check the repository before relying on it.

- The project was created as a Rust library with package name `misete` and edition `2024`.
- The library root uses `#![forbid(unsafe_code)]`.
- Geometry types (`Vec2`, `Size`, `Rect`, and `Color`) and easing functions have been added.
- The component tree and component-related modules have been developed in the initial foundation stage.
- Window configuration, viewport, and scaling modules were added.
- The owner reported that `cargo check` succeeded and `cargo run --example window_config` executed successfully. Its reported sample output for a 1024 × 760 viewport using a 1280 × 720 logical canvas and `Contain` was scale `0.8 × 0.8` with vertical offset `92`.
- The native `winit` integration was proposed in a prior step, but its actual addition and successful execution have **not yet been confirmed**. Treat native-window creation as pending until the owner or agent verifies it in the working tree.

Do not overwrite this checkpoint with guesses. After verifying the repository, update it to reflect the actual files, dependencies, build results, and milestone state.

## 7. Scope and safety for coding agents

- Work only in the Misete repository unless explicitly directed otherwise.
- Do not modify unrelated projects, user-level configuration, global Rust installations, or system settings.
- Do not delete files or reset user changes to make checks pass.
- Do not commit, push, publish, or release unless explicitly requested.
- Do not add telemetry, network access, analytics, or remote services without explicit approval.
- Do not claim cross-platform support based solely on compilation for Windows. Track which targets have actually been built and tested.
