# Decisions

Why wayshot is the way it is. One entry per decision: dependencies above all
(ARCHITECTURE.md §10.2), but also layouts, formats and trade-offs a newcomer would
question. Newest last. When a decision is reversed, add a new entry and point the old one
to it; don't delete history.

Format:

```markdown
## <YYYY-MM-DD> <short title>

**Decision**: <what>. **Why**: <the reason, the constraint>. **Alternatives**: <what else
was considered, and why not>. **Cost**: <weight, binary size, lock-in>, if any.
```

---

## 2026-12-08 Remove `waymirror-egl` and `waymirror` example

**Decision** (the user, through the QA selector): remove the unpublished `waymirror-egl`
demo crate and the `libwayshot` `waymirror` example completely; keep `libwayshot`'s
`dmabuf`, `egl` and `screencast` library features. **Why**: `waymirror-egl` was a demo
binary that pulled in `gl_loader` (requiring a `CECILL-2.1` license exception) and
`wayland-egl`. **Alternatives**: keeping and refactoring `waymirror-egl`. **Cost**: none
for `libwayshot` or `wayshot` users.

## 2026-12-08 The rust template's rules, docs, gates and target crates

**Decision** (the user, through the QA selector): wayshot adopts the rust template's
architecture (`docs/ARCHITECTURE.md`), crate rules (`docs/CRATES.md`, checked by
`scripts/check_crates.py`), scripts, quality gates and agent docs. The crates stay at the
repository root: headless domain logic (`wayshot-core`, BSD-2-Clause), Wayland screen
capture platform (`libwayshot`, BSD-2-Clause, depending on `wayshot-core`, with a
`testing` feature for private headless sway live tests), and the CLI frontend (`wayshot`,
GPL-3.0-or-later). **Why**: compiler-enforced boundary between pure geometry/transform/pixel
logic and Wayland IO, matching `waysip` and the owner's other Rust projects, while keeping
`libwayshot`'s name and role for downstream callers. **Alternatives**: splitting out an
additional `wayshot-wayland` crate (heavy boilerplate around tightly coupled SHM/dmabuf/EGL
frame lifecycles); keeping only two crates (no compiler-enforced domain boundary).
**Cost**: publishing `wayshot-core` before `libwayshot`.

## 2026-12-08 One workspace version (`1.8.0`), template CI in Arch container

**Decision** (the user, through the QA selector): unify all workspace crates
(`wayshot-core`, `libwayshot`, `wayshot`) under one `[workspace.package]` version
(`1.8.0`, per ARCHITECTURE.md §13). Replace the check workflows with the template's build,
lint (fmt, crates, clippy ×3), test (×3 + codecov), doc, typos and deny workflows running
in `archlinux:latest` where compilation is needed; keep `deploy_libwayshot.yml` (publishing
`wayshot-core` before `libwayshot`), `deploy_wayshot.yml`, `nix.yml`, the Nix flake and the
Makefile (Nix files and `nix.yml` were dropped on 2026-12-08; see below). **Why**: strict compliance with ARCHITECTURE.md §13 and 1-to-1 parity between
`scripts/gates.sh` and CI. **Alternatives**: separate 0.x/1.x versions for `libwayshot` and
`wayshot`. **Cost**: bumps `libwayshot` from `0.10.0` to `1.8.0`.

## 2026-12-08 `unsafe` denied, not forbidden

**Decision**: the workspace denies `unsafe_code` instead of forbidding it, allowing `unsafe`
only in place with `// SAFETY:` comments where required by OS/FFI boundaries: `MmapMut` in
`libwayshot` SHM capture, EGL/GL FFI calls in `libwayshot::egl`, and `libc::fork`/`dup2`
for persistent Wayland clipboard and notification action background children in `wayshot`.
**Why**: mapping compositor shared memory, calling EGL/OpenGL C entry points, and forking a
background clipboard/notification server require `unsafe` in Rust. `wayshot-core` has zero
`unsafe` (`#![forbid(unsafe_code)]`).

