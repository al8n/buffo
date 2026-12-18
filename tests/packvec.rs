// Integration tests for the optional `packvec` 0.1 integration, covering the core,
// alloc, and std feature tiers and coexistence with other optional buffer features.

#[cfg(feature = "packvec_0_1")]
mod packvec_core_tests {
  use buffo::{Chunk, ChunkExt, EmptyChunk, Peeker, RefPeeker};
  use packvec_0_1::{typenum::U0, Bytes, BytesMut, BytesMutN, BytesN, Vec, VecMut};

  pub(super) fn assert_fixed_reads<C: Chunk>(mut make: impl FnMut(&[u8]) -> C) {
    // u8 / i8
    let mut buf = make(&[0xAB, 0x80]);
    assert_eq!(buf.read_u8(), 0xAB);
    assert_eq!(buf.read_i8(), -128);
    assert_eq!(buf.read_u8_checked(), None);
    assert_eq!(buf.read_i8_checked(), None);
    let err = buf.try_read_u8().unwrap_err();
    assert_eq!(err.requested().get(), 1);
    assert_eq!(err.available(), 0);
    let err = buf.try_read_i8().unwrap_err();
    assert_eq!(err.requested().get(), 1);
    assert_eq!(err.available(), 0);

    let mut buf = make(&[0x12, 0xFE]);
    assert_eq!(buf.read_u8_checked(), Some(0x12));
    assert_eq!(buf.try_read_i8(), Ok(-2));
    assert_eq!(buf.remaining(), 0);

    let mut buf = make(&[0x7F, 0x81]);
    assert_eq!(buf.try_read_u8(), Ok(0x7F));
    assert_eq!(buf.read_i8_checked(), Some(-127));
    assert_eq!(buf.remaining(), 0);

    // u16 / i16
    let sample2 = [0x12u8, 0x34];
    let mut buf = make(&sample2);
    assert_eq!(buf.read_u16_le(), u16::from_le_bytes(sample2));
    let mut buf = make(&sample2);
    assert_eq!(buf.read_u16_le_checked(), Some(u16::from_le_bytes(sample2)));
    let mut buf = make(&sample2);
    assert_eq!(buf.try_read_u16_le(), Ok(u16::from_le_bytes(sample2)));
    let mut buf = make(&sample2);
    assert_eq!(buf.read_u16_be(), u16::from_be_bytes(sample2));
    let mut buf = make(&sample2);
    assert_eq!(buf.read_u16_be_checked(), Some(u16::from_be_bytes(sample2)));
    let mut buf = make(&sample2);
    assert_eq!(buf.try_read_u16_be(), Ok(u16::from_be_bytes(sample2)));
    let mut buf = make(&sample2);
    assert_eq!(buf.read_u16_ne(), u16::from_ne_bytes(sample2));
    let mut buf = make(&sample2);
    assert_eq!(buf.read_u16_ne_checked(), Some(u16::from_ne_bytes(sample2)));
    let mut buf = make(&sample2);
    assert_eq!(buf.try_read_u16_ne(), Ok(u16::from_ne_bytes(sample2)));

    let mut buf = make(&sample2);
    assert_eq!(buf.read_i16_le(), i16::from_le_bytes(sample2));
    let mut buf = make(&sample2);
    assert_eq!(buf.read_i16_le_checked(), Some(i16::from_le_bytes(sample2)));
    let mut buf = make(&sample2);
    assert_eq!(buf.try_read_i16_le(), Ok(i16::from_le_bytes(sample2)));
    let mut buf = make(&sample2);
    assert_eq!(buf.read_i16_be(), i16::from_be_bytes(sample2));
    let mut buf = make(&sample2);
    assert_eq!(buf.read_i16_be_checked(), Some(i16::from_be_bytes(sample2)));
    let mut buf = make(&sample2);
    assert_eq!(buf.try_read_i16_be(), Ok(i16::from_be_bytes(sample2)));
    let mut buf = make(&sample2);
    assert_eq!(buf.read_i16_ne(), i16::from_ne_bytes(sample2));
    let mut buf = make(&sample2);
    assert_eq!(buf.read_i16_ne_checked(), Some(i16::from_ne_bytes(sample2)));
    let mut buf = make(&sample2);
    assert_eq!(buf.try_read_i16_ne(), Ok(i16::from_ne_bytes(sample2)));

    // u32 / i32 / f32
    let sample4 = [0x00u8, 0x00, 0x80, 0x3F];
    let mut buf = make(&sample4);
    assert_eq!(buf.read_u32_le(), u32::from_le_bytes(sample4));
    let mut buf = make(&sample4);
    assert_eq!(buf.read_u32_le_checked(), Some(u32::from_le_bytes(sample4)));
    let mut buf = make(&sample4);
    assert_eq!(buf.try_read_u32_le(), Ok(u32::from_le_bytes(sample4)));
    let mut buf = make(&sample4);
    assert_eq!(buf.read_u32_be(), u32::from_be_bytes(sample4));
    let mut buf = make(&sample4);
    assert_eq!(buf.read_u32_be_checked(), Some(u32::from_be_bytes(sample4)));
    let mut buf = make(&sample4);
    assert_eq!(buf.try_read_u32_be(), Ok(u32::from_be_bytes(sample4)));
    let mut buf = make(&sample4);
    assert_eq!(buf.read_u32_ne(), u32::from_ne_bytes(sample4));
    let mut buf = make(&sample4);
    assert_eq!(buf.read_u32_ne_checked(), Some(u32::from_ne_bytes(sample4)));
    let mut buf = make(&sample4);
    assert_eq!(buf.try_read_u32_ne(), Ok(u32::from_ne_bytes(sample4)));

    let mut buf = make(&sample4);
    assert_eq!(buf.read_i32_le(), i32::from_le_bytes(sample4));
    let mut buf = make(&sample4);
    assert_eq!(buf.read_i32_le_checked(), Some(i32::from_le_bytes(sample4)));
    let mut buf = make(&sample4);
    assert_eq!(buf.try_read_i32_le(), Ok(i32::from_le_bytes(sample4)));
    let mut buf = make(&sample4);
    assert_eq!(buf.read_i32_be(), i32::from_be_bytes(sample4));
    let mut buf = make(&sample4);
    assert_eq!(buf.read_i32_be_checked(), Some(i32::from_be_bytes(sample4)));
    let mut buf = make(&sample4);
    assert_eq!(buf.try_read_i32_be(), Ok(i32::from_be_bytes(sample4)));
    let mut buf = make(&sample4);
    assert_eq!(buf.read_i32_ne(), i32::from_ne_bytes(sample4));
    let mut buf = make(&sample4);
    assert_eq!(buf.read_i32_ne_checked(), Some(i32::from_ne_bytes(sample4)));
    let mut buf = make(&sample4);
    assert_eq!(buf.try_read_i32_ne(), Ok(i32::from_ne_bytes(sample4)));

    let mut buf = make(&sample4);
    assert_eq!(
      buf.read_f32_le().to_bits(),
      f32::from_le_bytes(sample4).to_bits()
    );
    let mut buf = make(&sample4);
    assert_eq!(
      buf.read_f32_le_checked().map(f32::to_bits),
      Some(f32::from_le_bytes(sample4).to_bits())
    );
    let mut buf = make(&sample4);
    assert_eq!(
      buf.try_read_f32_le().map(f32::to_bits),
      Ok(f32::from_le_bytes(sample4).to_bits())
    );
    let mut buf = make(&sample4);
    assert_eq!(
      buf.read_f32_be().to_bits(),
      f32::from_be_bytes(sample4).to_bits()
    );
    let mut buf = make(&sample4);
    assert_eq!(
      buf.read_f32_be_checked().map(f32::to_bits),
      Some(f32::from_be_bytes(sample4).to_bits())
    );
    let mut buf = make(&sample4);
    assert_eq!(
      buf.try_read_f32_be().map(f32::to_bits),
      Ok(f32::from_be_bytes(sample4).to_bits())
    );
    let mut buf = make(&sample4);
    assert_eq!(
      buf.read_f32_ne().to_bits(),
      f32::from_ne_bytes(sample4).to_bits()
    );
    let mut buf = make(&sample4);
    assert_eq!(
      buf.read_f32_ne_checked().map(f32::to_bits),
      Some(f32::from_ne_bytes(sample4).to_bits())
    );
    let mut buf = make(&sample4);
    assert_eq!(
      buf.try_read_f32_ne().map(f32::to_bits),
      Ok(f32::from_ne_bytes(sample4).to_bits())
    );

    // u64 / i64 / f64
    let sample8 = [0x00u8, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF0, 0x3F];
    let mut buf = make(&sample8);
    assert_eq!(buf.read_u64_le(), u64::from_le_bytes(sample8));
    let mut buf = make(&sample8);
    assert_eq!(buf.read_u64_le_checked(), Some(u64::from_le_bytes(sample8)));
    let mut buf = make(&sample8);
    assert_eq!(buf.try_read_u64_le(), Ok(u64::from_le_bytes(sample8)));
    let mut buf = make(&sample8);
    assert_eq!(buf.read_u64_be(), u64::from_be_bytes(sample8));
    let mut buf = make(&sample8);
    assert_eq!(buf.read_u64_be_checked(), Some(u64::from_be_bytes(sample8)));
    let mut buf = make(&sample8);
    assert_eq!(buf.try_read_u64_be(), Ok(u64::from_be_bytes(sample8)));
    let mut buf = make(&sample8);
    assert_eq!(buf.read_u64_ne(), u64::from_ne_bytes(sample8));
    let mut buf = make(&sample8);
    assert_eq!(buf.read_u64_ne_checked(), Some(u64::from_ne_bytes(sample8)));
    let mut buf = make(&sample8);
    assert_eq!(buf.try_read_u64_ne(), Ok(u64::from_ne_bytes(sample8)));

    let mut buf = make(&sample8);
    assert_eq!(buf.read_i64_le(), i64::from_le_bytes(sample8));
    let mut buf = make(&sample8);
    assert_eq!(buf.read_i64_le_checked(), Some(i64::from_le_bytes(sample8)));
    let mut buf = make(&sample8);
    assert_eq!(buf.try_read_i64_le(), Ok(i64::from_le_bytes(sample8)));
    let mut buf = make(&sample8);
    assert_eq!(buf.read_i64_be(), i64::from_be_bytes(sample8));
    let mut buf = make(&sample8);
    assert_eq!(buf.read_i64_be_checked(), Some(i64::from_be_bytes(sample8)));
    let mut buf = make(&sample8);
    assert_eq!(buf.try_read_i64_be(), Ok(i64::from_be_bytes(sample8)));
    let mut buf = make(&sample8);
    assert_eq!(buf.read_i64_ne(), i64::from_ne_bytes(sample8));
    let mut buf = make(&sample8);
    assert_eq!(buf.read_i64_ne_checked(), Some(i64::from_ne_bytes(sample8)));
    let mut buf = make(&sample8);
    assert_eq!(buf.try_read_i64_ne(), Ok(i64::from_ne_bytes(sample8)));

    let mut buf = make(&sample8);
    assert_eq!(
      buf.read_f64_le().to_bits(),
      f64::from_le_bytes(sample8).to_bits()
    );
    let mut buf = make(&sample8);
    assert_eq!(
      buf.read_f64_le_checked().map(f64::to_bits),
      Some(f64::from_le_bytes(sample8).to_bits())
    );
    let mut buf = make(&sample8);
    assert_eq!(
      buf.try_read_f64_le().map(f64::to_bits),
      Ok(f64::from_le_bytes(sample8).to_bits())
    );
    let mut buf = make(&sample8);
    assert_eq!(
      buf.read_f64_be().to_bits(),
      f64::from_be_bytes(sample8).to_bits()
    );
    let mut buf = make(&sample8);
    assert_eq!(
      buf.read_f64_be_checked().map(f64::to_bits),
      Some(f64::from_be_bytes(sample8).to_bits())
    );
    let mut buf = make(&sample8);
    assert_eq!(
      buf.try_read_f64_be().map(f64::to_bits),
      Ok(f64::from_be_bytes(sample8).to_bits())
    );
    let mut buf = make(&sample8);
    assert_eq!(
      buf.read_f64_ne().to_bits(),
      f64::from_ne_bytes(sample8).to_bits()
    );
    let mut buf = make(&sample8);
    assert_eq!(
      buf.read_f64_ne_checked().map(f64::to_bits),
      Some(f64::from_ne_bytes(sample8).to_bits())
    );
    let mut buf = make(&sample8);
    assert_eq!(
      buf.try_read_f64_ne().map(f64::to_bits),
      Ok(f64::from_ne_bytes(sample8).to_bits())
    );

    // u128 / i128
    let sample16 = [
      0x01u8, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
      0x10,
    ];
    let mut buf = make(&sample16);
    assert_eq!(buf.read_u128_le(), u128::from_le_bytes(sample16));
    let mut buf = make(&sample16);
    assert_eq!(
      buf.read_u128_le_checked(),
      Some(u128::from_le_bytes(sample16))
    );
    let mut buf = make(&sample16);
    assert_eq!(buf.try_read_u128_le(), Ok(u128::from_le_bytes(sample16)));
    let mut buf = make(&sample16);
    assert_eq!(buf.read_u128_be(), u128::from_be_bytes(sample16));
    let mut buf = make(&sample16);
    assert_eq!(
      buf.read_u128_be_checked(),
      Some(u128::from_be_bytes(sample16))
    );
    let mut buf = make(&sample16);
    assert_eq!(buf.try_read_u128_be(), Ok(u128::from_be_bytes(sample16)));
    let mut buf = make(&sample16);
    assert_eq!(buf.read_u128_ne(), u128::from_ne_bytes(sample16));
    let mut buf = make(&sample16);
    assert_eq!(
      buf.read_u128_ne_checked(),
      Some(u128::from_ne_bytes(sample16))
    );
    let mut buf = make(&sample16);
    assert_eq!(buf.try_read_u128_ne(), Ok(u128::from_ne_bytes(sample16)));

    let mut buf = make(&sample16);
    assert_eq!(buf.read_i128_le(), i128::from_le_bytes(sample16));
    let mut buf = make(&sample16);
    assert_eq!(
      buf.read_i128_le_checked(),
      Some(i128::from_le_bytes(sample16))
    );
    let mut buf = make(&sample16);
    assert_eq!(buf.try_read_i128_le(), Ok(i128::from_le_bytes(sample16)));
    let mut buf = make(&sample16);
    assert_eq!(buf.read_i128_be(), i128::from_be_bytes(sample16));
    let mut buf = make(&sample16);
    assert_eq!(
      buf.read_i128_be_checked(),
      Some(i128::from_be_bytes(sample16))
    );
    let mut buf = make(&sample16);
    assert_eq!(buf.try_read_i128_be(), Ok(i128::from_be_bytes(sample16)));
    let mut buf = make(&sample16);
    assert_eq!(buf.read_i128_ne(), i128::from_ne_bytes(sample16));
    let mut buf = make(&sample16);
    assert_eq!(
      buf.read_i128_ne_checked(),
      Some(i128::from_ne_bytes(sample16))
    );
    let mut buf = make(&sample16);
    assert_eq!(buf.try_read_i128_ne(), Ok(i128::from_ne_bytes(sample16)));

    // Underflow is atomic: cursor stays untouched across every failure mode.
    let mut short = make(&[0xAA]);
    assert_eq!(short.read_u16_le_checked(), None);
    let err = short.try_read_u16_be().unwrap_err();
    assert_eq!(err.requested().get(), 2);
    assert_eq!(err.available(), 1);
    let err = short.try_read_u64_le().unwrap_err();
    assert_eq!(err.requested().get(), 8);
    assert_eq!(err.available(), 1);
    let err = short.try_read_u128_be().unwrap_err();
    assert_eq!(err.requested().get(), 16);
    assert_eq!(err.available(), 1);
    assert_eq!(short.buffer(), &[0xAA]);
  }

