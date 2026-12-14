# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- waycapture-kwin: `zbus` 6. Its blocking API is gone: calls run to completion on the calling
  thread with zbus's own runtime (`zbus::block_on`); `KWin::with_connection` and the
  harness's `connect_bus` take and give an async `zbus::Connection`.
- Dependency requirements name only the major version (`rustix = "1"`, `tempfile = "3"`).
- **Breaking**: the API names no consumer. waycapture-wayland's `WayshotConnection`,
  `WayshotTarget` and `WayshotFrame` are `CaptureConnection`, `CaptureTarget` and
  `CaptureFrame`; the test harness's `Sway::wayshot` is `Sway::capture`. Live tests run
  when `WAYCAPTURE_LIVE_TESTS=1` (was `WAYSHOT_LIVE_TESTS` or `WAYSIP_LIVE_TESTS`) and
  KWin's when `WAYCAPTURE_KWIN_TESTS=1` (was `WAYSHOT_KWIN_TESTS`).

## [0.1.1] - 2026-12-13

### Fixed

- waycapture-wayland: `capture_output_buffer_dmabuf` takes the transform the capture frame
  reports, as the shm capture does, not the output's: a frozen rotated output showed
  turned. `DMAFrameGuard` gains `transform`.

## [0.1.0] - 2026-12-13

### Added

- waycapture-wayland: `WayshotConnection::dmabuf_render_node`, the render node of the GPU
  the connection's dmabufs are on (the compositor's, or the one given).
- wayfreeze-wayland: `freeze_images` freezes outputs on images the CPU has, uploaded into
  shared memory (waycapture-wayland's `shm::Image`).
- waycapture-wayland: `list_outputs` lists the outputs and their place in the layout
  without the capture protocols, for KDE, where capture goes through ScreenShot2.
- waycapture-kwin: screenshots on KDE through KWin's ScreenShot2 over D-Bus (screens, areas,
  windows, the workspace), read raw from a pipe; with `testing`, a private headless KWin.

- New crate `wayfreeze-wayland` (BSD-2-Clause AND MIT): `freeze` shows each output's
  `CapturedBuffer` (dmabuf or shm) as it is on a layer-shell overlay, sized by
  `wp_viewporter`; dropping the `Freeze` or `unfreeze` takes them away.
  waycapture-wayland's `output::core_transform_to_wl` is public for it.

- waycapture-wayland: `capture_output_buffer_shm` / `capture_output_buffer_dmabuf` capture an
  output into an unread `CapturedBuffer` (`wl_buffer`, transform), and
  `use_compositor_dmabuf` takes the GPU the compositor names for dmabuf captures.
- waycapture-wayland: `allocate_dmabuf_buffer` allocates a `DmabufBuffer` (GPU memory with
  a `wl_buffer` over all its planes, its fds and layout) to capture into again and again.

- waycapture-core: `Frame` (a captured buffer in the compositor's format, its transform,
  crop and place in the layout, over any memory) and `Frame::into_pixels`, which reads it
  upright, cropped and packed as `Pixels`.
- waycapture-core `image` feature (`image` without codecs): `Frame::into_image`,
  `Pixels::into_image`, `compose::scale_up` and `compose::compose`, which turns frames into
  one image of a region, scaling lower-scale outputs up and leaving gaps transparent.
- waycapture-wayland `testing`: `Sway::window` opens a mapped xdg-shell window in the private
  sway, for live tests of the toplevel list and toplevel capture.
- waycapture-wayland `testing`: `Sway::start_gpu` and `sway_gpu_or_skip!` start a private
  sway that renders with `gles2` on the first render node (`testing::render_node`), so live
  tests reach dmabuf capture; without a render node (CI runners) they skip.
- Every crate ships its own `LICENSE` (BSD-2-Clause for `waycapture-*`, GPL-3.0-or-later for
  `wayshot`, MIT for `waysip-*`) and sets its license in its own `Cargo.toml`.

### Changed