## 2026-12-08 Live tests start their own private headless sway (`libwayshot::testing`)

**Decision**: live compositor integration tests (`libwayshot/tests/live.rs`,
`wayshot/tests/live.rs`) start a private headless sway each (pixman, isolated
`XDG_RUNTIME_DIR`, at most one per two CPUs across test processes via lock files) through
`libwayshot`'s optional `testing` feature (`tempfile`). They replace tests that connected
to `WAYLAND_DISPLAY`; CI sets `WAYSHOT_LIVE_TESTS=1` so missing `sway` fails rather than
skipping. **Why**: tests must never touch the user's desktop session (ARCHITECTURE.md §7.3),
and `libwayshot` owns the compositor port so its test harness lives behind `testing` (§7.7).
**Alternatives**: keeping tests on `WAYLAND_DISPLAY` (screenshots the user's desktop);
`#[ignore]` (CI never runs them). **Cost**: `sway` to run live tests; skipped without.

## 2026-12-08 Drop Nix flake, packaging, and CI workflow

**Decision** (the user): remove `flake.nix`, `flake.lock`, `nix/` (`package.nix`,
`shell.nix`, `module.nix`, `INSTALL.md`), and `.github/workflows/nix.yml`. **Why**: avoids
maintaining Nix packaging, modules, and CI checks in-repo alongside upstream nixpkgs.
**Alternatives**: keeping `nix/` and `nix.yml` in-repo. **Cost**: Nix users build from
nixpkgs or Cargo directly.

## 2026-12-12 Import waysip into the wayshot workspace

**Decision** (the user): waysip's crate folders (`waysip`, `libwaysip`, `waysip-core`,
`waysip-gui-ui`, `waysip-wayland`) come in with their history through an `ours` merge of
waysip's `experimental/audit` and `git read-tree --prefix`, at the repository root beside
wayshot's crates. They keep their own version (`0.9.0`), license (MIT), authors, repository
and keywords, set in each manifest; `edition` and lints come from the workspace. The
workspace adds `waysip-core`, `waysip-gui-ui`, `waysip-wayland`, `parley`, `vello_cpu` and
`wayland-protocols-misc`. Dependencies whose waysip spelling differs from the workspace's
stay in the crate's own manifest: `libwaysip` (wayshot still uses crates.io 0.7),
`libwayshot` (waysip's `--freeze` uses crates.io 0.10), `tracing` without default features,
`wayland-protocols` and `wayland-protocols-wlr` without default features. `waysip` and
`libwaysip` lose `readme` (waysip's root README isn't imported). **Why**: one workspace
for the shared capture and selection code (crates/README.md, later). **Alternatives**: a
plain copy without history; git subtree (same result, extra tool). **Cost**: two crates
named `libwaysip` and two named `libwayshot` in `Cargo.lock` until wayshot and waysip stop
using the crates.io releases.

## 2026-12-12 Crates in `crates/`, renamed for the families

**Decision** (the user): every crate moves into `crates/`; `wayshot-core` becomes
`waycapture-core`, `libwayshot` becomes `waycapture-wayland` and `libwaysip` becomes
`waysip-app`; `docs/CRATES.md` becomes `crates/README.md`; `deploy_libwayshot.yml` becomes
`deploy_waycapture.yml`, run by `v*-waycapture` tags. waysip's `--freeze` keeps crates.io
`libwayshot` 0.10 under its old name. **Why**: crates are named `<family>-<layer>`
(crates/README.md); `waycapture` is the family every tool shares. **Alternatives**:
keeping the old names (they say "wayshot" for code waysip and others use). **Cost**: new
crate names on crates.io; dependents change their `use` lines.

## 2026-12-12 One crate spec, with exceptions

**Decision** (the user): `crates/README.md` is the spec for every family: names,
dependency rules, the graph, owners, restricted libraries, and the redo guide.
`crates/EXCEPTIONS.toml` lists where the code doesn't follow it yet (crates still
missing, dependencies and restricted libraries not yet allowed); `scripts/check_crates.py`
reads it with `tomllib`, accepts exactly those violations and fails on any entry that
matches none, so the list only shrinks. ARCHITECTURE.md §0 links there instead of listing
crates. `waycapture-wayland` also needs `wayland-protocols-wlr` there, for the layer-shell
freeze that moves to `wayfreeze-wayland`. **Why**: the target structure is written down
once and the gate measures the distance to it. **Alternatives**: changing the table step by
step as code moves (the target is then nowhere). **Cost**: an exceptions file to keep
in step.