  #[test]
  fn bytes_fixed_reads_core() {
    // 64-byte inline budget fits 16-byte reads inline even on 32-bit targets in pure core.
    assert_fixed_reads(|src| BytesN::<64>::try_from_slice(src).unwrap());
    assert_fixed_reads(|src| BytesMutN::<64>::try_from_slice(src).unwrap());
  }

  #[test]
  fn static_vec_and_empty_core() {
    let base = Bytes::from_static(b"hello world");
    assert_eq!(base.remaining(), 11);
    assert!(base.has_remaining());
    assert_eq!(base.buffer(), b"hello world");
    assert_eq!(base.segment(0..5).buffer(), b"hello");
    assert_eq!(base.segment(6..11).buffer(), b"world");

    let mut left = base.clone();
    let tail = left.split_off(5);
    assert_eq!(left.buffer(), b"hello");
    assert_eq!(tail.buffer(), b" world");

    let mut right = base.clone();
    let head = right.split_to(5);
    assert_eq!(head.buffer(), b"hello");
    assert_eq!(right.buffer(), b" world");

    let mut trunc = base.clone();
    trunc.advance(2);
    trunc.truncate(4);
    assert_eq!(trunc.buffer(), b"llo ");
    trunc.truncate(100);
    assert_eq!(trunc.remaining(), 4);

    let empty = <Bytes as EmptyChunk>::empty();
    assert_eq!(empty.remaining(), 0);
    assert!(!empty.has_remaining());

    let empty_zero = <Vec<u8, U0> as EmptyChunk>::empty();
    assert_eq!(empty_zero.remaining(), 0);
    assert!(!empty_zero.has_remaining());

    let empty_mut = <BytesMut as EmptyChunk>::empty();
    assert_eq!(empty_mut.remaining(), 0);
    assert!(!empty_mut.has_remaining());

    let empty_mut_zero = <VecMut<u8, U0> as EmptyChunk>::empty();
    assert_eq!(empty_mut_zero.remaining(), 0);
    assert!(!empty_mut_zero.has_remaining());
  }

