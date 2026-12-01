# Misete

**Misete** is an experimental GUI and animation framework written in Rust. It is being designed for custom-rendered, expressive user interfaces across desktop and web, with mobile platforms planned for a later stage.

The goal is to make it possible to build interfaces with fluid motion and responsive interactions such as spring-based transitions, animated buttons, and celebratory effects while sharing as much application logic as possible across platforms.

> **Project status:** Early development. The core geometry, initial component-tree foundation, easing functions, and basic window/canvas scaling calculations have been developed. Native window creation, GPU rendering, and cross-platform runtime support must not be considered complete until implemented and tested on their target platforms.

## Goals

- Provide a Rust API for building custom-rendered user interfaces.
- Support expressive animation primitives, including easing, tweens, springs, and transitions.
- Keep the UI core independent of operating-system and rendering-backend types.
- Share application, layout, input, and animation logic across desktop and web where practical.
- Keep the project as one Rust package with internally modular code during its early development.

## Intended platforms

| Platform | Direction | Status |
|---|---|---|
| Windows | Native desktop window and GPU rendering | In development |
| Linux | Native desktop window and GPU rendering | Planned; not verified |
| macOS | Native desktop window and GPU rendering | Planned; not verified |
| WebAssembly | Browser-managed canvas and CSS-sized container | Planned |
| Android | Native mobile integration | Planned |
| iOS | Native mobile integration | Planned |

Platform support is not implied by the architecture or by compiling on a single operating system. A platform should only be described as supported after its build and runtime behavior have been verified.

## Design targets

Misete separates the operating-system window size from the logical canvas size. This allows an application to use a consistent design coordinate space while the actual viewport changes.

| Setting | Default target |
|---|---:|
| Initial native window | 1280 × 800 |
| Minimum native window | 1024 × 760 |
| Logical canvas | 1280 × 720 |
| Default canvas scaling | `Contain` |
| Default device-pixel ratio | 1.0 |

The minimum size of 1024 × 760 is intentional. It is close to, but not exactly, a 4:3 aspect ratio; it should not be silently changed to 1024 × 768.

### Canvas scaling modes

The canvas scaling policy maps the logical canvas to the available viewport:

- **`Contain`** - uniformly scales the canvas to keep all of it visible. Unused space may appear around the canvas.
- **`Cover`** - uniformly scales the canvas to fill the viewport. Parts of the logical canvas may be cropped.
- **`Stretch`** - scales width and height independently to fill the viewport. This can distort proportions.
- **`Fixed`** - keeps a 1:1 logical-to-viewport scale and centers the canvas. Clipping behavior will be finalized with the renderer.

Responsive layout is a separate concern. It belongs to the layout system rather than the canvas-scaling policy.

For high-DPI displays, viewport dimensions and physical framebuffer dimensions must remain distinct. Device-pixel ratio should be applied exactly once when converting between those coordinate spaces.

## Architecture

Misete is intended to remain a single Rust crate with internal modules. The architecture is expected to evolve as implementation progresses.

| Module | Responsibility |
|---|---|
| `core/` | UI elements, component tree, identifiers, shared geometry, and state |
| `layout/` | Constraints, measurement, alignment, and placement |
| `animation/` | Easing, tweens, springs, and transitions |
| `input/` | Normalized pointer, keyboard, and touch input |
| `renderer/` | Drawing primitives and GPU-facing rendering abstractions |
| `window/` | Window configuration, viewport dimensions, scaling transforms, and window integration |
| `platform/` | Platform-specific integration for desktop, web, Android, and iOS |

A text subsystem may be introduced when font shaping and text rendering become an active development milestone.

### Window and canvas boundary

The window and canvas have different responsibilities:

- `WindowConfig` describes native window settings, such as title, initial size, minimum size, and resizability.
- `CanvasConfig` describes the logical drawing size and scaling policy.
- `Viewport` describes the available display area and device-pixel ratio.
- `ViewportTransform` maps points between logical canvas coordinates and viewport coordinates.

In a browser, the host page and CSS control the canvas container size. Misete should observe the available size and device-pixel ratio rather than trying to impose native operating-system minimum-window constraints on the browser.

## Getting started

### Requirements

- A Rust toolchain with Cargo.
- A checkout of this repository.

The package uses Rust edition 2024. Misete is an early-stage project and is not currently documented as a published crates.io dependency; build it from its source repository.

### Build and test

From the repository root, run:

```bash
cargo fmt --check
cargo check
cargo test
```

### Run the window configuration example

The basic configuration example exercises the canvas and viewport calculations:

```bash
cargo run --example window_config
```

The example should print the configured window and canvas settings, calculated scale, and viewport offset. For a 1024 × 760 viewport with a 1280 × 720 logical canvas using `Contain`, the expected scale is 0.8 × 0.8 and the vertical offset is 92 logical display units.

A native-window example using `winit` is part of the next implementation work. Do not assume `cargo run --example native_window` is available until the integration has been added and verified in the repository.

## Development roadmap

Development is organized into incremental milestones:

1. Project and core foundations.
2. Window configuration and native window lifecycle.
3. First GPU renderer.
4. Drawing primitives and canvas transforms.
5. Layout system.
6. Input and hit testing.
7. Animation runtime.
8. Text and asset rendering.
9. WebAssembly and browser canvas.
10. Android and iOS platform support.
11. API stability, documentation, and release readiness.

See **[MILESTONES.md](MILESTONES.md)** for scope and acceptance criteria. Milestone status should only be advanced after the relevant implementation and checks have been verified.

## Contributing and AI coding agents

Before changing the project, read **[AGENTS.md](AGENTS.md)**. It contains the project-specific architecture, coding standards, workflow, and verification requirements.

For every coding task, keep `AGENTS.md` accurate. Update it before completing the task whenever architecture, dependencies, design decisions, verified commands, current status, or next steps change. Update `MILESTONES.md` when roadmap progress or acceptance criteria change. Coding-agent prompts for this repository must explicitly require reading `AGENTS.md` first and maintaining it as part of the task.

Keep changes focused, preserve the platform-independent core, and add tests for logic that can be verified without a native window or GPU. Do not claim a platform or feature is supported until it has been built and tested on that target.

## License

Misete is dual-licensed under your choice of either:

- MIT License ([LICENSE-MIT](LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

Unless you explicitly state otherwise, contributions submitted
for inclusion in Misete are provided under the same dual-license
terms.

See the respective license files for details.