## 2026-12-12 A license per crate

**Decision** (the user): each crate sets its license in its own `Cargo.toml`, never
inherited, and ships it as `LICENSE` in its folder: BSD text from `LICENSE-BSD`, GPL from
`LICENSE-GPL`, MIT from waysip's `LICENSE`. The rules are in crates/README.md's Licenses
section. `waycapture-core` and `waycapture-wayland` hold only libwayshot's and wayshot-core's
code today, so they stay `BSD-2-Clause`; they become `BSD-2-Clause AND MIT`, shipping both
texts, in the commit that moves waysip's shared code into them. **Why**: each family moves
to its own repository later and must carry its license. **Alternatives**: one license at
the root (wrong once crates are published or split). **Cost**: a license file per crate.

## 2026-12-12 smithay-client-toolkit for the Wayland crates

**Decision** (the user, crates/README.md Next 1): `smithay-client-toolkit = { version =
"0.21", default-features = false }` (released 2026-07-23, MIT) under the `*-wayland`
crates, replacing hand-written registry, output and shm code; no sctk features added.
Settled with the user: `waycapture-wayland` first (connection → outputs → shm pools →
capture), then `waysip-wayland`; breaking public API changes are allowed; acceptance is
the existing live tests plus new output-hotplug live tests. The freeze (layer-shell) code
was left to my judgment: it stays on raw wayland-client, since Next 2 moves it out of
`waycapture-wayland` into `wayfreeze-wayland`, where it is rewritten anyway.
**Why**: sctk keeps outputs current (hotplug), and removes protocol bookkeeping we would
otherwise keep and test ourselves. **Alternatives**: keep raw wayland-client (more code,
no hotplug). **Cost**: one dependency tree (with no features, sctk still pulls
wayland-cursor, wayland-csd-frame, cursor-icon, xkeysym, log and
wayland-protocols-experimental).

## 2026-12-12 sctk in waysip-wayland: outputs, and what stays hand-written