  #[test]
  fn bytes_ext_arrays_varint_and_peeker_core() {
    let mut buf = Bytes::from_static(&[0x96, 0x01, 10, 20, 30, 40]);
    let (len, val) = buf.peek_varint::<u32>().unwrap();
    assert_eq!((len.get(), val), (2, 150));
    assert_eq!(buf.remaining(), 6);

    let (len, val) = buf.read_varint::<u32>().unwrap();
    assert_eq!((len.get(), val), (2, 150));
    assert_eq!(buf.remaining(), 4);

    let arr: [u8; 3] = buf.read_array();
    assert_eq!(arr, [10, 20, 30]);
    assert_eq!(buf.buffer(), &[40]);

    let src = BytesMut::try_from_slice(&[1, 2, 3, 4]).unwrap();
    let mut ref_peeker = RefPeeker::new(&src);
    assert_eq!(ref_peeker.read_u16_be(), 0x0102);
    assert_eq!(ref_peeker.buffer(), &[3, 4]);
    assert_eq!(src.buffer(), &[1, 2, 3, 4]);

    let mut owned_peeker = Peeker::new(src);
    assert_eq!(owned_peeker.read_u16_le(), 0x0201);
    assert_eq!(owned_peeker.buffer(), &[3, 4]);
  }

  #[test]
  #[should_panic]
  fn bytes_advance_past_end_panics() {
    let mut buf = Bytes::try_from_slice(&[1, 2, 3]).unwrap();
    buf.advance(5);
  }