- waycapture has its own repository, split from wayshot's monorepo branch
  (`experimental/monorepo`, 598cf66).
- waycapture-wayland's `gbm` is the fork https://github.com/alterization/g (gbm 0.18 on
  `drm` 0.15): one `drm` is built instead of two.
- waycapture-core's `Frame::into_pixels` crops and turns a frame before converting it, so
  only the pixels kept are converted (`wayshot -G` on a small region: about 5x faster to
  read), and leaves the frame's memory as it is. New: `converted_color`.
- waycapture-wayland captures in a shm format already in the image's byte order
  (XBGR/ABGR8888, BGR888) when the compositor offers one, skipping the conversion (about
  1 ms a 1080p output); otherwise the first convertible one, as before.
- waycapture-wayland's test harness runs at most `GPU_SLOTS` (2) GPU-rendered sways at
  once across test processes.

- New crate `waypicker-core` (BSD-2-Clause): the color module leaves waycapture-core as
  `Color` (`hsl`, `format`) and `ColorOutput` (named `plain`, `hex`, `hexalpha`, `rgb`,
  `rgba`, `hsl`), with `parse_point` (`X,Y` or `X,Y WxH`) and the `PixelSource` port.
  waycapture-core no longer has `ColorOutput`, `format_pixel` or `rgb_to_hsl`.
- waycapture-wayland: `WayshotConnection::wl_shm`, the connection's `wl_shm`; capture
  sessions use it instead of binding their own.

- waycapture-wayland makes no images: `screenshot`, `screenshot_all`, `screenshot_outputs`
  and `screenshot_freeze` return a `Shot` (frames, region, scale) and
  `screenshot_single_output` / `screenshot_toplevel` a `waycapture_core::Frame` over
  `FrameMemory`; `waycapture_core::compose` (feature `image`) makes the image.
  `capture_frame_copies` is `capture_frames`; `FrameCopy`, `FrameData`, the `image`
  dependency and the `png`, `jpeg`, `qoi`, `webp` and `avif` features are gone (the
  default features are `capture`, `egl`, `screencast`). wayshot composes the image itself.

- waycapture-core: `Position` is generic (`Position<f64>` for a pointer between pixels;
  `i32` stays the default) and `Size` converts from a tuple. waysip-core uses both instead
  of its own `Position` and `Size`, whose `T` defaulted to `i32` (`Size` now defaults to
  `u32`).
- waycapture-core: `OutputInfo` describes an output as plain values (name, description,
  transform, integer scale, mode size, logical region; `pixel_scale` for the fractional
  ratio). waycapture-wayland's `OutputInfo` is now `Output { wl_output, info }`,
  `ToOutputInfo` is `ToOutput` (`.output()`), and `output::info_from_parts` / `output::info`
  build the description from what the compositor sent.
- waycapture-wayland: screenshots sit behind a new `capture` feature (on through `png`,
  the codec features and `dmabuf`); without features the crate only describes outputs, for
  crates that capture nothing. The `testing` harness reads outputs through
  smithay-client-toolkit (`testing::outputs`); `Sway::wayshot` needs `capture`.
- waysip: outputs are `waycapture-core`'s `OutputInfo` (described by `waycapture-wayland`'s
  `output::info`): `ScreenInfo` and waysip-wayland's `OutputInfo { screen, scale }` are
  gone; logical and mode sizes are `u32`.
- One slurp geometry tokenizer for both families: waycapture-core's `split_slurp_geometry`
  (with `SlurpParts`). wayshot's `-G` still takes whole pixels and no label; waysip's boxes
  still take floats and ignore a label. waysip-core's `BoxInfoError::InvalidBoxCoordsString`
  and `InvalidBoxSizeString` are now `BoxInfoError::Syntax`, so a malformed `waysip -b`
  line reads like `Invalid box: invalid geometry: expected 'x,y', got 'not'`.
