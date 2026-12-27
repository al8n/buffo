// Integration tests for the optional `packvec` 0.1, 0.2, and 0.3 integrations, covering the core,
// alloc, and std feature tiers, coexistence between versions and other optional buffer features,
// `dyn Chunk` object safety, and `allocator_api` support.

#[cfg(all(
  any(
    feature = "allocator_api",
    feature = "packvec_0_2",
    feature = "packvec_0_3"
  ),
  any(feature = "std", feature = "alloc")
))]
#[path = "support/mod.rs"]
mod support;

#[cfg(all(
  any(
    feature = "allocator_api",
    feature = "packvec_0_2",
    feature = "packvec_0_3"
  ),
  any(feature = "std", feature = "alloc")
))]
#[global_allocator]
static TRACKING_GLOBAL: support::TrackingGlobal = support::TrackingGlobal;

#[cfg(any(
  feature = "packvec_0_1",
  feature = "packvec_0_2",
  feature = "packvec_0_3"
))]
macro_rules! packvec_version_tests {
  (
    mod_name = $mod_name:ident,
    krate = $krate:ident,
    feature = $feature:literal,
    to_packvec = $to_packvec:ident,
    to_packvec_mut = $to_packvec_mut:ident,
    try_inline_from_slice = $try_inline_from_slice:ident,
  ) => {
    #[cfg(feature = $feature)]
    mod $mod_name {
      mod core_tests {
        use buffo::{Chunk, ChunkExt, EmptyChunk, Peeker, RefPeeker};
        use $krate::{typenum::U0, Bytes, BytesMut, BytesMutN, BytesN, Vec, VecMut};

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
            0x01u8, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E,
            0x0F, 0x10,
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
          assert_fixed_reads(|src| BytesN::<64>::$try_inline_from_slice(src).unwrap());
          assert_fixed_reads(|src| BytesMutN::<64>::$try_inline_from_slice(src).unwrap());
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

          let src = BytesMut::$try_inline_from_slice(&[1, 2, 3, 4]).unwrap();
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
          let mut buf = Bytes::$try_inline_from_slice(&[1, 2, 3]).unwrap();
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
          let buf = BytesMut::$try_inline_from_slice(&[1, 2, 3, 4, 5]).unwrap();
          assert_eq!(buf.try_segment(1..4).unwrap().buffer(), &[2, 3, 4]);
          assert!(buf.try_segment(0..10).is_err());
          assert!(buf.try_segment(3..2).is_err());
        }
      }

      #[cfg(any(feature = "std", feature = "alloc"))]
      mod heap_tests {
        use buffo::Chunk;
        use std::rc::Rc;
        use $krate::{typenum::U0, Bytes, BytesMut, BytesN, LocalVec, LocalVecN, Vec, VecMut};

        fn has_shared_ownership() -> bool {
          Bytes::try_copy_from_slice(&[0u8; 64]).is_ok()
        }

        #[test]
        fn heap_bytes_zero_copy_to_packvec_and_mut() {
          let data: std::vec::Vec<u8> = (0u8..96).collect();
          if has_shared_ownership() {
            let mut buf = Bytes::try_copy_from_slice(&data).unwrap();
            buf.advance(8);
            buf.truncate(64);

            let shared = buf.$to_packvec();
            assert_eq!(shared.as_slice(), &data[8..72]);
            assert!(core::ptr::eq(buf.as_ptr(), shared.as_ptr()));

            let mut owned_mut = buf.$to_packvec_mut();
            assert_eq!(owned_mut.as_slice(), &data[8..72]);
            owned_mut[0] ^= 0xFF;
            assert_eq!(buf.as_slice()[0], data[8]);

            // Non-default zero budget also shares heap storage without copying.
            let zero_buf = Vec::<u8, U0>::try_copy_from_slice(&data).unwrap();
            let zero_shared = zero_buf.$to_packvec();
            assert_eq!(zero_shared.as_slice(), data.as_slice());
            assert!(core::ptr::eq(zero_buf.as_ptr(), zero_shared.as_ptr()));

            // Non-default wider budget shares heap storage and copies inline storage into `Bytes`.
            let wide_heap = BytesN::<64>::try_copy_from_slice(&[0x5Au8; 128]).unwrap();
            let wide_heap_shared = wide_heap.$to_packvec();
            assert_eq!(wide_heap_shared.as_slice(), &[0x5Au8; 128]);
            assert!(core::ptr::eq(wide_heap.as_ptr(), wide_heap_shared.as_ptr()));

            let wide_inline = BytesN::<64>::$try_inline_from_slice(&[0x33u8; 40]).unwrap();
            let wide_inline_copy = wide_inline.$to_packvec();
            assert_eq!(wide_inline_copy.as_slice(), &[0x33u8; 40]);
          } else {
            assert!(Bytes::try_copy_from_slice(&data).is_err());
          }

          // Static storage is shared without copying across budgets, with or without atomics.
          static STATIC_DATA: [u8; 64] = [0x77u8; 64];
          let static_zero = Vec::<u8, U0>::try_from_static(&STATIC_DATA).unwrap();
          let static_shared = static_zero.$to_packvec();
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
          assert_eq!(base.$to_packvec().as_slice(), b"hello world");
          assert_eq!(base.$to_packvec_mut().as_slice(), b"hello world");

          // Fixed-width reads on default and non-default `LocalVecN`.
          let bytes: [u8; 32] = [
            0xAB, 0x80, 0x12, 0x34, 0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0xF0, 0x3F, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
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
          super::core_tests::assert_fixed_reads(|src| LocalVec::from_rc(Rc::from(src)));
          if has_shared_ownership() {
            super::core_tests::assert_fixed_reads(|src| {
              Vec::<u8, U0>::try_copy_from_slice(src).unwrap()
            });
          }
          super::core_tests::assert_fixed_reads(|src| {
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

          let pv: Bytes = source.$to_packvec();
          let pv_mut: BytesMut = source.$to_packvec_mut();
          assert_eq!(pv.as_slice(), b"coexist");
          assert_eq!(pv_mut.as_slice(), b"coexist");

          #[cfg(feature = "bytes_1")]
          {
            let b: bytes_1::Bytes = pv.to_bytes();
            let bm: bytes_1::BytesMut = pv.to_bytes_mut();
            assert_eq!(b.as_ref(), b"coexist");
            assert_eq!(bm.as_ref(), b"coexist");
            assert_eq!(b.$to_packvec().as_slice(), b"coexist");
          }

          #[cfg(feature = "smol_bytes_01")]
          {
            let s1: smol_bytes_01::Bytes = pv.to_smol_bytes();
            let s1m: smol_bytes_01::BytesMut = pv.to_smol_bytes_mut();
            assert_eq!(s1.as_slice(), b"coexist");
            assert_eq!(s1m.as_slice(), b"coexist");
            assert_eq!(s1.$to_packvec().as_slice(), b"coexist");
          }

          #[cfg(feature = "smol_bytes_02")]
          {
            let s2: smol_bytes_02::Bytes = pv.to_smol_bytes_02();
            let s2m: smol_bytes_02::BytesMut = pv.to_smol_bytes_mut_02();
            assert_eq!(s2.as_slice(), b"coexist");
            assert_eq!(s2m.as_slice(), b"coexist");
            assert_eq!(s2.$to_packvec().as_slice(), b"coexist");
          }
        }
      }
    }
  };
}

#[cfg(feature = "packvec_0_1")]
packvec_version_tests!(
  mod_name = packvec_0_1_tests,
  krate = packvec_0_1,
  feature = "packvec_0_1",
  to_packvec = to_packvec,
  to_packvec_mut = to_packvec_mut,
  try_inline_from_slice = try_from_slice,
);

#[cfg(feature = "packvec_0_2")]
packvec_version_tests!(
  mod_name = packvec_0_2_tests,
  krate = packvec_0_2,
  feature = "packvec_0_2",
  to_packvec = to_packvec_0_2,
  to_packvec_mut = to_packvec_mut_0_2,
  try_inline_from_slice = try_from_slice,
);

#[cfg(feature = "packvec_0_3")]
packvec_version_tests!(
  mod_name = packvec_0_3_tests,
  krate = packvec_0_3,
  feature = "packvec_0_3",
  to_packvec = to_packvec_0_3,
  to_packvec_mut = to_packvec_mut_0_3,
  try_inline_from_slice = try_inline_from_slice,
);

#[cfg(all(
  feature = "packvec_0_1",
  feature = "packvec_0_2",
  any(feature = "std", feature = "alloc")
))]
#[test]
fn packvec_0_1_and_0_2_coexist_together() {
  use buffo::Chunk;

  let src = &b"both-versions"[..];
  let v1: packvec_0_1::Bytes = src.to_packvec();
  let v2: packvec_0_2::Bytes = src.to_packvec_0_2();
  assert_eq!(v1.as_slice(), b"both-versions");
  assert_eq!(v2.as_slice(), b"both-versions");

  // Cross-convert between 0.1 and 0.2 handles through `Chunk`.
  assert_eq!(v1.to_packvec_0_2().as_slice(), b"both-versions");
  assert_eq!(v1.to_packvec_mut_0_2().as_slice(), b"both-versions");
  assert_eq!(v2.to_packvec().as_slice(), b"both-versions");
  assert_eq!(v2.to_packvec_mut().as_slice(), b"both-versions");
}