  #[test]
  #[should_panic]
  fn bytes_mut_inline_split_off_between_len_and_capacity_panics() {
    let mut buf = BytesMut::new();
    buf.extend_from_slice(&[1, 2, 3, 4, 5]);
    assert!(buf.capacity() >= 10);
    let _ = Chunk::split_off(&mut buf, 10);
  }

  #[test]
  #[allow(
    clippy::reversed_empty_ranges,
    reason = "intentionally testing inverted range rejection"
  )]
  fn bytes_mut_try_segment_rejects_invalid_ranges() {
    let buf = BytesMut::try_from_slice(&[1, 2, 3, 4, 5]).unwrap();
    assert_eq!(buf.try_segment(1..4).unwrap().buffer(), &[2, 3, 4]);
    assert!(buf.try_segment(0..10).is_err());
    assert!(buf.try_segment(3..2).is_err());
  }
}

#[cfg(all(feature = "packvec_0_1", any(feature = "std", feature = "alloc")))]
mod packvec_heap_tests {
  use buffo::Chunk;
  use packvec_0_1::{typenum::U0, Bytes, BytesMut, BytesN, LocalVec, LocalVecN, Vec, VecMut};
  use std::rc::Rc;

  #[test]
  fn heap_bytes_zero_copy_to_packvec_and_mut() {
    let data: std::vec::Vec<u8> = (0u8..96).collect();
    let mut buf = Bytes::copy_from_slice(&data);
    buf.advance(8);
    buf.truncate(64);

    let shared = buf.to_packvec();
    assert_eq!(shared.as_slice(), &data[8..72]);
    assert!(core::ptr::eq(buf.as_ptr(), shared.as_ptr()));

    let mut owned_mut = buf.to_packvec_mut();
    assert_eq!(owned_mut.as_slice(), &data[8..72]);
    owned_mut[0] ^= 0xFF;
    assert_eq!(buf.as_slice()[0], data[8]);

    // Non-default zero budget also shares heap storage without copying.
    let zero_buf = Vec::<u8, U0>::copy_from_slice(&data);
    let zero_shared = zero_buf.to_packvec();
    assert_eq!(zero_shared.as_slice(), data.as_slice());
    assert!(core::ptr::eq(zero_buf.as_ptr(), zero_shared.as_ptr()));

    // Non-default wider budget shares heap storage and copies inline storage into `Bytes`.
    let wide_heap = BytesN::<64>::copy_from_slice(&[0x5Au8; 128]);
    let wide_heap_shared = wide_heap.to_packvec();
    assert_eq!(wide_heap_shared.as_slice(), &[0x5Au8; 128]);
    assert!(core::ptr::eq(wide_heap.as_ptr(), wide_heap_shared.as_ptr()));

    let wide_inline = BytesN::<64>::try_from_slice(&[0x33u8; 40]).unwrap();
    let wide_inline_copy = wide_inline.to_packvec();
    assert_eq!(wide_inline_copy.as_slice(), &[0x33u8; 40]);

    // Static storage is shared without copying across budgets.
    static STATIC_DATA: [u8; 64] = [0x77u8; 64];
    let static_zero = Vec::<u8, U0>::try_from_static(&STATIC_DATA).unwrap();
    let static_shared = static_zero.to_packvec();
    assert!(core::ptr::eq(static_zero.as_ptr(), static_shared.as_ptr()));
  }