**Decision** (mine, within the user's Next 1): `waysip-wayland`'s outputs come from sctk's
`OutputState`. Its xdg-outputs belong to sctk, which has no way to destroy them, so
`Overlay::close` leaves them bound until the connection closes (as it already left the
outputs and the seat); the overlay itself still goes off screen at once. An output
unplugged mid-selection keeps its index and last description, so surface indices stay
valid. The keyboard stays hand-written: sctk's keyboard module needs its `xkbcommon`
feature, and Next 1 adds no sctk features; waysip only needs evdev key codes.
`OutputInfo::logical_name` and `logical_description` are gone: xdg-output's name and
description are deprecated since v3 and equal `wl_output`'s, and sctk keeps one of each.
**Why**: the same output bookkeeping as waycapture-wayland, from one library.
**Alternatives**: keep the hand-written registry and xdg-output code (more code to test).
**Cost**: two xdg-output objects per output outlive the overlay on a kept connection.

## 2026-12-12 Next 2 (split to the spec): what the user settled

**Decision** (the user, QA selector, crates/README.md Next 2):
- Next 2 ends with three `EXCEPTIONS.toml` entries left, each naming the step that removes
  it: `waycapture-kwin` missing (Next 5), `gl` and `r-egl-wayland` in the EGL code (Next 4)
  and `waycast-vulkan` missing (added only if needed).
- `waypicker [-f plain|hex|hexalpha|rgb|rgba|hsl] [X,Y]`: the old `wayshot --color`
  formats; the point comes from the argument, or from stdin without one
  (`waysip -p | waypicker`).
- `waycast-pipewire` passes dmabufs through untouched and, when the compositor offers only
  shm, publishes the shm frames as PipeWire memfd buffers, never converted.
- waypicker, wayfreeze and waycast get a README and `--help`; no man pages or completions.
- Every crate is version 0.1.0, wayshot and waysip included, although crates.io has
  wayshot 1.7.1 and waysip 0.7.0: publishing isn't planned for now.
- The family keeps the name `waycast` though crates.io's `waycast` is an unrelated crate.
- The deploy workflows are left as they are (the repository is split later), though
  `deploy_wayshot.yml` publishes only `wayshot`.
**Why**: the user's answers.
**Cost**: `cargo install wayshot` / `waysip` keep installing the published 1.7.1 / 0.7.0;
`deploy_wayshot.yml` can't release until it publishes `wayshot-core` and `wayshot-app`
first; waycast needs another crates.io name before it is ever published.

## 2026-12-12 One headless sway harness, either family's live-test variable

**Decision** (mine, within Next 2): waysip-wayland's `testing` keeps only what waysip adds
(output layouts, `grim`, virtual input, as the `SwayExt` trait) over
`waycapture_wayland::testing::Sway`. The shared harness treats sway as required when
`WAYSHOT_LIVE_TESTS=1` or `WAYSIP_LIVE_TESTS=1`. **Why**: one harness, as the spec asks,
without changing the variables CI and each crate's docs already use. **Alternatives**: one
new family-neutral variable (CI, docs and habits change for no gain). **Cost**: a family
added later appends its variable to `live_tests_required`.


## 2026-12-13 At most two GPU-rendered sways run at once in live tests

**Decision** (the user's, QA selector): the test harness serializes GPU sways through
machine-wide lock files (`GPU_SLOTS` = 2), on top of the one-sway-per-two-CPUs slots.
**Why**: a stress run starting about 100 GPU sways at once crashed the NVIDIA GPU
(`NV_ERR_RESET_REQUIRED`, a reboot to recover). **Alternatives**: stress without GPU tests
(no flakiness check for them); no change (the crash can recur). **Cost**: GPU tests queue,
so stress runs take a few minutes longer.

## 2026-12-13 Capturing all outputs at once: measured, not adopted

**Decision** (mine, Next 3): `capture_frames` keeps capturing one output after another.
**Why**: a version with one event queue per output (every session asked for its
constraints, then every frame captured, then all awaited) made no difference on a
private headless sway, 1920x1080 outputs, `screenshot_all` (`scripts/measure.py`):
1 output 78.3 → 78.2 ms (5 shots), 4 outputs pixman 121.1 → 120.4 ms, 4 outputs GPU
104.9 → 103.4 ms; per shot 24.8 → 24.4 ms. The time is the compositor copying pixels on
its one thread, which overlapping requests can't shorten. **Alternatives**: keep it for
compositors that hold a capture until the output's next vblank (not measurable here).
**Cost**: none; it can come back with numbers from such a compositor.

## 2026-12-13 gbm from the alterization/g fork

**Decision** (the user's plan, Next 5): `gbm = { version = "0.18.0", git =
alterization/g, branch = "master" }` (gbm 0.18.0 with `drm` 0.15, its commit of
2026-11-23); `deny.toml` allows the source. **Why**: crates.io `gbm` 0.18 depends on
`drm` 0.14 while waycapture-wayland uses `drm` 0.15, so two `drm` versions were built;
now `Cargo.lock` has one. Back to crates.io `gbm` once it releases on `drm` 0.15.
**Cost**: a git dependency: waycapture-wayland (and what depends on it) can't publish to
crates.io until then.

## 2026-12-13 waycapture-kwin: blocking zbus, raw images from a pipe, a headless KWin

**Decision** (mine, Next 6, within the plan's ScreenShot2 over zbus): `zbus` 5 with
`blocking-api` and `async-io` (no tokio: the capture port is synchronous, one call a
screenshot). Each call passes a pipe with `native-resolution` and `include-cursor`; a
thread reads the pipe while KWin answers, as a full screen is larger than a pipe's buffer.
KWin's 32-bit `QImage` formats (RGB32/ARGB32 = XRGB/ARGB8888, RGBX/RGBA8888 =
XBGR/ABGR8888) map to the frame formats of the same bytes; others are an error naming the
number. The live tests start their own `dbus-daemon` (a config without service activation)
and `kwin_wayland --virtual` in a temp runtime dir, one per two CPUs as sway's;
`WAYSHOT_KWIN_TESTS=1` makes a missing KWin fail (separate from `WAYSHOT_LIVE_TESTS`, as
KWin isn't on every machine with sway). **Observed**: KWin 6.8.4 headless answered a
caller without a `.desktop` file; the grant is shipped anyway, as the plan says (not
tried on a real Plasma session, which the rules keep me from touching).
**Alternatives**: the XDG screenshot portal (a dialog per capture; not the plan);
`tokio` (a runtime for one blocking call).

## 2026-12-13 wayshot on KDE: Wayland first, KWin when its capture is missing

**Decision** (mine, Next 6): wayshot-app's `SystemBackend` connects over Wayland and,
built with `kwin`, falls back to `KWinBackend` only when binding ext-image-copy-capture
fails (KWin 6.8 has none); if KWin isn't reachable either, the Wayland error is reported.
`KWinBackend` lists outputs over Wayland (`waycapture_wayland::list_outputs`, xdg-output),
maps a region to `CaptureArea`, an output to `CaptureScreen`, everything to
`CaptureWorkspace` and a toplevel identifier to `CaptureWindow`'s handle; it lists no
windows (KWin offers no ext-foreign-toplevel-list). The `.desktop` file is
`crates/wayshot/data/wayshot.desktop`, installed by `make install FEATURES=kwin`.
**Why**: a compositor that later gains the standard protocol is used through it (rule 7
of crates/README.md); one binary works on both. **Alternatives**: picking by
`XDG_CURRENT_DESKTOP` (an environment guess, wrong in nested sessions). **Verified**: the
real `wayshot` binary on a private headless KWin 6.8.4 lists `Virtual-0` and captures an
output, an area and everything at their sizes.

## 2026-12-13 The audit's open questions (docs/AUDIT.md §8)

**Decisions** (the user's, in a QA after the audit):

- **waycast uses the compositor's GPU.** The EGL and Vulkan backends will open the render
  node the compositor names (linux-dmabuf feedback), exposed from `WayshotConnection`,
  instead of the first GPU that imports dmabufs. **Why**: on a machine with two GPUs the
  first one can be the wrong one; the user preferred correctness over a `--gpu` override
  or a documented limitation.
- **`-G` is clipped to the bounding box of all outputs.** A region across monitors and
  the gaps between monitors stay as before; only the part outside every output (always
  transparent) is cut. **Why**: a hand-typed `-G '0,0 60000x60000'` allocated ~14 GB;
  grim clips the same way. Trade-off accepted: a region hanging off the desktop's edge
  comes out smaller than asked.
- **No cap on waycast's `--fps`.** **Why**: the user asks for it explicitly; high rates are
  legitimate for testing, and nothing breaks.
- **`--list-outputs` falls back to `list_outputs`.** Listing stays on the capture
  connection; only when ext-image-copy-capture is missing does wayshot list through
  `waycapture_wayland::list_outputs` (plain outputs). **Why**: the user wanted it as a
  fallback, not a second path for every compositor.
- **Next 8 (splitting the repository) waits** until these are done and the branch is
  reviewed and pushed.

## 2026-12-13 Its own repository

**Decisions** (the user's, in a QA): each family moved from the monorepo (wayshot's
`experimental/monorepo`, 598cf66) to its own repository under github.com/gigas002:
waycapture, waycast, wayfreeze and waypicker on `master`, wayshot and waysip on
`experimental/ng`. Each starts with one import commit; the history stays in the monorepo
branch, which is kept. The other families use waycapture as a git dependency on its
`master` branch, pinned by `Cargo.lock`, until it is on crates.io. Each repository has its
own copy of the tooling and agent docs, adapted to its crates; CHANGELOG, DECISIONS and
AUDIT were split by family (an entry naming no family went to every repository), and
older entries stay as they were written. The deploy workflows moved as they were
(wayshot's and waycapture's) and are not fixed yet.

**Decision** (mine): `scripts/check_crates.py` checks the use of crates the rules table
names but another repository holds (the waycapture crates) like a member's, so the
dependency rules still hold across repositories.

## 2026-12-14 Review fixes: zbus 6, major-only versions, self-contained names, changelogs

**Decisions** (the user's, from their review and a QA): waycapture-kwin moves to `zbus` 6.
zbus 6 has no blocking API and no `async-io` feature: the client runs its calls to
completion with zbus's own runtime (`zbus::block_on`, feature `default-rt`) on the calling
thread, and stays off tokio. Dependencies name only their major version (`clap = "4"`, not
`"4.6"`); a `0.x` version keeps its minor (`"0.21"`), which is its major. The API names no
consumer: `WayshotConnection`, `WayshotTarget`, `WayshotFrame` and `WayshotRegisters`
become `CaptureConnection`, `CaptureTarget`, `CaptureFrame` and `CaptureGlobals`, and the
live-test switches `WAYSHOT_LIVE_TESTS`, `WAYSIP_LIVE_TESTS` and `WAYSHOT_KWIN_TESTS`
become `WAYCAPTURE_LIVE_TESTS` and `WAYCAPTURE_KWIN_TESTS`. The changelog keeps only this
repository's releases, from 0.1.0. **Why**: the user's review. **Cost**: the renames break
the API (0.2.0), and every tool repository follows.

## 2026-12-21 Quick gate per commit, all gates before a push

**Decision**: every commit passes `scripts/gates.sh quick` (formatting, clippy and tests at
the default level); the full `scripts/gates.sh` runs once, before a push and before an
agent reports a job done (AGENTS.md rule 1, ARCHITECTURE.md §11). **Why**: the full run
builds clippy and the tests three times, too slow for small commits; the quick gate still
keeps each commit building and passing its tests, so commits can be cherry-picked and
bisected. **Alternatives**: the full gates on every commit (slow, and it pushes towards
bigger commits); only `cargo check` and fmt per commit (a commit with a failing test can
land). **Cost**: a failure at another feature level, in the docs or in `cargo deny` shows
up at the end of a job instead of at the commit that caused it.

## 2026-12-21 `cargo update` at the start of every job

**Decision**: every job starts with `cargo update`; a changed `Cargo.lock` passes the quick
gate and is committed on its own, `chore: bump deps`, before any other change (AGENTS.md
rule 7, WORKFLOW.md phase 0). **Why**: the work is built and tested against current
dependencies, and the bump can be cherry-picked or reverted apart from the work.
**Alternatives**: updating once before a push (the work was tested against stale
dependencies; a break shows up late); folding the lock into the first change (unrelated
churn in that commit). **Cost**: one more commit in most jobs.

## 2026-12-21 Manual upgrades weighed, never silent

**Decision**: after `cargo update`, agents check what it could not apply (new majors) and
new APIs of updated crates; each that would improve the project goes to the user in the QA
selector with its pros, cons and price, and is done only if picked (AGENTS.md rule 7,
WORKFLOW.md phase 0). **Why**: a major upgrade can remove code or speed things up, but it
can also break an interface or raise the MSRV; the user decides with the trade-off in
front of them. **Alternatives**: waiting for dependabot's weekly pull request (no
assessment of what the upgrade buys); upgrading majors without asking (surprise breakage).
**Cost**: one more question in jobs where an upgrade is worth it.

## 2026-12-21 Smallest commits, one changelog commit per job

**Decision**: each commit is the smallest change that stands on its own (builds, passes the
quick gate, carries its tests and the docs it makes true); CHANGELOG lines are written
together in one `docs: update changelog` commit before a push (AGENTS.md rule 2,
WORKFLOW.md § Commits). **Why**: small commits can be cherry-picked onto other branches and
reverted alone; a CHANGELOG line in each commit makes nearly every cherry-pick conflict on
`CHANGELOG.md`. **Alternatives**: the changelog line in each commit (complete commits, but
conflicting cherry-picks); tests, code and docs in separate commits (a fix could be picked
without its regression test, and a test-only commit fails on its own). **Cost**: a
cherry-picked change needs its changelog line picked or written by hand.

## 2026-12-21 The user picks the branch

**Decision**: agents always ask, in the QA selector, which branch a change goes into (a new
branch, the current one, or another), even when nothing else is open (AGENTS.md rule 9).
**Why**: where a change lands (a pull request, a release branch, straight onto the default
branch) is the user's decision, and a wrong guess means moving commits around.
**Alternatives**: always a new `feat/`/`fix/` branch (wrong when the user works on one
branch, or wants the change on an existing one). **Cost**: one question in every job.

## 2026-12-21 Skills in `.agents/skills`, linked for Claude Code

**Decision**: the skills live in `.agents/skills/`, which Codex and Antigravity read; the
symbolic link `.claude/skills` points there for Claude Code, which reads only
`.claude/skills/`. **Why**: one copy of each skill for every agent; the vendor-neutral path
is read by two of the three without help. **Alternatives**: a copy per agent (they drift
apart); `.claude/skills` as the real directory and `.agents/skills` as the link (the same,
with the link on the side of the agents that read the shared path). **Cost**: a Windows
clone without symbolic links enabled (`core.symlinks`) gets a text file instead of the
link, and Claude Code finds no skills there.

## 2026-12-21 One `AGENTS.md` for every coding agent

**Decision**: `AGENTS.md` holds the instructions for every agent, with a table of what
each one reads, where its skills are and which tool is its QA selector (Claude Code
`AskUserQuestion`, Codex `request_user_input`, Antigravity `ask_question`), and how to
ask without one. `CLAUDE.md` only imports it (`@AGENTS.md`), because Claude Code reads
`AGENTS.md` itself only when there is no `CLAUDE.md`. **Why**: Codex, Antigravity and most
other agents read `AGENTS.md`; one file means no two agents follow different rules
(AGENTS.md rule 12). Procedures stay in `docs/agents/` and the skills, so `AGENTS.md`
stays short, well under Codex's 32 KiB and Antigravity's 24 KB per-file limits.
**Alternatives**: a file per agent (`CLAUDE.md`, `GEMINI.md`, ...) with copied rules
(they drift apart); a symbolic link `CLAUDE.md` → `AGENTS.md` (no place for lines only
Claude Code needs, and Claude Code's editing tools refuse to write through it).

## 2026-12-21 crates.io publishing off for now

**Decision**: the crates.io job of the deploy workflow is commented out; a tag makes the
GitHub release only. **Why**: the user stopped crates.io publishing in every project for
now, until they decide how it goes on. **Alternatives**: keep publishing here.

## 2026-12-22 Requirements name the major only

**Decision** (the user): dependency requirements in the `Cargo.toml` files name the major
only: `"1.2.3"` and `"1.2"` become `"1"`; before 1.0 the minor (`"0.32"`); `0.0.z`
requirements and those with an operator (`=`, `~`, ranges) are unchanged. **Why**: the
user's choice: an update within a major changes only `Cargo.lock`, which keeps the exact
versions; the manifests change for a new major. **Alternatives**: full `x.y.z`
requirements (every update edits the manifests). **Cost**: the manifests no longer state
the lowest version the code works with; a minimal-versions resolution could pick a release
without an API the code uses.
