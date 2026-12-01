# Misete — Development Milestones

This roadmap tracks the intended incremental development of Misete, a cross-platform Rust GUI and animation framework. The status labels are deliberately conservative: a milestone is complete only when its acceptance criteria have been implemented and verified.

**Current checkpoint:** Core geometry/component foundations and the basic window/canvas configuration and scaling calculations have been reported working. Native window creation with `winit` is the next milestone and is not yet confirmed as complete.

## Milestone 0 — Project and core foundations

**Status: Reported complete; verify against the current working tree.**

Scope:
- Establish the Rust library crate and module structure.
- Add foundational geometry types (`Vec2`, `Size`, `Rect`, `Color`).
- Add the initial component model, element IDs, and component tree.
- Add initial easing functions.
- Preserve `#![forbid(unsafe_code)]`.

Acceptance criteria:
- `cargo fmt --check` passes.
- `cargo check` passes.
- `cargo test` passes.
- Core geometry and tree logic have unit tests.

## Milestone 1 — Window configuration and native window lifecycle

**Status: Partially implemented; native integration pending verification.**

Scope:
- Keep native window configuration separate from logical canvas configuration.
- Default initial native window: 1280 × 800.
- Default minimum native window: 1024 × 760.
- Default logical canvas: 1280 × 720.
- Support `Contain`, `Cover`, `Stretch`, and `Fixed` canvas scaling.
- Track viewport dimensions and device-pixel ratio without confusing logical dimensions with physical framebuffer dimensions.
- Integrate `winit` for native window creation and lifecycle events.
- Recalculate `ViewportTransform` on resize and display-scale changes.

Acceptance criteria:
- `cargo run --example window_config` prints the expected transform information.
- `cargo run --example native_window` opens an actual desktop window.
- The native window uses the configured title, initial size, minimum size, and resizable setting.
- Resizing the window updates viewport dimensions and the canvas transform.
- Closing the window exits cleanly.
- `cargo fmt --check`, `cargo check`, and `cargo test` pass.

## Milestone 2 — First GPU renderer

**Status: Planned.**

Scope:
- Integrate `wgpu` with the native window surface.
- Select an adapter and create the device and queue.
- Configure and resize the render surface safely.
- Clear the window to a configurable background color and present frames.
- Handle surface resize/lost/outdated conditions and shutdown cleanly.

Acceptance criteria:
- `cargo run --example renderer_clear` opens a window and reliably displays the configured clear color.
- Resizing does not leave a stale or invalid surface configuration.
- The renderer uses the shared viewport/canvas model and does not duplicate coordinate-scaling logic.
- Logic that can be tested without a GPU has unit tests; hardware-dependent requirements are documented.

## Milestone 3 — Drawing primitives and canvas transforms

**Status: Planned.**

Scope:
- Define renderer-independent draw commands or primitives.
- Render rectangles, rounded rectangles, borders, and basic fills.
- Apply `ViewportTransform` consistently.
- Establish clipping and layer ordering.
- Keep logical coordinates independent of physical framebuffer resolution.

Acceptance criteria:
- A runnable example draws multiple shapes at known logical coordinates.
- Shapes scale and letterbox consistently when the window is resized.
- High-DPI displays do not cause double scaling or blurry geometry due to incorrect dimensions.

## Milestone 4 — Layout system

**Status: Planned.**

Scope:
- Add layout constraints, measurement, alignment, spacing, and placement.
- Support containers and common layout patterns.
- Separate responsive layout decisions from canvas scaling.
- Define how minimum/maximum constraints and overflow are handled.

Acceptance criteria:
- Layout calculations have unit tests independent of the renderer.
- Example layouts behave predictably at the default logical size and at alternate viewport sizes.
- The layout API does not depend on `winit` or `wgpu` types.

## Milestone 5 — Input and hit testing

**Status: Planned.**

Scope:
- Normalize mouse/pointer, keyboard, and touch events.
- Convert viewport pointer coordinates back into logical canvas coordinates using the inverse viewport transform.
- Add hit testing against component geometry.
- Define focus, pressed, released, hover, and cancellation behavior.

Acceptance criteria:
- Pointer hit testing works at multiple window sizes and scale factors.
- Letterbox areas outside the logical canvas do not trigger logical UI elements.
- Input normalization is testable without a native window.

## Milestone 6 — Animation runtime

**Status: Planned; initial easing functions already exist.**

Scope:
- Add time-based tweens and reusable easing curves.
- Add spring motion with configurable physical parameters.
- Add transition primitives for position, size, opacity, scale, and color where supported.
- Integrate animation ticking with the application/render loop.
- Avoid requiring continuous redraws when no animation or visual update is pending, where the platform permits it.

Acceptance criteria:
- Animation math has deterministic unit tests using supplied time/delta values.
- Examples demonstrate button press feedback, spring movement, and a simple transition.
- Animation behavior is independent of monitor refresh rate as far as practical.

## Milestone 7 — Text and asset rendering

**Status: Planned.**

Scope:
- Select and integrate font loading and text shaping/rasterization.
- Support common raster image formats through an explicit asset pipeline.
- Design SVG parsing and vector tessellation/rendering rather than treating SVG as an ordinary raster image.
- Define asset scaling, caching, and lifecycle behavior.

Acceptance criteria:
- Text renders with documented font fallback behavior.
- Raster assets render at expected dimensions.
- SVG assets remain vector-sharp at different display scales when using the SVG path.
- Asset loading errors are reported without crashing the application.

## Milestone 8 — WebAssembly and browser canvas

**Status: Planned.**

Scope:
- Add a browser/WASM entry point and canvas integration.
- Let the host page/CSS control the canvas container dimensions.
- Observe canvas/container resize and browser device-pixel ratio changes.
- Normalize browser pointer, keyboard, and touch events.
- Reuse core components, layout, animation, and rendering logic where practical.

Acceptance criteria:
- A documented web example builds for the chosen WASM target and runs in a browser.
- Resizing the CSS container updates the viewport transform and framebuffer dimensions.
- Native minimum-window constraints are not incorrectly presented as browser-enforceable constraints.

## Milestone 9 — Android and iOS platform support

**Status: Planned; begin after core renderer/input boundaries are stable.**

Scope:
- Add mobile lifecycle and surface integration.
- Support touch and device-pixel-ratio behavior.
- Handle pause/resume, orientation, and surface recreation.
- Reuse platform-independent core, layout, animation, and rendering logic.

Acceptance criteria:
- At least one documented example builds and runs on each supported mobile target before that target is marked supported.
- Lifecycle interruptions and surface recreation are handled and tested on devices or suitable emulators.

## Milestone 10 — API stability, documentation, and release readiness

**Status: Planned.**

Scope:
- Review the public API and crate-level exports.
- Document supported targets, limitations, examples, and setup instructions.
- Add integration tests and performance profiling for representative UI workloads.
- Establish compatibility and versioning policy.

Acceptance criteria:
- New users can build and run the examples from documented instructions.
- Supported-platform claims are backed by actual build/run verification.
- CI runs formatting, checks, tests, and supported target builds.
- Known limitations and platform gaps are documented.

---

## How to maintain this roadmap

- Update milestone status only after checking the actual source tree and running the relevant verification steps.
- Use `Not started`, `In progress`, `Partially implemented`, `Blocked`, or `Complete` consistently.
- A milestone can be split into smaller tasks, but do not mark it complete while acceptance criteria remain unmet.
- When a coding task changes roadmap scope or status, update both this file and `AGENTS.md` in the same task.
- Keep the next actionable milestone obvious at the top of the file and in `AGENTS.md`.
