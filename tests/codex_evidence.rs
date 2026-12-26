//! Evidence tests for Codex review `buffo/reviews/2026-12-26-codex.md` (findings #1–#10).
//!
//! Each test prints a single-line `EVIDENCE buffo#N: ...` summary and asserts the expected
//! contract so that a confirmed finding (`shown`) fails with a clear message and `not shown`
//! passes cleanly.
//!
//! Finding #5 (feature unification of core-only `buffo` with `varing/alloc`) is a compile-time
//! failure verified by a dedicated consumer crate in `.github/workflows/evidence.yml`.

#![allow(
  clippy::incompatible_msrv,
  reason = "evidence tests exercise optional packvec_0_2 and allocator_api features (Rust 1.100+)"
)]

#[cfg(all(
  feature = "packvec_0_2",
  feature = "allocator_api",
  any(feature = "std", feature = "alloc")
))]
#[path = "support/mod.rs"]
mod support;

#[cfg(all(
  feature = "packvec_0_2",
  feature = "allocator_api",
  any(feature = "std", feature = "alloc")
))]
#[global_allocator]
static TRACKING_GLOBAL: support::TrackingGlobal = support::TrackingGlobal;

/// Finding #1 [high]: A successful `try_freeze` on a two-word `Global` buffer still allocates
/// on `Global` during its first interior `Chunk::try_split_to` (so refused memory would abort).
#[cfg(all(
  feature = "packvec_0_2",
  feature = "allocator_api",
  any(feature = "std", feature = "alloc"),
  target_pointer_width = "64"
))]
#[test]
fn evidence_buffo_1_try_freeze_two_word_then_try_split_to_allocates() {
  use buffo::Chunk;
  use packvec_0_2::BytesMutN;

  let buf = BytesMutN::<16>::zeroed(64);
  let mut frozen = buf.try_freeze().expect("two-word full buffer freezes");

  let (allocs_before, _) = support::global_alloc_counts();
  let head = Chunk::try_split_to(&mut frozen, 1).expect("in-bounds split_to");
  let (allocs_after, _) = support::global_alloc_counts();
  let allocs = allocs_after.wrapping_sub(allocs_before);
  assert_eq!(head.buffer().len(), 1);
  assert_eq!(frozen.buffer().len(), 63);

  eprintln!(
    "EVIDENCE buffo#1: BytesMutN::<16>::zeroed(64).try_freeze() then Chunk::try_split_to(1) performed {allocs} Global allocation(s) (expected 0)"
  );
  assert_eq!(
    allocs, 0,
    "expected 0 Global allocations on Chunk::try_split_to after successful try_freeze, observed {allocs}"
  );
}

/// Finding #2 [high]: `Chunk::to_packvec_0_2` on an exact-capacity adopted `Vec` over a ZST,
/// drop-free non-`Global` allocator calls `self.clone()`, promoting via the source allocator `A`
/// before copying into `Global`.
#[cfg(all(
  feature = "packvec_0_2",
  feature = "allocator_api",
  any(feature = "std", feature = "alloc")
))]
#[test]
fn evidence_buffo_2_to_packvec_0_2_allocates_from_source_allocator() {
  use buffo::Chunk;
  use core::{
    alloc::{AllocError, Allocator, Layout},
    ptr::NonNull,
    sync::atomic::{AtomicUsize, Ordering},
  };
  use packvec_0_2::Bytes;
  use std::alloc::System;

  static ZST_REQUESTS: AtomicUsize = AtomicUsize::new(0);
  static ZST_LIVE: AtomicUsize = AtomicUsize::new(0);

  #[derive(Clone, Copy, Default)]
  struct CountingZstAlloc;

  const _: () = {
    assert!(core::mem::size_of::<CountingZstAlloc>() == 0);
    assert!(!core::mem::needs_drop::<CountingZstAlloc>());
  };

  // SAFETY: Delegates directly to `std::alloc::System` (without touching `Global`) and updates
  // atomic counters without unwinding.
  unsafe impl Allocator for CountingZstAlloc {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
      ZST_REQUESTS.fetch_add(1, Ordering::SeqCst);
      let block = System.allocate(layout)?;
      if layout.size() > 0 {
        ZST_LIVE.fetch_add(1, Ordering::SeqCst);
      }
      Ok(block)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
      if layout.size() > 0 {
        ZST_LIVE.fetch_sub(1, Ordering::SeqCst);
      }
      // SAFETY: Caller passes the exact pointer and layout obtained from `allocate`.
      unsafe { System.deallocate(ptr, layout) };
    }
  }

  let mut v = std::vec::Vec::new_in(CountingZstAlloc);
  v.try_reserve_exact(64).expect("exact reserve");
  v.resize(64, 0xAB);
  assert_eq!(v.len(), v.capacity());

  let b: Bytes<CountingZstAlloc> = Bytes::from(v);
  ZST_REQUESTS.store(0, Ordering::SeqCst);
  let (global_before, _) = support::global_alloc_counts();
  let copied = Chunk::to_packvec_0_2(&b);
  let (global_after, _) = support::global_alloc_counts();
  let source_allocs = ZST_REQUESTS.load(Ordering::SeqCst);
  let global_allocs = global_after.wrapping_sub(global_before);
  assert_eq!(copied.as_slice(), &[0xAB; 64]);
  drop((copied, b));
  assert_eq!(ZST_LIVE.load(Ordering::SeqCst), 0);

  eprintln!(
    "EVIDENCE buffo#2: Chunk::to_packvec_0_2 on exact-capacity Bytes<CountingZstAlloc> made {source_allocs} request(s) to source allocator A and {global_allocs} Global allocation(s) (expected 0 requests to A)"
  );
  assert_eq!(
    source_allocs, 0,
    "expected 0 requests to source allocator A during Chunk::to_packvec_0_2, observed {source_allocs}"
  );
}