- waycapture-wayland (no features needed): `shm::Layout` and `shm::Pool` make shared memory
  for `wl_buffer`s, and `connect` / `globals::missing` reach the compositor; waycapture's
  owned frame pools and waysip-wayland's surface buffers and connection use them. A frame
  whose byte size doesn't fit wl_shm's `i32` is now `Error::BufferTooSmall` up front.
- waysip-wayland `testing` runs on waycapture-wayland's headless sway: its own `Sway` is gone
  (re-exported from `waycapture_wayland::testing`), `testing::start` adds the `grim` check,
  and `screenshot`, `wait_for_change` and `input` come from the `SwayExt` trait. The shared
  harness requires sway when `WAYSHOT_LIVE_TESTS=1` or `WAYSIP_LIVE_TESTS=1`
  (`testing::live_tests_required`).
- waycapture-core and waycapture-wayland are `BSD-2-Clause AND MIT`, shipping both texts in
  their `LICENSE`, now that they hold waysip's shared geometry and Wayland code.
- waycapture-wayland: outputs come from smithay-client-toolkit's `OutputState` on one
  long-lived registry queue, so `refresh_outputs` sees outputs plugged in or unplugged since
  the connection opened. Without `zxdg_output_manager_v1` v3 the connection now fails with
  `Error::ProtocolNotFound` instead of `Error::Bind`.
- waycapture-wayland: the shared memory it captures into is a smithay-client-toolkit
  `RawPool` (memfd, pool and mapping) instead of its own `shm_open` code. Breaking:
  `FrameGuard::shm_pool` is a method, no longer a field. Captures into a caller's fd are
  unchanged.
- waycapture-wayland: dmabuf capture buffers are made through smithay-client-toolkit's
  `DmabufState` (linux-dmabuf v3 to v5, bound with the connection). Without linux-dmabuf,
  `from_connection_with_dmabuf` and `try_init_dmabuf` fail with `Error::ProtocolNotFound`
  naming `zwp_linux_dmabuf_v1` instead of `Error::Bind`.
- Every crate moved into `crates/`.
- `wayshot-core` is renamed `waycapture-core` (`use waycapture_core::…`).
- `libwayshot` is renamed `waycapture-wayland` (`use waycapture_wayland::…`).
- The crate rules moved from `docs/CRATES.md` to `crates/README.md`.
- `deploy_libwayshot.yml` is `deploy_waycapture.yml`, run by `v*-waycapture` tags.
- `crates/README.md` is the crate spec for every family (`waycapture`, `wayshot`, `waypicker`,
  `waycast`, `wayfreeze`, `waysip`); `crates/EXCEPTIONS.toml` lists where the code doesn't
  follow it yet, and the `crates` gate accepts exactly those.

### Removed

- The READMEs' badges (wayshot's and waycapture-wayland's) and the README's portal integration, installation, support and
  thanks sections.
- CONTRIBUTING.md, CODE_OF_CONDUCT.md and `.envrc` (direnv for a Nix flake that is gone),
  left from the old repository.
- The Makefile: build with cargo; the README shows how to install the `.desktop` files that
  `kwin` builds need.
- waycapture-wayland's screencast and EGL: the `screencast` and `egl` features
  (`WayshotScreenCast`, `create_screencast_with_*`, `capture_target_frame_eglimage*`,
  `bind_target_frame_to_gl_texture`, `EGLImageGuard`, the EGL errors) and its `gl` and
  `r-egl-wayland` dependencies. Streams are `waycast-wayland`'s, GPU read-back
  `waycast-egl`'s. Its default features are now `capture` alone (`dmabuf` is opt-in).

- `waysip --freeze` and waysip's `freeze` feature, with its crates.io `libwayshot` 0.10 and
  `image` dependencies: freeze with `wayfreeze -- waysip` instead.

- waycapture-wayland's freeze: `screenshot_freeze`, `RegionCapturer::Freeze`,
  `FreezeCallback`, `Error::FreezeCallbackError` and its layer-shell, `wl_compositor` and
  viewporter bindings, with the `wayland-protocols-wlr` dependency. Freezing is
  `wayfreeze`'s (`wayfreeze-wayland` shows the captures).

