//! Test-only custom allocators and per-thread global-allocator call tracking.
//!
//! Strictly for integration tests (`tests/packvec.rs`); library code under `src/` contains
//! zero `unsafe`.

#![allow(
  dead_code,
  reason = "helper items are used across cfg-gated test modules"
)]
#![allow(
  clippy::incompatible_msrv,
  reason = "optional allocator_api, packvec_0_2, and packvec_0_3 features are documented Rust 1.100 MSRV exceptions"
)]

use core::{
  alloc::{AllocError, Allocator, GlobalAlloc, Layout},
  cell::{Cell, RefCell},
  ptr::NonNull,
};
use std::alloc::System;

thread_local! {
  static GLOBAL_ALLOC_COUNT: Cell<usize> = const { Cell::new(0) };
  static GLOBAL_DEALLOC_COUNT: Cell<usize> = const { Cell::new(0) };
  static DEFAULT_ALLOC_REQUESTS: Cell<usize> = const { Cell::new(0) };
  static DEFAULT_ALLOC_LIVE_BLOCKS: Cell<usize> = const { Cell::new(0) };
}

/// Global allocator wrapper that counts calls per thread and delegates directly to `System`.
pub struct TrackingGlobal;

// SAFETY: Every method delegates directly to `std::alloc::System` with the caller's pointer and
// layout without unwinding. Per-thread counters use `try_with` so thread teardown is safe.
unsafe impl GlobalAlloc for TrackingGlobal {
  unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
    let _ = GLOBAL_ALLOC_COUNT.try_with(|c| c.set(c.get().wrapping_add(1)));
    // SAFETY: Caller upholds `GlobalAlloc::alloc` preconditions.
    unsafe { System.alloc(layout) }
  }

  unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
    let _ = GLOBAL_DEALLOC_COUNT.try_with(|c| c.set(c.get().wrapping_add(1)));
    // SAFETY: Caller upholds `GlobalAlloc::dealloc` preconditions.
    unsafe { System.dealloc(ptr, layout) };
  }

  unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
    let _ = GLOBAL_ALLOC_COUNT.try_with(|c| c.set(c.get().wrapping_add(1)));
    // SAFETY: Caller upholds `GlobalAlloc::alloc_zeroed` preconditions.
    unsafe { System.alloc_zeroed(layout) }
  }

  unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
    let _ = GLOBAL_ALLOC_COUNT.try_with(|c| c.set(c.get().wrapping_add(1)));
    // SAFETY: Caller upholds `GlobalAlloc::realloc` preconditions.
    unsafe { System.realloc(ptr, layout, new_size) }
  }
}

pub fn global_alloc_counts() -> (usize, usize) {
  (
    GLOBAL_ALLOC_COUNT.with(Cell::get),
    GLOBAL_DEALLOC_COUNT.with(Cell::get),
  )
}

/// Runs `f` and asserts that the current thread performed zero global allocations or
/// deallocations during `f`.
#[track_caller]
pub fn assert_zero_global_allocs<R>(f: impl FnOnce() -> R) -> R {
  let (allocs_before, deallocs_before) = global_alloc_counts();
  let out = f();
  let (allocs_after, deallocs_after) = global_alloc_counts();
  assert_eq!(
    allocs_after,
    allocs_before,
    "unexpected global allocations: {}",
    allocs_after.wrapping_sub(allocs_before)
  );
  assert_eq!(
    deallocs_after,
    deallocs_before,
    "unexpected global deallocations: {}",
    deallocs_after.wrapping_sub(deallocs_before)
  );
  out
}

const MAX_TRACKED_BLOCKS: usize = 256;

struct ArenaState {
  blocks: [Option<(usize, Layout)>; MAX_TRACKED_BLOCKS],
  live_blocks: usize,
  live_bytes: usize,
  requests: usize,
  refused_at: Option<usize>,
  max_live_bytes: Option<usize>,
  faults: usize,
}

/// Bounded, counting, refuse-nth test allocator backed by `System` with fixed inline bookkeeping
/// (never touches the global allocator itself).
///
/// Borrow as `&CountingArena` for a sized (`size_of::<&CountingArena>() == size_of::<usize>()`),
/// `Copy + Clone`, non-`Default` allocator.
pub struct CountingArena {
  state: RefCell<ArenaState>,
}

impl CountingArena {
  pub const fn new() -> Self {
    Self {
      state: RefCell::new(ArenaState {
        blocks: [None; MAX_TRACKED_BLOCKS],
        live_blocks: 0,
        live_bytes: 0,
        requests: 0,
        refused_at: None,
        max_live_bytes: None,
        faults: 0,
      }),
    }
  }

  /// Caps the total live bytes this arena will hand out simultaneously.
  pub fn set_max_live_bytes(&self, limit: Option<usize>) {
    self.state.borrow_mut().max_live_bytes = limit;
  }

  /// Refuses the request that arrives after `n` more requests (`Some(0)` refuses the very next).
  pub fn refuse_after(&self, n: Option<usize>) {
    let mut state = self.state.borrow_mut();
    state.refused_at = n.map(|offset| state.requests + offset);
  }

  pub fn requests(&self) -> usize {
    self.state.borrow().requests
  }

  pub fn live_blocks(&self) -> usize {
    self.state.borrow().live_blocks
  }

  pub fn live_bytes(&self) -> usize {
    self.state.borrow().live_bytes
  }