#[cfg(all(
  feature = "packvec_0_1",
  feature = "packvec_0_2",
  feature = "packvec_0_3",
  any(feature = "std", feature = "alloc")
))]
#[test]
fn packvec_0_1_0_2_and_0_3_coexist_together() {
  use buffo::Chunk;

  let src = &b"three-versions"[..];
  let v1: packvec_0_1::Bytes = src.to_packvec();
  let v2: packvec_0_2::Bytes = src.to_packvec_0_2();
  let v3: packvec_0_3::Bytes = src.to_packvec_0_3();
  assert_eq!(v1.as_slice(), b"three-versions");
  assert_eq!(v2.as_slice(), b"three-versions");
  assert_eq!(v3.as_slice(), b"three-versions");

  // Cross-convert across all three versions through `Chunk`.
  assert_eq!(v1.to_packvec_0_3().as_slice(), b"three-versions");
  assert_eq!(v1.to_packvec_mut_0_3().as_slice(), b"three-versions");
  assert_eq!(v2.to_packvec_0_3().as_slice(), b"three-versions");
  assert_eq!(v2.to_packvec_mut_0_3().as_slice(), b"three-versions");
  assert_eq!(v3.to_packvec().as_slice(), b"three-versions");
  assert_eq!(v3.to_packvec_mut().as_slice(), b"three-versions");
  assert_eq!(v3.to_packvec_0_2().as_slice(), b"three-versions");
  assert_eq!(v3.to_packvec_mut_0_2().as_slice(), b"three-versions");
}

mod dyn_chunk_tests {
  use buffo::{Chunk, RefPeeker};

  fn consume_dyn(chunk: &mut dyn Chunk) {
    assert_eq!(chunk.remaining(), 11);
    assert!(chunk.has_remaining());
    assert_eq!(chunk.buffer(), b"hello world");
    assert_eq!(chunk.prefix(5), b"hello");
    assert_eq!(chunk.suffix(5), b"world");
    assert_eq!(chunk.peek_u8(), b'h');
    assert_eq!(chunk.read_u8(), b'h');
    assert_eq!(chunk.read_u32_be(), u32::from_be_bytes(*b"ello"));
    assert_eq!(chunk.try_advance(1), Ok(()));
    assert_eq!(chunk.buffer(), b"world");

    let mut peeker = RefPeeker::new(&*chunk);
    assert_eq!(peeker.read_u16_be(), u16::from_be_bytes(*b"wo"));
    assert_eq!(peeker.buffer(), b"rld");

    #[cfg(any(feature = "std", feature = "alloc"))]
    assert_eq!(chunk.to_vec(), b"world");

    #[cfg(all(feature = "packvec_0_1", any(feature = "std", feature = "alloc")))]
    {
      assert_eq!(chunk.to_packvec().as_slice(), b"world");
      assert_eq!(chunk.to_packvec_mut().as_slice(), b"world");
    }

    #[cfg(all(feature = "packvec_0_2", any(feature = "std", feature = "alloc")))]
    {
      assert_eq!(chunk.to_packvec_0_2().as_slice(), b"world");
      assert_eq!(chunk.to_packvec_mut_0_2().as_slice(), b"world");
    }

    #[cfg(all(feature = "packvec_0_3", any(feature = "std", feature = "alloc")))]
    {
      assert_eq!(chunk.to_packvec_0_3().as_slice(), b"world");
      assert_eq!(chunk.to_packvec_mut_0_3().as_slice(), b"world");
    }

    #[cfg(all(feature = "allocator_api", any(feature = "std", feature = "alloc")))]
    {
      let v = Chunk::to_vec_in(&chunk.buffer(), std::alloc::Global).unwrap();
      assert_eq!(v.as_slice(), b"world");

      #[cfg(feature = "packvec_0_2")]
      {
        let pv = chunk
          .buffer()
          .to_packvec_0_2_in(std::alloc::Global)
          .unwrap();
        let pvm = chunk
          .buffer()
          .to_packvec_mut_0_2_in(std::alloc::Global)
          .unwrap();
        assert_eq!(pv.as_slice(), b"world");
        assert_eq!(pvm.as_slice(), b"world");
      }

      #[cfg(feature = "packvec_0_3")]
      {
        let pv = chunk
          .buffer()
          .to_packvec_0_3_in(std::alloc::Global)
          .unwrap();
        let pvm = chunk
          .buffer()
          .to_packvec_mut_0_3_in(std::alloc::Global)
          .unwrap();
        assert_eq!(pv.as_slice(), b"world");
        assert_eq!(pvm.as_slice(), b"world");
      }
    }

    chunk.truncate(3);
    assert_eq!(chunk.buffer(), b"wor");
  }

  #[test]
  fn dyn_chunk_over_slice_and_packvec_handles() {
    let mut slice: &[u8] = b"hello world";
    consume_dyn(&mut slice);

    #[cfg(feature = "packvec_0_1")]
    {
      let mut pv = packvec_0_1::Bytes::from_static(b"hello world");
      consume_dyn(&mut pv);
      let mut pvm = packvec_0_1::BytesMut::try_from_slice(b"hello world").unwrap();
      consume_dyn(&mut pvm);
    }

    #[cfg(feature = "packvec_0_2")]
    {
      let mut pv = packvec_0_2::Bytes::from_static(b"hello world");
      consume_dyn(&mut pv);
      let mut pvm = packvec_0_2::BytesMut::try_from_slice(b"hello world").unwrap();
      consume_dyn(&mut pvm);
    }

    #[cfg(all(feature = "packvec_0_2", any(feature = "std", feature = "alloc")))]
    {
      let mut local = packvec_0_2::LocalVec::from_rc(std::rc::Rc::from(&b"hello world"[..]));
      consume_dyn(&mut local);
    }

    #[cfg(feature = "packvec_0_3")]
    {
      let mut pv = packvec_0_3::Bytes::from_static(b"hello world");
      consume_dyn(&mut pv);
      let mut pvm = packvec_0_3::BytesMut::try_inline_from_slice(b"hello world").unwrap();
      consume_dyn(&mut pvm);
    }

    #[cfg(all(feature = "packvec_0_3", any(feature = "std", feature = "alloc")))]
    {
      let mut local = packvec_0_3::LocalVec::from_rc(std::rc::Rc::from(&b"hello world"[..]));
      consume_dyn(&mut local);
    }
  }
}