  #[test]
  fn heap_bytes_mut_segment_and_splits() {
    let data: std::vec::Vec<u8> = (0u8..96).collect();
    let mut buf = BytesMut::with_capacity(128);
    buf.extend_from_slice(&data);

    let short_seg = Chunk::segment(&buf, 2..6);
    assert_eq!(short_seg.buffer(), &data[2..6]);
    let long_seg = Chunk::segment(&buf, 8..80);
    assert_eq!(long_seg.buffer(), &data[8..80]);

    let tail = Chunk::split_off(&mut buf, 40);
    assert_eq!(buf.buffer(), &data[..40]);
    assert_eq!(tail.buffer(), &data[40..]);

    let mut buf2 = BytesMut::with_capacity(128);
    buf2.extend_from_slice(&data);
    let head = Chunk::split_to(&mut buf2, 40);
    assert_eq!(head.buffer(), &data[..40]);
    assert_eq!(buf2.buffer(), &data[40..]);

    // Zero-budget `VecMut<u8, U0>` works across segment, split_off, split_to, and reads.
    let mut zero = VecMut::<u8, U0>::with_capacity(64);
    zero.extend_from_slice(&[0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC]);
    assert_eq!(Chunk::segment(&zero, 1..1).buffer(), &[]);
    assert_eq!(
      Chunk::segment(&zero, 1..5).buffer(),
      &[0x34, 0x56, 0x78, 0x9A]
    );
    assert_eq!(zero.read_u16_be(), 0x1234);
    assert_eq!(zero.buffer(), &[0x56, 0x78, 0x9A, 0xBC]);

    // Boundary splits (at == 0 and at == len) do not allocate spare capacity.
    let mut spare = BytesMut::with_capacity(1024);
    spare.extend_from_slice(&[1, 2, 3, 4]);
    let empty_tail = Chunk::split_off(&mut spare, 4);
    assert!(empty_tail.is_empty());
    assert_eq!(empty_tail.capacity(), BytesMut::INLINE_CAPACITY);
    assert_eq!(spare.buffer(), &[1, 2, 3, 4]);

    let empty_head = Chunk::split_to(&mut spare, 0);
    assert!(empty_head.is_empty());
    assert_eq!(empty_head.capacity(), BytesMut::INLINE_CAPACITY);
    assert_eq!(spare.buffer(), &[1, 2, 3, 4]);

    let moved_all = Chunk::split_off(&mut spare, 0);
    assert!(spare.is_empty());
    assert_eq!(moved_all.buffer(), &[1, 2, 3, 4]);

    let mut moved_back = moved_all;
    let moved_all_to = Chunk::split_to(&mut moved_back, 4);
    assert!(moved_back.is_empty());
    assert_eq!(moved_all_to.buffer(), &[1, 2, 3, 4]);

    // Repeated 1-byte `split_to` retaining every prefix preserves all bytes.
    let mut repeated = BytesMut::with_capacity(1024);
    let expected: std::vec::Vec<u8> = (0..1024).map(|i| (i & 0xFF) as u8).collect();
    repeated.extend_from_slice(&expected);
    let mut prefixes = std::vec::Vec::with_capacity(1024);
    for _ in 0..1024 {
      prefixes.push(Chunk::split_to(&mut repeated, 1));
    }
    assert!(repeated.is_empty());
    let collected: std::vec::Vec<u8> = prefixes.iter().map(|p| p.buffer()[0]).collect();
    assert_eq!(collected, expected);
  }