/// Finding #3 [medium]: On 32-bit targets, splitting a 65,536-byte `LocalVec::from_rc` at 32,768
/// overflows compact counts in both halves, allocating two separate metadata `Rc` owners
/// (`Rc::strong_count == 3` instead of `2`).
#[cfg(all(
  feature = "packvec_0_2",
  any(feature = "std", feature = "alloc"),
  target_pointer_width = "32"
))]
#[test]
fn evidence_buffo_3_local_vec_split_32bit_allocates_two_metadata_owners() {
  use buffo::Chunk;
  use packvec_0_2::LocalVec;
  use std::rc::Rc;

  let rc: Rc<[u8]> = Rc::from(vec![0xCDu8; 65_536]);
  let mut left = LocalVec::from_rc(rc.clone());
  let right = Chunk::split_off(&mut left, 32_768);
  let strong_count = Rc::strong_count(&rc);
  assert_eq!(left.remaining(), 32_768);
  assert_eq!(right.remaining(), 32_768);

  eprintln!(
    "EVIDENCE buffo#3: 32-bit LocalVec::from_rc(65536) split_off(32768) left Rc::strong_count == {strong_count} (expected 2 for one shared metadata owner)"
  );
  assert_eq!(
    strong_count, 2,
    "expected Rc::strong_count == 2 (one shared metadata owner), observed {strong_count}"
  );
  drop((left, right, rc));
}

/// Finding #4 [medium]: When `BytesMut`'s allocator panics during `Clone` inside
/// `Peeker::try_split_to` (or `try_split_off`), `Peeker` has already mutated its cursor/bounds
/// and loses bytes after unwinding and calling `reset()`.
#[cfg(all(
  feature = "packvec_0_2",
  feature = "allocator_api",
  any(feature = "std", feature = "alloc")
))]
#[test]
fn evidence_buffo_4_panicking_allocator_clone_leaves_peeker_partially_split() {
  use buffo::{Chunk, Peeker};
  use core::{
    alloc::{AllocError, Allocator, Layout},
    ptr::NonNull,
    sync::atomic::{AtomicBool, Ordering},
  };
  use packvec_0_2::BytesMut;
  use std::{alloc::System, panic::AssertUnwindSafe, sync::Arc};

  struct PanicNextCloneAlloc {
    panic_next: Arc<AtomicBool>,
  }

  impl Clone for PanicNextCloneAlloc {
    fn clone(&self) -> Self {
      if self.panic_next.swap(false, Ordering::SeqCst) {
        panic!("injected allocator clone panic");
      }
      Self {
        panic_next: self.panic_next.clone(),
      }
    }
  }

  // SAFETY: Delegates directly to `std::alloc::System`.
  unsafe impl Allocator for PanicNextCloneAlloc {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
      System.allocate(layout)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
      // SAFETY: Caller passes the exact pointer and layout obtained from `allocate`.
      unsafe { System.deallocate(ptr, layout) };
    }
  }

  let flag = Arc::new(AtomicBool::new(false));
  let buf = BytesMut::zeroed_in(
    4,
    PanicNextCloneAlloc {
      panic_next: flag.clone(),
    },
  );
  let mut p = Peeker::new(buf);
  flag.store(true, Ordering::SeqCst);

  let caught = std::panic::catch_unwind(AssertUnwindSafe(|| {
    let _ = Chunk::try_split_to(&mut p, 2);
  }));
  assert!(caught.is_err(), "expected allocator clone panic");
  p.reset();
  let remaining_after_reset = p.remaining();

  eprintln!(
    "EVIDENCE buffo#4: after catching unwind from Peeker::try_split_to(2) on 4-byte buffer, p.reset(); p.remaining() == {remaining_after_reset} (expected 4)"
  );
  assert_eq!(
    remaining_after_reset, 4,
    "expected Peeker to retain all 4 bytes after failed try_split_to unwind + reset, observed {remaining_after_reset}"
  );
}