### Fixed

- CI failed in every build job since waycast's PipeWire stream (5858f14 and later): the
  images lacked `libpipewire` (`libpipewire-0.3.pc`) and `clang` (bindgen). Every workflow
  that builds installs both; `deploy_waycapture.yml` also `libjxl`, now the default.
- waycapture-wayland's docs built without `capture` had a broken link (`cargo doc` with
  `-D warnings` failed).
- waycapture-kwin's test KWin forwards `LLVM_PROFILE_FILE`, so `scripts/coverage.sh` counts
  the programs run on it.
- On a compositor without ext-image-copy-capture (KDE, GNOME), every binary said "bind
  error: the requested global was not found in the registry": it now names the protocol
  (`Cannot find required wayland protocol: ext_image_copy_capture_manager_v1`).
- A region or point on no output was "no outputs supplied" (and wayshot logged an ERROR
  line first): waycapture-wayland's `Error::RegionOnNoOutput` names the region, waypicker
  says "no output has the point (X, Y)".
- waycapture-kwin's test KWin takes the slots sway's test harness takes, so the live tests
  never run twice as many compositors as there are slots.
- waycapture-wayland: dmabuf capture and screencasts always allocated a linear GBM buffer and
  failed with `EINVAL` on GPUs that offer no linear layout (NVIDIA). Buffers are now allocated
  with the modifiers the compositor advertises, linear only when it names none. Breaking:
  `DMAFrameFormat` has a `modifiers` field and is no longer `Copy`.
- waycapture-wayland: `refresh_toplevels` kept only the windows announced during that call,
  so after connecting (or any earlier refresh) it returned an empty list. Toplevels now come
  from smithay-client-toolkit's `ForeignToplevelList` on the registry queue: windows stay
  listed until closed, and windows closed since are dropped.
- waycapture-wayland: `create_screencast_with_shm` bound a new `wl_shm` global on every call
  and never released it; it uses the connection's.

## [1.9.0] - 2026-12-09

### Removed

- Dropped obsolete `zwlr-screencopy-v1` protocol support in `libwayshot`; `ext-image-copy-capture-v1` is now required.

### Changed

- Never run deploy workflows on `experimental/*` branches.

## [1.8.0] - 2026-12-08

### Added

- `--no-config` CLI flag to ignore the default configuration file and use built-in defaults.
- `libwayshot` `testing` feature providing a private headless `sway` harness so live
  integration tests run in parallel without touching `WAYLAND_DISPLAY`.

### Changed

- Unified all workspace crates (`wayshot-core`, `libwayshot`, `wayshot`) under version `1.8.0`.
- Refactored `libwayshot` and `wayshot` into layered directory modules with workspace lints
  (`missing_docs`, `unsafe_code = "deny"`), port-based application orchestration, and
  structured `thiserror` error types (removing `eyre`).
- Default PNG compression level is `3` (matching the November audit speedup) and opaque RGBA
  captures drop the unused alpha channel before PNG encoding.
- Invalid CLI usage, invalid `--geometry-string`, invalid `--file-name-format`, and missing or
  invalid config files now exit with status `2` (runtime/Wayland errors exit `1`; `BrokenPipe`
  exits `0`).
- `config.toml` rejects unknown keys/tables and invalid option values (`#[serde(deny_unknown_fields)]`).
- Moved the example config to `examples/config.toml` and verified it matches built-in defaults.

### Fixed

- `libwayshot` now destroys `wp_viewport` and `wl_surface` proxies created during
  `screenshot_freeze` (including on mid-setup errors), destroys `zwp_linux_buffer_params_v1` in
  `create_screencast_with_dmabuf`, destroys capture frames on unsupported-format / `set_len` /
  GBM errors, and reports `FramecopyFailed` when an `ext-image-copy-capture` session stops
  before advertising formats.

### Removed

- Removed the `waymirror-egl` demo crate and the `libwayshot` `waymirror` example (along
  with its `gl_loader` / `CECILL-2.1` dependency).