  #[test]
  #[should_panic]
  fn heap_bytes_mut_split_off_between_len_and_capacity_panics() {
    let mut buf = BytesMut::with_capacity(128);
    buf.extend_from_slice(&[1, 2, 3, 4, 5]);
    assert!(buf.capacity() >= 10);
    let _ = Chunk::split_off(&mut buf, 10);
  }

  #[test]
  fn local_vec_chunk_operations_and_reads() {
    let base = LocalVec::from_rc(Rc::from(&b"hello world"[..]));
    assert_eq!(base.remaining(), 11);
    assert!(base.has_remaining());
    assert_eq!(base.buffer(), b"hello world");
    assert_eq!(base.segment(0..5).buffer(), b"hello");
    assert_eq!(base.segment(6..11).buffer(), b"world");

    // Boundary splits (0 and len) and interior splits.
    let mut left = base.clone();
    assert_eq!(left.split_off(11).buffer(), b"");
    assert_eq!(left.buffer(), b"hello world");
    let tail = left.split_off(5);
    assert_eq!(left.buffer(), b"hello");
    assert_eq!(tail.buffer(), b" world");
    let all = left.split_off(0);
    assert_eq!(left.buffer(), b"");
    assert_eq!(all.buffer(), b"hello");

    let mut right = base.clone();
    assert_eq!(right.split_to(0).buffer(), b"");
    let head = right.split_to(5);
    assert_eq!(head.buffer(), b"hello");
    assert_eq!(right.buffer(), b" world");
    let rest = right.split_to(6);
    assert_eq!(rest.buffer(), b" world");
    assert_eq!(right.remaining(), 0);

    // Conversions produce independent `packvec::Bytes` / `BytesMut`.
    assert_eq!(base.to_packvec().as_slice(), b"hello world");
    assert_eq!(base.to_packvec_mut().as_slice(), b"hello world");

    // Fixed-width reads on default and non-default `LocalVecN`.
    let bytes: [u8; 32] = [
      0xAB, 0x80, 0x12, 0x34, 0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF0,
      0x3F, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
    ];
    let mut local = LocalVecN::<u8, 64>::try_from_rc(Rc::from(&bytes[..])).unwrap();
    assert_eq!(local.read_u8(), 0xAB);
    assert_eq!(local.read_i8(), -128);
    assert_eq!(local.read_u16_be(), 0x1234);
    assert_eq!(local.read_f32_le().to_bits(), 1.0f32.to_bits());
    assert_eq!(local.read_f64_le().to_bits(), 1.0f64.to_bits());
    assert_eq!(
      local.read_u128_be(),
      u128::from_be_bytes([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16])
    );
    assert_eq!(local.remaining(), 0);

    let mut short = LocalVec::from_rc(Rc::from(&[0x55u8][..]));
    assert_eq!(short.read_u16_le_checked(), None);
    let err = short.try_read_u32_be().unwrap_err();
    assert_eq!(err.requested().get(), 4);
    assert_eq!(err.available(), 1);
    assert_eq!(short.buffer(), &[0x55]);
  }