  /// Asserts that every allocated block was freed with its exact layout and no faults occurred.
  #[track_caller]
  pub fn assert_clean(&self) {
    let state = self.state.borrow();
    assert_eq!(
      state.faults, 0,
      "arena recorded {} deallocation faults",
      state.faults
    );
    assert_eq!(
      state.live_blocks, 0,
      "arena leaked {} blocks ({} bytes)",
      state.live_blocks, state.live_bytes
    );
    assert_eq!(
      state.live_bytes, 0,
      "arena leaked {} bytes",
      state.live_bytes
    );
  }

  /// Creates a non-`Clone`, non-`Default`, sized allocator handle backed by this arena.
  pub const fn single_use(&self) -> SingleUseAlloc<'_> {
    SingleUseAlloc {
      arena: self,
      _tag: 0xB0FF_0200,
    }
  }

  /// Exercises zero-sized and over-aligned layouts directly against this arena.
  pub fn verify_zst_and_large_alignment(&self) {
    let zst = Layout::from_size_align(0, 4096).unwrap();
    let ptr = self.allocate(zst).unwrap();
    assert_eq!(ptr.len(), 0);
    assert_eq!(ptr.cast::<u8>().addr().get() % 4096, 0);
    // SAFETY: `ptr` was returned by `self.allocate(zst)` with layout `zst`.
    unsafe { self.deallocate(ptr.cast(), zst) };

    let big = Layout::from_size_align(64, 4096).unwrap();
    let block = self.allocate(big).unwrap();
    assert_eq!(block.cast::<u8>().addr().get() % 4096, 0);
    assert_eq!(self.live_blocks(), 1);
    assert_eq!(self.live_bytes(), 64);
    // SAFETY: `block` was returned by `self.allocate(big)` with layout `big`.
    unsafe { self.deallocate(block.cast(), big) };
  }
}

// SAFETY: Delegates directly to `std::alloc::System` (which handles zero-sized layouts and
// arbitrary valid alignments), records every non-zero live block in fixed inline storage without
// unwinding, and passes matching pointers and layouts back to `System::deallocate`.
unsafe impl Allocator for CountingArena {
  fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
    let mut state = self.state.borrow_mut();
    let req = state.requests;
    state.requests += 1;
    if state.refused_at == Some(req) {
      return Err(AllocError);
    }
    if let Some(limit) = state.max_live_bytes {
      if state.live_bytes.saturating_add(layout.size()) > limit {
        return Err(AllocError);
      }
    }
    if layout.size() == 0 {
      return System.allocate(layout);
    }
    let Some(slot) = state.blocks.iter().position(Option::is_none) else {
      return Err(AllocError);
    };
    let block = System.allocate(layout)?;
    state.blocks[slot] = Some((block.addr().get(), layout));
    state.live_blocks += 1;
    state.live_bytes += layout.size();
    Ok(block)
  }

  unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
    if layout.size() == 0 {
      // SAFETY: Caller upholds `Allocator::deallocate` preconditions for this size-0 layout.
      unsafe { System.deallocate(ptr, layout) };
      return;
    }
    let mut state = self.state.borrow_mut();
    let addr = ptr.addr().get();
    if let Some(slot) = state
      .blocks
      .iter()
      .position(|entry| *entry == Some((addr, layout)))
    {
      state.blocks[slot] = None;
      state.live_blocks -= 1;
      state.live_bytes -= layout.size();
      // SAFETY: `System.allocate` produced `ptr` with this exact `layout`.
      unsafe { System.deallocate(ptr, layout) };
    } else {
      state.faults += 1;
    }
  }
}

/// A sized allocator backed by `&CountingArena` that implements neither `Clone` nor `Default`.
///
/// Used to prove that `Chunk` for `Vec`/`LocalVec`, `ChunkMut` for `Box`, and the `*_in`
/// conversion twins require only `A: Allocator`.
pub struct SingleUseAlloc<'a> {
  arena: &'a CountingArena,
  _tag: usize,
}

// SAFETY: Delegates directly to `CountingArena`'s `Allocator` implementation.
unsafe impl Allocator for SingleUseAlloc<'_> {
  fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
    self.arena.allocate(layout)
  }

  unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
    // SAFETY: Caller upholds `Allocator::deallocate` preconditions for `self.arena`.
    unsafe { self.arena.deallocate(ptr, layout) };
  }
}

/// A sized `Default + Clone` test allocator backed by `System` with per-thread counters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DefaultTestAlloc(usize);

impl DefaultTestAlloc {
  pub fn requests() -> usize {
    DEFAULT_ALLOC_REQUESTS.with(Cell::get)
  }

  pub fn live_blocks() -> usize {
    DEFAULT_ALLOC_LIVE_BLOCKS.with(Cell::get)
  }
}

// SAFETY: Delegates directly to `std::alloc::System` (handling zero-sized and arbitrarily aligned
// layouts) and updates per-thread `Cell` counters without unwinding.
unsafe impl Allocator for DefaultTestAlloc {
  fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
    DEFAULT_ALLOC_REQUESTS.with(|c| c.set(c.get() + 1));
    let block = System.allocate(layout)?;
    if layout.size() > 0 {
      DEFAULT_ALLOC_LIVE_BLOCKS.with(|c| c.set(c.get() + 1));
    }
    Ok(block)
  }

  unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
    if layout.size() > 0 {
      DEFAULT_ALLOC_LIVE_BLOCKS.with(|c| c.set(c.get() - 1));
    }
    // SAFETY: Caller passes the exact pointer and layout obtained from `allocate`.
    unsafe { System.deallocate(ptr, layout) };
  }
}
