# UNRELEASED

# RELEASED

## 0.9.4 (Dec 28th, 2026)

### Added

- Optional `packvec_0_3` feature (documented MSRV exception: requires Rust 1.100+, while crate
  MSRV stays 1.95) integrating [`packvec`](https://crates.io/crates/packvec) 0.3 alongside
  `packvec_0_1` and `packvec_0_2`: `Chunk` and `EmptyChunk` for `packvec::Vec<u8, S, A>` (using
  `Vec::blank()`, requiring no `A: Default` bound) and `packvec::VecMut<u8, S, A>` across `core`,
  `alloc`, and `std` tiers, and `Chunk` for `packvec::LocalVec<u8, S, A>` under `alloc`/`std`,
  generic over any allocator `A` with minimal bounds (`A: Clone` only on `VecMut` splits);
  `Chunk::to_packvec_0_3` (delegating to `Vec::to_default_bytes` on `packvec::Vec<u8, S, A>` so a
  custom allocator is never asked for memory) and `Chunk::to_packvec_mut_0_3` under `alloc`/`std`;
  fallible allocator-accepting twins `Chunk::to_packvec_0_3_in` and `Chunk::to_packvec_mut_0_3_in`
  under `allocator_api`; and total `From<packvec::TryGetError>` conversions for `TryAdvanceError`
  and `TryReadError`.

### Changed

- Raised the `packvec_0_2` dependency floor to `packvec` 0.2.1 and updated `Chunk::to_packvec_0_2`
  on `packvec::Vec<u8, S, A>` to delegate to `Vec::to_default_bytes`, so a custom allocator is
  never asked for memory.

## 0.9.3 (Dec 28th, 2026)

### Fixed

- `Peeker::split_to` and `Peeker::split_off` (and their `*_checked`/`try_*` twins) now obtain the
  inner segment before updating cursor and reset bounds, preserving the peeker's window if
  `B::segment` unwinds.
- Core-only builds (`default-features = false`) now compile cleanly when another dependency enables
  `varing/alloc`, preserving `&'static str` payloads and falling back to a static notice when an
  error message requires `alloc`.

### Changed

- Clarified documentation for two-word `try_freeze` split allocation, `LocalVec` split metadata
  allocation per overflowing half, varint preflight behavior on custom encoder errors,
  `TrySegmentError` saturation at `usize::MAX` inclusive, `packvec` `Vec` promotion on cursor vs.
  sharing operations, `to_packvec`/`to_packvec_0_2` sharing scope and custom zero-sized allocator
  behavior, and custom-owner `Drop` panics in `Chunk::truncate`.

## 0.9.2 (Dec 25th, 2026)

### Added

- Optional `packvec_0_2` feature (documented MSRV exception: requires Rust 1.100+, while crate
  MSRV stays 1.95) integrating [`packvec`](https://crates.io/crates/packvec) 0.2 alongside
  `packvec_0_1`: `Chunk` and `EmptyChunk` for `packvec::Vec<u8, S, A>` and
  `packvec::VecMut<u8, S, A>` across `core`, `alloc`, and `std` tiers, and `Chunk` for
  `packvec::LocalVec<u8, S, A>` under `alloc`/`std`, generic over any allocator `A` with minimal
  bounds (`A: Clone` only on `VecMut` splits); `Chunk::to_packvec_0_2` and
  `Chunk::to_packvec_mut_0_2` under `alloc`/`std`; and total `From<packvec::TryGetError>`
  conversions for `TryAdvanceError` and `TryReadError`.
- Optional `allocator_api` feature (off by default; documented MSRV exception: requires Rust
  1.100+) adding fallible allocator-accepting conversions `Chunk::to_vec_in`,
  `Chunk::to_packvec_0_2_in`, and `Chunk::to_packvec_mut_0_2_in` (without breaking `dyn Chunk`
  object safety), and generalizing `ChunkMut` and `EmptyChunk` on `Box<T, A>` to any allocator `A`.
- Documented split allocation costs and out-of-memory abort behavior across `Chunk` methods and
  buffer implementations.

## 0.9.1 (Dec 19th, 2026)

### Added

- Optional `packvec_0_1` feature integrating [`packvec`](https://crates.io/crates/packvec) 0.1
  (read-only, matching `bytes_1` and `smol-bytes`): `Chunk`/`EmptyChunk` for `packvec::Vec<u8, S>`
  and `packvec::VecMut<u8, S>` across `core`, `alloc`, and `std` tiers; `Chunk` for
  `packvec::LocalVec<u8, S>` under `alloc`/`std`; `Chunk::to_packvec` (zero-copy for static and
  heap `packvec::Vec<u8, S>`) and `Chunk::to_packvec_mut` under `alloc`/`std`; and total
  `From<packvec::TryGetError>` conversions for `TryAdvanceError` and `TryReadError`.

## 0.9.0 (Oct 21st, 2026)

### Added

- Parallel optional `smol_bytes_02` support for `smol-bytes` 0.2, including
  `Chunk`/`EmptyChunk` implementations for its shared, compact, mutable, and
  core `Buffer` holders.
- Version-qualified `to_smol_bytes_02` and `to_smol_bytes_mut_02` conversions,
  so the 0.1 and 0.2 integrations can be enabled together without ambiguity.

### Changed

- Raised the MSRV to Rust 1.95 for `smol-bytes` 0.2 support.
- Added tag-gated crates.io publishing through GitHub OIDC with a protected
  environment and short-lived credentials.

## 0.8.0 (Jul 17th, 2026)

Renamed the crate from `bufkit` to `buffo`, bumped `varing` to `0.14`, added an
optional `smol-bytes` integration, and raised the MSRV to 1.85.

### Added

- Optional `smol_bytes_01` feature integrating
  [`smol-bytes`](https://crates.io/crates/smol-bytes), read-only like the
  `bytes_1` integration (owned buffers get `Chunk`, not `ChunkMut`): `Chunk`
  for `smol_bytes::Bytes`, `compact::Bytes`, `BytesMut`, and the inline
  `Buffer` (the latter usable even in `no_std` + no-alloc; its `Chunk` impl
  is pure-core); `to_smol_bytes`/`to_smol_bytes_mut` conversions; and
  `From<smol_bytes::TryGetError>` conversions. The UTF-8 types are
  intentionally not integrated — their invariant is incompatible with
  raw-byte `ChunkMut` access; reach the byte-level type via their
  `as_inner()`/`into_inner()`. Raises the MSRV to 1.85 (required by
  `smol-bytes`).

### Fixed (soundness / panic-freedom)

- The varint encoders (`put_varint`/`put_varint_at`/`write_varint`) now pre-flight
  `encoded_len()` and fail without calling `encode`, so a value that does not fit no
  longer partially overwrites the destination buffer on the error path (all-or-error).
- `Peeker`, `RefPeeker`, and `Putter` clamp the view end bound, so an out-of-range,
  inverted, or unbounded limit no longer makes `remaining()` over-report or
  `buffer()`/`buffer_mut()` panic inside the non-panicking (`_checked`/`try_*`) APIs.
- `From<bytes::TryGetError>` is now total instead of panicking in release inside
  error-conversion paths.

### Changed

- `io::ErrorKind` mapping is now variant-explicit and consistent across read and write
  (`OutOfBounds` -> `InvalidInput`, `InsufficientSpace` -> `WriteZero`).
- `try_peek_u8_at`/`try_peek_i8_at` report `InsufficientData` (not `OutOfBounds`) at
  `offset == len`, matching the other `*_at` methods.
- `OutOfBounds::excess()` saturates instead of overflowing.
- The untyped varint scan (`try_scan_varint`/`try_scan_varint_at`/`try_consume_varint`)
  is documented as a structural skip; it does not bound the value to a type width. Use
  the typed `read_varint`/`peek_varint` for type-bounded decoding.

### Added

- `DecodeVarintAtError::Overflow`, so the varint overflow signal is preserved rather
  than flattened into an opaque error.

### Fixed (build)

- Corrected the `bytes` dependency floor to `1.9` (`try_get_*`/`TryGetError`) and the
  `test_to_bytes` cfg gate (`--no-default-features --features bytes_1` now compiles).

## 0.5.1 (Aug 21st, 2025)

- Fix typo in README

## 0.5.0 (Aug 14th, 2025)

- Add consume and scan varint related methods for `ChunkExt`
- Change type of `requested` from `usize` to `NonZeroUsize`
- Bumpup `varing` to `0.10`
- Change feature `varing` to feature `varint`

## 0.4.0 (Aug 11st, 2025)

- Rename `buffo::{Buf, BufMut}` to `buffo::{Chunk, ChunkMut}` to avoid collisions with `bytes::{Buf, BufMut}`.

## 0.3.0 (Aug 8th, 2025)

- Add `RefPeeker`, `Peeker` and `Putter`

## 0.2.2 (Aug 6th, 2025)

- Add `WriteBuf` for convenient trait API design

## 0.2.0 (Aug 6th, 2025)

- Remove `BufMut` implementation for `BytesMut` and `Vec<u8>`
- Add `advance_mut` and `try_advance_mut` for `BufMut`
- Add `write_*` and `try_write_*` APIs

## 0.1.4 (Aug 5th, 2025)

- Add `buffer_from` and `buffer_from_checked`

## 0.1.3 (Aug 3rd, 2025)

- Change `requested: usize` to `requested: NonZeroUsize`

## 0.1.2 (Aug 2nd, 2025)

- Finish basic implementation