/// Finding #6 [medium]: Varint preflight does not preserve an untouched destination buffer when
/// a custom `Varint::encode` writes a byte and then returns `EncodeVarintError::other(...)`.
#[test]
fn evidence_buffo_6_varint_encode_error_clobbers_destination() {
  use buffo::{
    error::{DecodeVarintError, EncodeVarintError},
    ChunkMut, ChunkMutExt, Varint,
  };
  use core::num::NonZeroUsize;

  struct FailingVarint;

  impl Varint for FailingVarint {
    const MIN_ENCODED_LEN: NonZeroUsize = NonZeroUsize::new(2).unwrap();
    const MAX_ENCODED_LEN: NonZeroUsize = NonZeroUsize::new(2).unwrap();

    fn encoded_len(&self) -> NonZeroUsize {
      NonZeroUsize::new(2).unwrap()
    }

    fn encode(&self, buf: &mut [u8]) -> Result<NonZeroUsize, EncodeVarintError> {
      buf[0] = 0xAA;
      Err(EncodeVarintError::other("failed"))
    }

    fn decode(_buf: &[u8]) -> Result<(NonZeroUsize, Self), DecodeVarintError> {
      Err(DecodeVarintError::other("unimplemented"))
    }
  }

  // write_varint
  let mut dst_write = [0x55u8; 2];
  let mut slice_w = &mut dst_write[..];
  let err_w = slice_w.write_varint(&FailingVarint).unwrap_err();
  let rem_w = slice_w.remaining_mut();

  // put_varint
  let mut dst_put = [0x55u8; 2];
  let mut slice_p = &mut dst_put[..];
  let err_p = slice_p.put_varint(&FailingVarint).unwrap_err();
  let rem_p = slice_p.remaining_mut();

  // put_varint_at
  let mut dst_put_at = [0x55u8; 2];
  let mut slice_pa = &mut dst_put_at[..];
  let err_pa = slice_pa.put_varint_at(&FailingVarint, 0).unwrap_err();
  let rem_pa = slice_pa.remaining_mut();

  assert_eq!((rem_w, rem_p, rem_pa), (2, 2, 2));
  let _ = (err_w, err_p, err_pa);

  eprintln!(
    "EVIDENCE buffo#6: after Varint::encode error, dst_write={dst_write:#04x?}, dst_put={dst_put:#04x?}, dst_put_at={dst_put_at:#04x?} (expected all [0x55, 0x55])"
  );
  assert_eq!(
    (dst_write, dst_put, dst_put_at),
    ([0x55, 0x55], [0x55, 0x55], [0x55, 0x55]),
    "expected destination buffers untouched on Varint::encode error"
  );
}

/// Finding #7 [low]: `try_segment(usize::MAX..=usize::MAX)` on a 1-byte slice loses the inclusive
/// endpoint's extra byte during normalization, reporting `requested() == 0` and
/// `overflow() == usize::MAX - 1` instead of `1` and `usize::MAX`.
#[test]
fn evidence_buffo_7_try_segment_inclusive_max_counts() {
  use buffo::Chunk;

  let data = [1u8];
  let slice = &data[..];
  let err = slice
    .try_segment(usize::MAX..=usize::MAX)
    .expect_err("usize::MAX..=usize::MAX must fail on 1-byte slice");
  let requested = err.requested();
  let overflow = err.overflow();

  eprintln!(
    "EVIDENCE buffo#7: try_segment(usize::MAX..=usize::MAX) on 1-byte slice gave requested={requested}, overflow={overflow} (expected requested=1, overflow={})",
    usize::MAX
  );
  assert_eq!(
    (requested, overflow),
    (1, usize::MAX),
    "expected requested=1 and overflow=usize::MAX, observed requested={requested}, overflow={overflow}"
  );
}