- Removed the in-repo Nix flake (`flake.nix`, `flake.lock`), `nix/` packaging/module files,
  and `.github/workflows/nix.yml`.

## [0.10.0-libwayshot] - 2026-11-07

### libwayshot 0.10.0

#### Added

- `SingleOutputInfo` for capturing a single `wl_output` with only the output handle and its transform by [@Decodetalkers](https://github.com/Decodetalkers) in [#448](https://github.com/waycrate/wayshot/pull/448)

#### Fixed

- Instead of using put_pixel api of image, which will panic if the position out of bounds, we use get_pixel_mut_checked when generating the final image. This will return an Error instead of panicking the whole tas, by [@Decodetalkers](https://github.com/Decodetalkers) in [#459](https://github.com/waycrate/wayshot/pull/459)
- prefer the transform reported by ext-image-copy, and fall back to the `wl_output` transform only for wlr-screencopy by [@Decodetalkers](https://github.com/Decodetalkers) in [#425](https://github.com/waycrate/wayshot/pull/425)
- wrong size and overlay transform for rotated outputs on Hyprland by [@Gigas002](https://github.com/Gigas002) in [#457](https://github.com/waycrate/wayshot/pull/457)
- use packed stride for BGR888 capture by [@otakutyrant](https://github.com/otakutyrant) in [#446](https://github.com/waycrate/wayshot/pull/446)
- clippy warnings with Rust 1.98 by [@Gigas002](https://github.com/Gigas002) in [#438](https://github.com/waycrate/wayshot/pull/438)

[0.10.0-libwayshot]: https://github.com/waycrate/wayshot/compare/v1.6.0...v0.10.0-libwayshot

## [1.6.0] - 2026-08-04

### libwayshot 0.9.0

#### Fixed

- typo in toplevel list by [@Diax170](https://github.com/Diax170) in [#385](https://github.com/waycrate/wayshot/pull/385)
- guards & build with --no-default-features --all-targets flags by [@id3v1669](https://github.com/id3v1669) in [#396](https://github.com/waycrate/wayshot/pull/396)

#### Changed

- Allow to use wl_output to invoke screenshot_single_output
- Allow to use ExtForeignToplevelHandle to invoke screenshot_toplevel
- Add new api try_clone
- better rotation logic by [@Decodetalkers](https://github.com/Decodetalkers) in [#411](https://github.com/waycrate/wayshot/pull/411)
- name style tidy up, remove wrong use of unwrap by [@Decodetalkers](https://github.com/Decodetalkers) in [#412](https://github.com/waycrate/wayshot/pull/412)

#### Breaking Changed

- separate dmabuf-related features by [@Gigas002](https://github.com/Gigas002)
- remove print_displays_info
- remove Toplevel from enum Region

## [1.5.0] - 2026-05-26

### libwayshot 0.8.0

#### Added

- optional **image** formats behind explicit Cargo features (JPEG, WebP, AVIF, …), with **PNG** still in defaults ([#324](https://github.com/waycrate/wayshot/pull/324), [@Gigas002](https://github.com/Gigas002)).
- optional **`egl`** feature and EGL path decoupled from a minimal default build ([#320](https://github.com/waycrate/wayshot/pull/320), [@Gigas002](https://github.com/Gigas002)).

#### Changed

- initialize **DRM** only when the capture path needs it ([#326](https://github.com/waycrate/wayshot/pull/326), [@Decodetalkers](https://github.com/Decodetalkers)).

#### Fixed

- wait for frame completion after **`FrameState::Finished`** to avoid corrupted frames ([#328](https://github.com/waycrate/wayshot/pull/328), [@HiFiveJazz](https://github.com/HiFiveJazz)).
- simpler resize / filter path for the region selector ([#329](https://github.com/waycrate/wayshot/pull/329), [@Gigas002](https://github.com/Gigas002)).
- incorrect color channel assignment in **ext-image-copy** format handling ([`bd0af7d`](https://github.com/waycrate/wayshot/commit/bd0af7d7c89cea083a051adcb1dbf1dacfe46e3c), [@Gigas002](https://github.com/Gigas002)).

#### Breaking Changes

- image encodings other than **PNG** require explicit Cargo features ([#324](https://github.com/waycrate/wayshot/pull/324), [@Gigas002](https://github.com/Gigas002)).
    - **Migration:** enable the codecs you need (`jpeg`, `webp`, `avif`, …) in `Cargo.toml` when building or depending on **libwayshot**.

### wayshot

#### Breaking Changes

- **wayshot** and **waymirror-egl** are **GPL-3.0**; **libwayshot** stays **BSD-2-Clause** ([#311](https://github.com/waycrate/wayshot/pull/311), [@Gigas002](https://github.com/Gigas002)).
    - **Migration:** confirm licensing and redistribution obligations for anything you ship or vendor; see `LICENSE-GPL` and `LICENSE-BSD`.

## [1.4.6] - 2026-03-09

### libwayshot 0.7.3

#### Added

- **`size`** and **`position`** fields on **`OutputInfo`** ([`b5c5896`](https://github.com/waycrate/wayshot/commit/b5c58965a42ba3ac2ac918874b079d27553f248b), [@Decodetalkers](https://github.com/Decodetalkers)).

#### Fixed

- **ext-image-copy** frame state can advertise **multiple** SHM formats; handle the full set instead of assuming one ([#307](https://github.com/waycrate/wayshot/pull/307), [@Decodetalkers](https://github.com/Decodetalkers)).
- replace `unwrap()` calls with proper **`Result`** handling ([#294](https://github.com/waycrate/wayshot/pull/294), [@0xsamalt](https://github.com/0xsamalt)).
- avoid cloning the image buffer where a shared view is enough ([#290](https://github.com/waycrate/wayshot/pull/290), [@Nuhiat-Arefin](https://github.com/Nuhiat-Arefin)).

## [1.4.5] - 2026-01-20

### libwayshot 0.7.2

#### Fixed

- `reexport` now exposes **`ExtForeignToplevelHandleV1`** (the handle type), not **`ExtForeignToplevelListV1`** ([`2259223`](https://github.com/waycrate/wayshot/commit/2259223eb224bf6c98f04e05e10b53e4d5cd2f2f), [@Decodetalkers](https://github.com/Decodetalkers)).

[1.4.5]: https://github.com/waycrate/wayshot/compare/1.4.4...v1.4.5

## [1.4.4] - 2026-01-20

### libwayshot 0.7.1

#### Fixed

- correct **re-export** of `ExtForeignToplevelHandle` at the crate root ([`2709211`](https://github.com/waycrate/wayshot/commit/27092119725aea89c9124f79211dc39cefad49cb), [@Decodetalkers](https://github.com/Decodetalkers)).

[1.4.4]: https://github.com/waycrate/wayshot/compare/1.4.3...v1.4.4

## [1.4.3] - 2026-01-20

### libwayshot 0.7.0

#### Added

- **Color capture** (sampling) API ([#258](https://github.com/waycrate/wayshot/pull/258), [@Decodetalkers](https://github.com/Decodetalkers)).

#### Changed

- **Error** types and handling ([#252](https://github.com/waycrate/wayshot/pull/252), [@dhruvDev23](https://github.com/dhruvDev23)).
- **libdrm**-oriented buffer logic where applicable ([#270](https://github.com/waycrate/wayshot/pull/270), [@Decodetalkers](https://github.com/Decodetalkers)).
- Rotation: do not swap width/height when the image buffer is already correctly oriented ([#256](https://github.com/waycrate/wayshot/pull/256), [@AndreasBackx](https://github.com/AndreasBackx)).

#### Fixed

- Avoid panic when **ext-foreign-toplevel-list** is unavailable; degrade gracefully ([#266](https://github.com/waycrate/wayshot/pull/266), [@Decodetalkers](https://github.com/Decodetalkers)).
- EGL capture: roundtrip errors, **FD leaks**, and incorrect color in some paths ([#270](https://github.com/waycrate/wayshot/pull/270), [@Decodetalkers](https://github.com/Decodetalkers)).

#### Breaking Changes

- Many capture / screenshot entry points now take arguments in a fixed order: **target → options → cursor → optional region** ([#270](https://github.com/waycrate/wayshot/pull/270), [@Decodetalkers](https://github.com/Decodetalkers)).
    - **Migration:** update call sites to the new parameter order; consult current `libwayshot` method signatures.
- **`WayshotTarget`** / foreign toplevel handles must be chosen from targets libwayshot already knows about (not an arbitrary foreign id alone) ([#270](https://github.com/waycrate/wayshot/pull/270), [@Decodetalkers](https://github.com/Decodetalkers)).
    - **Migration:** enumerate toplevels via libwayshot, then select the matching target.
- **`try_init_buf`** no longer returns the initialized buffer from the same return channel; use `()` / `Error` only ([#270](https://github.com/waycrate/wayshot/pull/270), [@Decodetalkers](https://github.com/Decodetalkers)).
    - **Migration:** follow the updated init + capture flow in the docs / examples.

## [1.4.2] - 2025-12-18

### libwayshot 0.6.0

#### Added

- **ext-image-copy** path enabled for capture ([#245](https://github.com/waycrate/wayshot/pull/245), [@xonx4l](https://github.com/xonx4l)).

#### Changed

- return **GBM** errors instead of panicking ([#247](https://github.com/waycrate/wayshot/pull/247), [@dhruvDev23](https://github.com/dhruvDev23); first contribution).

#### Fixed

- region and screenshot capture had **incorrect dimensions** under **ext-image-copy** (also fixes cross-output area selection in the CLI) ([`e9ba46b`](https://github.com/waycrate/wayshot/commit/e9ba46be0fca25bf784e34bb9c2321b75ae6b55d), [@Decodetalkers](https://github.com/Decodetalkers)).

[1.4.2]: https://github.com/waycrate/wayshot/compare/1.4.1...v1.4.2

## [1.4.1] - 2025-12-15

### libwayshot 0.5.0

#### Fixed

- output capture sometimes missed the negotiated frame format ([`c4dc48e`](https://github.com/waycrate/wayshot/commit/c4dc48e2de9592de1dee3fe8f7eee36673dd73c7), [@Decodetalkers](https://github.com/Decodetalkers)).

#### Breaking Changes

- `Size` is now generic (`Size<T = u32>`) ([`279896a`](https://github.com/waycrate/wayshot/commit/279896a060adaa385a8c6b59a38864468c2a18d8), [@Decodetalkers](https://github.com/Decodetalkers)).
    - **Migration:** specify `Size<u32>` (or another `T`) where type inference no longer resolves, and update patterns that assumed a non-generic `Size`.

[1.4.1]: https://github.com/waycrate/wayshot/compare/1.4.0...v1.4.1

## [1.4.0] - 2025-12-13

### libwayshot 0.4.0

#### Added

- BGR888 buffer format support ([#82](https://github.com/waycrate/wayshot/pull/82), [@vivienm](https://github.com/vivienm)).
- `FrameGuard`, `ScreenCapturer`, and `LogicalRegion` / `EmbeddedRegion` ([#90](https://github.com/waycrate/wayshot/pull/90), [@Shinyzenith](https://github.com/Shinyzenith), [@AndreasBackx](https://github.com/AndreasBackx)).
- Freeze capture pipeline ([#90](https://github.com/waycrate/wayshot/pull/90), [@Shinyzenith](https://github.com/Shinyzenith)).
- Scaling / HiDPI handling in the capture path ([#90](https://github.com/waycrate/wayshot/pull/90), [@Shinyzenith](https://github.com/Shinyzenith), [@AndreasBackx](https://github.com/AndreasBackx)).
- public `capture_output_frame_get_state_shm` for negotiated SHM format ([#151](https://github.com/waycrate/wayshot/pull/151), [@Decodetalkers](https://github.com/Decodetalkers)).
- `capture_output_frame_shm_fd_with_format` and `get_available_frame_formats` for portal-style integration ([#207](https://github.com/waycrate/wayshot/pull/207), [@nicolo-mn](https://github.com/nicolo-mn)).
- ext-foreign-toplevel and related protocols; richer `OutputInfo` (scale, xdg output metadata) ([#206](https://github.com/waycrate/wayshot/pull/206), [@Rishik-Y](https://github.com/Rishik-Y)).
- JPEG-XL via `jpegxl-rs` ([#193](https://github.com/waycrate/wayshot/pull/193), [@Gigas002](https://github.com/Gigas002)).
- unit tests for `error`, `output`, `region` ([#228](https://github.com/waycrate/wayshot/pull/228), [@xonx4l](https://github.com/xonx4l)).

#### Changed

- fewer allocations, slice-based APIs ([#99](https://github.com/waycrate/wayshot/pull/99), [@murlakatamenka](https://github.com/murlakatamenka)).
- clipboard / process helpers use `rustix` instead of `nix` ([#120](https://github.com/waycrate/wayshot/pull/120), [#90](https://github.com/waycrate/wayshot/pull/90), [@Shinyzenith](https://github.com/Shinyzenith), [@AndreasBackx](https://github.com/AndreasBackx)).
- callback APIs use generics instead of caller-supplied `Box` ([#150](https://github.com/waycrate/wayshot/pull/150), [@Decodetalkers](https://github.com/Decodetalkers)).
- optional `image` codec features line up with crate feature flags ([#179](https://github.com/waycrate/wayshot/pull/179), [@Decodetalkers](https://github.com/Decodetalkers)).
- DMabuf is only wired for zwlr-screencopy; ext-image-copy does not use DMabuf in this release ([`cd1da42`](https://github.com/waycrate/wayshot/commit/cd1da425aa9ce8861a0edf3f1727719f998e386a), [`630e8bad`](https://github.com/waycrate/wayshot/commit/630e8bad47d10d97154737da91c3d102fa9148cc), [@Decodetalkers](https://github.com/Decodetalkers)).

#### Fixed

- ext-image-copy buffer placement with screencopy ([`c48fac4`](https://github.com/waycrate/wayshot/commit/c48fac4572d60bd8665c84babd6fcf7f5443306b), [@Decodetalkers](https://github.com/Decodetalkers)).
- layer-shell overlay on **niri** (roundtrip / anchor) ([`28331dcc`](https://github.com/waycrate/wayshot/commit/28331dcc3886f8b9e6bc09f9951fe59744c16acf), [@uncomfyhalomacro](https://github.com/uncomfyhalomacro)).

#### Breaking Changes

- legacy `screenshot` APIs deprecated or restricted where **ext-image-copy** differs from **zwlr-screencopy**; use **`screenshot_freeze`** instead ([`c0065d3`](https://github.com/waycrate/wayshot/commit/c0065d37547bc18729d052a6e89628c34c3d3097), [`21cfa0f`](https://github.com/waycrate/wayshot/commit/21cfa0f36c7c3b7ce6ba4998f0e9ae6808d93ec0), [@Decodetalkers](https://github.com/Decodetalkers)). Some paths (e.g. color picker) keep the old API on purpose ([`73df58e`](https://github.com/waycrate/wayshot/commit/73df58ef030c97e89d2b77f0a3788ef26ef00b83)).
    - **Migration:** move affected call sites to **`screenshot_freeze`**; re-read deprecation on the symbols you use.
- `FrameGuard` carries side / transform metadata ([`1af8f788`](https://github.com/waycrate/wayshot/commit/1af8f78840c3f20b74e0225a747505f8a4eaf73f), [@Decodetalkers](https://github.com/Decodetalkers)).
    - **Migration:** update construction and pattern matches to include the new fields.