#[cfg(all(
  any(
    feature = "allocator_api",
    feature = "packvec_0_2",
    feature = "packvec_0_3"
  ),
  any(feature = "std", feature = "alloc")
))]
#[allow(
  clippy::incompatible_msrv,
  reason = "optional allocator_api, packvec_0_2, and packvec_0_3 features are documented Rust 1.100 MSRV exceptions"
)]
mod custom_allocator_tests {
  use super::support::{
    assert_zero_global_allocs, global_alloc_counts, CountingArena, DefaultTestAlloc, SingleUseAlloc,
  };
  #[cfg(feature = "allocator_api")]
  use core::alloc::Allocator;

  #[test]
  fn tracking_global_catches_real_global_allocations() {
    let (allocs_before, deallocs_before) = global_alloc_counts();
    let boxed = std::hint::black_box(Box::new(0x1234_u64));
    assert_eq!(*boxed, 0x1234);
    drop(boxed);
    let (allocs_after, deallocs_after) = global_alloc_counts();
    assert!(allocs_after > allocs_before);
    assert!(deallocs_after > deallocs_before);
  }

  #[test]
  fn counting_arena_handles_zst_and_large_alignment() {
    assert!(core::mem::size_of::<&CountingArena>() > 0);
    assert!(core::mem::size_of::<SingleUseAlloc<'_>>() > 0);
    assert!(core::mem::size_of::<DefaultTestAlloc>() > 0);

    let arena = CountingArena::new();
    assert_zero_global_allocs(|| {
      arena.verify_zst_and_large_alignment();
    });
    arena.assert_clean();
  }

  #[cfg(feature = "allocator_api")]
  mod allocator_api_tests {
    use super::*;
    use buffo::{Chunk, ChunkMut, EmptyChunk};

    fn copy_vec_via_mut<C: Chunk, A: Allocator>(
      chunk: &mut C,
      alloc: A,
    ) -> Result<std::vec::Vec<u8, A>, std::collections::TryReserveError> {
      chunk.to_vec_in(alloc)
    }

    #[test]
    fn to_vec_in_uses_custom_allocator_never_global_and_returns_err_on_refusal() {
      let arena = CountingArena::new();
      let payload: [u8; 128] = core::array::from_fn(|i| (i as u8).wrapping_mul(3));

      // Empty slice: zero arena requests and zero global allocations.
      assert_zero_global_allocs(|| {
        let mut empty: &[u8] = &[];
        let out = copy_vec_via_mut(&mut empty, arena.single_use()).unwrap();
        assert!(out.is_empty());
        assert_eq!(arena.requests(), 0);
      });
      arena.assert_clean();

      // Non-empty slice with non-Clone, non-Default, sized `SingleUseAlloc`.
      assert_zero_global_allocs(|| {
        let mut slice: &[u8] = &payload;
        let out = copy_vec_via_mut(&mut slice, arena.single_use()).unwrap();
        assert_eq!(out.as_slice(), &payload);
        assert!(arena.requests() >= 1);
        assert!(arena.live_blocks() >= 1);
        assert!(arena.live_bytes() >= payload.len());
        drop(out);
      });
      arena.assert_clean();

      // Refuse-nth sweep: every refusal returns `Err` cleanly (never aborts), 0 global allocs.
      let mut succeeded = false;
      for refuse_n in 0..8 {
        arena.refuse_after(Some(refuse_n));
        let res = assert_zero_global_allocs(|| {
          let mut slice: &[u8] = &payload;
          copy_vec_via_mut(&mut slice, &arena)
        });
        match res {
          Ok(v) => {
            assert_eq!(v.as_slice(), &payload);
            drop(v);
            succeeded = true;
            break;
          }
          Err(_) => {
            arena.assert_clean();
          }
        }
      }
      assert!(succeeded, "to_vec_in should succeed once refusals pass");
      arena.refuse_after(None);
      arena.assert_clean();

      // Bounded live-byte cap refusal.
      arena.set_max_live_bytes(Some(32));
      assert_zero_global_allocs(|| {
        let slice: &[u8] = &payload;
        assert!(Chunk::to_vec_in(&slice, &arena).is_err());
      });
      arena.set_max_live_bytes(None);
      arena.assert_clean();
    }

    #[test]
    fn box_chunk_mut_and_empty_chunk_over_custom_allocators() {
      let arena = CountingArena::new();
      let mut backing = [0u8; 16];

      assert_zero_global_allocs(|| {
        // Non-Clone, non-Default, sized allocator works for `ChunkMut for Box<T, A>`.
        let mut boxed = Box::new_in(&mut backing[..], arena.single_use());
        assert_eq!(arena.live_blocks(), 1);
        assert_eq!(boxed.remaining_mut(), 16);
        boxed.put_u32_be(0xDEADBEEF);
        boxed.advance_mut(4);
        boxed.put_slice(b"buffo");
        assert_eq!(boxed.remaining_mut(), 12);
        drop(boxed);
      });
      assert_eq!(
        &backing[..9],
        &[0xDE, 0xAD, 0xBE, 0xEF, b'b', b'u', b'f', b'f', b'o']
      );
      arena.assert_clean();

      // Trait object `Box<dyn ChunkMut, &CountingArena>`.
      let mut backing2 = [0u8; 8];
      assert_zero_global_allocs(|| {
        let mut boxed: Box<dyn ChunkMut + '_, &CountingArena> =
          Box::new_in(&mut backing2[..], &arena);
        assert_eq!(arena.live_blocks(), 1);
        boxed.put_u16_le(0x1234);
        boxed.advance_mut(2);
        assert_eq!(boxed.remaining_mut(), 6);
        drop(boxed);
      });
      assert_eq!(&backing2[..2], &[0x34, 0x12]);
      arena.assert_clean();

      // `EmptyChunk for Box<T, DefaultTestAlloc>` allocates in `DefaultTestAlloc`, never Global.
      let reqs_before = DefaultTestAlloc::requests();
      let live_before = DefaultTestAlloc::live_blocks();
      assert_zero_global_allocs(|| {
        let empty = <Box<&mut [u8], DefaultTestAlloc> as EmptyChunk>::empty();
        assert_eq!(empty.remaining_mut(), 0);
        assert!(!empty.has_remaining_mut());
        assert!(DefaultTestAlloc::requests() > reqs_before);
        assert_eq!(DefaultTestAlloc::live_blocks(), live_before + 1);
        drop(empty);
      });
      assert_eq!(DefaultTestAlloc::live_blocks(), live_before);
    }
  }

  #[cfg(feature = "packvec_0_2")]
  mod packvec_0_2_allocator_tests {
    use super::*;
    use buffo::{Chunk, EmptyChunk};
    use packvec_0_2::{typenum::U0, Bytes, BytesMut, BytesMutN, BytesN, LocalVec, Vec, VecMut};

    fn has_shared_ownership() -> bool {
      Bytes::try_copy_from_slice(&[0u8; 64]).is_ok()
    }

    #[test]
    fn packvec_0_2_vec_and_local_vec_need_no_clone_or_default_and_never_touch_global() {
      let arena = CountingArena::new();
      let payload: [u8; 128] = core::array::from_fn(|i| i as u8);

      // Static `Vec<u8, S, SingleUseAlloc>` works with non-Clone, non-Default, sized allocator.
      static STATIC_BYTES: [u8; 40] = [0x5Au8; 40];
      assert_zero_global_allocs(|| {
        let mut s = Bytes::from_static_in(&STATIC_BYTES, arena.single_use());
        assert_eq!(s.remaining(), 40);
        let head = s.split_to(12);
        let tail = s.split_off(16);
        assert_eq!(head.buffer(), &[0x5A; 12]);
        assert_eq!(s.buffer(), &[0x5A; 16]);
        assert_eq!(tail.buffer(), &[0x5A; 12]);
        assert_eq!(arena.requests(), 0);
      });
      arena.assert_clean();

      // Heap `Vec<u8, S, SingleUseAlloc>` (when shared ownership is enabled): splitting an
      // already-shared handle allocates NOTHING (0 extra arena requests, 0 global allocs).
      if has_shared_ownership() {
        assert_zero_global_allocs(|| {
          let shared = Bytes::try_copy_from_slice_in(&payload, arena.single_use()).unwrap();
          let reqs_after_build = arena.requests();
          assert!(reqs_after_build >= 1);
          assert!(arena.live_blocks() >= 1);

          let seg = shared.segment(10..90);
          let mut left = shared.clone();
          let tail = left.split_off(64);
          let mut right = tail;
          let mid = right.split_to(32);

          assert_eq!(seg.buffer(), &payload[10..90]);
          assert_eq!(left.buffer(), &payload[..64]);
          assert_eq!(mid.buffer(), &payload[64..96]);
          assert_eq!(right.buffer(), &payload[96..]);
          assert_eq!(left.read_u32_be(), u32::from_be_bytes([0, 1, 2, 3]));
          assert_eq!(
            arena.requests(),
            reqs_after_build,
            "splitting an already-shared packvec::Vec must allocate nothing"
          );
          drop((shared, seg, left, mid, right));
        });
        arena.assert_clean();

        // Non-default `U0` and `BytesN<64>` over non-Clone `SingleUseAlloc`.
        assert_zero_global_allocs(|| {
          let mut z =
            Vec::<u8, U0, SingleUseAlloc<'_>>::try_copy_from_slice_in(&payload, arena.single_use())
              .unwrap();
          let reqs = arena.requests();
          let head = z.split_to(48);
          assert_eq!(head.buffer(), &payload[..48]);
          assert_eq!(z.buffer(), &payload[48..]);
          assert_eq!(arena.requests(), reqs);

          let mut wide =
            BytesN::<64, SingleUseAlloc<'_>>::try_copy_from_slice_in(&payload, arena.single_use())
              .unwrap();
          let reqs_w = arena.requests();
          let tail = wide.split_off(64);
          assert_eq!(wide.buffer(), &payload[..64]);
          assert_eq!(tail.buffer(), &payload[64..]);
          assert_eq!(arena.requests(), reqs_w);
          drop((z, head, wide, tail));
        });
        arena.assert_clean();
      }

      // `LocalVec<u8, S, SingleUseAlloc>` over non-Clone, non-Default, sized allocator works
      // with and without atomics and never allocates on splits/segments or touches Global.
      assert_zero_global_allocs(|| {
        let mut backing = std::vec::Vec::new_in(arena.single_use());
        backing.try_reserve_exact(payload.len()).unwrap();
        backing.extend_from_slice(&payload);
        let mut local: LocalVec<u8, packvec_0_2::DefaultSize, SingleUseAlloc<'_>> =
          LocalVec::try_from_vec(backing).unwrap();
        let reqs_after_build = arena.requests();
        assert!(reqs_after_build >= 1);

        let seg = local.segment(4..40);
        let head = local.split_to(32);
        let tail = local.split_off(64);
        assert_eq!(seg.buffer(), &payload[4..40]);
        assert_eq!(head.buffer(), &payload[..32]);
        assert_eq!(local.buffer(), &payload[32..96]);
        assert_eq!(tail.buffer(), &payload[96..]);
        assert_eq!(local.read_u16_be(), u16::from_be_bytes([32, 33]));
        assert_eq!(
          arena.requests(),
          reqs_after_build,
          "splitting a managed LocalVec must allocate nothing"
        );
        drop((local, seg, head, tail));
      });
      arena.assert_clean();
    }

    #[test]
    fn packvec_0_2_to_packvec_never_asks_custom_allocator() {
      let arena = CountingArena::new();
      let short_payload = b"short-inline";
      let long_payload: [u8; 128] = core::array::from_fn(|i| (i as u8).wrapping_mul(3));
      static STATIC_BYTES: [u8; 64] = [0x3Cu8; 64];

      // Refuse every request from the custom allocator right away for static and inline handles.
      arena.refuse_after(Some(0));
      let static_handle = Bytes::from_static_in(&STATIC_BYTES, &arena);
      let static_default = static_handle.to_packvec_0_2();
      assert_eq!(static_default.as_slice(), &STATIC_BYTES);
      assert!(core::ptr::eq(
        static_handle.as_ptr(),
        static_default.as_ptr()
      ));
      assert_eq!(arena.requests(), 0);

      let inline_handle = Bytes::try_copy_from_slice_in(short_payload, &arena).unwrap();
      let inline_default = inline_handle.to_packvec_0_2();
      assert_eq!(inline_default.as_slice(), short_payload);
      assert_eq!(arena.requests(), 0);
      arena.refuse_after(None);
      arena.assert_clean();

      // Heap handles over a custom allocator: refuse EVERY subsequent request once built.
      // `to_packvec_0_2` delegates to `Vec::to_default_bytes`, so the custom allocator is never
      // asked even once (including for an unshared adopted `Vec` over a custom allocator).
      #[cfg(all(target_has_atomic = "ptr", not(packvec_no_atomic)))]
      {
        let heap_handle = Bytes::try_copy_from_slice_in(&long_payload, &arena).unwrap();
        let reqs_before = arena.requests();
        assert!(reqs_before >= 1);
        arena.refuse_after(Some(0));

        let default_copy = heap_handle.to_packvec_0_2();
        assert_eq!(default_copy.as_slice(), &long_payload);
        assert_eq!(
          arena.requests(),
          reqs_before,
          "to_packvec_0_2 must never ask the custom allocator"
        );
        drop(heap_handle);
        arena.refuse_after(None);
        arena.assert_clean();
        assert_eq!(default_copy.as_slice(), &long_payload);
        drop(default_copy);

        // Refusing custom allocator (`&CountingArena` with `refuse_after(Some(0))`) holding a
        // heap `Vec` built by `try_from_vec`: `to_packvec_0_2` must still never ask `&arena`.
        let mut backing = std::vec::Vec::new_in(&arena);
        backing.try_reserve_exact(long_payload.len()).unwrap();
        backing.extend_from_slice(&long_payload);
        let adopted = Bytes::try_from_vec(backing).unwrap();
        let reqs_before_adopted = arena.requests();
        arena.refuse_after(Some(0));
        let copied = adopted.to_packvec_0_2();
        assert_eq!(copied.as_slice(), &long_payload);
        assert_eq!(
          arena.requests(),
          reqs_before_adopted,
          "to_packvec_0_2 must never ask a custom allocator on an adopted Vec"
        );
        drop((adopted, copied));
        arena.refuse_after(None);
        arena.assert_clean();
      }
      #[cfg(any(not(target_has_atomic = "ptr"), packvec_no_atomic))]
      {
        let _ = long_payload;
      }
    }

    #[test]
    fn packvec_0_2_vec_mut_over_borrowed_arena_never_touches_global() {
      let arena = CountingArena::new();
      let payload: [u8; 128] = core::array::from_fn(|i| (i as u8).wrapping_add(7));

      assert_zero_global_allocs(|| {
        let mut buf = BytesMut::try_copy_from_slice_in(&payload, &arena).unwrap();
        let reqs_before_boundary = arena.requests();
        assert!(reqs_before_boundary >= 1);

        // Boundary splits (`at == 0` and `at == len`) must allocate nothing.
        let empty_tail = Chunk::split_off(&mut buf, payload.len());
        assert!(empty_tail.is_empty());
        let empty_head = Chunk::split_to(&mut buf, 0);
        assert!(empty_head.is_empty());
        assert_eq!(arena.requests(), reqs_before_boundary);

        // Interior splits allocate only from `&arena`, never from Global.
        let seg = Chunk::segment(&buf, 8..88);
        assert_eq!(seg.buffer(), &payload[8..88]);
        let tail = Chunk::split_off(&mut buf, 64);
        assert_eq!(buf.buffer(), &payload[..64]);
        assert_eq!(tail.buffer(), &payload[64..]);

        let mut tail_mut = tail;
        let head2 = Chunk::split_to(&mut tail_mut, 32);
        assert_eq!(head2.buffer(), &payload[64..96]);
        assert_eq!(tail_mut.buffer(), &payload[96..]);
        assert_eq!(head2.remaining(), 32);

        // `U0` and `BytesMutN<64>` over `&arena`.
        let mut zero =
          VecMut::<u8, U0, &CountingArena>::try_copy_from_slice_in(&payload, &arena).unwrap();
        let z_tail = Chunk::split_off(&mut zero, 50);
        assert_eq!(zero.buffer(), &payload[..50]);
        assert_eq!(z_tail.buffer(), &payload[50..]);

        let mut wide =
          BytesMutN::<64, &CountingArena>::try_copy_from_slice_in(&payload, &arena).unwrap();
        let w_head = Chunk::split_to(&mut wide, 40);
        assert_eq!(w_head.buffer(), &payload[..40]);
        assert_eq!(wide.buffer(), &payload[40..]);

        drop((
          buf, empty_tail, empty_head, seg, tail_mut, head2, zero, z_tail, wide, w_head,
        ));
      });
      arena.assert_clean();
    }

    #[cfg(all(
      any(target_pointer_width = "64", target_pointer_width = "32"),
      target_has_atomic = "ptr",
      not(packvec_no_atomic)
    ))]
    #[test]
    fn packvec_0_2_two_word_cursor_change_promotes_while_wide_handle_does_not() {
      #[cfg(target_pointer_width = "64")]
      const TWO_WORDS: usize = 16;
      #[cfg(target_pointer_width = "32")]
      const TWO_WORDS: usize = 8;

      assert_eq!(
        core::mem::size_of::<BytesN<TWO_WORDS>>(),
        2 * core::mem::size_of::<usize>()
      );

      // Exact-capacity two-word `Vec` promotes on its first 1-byte `advance`, not on later ones.
      let mut adv = BytesN::<TWO_WORDS>::try_from_shared_vec(std::vec![0u8; 64]).unwrap();
      let (before, _) = global_alloc_counts();
      Chunk::advance(&mut adv, 1);
      let (after, _) = global_alloc_counts();
      assert_eq!(
        after - before,
        1,
        "exact-capacity two-word handle should promote on its first 1-byte advance"
      );
      assert_zero_global_allocs(|| Chunk::advance(&mut adv, 1));
      assert_eq!(adv.remaining(), 62);

      // Exact-capacity two-word `Vec` promotes on its first 1-byte `truncate`, not on later ones.
      let mut trunc = BytesN::<TWO_WORDS>::try_from_shared_vec(std::vec![0u8; 64]).unwrap();
      let (before, _) = global_alloc_counts();
      Chunk::truncate(&mut trunc, 63);
      let (after, _) = global_alloc_counts();
      assert_eq!(
        after - before,
        1,
        "exact-capacity two-word handle should promote on its first 1-byte truncate"
      );
      assert_zero_global_allocs(|| Chunk::truncate(&mut trunc, 62));
      assert_eq!(trunc.remaining(), 62);

      // Exact-capacity unadvanced two-word `VecMut::try_freeze` allocates no header on freeze
      // and promotes on its first 1-byte cursor change.
      let mut exact_mut = BytesMutN::<TWO_WORDS>::with_capacity(64);
      exact_mut.extend_from_slice(&[0u8; 64]);
      let (before_freeze, _) = global_alloc_counts();
      let mut frozen_exact = exact_mut.try_freeze().unwrap();
      let (after_freeze, _) = global_alloc_counts();
      assert_eq!(after_freeze, before_freeze);
      let (before_adv, _) = global_alloc_counts();
      Chunk::advance(&mut frozen_exact, 1);
      let (after_adv, _) = global_alloc_counts();
      assert_eq!(after_adv - before_adv, 1);

      // Spare-capacity two-word `VecMut::try_freeze` places its header during freeze, so
      // subsequent cursor changes allocate nothing.
      let mut spare_mut = BytesMutN::<TWO_WORDS>::with_capacity(128);
      spare_mut.extend_from_slice(&[0u8; 64]);
      let mut frozen_spare = spare_mut.try_freeze().unwrap();
      assert_zero_global_allocs(|| {
        Chunk::advance(&mut frozen_spare, 1);
        Chunk::truncate(&mut frozen_spare, 62);
      });
      assert_eq!(frozen_spare.remaining(), 62);

      // Control: four-word exact-capacity `Bytes` allocates nothing on 1-byte cursor changes.
      let mut wide = Bytes::from(std::vec![0u8; 64]);
      assert_zero_global_allocs(|| {
        Chunk::advance(&mut wide, 1);
        Chunk::truncate(&mut wide, 62);
      });
      assert_eq!(wide.remaining(), 62);
    }

    #[test]
    fn packvec_0_2_empty_chunk_over_default_custom_allocator() {
      let reqs_before = DefaultTestAlloc::requests();
      let live_before = DefaultTestAlloc::live_blocks();
      assert_zero_global_allocs(|| {
        let v = <Bytes<DefaultTestAlloc> as EmptyChunk>::empty();
        assert_eq!(v.remaining(), 0);
        let vz = <Vec<u8, U0, DefaultTestAlloc> as EmptyChunk>::empty();
        assert_eq!(vz.remaining(), 0);
        let vm = <BytesMut<DefaultTestAlloc> as EmptyChunk>::empty();
        assert_eq!(vm.remaining(), 0);
        let vmz = <VecMut<u8, U0, DefaultTestAlloc> as EmptyChunk>::empty();
        assert_eq!(vmz.remaining(), 0);
      });
      assert_eq!(DefaultTestAlloc::requests(), reqs_before);
      assert_eq!(DefaultTestAlloc::live_blocks(), live_before);
    }

    #[cfg(feature = "allocator_api")]
    mod packvec_0_2_allocator_api_tests {
      use super::*;
      use packvec_0_2::TryReserveError;

      fn copy_packvec_via_mut<C: Chunk, A: Allocator>(
        chunk: &mut C,
        alloc: A,
      ) -> Result<Bytes<A>, TryReserveError> {
        chunk.to_packvec_0_2_in(alloc)
      }

      fn copy_packvec_mut_via_mut<C: Chunk, A: Allocator>(
        chunk: &mut C,
        alloc: A,
      ) -> Result<BytesMut<A>, TryReserveError> {
        chunk.to_packvec_mut_0_2_in(alloc)
      }

      #[test]
      fn to_packvec_0_2_in_and_mut_in_zero_global_and_refuse_nth() {
        let arena = CountingArena::new();
        let short_payload = b"short-inline";
        let long_payload: [u8; 128] = core::array::from_fn(|i| (i as u8).wrapping_mul(5));

        // Short inline payloads fit without touching any allocator (even when request 0 is refused).
        arena.refuse_after(Some(0));
        assert_zero_global_allocs(|| {
          let mut s: &[u8] = short_payload;
          let b = copy_packvec_via_mut(&mut s, arena.single_use()).unwrap();
          assert_eq!(b.as_slice(), short_payload);
          let bm = copy_packvec_mut_via_mut(&mut s, arena.single_use()).unwrap();
          assert_eq!(bm.as_slice(), short_payload);
          assert_eq!(arena.requests(), 0);
        });
        arena.refuse_after(None);
        arena.assert_clean();

        // Long payload for `to_packvec_0_2_in`.
        if has_shared_ownership() {
          // Non-Clone, non-Default, sized `SingleUseAlloc`.
          assert_zero_global_allocs(|| {
            let mut s: &[u8] = &long_payload;
            let b = copy_packvec_via_mut(&mut s, arena.single_use()).unwrap();
            assert_eq!(b.as_slice(), &long_payload);
            assert!(arena.requests() >= 1);
            assert!(arena.live_blocks() >= 1);
            drop(b);
          });
          arena.assert_clean();

          // Refuse-nth sweep: every refusal returns `Err(TryReserveError::AllocError)`.
          let mut ok = false;
          for refuse_n in 0..8 {
            arena.refuse_after(Some(refuse_n));
            let res = assert_zero_global_allocs(|| {
              let mut s: &[u8] = &long_payload;
              copy_packvec_via_mut(&mut s, &arena)
            });
            match res {
              Ok(b) => {
                assert_eq!(b.as_slice(), &long_payload);
                drop(b);
                ok = true;
                break;
              }
              Err(err) => {
                assert_eq!(err, TryReserveError::AllocError);
                arena.assert_clean();
              }
            }
          }
          assert!(ok, "to_packvec_0_2_in should succeed once refusals pass");
          arena.refuse_after(None);
          arena.assert_clean();

          // Byte-cap refusal.
          arena.set_max_live_bytes(Some(32));
          assert_zero_global_allocs(|| {
            let s: &[u8] = &long_payload;
            assert_eq!(
              s.to_packvec_0_2_in(&arena).unwrap_err(),
              TryReserveError::AllocError
            );
          });
          arena.set_max_live_bytes(None);
          arena.assert_clean();
        } else {
          // Without shared ownership (`packvec_no_atomic`), returns `Bounded` cleanly.
          assert_zero_global_allocs(|| {
            let s: &[u8] = &long_payload;
            assert!(matches!(
              s.to_packvec_0_2_in(&arena),
              Err(TryReserveError::Bounded(_))
            ));
          });
          arena.assert_clean();
        }

        // Long payload for `to_packvec_mut_0_2_in` (works both with and without atomics).
        assert_zero_global_allocs(|| {
          let mut s: &[u8] = &long_payload;
          let bm = copy_packvec_mut_via_mut(&mut s, arena.single_use()).unwrap();
          assert_eq!(bm.as_slice(), &long_payload);
          assert!(arena.requests() >= 1);
          assert!(arena.live_blocks() >= 1);
          drop(bm);
        });
        arena.assert_clean();

        // Refuse-nth sweep for `to_packvec_mut_0_2_in` (allocates both buffer and WindowBlock;
        // every refusal must clean up earlier blocks and return `AllocError` without aborting).
        let mut ok_mut = false;
        for refuse_n in 0..8 {
          arena.refuse_after(Some(refuse_n));
          let res = assert_zero_global_allocs(|| {
            let mut s: &[u8] = &long_payload;
            copy_packvec_mut_via_mut(&mut s, &arena)
          });
          match res {
            Ok(bm) => {
              assert_eq!(bm.as_slice(), &long_payload);
              drop(bm);
              ok_mut = true;
              break;
            }
            Err(err) => {
              assert_eq!(err, TryReserveError::AllocError);
              arena.assert_clean();
            }
          }
        }
        assert!(
          ok_mut,
          "to_packvec_mut_0_2_in should succeed once refusals pass"
        );
        arena.refuse_after(None);
        arena.assert_clean();

        // Byte-cap refusal for `to_packvec_mut_0_2_in`.
        arena.set_max_live_bytes(Some(32));
        assert_zero_global_allocs(|| {
          let s: &[u8] = &long_payload;
          assert_eq!(
            s.to_packvec_mut_0_2_in(&arena).unwrap_err(),
            TryReserveError::AllocError
          );
        });
        arena.set_max_live_bytes(None);
        arena.assert_clean();
      }
    }
  }

  #[cfg(feature = "packvec_0_3")]
  mod packvec_0_3_allocator_tests {
    use super::*;
    use buffo::{Chunk, EmptyChunk};
    use packvec_0_3::{typenum::U0, Bytes, BytesMut, BytesMutN, BytesN, LocalVec, Vec, VecMut};

    fn has_shared_ownership() -> bool {
      Bytes::try_copy_from_slice(&[0u8; 64]).is_ok()
    }

    #[test]
    fn packvec_0_3_vec_and_local_vec_need_no_clone_or_default_and_never_touch_global() {
      let arena = CountingArena::new();
      let payload: [u8; 128] = core::array::from_fn(|i| i as u8);

      // Static `Vec<u8, S, SingleUseAlloc>` works with non-Clone, non-Default, sized allocator.
      static STATIC_BYTES: [u8; 40] = [0x5Au8; 40];
      assert_zero_global_allocs(|| {
        let mut s = Bytes::from_static_in(&STATIC_BYTES, arena.single_use());
        assert_eq!(s.remaining(), 40);
        let head = s.split_to(12);
        let tail = s.split_off(16);
        assert_eq!(head.buffer(), &[0x5A; 12]);
        assert_eq!(s.buffer(), &[0x5A; 16]);
        assert_eq!(tail.buffer(), &[0x5A; 12]);
        assert_eq!(arena.requests(), 0);
      });
      arena.assert_clean();

      // Heap `Vec<u8, S, SingleUseAlloc>` (when shared ownership is enabled): splitting an
      // already-shared handle allocates NOTHING (0 extra arena requests, 0 global allocs).
      if has_shared_ownership() {
        assert_zero_global_allocs(|| {
          let shared = Bytes::try_copy_from_slice_in(&payload, arena.single_use()).unwrap();
          let reqs_after_build = arena.requests();
          assert!(reqs_after_build >= 1);
          assert!(arena.live_blocks() >= 1);

          let seg = shared.segment(10..90);
          let mut left = shared.clone();
          let tail = left.split_off(64);
          let mut right = tail;
          let mid = right.split_to(32);

          assert_eq!(seg.buffer(), &payload[10..90]);
          assert_eq!(left.buffer(), &payload[..64]);
          assert_eq!(mid.buffer(), &payload[64..96]);
          assert_eq!(right.buffer(), &payload[96..]);
          assert_eq!(left.read_u32_be(), u32::from_be_bytes([0, 1, 2, 3]));
          assert_eq!(
            arena.requests(),
            reqs_after_build,
            "splitting an already-shared packvec::Vec must allocate nothing"
          );
          drop((shared, seg, left, mid, right));
        });
        arena.assert_clean();

        // Non-default `U0` and `BytesN<64>` over non-Clone `SingleUseAlloc`.
        assert_zero_global_allocs(|| {
          let mut z =
            Vec::<u8, U0, SingleUseAlloc<'_>>::try_copy_from_slice_in(&payload, arena.single_use())
              .unwrap();
          let reqs = arena.requests();
          let head = z.split_to(48);
          assert_eq!(head.buffer(), &payload[..48]);
          assert_eq!(z.buffer(), &payload[48..]);
          assert_eq!(arena.requests(), reqs);

          let mut wide =
            BytesN::<64, SingleUseAlloc<'_>>::try_copy_from_slice_in(&payload, arena.single_use())
              .unwrap();
          let reqs_w = arena.requests();
          let tail = wide.split_off(64);
          assert_eq!(wide.buffer(), &payload[..64]);
          assert_eq!(tail.buffer(), &payload[64..]);
          assert_eq!(arena.requests(), reqs_w);
          drop((z, head, wide, tail));
        });
        arena.assert_clean();
      }

      // `LocalVec<u8, S, SingleUseAlloc>` over non-Clone, non-Default, sized allocator works
      // with and without atomics and never allocates on splits/segments or touches Global.
      assert_zero_global_allocs(|| {
        let mut backing = std::vec::Vec::new_in(arena.single_use());
        backing.try_reserve_exact(payload.len()).unwrap();
        backing.extend_from_slice(&payload);
        let mut local: LocalVec<u8, packvec_0_3::DefaultSize, SingleUseAlloc<'_>> =
          LocalVec::try_from_vec(backing).unwrap();
        let reqs_after_build = arena.requests();
        assert!(reqs_after_build >= 1);

        let seg = local.segment(4..40);
        let head = local.split_to(32);
        let tail = local.split_off(64);
        assert_eq!(seg.buffer(), &payload[4..40]);
        assert_eq!(head.buffer(), &payload[..32]);
        assert_eq!(local.buffer(), &payload[32..96]);
        assert_eq!(tail.buffer(), &payload[96..]);
        assert_eq!(local.read_u16_be(), u16::from_be_bytes([32, 33]));
        assert_eq!(
          arena.requests(),
          reqs_after_build,
          "splitting a managed LocalVec must allocate nothing"
        );
        drop((local, seg, head, tail));
      });
      arena.assert_clean();
    }

    #[test]
    fn packvec_0_3_to_packvec_never_asks_custom_allocator() {
      let arena = CountingArena::new();
      let short_payload = b"short-inline";
      let long_payload: [u8; 128] = core::array::from_fn(|i| (i as u8).wrapping_mul(3));
      static STATIC_BYTES: [u8; 64] = [0x3Cu8; 64];

      // Refuse every request from the custom allocator right away for static and inline handles.
      arena.refuse_after(Some(0));
      let static_handle = Bytes::from_static_in(&STATIC_BYTES, &arena);
      let static_default = static_handle.to_packvec_0_3();
      assert_eq!(static_default.as_slice(), &STATIC_BYTES);
      assert!(core::ptr::eq(
        static_handle.as_ptr(),
        static_default.as_ptr()
      ));
      assert_eq!(arena.requests(), 0);

      let inline_handle = Bytes::try_copy_from_slice_in(short_payload, &arena).unwrap();
      let inline_default = inline_handle.to_packvec_0_3();
      assert_eq!(inline_default.as_slice(), short_payload);
      assert_eq!(arena.requests(), 0);
      arena.refuse_after(None);
      arena.assert_clean();

      // Heap handles over a custom allocator: refuse EVERY subsequent request once built.
      // `to_packvec_0_3` delegates to `Vec::to_default_bytes`, so the custom allocator is never
      // asked even once (including for an unshared adopted `Vec` over a custom allocator).
      #[cfg(all(target_has_atomic = "ptr", not(packvec_no_atomic)))]
      {
        let heap_handle = Bytes::try_copy_from_slice_in(&long_payload, &arena).unwrap();
        let reqs_before = arena.requests();
        assert!(reqs_before >= 1);
        arena.refuse_after(Some(0));

        let default_copy = heap_handle.to_packvec_0_3();
        assert_eq!(default_copy.as_slice(), &long_payload);
        assert_eq!(
          arena.requests(),
          reqs_before,
          "to_packvec_0_3 must never ask the custom allocator"
        );
        drop(heap_handle);
        arena.refuse_after(None);
        arena.assert_clean();
        assert_eq!(default_copy.as_slice(), &long_payload);
        drop(default_copy);

        // Refusing custom allocator (`&CountingArena` with `refuse_after(Some(0))`) holding a
        // heap `Vec` built by `try_from_vec`: `to_packvec_0_3` must still never ask `&arena`.
        let mut backing = std::vec::Vec::new_in(&arena);
        backing.try_reserve_exact(long_payload.len()).unwrap();
        backing.extend_from_slice(&long_payload);
        let adopted = Bytes::try_from_vec(backing).unwrap();
        let reqs_before_adopted = arena.requests();
        arena.refuse_after(Some(0));
        let copied = adopted.to_packvec_0_3();
        assert_eq!(copied.as_slice(), &long_payload);
        assert_eq!(
          arena.requests(),
          reqs_before_adopted,
          "to_packvec_0_3 must never ask a custom allocator on an adopted Vec"
        );
        drop((adopted, copied));
        arena.refuse_after(None);
        arena.assert_clean();
      }
      #[cfg(any(not(target_has_atomic = "ptr"), packvec_no_atomic))]
      {
        let _ = long_payload;
      }
    }

    #[test]
    fn packvec_0_3_vec_mut_over_borrowed_arena_never_touches_global() {
      let arena = CountingArena::new();
      let payload: [u8; 128] = core::array::from_fn(|i| (i as u8).wrapping_add(7));

      assert_zero_global_allocs(|| {
        let mut buf = BytesMut::try_copy_from_slice_in(&payload, &arena).unwrap();
        let reqs_before_boundary = arena.requests();
        assert!(reqs_before_boundary >= 1);

        // Boundary splits (`at == 0` and `at == len`) must allocate nothing.
        let empty_tail = Chunk::split_off(&mut buf, payload.len());
        assert!(empty_tail.is_empty());
        let empty_head = Chunk::split_to(&mut buf, 0);
        assert!(empty_head.is_empty());
        assert_eq!(arena.requests(), reqs_before_boundary);

        // Interior splits allocate only from `&arena`, never from Global.
        let seg = Chunk::segment(&buf, 8..88);
        assert_eq!(seg.buffer(), &payload[8..88]);
        let tail = Chunk::split_off(&mut buf, 64);
        assert_eq!(buf.buffer(), &payload[..64]);
        assert_eq!(tail.buffer(), &payload[64..]);

        let mut tail_mut = tail;
        let head2 = Chunk::split_to(&mut tail_mut, 32);
        assert_eq!(head2.buffer(), &payload[64..96]);
        assert_eq!(tail_mut.buffer(), &payload[96..]);
        assert_eq!(head2.remaining(), 32);

        // `U0` and `BytesMutN<64>` over `&arena`.
        let mut zero =
          VecMut::<u8, U0, &CountingArena>::try_copy_from_slice_in(&payload, &arena).unwrap();
        let z_tail = Chunk::split_off(&mut zero, 50);
        assert_eq!(zero.buffer(), &payload[..50]);
        assert_eq!(z_tail.buffer(), &payload[50..]);

        let mut wide =
          BytesMutN::<64, &CountingArena>::try_copy_from_slice_in(&payload, &arena).unwrap();
        let w_head = Chunk::split_to(&mut wide, 40);
        assert_eq!(w_head.buffer(), &payload[..40]);
        assert_eq!(wide.buffer(), &payload[40..]);

        drop((
          buf, empty_tail, empty_head, seg, tail_mut, head2, zero, z_tail, wide, w_head,
        ));
      });
      arena.assert_clean();
    }

    #[cfg(all(
      any(target_pointer_width = "64", target_pointer_width = "32"),
      target_has_atomic = "ptr",
      not(packvec_no_atomic)
    ))]
    #[test]
    fn packvec_0_3_two_word_cursor_change_promotes_while_wide_handle_does_not() {
      #[cfg(target_pointer_width = "64")]
      const TWO_WORDS: usize = 16;
      #[cfg(target_pointer_width = "32")]
      const TWO_WORDS: usize = 8;

      assert_eq!(
        core::mem::size_of::<BytesN<TWO_WORDS>>(),
        2 * core::mem::size_of::<usize>()
      );

      // Exact-capacity two-word `Vec` promotes on its first 1-byte `advance`, not on later ones.
      let mut adv = BytesN::<TWO_WORDS>::try_from_shared_vec(std::vec![0u8; 64]).unwrap();
      let (before, _) = global_alloc_counts();
      Chunk::advance(&mut adv, 1);
      let (after, _) = global_alloc_counts();
      assert_eq!(
        after - before,
        1,
        "exact-capacity two-word handle should promote on its first 1-byte advance"
      );
      assert_zero_global_allocs(|| Chunk::advance(&mut adv, 1));
      assert_eq!(adv.remaining(), 62);

      // Exact-capacity two-word `Vec` promotes on its first 1-byte `truncate`, not on later ones.
      let mut trunc = BytesN::<TWO_WORDS>::try_from_shared_vec(std::vec![0u8; 64]).unwrap();
      let (before, _) = global_alloc_counts();
      Chunk::truncate(&mut trunc, 63);
      let (after, _) = global_alloc_counts();
      assert_eq!(
        after - before,
        1,
        "exact-capacity two-word handle should promote on its first 1-byte truncate"
      );
      assert_zero_global_allocs(|| Chunk::truncate(&mut trunc, 62));
      assert_eq!(trunc.remaining(), 62);

      // Exact-capacity unadvanced two-word `VecMut::try_freeze` allocates no header on freeze
      // and promotes on its first 1-byte cursor change.
      let mut exact_mut = BytesMutN::<TWO_WORDS>::with_capacity(64);
      exact_mut.extend_from_slice(&[0u8; 64]);
      let (before_freeze, _) = global_alloc_counts();
      let mut frozen_exact = exact_mut.try_freeze().unwrap();
      let (after_freeze, _) = global_alloc_counts();
      assert_eq!(after_freeze, before_freeze);
      let (before_adv, _) = global_alloc_counts();
      Chunk::advance(&mut frozen_exact, 1);
      let (after_adv, _) = global_alloc_counts();
      assert_eq!(after_adv - before_adv, 1);

      // Spare-capacity two-word `VecMut::try_freeze` places its header during freeze, so
      // subsequent cursor changes allocate nothing.
      let mut spare_mut = BytesMutN::<TWO_WORDS>::with_capacity(128);
      spare_mut.extend_from_slice(&[0u8; 64]);
      let mut frozen_spare = spare_mut.try_freeze().unwrap();
      assert_zero_global_allocs(|| {
        Chunk::advance(&mut frozen_spare, 1);
        Chunk::truncate(&mut frozen_spare, 62);
      });
      assert_eq!(frozen_spare.remaining(), 62);

      // Control: four-word exact-capacity `Bytes` allocates nothing on 1-byte cursor changes.
      let mut wide = Bytes::from(std::vec![0u8; 64]);
      assert_zero_global_allocs(|| {
        Chunk::advance(&mut wide, 1);
        Chunk::truncate(&mut wide, 62);
      });
      assert_eq!(wide.remaining(), 62);
    }

    #[test]
    fn packvec_0_3_empty_chunk_over_custom_allocators() {
      let reqs_before = DefaultTestAlloc::requests();
      let live_before = DefaultTestAlloc::live_blocks();
      assert_zero_global_allocs(|| {
        // `Vec` uses `Vec::blank()`, requiring no `A: Default` bound (works with `SingleUseAlloc`).
        let v_non_default = <Bytes<SingleUseAlloc<'_>> as EmptyChunk>::empty();
        assert_eq!(v_non_default.remaining(), 0);
        let vz_non_default = <Vec<u8, U0, SingleUseAlloc<'_>> as EmptyChunk>::empty();
        assert_eq!(vz_non_default.remaining(), 0);

        let v = <Bytes<DefaultTestAlloc> as EmptyChunk>::empty();
        assert_eq!(v.remaining(), 0);
        let vz = <Vec<u8, U0, DefaultTestAlloc> as EmptyChunk>::empty();
        assert_eq!(vz.remaining(), 0);
        let vm = <BytesMut<DefaultTestAlloc> as EmptyChunk>::empty();
        assert_eq!(vm.remaining(), 0);
        let vmz = <VecMut<u8, U0, DefaultTestAlloc> as EmptyChunk>::empty();
        assert_eq!(vmz.remaining(), 0);
      });
      assert_eq!(DefaultTestAlloc::requests(), reqs_before);
      assert_eq!(DefaultTestAlloc::live_blocks(), live_before);
    }

    #[cfg(feature = "allocator_api")]
    mod packvec_0_3_allocator_api_tests {
      use super::*;
      use packvec_0_3::TryReserveError;

      fn copy_packvec_via_mut<C: Chunk, A: Allocator>(
        chunk: &mut C,
        alloc: A,
      ) -> Result<Bytes<A>, TryReserveError> {
        chunk.to_packvec_0_3_in(alloc)
      }

      fn copy_packvec_mut_via_mut<C: Chunk, A: Allocator>(
        chunk: &mut C,
        alloc: A,
      ) -> Result<BytesMut<A>, TryReserveError> {
        chunk.to_packvec_mut_0_3_in(alloc)
      }

      #[test]
      fn to_packvec_0_3_in_and_mut_in_zero_global_and_refuse_nth() {
        let arena = CountingArena::new();
        let short_payload = b"short-inline";
        let long_payload: [u8; 128] = core::array::from_fn(|i| (i as u8).wrapping_mul(5));

        // Short inline payloads fit without touching any allocator (even when request 0 is refused).
        arena.refuse_after(Some(0));
        assert_zero_global_allocs(|| {
          let mut s: &[u8] = short_payload;
          let b = copy_packvec_via_mut(&mut s, arena.single_use()).unwrap();
          assert_eq!(b.as_slice(), short_payload);
          let bm = copy_packvec_mut_via_mut(&mut s, arena.single_use()).unwrap();
          assert_eq!(bm.as_slice(), short_payload);
          assert_eq!(arena.requests(), 0);
        });
        arena.refuse_after(None);
        arena.assert_clean();

        // Long payload for `to_packvec_0_3_in`.
        if has_shared_ownership() {
          // Non-Clone, non-Default, sized `SingleUseAlloc`.
          assert_zero_global_allocs(|| {
            let mut s: &[u8] = &long_payload;
            let b = copy_packvec_via_mut(&mut s, arena.single_use()).unwrap();
            assert_eq!(b.as_slice(), &long_payload);
            assert!(arena.requests() >= 1);
            assert!(arena.live_blocks() >= 1);
            drop(b);
          });
          arena.assert_clean();

          // Refuse-nth sweep: every refusal returns `Err(TryReserveError::AllocError)`.
          let mut ok = false;
          for refuse_n in 0..8 {
            arena.refuse_after(Some(refuse_n));
            let res = assert_zero_global_allocs(|| {
              let mut s: &[u8] = &long_payload;
              copy_packvec_via_mut(&mut s, &arena)
            });
            match res {
              Ok(b) => {
                assert_eq!(b.as_slice(), &long_payload);
                drop(b);
                ok = true;
                break;
              }
              Err(err) => {
                assert_eq!(err, TryReserveError::AllocError);
                arena.assert_clean();
              }
            }
          }
          assert!(ok, "to_packvec_0_3_in should succeed once refusals pass");
          arena.refuse_after(None);
          arena.assert_clean();

          // Byte-cap refusal.
          arena.set_max_live_bytes(Some(32));
          assert_zero_global_allocs(|| {
            let s: &[u8] = &long_payload;
            assert_eq!(
              s.to_packvec_0_3_in(&arena).unwrap_err(),
              TryReserveError::AllocError
            );
          });
          arena.set_max_live_bytes(None);
          arena.assert_clean();
        } else {
          // Without shared ownership (`packvec_no_atomic`), returns `Bounded` cleanly.
          assert_zero_global_allocs(|| {
            let s: &[u8] = &long_payload;
            assert!(matches!(
              s.to_packvec_0_3_in(&arena),
              Err(TryReserveError::Bounded(_))
            ));
          });
          arena.assert_clean();
        }

        // Long payload for `to_packvec_mut_0_3_in` (works both with and without atomics).
        assert_zero_global_allocs(|| {
          let mut s: &[u8] = &long_payload;
          let bm = copy_packvec_mut_via_mut(&mut s, arena.single_use()).unwrap();
          assert_eq!(bm.as_slice(), &long_payload);
          assert!(arena.requests() >= 1);
          assert!(arena.live_blocks() >= 1);
          drop(bm);
        });
        arena.assert_clean();

        // Refuse-nth sweep for `to_packvec_mut_0_3_in`.
        let mut ok_mut = false;
        for refuse_n in 0..8 {
          arena.refuse_after(Some(refuse_n));
          let res = assert_zero_global_allocs(|| {
            let mut s: &[u8] = &long_payload;
            copy_packvec_mut_via_mut(&mut s, &arena)
          });
          match res {
            Ok(bm) => {
              assert_eq!(bm.as_slice(), &long_payload);
              drop(bm);
              ok_mut = true;
              break;
            }
            Err(err) => {
              assert_eq!(err, TryReserveError::AllocError);
              arena.assert_clean();
            }
          }
        }
        assert!(
          ok_mut,
          "to_packvec_mut_0_3_in should succeed once refusals pass"
        );
        arena.refuse_after(None);
        arena.assert_clean();

        // Byte-cap refusal for `to_packvec_mut_0_3_in`.
        arena.set_max_live_bytes(Some(32));
        assert_zero_global_allocs(|| {
          let s: &[u8] = &long_payload;
          assert_eq!(
            s.to_packvec_mut_0_3_in(&arena).unwrap_err(),
            TryReserveError::AllocError
          );
        });
        arena.set_max_live_bytes(None);
        arena.assert_clean();
      }
    }
  }
}