/// Finding #8 [low]: `Chunk::advance` on an exact-capacity adopted `packvec_0_2::Bytes` stores
/// the hidden prefix in the descriptor and allocates nothing; promotion happens later on `segment`.
#[cfg(all(
  feature = "packvec_0_2",
  feature = "allocator_api",
  any(feature = "std", feature = "alloc")
))]
#[test]
fn evidence_buffo_8_advance_adopted_vec_does_not_promote_until_segment() {
  use buffo::Chunk;
  use packvec_0_2::Bytes;

  let mut v = Vec::new();
  v.try_reserve_exact(64).expect("exact reserve");
  v.resize(64, 0u8);
  assert_eq!(v.len(), v.capacity());
  let mut b = Bytes::from(v);

  let (g0, _) = support::global_alloc_counts();
  Chunk::advance(&mut b, 1);
  let (g1, _) = support::global_alloc_counts();
  let seg = Chunk::segment(&b, ..1);
  let (g2, _) = support::global_alloc_counts();
  let advance_allocs = g1.wrapping_sub(g0);
  let segment_allocs = g2.wrapping_sub(g1);
  assert_eq!(seg.buffer().len(), 1);
  drop((seg, b));

  eprintln!(
    "EVIDENCE buffo#8: exact-capacity Bytes::from(vec![0; 64]) -> advance(1) made {advance_allocs} Global alloc(s), then segment(..1) made {segment_allocs} Global alloc(s) (doc claims first advance promotes)"
  );
  assert!(
    advance_allocs > 0 && segment_allocs == 0,
    "expected first advance to promote (advance_allocs > 0, segment_allocs == 0) per impl doc, observed advance_allocs={advance_allocs}, segment_allocs={segment_allocs}"
  );
}

/// Finding #9 [low]: `Chunk::to_packvec_0_2` copies rather than shares heap storage for
/// `packvec_0_2::BytesMut` and `packvec_0_2::LocalVec` (only immutable `Vec` overrides it).
#[cfg(all(feature = "packvec_0_2", any(feature = "std", feature = "alloc")))]
#[test]
fn evidence_buffo_9_to_packvec_0_2_copies_bytes_mut_and_local_vec() {
  use buffo::Chunk;
  use packvec_0_2::{BytesMut, LocalVec};
  use std::rc::Rc;

  let bm = BytesMut::zeroed(64);
  let bm_conv = Chunk::to_packvec_0_2(&bm);
  let bm_shared = core::ptr::eq(bm.as_ptr(), bm_conv.as_ptr());

  let lv = LocalVec::from_rc(Rc::from(vec![0x42u8; 64]));
  let lv_conv = Chunk::to_packvec_0_2(&lv);
  let lv_shared = core::ptr::eq(lv.as_slice().as_ptr(), lv_conv.as_ptr());

  eprintln!(
    "EVIDENCE buffo#9: to_packvec_0_2 pointer sharing: BytesMut shared={bm_shared}, LocalVec shared={lv_shared} (expected true per broad 'packvec 0.2' doc claim)"
  );
  assert!(
    bm_shared && lv_shared,
    "expected heap sharing for BytesMut and LocalVec per doc claim, observed BytesMut shared={bm_shared}, LocalVec shared={lv_shared}"
  );
}

/// Finding #10 [low]: `Chunk::truncate(&mut b, 0)` on the last `packvec_0_2::Bytes::from_owner`
/// invokes the owner's `Drop` and propagates a panic despite documenting "will never panic".
#[cfg(all(feature = "packvec_0_2", any(feature = "std", feature = "alloc")))]
#[test]
fn evidence_buffo_10_truncate_to_zero_propagates_owner_drop_panic() {
  use buffo::Chunk;
  use packvec_0_2::Bytes;
  use std::panic::AssertUnwindSafe;

  struct PanicOnDrop([u8; 4]);

  impl AsRef<[u8]> for PanicOnDrop {
    fn as_ref(&self) -> &[u8] {
      &self.0
    }
  }

  impl Drop for PanicOnDrop {
    fn drop(&mut self) {
      panic!("owner destructor panic");
    }
  }

  let mut b = Bytes::from_owner(PanicOnDrop([1, 2, 3, 4]));
  let result = std::panic::catch_unwind(AssertUnwindSafe(|| {
    Chunk::truncate(&mut b, 0);
  }));
  let panicked = result.is_err();

  eprintln!(
    "EVIDENCE buffo#10: Chunk::truncate(&mut b, 0) on sole Bytes::from_owner with panicking Drop panicked={panicked} (expected false per 'will never panic' doc)"
  );
  assert!(
    !panicked,
    "expected Chunk::truncate(0) never to panic, but owner Drop panic propagated"
  );
}