  #[test]
  fn local_vec_fixed_reads_all_primitives() {
    super::packvec_core_tests::assert_fixed_reads(|src| LocalVec::from_rc(Rc::from(src)));
    super::packvec_core_tests::assert_fixed_reads(|src| Vec::<u8, U0>::copy_from_slice(src));
    super::packvec_core_tests::assert_fixed_reads(|src| {
      let mut buf = VecMut::<u8, U0>::with_capacity(src.len());
      buf.extend_from_slice(src);
      buf
    });
  }

  #[test]
  #[should_panic]
  fn local_vec_split_off_past_len_panics() {
    let mut local = LocalVec::from_rc(Rc::from(&[1u8, 2, 3][..]));
    let _ = local.split_off(4);
  }

  #[test]
  #[should_panic]
  fn local_vec_split_to_past_len_panics() {
    let mut local = LocalVec::from_rc(Rc::from(&[1u8, 2, 3][..]));
    let _ = local.split_to(4);
  }

  #[test]
  #[should_panic]
  fn local_vec_advance_past_len_panics() {
    let mut local = LocalVec::from_rc(Rc::from(&[1u8, 2, 3][..]));
    local.advance(4);
  }

  #[test]
  fn coexistence_with_optional_buffer_features() {
    let source = &b"coexist"[..];

    let pv: Bytes = source.to_packvec();
    let pv_mut: BytesMut = source.to_packvec_mut();
    assert_eq!(pv.as_slice(), b"coexist");
    assert_eq!(pv_mut.as_slice(), b"coexist");

    #[cfg(feature = "bytes_1")]
    {
      let b: bytes_1::Bytes = pv.to_bytes();
      let bm: bytes_1::BytesMut = pv.to_bytes_mut();
      assert_eq!(b.as_ref(), b"coexist");
      assert_eq!(bm.as_ref(), b"coexist");
      assert_eq!(b.to_packvec().as_slice(), b"coexist");
    }

    #[cfg(feature = "smol_bytes_01")]
    {
      let s1: smol_bytes_01::Bytes = pv.to_smol_bytes();
      let s1m: smol_bytes_01::BytesMut = pv.to_smol_bytes_mut();
      assert_eq!(s1.as_slice(), b"coexist");
      assert_eq!(s1m.as_slice(), b"coexist");
      assert_eq!(s1.to_packvec().as_slice(), b"coexist");
    }

    #[cfg(feature = "smol_bytes_02")]
    {
      let s2: smol_bytes_02::Bytes = pv.to_smol_bytes_02();
      let s2m: smol_bytes_02::BytesMut = pv.to_smol_bytes_mut_02();
      assert_eq!(s2.as_slice(), b"coexist");
      assert_eq!(s2m.as_slice(), b"coexist");
      assert_eq!(s2.to_packvec().as_slice(), b"coexist");
    }
  }
}
