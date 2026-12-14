# Changelog

All notable changes to `spicekit` (Rust) and `spicekit` (Python bindings)
are documented in this file. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] — 2026-12-14

### Changed

- Default SPK state APIs keep their 0.2.x signatures and native reference
  frame for direct, reverse, and genuinely same-frame chain reads. Single-file
  chains now stop arithmetic at the first common center instead of evaluating
  and cancelling the shared suffix; this can change low-order result bits from
  0.2.x while avoiding irrelevant work. A chain whose contributing segments
  declare different frames now returns `SpkError::MixedFrames`; callers must
  use an existing explicit-output-frame API to combine it safely.
- Add the public `SpkError::UnsupportedFrame(i32)` and
  `SpkError::MixedFrames { first, second }` variants. Downstream Rust code that
  exhaustively matches `SpkError` must handle them. This breaking 0.x API
  change is reflected in the minor-version advance from 0.2 to 0.3.

### Fixed

- Explicit SPK frame APIs now honor selected segment frames (`J2000` and
  `ECLIPJ2000`), transforming only when native and requested axes differ and
  before mixed-frame arithmetic. Native direct and homogeneous reads can still
  interpolate otherwise uninterpreted frame ids; an explicit conversion of a
  selected unsupported frame fails instead of treating it as J2000.
- Resolve exact contributing routes before segment evaluation. Single-file SSB
  fallback still uses its existing first-SSB-otherwise-first-non-SSB priority,
  but discarded candidates and shared suffixes beyond the first common node no
  longer abort an otherwise valid relative-state query. Because routing now
  completes before payload evaluation, a coincident missing-route error takes
  diagnostic precedence over a payload error on another selected edge.

## [0.2.3] — 2026-10-22

### Added

- `KernelPool`, a furnished set of SPK and binary PCK files with CSpice
  `furnsh` priority and per epoch resolution across the whole set.

### Changed

- `SpkFile::state` picks the last segment in file order, like `spksfs`.

## [0.2.2] — 2026-05-04

### Added

- Public text-kernel content parser APIs:
  `parse_text_kernel`, `parse_text_kernel_from_str`, `TextKernelContent`,
  `LeapSecondsKernel`, `DeltaAtEntry`, `KernelDate`, and
  `FrameAssociation`. The fuller parser exposes `KPL/LSK` leapseconds
  `DELTET/*` values and the supported Earth→ITRF93 FK association in
  addition to existing `NAIF_BODY_NAME` / `NAIF_BODY_CODE` bindings.
- CSpice parity coverage for LSK kernel-pool counts and values via
  `dtpool` / `gdpool`, including exact `DELTET/DELTA_AT` date-to-ET
  conversion, plus Earth→ITRF93 frame association checks via
  `cnmfrm` / `cidfrm` / `namfrm`.

### Changed

- `parse_body_bindings` and `parse_body_bindings_from_str` are now thin
  shims over the full text-kernel parser. They still return only body
  bindings, but malformed supported content such as an incomplete
  `DELTET/*` LSK block now returns `TextKernelError` instead of being
  silently ignored.
- The spicekit-bench furnsh-style backend now retains supported LSK and
  Earth→ITRF93 FK text-kernel content and returns a structured
  `UnsupportedTextKernel` error for otherwise-empty unsupported text
  kernels instead of placing them in a generic ignored bucket.

## [0.2.1] — 2026-05-03

### Fixed

- spicekit-py PyPI sdist for 0.2.0 failed to upload because the
  generated `PKG-INFO` declared `License-File: LICENSE` /
  `License-File: LICENSE-NOTICES` (archive-root-relative) while the
  actual files lived at `crates/spicekit-py/LICENSE` /
  `crates/spicekit-py/LICENSE-NOTICES` in the sdist tar tree (the
  spicekit-py crate is a member of a Cargo workspace, so the sdist is
  rooted at the workspace root rather than the crate root). PyPI's
  PEP-639 strict validator rejected the sdist with a 400 response.
  The 0.2.0 wheels uploaded successfully (their internal
  `.dist-info/licenses/` layout was correct), so `pip install
  spicekit==0.2.0` works on every supported platform/Python
  combination and the perf changes from 0.2.0 are usable; only
  source-distribution installs were broken.

  This release adds an explicit `license-files = ["LICENSE",
  "LICENSE-NOTICES"]` to `crates/spicekit-py/pyproject.toml`, which
  makes maturin relocate those files to the sdist archive root
  (matching what `PKG-INFO` declares) and unblocks the PyPI sdist
  upload. Verified locally that the resulting sdist contains
  `spicekit-0.2.1/LICENSE` and `spicekit-0.2.1/LICENSE-NOTICES` at
  the archive root.

  No code changes; identical perf and behavior to 0.2.0.

## [0.2.0] — 2026-05-02

### Changed

