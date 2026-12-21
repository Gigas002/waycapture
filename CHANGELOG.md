# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Tags no longer publish to crates.io for now: a release is on GitHub only.

## [0.2.0] - 2026-12-14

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

First release of waycapture, split from wayshot's monorepo (`experimental/monorepo`,
598cf66). It continues libwayshot 0.10 and wayshot-core as three crates.

### Added

- waycapture-core (`wayshot-core` renamed): geometry, output descriptions (`OutputInfo`),
  slurp geometry parsing, and `Frame`, a capture in the compositor's format read upright,
  cropped and packed (`into_pixels`); with `image`, frames composed into one image.
- waycapture-wayland (`libwayshot` renamed): screenshots of outputs, regions and toplevels
  over ext-image-copy-capture into shm or GPU dmabufs (allocated with the compositor's
  modifiers), `list_outputs` without the capture protocols, and output hot-plug through
  smithay-client-toolkit. It makes no images: captures come back as frames.
- waycapture-kwin: screenshots on KDE through KWin's ScreenShot2 over D-Bus.
- `testing` features: private headless sway (GPU-rendered too) and KWin harnesses for live
  tests.

### Changed

- Licensed `BSD-2-Clause AND MIT`: the crates hold waysip's shared geometry and Wayland code.
- `gbm` is the fork https://github.com/alterization/g (gbm 0.18 on `drm` 0.15).

### Removed

- From libwayshot: image encoding and its codec features, freezing (now wayfreeze's), and
  screencasts and EGL (now waycast's).

### Fixed

- From libwayshot: dmabuf capture on GPUs without a linear layout (NVIDIA),
  `refresh_toplevels` losing windows, a `wl_shm` bound on every screencast, and errors
  naming the missing protocol and the region on no output.