- **SPK/PCK Type 2/3/9/13 hot path** rewritten for ~4.8× lower per-call
  latency on the propagation pattern. Output is bit-for-bit identical
  to the previous implementation — verified by 543k-double identity
  check on real DE440 and by the CSpice parity oracle (26 tests at
  `rtol=1e-14, atol=1e-7`). Three composing changes:
  - Zero-copy `&[f64]` view of the mmap via `bytemuck::cast_slice`,
    replacing the per-call `Vec<f64>` allocation and per-byte LE
    decode loop. New `DafFile::doubles_native` accessor; the existing
    `read_doubles` is retained for the writer and external API.
    Compile-time `compile_error!` rejects big-endian hosts to prevent
    a silent byte-order regression.
  - Shared three-channel Chebyshev recurrence in `SpkType2`,
    `SpkType3`, and `PckType2` evaluators. New internal
    `cheby3_val_and_deriv` / `cheby3_val_only` helpers compute
    `T_k(s)` and `dT_k/ds` once per iteration and apply them to all
    three coordinate channels in lockstep. Per-channel arithmetic
    order is identical to the scalar variant, so output is bit-for-
    bit equivalent (pinned by three new unit tests).
  - `SpkFile` segment lookup uses `FxHashMap` instead of the std
    `HashMap`'s SipHash, plus an `AtomicUsize` MRU cache that
    memoizes the last successfully-evaluated segment index. The MRU
    cache is gated by an internal per-segment `cacheable` flag so it
    never fires on segments whose `(target, center)` group has
    overlapping ET coverage — the cache and a fresh
    `try_direct` lookup are guaranteed to return the same segment
    for any `(target, center, et)`. Regression test
    `overlapping_segments_do_not_corrupt_mru_cache` pins this.

### Added

- New deps: `bytemuck = "1.16"` (safe `&[u8]` → `&[f64]` cast),
  `rustc-hash = "2.0"` (faster hash for `(i32, i32)` segment-index
  keys). Zero new `unsafe`.

### Fixed

- Bundle `LICENSE` and `LICENSE-NOTICES` inside both published crate
  artifacts (`crates/spicekit/` and `crates/spicekit-py/`). Previously
  these files lived only at the workspace root, so the
  `cargo package` output and the maturin sdist did not include them
  even though both READMEs reference them. The base crate's README
  links (`./LICENSE`, `./LICENSE-NOTICES`) now resolve inside the
  crates.io artifact; the Python crate's README badge is updated
  from `../../LICENSE` to `./LICENSE` so it resolves inside the
  PyPI sdist as well.
- Public docstrings (the crate-level `lib.rs` and several module-
  level docs in `daf.rs`, `pck.rs`, `spk_writer.rs`, and the
  spicekit-py module docstring) no longer claim CSpice parity is
  asserted in the Python test suite (it actually lives in the
  sibling `spicekit-bench` crate); they describe spicekit's scope
  on its own terms instead.

### Changed

- `spicekit.NaifSpkWriter()` default `locifn` (the DAF "internal
  name" header field) is now `"spicekit"` instead of the previous
  project-specific default. Behavior change: SPK files written via
  `NaifSpkWriter()` with no explicit `locifn` will have `"spicekit"`
  stamped in the header. Callers that need a specific DAF internal
  name can pass `NaifSpkWriter(locifn=...)` explicitly.

## [0.1.0] — 2026-04-21

Initial public release.

### Added

- **DAF**: memory-mapped container parser shared by SPK and PCK readers.
- **SPK reader**: Types 2, 3, 9, and 13 with bit-for-bit Chebyshev and
  Lagrange evaluation matching CSpice at machine-epsilon tolerance.
- **SPK writer**: Types 3 and 9, including multi-segment files.
- **PCK reader**: binary PCK producing J2000 ↔ ITRF93 rotation matrices
  and their time derivatives (`pxform`, `sxform`, and batch variants).
- **Text kernel parser**: `NAIF_BODY_NAME` / `NAIF_BODY_CODE` paired
  arrays. Other keys (leapseconds, SCLK constants, frame definitions)
  parse without error but their contents are not exposed in v0.1.
- **Built-in NAIF body table**: 692-entry name ↔ ID map mirrored from
  CSpice's `zzidmap.c`, with case-insensitive whitespace-tolerant
  matching. `bodc2n` returns the CSpice-canonical alias for each code.
- **Python bindings** (`spicekit-py` crate, published to PyPI as
  `spicekit`): `NaifSpk`, `NaifPck`, `NaifSpkWriter`, `naif_bodn2c`,
  `naif_bodc2n`, `naif_parse_text_kernel_bindings`.
- **CSpice parity oracle** (`spicekit-bench`, unpublished): links
  `cspice-sys` behind a feature flag and asserts every code path matches
  CSpice numerically and for `bodc2n` across all 539 unique built-in
  codes.

[Unreleased]: https://github.com/B612-Asteroid-Institute/spicekit/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/B612-Asteroid-Institute/spicekit/compare/v0.2.3...v0.3.0
[0.2.3]: https://github.com/B612-Asteroid-Institute/spicekit/releases/tag/v0.2.3
[0.2.2]: https://github.com/B612-Asteroid-Institute/spicekit/releases/tag/v0.2.2
[0.2.1]: https://github.com/B612-Asteroid-Institute/spicekit/releases/tag/v0.2.1
[0.2.0]: https://github.com/B612-Asteroid-Institute/spicekit/releases/tag/v0.2.0
[0.1.0]: https://github.com/B612-Asteroid-Institute/spicekit/releases/tag/v0.1.0
