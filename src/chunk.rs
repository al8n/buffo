use crate::must_non_zero;

use super::error::{
  OutOfBounds, TryAdvanceError, TryPeekAtError, TryPeekError, TryReadError, TrySegmentError,
};

use core::num::NonZeroUsize;
use core::ops::{Bound, RangeBounds};

use varing::Varint;

use super::error::{DecodeVarintAtError, DecodeVarintError};

use super::panic_advance;

pub use peeker::Peeker;
pub use ref_peeker::RefPeeker;

mod peeker;
mod ref_peeker;

macro_rules! peek_fixed {
  ($($ty:ident), +$(,)?) => {
    paste::paste! {
      $(
        #[doc = "Peeks a `" $ty "` value from the buffer in little-endian byte order without advancing the cursor."]
        ///
        /// Returns the decoded value. The buffer position remains unchanged after this operation.
        ///
        /// # Panics
        ///
        #[doc = "Panics if the buffer has fewer than `size_of::<" $ty ">()` bytes available."]
        /// Use the `*_checked` or `try_*` variants for non-panicking peeks.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert_eq!(buf.peek_" $ty "_le(), <" $ty ">::from_le_bytes((&data[..size_of::<" $ty ">()]).try_into().unwrap()));"]
        /// assert_eq!(buf.remaining(), data.len()); // Cursor unchanged
        /// ```
        #[inline]
        fn [<peek_ $ty _le>](&self) -> $ty {
          <$ty>::from_le_bytes(peek_array::<_, { core::mem::size_of::<$ty>() }>(self))
        }

        #[doc = "Peeks a `" $ty "` value from the buffer in little-endian byte order without advancing the cursor."]
        ///
        #[doc = "This is the non-panicking version of [`peek_" $ty "_le`](Chunk::peek_" $ty "_le)."]
        /// Returns `Some(value)` if sufficient data is available, otherwise returns `None`.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert!(buf.peek_" $ty "_le_checked().is_some());"]
        ///
        /// let small_buf = &[0x34][..];
        #[doc = "assert!(small_buf.peek_" $ty "_le_checked().is_none()); // Not enough bytes"]
        /// ```
        #[inline]
        fn [<peek_ $ty _le_checked>](&self) -> Option<$ty> {
          peek_array_checked::<_, { core::mem::size_of::<$ty>() }>(self).map(<$ty>::from_le_bytes)
        }

        #[doc = "Peeks a `" $ty "` value from the buffer in little-endian byte order without advancing the cursor."]
        ///
        #[doc = "This is the non-panicking version of [`peek_" $ty "_le`](Chunk::peek_" $ty "_le)."]
        /// Returns `Ok(value)` on success, or `Err(TryPeekError)` with details about
        /// requested vs available bytes.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert!(buf.try_peek_" $ty "_le().is_ok());"]
        ///
        /// let small_buf = &[0x34][..];
        #[doc = "let err = small_buf.try_peek_" $ty "_le().unwrap_err();"]
        /// // err contains details about requested vs available bytes
        /// ```
        #[inline]
        fn [<try_peek_ $ty _le>](&self) -> Result<$ty, TryPeekError> {
          try_peek_array::<_, { core::mem::size_of::<$ty>() }>(self).map(<$ty>::from_le_bytes)
        }

        #[doc = "Peeks a `" $ty "` value from the buffer in big-endian byte order without advancing the cursor."]
        ///
        /// Returns the decoded value. The buffer position remains unchanged after this operation.
        ///
        /// # Panics
        ///
        #[doc = "Panics if the buffer has fewer than `size_of::<" $ty ">()` bytes available."]
        /// Use the `*_checked` or `try_*` variants for non-panicking peeks.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert_eq!(buf.peek_" $ty "_be(), <" $ty ">::from_be_bytes((&data[..size_of::<" $ty ">()]).try_into().unwrap()));"]
        /// assert_eq!(buf.remaining(), data.len()); // Cursor unchanged
        /// ```
        #[inline]
        fn [<peek_ $ty _be>](&self) -> $ty {
          <$ty>::from_be_bytes(peek_array::<_, { core::mem::size_of::<$ty>() }>(self))
        }

        #[doc = "Peeks a `" $ty "` value from the buffer in big-endian byte order without advancing the cursor."]
        ///
        #[doc = "This is the non-panicking version of [`peek_" $ty "_be`](Chunk::peek_" $ty "_be)."]
        /// Returns `Some(value)` if sufficient data is available, otherwise returns `None`.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert!(buf.peek_" $ty "_be_checked().is_some());"]
        ///
        /// let small_buf = &[0x12][..];
        #[doc = "assert!(small_buf.peek_" $ty "_be_checked().is_none()); // Not enough bytes"]
        /// ```
        #[inline]
        fn [<peek_ $ty _be_checked>](&self) -> Option<$ty> {
          peek_array_checked::<_, { core::mem::size_of::<$ty>() }>(self).map(<$ty>::from_be_bytes)
        }

        #[doc = "Peeks a `" $ty "` value from the buffer in big-endian byte order without advancing the cursor."]
        ///
        #[doc = "This is the non-panicking version of [`peek_" $ty "_be`](Chunk::peek_" $ty "_be)."]
        /// Returns `Ok(value)` on success, or `Err(TryPeekError)` with details about
        /// requested vs available bytes.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert!(buf.try_peek_" $ty "_be().is_ok());"]
        ///
        /// let small_buf = &[0x12][..];
        #[doc = "let err = small_buf.try_peek_" $ty "_be().unwrap_err();"]
        /// // err contains details about requested vs available bytes
        /// ```
        #[inline]
        fn [<try_peek_ $ty _be>](&self) -> Result<$ty, TryPeekError> {
          try_peek_array::<_, { core::mem::size_of::<$ty>() }>(self).map(<$ty>::from_be_bytes)
        }

        #[doc = "Peeks a `" $ty "` value from the buffer in native-endian byte order without advancing the cursor."]
        ///
        /// The byte order depends on the target platform's endianness (little-endian on x86/x64,
        /// big-endian on some embedded platforms).
        ///
        /// Returns the decoded value. The buffer position remains unchanged after this operation.
        ///
        /// # Panics
        ///
        #[doc = "Panics if the buffer has fewer than `size_of::<" $ty ">()` bytes available."]
        /// Use the `*_checked` or `try_*` variants for non-panicking peeks.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "let value = buf.peek_" $ty "_ne();"]
        /// assert_eq!(buf.remaining(), data.len()); // Cursor unchanged
        /// ```
        #[inline]
        fn [<peek_ $ty _ne>](&self) -> $ty {
          <$ty>::from_ne_bytes(peek_array::<_, { core::mem::size_of::<$ty>() }>(self))
        }

        #[doc = "Peeks a `" $ty "` value from the buffer in native-endian byte order without advancing the cursor."]
        ///
        /// The byte order depends on the target platform's endianness.
        #[doc = "This is the non-panicking version of [`peek_" $ty "_ne`](Chunk::peek_" $ty "_ne)."]
        /// Returns `Some(value)` if sufficient data is available, otherwise returns `None`.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert!(buf.peek_" $ty "_ne_checked().is_some());"]
        ///
        /// let small_buf = &[0x34][..];
        #[doc = "assert!(small_buf.peek_" $ty "_ne_checked().is_none()); // Not enough bytes"]
        /// ```
        #[inline]
        fn [<peek_ $ty _ne_checked>](&self) -> Option<$ty> {
          peek_array_checked::<_, { core::mem::size_of::<$ty>() }>(self).map(<$ty>::from_ne_bytes)
        }

        #[doc = "Peeks a `" $ty "` value from the buffer in native-endian byte order without advancing the cursor."]
        ///
        /// The byte order depends on the target platform's endianness.
        #[doc = "This is the non-panicking version of [`peek_" $ty "_ne`](Chunk::peek_" $ty "_ne)."]
        /// Returns `Ok(value)` on success, or `Err(TryPeekError)` with details about
        /// requested vs available bytes.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert!(buf.try_peek_" $ty "_ne().is_ok());"]
        ///
        /// let small_buf = &[0x34][..];
        #[doc = "let err = small_buf.try_peek_" $ty "_ne().unwrap_err();"]
        /// // err contains details about requested vs available bytes
        /// ```
        #[inline]
        fn [<try_peek_ $ty _ne>](&self) -> Result<$ty, TryPeekError> {
          try_peek_array::<_, { core::mem::size_of::<$ty>() }>(self).map(<$ty>::from_ne_bytes)
        }

        #[doc = "Peeks a `" $ty "` value from the buffer at the specified offset in little-endian byte order."]
        ///
        /// Returns the decoded value without modifying the buffer position.
        /// The offset is relative to the current buffer position.
        ///
        /// # Panics
        ///
        #[doc = "Panics if `offset + size_of::<" $ty ">() > self.remaining()`."]
        /// Use the `*_checked` or `try_*` variants for non-panicking peeks.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "let value = buf.peek_" $ty "_le_at(2); // Peek at offset 2"]
        /// assert_eq!(buf.remaining(), data.len()); // Buffer unchanged
        /// ```
        #[inline]
        fn [<peek_ $ty _le_at>](&self, offset: usize) -> $ty {
          <$ty>::from_le_bytes(peek_array_at::<_, { core::mem::size_of::<$ty>() }>(self, offset))
        }

        #[doc = "Peeks a `" $ty "` value from the buffer at the specified offset in little-endian byte order."]
        ///
        #[doc = "This is the non-panicking version of [`peek_" $ty "_le_at`](Chunk::peek_" $ty "_le_at)."]
        /// Returns `Some(value)` if sufficient data is available at the offset, otherwise returns `None`.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert!(buf.peek_" $ty "_le_at_checked(2).is_some());"]
        #[doc = "assert!(buf.peek_" $ty "_le_at_checked(100).is_none()); // Out of bounds"]
        /// ```
        #[inline]
        fn [<peek_ $ty _le_at_checked>](&self, offset: usize) -> Option<$ty> {
          peek_array_at_checked::<_, { core::mem::size_of::<$ty>() }>(self, offset).map(<$ty>::from_le_bytes)
        }

        #[doc = "Peeks a `" $ty "` value from the buffer at the specified offset in little-endian byte order."]
        ///
        #[doc = "This is the non-panicking version of [`peek_" $ty "_le_at`](Chunk::peek_" $ty "_le_at)."]
        /// Returns `Ok(value)` on success, or `Err(TryPeekAtError)` with details about
        /// the error condition (out of bounds or insufficient data).
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert!(buf.try_peek_" $ty "_le_at(2).is_ok());"]
        #[doc = "let err = buf.try_peek_" $ty "_le_at(100).unwrap_err();"]
        /// // err contains details about the error
        /// ```
        #[inline]
        fn [<try_peek_ $ty _le_at>](&self, offset: usize) -> Result<$ty, TryPeekAtError> {
          try_peek_array_at::<_, { core::mem::size_of::<$ty>() }>(self, offset).map(<$ty>::from_le_bytes)
        }

        #[doc = "Peeks a `" $ty "` value from the buffer at the specified offset in big-endian byte order."]
        ///
        /// Returns the decoded value without modifying the buffer position.
        /// The offset is relative to the current buffer position.
        ///
        /// # Panics
        ///
        #[doc = "Panics if `offset + size_of::<" $ty ">() > self.remaining()`."]
        /// Use the `*_checked` or `try_*` variants for non-panicking peeks.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "let value = buf.peek_" $ty "_be_at(2); // Peek at offset 2"]
        /// assert_eq!(buf.remaining(), data.len()); // Buffer unchanged
        /// ```
        #[inline]
        fn [<peek_ $ty _be_at>](&self, offset: usize) -> $ty {
          <$ty>::from_be_bytes(peek_array_at::<_, { core::mem::size_of::<$ty>() }>(self, offset))
        }

        #[doc = "Peeks a `" $ty "` value from the buffer at the specified offset in big-endian byte order."]
        ///
        #[doc = "This is the non-panicking version of [`peek_" $ty "_be_at`](Chunk::peek_" $ty "_be_at)."]
        /// Returns `Some(value)` if sufficient data is available at the offset, otherwise returns `None`.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert!(buf.peek_" $ty "_be_at_checked(2).is_some());"]
        #[doc = "assert!(buf.peek_" $ty "_be_at_checked(100).is_none()); // Out of bounds"]
        /// ```
        #[inline]
        fn [<peek_ $ty _be_at_checked>](&self, offset: usize) -> Option<$ty> {
          peek_array_at_checked::<_, { core::mem::size_of::<$ty>() }>(self, offset).map(<$ty>::from_be_bytes)
        }

        #[doc = "Peeks a `" $ty "` value from the buffer at the specified offset in big-endian byte order."]
        ///
        #[doc = "This is the non-panicking version of [`peek_" $ty "_be_at`](Chunk::peek_" $ty "_be_at)."]
        /// Returns `Ok(value)` on success, or `Err(TryPeekAtError)` with details about
        /// the error condition (out of bounds or insufficient data).
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert!(buf.try_peek_" $ty "_be_at(2).is_ok());"]
        #[doc = "let err = buf.try_peek_" $ty "_be_at(100).unwrap_err();"]
        /// // err contains details about the error
        /// ```
        #[inline]
        fn [<try_peek_ $ty _be_at>](&self, offset: usize) -> Result<$ty, TryPeekAtError> {
          try_peek_array_at::<_, { core::mem::size_of::<$ty>() }>(self, offset).map(<$ty>::from_be_bytes)
        }

        #[doc = "Peeks a `" $ty "` value from the buffer at the specified offset in native-endian byte order."]
        ///
        /// The byte order depends on the target platform's endianness.
        /// Returns the decoded value without modifying the buffer position.
        /// The offset is relative to the current buffer position.
        ///
        /// # Panics
        ///
        #[doc = "Panics if `offset + size_of::<" $ty ">() > self.remaining()`."]
        /// Use the `*_checked` or `try_*` variants for non-panicking peeks.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "let value = buf.peek_" $ty "_ne_at(2); // Peek at offset 2"]
        /// assert_eq!(buf.remaining(), data.len()); // Buffer unchanged
        /// ```
        #[inline]
        fn [<peek_ $ty _ne_at>](&self, offset: usize) -> $ty {
          <$ty>::from_ne_bytes(peek_array_at::<_, { core::mem::size_of::<$ty>() }>(self, offset))
        }

        #[doc = "Peeks a `" $ty "` value from the buffer at the specified offset in native-endian byte order."]
        ///
        /// The byte order depends on the target platform's endianness.
        #[doc = "This is the non-panicking version of [`peek_" $ty "_ne_at`](Chunk::peek_" $ty "_ne_at)."]
        /// Returns `Some(value)` if sufficient data is available at the offset, otherwise returns `None`.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert!(buf.peek_" $ty "_ne_at_checked(2).is_some());"]
        #[doc = "assert!(buf.peek_" $ty "_ne_at_checked(100).is_none()); // Out of bounds"]
        /// ```
        #[inline]
        fn [<peek_ $ty _ne_at_checked>](&self, offset: usize) -> Option<$ty> {
          peek_array_at_checked::<_, { core::mem::size_of::<$ty>() }>(self, offset).map(<$ty>::from_ne_bytes)
        }

        #[doc = "Peeks a `" $ty "` value from the buffer at the specified offset in native-endian byte order."]
        ///
        /// The byte order depends on the target platform's endianness.
        #[doc = "This is the non-panicking version of [`peek_" $ty "_ne_at`](Chunk::peek_" $ty "_ne_at)."]
        /// Returns `Ok(value)` on success, or `Err(TryPeekAtError)` with details about
        /// the error condition (out of bounds or insufficient data).
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let buf = &data[..];
        #[doc = "assert!(buf.try_peek_" $ty "_ne_at(0).is_ok());"]
        #[doc = "let err = buf.try_peek_" $ty "_ne_at(100).unwrap_err();"]
        /// // err contains details about the error
        /// ```
        #[inline]
        fn [<try_peek_ $ty _ne_at>](&self, offset: usize) -> Result<$ty, TryPeekAtError> {
          try_peek_array_at::<_, { core::mem::size_of::<$ty>() }>(self, offset).map(<$ty>::from_ne_bytes)
        }
      )*
    }
  };
}

macro_rules! read_fixed {
  ($($ty:ident), +$(,)?) => {
    paste::paste! {
      $(
        #[doc = "Reads a `" $ty "` value from the buffer in little-endian byte order and advances the cursor."]
        ///
        #[doc = "Returns the decoded value and advances the cursor by `size_of::<" $ty ">()` bytes."]
        ///
        /// # Panics
        ///
        #[doc = "Panics if the buffer has fewer than `size_of::<" $ty ">()` bytes available."]
        /// Use the `*_checked` or `try_*` variants for non-panicking reads.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let mut buf = &data[..];
        #[doc = "let value = buf.read_" $ty "_le();"]
        #[doc = "assert_eq!(buf.remaining(), data.len() - size_of::<" $ty ">()); // Cursor advanced"]
        /// ```
        #[inline]
        fn [<read_ $ty _le>](&mut self) -> $ty {
          <$ty>::from_le_bytes(read_array::<_, { core::mem::size_of::<$ty>() }>(self))
        }

        #[doc = "Reads a `" $ty "` value from the buffer in little-endian byte order and advances the cursor."]
        ///
        #[doc = "This is the non-panicking version of [`read_" $ty "_le`](Chunk::read_" $ty "_le)."]
        /// Returns `Some(value)` and advances the cursor on success, or `None` if insufficient data.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let mut buf = &data[..];
        #[doc = "if let Some(value) = buf.read_" $ty "_le_checked() {"]
        #[doc = "    // Cursor advanced by size_of::<" $ty ">()"]
        /// } else {
        ///     // Not enough data, cursor unchanged
        /// }
        /// ```
        #[inline]
        fn [<read_ $ty _le_checked>](&mut self) -> Option<$ty> {
          read_array_checked::<_, { core::mem::size_of::<$ty>() }>(self).map(<$ty>::from_le_bytes)
        }

        #[doc = "Reads a `" $ty "` value from the buffer in little-endian byte order and advances the cursor."]
        ///
        #[doc = "This is the non-panicking version of [`read_" $ty "_le`](Chunk::read_" $ty "_le)."]
        /// Returns `Ok(value)` and advances the cursor on success, or `Err(TryReadError)`
        /// with details about requested vs available bytes.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let mut buf = &data[..];
        #[doc = "match buf.try_read_" $ty "_le() {"]
        ///     Ok(value) => {
        #[doc = "        // Cursor advanced by size_of::<" $ty ">()"]
        ///     },
        ///     Err(e) => {
        ///         // e contains details about requested vs available bytes
        ///     }
        /// }
        /// ```
        #[inline]
        fn [<try_read_ $ty _le>](&mut self) -> Result<$ty, TryReadError> {
          try_read_array::<_, { core::mem::size_of::<$ty>() }>(self).map(<$ty>::from_le_bytes)
        }

        #[doc = "Reads a `" $ty "` value from the buffer in big-endian byte order and advances the cursor."]
        ///
        #[doc = "Returns the decoded value and advances the cursor by `size_of::<" $ty ">()` bytes."]
        ///
        /// # Panics
        ///
        #[doc = "Panics if the buffer has fewer than `size_of::<" $ty ">()` bytes available."]
        /// Use the `*_checked` or `try_*` variants for non-panicking reads.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let mut buf = &data[..];
        #[doc = "let value = buf.read_" $ty "_be();"]
        #[doc = "assert_eq!(buf.remaining(), data.len() - size_of::<" $ty ">()); // Cursor advanced"]
        /// ```
        #[inline]
        fn [<read_ $ty _be>](&mut self) -> $ty {
          <$ty>::from_be_bytes(read_array::<_, { core::mem::size_of::<$ty>() }>(self))
        }

        #[doc = "Reads a `" $ty "` value from the buffer in big-endian byte order and advances the cursor."]
        ///
        #[doc = "This is the non-panicking version of [`read_" $ty "_be`](Chunk::read_" $ty "_be)."]
        /// Returns `Some(value)` and advances the cursor on success, or `None` if insufficient data.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let mut buf = &data[..];
        #[doc = "if let Some(value) = buf.read_" $ty "_be_checked() {"]
        #[doc = "    // Cursor advanced by size_of::<" $ty ">()"]
        /// } else {
        ///     // Not enough data, cursor unchanged
        /// }
        /// ```
        #[inline]
        fn [<read_ $ty _be_checked>](&mut self) -> Option<$ty> {
          read_array_checked::<_, { core::mem::size_of::<$ty>() }>(self).map(<$ty>::from_be_bytes)
        }

        #[doc = "Reads a `" $ty "` value from the buffer in big-endian byte order and advances the cursor."]
        ///
        #[doc = "This is the non-panicking version of [`read_" $ty "_be`](Chunk::read_" $ty "_be)."]
        /// Returns `Ok(value)` and advances the cursor on success, or `Err(TryReadError)`
        /// with details about requested vs available bytes.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let mut buf = &data[..];
        #[doc = "match buf.try_read_" $ty "_be() {"]
        ///     Ok(value) => {
        #[doc = "        // Cursor advanced by size_of::<" $ty ">()"]
        ///     },
        ///     Err(e) => {
        ///         // e contains details about requested vs available bytes
        ///     }
        /// }
        /// ```
        #[inline]
        fn [<try_read_ $ty _be>](&mut self) -> Result<$ty, TryReadError> {
          try_read_array::<_, { core::mem::size_of::<$ty>() }>(self).map(|val| { <$ty>::from_be_bytes(val) })
        }

        #[doc = "Reads a `" $ty "` value from the buffer in native-endian byte order and advances the cursor."]
        ///
        /// The byte order depends on the target platform's endianness (little-endian on x86/x64,
        /// big-endian on some embedded platforms).
        ///
        #[doc = "Returns the decoded value and advances the cursor by `size_of::<" $ty ">()` bytes."]
        ///
        /// # Panics
        ///
        #[doc = "Panics if the buffer has fewer than `size_of::<" $ty ">()` bytes available."]
        /// Use the `*_checked` or `try_*` variants for non-panicking reads.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let mut buf = &data[..];
        #[doc = "let value = buf.read_" $ty "_ne();"]
        #[doc = "assert_eq!(buf.remaining(), data.len() - size_of::<" $ty ">()); // Cursor advanced"]
        /// ```
        #[inline]
        fn [<read_ $ty _ne>](&mut self) -> $ty {
          <$ty>::from_ne_bytes(read_array::<_, { core::mem::size_of::<$ty>() }>(self))
        }

        #[doc = "Reads a `" $ty "` value from the buffer in native-endian byte order and advances the cursor."]
        ///
        /// The byte order depends on the target platform's endianness.
        #[doc = "This is the non-panicking version of [`read_" $ty "_ne`](Chunk::read_" $ty "_ne)."]
        /// Returns `Some(value)` and advances the cursor on success, or `None` if insufficient data.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let mut buf = &data[..];
        #[doc = "if let Some(value) = buf.read_" $ty "_ne_checked() {"]
        #[doc = "    // Cursor advanced by size_of::<" $ty ">()"]
        /// } else {
        ///     // Not enough data, cursor unchanged
        /// }
        /// ```
        #[inline]
        fn [<read_ $ty _ne_checked>](&mut self) -> Option<$ty> {
          read_array_checked::<_, { core::mem::size_of::<$ty>() }>(self).map(<$ty>::from_ne_bytes)
        }

        #[doc = "Reads a `" $ty "` value from the buffer in native-endian byte order and advances the cursor."]
        ///
        /// The byte order depends on the target platform's endianness.
        #[doc = "This is the non-panicking version of [`read_" $ty "_ne`](Chunk::read_" $ty "_ne)."]
        /// Returns `Ok(value)` and advances the cursor on success, or `Err(TryReadError)`
        /// with details about requested vs available bytes.
        ///
        /// # Examples
        ///
        /// ```rust
        /// use buffo::Chunk;
        ///
        /// let data = [147, 23, 89, 201, 156, 74, 33, 198, 67, 142, 91, 205, 38, 177, 124, 59, 183, 96, 241, 167, 82, 135, 49, 213];
        /// let mut buf = &data[..];
        #[doc = "match buf.try_read_" $ty "_ne() {"]
        ///     Ok(value) => {
        #[doc = "        // Cursor advanced by size_of::<" $ty ">()"]
        ///     },
        ///     Err(e) => {
        ///         // e contains details about requested vs available bytes
        ///     }
        /// }
        /// ```
        #[inline]
        fn [<try_read_ $ty _ne>](&mut self) -> Result<$ty, TryReadError> {
          try_read_array::<_, { core::mem::size_of::<$ty>() }>(self).map(<$ty>::from_ne_bytes)
        }
      )*
    }
  };
}

/// A trait for chunk-like buffer types (such as [`Chunk`] and `ChunkMut`) that can be
/// instantiated directly as empty.
pub trait EmptyChunk {
  /// Creates an empty buffer instance.
  ///
  /// The returned value must represent an empty view of the underlying data.
  /// For types implementing [`Chunk`], this implies `remaining() == 0` and
  /// `buffer().is_empty()`. For mutable chunk-like types (such as `ChunkMut`),
  /// this implies there are no readable or writable bytes available according
  /// to that type's API.
  ///
  /// This is a convenience method for creating an empty buffer of the implementing type.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::{Chunk, EmptyChunk};
  ///
  /// let empty_buf = <&[u8]>::empty();
  /// assert_eq!(empty_buf.remaining(), 0);
  /// assert!(empty_buf.buffer().is_empty());
  /// ```
  fn empty() -> Self
  where
    Self: Sized;
}

/// A trait for implementing custom buffers that can read and navigate through byte sequences.
///
/// **Coherence obligation:** an implementation must keep `buffer().len()` equal to
/// [`remaining()`](Chunk::remaining), and neither `buffer()` nor `remaining()` may panic.
/// The non-panicking default methods (the `*_checked` and `try_*` families) rely on this
/// invariant to stay panic-free and correct; an incoherent implementation can make them
/// panic or misbehave.
///
/// This trait provides a comprehensive set of methods for reading data from buffers with different
/// error handling strategies:
/// - **Panicking methods** (e.g., `read_*`): Fast operations that panic on insufficient data
/// - **Checked methods** (e.g., `*_checked`): Return `Option` - `None` on failure, `Some(value)` on success
/// - **Fallible methods** (e.g., `try_*`): Return `Result` with detailed error information
///
/// # Method Categories
///
/// - **Buffer inspection**: `remaining()`, `has_remaining()`, `buffer()`
/// - **Navigation**: `advance()`, `try_advance()`
/// - **Buffer manipulation**: `truncate()`, `split_to()`, `split_off()`, `segment()`
/// - **Peeking data**: `peek_u8()`, `peek_u16_le()`, etc. (read without advancing)
/// - **Reading data**: `read_u8()`, `read_u16_le()`, etc. (read and advance cursor)
///
/// # Allocation and out-of-memory behavior
///
/// `Chunk`'s navigation and splitting methods (`segment`, `try_segment`, `split_off`,
/// `split_off_checked`, `try_split_off`, `split_to`, `split_to_checked`, `try_split_to`,
/// `advance`, `try_advance`, `truncate`) have no allocation-error return channel. Whenever a
/// concrete buffer type must allocate to perform one of these operations, refused memory ends the
/// process via the allocation-failure handler — including in the `*_checked` and `try_*`
/// bounds-checked variants:
///
/// - **`&[u8]`**, **`RefPeeker`**, and `smol-bytes`'s inline `Buffer`: never allocate.
///   (`Peeker` delegates `segment`, `split_off`, and `split_to` to its inner `B::segment(..)`.)
/// - **`bytes::Bytes`** and **`smol-bytes` `Bytes` / `compact::Bytes`**: slicing or splitting an
///   already-shared or static handle allocates nothing; promoting a uniquely owned vector-backed
///   handle on its first split or segment can allocate a small shared header and abort on OOM.
/// - **`smol-bytes` `BytesMut`**: `segment` / `try_segment` copies the subslice into a new buffer,
///   and `split_off*` / `split_to*` can allocate; refused memory aborts.
/// - **`packvec` `Vec<u8, S>` / `Vec<u8, S, A>` (`Bytes` / `BytesN`)**: static handles, inline
///   handles, and handles with an existing managed shared header (e.g., from
///   `copy_from_slice_in`, `try_copy_from_slice_in`, `from_owner` / `from_owner_in`, or freezing
///   a mutable handle of three words or more) allocate nothing on `segment`, `try_segment`,
///   `split_off*`, `split_to*`, `advance`, and `truncate`.
///   A handle directly wrapping an `Arc<[u8]>` (`try_from_arc`) allocates a managed metadata
///   block for each resulting window whose hidden prefix or suffix exceeds the descriptor's
///   compact counts (up to one allocation on `segment`/`try_segment`/`advance`/`truncate`, and
///   up to two allocations on `split_off*`/`split_to*` when both halves overflow).
///   If constructed from an exact-capacity `std::vec::Vec` with a zero-sized, drop-free allocator
///   (such as `Global`) — including heap handles created via `copy_from_slice`,
///   `try_copy_from_slice`, or the default `Chunk::to_packvec*` conversions when longer than
///   `INLINE_CAPACITY` — an operation that creates another handle (`segment`, `try_segment`,
///   `split_off*`, `split_to*`) promotes it into a small shared header on first use, while
///   cursor-only changes (`advance`, `truncate`) allocate nothing while their hidden ends fit in
///   the descriptor's compact counts and promote once those counts overflow, except for two-word
///   handles, which promote on their first cursor change (`advance` with `count > 0`, or
///   `truncate` to a shorter non-zero length). Refused memory aborts on OOM.
/// - **`packvec` `VecMut<u8, S>` / `VecMut<u8, S, A>` (`BytesMut` / `BytesMutN`)**: `advance` and
///   `truncate` never allocate, and boundary splits (`at == 0` or `at == remaining()`)
///   short-circuit without allocating. An interior split (`0 < at < remaining()`) of a heap-backed
///   buffer through `split_off*` / `split_to*` allocates a small window block for each half (two
///   blocks on the first split of an exclusive window, one thereafter) when shared ownership is
///   enabled, or copies the smaller side into a new buffer without shared ownership; `segment` /
///   `try_segment` copies the subslice into an independent buffer. In all of these cases, refused
///   memory aborts the process. For handles of three words or more, freezing the mutable buffer
///   once with `try_freeze` removes that allocation risk from subsequent splits; an
///   exact-capacity, unadvanced two-word `Global` handle freezes without a shared header and
///   allocates one on its first split, `segment`, or cursor change (`advance` with `count > 0`,
///   or `truncate` to a shorter non-zero length), while one with spare capacity or a non-zero
///   start places its shared header during `try_freeze`.
/// - **`packvec` `LocalVec<u8, S>` / `LocalVec<u8, S, A>`**: handles backed by a managed owner or
///   adopted vector never allocate on `segment`, `split_*`, `advance`, or `truncate`. A handle
///   directly wrapping an `Rc<[u8]>` allocates a metadata `Rc` for each half whose hidden ends
///   exceed the compact counts (up to two allocations on a single `split_off*` or `split_to*` when
///   both halves overflow), and aborts on OOM if refused.
/// - **Infallible copy conversions** (`to_vec`, `to_bytes`, `to_bytes_mut`, `to_smol_bytes*`,
///   `to_packvec*`): allocate on the global allocator unless an implementation shares storage
///   without copying, and abort on OOM. With the `allocator_api` feature enabled, use the fallible
///   allocator-accepting twins (`to_vec_in`, `to_packvec_0_2_in`, `to_packvec_mut_0_2_in`,
///   `to_packvec_0_3_in`, `to_packvec_mut_0_3_in`) to receive an error instead.
pub trait Chunk {
  /// Returns the number of bytes available for reading in the buffer.
  ///
  /// This represents how many bytes can be read from the current cursor position
  /// to the end of the buffer.
  ///
  /// **Implementor obligation:** this must equal `buffer().len()` and must not panic.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let mut buf = &data[..];
  /// assert_eq!(buf.remaining(), 5);
  ///
  /// buf.advance(2);
  /// assert_eq!(buf.remaining(), 3);
  /// ```
  fn remaining(&self) -> usize;

  /// Returns the remaining bytes of the buffer as a slice.
  ///
  /// This provides direct access to all bytes from the current cursor position
  /// to the end of the buffer.
  ///
  /// **Implementor obligation:** the returned length must equal
  /// [`remaining()`](Chunk::remaining), and this method must not panic.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let mut buf = &data[..];
  /// assert_eq!(buf.buffer(), &[1, 2, 3, 4, 5]);
  ///
  /// buf.advance(2);
  /// assert_eq!(buf.buffer(), &[3, 4, 5]);
  /// ```
  fn buffer(&self) -> &[u8];

  /// Returns a slice of the buffer starting from the specified offset.
  ///
  /// This is similar to [`buffer`](Chunk::buffer) but starts from the given offset
  /// rather than the current cursor position.
  ///
  /// # Panics
  ///
  /// Panics if `offset > self.remaining()`.
  /// Use [`buffer_from_checked`](Chunk::buffer_from_checked) for non-panicking access.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1u8, 2, 3, 4, 5];
  /// let buf = &data[..];
  ///
  /// assert_eq!(buf.buffer(), &[1, 2, 3, 4, 5]);
  /// assert_eq!(buf.buffer_from(2), &[3, 4, 5]);
  /// ```
  #[inline]
  fn buffer_from(&self, offset: usize) -> &[u8] {
    &self.buffer()[offset..]
  }

  /// Returns a slice of the buffer starting from the specified offset.
  ///
  /// This is the non-panicking version of [`buffer_from`](Chunk::buffer_from).
  /// Returns `Some(slice)` if `offset <= self.remaining()`, otherwise returns `None`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1u8, 2, 3, 4, 5];
  /// let buf = &data[..];
  ///
  /// assert_eq!(buf.buffer_from_checked(2), Some(&[3, 4, 5][..]));
  /// assert!(buf.buffer_from_checked(5).unwrap().is_empty()); // empty buffer
  /// assert_eq!(buf.buffer_from_checked(10), None); // Out of bounds
  /// ```
  #[inline]
  fn buffer_from_checked(&self, offset: usize) -> Option<&[u8]> {
    if offset > self.remaining() {
      None
    } else {
      Some(&self.buffer()[offset..])
    }
  }

  /// Advances the internal cursor by the specified number of bytes.
  ///
  /// This moves the read position forward, making the advanced bytes no longer
  /// available for reading. The operation consumes the bytes without returning them.
  ///
  /// # Panics
  ///
  /// Panics if `cnt > self.remaining()`.
  /// Use [`try_advance`](Chunk::try_advance) for non-panicking advancement.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let mut buf = &data[..];
  ///
  /// buf.advance(2);
  /// assert_eq!(buf.remaining(), 3);
  /// assert_eq!(buf.buffer(), &[3, 4, 5]);
  /// ```
  fn advance(&mut self, cnt: usize);

  /// Returns a slice containing the first `len` bytes of the buffer.
  ///
  /// This provides access to a prefix of the buffer for efficient manipulation
  /// of a specific portion without affecting the rest of the buffer.
  ///
  /// # Panics
  ///
  /// Panics if `len > self.remaining()`.
  /// Use [`prefix_checked`](Chunk::prefix_checked) for non-panicking access.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let mut buf = [1u8, 2, 3, 4, 5];
  /// let slice = &buf[..];
  /// let prefix = Chunk::prefix(&slice, 3);
  /// assert_eq!(prefix, [1u8, 2, 3].as_slice());
  /// ```
  #[inline]
  fn prefix(&self, len: usize) -> &[u8] {
    &self.buffer()[..len]
  }

  /// Returns a slice containing the first `len` bytes of the buffer.
  ///
  /// This is the non-panicking version of [`prefix`](Chunk::prefix).
  /// Returns `Some(slice)` if `len <= self.remaining()`, otherwise returns `None`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let mut buf = [1u8, 2, 3, 4, 5];
  ///
  /// assert_eq!(Chunk::prefix_checked(&&buf[..], 3).unwrap(), &[1, 2, 3]);
  /// assert_eq!(Chunk::prefix_checked(&&buf[..], 5).unwrap(), &[1, 2, 3, 4, 5]);
  /// assert!(Chunk::prefix_checked(&&buf[..], 10).is_none());
  /// ```
  #[inline]
  fn prefix_checked(&self, len: usize) -> Option<&[u8]> {
    if self.remaining() < len {
      None
    } else {
      Some(&self.buffer()[..len])
    }
  }

  /// Returns a slice containing the last `len` bytes of the buffer.
  ///
  /// This provides access to a suffix of the buffer for efficient manipulation
  /// of the trailing portion without affecting the rest of the buffer.
  ///
  /// # Panics
  ///
  /// Panics if `len > self.remaining()`.
  /// Use [`suffix_checked`](Chunk::suffix_checked) for non-panicking access.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let mut buf = [1u8, 2, 3, 4, 5];
  ///
  /// let slice = &buf[..];
  /// let suffix = Chunk::suffix(&slice, 2);
  /// assert_eq!(suffix, &[4, 5]);
  /// ```
  #[inline]
  fn suffix(&self, len: usize) -> &[u8] {
    let total_len = self.remaining();
    &self.buffer()[total_len - len..]
  }

  /// Returns a slice containing the last `len` bytes of the buffer.
  ///
  /// This is the non-panicking version of [`suffix`](Chunk::suffix).
  /// Returns `Some(slice)` if `len <= self.remaining()`, otherwise returns `None`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let mut buf = [1u8, 2, 3, 4, 5];
  /// let slice = &buf[..];
  /// assert_eq!(Chunk::suffix_checked(&slice, 2).unwrap(), &[4, 5]);
  /// assert_eq!(Chunk::suffix_checked(&slice, 5).unwrap(), &[1, 2, 3, 4, 5]);
  /// assert!(Chunk::suffix_checked(&slice, 10).is_none());
  /// ```
  #[inline]
  fn suffix_checked(&self, len: usize) -> Option<&[u8]> {
    self
      .remaining()
      .checked_sub(len)
      .map(|start| &self.buffer()[start..])
  }

  /// Creates an independent buffer containing a segment of the current buffer's data.
  ///
  /// This method returns a new buffer instance that represents a portion of the current
  /// buffer defined by the given range. The original buffer remains unchanged,
  /// and the new buffer has its own independent cursor starting at the beginning of the segment.
  ///
  /// # Panics
  ///
  /// Panics if the range is out of bounds relative to the current buffer's available data.
  /// Use [`try_segment`](Chunk::try_segment) for non-panicking bounds checks.
  ///
  /// # Allocation
  ///
  /// See [`Chunk#allocation-and-out-of-memory-behavior`]. Mutable buffer types (such as
  /// `packvec::VecMut` and `smol-bytes`'s `BytesMut`) copy the subslice into an independent
  /// buffer and abort on OOM if allocation is refused; static handles and immutable handles
  /// with an existing shared header allocate nothing, while direct `Arc`/`Rc` handles allocate
  /// a metadata block if the narrowed window overflows compact hidden-end counts and abort on
  /// OOM if refused.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = b"Hello, World!";
  /// let buf = &data[..];
  ///
  /// let hello = buf.segment(0..5);
  /// let world = buf.segment(7..12);
  ///
  /// assert_eq!(hello.buffer(), b"Hello");
  /// assert_eq!(world.buffer(), b"World");
  /// // Original buffer unchanged
  /// assert_eq!(buf.remaining(), 13);
  /// ```
  fn segment(&self, range: impl RangeBounds<usize>) -> Self
  where
    Self: Sized;

  /// Shortens the buffer to the specified length, keeping the first `len` bytes.
  ///
  /// If `len` is greater than the buffer's current available bytes, this has no effect.
  /// This operation cannot fail and does not panic on its own, though releasing the last handle
  /// to a custom owner (for example via `bytes::Bytes::from_owner` or
  /// `packvec::Bytes::from_owner`) runs that owner's `Drop` implementation and will propagate any
  /// panic it raises. See [`Chunk#allocation-and-out-of-memory-behavior`] for OOM behavior on
  /// handles that promote on overflow.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let mut buf = &data[..];
  ///
  /// buf.truncate(3);
  /// assert_eq!(buf.remaining(), 3);
  /// assert_eq!(buf.buffer(), &[1, 2, 3]);
  ///
  /// // Truncating to a length >= available has no effect
  /// buf.truncate(10);
  /// assert_eq!(buf.remaining(), 3);
  /// ```
  fn truncate(&mut self, len: usize);

  /// Splits the buffer into two at the given index.
  ///
  /// Afterwards `self` contains elements `[0, at)`, and the returned buffer
  /// contains elements `[at, remaining())`. The memory layout remains unchanged.
  ///
  /// **Implementor Notes:** This should be an `O(1)` operation.
  ///
  /// # Panics
  ///
  /// Panics if `at > self.remaining()`.
  /// Use [`split_off_checked`](Chunk::split_off_checked) or
  /// [`try_split_off`](Chunk::try_split_off) for non-panicking bounds checks.
  ///
  /// # Allocation
  ///
  /// See [`Chunk#allocation-and-out-of-memory-behavior`]. Splitting a static handle or an
  /// immutable handle with an existing shared header allocates nothing; direct `Arc`/`Rc` handles
  /// can allocate a metadata block for each half whose hidden ends overflow compact counts (up to
  /// two allocations), and an interior split of a heap-backed `packvec::VecMut` allocates a small
  /// block per half. Refused memory aborts on OOM, including in `split_off_checked` and
  /// `try_split_off`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let mut buf = &data[..];
  ///
  /// let tail = Chunk::split_off(&mut buf, 2);
  /// assert_eq!(buf.buffer(), &[1, 2]);
  /// assert_eq!(tail.buffer(), &[3, 4, 5]);
  /// ```
  #[must_use = "consider Chunk::truncate if you don't need the other half"]
  fn split_off(&mut self, at: usize) -> Self
  where
    Self: Sized;

  /// Splits the buffer into two at the given index.
  ///
  /// This is the non-panicking version of [`split_off`](Chunk::split_off).
  /// Returns `Some((left, right))` if `at <= self.remaining()`, otherwise returns `None`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let mut buf = &data[..];
  ///
  /// assert!(Chunk::split_off_checked(&mut buf, 2).is_some());
  ///
  /// let mut small_buf = &[1u8][..];
  /// assert!(Chunk::split_off_checked(&mut small_buf, 5).is_none());
  /// ```
  #[must_use = "consider Chunk::truncate if you don't need the other half"]
  fn split_off_checked(&mut self, at: usize) -> Option<Self>
  where
    Self: Sized,
  {
    if at > self.remaining() {
      None
    } else {
      Some(self.split_off(at))
    }
  }

  /// Splits the buffer into two at the given index.
  ///
  /// This is the non-panicking version of [`split_off`](Chunk::split_off) that
  /// returns detailed error information on failure.
  /// Returns `Ok(right_half)` on success, or `Err(OutOfBounds)` with details about
  /// the attempted split position and available bytes.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let mut buf = &data[..];
  ///
  /// assert!(Chunk::try_split_off(&mut buf, 2).is_ok());
  ///
  /// let mut small_buf = &[1u8][..];
  /// let err = Chunk::try_split_off(&mut small_buf, 5).unwrap_err();
  /// // err contains details about requested vs available
  /// ```
  #[must_use = "consider Chunk::truncate if you don't need the other half"]
  fn try_split_off(&mut self, at: usize) -> Result<Self, OutOfBounds>
  where
    Self: Sized,
  {
    if at > self.remaining() {
      Err(OutOfBounds::new(at, self.remaining()))
    } else {
      Ok(self.split_off(at))
    }
  }

  /// Splits the buffer into two at the given index.
  ///
  /// Afterwards `self` contains elements `[at, remaining())`, and the returned
  /// buffer contains elements `[0, at)`.
  ///
  /// **Implementor Notes:** This should be an `O(1)` operation.
  ///
  /// # Panics
  ///
  /// Panics if `at > self.remaining()`.
  /// Use [`split_to_checked`](Chunk::split_to_checked) or
  /// [`try_split_to`](Chunk::try_split_to) for non-panicking bounds checks.
  ///
  /// # Allocation
  ///
  /// See [`Chunk#allocation-and-out-of-memory-behavior`]. Splitting a static handle or an
  /// immutable handle with an existing shared header allocates nothing; direct `Arc`/`Rc` handles
  /// can allocate a metadata block for each half whose hidden ends overflow compact counts (up to
  /// two allocations), and an interior split of a heap-backed `packvec::VecMut` allocates a small
  /// block per half. Refused memory aborts on OOM, including in `split_to_checked` and
  /// `try_split_to`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = b"hello world";
  /// let mut buf = &data[..];
  ///
  /// let hello = buf.split_to(5);
  /// assert_eq!(hello.buffer(), b"hello");
  /// assert_eq!(buf.buffer(), b" world");
  /// ```
  #[must_use = "consider Chunk::advance if you don't need the other half"]
  fn split_to(&mut self, at: usize) -> Self
  where
    Self: Sized;

  /// Splits the buffer into two at the given index.
  ///
  /// This is the non-panicking version of [`split_to`](Chunk::split_to).
  /// Returns `Some(left_half)` if `at <= self.remaining()`, otherwise returns `None`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let mut buf = &data[..];
  ///
  /// assert!(Chunk::split_to_checked(&mut buf, 3).is_some());
  /// assert!(Chunk::split_to_checked(&mut buf, 10).is_none());
  /// ```
  #[must_use = "consider Chunk::advance if you don't need the other half"]
  fn split_to_checked(&mut self, at: usize) -> Option<Self>
  where
    Self: Sized,
  {
    if at > self.remaining() {
      None
    } else {
      Some(self.split_to(at))
    }
  }

  /// Splits the buffer into two at the given index.
  ///
  /// This is the non-panicking version of [`split_to`](Chunk::split_to) that
  /// returns detailed error information on failure.
  /// Returns `Ok(left_half)` on success, or `Err(OutOfBounds)` with details about
  /// the attempted split position and available bytes.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let mut buf = &data[..];
  ///
  /// assert!(Chunk::try_split_to(&mut buf, 3).is_ok());
  ///
  /// let err = Chunk::try_split_to(&mut buf, 10).unwrap_err();
  /// // err contains detailed information about the failure
  /// ```
  #[must_use = "consider Chunk::advance if you don't need the other half"]
  fn try_split_to(&mut self, at: usize) -> Result<Self, OutOfBounds>
  where
    Self: Sized,
  {
    if at > self.remaining() {
      Err(OutOfBounds::new(at, self.remaining()))
    } else {
      Ok(self.split_to(at))
    }
  }

  /// Returns `true` if there are bytes available for reading in the buffer.
  ///
  /// This is equivalent to `self.remaining() > 0`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1, 2, 3];
  /// let mut buf = &data[..];
  /// assert!(Chunk::has_remaining(&buf));
  ///
  /// buf.advance(3);
  /// assert!(!Chunk::has_remaining(&buf));
  /// ```
  fn has_remaining(&self) -> bool {
    self.remaining() > 0
  }

  /// Attempts to advance the internal cursor by the specified number of bytes.
  ///
  /// This is the non-panicking version of [`advance`](Chunk::advance).
  /// Returns `Ok(())` if the advancement was successful, or `Err(TryAdvanceError)`
  /// with details about requested vs available bytes.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let mut buf = &data[..];
  ///
  /// assert!(buf.try_advance(3).is_ok());
  /// assert_eq!(buf.remaining(), 2);
  ///
  /// let err = buf.try_advance(5).unwrap_err();
  /// // err contains details about requested vs available
  /// ```
  fn try_advance(&mut self, cnt: usize) -> Result<(), TryAdvanceError> {
    if cnt == 0 {
      return Ok(());
    }

    let remaining = self.remaining();
    if remaining < cnt {
      return Err(TryAdvanceError::new(must_non_zero(cnt), remaining));
    }

    self.advance(cnt);
    Ok(())
  }

  /// Attempts to create a new buffer containing a segment of the current buffer's data.
  ///
  /// The returned buffer is independent with its own cursor starting at the beginning of the segment.
  /// The original buffer remains unchanged. This is the non-panicking version of
  /// [`segment`](Chunk::segment).
  ///
  /// Returns `Ok(segment)` if the range is valid, or `Err(TrySegmentError)` if the range
  /// extends beyond the current buffer's available data.
  ///
  /// # Allocation
  ///
  /// The `try_` prefix covers range validation only; if the implementing buffer allocates to
  /// construct the segment (see [`Chunk#allocation-and-out-of-memory-behavior`]), refused memory
  /// still aborts the process.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = b"Hello, World!";
  /// let buf = &data[..];
  ///
  /// assert!(buf.try_segment(0..5).is_ok());
  /// assert!(buf.try_segment(0..20).is_err()); // Out of bounds
  /// ```
  #[inline]
  fn try_segment(&self, range: impl RangeBounds<usize>) -> Result<Self, TrySegmentError>
  where
    Self: Sized,
  {
    check_segment(range, self.remaining()).map(|(start, end)| self.segment(start..end))
  }

  // Macro generates peek methods for primitive types
  peek_fixed!(u16, u32, u64, u128, i16, i32, i64, i128, f32, f64);

  // Macro generates read methods for primitive types
  read_fixed!(u16, u32, u64, u128, i16, i32, i64, i128, f32, f64);

  /// Peeks a `u8` value from the buffer without advancing the internal cursor.
  ///
  /// Returns the first byte from the buffer without consuming it.
  /// The buffer position remains unchanged after this operation.
  ///
  /// # Panics
  ///
  /// Panics if the buffer is empty.
  /// Use [`peek_u8_checked`](Chunk::peek_u8_checked) for non-panicking peeks.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [42, 1, 2, 3];
  /// let buf = &data[..];
  ///
  /// assert_eq!(buf.peek_u8(), 42);
  /// assert_eq!(buf.remaining(), 4); // Unchanged
  /// ```
  #[inline]
  fn peek_u8(&self) -> u8 {
    self.buffer()[0]
  }

  /// Peeks a `u8` value from the buffer without advancing the internal cursor.
  ///
  /// This is the non-panicking version of [`peek_u8`](Chunk::peek_u8).
  /// Returns `Some(byte)` if data is available, otherwise returns `None`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [42];
  /// let buf = &data[..];
  /// assert_eq!(buf.peek_u8_checked(), Some(42));
  ///
  /// let empty_buf = &[][..];
  /// assert_eq!(empty_buf.peek_u8_checked(), None);
  /// ```
  #[inline]
  fn peek_u8_checked(&self) -> Option<u8> {
    self.buffer().first().copied()
  }

  /// Peeks a `u8` value from the buffer without advancing the internal cursor.
  ///
  /// This is the non-panicking version of [`peek_u8`](Chunk::peek_u8).
  /// Returns `Ok(byte)` if data is available, otherwise returns `Err`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [42];
  /// let buf = &data[..];
  /// assert_eq!(buf.peek_u8_checked(), Some(42));
  ///
  /// let empty_buf = &[][..];
  /// assert!(empty_buf.try_peek_u8().is_err());
  /// ```
  #[inline]
  fn try_peek_u8(&self) -> Result<u8, TryPeekError> {
    self
      .buffer()
      .first()
      .copied()
      .ok_or_else(|| TryPeekError::new(super::NON_ZERO_1, self.remaining()))
  }

  /// Peeks a `u8` value from the buffer at the specified offset without advancing the cursor.
  ///
  /// Returns the byte at the given offset without consuming it.
  /// The buffer position remains unchanged after this operation.
  ///
  /// # Panics
  ///
  /// Panics if `offset >= self.remaining()`.
  /// Use [`peek_u8_at_checked`](Chunk::peek_u8_at_checked) for non-panicking peeks.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [42, 1, 2, 3];
  /// let buf = &data[..];
  ///
  /// assert_eq!(buf.peek_u8_at(0), 42);
  /// assert_eq!(buf.peek_u8_at(2), 2);
  /// assert_eq!(buf.remaining(), 4); // Unchanged
  /// ```
  #[inline]
  fn peek_u8_at(&self, offset: usize) -> u8 {
    self.buffer_from(offset)[0]
  }

  /// Peeks a `u8` value from the buffer at the specified offset without advancing the cursor.
  ///
  /// This is the non-panicking version of [`peek_u8_at`](Chunk::peek_u8_at).
  /// Returns `Some(byte)` if the offset is valid, otherwise returns `None`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [42, 1, 2];
  /// let buf = &data[..];
  /// assert_eq!(buf.peek_u8_at_checked(1), Some(1));
  /// assert_eq!(buf.peek_u8_at_checked(10), None);
  /// ```
  #[inline]
  fn peek_u8_at_checked(&self, offset: usize) -> Option<u8> {
    self.buffer().get(offset).copied()
  }

  /// Peeks a `u8` value from the buffer at the specified offset without advancing the cursor.
  ///
  /// This is the non-panicking version of [`peek_u8_at`](Chunk::peek_u8_at).
  /// Returns `Ok(byte)` if the offset is valid, otherwise returns `Err(TryPeekAtError)`.
  ///
  /// # Errors
  ///
  /// An `offset` strictly past the end returns `OutOfBounds`, while `offset == remaining()`
  /// (in range, but with no byte to read) returns `InsufficientData`. This read-side
  /// boundary at `offset == len` is the deliberate opposite of the write-side `put_*_at`,
  /// where `offset == remaining_mut()` returns `OutOfBounds`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [42, 1, 2];
  /// let buf = &data[..];
  /// assert_eq!(buf.try_peek_u8_at(1), Ok(1));
  ///
  /// let err = buf.try_peek_u8_at(10).unwrap_err();
  /// // err contains details about the error
  /// ```
  #[inline]
  fn try_peek_u8_at(&self, offset: usize) -> Result<u8, TryPeekAtError> {
    let buffer = self.buffer();
    let buf_len = buffer.len();

    // Two-stage taxonomy, mirroring `try_peek_array_at`: an offset strictly past the
    // end is `OutOfBounds`, while an in-range offset with too few bytes (for a single
    // byte, exactly `offset == buf_len`) is `InsufficientData`.
    match buf_len.checked_sub(offset) {
      None => Err(TryPeekAtError::out_of_bounds(offset, buf_len)),
      Some(0) => Err(TryPeekAtError::insufficient_data_with_requested(
        0,
        offset,
        super::NON_ZERO_1,
      )),
      Some(_) => Ok(buffer[offset]),
    }
  }

  /// Peeks an `i8` value from the buffer at the specified offset without advancing the cursor.
  ///
  /// Returns the byte at the given offset as a signed integer without consuming it.
  /// The buffer position remains unchanged after this operation.
  ///
  /// # Panics
  ///
  /// Panics if `offset >= self.remaining()`.
  /// Use [`peek_i8_at_checked`](Chunk::peek_i8_at_checked) for non-panicking peeks.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [255u8, 1, 2, 3]; // 255 as i8 is -1
  /// let buf = &data[..];
  ///
  /// assert_eq!(buf.peek_i8_at(0), -1);
  /// assert_eq!(buf.remaining(), 4); // Unchanged
  /// ```
  #[inline]
  fn peek_i8_at(&self, offset: usize) -> i8 {
    self.peek_u8_at(offset) as i8
  }

  /// Peeks an `i8` value from the buffer at the specified offset without advancing the cursor.
  ///
  /// This is the non-panicking version of [`peek_i8_at`](Chunk::peek_i8_at).
  /// Returns `Some(byte)` if the offset is valid, otherwise returns `None`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [255u8, 1, 2]; // 255 as i8 is -1
  /// let buf = &data[..];
  /// assert_eq!(buf.peek_i8_at_checked(0), Some(-1));
  /// assert_eq!(buf.peek_i8_at_checked(10), None);
  /// ```
  #[inline]
  fn peek_i8_at_checked(&self, offset: usize) -> Option<i8> {
    self.peek_u8_at_checked(offset).map(|v| v as i8)
  }

  /// Peeks an `i8` value from the buffer at the specified offset without advancing the cursor.
  ///
  /// This is the non-panicking version of [`peek_i8_at`](Chunk::peek_i8_at).
  /// Returns `Ok(byte)` if the offset is valid, otherwise returns `Err(TryPeekAtError)`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [255u8, 1, 2]; // 255 as i8 is -1
  /// let buf = &data[..];
  /// assert_eq!(buf.try_peek_i8_at(0), Ok(-1));
  ///
  /// let err = buf.try_peek_i8_at(10).unwrap_err();
  /// // err contains details about the error
  /// ```
  #[inline]
  fn try_peek_i8_at(&self, offset: usize) -> Result<i8, TryPeekAtError> {
    self.try_peek_u8_at(offset).map(|v| v as i8)
  }

  /// Reads a `u8` value from the buffer and advances the internal cursor.
  ///
  /// Returns the first byte from the buffer and advances the cursor by 1 byte.
  ///
  /// # Panics
  ///
  /// Panics if the buffer is empty.
  /// Use [`read_u8_checked`](Chunk::read_u8_checked) for non-panicking reads.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [42, 1, 2, 3];
  /// let mut buf = &data[..];
  ///
  /// assert_eq!(buf.read_u8(), 42);
  /// assert_eq!(buf.remaining(), 3); // Cursor advanced
  /// ```
  #[inline]
  fn read_u8(&mut self) -> u8 {
    let val = self.peek_u8();
    self.advance(1);
    val
  }

  /// Reads a `u8` value from the buffer and advances the internal cursor.
  ///
  /// This is the non-panicking version of [`read_u8`](Chunk::read_u8).
  /// Returns `Some(byte)` and advances the cursor on success, or `None` if the buffer is empty.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [42];
  /// let mut buf = &data[..];
  ///
  /// assert_eq!(buf.read_u8_checked(), Some(42));
  /// assert_eq!(buf.remaining(), 0);
  ///
  /// assert_eq!(buf.read_u8_checked(), None); // Empty now
  /// ```
  #[inline]
  fn read_u8_checked(&mut self) -> Option<u8> {
    self.peek_u8_checked().inspect(|_| {
      self.advance(1);
    })
  }

  /// Reads a `u8` value from the buffer and advances the internal cursor.
  ///
  /// This is the non-panicking version of [`read_u8`](Chunk::read_u8).
  /// Returns `Ok(byte)` and advances the cursor on success, or `Err` if the buffer is empty.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [42];
  /// let mut buf = &data[..];
  ///
  /// assert_eq!(buf.read_u8_checked(), Some(42));
  /// assert_eq!(buf.remaining(), 0);
  ///
  /// assert!(buf.try_read_u8().is_err()); // Empty now
  /// ```
  #[inline]
  fn try_read_u8(&mut self) -> Result<u8, TryReadError> {
    self
      .read_u8_checked()
      .ok_or_else(|| TryReadError::new(super::NON_ZERO_1, self.remaining()))
  }

  /// Peeks an `i8` value from the buffer without advancing the internal cursor.
  ///
  /// Returns the first byte from the buffer as a signed integer without consuming it.
  /// The buffer position remains unchanged after this operation.
  ///
  /// # Panics
  ///
  /// Panics if the buffer is empty.
  /// Use [`peek_i8_checked`](Chunk::peek_i8_checked) for non-panicking peeks.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [255u8, 1, 2, 3]; // 255 as i8 is -1
  /// let buf = &data[..];
  ///
  /// assert_eq!(buf.peek_i8(), -1);
  /// assert_eq!(buf.remaining(), 4); // Unchanged
  /// ```
  #[inline]
  fn peek_i8(&self) -> i8 {
    self.peek_u8() as i8
  }

  /// Peeks an `i8` value from the buffer without advancing the internal cursor.
  ///
  /// This is the non-panicking version of [`peek_i8`](Chunk::peek_i8).
  /// Returns `Some(byte)` if data is available, otherwise returns `None`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [255u8]; // -1 as i8
  /// let buf = &data[..];
  /// assert_eq!(buf.peek_i8_checked(), Some(-1));
  ///
  /// let empty_buf = &[][..];
  /// assert_eq!(empty_buf.peek_i8_checked(), None);
  /// ```
  #[inline]
  fn peek_i8_checked(&self) -> Option<i8> {
    self.peek_u8_checked().map(|v| v as i8)
  }

  /// Peeks an `i8` value from the buffer without advancing the internal cursor.
  ///
  /// This is the non-panicking version of [`peek_i8`](Chunk::peek_i8).
  /// Returns `Ok(byte)` if data is available, otherwise returns `Err`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [255u8]; // -1 as i8
  /// let buf = &data[..];
  /// assert_eq!(buf.try_peek_i8(), Ok(-1));
  ///
  /// let empty_buf = &[][..];
  /// assert!(empty_buf.try_peek_i8().is_err());
  /// ```
  #[inline]
  fn try_peek_i8(&self) -> Result<i8, TryPeekError> {
    self.try_peek_u8().map(|v| v as i8)
  }

  /// Reads an `i8` value from the buffer and advances the internal cursor.
  ///
  /// Returns the first byte from the buffer as a signed integer and advances the cursor by 1 byte.
  ///
  /// # Panics
  ///
  /// Panics if the buffer is empty.
  /// Use [`read_i8_checked`](Chunk::read_i8_checked) for non-panicking reads.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [255u8, 1, 2, 3]; // 255 as i8 is -1
  /// let mut buf = &data[..];
  ///
  /// assert_eq!(buf.read_i8(), -1);
  /// assert_eq!(buf.remaining(), 3); // Cursor advanced
  /// ```
  #[inline]
  fn read_i8(&mut self) -> i8 {
    self.read_u8() as i8
  }

  /// Reads an `i8` value from the buffer and advances the internal cursor.
  ///
  /// This is the non-panicking version of [`read_i8`](Chunk::read_i8).
  /// Returns `Some(byte)` and advances the cursor on success, or `None` if the buffer is empty.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [255u8]; // -1 as i8
  /// let mut buf = &data[..];
  ///
  /// assert_eq!(buf.read_i8_checked(), Some(-1));
  /// assert_eq!(buf.remaining(), 0);
  ///
  /// assert_eq!(buf.read_i8_checked(), None); // Empty now
  /// ```
  #[inline]
  fn read_i8_checked(&mut self) -> Option<i8> {
    self.read_u8_checked().map(|v| v as i8)
  }

  /// Reads an `i8` value from the buffer and advances the internal cursor.
  ///
  /// This is the non-panicking version of [`read_i8`](Chunk::read_i8).
  /// Returns `Ok(byte)` and advances the cursor on success, or `Err(TryReadError)`
  /// if the buffer is empty.
  ///
  /// # Examples
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [255u8]; // -1 as i8
  /// let mut buf = &data[..];
  /// assert_eq!(buf.try_read_i8(), Ok(-1));
  /// assert_eq!(buf.remaining(), 0);
  /// assert!(buf.try_read_i8().is_err()); // Empty now
  /// ```
  #[inline]
  fn try_read_i8(&mut self) -> Result<i8, TryReadError> {
    self.try_read_u8().map(|v| v as i8)
  }

  /// Converts the read buffer to a `Vec<u8>` instance.
  ///
  /// Creates a new vector containing a copy of all available bytes in the buffer.
  /// The original buffer remains unchanged.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::Chunk;
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let buf = &data[..];
  ///
  /// let vec = buf.to_vec();
  /// assert_eq!(vec, vec![1, 2, 3, 4, 5]);
  /// ```
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  fn to_vec(&self) -> ::std::vec::Vec<u8> {
    self.buffer().to_vec()
  }

  /// Converts the read buffer to a `Vec<u8, A>` allocated in `alloc`.
  ///
  /// Creates a new vector containing a copy of all available bytes in the buffer
  /// without touching the global allocator. The original buffer remains unchanged.
  ///
  /// When calling this on a plain `&[u8]` slice, prefer `Chunk::to_vec_in(&slice, alloc)`
  /// to avoid an `unstable_name_collisions` warning with the standard library's unstable
  /// `[T]::to_vec_in` method.
  ///
  /// Requires Rust 1.100 or newer (optional `allocator_api` feature).
  ///
  /// # Errors
  ///
  /// Returns [`TryReserveError`](::std::collections::TryReserveError) if `alloc`
  /// refuses the allocation or the length overflows capacity limits.
  #[cfg(all(feature = "allocator_api", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "allocator_api", any(feature = "std", feature = "alloc"))))
  )]
  #[allow(
    clippy::incompatible_msrv,
    reason = "optional allocator_api feature is a documented Rust 1.100 MSRV exception"
  )]
  fn to_vec_in<A: ::core::alloc::Allocator>(
    &self,
    alloc: A,
  ) -> Result<::std::vec::Vec<u8, A>, ::std::collections::TryReserveError>
  where
    Self: Sized,
  {
    let src = self.buffer();
    let mut vec = ::std::vec::Vec::new_in(alloc);
    vec.try_reserve_exact(src.len())?;
    vec.extend_from_slice(src);
    Ok(vec)
  }

  /// Converts the read buffer to a `Bytes` instance.
  ///
  /// Creates a new `Bytes` instance containing a copy of all available bytes in the buffer.
  /// The original buffer remains unchanged.
  #[cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc"))))
  )]
  fn to_bytes(&self) -> ::bytes_1::Bytes {
    ::bytes_1::Bytes::copy_from_slice(self.buffer())
  }

  /// Converts the read buffer to a `BytesMut` instance.
  ///
  /// Creates a new `BytesMut` instance containing a copy of all available bytes in the buffer.
  /// The original buffer remains unchanged.
  #[cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc"))))
  )]
  #[allow(clippy::wrong_self_convention)]
  fn to_bytes_mut(&self) -> ::bytes_1::BytesMut {
    ::bytes_1::BytesMut::from(self.to_bytes())
  }

  /// Converts the read buffer to a smol-bytes [`Bytes`](::smol_bytes_01::Bytes) instance.
  ///
  /// Creates a new `Bytes` instance containing a copy of all available bytes in the buffer.
  /// The original buffer remains unchanged.
  ///
  /// # UTF-8 holders
  ///
  /// buffo intentionally does not implement [`Chunk`]/[`ChunkMut`] for smol-bytes' `Utf8*`
  /// types, because exposing a raw `&mut [u8]` window would let a caller violate their
  /// "always valid UTF-8" invariant. To work with the bytes of a `Utf8Bytes`, `Utf8BytesMut`,
  /// or `Utf8Buffer`, obtain the underlying byte-level type with smol-bytes' `as_inner()` /
  /// `into_inner()` and use [`Chunk`]/[`ChunkMut`] on that; re-entry to the `Utf8*` type
  /// revalidates through smol-bytes' own fallible constructors.
  #[cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc"))))
  )]
  fn to_smol_bytes(&self) -> ::smol_bytes_01::Bytes {
    ::smol_bytes_01::Bytes::copy_from_slice(self.buffer())
  }

  /// Converts the read buffer to a smol-bytes [`BytesMut`](::smol_bytes_01::BytesMut) instance.
  ///
  /// Creates a new `BytesMut` instance containing a copy of all available bytes in the buffer.
  /// The original buffer remains unchanged.
  #[cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc"))))
  )]
  #[allow(clippy::wrong_self_convention)]
  fn to_smol_bytes_mut(&self) -> ::smol_bytes_01::BytesMut {
    ::smol_bytes_01::BytesMut::from(self.to_smol_bytes())
  }

  /// Converts the read buffer to a smol-bytes 0.2 [`Bytes`](::smol_bytes_02::Bytes) instance.
  ///
  /// Creates a new `Bytes` instance containing a copy of all available bytes in the buffer.
  /// The original buffer remains unchanged.
  #[cfg(all(feature = "smol_bytes_02", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "smol_bytes_02", any(feature = "std", feature = "alloc"))))
  )]
  fn to_smol_bytes_02(&self) -> ::smol_bytes_02::Bytes {
    ::smol_bytes_02::Bytes::copy_from_slice(self.buffer())
  }

  /// Converts the read buffer to a smol-bytes 0.2 [`BytesMut`](::smol_bytes_02::BytesMut) instance.
  ///
  /// Creates a new `BytesMut` instance containing a copy of all available bytes in the buffer.
  /// The original buffer remains unchanged.
  #[cfg(all(feature = "smol_bytes_02", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "smol_bytes_02", any(feature = "std", feature = "alloc"))))
  )]
  #[allow(clippy::wrong_self_convention)]
  fn to_smol_bytes_mut_02(&self) -> ::smol_bytes_02::BytesMut {
    ::smol_bytes_02::BytesMut::from(self.to_smol_bytes_02())
  }

  /// Converts the read buffer to a packvec 0.1 [`Bytes`](::packvec_0_1::Bytes) instance.
  ///
  /// Creates a new `Bytes` instance containing a copy of all available bytes in the buffer.
  /// Implementations on immutable `packvec` 0.1 `Vec<u8, S>` (`Bytes` / `BytesN`) share static
  /// and heap storage without copying; mutable (`VecMut`) and thread-local (`LocalVec`) buffers
  /// copy into a new `Bytes`. The original buffer remains unchanged.
  ///
  /// # Panics
  ///
  /// On targets without shared ownership (lacking pointer-width atomics and without
  /// `packvec/extra-platforms`), panics if the remaining bytes exceed `Bytes::INLINE_CAPACITY`.
  ///
  /// # UTF-8 holders
  ///
  /// buffo intentionally does not implement [`Chunk`]/[`ChunkMut`](crate::ChunkMut) for
  /// packvec's `Utf8*` types, because arbitrary byte-level cursor movement can split a
  /// multi-byte UTF-8 character and violate their UTF-8 invariant. Reach the underlying byte
  /// handle via `as_inner()` / `into_bytes()` and re-enter through packvec's fallible
  /// constructors.
  #[cfg(all(feature = "packvec_0_1", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "packvec_0_1", any(feature = "std", feature = "alloc"))))
  )]
  fn to_packvec(&self) -> ::packvec_0_1::Bytes {
    ::packvec_0_1::Bytes::copy_from_slice(self.buffer())
  }

  /// Converts the read buffer to a packvec 0.1 [`BytesMut`](::packvec_0_1::BytesMut) instance.
  ///
  /// Creates a new `BytesMut` instance containing a copy of all available bytes in the buffer.
  /// The original buffer remains unchanged.
  #[cfg(all(feature = "packvec_0_1", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "packvec_0_1", any(feature = "std", feature = "alloc"))))
  )]
  #[allow(
    clippy::wrong_self_convention,
    reason = "converts a borrowed Chunk into a new owned mutable buffer, matching to_bytes_mut"
  )]
  fn to_packvec_mut(&self) -> ::packvec_0_1::BytesMut {
    ::packvec_0_1::BytesMut::from(self.buffer())
  }

  /// Converts the read buffer to a packvec 0.2 [`Bytes`](::packvec_0_2::Bytes) instance
  /// on the global allocator.
  ///
  /// Creates a new `Bytes` instance containing a copy of all available bytes in the buffer.
  /// Implementations on immutable `packvec` 0.2 `Vec<u8, S, A>` (`Bytes` / `BytesN`) delegate to
  /// `Vec::to_default_bytes`: static storage is shared without copying over every allocator, heap
  /// storage is shared without copying over the default (`Global`) allocator, and custom
  /// allocators are never asked for memory; mutable (`VecMut`) and thread-local (`LocalVec`)
  /// buffers are copied into `Global`. The original buffer remains unchanged.
  ///
  /// Requires Rust 1.100 or newer (optional `packvec_0_2` feature).
  ///
  /// # Panics
  ///
  /// On targets without shared ownership (lacking pointer-width atomics and without
  /// `packvec/extra-platforms`), panics if the remaining bytes exceed `Bytes::INLINE_CAPACITY`.
  /// Refused memory aborts the process; enable `allocator_api` and use `to_packvec_0_2_in`
  /// for fallible allocation in a caller-provided allocator.
  #[cfg(all(feature = "packvec_0_2", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "packvec_0_2", any(feature = "std", feature = "alloc"))))
  )]
  fn to_packvec_0_2(&self) -> ::packvec_0_2::Bytes {
    ::packvec_0_2::Bytes::copy_from_slice(self.buffer())
  }

  /// Converts the read buffer to a packvec 0.2 [`Bytes`](::packvec_0_2::Bytes) instance
  /// allocated in `alloc`.
  ///
  /// Copies all available bytes inline when they fit, or into shared storage from `alloc`
  /// without touching the global allocator. The original buffer remains unchanged.
  ///
  /// Requires Rust 1.100 or newer (optional `allocator_api` and `packvec_0_2` features).
  ///
  /// # Errors
  ///
  /// Returns [`TryReserveError`](::packvec_0_2::TryReserveError) if `alloc` refuses the
  /// allocation, if capacity overflows, or if shared ownership is unavailable and the bytes
  /// exceed `Bytes::INLINE_CAPACITY`.
  #[cfg(all(
    feature = "allocator_api",
    feature = "packvec_0_2",
    any(feature = "std", feature = "alloc")
  ))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(
      feature = "allocator_api",
      feature = "packvec_0_2",
      any(feature = "std", feature = "alloc")
    )))
  )]
  fn to_packvec_0_2_in<A: ::core::alloc::Allocator>(
    &self,
    alloc: A,
  ) -> Result<::packvec_0_2::Bytes<A>, ::packvec_0_2::TryReserveError>
  where
    Self: Sized,
  {
    ::packvec_0_2::Bytes::try_copy_from_slice_in(self.buffer(), alloc)
  }

  /// Converts the read buffer to a packvec 0.2 [`BytesMut`](::packvec_0_2::BytesMut) instance
  /// on the global allocator.
  ///
  /// Creates a new `BytesMut` instance containing a copy of all available bytes in the buffer.
  /// The original buffer remains unchanged. Refused memory aborts the process; enable
  /// `allocator_api` and use `to_packvec_mut_0_2_in` for fallible allocation in a
  /// caller-provided allocator.
  ///
  /// Requires Rust 1.100 or newer (optional `packvec_0_2` feature).
  #[cfg(all(feature = "packvec_0_2", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "packvec_0_2", any(feature = "std", feature = "alloc"))))
  )]
  #[allow(
    clippy::wrong_self_convention,
    reason = "converts a borrowed Chunk into a new owned mutable buffer, matching to_bytes_mut"
  )]
  fn to_packvec_mut_0_2(&self) -> ::packvec_0_2::BytesMut {
    ::packvec_0_2::BytesMut::from(self.buffer())
  }

  /// Converts the read buffer to a packvec 0.2 [`BytesMut`](::packvec_0_2::BytesMut) instance
  /// allocated in `alloc`.
  ///
  /// Copies all available bytes inline when they fit, or into a heap window from `alloc`
  /// without touching the global allocator. The original buffer remains unchanged.
  ///
  /// Requires Rust 1.100 or newer (optional `allocator_api` and `packvec_0_2` features).
  ///
  /// # Errors
  ///
  /// Returns [`TryReserveError`](::packvec_0_2::TryReserveError) if `alloc` refuses the
  /// allocation or capacity overflows.
  #[cfg(all(
    feature = "allocator_api",
    feature = "packvec_0_2",
    any(feature = "std", feature = "alloc")
  ))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(
      feature = "allocator_api",
      feature = "packvec_0_2",
      any(feature = "std", feature = "alloc")
    )))
  )]
  #[allow(
    clippy::wrong_self_convention,
    reason = "converts a borrowed Chunk into a new owned mutable buffer, matching to_packvec_mut_0_2"
  )]
  fn to_packvec_mut_0_2_in<A: ::core::alloc::Allocator>(
    &self,
    alloc: A,
  ) -> Result<::packvec_0_2::BytesMut<A>, ::packvec_0_2::TryReserveError>
  where
    Self: Sized,
  {
    ::packvec_0_2::BytesMut::try_copy_from_slice_in(self.buffer(), alloc)
  }

  /// Converts the read buffer to a packvec 0.3 [`Bytes`](::packvec_0_3::Bytes) instance
  /// on the global allocator.
  ///
  /// Creates a new `Bytes` instance containing a copy of all available bytes in the buffer.
  /// Implementations on immutable `packvec` 0.3 `Vec<u8, S, A>` (`Bytes` / `BytesN`) delegate to
  /// `Vec::to_default_bytes`: static storage is shared without copying over every allocator, heap
  /// storage is shared without copying over the default (`Global`) allocator, and custom
  /// allocators are never asked for memory; mutable (`VecMut`) and thread-local (`LocalVec`)
  /// buffers are copied into `Global`. The original buffer remains unchanged.
  ///
  /// Requires Rust 1.100 or newer (optional `packvec_0_3` feature).
  ///
  /// # Panics
  ///
  /// On targets without shared ownership (lacking pointer-width atomics and without
  /// `packvec/extra-platforms`), panics if the remaining bytes exceed `Bytes::INLINE_CAPACITY`.
  /// Refused memory aborts the process; enable `allocator_api` and use `to_packvec_0_3_in`
  /// for fallible allocation in a caller-provided allocator.
  #[cfg(all(feature = "packvec_0_3", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "packvec_0_3", any(feature = "std", feature = "alloc"))))
  )]
  fn to_packvec_0_3(&self) -> ::packvec_0_3::Bytes {
    match ::packvec_0_3::Bytes::try_copy_from_slice(self.buffer()) {
      Ok(bytes) => bytes,
      Err(err) => panic!(
        "copy out of bounds: Bytes can hold {} bytes but copying {}",
        err.available(),
        err.requested(),
      ),
    }
  }

  /// Converts the read buffer to a packvec 0.3 [`Bytes`](::packvec_0_3::Bytes) instance
  /// allocated in `alloc`.
  ///
  /// Copies all available bytes inline when they fit, or into shared storage from `alloc`
  /// without touching the global allocator. The original buffer remains unchanged.
  ///
  /// Requires Rust 1.100 or newer (optional `allocator_api` and `packvec_0_3` features).
  ///
  /// # Errors
  ///
  /// Returns [`TryReserveError`](::packvec_0_3::TryReserveError) if `alloc` refuses the
  /// allocation, if capacity overflows, or if shared ownership is unavailable and the bytes
  /// exceed `Bytes::INLINE_CAPACITY`.
  #[cfg(all(
    feature = "allocator_api",
    feature = "packvec_0_3",
    any(feature = "std", feature = "alloc")
  ))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(
      feature = "allocator_api",
      feature = "packvec_0_3",
      any(feature = "std", feature = "alloc")
    )))
  )]
  fn to_packvec_0_3_in<A: ::core::alloc::Allocator>(
    &self,
    alloc: A,
  ) -> Result<::packvec_0_3::Bytes<A>, ::packvec_0_3::TryReserveError>
  where
    Self: Sized,
  {
    ::packvec_0_3::Bytes::try_copy_from_slice_in(self.buffer(), alloc)
  }

  /// Converts the read buffer to a packvec 0.3 [`BytesMut`](::packvec_0_3::BytesMut) instance
  /// on the global allocator.
  ///
  /// Creates a new `BytesMut` instance containing a copy of all available bytes in the buffer.
  /// The original buffer remains unchanged. Refused memory aborts the process; enable
  /// `allocator_api` and use `to_packvec_mut_0_3_in` for fallible allocation in a
  /// caller-provided allocator.
  ///
  /// Requires Rust 1.100 or newer (optional `packvec_0_3` feature).
  #[cfg(all(feature = "packvec_0_3", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "packvec_0_3", any(feature = "std", feature = "alloc"))))
  )]
  #[allow(
    clippy::wrong_self_convention,
    reason = "converts a borrowed Chunk into a new owned mutable buffer, matching to_bytes_mut"
  )]
  fn to_packvec_mut_0_3(&self) -> ::packvec_0_3::BytesMut {
    ::packvec_0_3::BytesMut::from(self.buffer())
  }

  /// Converts the read buffer to a packvec 0.3 [`BytesMut`](::packvec_0_3::BytesMut) instance
  /// allocated in `alloc`.
  ///
  /// Copies all available bytes inline when they fit, or into a heap window from `alloc`
  /// without touching the global allocator. The original buffer remains unchanged.
  ///
  /// Requires Rust 1.100 or newer (optional `allocator_api` and `packvec_0_3` features).
  ///
  /// # Errors
  ///
  /// Returns [`TryReserveError`](::packvec_0_3::TryReserveError) if `alloc` refuses the
  /// allocation or capacity overflows.
  #[cfg(all(
    feature = "allocator_api",
    feature = "packvec_0_3",
    any(feature = "std", feature = "alloc")
  ))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(
      feature = "allocator_api",
      feature = "packvec_0_3",
      any(feature = "std", feature = "alloc")
    )))
  )]
  #[allow(
    clippy::wrong_self_convention,
    reason = "converts a borrowed Chunk into a new owned mutable buffer, matching to_packvec_mut_0_3"
  )]
  fn to_packvec_mut_0_3_in<A: ::core::alloc::Allocator>(
    &self,
    alloc: A,
  ) -> Result<::packvec_0_3::BytesMut<A>, ::packvec_0_3::TryReserveError>
  where
    Self: Sized,
  {
    ::packvec_0_3::BytesMut::try_copy_from_slice_in(self.buffer(), alloc)
  }
}

/// Extension trait for `Chunk` that provides additional methods
pub trait ChunkExt: Chunk {
  /// Peeks a fixed-size array from the beginning of the buffer without advancing the cursor.
  ///
  /// This method creates a copy of the first `N` bytes from the buffer without
  /// consuming them. The buffer position remains unchanged after this operation.
  ///
  /// # Panics
  ///
  /// Panics if the buffer contains fewer than `N` bytes.
  /// Use [`peek_array_checked`](Chunk::peek_array_checked) or
  /// [`try_peek_array`](Chunk::try_peek_array) for non-panicking peeks.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::{Chunk, ChunkExt};
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let buf = &data[..];
  ///
  /// let first_three: [u8; 3] = buf.peek_array();
  /// assert_eq!(first_three, [1, 2, 3]);
  /// // Buffer unchanged
  /// assert_eq!(buf.remaining(), 5);
  /// ```
  #[inline]
  fn peek_array<const N: usize>(&self) -> [u8; N] {
    peek_array::<_, N>(self)
  }

  /// Peeks a fixed-size array from the beginning of the buffer without advancing the cursor.
  ///
  /// This is the non-panicking version of [`peek_array`](Chunk::peek_array).
  /// Returns `Some(array)` if sufficient data is available, otherwise returns `None`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::{Chunk, ChunkExt};
  ///
  /// let data = [1, 2, 3];
  /// let buf = &data[..];
  ///
  /// assert!(buf.peek_array_checked::<2>().is_some());
  /// assert!(buf.peek_array_checked::<5>().is_none());
  /// ```
  #[inline]
  fn peek_array_checked<const N: usize>(&self) -> Option<[u8; N]> {
    peek_array_checked::<_, N>(self)
  }

  /// Peeks a fixed-size array from the beginning of the buffer without advancing the cursor.
  ///
  /// This is the non-panicking version of [`peek_array`](Chunk::peek_array) that
  /// returns detailed error information on failure.
  /// Returns `Ok(array)` on success, or `Err(TryPeekError)` with details about
  /// requested vs available bytes.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::{Chunk, ChunkExt};
  ///
  /// let data = [1, 2, 3];
  /// let buf = &data[..];
  ///
  /// assert!(buf.try_peek_array::<2>().is_ok());
  ///
  /// let err = buf.try_peek_array::<5>().unwrap_err();
  /// // err contains details about requested vs available
  /// ```
  #[inline]
  fn try_peek_array<const N: usize>(&self) -> Result<[u8; N], TryPeekError> {
    try_peek_array::<_, N>(self)
  }

  /// Peeks a fixed-size array from the buffer at the specified offset without advancing the cursor.
  ///
  /// This method creates a copy of `N` bytes from the buffer starting at the given offset
  /// without consuming them. The buffer position remains unchanged after this operation.
  ///
  /// # Panics
  ///
  /// Panics if `offset + N > self.remaining()`.
  /// Use [`peek_array_at_checked`](ChunkExt::peek_array_at_checked) or
  /// [`try_peek_array_at`](ChunkExt::try_peek_array_at) for non-panicking peeks.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::{Chunk, ChunkExt};
  ///
  /// let data = [1, 2, 3, 4, 5, 6, 7, 8];
  /// let buf = &data[..];
  ///
  /// let array_at_2: [u8; 3] = buf.peek_array_at(2);
  /// assert_eq!(array_at_2, [3, 4, 5]);
  /// // Buffer unchanged
  /// assert_eq!(buf.remaining(), 8);
  /// ```
  #[inline]
  fn peek_array_at<const N: usize>(&self, offset: usize) -> [u8; N] {
    peek_array_at::<_, N>(self, offset)
  }

  /// Peeks a fixed-size array from the buffer at the specified offset without advancing the cursor.
  ///
  /// This is the non-panicking version of [`peek_array_at`](ChunkExt::peek_array_at).
  /// Returns `Some(array)` if sufficient data is available at the offset, otherwise returns `None`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::{Chunk, ChunkExt};
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let buf = &data[..];
  ///
  /// assert!(buf.peek_array_at_checked::<3>(1).is_some());
  /// assert!(buf.peek_array_at_checked::<3>(4).is_none()); // Not enough bytes
  /// ```
  #[inline]
  fn peek_array_at_checked<const N: usize>(&self, offset: usize) -> Option<[u8; N]> {
    peek_array_at_checked::<_, N>(self, offset)
  }

  /// Peeks a fixed-size array from the buffer at the specified offset without advancing the cursor.
  ///
  /// This is the non-panicking version of [`peek_array_at`](ChunkExt::peek_array_at) that
  /// returns detailed error information on failure.
  /// Returns `Ok(array)` on success, or `Err(TryPeekAtError)` with details about
  /// the error condition.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::{Chunk, ChunkExt};
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let buf = &data[..];
  ///
  /// assert!(buf.try_peek_array_at::<3>(1).is_ok());
  ///
  /// let err = buf.try_peek_array_at::<3>(4).unwrap_err();
  /// let err = buf.try_peek_array_at::<3>(6).unwrap_err();
  /// // err contains details about the error
  /// ```
  #[inline]
  fn try_peek_array_at<const N: usize>(&self, offset: usize) -> Result<[u8; N], TryPeekAtError> {
    try_peek_array_at::<_, N>(self, offset)
  }

  /// Reads a fixed-size array from the buffer and advances the internal cursor.
  ///
  /// This method creates a copy of the first `N` bytes from the buffer and
  /// advances the cursor by `N` bytes, consuming the data.
  ///
  /// # Panics
  ///
  /// Panics if the buffer contains fewer than `N` bytes.
  /// Use [`read_array_checked`](Chunk::read_array_checked) or
  /// [`try_read_array`](Chunk::try_read_array) for non-panicking reads.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::{Chunk, ChunkExt};
  ///
  /// let data = [1, 2, 3, 4, 5];
  /// let mut buf = &data[..];
  ///
  /// let first_three: [u8; 3] = buf.read_array();
  /// assert_eq!(first_three, [1, 2, 3]);
  /// assert_eq!(buf.remaining(), 2); // Cursor advanced
  /// ```
  #[inline]
  fn read_array<const N: usize>(&mut self) -> [u8; N] {
    let output = self.peek_array::<N>();
    self.advance(N);
    output
  }

  /// Reads a fixed-size array from the buffer and advances the internal cursor.
  ///
  /// This is the non-panicking version of [`read_array`](Chunk::read_array).
  /// Returns `Some(array)` and advances the cursor on success, or `None` if insufficient data.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::{Chunk, ChunkExt};
  ///
  /// let data = [1, 2, 3];
  /// let mut buf = &data[..];
  ///
  /// assert!(buf.read_array_checked::<2>().is_some());
  /// assert_eq!(buf.remaining(), 1);
  ///
  /// assert!(buf.read_array_checked::<2>().is_none());
  /// assert_eq!(buf.remaining(), 1); // Cursor not advanced on failure
  /// ```
  #[inline]
  fn read_array_checked<const N: usize>(&mut self) -> Option<[u8; N]> {
    self.peek_array_checked::<N>().inspect(|_| {
      self.advance(N);
    })
  }

  /// Reads a fixed-size array from the buffer and advances the internal cursor.
  ///
  /// This is the non-panicking version of [`read_array`](Chunk::read_array) that
  /// returns detailed error information on failure.
  /// Returns `Ok(array)` and advances the cursor on success, or `Err(TryReadError)`
  /// with details about requested vs available bytes.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use buffo::{Chunk, ChunkExt};
  ///
  /// let data = [1, 2, 3];
  /// let mut buf = &data[..];
  ///
  /// assert!(buf.try_read_array::<2>().is_ok());
  /// assert_eq!(buf.remaining(), 1);
  ///
  /// let err = buf.try_read_array::<2>().unwrap_err();
  /// // err contains details about requested vs available
  /// ```
  #[inline]
  fn try_read_array<const N: usize>(&mut self) -> Result<[u8; N], TryReadError> {
    self
      .try_peek_array::<N>()
      .inspect(|_| {
        self.advance(N);
      })
      .map_err(Into::into)
  }

  /// Peeks a variable-length encoded type from the buffer without advancing the internal cursor.
  ///
  /// Returns the length of the value and the value itself.
  #[inline]
  fn peek_varint<V: Varint>(&self) -> Result<(NonZeroUsize, V), DecodeVarintError> {
    V::decode(self.buffer())
  }

  /// Reads a variable-length encoded type from the buffer and advances the internal cursor.
  ///
  /// Returns the length of the value read and the value itself.
  #[inline]
  fn read_varint<V: Varint>(&mut self) -> Result<(NonZeroUsize, V), DecodeVarintError> {
    V::decode(self.buffer()).inspect(|(len, _)| {
      debug_assert!(len.get() <= self.remaining());
      self.advance(len.get());
    })
  }

  /// Skips a variable-length encoded type in the buffer without advancing the internal cursor.
  ///
  /// In varint encoding, each byte uses 7 bits for the value and the highest bit (MSB)
  /// as a continuation flag. A set MSB (1) indicates more bytes follow, while an unset MSB (0)
  /// marks the last byte of the varint.
  ///
  /// This is a **structural** scan: it locates the end of the varint from the
  /// continuation bits alone and does **not** validate the value against any specific
  /// integer type's width. A long-but-terminated run is accepted; an unterminated run
  /// yields `InsufficientData`. For type-bounded decoding that rejects values too wide
  /// for the target type, use the typed [`read_varint`](ChunkExt::read_varint) /
  /// [`peek_varint`](ChunkExt::peek_varint) instead.
  ///
  /// ## Examples
  ///
  /// ```rust
  /// use buffo::{ChunkExt, Chunk};
  ///
  /// let buf = [0x96, 0x01]; // Varint encoding of 150
  /// let chunk = &buf[..];
  /// assert_eq!(chunk.try_scan_varint().map(|val| val.get()), Ok(2));
  /// assert_eq!(chunk.remaining(), 2); // Cursor not advanced
  ///
  /// let buf = [0x7F]; // Varint encoding of 127
  /// let chunk = &buf[..];
  /// assert_eq!(chunk.try_scan_varint().map(|val| val.get()), Ok(1));
  /// assert_eq!(chunk.remaining(), 1); // Cursor not advanced
  /// ```
  fn try_scan_varint(&self) -> Result<NonZeroUsize, DecodeVarintError> {
    // Structural scan: locate the varint's end via its continuation bits without
    // bounding the value to any integer type's width. Type-bounded rejection is the
    // job of the typed `read_varint`/`peek_varint`.
    varing::try_consume_varint(self.buffer()).map_err(Into::into)
  }

  /// Skips a variable-length encoded type in the buffer at the specified offset without advancing the cursor.
  ///
  /// In varint encoding, each byte uses 7 bits for the value and the highest bit (MSB)
  /// as a continuation flag. A set MSB (1) indicates more bytes follow, while an unset MSB (0)
  /// marks the last byte of the varint.
  ///
  /// This is a **structural** scan: it locates the end of the varint from the
  /// continuation bits alone and does **not** validate the value against any specific
  /// integer type's width. A long-but-terminated run is accepted; an unterminated run
  /// yields `InsufficientData`. For type-bounded decoding that rejects values too wide
  /// for the target type, use the typed [`read_varint`](ChunkExt::read_varint) /
  /// [`peek_varint`](ChunkExt::peek_varint) instead.
  ///
  /// ## Examples
  ///
  /// ```rust
  /// use buffo::{ChunkExt, Chunk};
  ///
  /// let buf = [0, 0x96, 0x01]; // Varint encoding of 150
  /// let chunk = &buf[..];
  /// assert_eq!(chunk.try_scan_varint_at(1).map(|val| val.get()), Ok(2));
  /// assert_eq!(chunk.remaining(), 3); // Cursor not advanced
  ///
  /// let buf = [0, 0x7F]; // Varint encoding of 127
  /// let chunk = &buf[..];
  /// assert_eq!(chunk.try_scan_varint_at(1).map(|val| val.get()), Ok(1));
  /// assert_eq!(chunk.remaining(), 2); // Cursor not advanced
  ///
  /// // Out of bounds example
  /// let err = chunk.try_scan_varint_at(10).unwrap_err();
  /// ```
  fn try_scan_varint_at(&self, offset: usize) -> Result<NonZeroUsize, DecodeVarintAtError> {
    self
      .buffer_from_checked(offset)
      .ok_or_else(|| DecodeVarintAtError::out_of_bounds(offset, self.remaining()))
      .and_then(|buf| {
        // Structural scan (see `try_scan_varint`): no width cap.
        varing::try_consume_varint(buf)
          .map_err(|e| DecodeVarintAtError::from_const_varint_error(e, offset))
      })
  }

  /// Skips a variable-length encoded type in the buffer and advances the internal cursor.
  ///
  /// In varint encoding, each byte uses 7 bits for the value and the highest bit (MSB)
  /// as a continuation flag. A set MSB (1) indicates more bytes follow, while an unset MSB (0)
  /// marks the last byte of the varint.
  ///
  /// This is a **structural** scan: it locates the end of the varint from the
  /// continuation bits alone and does **not** validate the value against any specific
  /// integer type's width. A long-but-terminated run is accepted; an unterminated run
  /// yields `InsufficientData`. For type-bounded decoding that rejects values too wide
  /// for the target type, use the typed [`read_varint`](ChunkExt::read_varint) /
  /// [`peek_varint`](ChunkExt::peek_varint) instead.
  ///
  /// ## Examples
  ///
  /// ```rust
  /// use buffo::{ChunkExt, Chunk};
  ///
  /// let buf = [0x96, 0x01]; // Varint encoding of 150
  /// let mut chunk = &buf[..];
  /// assert_eq!(chunk.try_consume_varint().map(|val| val.get()), Ok(2));
  /// assert_eq!(chunk.remaining(), 0); // Cursor advanced
  ///
  /// let buf = [0x7F]; // Varint encoding of 127
  /// let mut chunk = &buf[..];
  /// assert_eq!(chunk.try_consume_varint().map(|val| val.get()), Ok(1));
  /// assert_eq!(chunk.remaining(), 0); // Cursor advanced
  /// ```
  fn try_consume_varint(&mut self) -> Result<NonZeroUsize, DecodeVarintError> {
    // Structural scan (see `try_scan_varint`): advance ONLY on `Ok`, so a malformed
    // (unterminated) run leaves the cursor untouched.
    varing::try_consume_varint(self.buffer())
      .inspect(|len| {
        self.advance(len.get());
      })
      .map_err(Into::into)
  }
}

impl<T: Chunk> ChunkExt for T {}

impl EmptyChunk for &[u8] {
  #[inline]
  fn empty() -> Self
  where
    Self: Sized,
  {
    &[]
  }
}

impl Chunk for &[u8] {
  #[inline]
  fn remaining(&self) -> usize {
    <[u8]>::len(self)
  }

  #[inline]
  fn has_remaining(&self) -> bool {
    !<[u8]>::is_empty(self)
  }

  #[inline]
  fn advance(&mut self, cnt: usize) {
    if self.len() < cnt {
      panic_advance(&TryAdvanceError::new(must_non_zero(cnt), self.len()));
    }

    *self = &self[cnt..];
  }

  #[inline]
  fn try_advance(&mut self, cnt: usize) -> Result<(), TryAdvanceError> {
    if self.len() < cnt {
      return Err(TryAdvanceError::new(must_non_zero(cnt), self.len()));
    }

    *self = &self[cnt..];
    Ok(())
  }

  #[inline]
  fn truncate(&mut self, len: usize) {
    if len > self.len() {
      return;
    }

    *self = &self[..len];
  }

  #[inline]
  fn segment(&self, range: impl RangeBounds<usize>) -> Self {
    let len = self.len();

    let begin = match range.start_bound() {
      Bound::Included(&n) => n,
      Bound::Excluded(&n) => n.checked_add(1).expect("out of range"),
      Bound::Unbounded => 0,
    };

    let end = match range.end_bound() {
      Bound::Included(&n) => n.checked_add(1).expect("out of range"),
      Bound::Excluded(&n) => n,
      Bound::Unbounded => {
        if begin == 0 {
          return self;
        } else {
          len
        }
      }
    };

    &self[begin..end]
  }

  #[inline]
  fn try_segment(&self, range: impl RangeBounds<usize>) -> Result<Self, TrySegmentError> {
    check_segment(range, self.len()).map(|(begin, end)| &self[begin..end])
  }

  #[inline]
  fn split_off(&mut self, at: usize) -> Self {
    let (left, right) = self.split_at(at);
    *self = left;
    right
  }

  #[inline]
  fn split_off_checked(&mut self, at: usize) -> Option<Self> {
    let (left, right) = self.split_at_checked(at)?;
    *self = left;
    Some(right)
  }

  #[inline]
  fn split_to(&mut self, at: usize) -> Self {
    let (left, right) = self.split_at(at);
    *self = right;
    left
  }

  #[inline]
  fn split_to_checked(&mut self, at: usize) -> Option<Self> {
    let (left, right) = self.split_at_checked(at)?;
    *self = right;
    Some(left)
  }

  #[inline]
  fn try_split_off(&mut self, at: usize) -> Result<Self, OutOfBounds> {
    self
      .split_at_checked(at)
      .ok_or_else(|| OutOfBounds::new(at, self.len()))
      .map(|(left, right)| {
        *self = left;
        right
      })
  }

  #[inline]
  fn try_split_to(&mut self, at: usize) -> Result<Self, OutOfBounds> {
    self
      .split_at_checked(at)
      .ok_or_else(|| OutOfBounds::new(at, self.len()))
      .map(|(left, right)| {
        *self = right;
        left
      })
  }

  #[inline]
  fn buffer(&self) -> &[u8] {
    self
  }

  #[inline]
  fn buffer_from(&self, offset: usize) -> &[u8] {
    &self[offset..]
  }

  #[inline]
  fn buffer_from_checked(&self, offset: usize) -> Option<&[u8]> {
    self.split_at_checked(offset).map(|(_, right)| right)
  }
}

#[cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc")))]
const _: () = {
  use bytes_1::{Buf as _, Bytes};

  macro_rules! read_fixed_specification {
    ($($ty:ident), +$(,)?) => {
      paste::paste! {
        $(
          fn [<read_ $ty _le>](&mut self) -> $ty {
            self.[<get_ $ty _le>]()
          }

          fn [<read_ $ty _le_checked>](&mut self) -> Option<$ty> {
            self.[<try_get_ $ty _le>]().ok()
          }

          fn [<try_read_ $ty _le>](&mut self) -> Result<$ty, TryReadError> {
            self.[<try_get_ $ty _le>]().map_err(Into::into)
          }

          fn [<read_ $ty _be>](&mut self) -> $ty {
            self.[<get_ $ty>]()
          }

          fn [<read_ $ty _be_checked>](&mut self) -> Option<$ty> {
            self.[<try_get_ $ty>]().ok()
          }

          fn [<try_read_ $ty _be>](&mut self) -> Result<$ty, TryReadError> {
            self.[<try_get_ $ty>]().map_err(Into::into)
          }

          fn [<read_ $ty _ne>](&mut self) -> $ty {
            self.[<get_ $ty _ne>]()
          }

          fn [<read_ $ty _ne_checked>](&mut self) -> Option<$ty> {
            self.[<try_get_ $ty _ne>]().ok()
          }

          fn [<try_read_ $ty _ne>](&mut self) -> Result<$ty, TryReadError> {
            self.[<try_get_ $ty _ne>]().map_err(Into::into)
          }
        )*
      }
    };
  }

  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc"))))
  )]
  impl EmptyChunk for Bytes {
    /// ```rust
    /// use buffo::{EmptyChunk, Chunk};
    /// use bytes_1::Bytes;
    ///
    /// let empty = Bytes::empty();
    /// assert_eq!(empty.remaining(), 0);
    /// assert!(!empty.has_remaining());
    /// ```
    #[inline]
    fn empty() -> Self
    where
      Self: Sized,
    {
      Bytes::new()
    }
  }

  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc"))))
  )]
  impl Chunk for Bytes {
    #[inline]
    fn remaining(&self) -> usize {
      self.len()
    }

    #[inline]
    fn has_remaining(&self) -> bool {
      !self.is_empty()
    }

    #[inline]
    fn buffer(&self) -> &[u8] {
      self.as_ref()
    }

    #[inline]
    fn buffer_from(&self, offset: usize) -> &[u8] {
      &self.as_ref()[offset..]
    }

    #[inline]
    fn buffer_from_checked(&self, offset: usize) -> Option<&[u8]> {
      self
        .as_ref()
        .split_at_checked(offset)
        .map(|(_, right)| right)
    }

    #[inline]
    fn advance(&mut self, cnt: usize) {
      bytes_1::Buf::advance(self, cnt);
    }

    #[inline]
    fn truncate(&mut self, len: usize) {
      Bytes::truncate(self, len);
    }

    #[inline]
    fn segment(&self, range: impl RangeBounds<usize>) -> Self {
      Bytes::slice(self, range)
    }

    #[inline]
    fn split_off(&mut self, at: usize) -> Self {
      Bytes::split_off(self, at)
    }

    #[inline]
    fn split_to(&mut self, at: usize) -> Self {
      Bytes::split_to(self, at)
    }

    #[inline]
    fn read_u8(&mut self) -> u8 {
      self.get_u8()
    }

    #[inline]
    fn read_u8_checked(&mut self) -> Option<u8> {
      self.try_get_u8().ok()
    }

    #[inline]
    fn try_read_u8(&mut self) -> Result<u8, TryReadError> {
      self.try_get_u8().map_err(Into::into)
    }

    #[inline]
    fn read_i8(&mut self) -> i8 {
      self.get_i8()
    }

    #[inline]
    fn read_i8_checked(&mut self) -> Option<i8> {
      self.try_get_i8().ok()
    }

    #[inline]
    fn try_read_i8(&mut self) -> Result<i8, TryReadError> {
      self.try_get_i8().map_err(Into::into)
    }

    #[cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc")))]
    fn to_bytes(&self) -> ::bytes_1::Bytes {
      self.clone()
    }

    read_fixed_specification!(u16, u32, u64, u128, i16, i32, i64, i128, f32, f64);
  }
};

// smol-bytes: the heap-capable byte holders (`shared::Bytes`, `compact::Bytes`, `BytesMut`).
// These only exist in smol's `std`/`alloc` tiers, and under those tiers smol re-exports
// `bytes::Buf`, so the read specializations route through `smol_bytes_01::Buf` (NOT buffo's
// own optional `bytes_1`, which may be disabled here).
#[cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc")))]
const _: () = {
  use smol_bytes_01::{compact, Buf as _, Bytes, BytesMut};

  macro_rules! read_fixed_specification {
    ($($ty:ident), +$(,)?) => {
      paste::paste! {
        $(
          fn [<read_ $ty _le>](&mut self) -> $ty {
            self.[<get_ $ty _le>]()
          }

          fn [<read_ $ty _le_checked>](&mut self) -> Option<$ty> {
            self.[<try_get_ $ty _le>]().ok()
          }

          fn [<try_read_ $ty _le>](&mut self) -> Result<$ty, TryReadError> {
            self.[<try_get_ $ty _le>]().map_err(Into::into)
          }

          fn [<read_ $ty _be>](&mut self) -> $ty {
            self.[<get_ $ty>]()
          }

          fn [<read_ $ty _be_checked>](&mut self) -> Option<$ty> {
            self.[<try_get_ $ty>]().ok()
          }

          fn [<try_read_ $ty _be>](&mut self) -> Result<$ty, TryReadError> {
            self.[<try_get_ $ty>]().map_err(Into::into)
          }

          fn [<read_ $ty _ne>](&mut self) -> $ty {
            self.[<get_ $ty _ne>]()
          }

          fn [<read_ $ty _ne_checked>](&mut self) -> Option<$ty> {
            self.[<try_get_ $ty _ne>]().ok()
          }

          fn [<try_read_ $ty _ne>](&mut self) -> Result<$ty, TryReadError> {
            self.[<try_get_ $ty _ne>]().map_err(Into::into)
          }
        )*
      }
    };
  }

  // The immutable holders (`shared::Bytes` and `compact::Bytes`) share the same `Chunk` body;
  // it is emitted once via this macro and invoked for each type. `remaining`/`buffer` map to
  // the LEN-based accessors, so `buffer().len() == remaining()`. `advance`/`split_off`/
  // `split_to`/`segment` all panic iff the argument exceeds `len`, matching smol's own bounds.
  macro_rules! smol_immutable_chunk {
    ($ty:ty, { $($extra:tt)* }) => {
      #[cfg_attr(
        docsrs,
        doc(cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc"))))
      )]
      impl Chunk for $ty {
        #[inline]
        fn remaining(&self) -> usize {
          <$ty>::len(self)
        }

        #[inline]
        fn has_remaining(&self) -> bool {
          !<$ty>::is_empty(self)
        }

        #[inline]
        fn buffer(&self) -> &[u8] {
          <$ty>::as_slice(self)
        }

        #[inline]
        fn advance(&mut self, cnt: usize) {
          smol_bytes_01::Buf::advance(self, cnt);
        }

        #[inline]
        fn truncate(&mut self, len: usize) {
          <$ty>::truncate(self, len);
        }

        #[inline]
        fn segment(&self, range: impl RangeBounds<usize>) -> Self {
          <$ty>::slice(self, range)
        }

        #[inline]
        fn split_off(&mut self, at: usize) -> Self {
          <$ty>::split_off(self, at)
        }

        #[inline]
        fn split_to(&mut self, at: usize) -> Self {
          <$ty>::split_to(self, at)
        }

        #[inline]
        fn read_u8(&mut self) -> u8 {
          self.get_u8()
        }

        #[inline]
        fn read_u8_checked(&mut self) -> Option<u8> {
          self.try_get_u8().ok()
        }

        #[inline]
        fn try_read_u8(&mut self) -> Result<u8, TryReadError> {
          self.try_get_u8().map_err(Into::into)
        }

        #[inline]
        fn read_i8(&mut self) -> i8 {
          self.get_i8()
        }

        #[inline]
        fn read_i8_checked(&mut self) -> Option<i8> {
          self.try_get_i8().ok()
        }

        #[inline]
        fn try_read_i8(&mut self) -> Result<i8, TryReadError> {
          self.try_get_i8().map_err(Into::into)
        }

        #[cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc")))]
        fn to_bytes(&self) -> ::bytes_1::Bytes {
          self.clone().into_bytes()
        }

        $($extra)*

        read_fixed_specification!(u16, u32, u64, u128, i16, i32, i64, i128, f32, f64);
      }
    };
  }

  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc"))))
  )]
  impl EmptyChunk for Bytes {
    /// ```rust
    /// use buffo::{EmptyChunk, Chunk};
    /// use smol_bytes_01::Bytes;
    ///
    /// let empty = Bytes::empty();
    /// assert_eq!(empty.remaining(), 0);
    /// assert!(!empty.has_remaining());
    /// ```
    #[inline]
    fn empty() -> Self
    where
      Self: Sized,
    {
      Bytes::new()
    }
  }

  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc"))))
  )]
  impl EmptyChunk for compact::Bytes {
    /// ```rust
    /// use buffo::{EmptyChunk, Chunk};
    /// use smol_bytes_01::compact::Bytes;
    ///
    /// let empty = Bytes::empty();
    /// assert_eq!(empty.remaining(), 0);
    /// assert!(!empty.has_remaining());
    /// ```
    #[inline]
    fn empty() -> Self
    where
      Self: Sized,
    {
      compact::Bytes::new()
    }
  }

  // `shared::Bytes` clones into a `smol_bytes_01::Bytes` for free (it IS that type), so it
  // overrides `to_smol_bytes` to avoid the copy. `compact::Bytes` keeps the default
  // (`copy_from_slice`), which produces a `shared::Bytes` and preserves inline data.
  smol_immutable_chunk!(Bytes, {
    #[inline]
    fn to_smol_bytes(&self) -> ::smol_bytes_01::Bytes {
      self.clone()
    }
  });
  smol_immutable_chunk!(compact::Bytes, {});

  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc"))))
  )]
  impl EmptyChunk for BytesMut {
    /// ```rust
    /// use buffo::{EmptyChunk, Chunk};
    /// use smol_bytes_01::BytesMut;
    ///
    /// let empty = BytesMut::empty();
    /// assert_eq!(empty.remaining(), 0);
    /// assert!(!empty.has_remaining());
    /// ```
    #[inline]
    fn empty() -> Self
    where
      Self: Sized,
    {
      BytesMut::new()
    }
  }

  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc"))))
  )]
  impl Chunk for BytesMut {
    #[inline]
    fn remaining(&self) -> usize {
      BytesMut::len(self)
    }

    #[inline]
    fn has_remaining(&self) -> bool {
      !BytesMut::is_empty(self)
    }

    #[inline]
    fn buffer(&self) -> &[u8] {
      BytesMut::as_slice(self)
    }

    #[inline]
    fn advance(&mut self, cnt: usize) {
      smol_bytes_01::Buf::advance(self, cnt);
    }

    #[inline]
    fn truncate(&mut self, len: usize) {
      BytesMut::truncate(self, len);
    }

    // O(n) copy into an independent buffer, with bounds/panic behaviour delegated to the
    // `&[u8]` impl so it panics iff the range exceeds `len`.
    #[inline]
    fn segment(&self, range: impl RangeBounds<usize>) -> Self {
      let slice = BytesMut::as_slice(self);
      BytesMut::from(<&[u8] as Chunk>::segment(&slice, range))
    }

    // smol's `BytesMut::split_off` panics only at `at > capacity`; the buffo contract is
    // `at > len`. The pre-check restores that contract. `Err(inline)` is the inline-storage
    // case (a small buffer split into a `Buffer`), NOT an error — map it to `BytesMut`.
    #[inline]
    fn split_off(&mut self, at: usize) -> Self {
      check_out_of_bounds("split_off", at, BytesMut::len(self));
      match BytesMut::split_off(self, at) {
        Ok(tail) => tail,
        Err(inline) => BytesMut::from(inline),
      }
    }

    // smol's `BytesMut::split_to` already panics at `at > len`, so no pre-check is needed.
    #[inline]
    fn split_to(&mut self, at: usize) -> Self {
      match BytesMut::split_to(self, at) {
        Ok(head) => head,
        Err(inline) => BytesMut::from(inline),
      }
    }

    #[inline]
    fn read_u8(&mut self) -> u8 {
      self.get_u8()
    }

    #[inline]
    fn read_u8_checked(&mut self) -> Option<u8> {
      self.try_get_u8().ok()
    }

    #[inline]
    fn try_read_u8(&mut self) -> Result<u8, TryReadError> {
      self.try_get_u8().map_err(Into::into)
    }

    #[inline]
    fn read_i8(&mut self) -> i8 {
      self.get_i8()
    }

    #[inline]
    fn read_i8_checked(&mut self) -> Option<i8> {
      self.try_get_i8().ok()
    }

    #[inline]
    fn try_read_i8(&mut self) -> Result<i8, TryReadError> {
      self.try_get_i8().map_err(Into::into)
    }

    read_fixed_specification!(u16, u32, u64, u128, i16, i32, i64, i128, f32, f64);
  }
};

// smol-bytes: the pure-core `Buffer` (works in no_std + no_alloc). It uses only inherent,
// core-capable methods — in particular the inherent (safe) `Buffer::advance`, NOT
// `bytes::Buf` and NOT the unsafe write-cursor `advance_mut`. No read/write specializations
// are provided, so this impl is identical across core/alloc/std and never touches
// `TryGetError` (whose identity varies in pure core).
#[cfg(feature = "smol_bytes_01")]
const _: () = {
  use smol_bytes_01::Buffer;

  #[cfg_attr(docsrs, doc(cfg(feature = "smol_bytes_01")))]
  impl EmptyChunk for Buffer {
    /// ```rust
    /// use buffo::{EmptyChunk, Chunk};
    /// use smol_bytes_01::Buffer;
    ///
    /// let empty = Buffer::empty();
    /// assert_eq!(empty.remaining(), 0);
    /// assert!(!empty.has_remaining());
    /// ```
    #[inline]
    fn empty() -> Self
    where
      Self: Sized,
    {
      Buffer::new()
    }
  }

  #[cfg_attr(docsrs, doc(cfg(feature = "smol_bytes_01")))]
  impl Chunk for Buffer {
    #[inline]
    fn remaining(&self) -> usize {
      Buffer::remaining(self)
    }

    #[inline]
    fn has_remaining(&self) -> bool {
      !Buffer::is_empty(self)
    }

    #[inline]
    fn buffer(&self) -> &[u8] {
      Buffer::as_slice(self)
    }

    #[inline]
    fn advance(&mut self, cnt: usize) {
      Buffer::advance(self, cnt);
    }

    #[inline]
    fn truncate(&mut self, len: usize) {
      Buffer::truncate(self, len);
    }

    #[inline]
    fn segment(&self, range: impl RangeBounds<usize>) -> Self {
      Buffer::slice(self, range)
    }

    #[inline]
    fn split_off(&mut self, at: usize) -> Self {
      Buffer::split_off(self, at)
    }

    #[inline]
    fn split_to(&mut self, at: usize) -> Self {
      Buffer::split_to(self, at)
    }
  }
};

// smol-bytes 0.2: the heap-capable byte holders (`shared::Bytes`, `compact::Bytes`,
// `BytesMut`). These only exist in smol's `std`/`alloc` tiers, and under those tiers smol
// re-exports `bytes::Buf`, so the read specializations route through `smol_bytes_02::Buf`
// (not buffo's optional `bytes_1`, which may be disabled here).
#[cfg(all(feature = "smol_bytes_02", any(feature = "std", feature = "alloc")))]
const _: () = {
  use smol_bytes_02::{compact, Buf as _, Bytes, BytesMut};

  macro_rules! read_fixed_specification {
    ($($ty:ident), +$(,)?) => {
      paste::paste! {
        $(
          fn [<read_ $ty _le>](&mut self) -> $ty {
            self.[<get_ $ty _le>]()
          }

          fn [<read_ $ty _le_checked>](&mut self) -> Option<$ty> {
            self.[<try_get_ $ty _le>]().ok()
          }

          fn [<try_read_ $ty _le>](&mut self) -> Result<$ty, TryReadError> {
            self.[<try_get_ $ty _le>]().map_err(Into::into)
          }

          fn [<read_ $ty _be>](&mut self) -> $ty {
            self.[<get_ $ty>]()
          }

          fn [<read_ $ty _be_checked>](&mut self) -> Option<$ty> {
            self.[<try_get_ $ty>]().ok()
          }

          fn [<try_read_ $ty _be>](&mut self) -> Result<$ty, TryReadError> {
            self.[<try_get_ $ty>]().map_err(Into::into)
          }

          fn [<read_ $ty _ne>](&mut self) -> $ty {
            self.[<get_ $ty _ne>]()
          }

          fn [<read_ $ty _ne_checked>](&mut self) -> Option<$ty> {
            self.[<try_get_ $ty _ne>]().ok()
          }

          fn [<try_read_ $ty _ne>](&mut self) -> Result<$ty, TryReadError> {
            self.[<try_get_ $ty _ne>]().map_err(Into::into)
          }
        )*
      }
    };
  }

  macro_rules! smol_immutable_chunk {
    ($ty:ty, { $($extra:tt)* }) => {
      #[cfg_attr(
        docsrs,
        doc(cfg(all(feature = "smol_bytes_02", any(feature = "std", feature = "alloc"))))
      )]
      impl Chunk for $ty {
        #[inline]
        fn remaining(&self) -> usize {
          <$ty>::len(self)
        }

        #[inline]
        fn has_remaining(&self) -> bool {
          !<$ty>::is_empty(self)
        }

        #[inline]
        fn buffer(&self) -> &[u8] {
          <$ty>::as_slice(self)
        }

        #[inline]
        fn advance(&mut self, cnt: usize) {
          smol_bytes_02::Buf::advance(self, cnt);
        }

        #[inline]
        fn truncate(&mut self, len: usize) {
          <$ty>::truncate(self, len);
        }

        #[inline]
        fn segment(&self, range: impl RangeBounds<usize>) -> Self {
          <$ty>::slice(self, range)
        }

        #[inline]
        fn split_off(&mut self, at: usize) -> Self {
          <$ty>::split_off(self, at)
        }

        #[inline]
        fn split_to(&mut self, at: usize) -> Self {
          <$ty>::split_to(self, at)
        }

        #[inline]
        fn read_u8(&mut self) -> u8 {
          self.get_u8()
        }

        #[inline]
        fn read_u8_checked(&mut self) -> Option<u8> {
          self.try_get_u8().ok()
        }

        #[inline]
        fn try_read_u8(&mut self) -> Result<u8, TryReadError> {
          self.try_get_u8().map_err(Into::into)
        }

        #[inline]
        fn read_i8(&mut self) -> i8 {
          self.get_i8()
        }

        #[inline]
        fn read_i8_checked(&mut self) -> Option<i8> {
          self.try_get_i8().ok()
        }

        #[inline]
        fn try_read_i8(&mut self) -> Result<i8, TryReadError> {
          self.try_get_i8().map_err(Into::into)
        }

        #[cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc")))]
        fn to_bytes(&self) -> ::bytes_1::Bytes {
          self.clone().into_bytes()
        }

        $($extra)*

        read_fixed_specification!(u16, u32, u64, u128, i16, i32, i64, i128, f32, f64);
      }
    };
  }

  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "smol_bytes_02", any(feature = "std", feature = "alloc"))))
  )]
  impl EmptyChunk for Bytes {
    #[inline]
    fn empty() -> Self
    where
      Self: Sized,
    {
      Bytes::new()
    }
  }

  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "smol_bytes_02", any(feature = "std", feature = "alloc"))))
  )]
  impl EmptyChunk for compact::Bytes {
    #[inline]
    fn empty() -> Self
    where
      Self: Sized,
    {
      compact::Bytes::new()
    }
  }

  // `shared::Bytes` is itself the 0.2 `Bytes` result type, so conversion is a cheap clone.
  // `compact::Bytes` retains the default copy into the shared holder.
  smol_immutable_chunk!(Bytes, {
    #[inline]
    fn to_smol_bytes_02(&self) -> ::smol_bytes_02::Bytes {
      self.clone()
    }
  });
  smol_immutable_chunk!(compact::Bytes, {});

  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "smol_bytes_02", any(feature = "std", feature = "alloc"))))
  )]
  impl EmptyChunk for BytesMut {
    #[inline]
    fn empty() -> Self
    where
      Self: Sized,
    {
      BytesMut::new()
    }
  }

  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "smol_bytes_02", any(feature = "std", feature = "alloc"))))
  )]
  impl Chunk for BytesMut {
    #[inline]
    fn remaining(&self) -> usize {
      BytesMut::len(self)
    }

    #[inline]
    fn has_remaining(&self) -> bool {
      !BytesMut::is_empty(self)
    }

    #[inline]
    fn buffer(&self) -> &[u8] {
      BytesMut::as_slice(self)
    }

    #[inline]
    fn advance(&mut self, cnt: usize) {
      smol_bytes_02::Buf::advance(self, cnt);
    }

    #[inline]
    fn truncate(&mut self, len: usize) {
      BytesMut::truncate(self, len);
    }

    // O(n) copy into an independent buffer, with bounds/panic behaviour delegated to the
    // `&[u8]` impl so it panics iff the range exceeds `len`.
    #[inline]
    fn segment(&self, range: impl RangeBounds<usize>) -> Self {
      let slice = BytesMut::as_slice(self);
      BytesMut::from(<&[u8] as Chunk>::segment(&slice, range))
    }

    // smol's `BytesMut::split_off` panics only at `at > capacity`; the buffo contract is
    // `at > len`. The pre-check restores that contract before using 0.2's direct `Self`
    // return value for both inline and heap storage.
    #[inline]
    fn split_off(&mut self, at: usize) -> Self {
      check_out_of_bounds("split_off", at, BytesMut::len(self));
      BytesMut::split_off(self, at)
    }

    // smol's `BytesMut::split_to` already panics at `at > len`.
    #[inline]
    fn split_to(&mut self, at: usize) -> Self {
      BytesMut::split_to(self, at)
    }

    #[inline]
    fn read_u8(&mut self) -> u8 {
      self.get_u8()
    }

    #[inline]
    fn read_u8_checked(&mut self) -> Option<u8> {
      self.try_get_u8().ok()
    }

    #[inline]
    fn try_read_u8(&mut self) -> Result<u8, TryReadError> {
      self.try_get_u8().map_err(Into::into)
    }

    #[inline]
    fn read_i8(&mut self) -> i8 {
      self.get_i8()
    }

    #[inline]
    fn read_i8_checked(&mut self) -> Option<i8> {
      self.try_get_i8().ok()
    }

    #[inline]
    fn try_read_i8(&mut self) -> Result<i8, TryReadError> {
      self.try_get_i8().map_err(Into::into)
    }

    read_fixed_specification!(u16, u32, u64, u128, i16, i32, i64, i128, f32, f64);
  }
};

// smol-bytes 0.2: the pure-core `Buffer` is available in every supported tier. Its inherent
// fixed-width reads avoid `bytes::Buf` entirely, so the error source remains the crate-owned
// `smol_bytes_02::TryGetError` under core, alloc, and std alike.
#[cfg(feature = "smol_bytes_02")]
const _: () = {
  use smol_bytes_02::Buffer;

  macro_rules! read_fixed_specification {
    ($($ty:ident), +$(,)?) => {
      paste::paste! {
        $(
          fn [<read_ $ty _le>](&mut self) -> $ty {
            Buffer::[<get_ $ty _le>](self)
          }

          fn [<read_ $ty _le_checked>](&mut self) -> Option<$ty> {
            Buffer::[<try_get_ $ty _le>](self).ok()
          }

          fn [<try_read_ $ty _le>](&mut self) -> Result<$ty, TryReadError> {
            Buffer::[<try_get_ $ty _le>](self).map_err(Into::into)
          }

          fn [<read_ $ty _be>](&mut self) -> $ty {
            Buffer::[<get_ $ty>](self)
          }

          fn [<read_ $ty _be_checked>](&mut self) -> Option<$ty> {
            Buffer::[<try_get_ $ty>](self).ok()
          }

          fn [<try_read_ $ty _be>](&mut self) -> Result<$ty, TryReadError> {
            Buffer::[<try_get_ $ty>](self).map_err(Into::into)
          }

          fn [<read_ $ty _ne>](&mut self) -> $ty {
            Buffer::[<get_ $ty _ne>](self)
          }

          fn [<read_ $ty _ne_checked>](&mut self) -> Option<$ty> {
            Buffer::[<try_get_ $ty _ne>](self).ok()
          }

          fn [<try_read_ $ty _ne>](&mut self) -> Result<$ty, TryReadError> {
            Buffer::[<try_get_ $ty _ne>](self).map_err(Into::into)
          }
        )*
      }
    };
  }

  #[cfg_attr(docsrs, doc(cfg(feature = "smol_bytes_02")))]
  impl EmptyChunk for Buffer {
    #[inline]
    fn empty() -> Self
    where
      Self: Sized,
    {
      Buffer::new()
    }
  }

  #[cfg_attr(docsrs, doc(cfg(feature = "smol_bytes_02")))]
  impl Chunk for Buffer {
    #[inline]
    fn remaining(&self) -> usize {
      Buffer::remaining(self)
    }

    #[inline]
    fn has_remaining(&self) -> bool {
      !Buffer::is_empty(self)
    }

    #[inline]
    fn buffer(&self) -> &[u8] {
      Buffer::as_slice(self)
    }

    #[inline]
    fn advance(&mut self, cnt: usize) {
      Buffer::advance(self, cnt);
    }

    #[inline]
    fn truncate(&mut self, len: usize) {
      Buffer::truncate(self, len);
    }

    #[inline]
    fn segment(&self, range: impl RangeBounds<usize>) -> Self {
      Buffer::slice(self, range)
    }

    #[inline]
    fn split_off(&mut self, at: usize) -> Self {
      Buffer::split_off(self, at)
    }

    #[inline]
    fn split_to(&mut self, at: usize) -> Self {
      Buffer::split_to(self, at)
    }

    #[inline]
    fn read_u8(&mut self) -> u8 {
      Buffer::get_u8(self)
    }

    #[inline]
    fn read_u8_checked(&mut self) -> Option<u8> {
      Buffer::try_get_u8(self).ok()
    }

    #[inline]
    fn try_read_u8(&mut self) -> Result<u8, TryReadError> {
      Buffer::try_get_u8(self).map_err(Into::into)
    }

    #[inline]
    fn read_i8(&mut self) -> i8 {
      Buffer::get_i8(self)
    }

    #[inline]
    fn read_i8_checked(&mut self) -> Option<i8> {
      Buffer::try_get_i8(self).ok()
    }

    #[inline]
    fn try_read_i8(&mut self) -> Result<i8, TryReadError> {
      Buffer::try_get_i8(self).map_err(Into::into)
    }

    read_fixed_specification!(u16, u32, u64, u128, i16, i32, i64, i128, f32, f64);
  }
};

#[cfg(any(
  feature = "packvec_0_1",
  feature = "packvec_0_2",
  feature = "packvec_0_3"
))]
macro_rules! packvec_read_fixed_specification {
  ($buf:ident; $($ty:ident), +$(,)?) => {
    paste::paste! {
      $(
        #[inline]
        fn [<read_ $ty _le>](&mut self) -> $ty {
          $buf::[<get_ $ty _le>](self)
        }

        #[inline]
        fn [<read_ $ty _le_checked>](&mut self) -> Option<$ty> {
          $buf::[<try_get_ $ty _le>](self).ok()
        }

        #[inline]
        fn [<try_read_ $ty _le>](&mut self) -> Result<$ty, TryReadError> {
          $buf::[<try_get_ $ty _le>](self).map_err(Into::into)
        }

        #[inline]
        fn [<read_ $ty _be>](&mut self) -> $ty {
          $buf::[<get_ $ty>](self)
        }

        #[inline]
        fn [<read_ $ty _be_checked>](&mut self) -> Option<$ty> {
          $buf::[<try_get_ $ty>](self).ok()
        }

        #[inline]
        fn [<try_read_ $ty _be>](&mut self) -> Result<$ty, TryReadError> {
          $buf::[<try_get_ $ty>](self).map_err(Into::into)
        }

        #[inline]
        fn [<read_ $ty _ne>](&mut self) -> $ty {
          $buf::[<get_ $ty _ne>](self)
        }

        #[inline]
        fn [<read_ $ty _ne_checked>](&mut self) -> Option<$ty> {
          $buf::[<try_get_ $ty _ne>](self).ok()
        }

        #[inline]
        fn [<try_read_ $ty _ne>](&mut self) -> Result<$ty, TryReadError> {
          $buf::[<try_get_ $ty _ne>](self).map_err(Into::into)
        }
      )*
    }
  };
}

// Shared implementation for `packvec` 0.1 (`packvec_0_1`), 0.2 (`packvec_0_2`), and 0.3
// (`packvec_0_3`). `Vec<u8, S[, A]>` and `VecMut<u8, S[, A]>` are available across core, alloc,
// and std tiers; `LocalVec<u8, S[, A]>` is available under `alloc` or `std`. Fixed-width reads
// route through `$krate::Buf` and its crate-owned `TryGetError`.
#[cfg(any(
  feature = "packvec_0_1",
  feature = "packvec_0_2",
  feature = "packvec_0_3"
))]
macro_rules! impl_packvec_chunk {
  (
    mod_name = $mod_name:ident,
    krate = $krate:ident,
    feature = $feature:literal,
    to_packvec = $to_packvec:ident,
    to_packvec_body = |$vbuf:ident| $to_packvec_body:expr,
    $(alloc = $alloc:ident,)?
    empty_vec = $empty_vec:expr,
    empty_vec_bounds = ($($empty_vec_bounds:tt)*),
    empty_vec_doc = $empty_vec_doc:literal,
    empty_vec_mut = $empty_vec_mut:expr,
    empty_vec_mut_bounds = ($($empty_vec_mut_bounds:tt)*),
    empty_vec_mut_doc = $empty_vec_mut_doc:literal,
    vec_mut_chunk_bounds = ($($vec_mut_chunk_bounds:tt)*),
    empty_mut_for = |$ebuf:ident| $empty_mut_for:expr,
    copy_vec_mut = |$cbuf:ident, $sub:ident| $copy_vec_mut:expr,
    vec_chunk_doc = $vec_chunk_doc:literal,
    vec_mut_chunk_doc = $vec_mut_chunk_doc:literal,
    local_vec_chunk_doc = $local_vec_chunk_doc:literal,
  ) => {
    #[cfg(feature = $feature)]
    mod $mod_name {
      use super::{check_out_of_bounds, Chunk, EmptyChunk, RangeBounds, TryReadError};
      #[cfg(any(feature = "std", feature = "alloc"))]
      use $krate::LocalVec;
      use $krate::{Buf, InlineSize, Vec, VecMut};

      #[inline]
      fn copy_vec_mut<S: InlineSize, $($vec_mut_chunk_bounds)*>(
        $cbuf: &VecMut<u8, S $(, $alloc)?>,
        $sub: &[u8],
      ) -> VecMut<u8, S $(, $alloc)?> {
        $copy_vec_mut
      }

      // Detects whether packvec was built with shared heap ownership (`packvec_atomic`), without
      // allocating or depending on packvec's private cfg. Compiled whenever the packvec feature is
      // enabled (not only under `buffo`'s own `alloc`/`std` features) so Cargo feature unification
      // enabling `packvec/alloc` downstream never bypasses the non-atomic split fallback. Without
      // shared ownership, `try_copy_to_bytes` rejects `Bytes::INLINE_CAPACITY + 1` with `Capacity`;
      // with shared ownership, `copy_bytes` rejects the empty chunk with `NotEnoughBytes` before
      // allocating.
      #[inline]
      pub(super) fn has_shared_ownership() -> bool {
        struct SharedProbe;

        impl Buf for SharedProbe {
          #[inline]
          fn remaining(&self) -> usize {
            $krate::Bytes::INLINE_CAPACITY + 1
          }

          #[inline]
          fn chunk(&self) -> &[u8] {
            &[]
          }

          #[inline]
          fn advance(&mut self, _cnt: usize) {}
        }

        !matches!(
          Buf::try_copy_to_bytes(&mut SharedProbe, $krate::Bytes::INLINE_CAPACITY + 1),
          Err($krate::TryCopyToBytesError::Capacity(_))
        )
      }

      // Splits `buf` at `0 < at < len` without shared ownership by copying only the smaller
      // initialized side and retaining the original allocation on the larger side, bounding
      // repeated splits in either direction (including when continuing with the returned half and
      // retaining small pieces).
      #[inline]
      pub(super) fn split_off_copying<S: InlineSize, $($vec_mut_chunk_bounds)*>(
        buf: &mut VecMut<u8, S $(, $alloc)?>,
        at: usize,
      ) -> VecMut<u8, S $(, $alloc)?> {
        let len = VecMut::len(buf);
        if at <= len - at {
          let head = copy_vec_mut(buf, &VecMut::as_slice(buf)[..at]);
          VecMut::advance(buf, at);
          core::mem::replace(buf, head)
        } else {
          let tail = copy_vec_mut(buf, &VecMut::as_slice(buf)[at..]);
          VecMut::truncate(buf, at);
          tail
        }
      }

      #[inline]
      pub(super) fn split_to_copying<S: InlineSize, $($vec_mut_chunk_bounds)*>(
        buf: &mut VecMut<u8, S $(, $alloc)?>,
        at: usize,
      ) -> VecMut<u8, S $(, $alloc)?> {
        let len = VecMut::len(buf);
        if at <= len - at {
          let head = copy_vec_mut(buf, &VecMut::as_slice(buf)[..at]);
          VecMut::advance(buf, at);
          head
        } else {
          let tail = copy_vec_mut(buf, &VecMut::as_slice(buf)[at..]);
          VecMut::truncate(buf, at);
          core::mem::replace(buf, tail)
        }
      }

      #[doc = $empty_vec_doc]
      #[cfg_attr(docsrs, doc(cfg(feature = $feature)))]
      impl<S: InlineSize, $($empty_vec_bounds)*> EmptyChunk for Vec<u8, S $(, $alloc)?> {
        #[inline]
        fn empty() -> Self
        where
          Self: Sized,
        {
          $empty_vec
        }
      }

      #[doc = $vec_chunk_doc]
      #[cfg_attr(docsrs, doc(cfg(feature = $feature)))]
      impl<S: InlineSize $(, $alloc: ::core::alloc::Allocator)?> Chunk
        for Vec<u8, S $(, $alloc)?>
      {
        #[inline]
        fn remaining(&self) -> usize {
          Vec::len(self)
        }

        #[inline]
        fn has_remaining(&self) -> bool {
          !Vec::is_empty(self)
        }

        #[inline]
        fn buffer(&self) -> &[u8] {
          Vec::as_slice(self)
        }

        #[inline]
        fn advance(&mut self, cnt: usize) {
          Vec::advance(self, cnt);
        }

        #[inline]
        fn truncate(&mut self, len: usize) {
          Vec::truncate(self, len);
        }

        #[inline]
        fn segment(&self, range: impl RangeBounds<usize>) -> Self {
          Vec::slice(self, range)
        }

        #[inline]
        fn split_off(&mut self, at: usize) -> Self {
          Vec::split_off(self, at)
        }

        #[inline]
        fn split_to(&mut self, at: usize) -> Self {
          Vec::split_to(self, at)
        }

        #[inline]
        fn read_u8(&mut self) -> u8 {
          Buf::get_u8(self)
        }

        #[inline]
        fn read_u8_checked(&mut self) -> Option<u8> {
          Buf::try_get_u8(self).ok()
        }

        #[inline]
        fn try_read_u8(&mut self) -> Result<u8, TryReadError> {
          Buf::try_get_u8(self).map_err(Into::into)
        }

        #[inline]
        fn read_i8(&mut self) -> i8 {
          Buf::get_i8(self)
        }

        #[inline]
        fn read_i8_checked(&mut self) -> Option<i8> {
          Buf::try_get_i8(self).ok()
        }

        #[inline]
        fn try_read_i8(&mut self) -> Result<i8, TryReadError> {
          Buf::try_get_i8(self).map_err(Into::into)
        }

        #[cfg(any(feature = "std", feature = "alloc"))]
        #[inline]
        fn $to_packvec(&self) -> ::$krate::Bytes {
          let $vbuf = self;
          $to_packvec_body
        }

        packvec_read_fixed_specification!(Buf; u16, u32, u64, u128, i16, i32, i64, i128, f32, f64);
      }

      #[doc = $empty_vec_mut_doc]
      #[cfg_attr(docsrs, doc(cfg(feature = $feature)))]
      impl<S: InlineSize, $($empty_vec_mut_bounds)*> EmptyChunk for VecMut<u8, S $(, $alloc)?> {
        #[inline]
        fn empty() -> Self
        where
          Self: Sized,
        {
          $empty_vec_mut
        }
      }

      #[doc = $vec_mut_chunk_doc]
      #[cfg_attr(docsrs, doc(cfg(feature = $feature)))]
      impl<S: InlineSize, $($vec_mut_chunk_bounds)*> Chunk for VecMut<u8, S $(, $alloc)?> {
        #[inline]
        fn remaining(&self) -> usize {
          VecMut::len(self)
        }

        #[inline]
        fn has_remaining(&self) -> bool {
          !VecMut::is_empty(self)
        }

        #[inline]
        fn buffer(&self) -> &[u8] {
          VecMut::as_slice(self)
        }

        #[inline]
        fn advance(&mut self, cnt: usize) {
          VecMut::advance(self, cnt);
        }

        #[inline]
        fn truncate(&mut self, len: usize) {
          VecMut::truncate(self, len);
        }

        // O(n) copy into an independent buffer, delegating range validation to `&[u8]` so it
        // panics iff the range is invalid or exceeds `len`. A subslice that fits inline returns
        // without allocating; a longer subslice can only come from an already heap-backed `self`
        // (so `extend_from_slice` grows on the same budget and allocator).
        #[inline]
        fn segment(&self, range: impl RangeBounds<usize>) -> Self {
          let slice = VecMut::as_slice(self);
          let sub = <&[u8] as Chunk>::segment(&slice, range);
          copy_vec_mut(self, sub)
        }

        // packvec's `VecMut::split_off` panics only at `at > capacity`; the buffo contract is
        // `at > len`. Empty and full splits short-circuit without allocating; when shared heap
        // ownership is unavailable, copying only the smaller initialized side avoids allocating
        // spare capacity or quadratic retention in either split direction.
        #[inline]
        fn split_off(&mut self, at: usize) -> Self {
          let len = VecMut::len(self);
          check_out_of_bounds("split_off", at, len);
          if at == len {
            let $ebuf = &*self;
            return $empty_mut_for;
          }
          if at == 0 {
            let empty = {
              let $ebuf = &*self;
              $empty_mut_for
            };
            return core::mem::replace(self, empty);
          }
          if !has_shared_ownership() {
            return split_off_copying(self, at);
          }
          VecMut::split_off(self, at)
        }

        // Empty and full splits short-circuit without allocating. When shared heap ownership is
        // unavailable, copying only the smaller initialized side avoids quadratic copying and
        // retention regardless of which half the caller retains or continues splitting.
        #[inline]
        fn split_to(&mut self, at: usize) -> Self {
          let len = VecMut::len(self);
          check_out_of_bounds("split_to", at, len);
          if at == 0 {
            let $ebuf = &*self;
            return $empty_mut_for;
          }
          if at == len {
            let empty = {
              let $ebuf = &*self;
              $empty_mut_for
            };
            return core::mem::replace(self, empty);
          }
          if !has_shared_ownership() {
            return split_to_copying(self, at);
          }
          VecMut::split_to(self, at)
        }

        #[inline]
        fn read_u8(&mut self) -> u8 {
          Buf::get_u8(self)
        }

        #[inline]
        fn read_u8_checked(&mut self) -> Option<u8> {
          Buf::try_get_u8(self).ok()
        }

        #[inline]
        fn try_read_u8(&mut self) -> Result<u8, TryReadError> {
          Buf::try_get_u8(self).map_err(Into::into)
        }

        #[inline]
        fn read_i8(&mut self) -> i8 {
          Buf::get_i8(self)
        }

        #[inline]
        fn read_i8_checked(&mut self) -> Option<i8> {
          Buf::try_get_i8(self).ok()
        }

        #[inline]
        fn try_read_i8(&mut self) -> Result<i8, TryReadError> {
          Buf::try_get_i8(self).map_err(Into::into)
        }

        packvec_read_fixed_specification!(Buf; u16, u32, u64, u128, i16, i32, i64, i128, f32, f64);
      }

      #[doc = $local_vec_chunk_doc]
      #[cfg(any(feature = "std", feature = "alloc"))]
      #[cfg_attr(
        docsrs,
        doc(cfg(all(feature = $feature, any(feature = "std", feature = "alloc"))))
      )]
      impl<S: InlineSize $(, $alloc: ::core::alloc::Allocator)?> Chunk
        for LocalVec<u8, S $(, $alloc)?>
      {
        #[inline]
        fn remaining(&self) -> usize {
          LocalVec::len(self)
        }

        #[inline]
        fn has_remaining(&self) -> bool {
          !LocalVec::is_empty(self)
        }

        #[inline]
        fn buffer(&self) -> &[u8] {
          LocalVec::as_slice(self)
        }

        #[inline]
        fn advance(&mut self, cnt: usize) {
          LocalVec::advance(self, cnt);
        }

        #[inline]
        fn truncate(&mut self, len: usize) {
          LocalVec::truncate(self, len);
        }

        #[inline]
        fn segment(&self, range: impl RangeBounds<usize>) -> Self {
          LocalVec::slice(self, range)
        }

        #[inline]
        fn split_off(&mut self, at: usize) -> Self {
          check_out_of_bounds("split_off", at, LocalVec::len(self));
          let tail = LocalVec::slice(self, at..);
          LocalVec::truncate(self, at);
          tail
        }

        #[inline]
        fn split_to(&mut self, at: usize) -> Self {
          check_out_of_bounds("split_to", at, LocalVec::len(self));
          let head = LocalVec::slice(self, ..at);
          LocalVec::advance(self, at);
          head
        }

        #[inline]
        fn read_u8(&mut self) -> u8 {
          Buf::get_u8(self)
        }

        #[inline]
        fn read_u8_checked(&mut self) -> Option<u8> {
          Buf::try_get_u8(self).ok()
        }

        #[inline]
        fn try_read_u8(&mut self) -> Result<u8, TryReadError> {
          Buf::try_get_u8(self).map_err(Into::into)
        }

        #[inline]
        fn read_i8(&mut self) -> i8 {
          Buf::get_i8(self)
        }

        #[inline]
        fn read_i8_checked(&mut self) -> Option<i8> {
          Buf::try_get_i8(self).ok()
        }

        #[inline]
        fn try_read_i8(&mut self) -> Result<i8, TryReadError> {
          Buf::try_get_i8(self).map_err(Into::into)
        }

        packvec_read_fixed_specification!(Buf; u16, u32, u64, u128, i16, i32, i64, i128, f32, f64);
      }
    }
  };
}

#[cfg(feature = "packvec_0_1")]
impl_packvec_chunk!(
  mod_name = packvec_0_1_impl,
  krate = packvec_0_1,
  feature = "packvec_0_1",
  to_packvec = to_packvec,
  to_packvec_body = |this| {
    let mut cloned = this.clone();
    let len = cloned.len();
    Buf::copy_to_bytes(&mut cloned, len)
  },
  empty_vec = Vec::new(),
  empty_vec_bounds = (),
  empty_vec_doc = "Creates an empty packvec 0.1 `Vec` without allocating.",
  empty_vec_mut = VecMut::try_from_slice(&[]).expect("empty slice fits every budget"),
  empty_vec_mut_bounds = (),
  empty_vec_mut_doc = "Creates an empty packvec 0.1 `VecMut` without allocating.",
  vec_mut_chunk_bounds = (),
  empty_mut_for = |_buf| VecMut::try_from_slice(&[]).expect("empty slice fits every budget"),
  copy_vec_mut = |_buf, sub| {
    if let Some(inline) = VecMut::try_from_slice(sub) {
      return inline;
    }
    let mut out = VecMut::try_from_slice(&[]).expect("empty slice fits every budget");
    out.extend_from_slice(sub);
    out
  },
  vec_chunk_doc = "Splitting, segmenting, or advancing/truncating a static handle, an inline handle, or a handle with an existing managed shared header allocates nothing. A direct `Arc` handle (`try_from_arc`) allocates a managed metadata block for each resulting window whose hidden prefix or suffix exceeds compact counts (up to one allocation on `segment`/`try_segment`/`advance`/`truncate`, and up to two on `split_off*`/`split_to*` when both halves overflow). On an exact-capacity adopted `Vec` (including default-allocator heap copies from `copy_from_slice`, `try_copy_from_slice`, or default `to_packvec` conversions when longer than `INLINE_CAPACITY`), an operation that creates another handle (`segment`, `try_segment`, `split_off*`, `split_to*`) promotes the owner into a small shared header on first use, while cursor-only changes (`advance`, `truncate`) allocate nothing until hidden ends overflow compact counts, except for two-word handles, which promote on their first cursor change (`advance` with `count > 0`, or `truncate` to a shorter non-zero length); refused memory aborts on OOM.",
  vec_mut_chunk_doc = "`advance` and `truncate` never allocate, and boundary splits (`at == 0` or `at == remaining()`) short-circuit without allocating. Interior splits (`split_off*`, `split_to*`) on a heap-backed buffer allocate a small window block per half (or copy the smaller side without shared ownership) and `segment`/`try_segment` copies into an independent buffer; refused memory aborts the process even in `*_checked`/`try_*`.",
  local_vec_chunk_doc = "Handles backed by a custom owner never allocate on `segment`, `split_*`, `advance`, or `truncate`. A direct `Rc` handle allocates a metadata `Rc` for each half whose hidden ends exceed compact counts (up to two allocations on a split when both halves overflow) and aborts on OOM if refused.",
);

#[cfg(feature = "packvec_0_2")]
impl_packvec_chunk!(
  mod_name = packvec_0_2_impl,
  krate = packvec_0_2,
  feature = "packvec_0_2",
  to_packvec = to_packvec_0_2,
  to_packvec_body = |this| Vec::to_default_bytes(this),
  alloc = A,
  empty_vec = Vec::new_in(A::default()),
  empty_vec_bounds = (A: ::core::alloc::Allocator + Default),
  empty_vec_doc = "Creates an empty packvec 0.2 `Vec` without allocating via `Vec::new_in(A::default())`. A handle over an allocator without `Default` (such as `&Arena`) implements [`Chunk`] but not [`EmptyChunk`].",
  empty_vec_mut = VecMut::zeroed_in(0, A::default()),
  empty_vec_mut_bounds = (A: ::core::alloc::Allocator + Default),
  empty_vec_mut_doc = "Creates an empty packvec 0.2 `VecMut` without allocating via `VecMut::zeroed_in(0, A::default())`. A handle over an allocator without `Default` (such as `&Arena`) implements [`Chunk`] but not [`EmptyChunk`].",
  vec_mut_chunk_bounds = (A: ::core::alloc::Allocator + Clone),
  empty_mut_for = |buf| VecMut::zeroed_in(0, VecMut::allocator(buf).clone()),
  copy_vec_mut = |buf, sub| {
    let mut out = VecMut::zeroed_in(0, VecMut::allocator(buf).clone());
    out.extend_from_slice(sub);
    out
  },
  vec_chunk_doc = "Works over every allocator `A` (no `A: Clone` bound). Splitting, segmenting, or advancing/truncating a static handle, an inline handle, or a handle with an existing managed shared header allocates nothing. A direct `Arc` handle (`try_from_arc`) allocates a managed metadata block for each resulting window whose hidden prefix or suffix exceeds compact counts (up to one allocation on `segment`/`try_segment`/`advance`/`truncate`, and up to two on `split_off*`/`split_to*` when both halves overflow). On an exact-capacity adopted `Vec` whose allocator has zero size and no destructor (such as `Global`, including default-allocator heap copies from `copy_from_slice`, `try_copy_from_slice`, or default `to_packvec_0_2` conversions when longer than `INLINE_CAPACITY`), an operation that creates another handle (`segment`, `try_segment`, `split_off*`, `split_to*`) promotes the owner into a small shared header on first use, while cursor-only changes (`advance`, `truncate`) allocate nothing until hidden ends overflow compact counts, except for two-word handles, which promote on their first cursor change (`advance` with `count > 0`, or `truncate` to a shorter non-zero length); refused memory aborts on OOM. `to_packvec_0_2` delegates to `Vec::to_default_bytes` and never asks a custom allocator for memory.",
  vec_mut_chunk_doc = "Works over every cloneable allocator `A`. `advance` and `truncate` never allocate, and boundary splits (`at == 0` or `at == remaining()`) short-circuit without allocating. Interior splits (`split_off*`, `split_to*`) on a heap-backed buffer allocate a small window block per half from `A` (two blocks on the first split of an exclusive window, one thereafter) when shared ownership is enabled, or copy the smaller side into `A` without shared ownership; `segment`/`try_segment` copies into an independent buffer in `A`. Refused memory aborts the process even in `*_checked`/`try_*`. For handles of three words or more, freezing the buffer once with `try_freeze` removes that allocation risk from subsequent splits; an exact-capacity, unadvanced two-word `Global` handle freezes without a shared header and allocates one on its first split, `segment`, or cursor change (`advance` with `count > 0`, or `truncate` to a shorter non-zero length), while one with spare capacity or a non-zero start places its shared header during `try_freeze`.",
  local_vec_chunk_doc = "Works over every allocator `A` (no `A: Clone` bound). Handles backed by a managed owner or adopted `Vec<u8, A>` never allocate on `segment`, `split_*`, `advance`, or `truncate`. A direct `Rc` handle allocates a metadata `Rc` for each half whose hidden ends exceed compact counts (up to two allocations on a split when both halves overflow) and aborts on OOM if refused.",
);

#[cfg(feature = "packvec_0_3")]
impl_packvec_chunk!(
  mod_name = packvec_0_3_impl,
  krate = packvec_0_3,
  feature = "packvec_0_3",
  to_packvec = to_packvec_0_3,
  to_packvec_body = |this| Vec::to_default_bytes(this),
  alloc = A,
  empty_vec = Vec::blank(),
  empty_vec_bounds = (A: ::core::alloc::Allocator),
  empty_vec_doc = "Creates an empty packvec 0.3 `Vec` without allocating via `Vec::blank()`, requiring no `A: Default` bound.",
  empty_vec_mut = VecMut::zeroed_in(0, A::default()),
  empty_vec_mut_bounds = (A: ::core::alloc::Allocator + Default),
  empty_vec_mut_doc = "Creates an empty packvec 0.3 `VecMut` without allocating via `VecMut::zeroed_in(0, A::default())`. A handle over an allocator without `Default` (such as `&Arena`) implements [`Chunk`] but not [`EmptyChunk`].",
  vec_mut_chunk_bounds = (A: ::core::alloc::Allocator + Clone),
  empty_mut_for = |buf| VecMut::zeroed_in(0, VecMut::allocator(buf).clone()),
  copy_vec_mut = |buf, sub| {
    let mut out = VecMut::zeroed_in(0, VecMut::allocator(buf).clone());
    out.extend_from_slice(sub);
    out
  },
  vec_chunk_doc = "Works over every allocator `A` (no `A: Clone` bound). Splitting, segmenting, or advancing/truncating a static handle, an inline handle, or a handle with an existing managed shared header allocates nothing. A direct `Arc` handle (`try_from_arc`) allocates a managed metadata block for each resulting window whose hidden prefix or suffix exceeds compact counts (up to one allocation on `segment`/`try_segment`/`advance`/`truncate`, and up to two on `split_off*`/`split_to*` when both halves overflow). On an exact-capacity adopted `Vec` whose allocator has zero size and no destructor (such as `Global`, including default-allocator heap copies from `copy_from_slice`, `try_copy_from_slice`, or default `to_packvec_0_3` conversions when longer than `INLINE_CAPACITY`), an operation that creates another handle (`segment`, `try_segment`, `split_off*`, `split_to*`) promotes the owner into a small shared header on first use, while cursor-only changes (`advance`, `truncate`) allocate nothing until hidden ends overflow compact counts, except for two-word handles, which promote on their first cursor change (`advance` with `count > 0`, or `truncate` to a shorter non-zero length); refused memory aborts on OOM. `to_packvec_0_3` delegates to `Vec::to_default_bytes` and never asks a custom allocator for memory.",
  vec_mut_chunk_doc = "Works over every cloneable allocator `A`. `advance` and `truncate` never allocate, and boundary splits (`at == 0` or `at == remaining()`) short-circuit without allocating. Interior splits (`split_off*`, `split_to*`) on a heap-backed buffer allocate a small window block per half from `A` (two blocks on the first split of an exclusive window, one thereafter) when shared ownership is enabled, or copy the smaller side into `A` without shared ownership; `segment`/`try_segment` copies into an independent buffer in `A`. Refused memory aborts the process even in `*_checked`/`try_*`. For handles of three words or more, freezing the buffer once with `try_freeze` removes that allocation risk from subsequent splits; an exact-capacity, unadvanced two-word `Global` handle freezes without a shared header and allocates one on its first split, `segment`, or cursor change (`advance` with `count > 0`, or `truncate` to a shorter non-zero length), while one with spare capacity or a non-zero start places its shared header during `try_freeze`.",
  local_vec_chunk_doc = "Works over every allocator `A` (no `A: Clone` bound). Handles backed by a managed owner or adopted `Vec<u8, A>` never allocate on `segment`, `split_*`, `advance`, or `truncate`. A direct `Rc` handle allocates a metadata `Rc` for each half whose hidden ends exceed compact counts (up to two allocations on a split when both halves overflow) and aborts on OOM if refused.",
);

const _: () = {
  // Compile-time guard that `Chunk` stays object-safe (`dyn`-compatible).
  fn _assert_trait_object(_b: &dyn Chunk) {}
};

#[inline]
fn check_segment<R: RangeBounds<usize>>(
  range: R,
  len: usize,
) -> Result<(usize, usize), TrySegmentError> {
  let begin = match range.start_bound() {
    Bound::Included(&n) => n,
    Bound::Excluded(&n) => match n.checked_add(1) {
      Some(val) => val,
      None => usize::MAX,
    },
    Bound::Unbounded => 0,
  };

  let end = match range.end_bound() {
    Bound::Included(&n) => match n.checked_add(1) {
      Some(val) => val,
      None => usize::MAX,
    },
    Bound::Excluded(&n) => n,
    Bound::Unbounded => len,
  };

  if begin > len || end > len || begin > end {
    return Err(TrySegmentError::new(begin, end, len));
  }

  Ok((begin, end))
}

#[inline]
fn read_array<B: Chunk + ?Sized, const N: usize>(buf: &mut B) -> [u8; N] {
  let output = peek_array::<B, N>(buf);
  buf.advance(N);
  output
}

#[inline]
fn read_array_checked<B: Chunk + ?Sized, const N: usize>(buf: &mut B) -> Option<[u8; N]> {
  peek_array_checked::<B, N>(buf).inspect(|_| {
    buf.advance(N);
  })
}

#[inline]
fn try_read_array<B: Chunk + ?Sized, const N: usize>(buf: &mut B) -> Result<[u8; N], TryReadError> {
  try_peek_array::<B, N>(buf)
    .inspect(|_| {
      buf.advance(N);
    })
    .map_err(Into::into)
}

#[inline]
fn peek_array<B: Chunk + ?Sized, const N: usize>(buf: &B) -> [u8; N] {
  <[u8; N]>::try_from(&buf.buffer()[..N]).expect("Already checked there are enough bytes")
}

#[inline]
fn peek_array_checked<B: Chunk + ?Sized, const N: usize>(buf: &B) -> Option<[u8; N]> {
  if N == 0 {
    return Some([0u8; N]);
  }

  if buf.remaining() < N {
    None
  } else {
    Some(<[u8; N]>::try_from(&buf.buffer()[..N]).expect("Already checked there are enough bytes"))
  }
}

#[inline]
fn try_peek_array<B: Chunk + ?Sized, const N: usize>(buf: &B) -> Result<[u8; N], TryPeekError> {
  if N == 0 {
    return Ok([0u8; N]);
  }

  if buf.remaining() < N {
    Err(TryPeekError::new(must_non_zero(N), buf.remaining()))
  } else {
    Ok(<[u8; N]>::try_from(&buf.buffer()[..N]).expect("Already checked there are enough bytes"))
  }
}

#[inline]
fn peek_array_at<B: Chunk + ?Sized, const N: usize>(buf: &B, offset: usize) -> [u8; N] {
  buf.buffer_from(offset)[..N].try_into().unwrap()
}

#[inline]
fn peek_array_at_checked<B: Chunk + ?Sized, const N: usize>(
  buf: &B,
  offset: usize,
) -> Option<[u8; N]> {
  match buf.buffer_from_checked(offset) {
    Some(slice) if slice.len() >= N => Some(slice[..N].try_into().unwrap()),
    _ => None,
  }
}

#[inline]
fn try_peek_array_at<B: Chunk + ?Sized, const N: usize>(
  buf: &B,
  offset: usize,
) -> Result<[u8; N], TryPeekAtError> {
  let buffer = buf.buffer();
  let buf_len = buffer.len();

  match buf_len.checked_sub(offset) {
    None => Err(TryPeekAtError::out_of_bounds(offset, buf_len)),
    Some(_) if N == 0 => Ok([0u8; N]),
    Some(remaining) if remaining >= N => Ok(
      buffer[offset..offset + N]
        .try_into()
        .expect("Already checked there are enough bytes"),
    ),
    Some(remaining) => {
      let n = must_non_zero(N);
      let err = TryPeekAtError::insufficient_data_with_requested(remaining, offset, n);
      Err(err)
    }
  }
}

#[inline]
fn check_out_of_bounds(method_name: &'static str, at: usize, remaining: usize) {
  assert!(
    at <= remaining,
    "{method_name} out of bounds: {at} > {remaining}",
  );
}

#[inline]
fn check_segment_range_bounds(begin: usize, end: usize, current_remaining: usize) {
  assert!(
    begin <= end,
    "range start must not be greater than end: {begin} <= {end}",
  );
  assert!(
    end <= current_remaining,
    "range end out of bounds: {end} <= {current_remaining}",
  );
}

#[cfg(test)]
mod tests {
  use super::*;

  struct Wrapper<'a>(&'a [u8]);

  impl Chunk for Wrapper<'_> {
    fn remaining(&self) -> usize {
      self.0.len()
    }

    fn buffer(&self) -> &[u8] {
      self.0
    }

    fn advance(&mut self, cnt: usize) {
      if self.0.len() < cnt {
        panic_advance(&TryAdvanceError::new(must_non_zero(cnt), self.0.len()));
      }

      self.0 = &self.0[cnt..];
    }

    fn segment(&self, range: impl RangeBounds<usize>) -> Self
    where
      Self: Sized,
    {
      let len = self.0.len();
      let (begin, end) = check_segment(range, len).expect("out of range");
      Wrapper(&self.0[begin..end])
    }

    fn truncate(&mut self, len: usize) {
      if len > self.0.len() {
        return;
      }

      self.0 = &self.0[..len];
    }

    fn split_off(&mut self, at: usize) -> Self
    where
      Self: Sized,
    {
      let (left, right) = self.0.split_at(at);
      self.0 = left;
      Wrapper(right)
    }

    fn split_to(&mut self, at: usize) -> Self
    where
      Self: Sized,
    {
      let (left, right) = self.0.split_at(at);
      self.0 = right;
      Wrapper(left)
    }
  }

  #[test]
  #[should_panic]
  fn test_advance_panic() {
    let buf = [0u8; 5];
    let mut slice = &buf[..];
    slice.advance(10);
  }

  #[test]
  fn test_segment_edge() {
    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    let output = slice
      .try_segment((Bound::Excluded(1), Bound::Included(3)))
      .unwrap();
    assert_eq!(output.0, &[3, 4]);

    assert!(slice
      .try_segment((Bound::Excluded(usize::MAX), Bound::Included(usize::MAX)))
      .is_err());
  }

  #[test]
  #[should_panic]
  fn test_segment_panic() {
    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    let output = slice.segment((Bound::Excluded(1), Bound::Included(3)));
    assert_eq!(output.0, &[3, 4]);

    slice.segment((Bound::Excluded(usize::MAX), Bound::Included(usize::MAX)));
  }

  #[test]
  fn test_blanket_has_remaining() {
    let buf = [0u8; 5];
    let slice = Wrapper(&buf[..]);
    assert!(slice.has_remaining());

    let empty = Wrapper(&[]);
    assert!(!empty.has_remaining());
  }

  #[test]
  fn test_blanket_split_off() {
    let buf = [1, 2, 3, 4, 5];
    let mut slice = Wrapper(&buf[..]);
    let right = slice.split_off(2);
    assert_eq!(slice.0, &[1, 2]);
    assert_eq!(right.0, &[3, 4, 5]);
  }

  #[test]
  fn test_blanket_split_off_checked() {
    let buf = [1, 2, 3, 4, 5];
    let mut slice = Wrapper(&buf[..]);
    let right = slice.split_off_checked(2).unwrap();
    assert_eq!(slice.0, &[1, 2]);
    assert_eq!(right.0, &[3, 4, 5]);

    assert!(slice.split_off_checked(10).is_none());
  }

  #[test]
  fn test_blanket_try_split_off() {
    let buf = [1, 2, 3, 4, 5];
    let mut slice = Wrapper(&buf[..]);
    let right = slice.try_split_off(2).unwrap();
    assert_eq!(slice.0, &[1, 2]);
    assert_eq!(right.0, &[3, 4, 5]);

    assert!(slice.try_split_off(10).is_err());
  }

  #[test]
  fn test_blanket_split_to() {
    let buf = [1, 2, 3, 4, 5];
    let mut slice = Wrapper(&buf[..]);
    let right = slice.split_to(2);
    assert_eq!(slice.0, &[3, 4, 5]);
    assert_eq!(right.0, &[1, 2]);
  }

  #[test]
  fn test_blanket_split_to_checked() {
    let buf = [1, 2, 3, 4, 5];
    let mut slice = Wrapper(&buf[..]);
    let right = slice.split_to_checked(2).unwrap();
    assert_eq!(slice.0, &[3, 4, 5]);
    assert_eq!(right.0, &[1, 2]);

    assert!(slice.split_to_checked(10).is_none());
  }

  #[test]
  fn test_blanket_try_split_to() {
    let buf = [1, 2, 3, 4, 5];
    let mut slice = Wrapper(&buf[..]);
    let right = slice.try_split_to(2).unwrap();
    assert_eq!(slice.0, &[3, 4, 5]);
    assert_eq!(right.0, &[1, 2]);

    assert!(slice.try_split_to(10).is_err());
  }

  #[test]
  fn test_blanket_buffer_from() {
    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    assert_eq!(slice.buffer_from(2), &[3, 4, 5]);
  }

  #[test]
  fn test_blanket_buffer_from_checked() {
    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    assert_eq!(slice.buffer_from_checked(2), Some(&[3, 4, 5][..]));
    assert_eq!(slice.buffer_from_checked(10), None);
  }

  #[test]
  fn test_blanket_peek_array_0() {
    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    let arr: [u8; 0] = slice.peek_array();
    assert_eq!(arr, [0u8; 0]);

    let buf = [];
    let slice = Wrapper(&buf[..]);
    let arr: [u8; 0] = slice.peek_array();
    assert_eq!(arr, [0u8; 0]);
  }

  #[test]
  fn test_blanket_peek_checked_array_0() {
    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    let arr: Option<[u8; 0]> = slice.peek_array_checked();
    assert_eq!(arr, Some([]));
  }

  #[test]
  fn test_blanket_try_peek_array_0() {
    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    let arr: Result<[u8; 0], TryPeekError> = slice.try_peek_array();
    assert_eq!(arr, Ok([]));
  }

  #[test]
  fn test_blanket_peek_at_array_0() {
    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    let arr: [u8; 0] = slice.peek_array_at(2);
    assert_eq!(arr, [0u8; 0]);

    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    let arr: [u8; 0] = slice.peek_array_at(5);
    assert_eq!(arr, [0u8; 0]);

    let buf = [];
    let slice = Wrapper(&buf[..]);
    let arr: [u8; 0] = slice.peek_array_at(0);
    assert_eq!(arr, [0u8; 0]);
  }

  #[test]
  fn test_blanket_peek_at_checked_array_0() {
    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    let arr: Option<[u8; 0]> = slice.peek_array_at_checked(2);
    assert_eq!(arr, Some([]));

    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    let arr: Option<[u8; 0]> = slice.peek_array_at_checked(5);
    assert_eq!(arr, Some([]));

    let buf = [];
    let slice = Wrapper(&buf[..]);
    let arr: Option<[u8; 0]> = slice.peek_array_at_checked(0);
    assert_eq!(arr, Some([]));

    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    let arr: Option<[u8; 0]> = slice.peek_array_at_checked(10);
    assert_eq!(arr, None);
  }

  #[test]
  fn test_blanket_try_peek_at_array_0() {
    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    let arr: Result<[u8; 0], TryPeekAtError> = slice.try_peek_array_at(2);
    assert_eq!(arr, Ok([]));

    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    let arr: Result<[u8; 0], TryPeekAtError> = slice.try_peek_array_at(5);
    assert_eq!(arr, Ok([]));

    let buf = [];
    let slice = Wrapper(&buf[..]);
    let arr: Result<[u8; 0], TryPeekAtError> = slice.try_peek_array_at(0);
    assert_eq!(arr, Ok([]));

    let buf = [1, 2, 3, 4, 5];
    let slice = Wrapper(&buf[..]);
    let arr: Result<[u8; 0], TryPeekAtError> = slice.try_peek_array_at(10);
    assert!(arr.is_err());
  }

  #[test]
  #[cfg(all(feature = "bytes_1", any(feature = "std", feature = "alloc")))]
  fn test_to_bytes() {
    let slice = Wrapper(&[1, 2, 3, 4, 5]);
    let bytes = slice.to_bytes();
    assert_eq!(bytes, bytes_1::Bytes::from(&[1, 2, 3, 4, 5][..]));
  }

  // Fix 1 (P2): the untyped varint scan is STRUCTURAL — it locates the end of the varint
  // from its continuation bits and does NOT bound the value to any specific integer type's
  // width. A long-but-terminated run is accepted here; type-bounded rejection is the job of
  // the typed `read_varint`/`peek_varint`. (There is no correct finite universal cap: wider
  // `Varint` impls — e.g. ruint/bnum/primitive-types U256/U512 — are reachable via feature
  // unification through the generic `V: Varint` APIs.)
  #[test]
  fn varint_scan_is_structural() {
    // `[0x80; 20] ++ [0x00]` = 21 bytes: a well-formed MSB-terminated run, longer than any
    // fixed-width integer's varint encoding. The structural scan accepts it.
    let mut overlong = [0x80u8; 21];
    overlong[20] = 0x00;

    // `try_scan_varint` accepts it structurally and never advances the cursor.
    let buf = &overlong[..];
    assert_eq!(buf.try_scan_varint().map(|v| v.get()), Ok(21));
    assert_eq!(buf.remaining(), 21);

    // `try_scan_varint_at` accepts it too.
    let buf_at = &overlong[..];
    assert_eq!(buf_at.try_scan_varint_at(0).map(|v| v.get()), Ok(21));

    // `try_consume_varint` accepts it AND advances the cursor by the full structural length.
    let mut buf = &overlong[..];
    assert_eq!(buf.try_consume_varint().map(|v| v.get()), Ok(21));
    assert_eq!(
      buf.remaining(),
      0,
      "consume advances by the structural length"
    );

    // Parity: the TYPED decode REJECTS the same input (too wide for `u64`). This documents
    // the intended structural-vs-typed difference.
    let mut buf = &overlong[..];
    assert!(buf.read_varint::<u64>().is_err());

    // A normal short varint still scans and consumes successfully.
    let valid = [0x96u8, 0x01]; // encodes 150
    let buf = &valid[..];
    assert_eq!(buf.try_scan_varint().map(|v| v.get()), Ok(2));
    assert_eq!(buf.remaining(), 2); // scan does not advance
    let mut buf = &valid[..];
    assert_eq!(buf.try_consume_varint().map(|v| v.get()), Ok(2));
    assert_eq!(buf.remaining(), 0); // consume advances
  }

  // Fix 2 (P2): `try_peek_u8_at`/`try_peek_i8_at` must use the same two-stage taxonomy as
  // every other `*_at` method: `offset > len` is `OutOfBounds`, `offset == len` (in range
  // but no byte to read) is `InsufficientData`.
  #[test]
  fn peek_u8_at_taxonomy_is_two_stage() {
    let buf = &[1u8][..]; // length 1

    // Valid offset -> Ok.
    assert_eq!(buf.try_peek_u8_at(0), Ok(1));

    // offset == len -> InsufficientData (not OutOfBounds).
    assert!(matches!(
      buf.try_peek_u8_at(1),
      Err(TryPeekAtError::InsufficientData(_))
    ));

    // offset > len -> OutOfBounds.
    assert!(matches!(
      buf.try_peek_u8_at(2),
      Err(TryPeekAtError::OutOfBounds(_))
    ));

    // The i8 variant mirrors the u8 taxonomy.
    assert_eq!(buf.try_peek_i8_at(0), Ok(1));
    assert!(matches!(
      buf.try_peek_i8_at(1),
      Err(TryPeekAtError::InsufficientData(_))
    ));
    assert!(matches!(
      buf.try_peek_i8_at(2),
      Err(TryPeekAtError::OutOfBounds(_))
    ));
  }

  #[cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc")))]
  #[test]
  fn smol_shared_bytes_chunk() {
    use smol_bytes_01::Bytes;
    // `alloc` is aliased as `std` in the no_std+alloc tier (see `lib.rs`), but the
    // `vec!` macro still needs an explicit import into scope (unlike the real `std`
    // prelude, `no_std` builds do not bring it in automatically).
    use std::vec;

    let mut buf = Bytes::from(vec![1u8, 2, 3, 4, 5]);
    assert_eq!(Chunk::remaining(&buf), 5);
    assert!(Chunk::has_remaining(&buf));
    assert_eq!(Chunk::buffer(&buf), &[1, 2, 3, 4, 5]);
    // coherence: buffer().len() == remaining()
    assert_eq!(Chunk::remaining(&buf), Chunk::buffer(&buf).len());

    assert_eq!(buf.read_u8(), 1);
    assert_eq!(buf.read_u16_be(), 0x0203);
    assert_eq!(Chunk::remaining(&buf), 2);
    assert_eq!(Chunk::remaining(&buf), Chunk::buffer(&buf).len());
    Chunk::advance(&mut buf, 1);
    assert_eq!(Chunk::buffer(&buf), &[5]);
    assert_eq!(Chunk::remaining(&buf), Chunk::buffer(&buf).len());

    let base = Bytes::from(b"hello world".to_vec());
    assert_eq!(Chunk::segment(&base, 0..5).buffer(), b"hello");

    let mut b2 = base.clone();
    let tail = Chunk::split_off(&mut b2, 5);
    assert_eq!(b2.buffer(), b"hello");
    assert_eq!(tail.buffer(), b" world");

    let mut b3 = base.clone();
    let head = Chunk::split_to(&mut b3, 5);
    assert_eq!(head.buffer(), b"hello");
    assert_eq!(b3.buffer(), b" world");

    let mut b4 = base.clone();
    Chunk::truncate(&mut b4, 3);
    assert_eq!(b4.buffer(), b"hel");

    // to_smol_bytes on shared is a cheap clone; conversions round-trip the bytes.
    assert_eq!(base.to_smol_bytes().buffer(), b"hello world");
    assert_eq!(base.to_smol_bytes_mut().buffer(), b"hello world");

    let e = <Bytes as EmptyChunk>::empty();
    assert_eq!(Chunk::remaining(&e), 0);
    assert!(!Chunk::has_remaining(&e));
  }

  #[cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc")))]
  #[test]
  fn smol_compact_bytes_chunk() {
    use smol_bytes_01::compact::Bytes;

    let mut buf = Bytes::copy_from_slice([10u8, 20, 30, 40]);
    assert_eq!(Chunk::remaining(&buf), 4);
    assert_eq!(Chunk::remaining(&buf), Chunk::buffer(&buf).len());
    assert_eq!(buf.read_u8(), 10);
    assert_eq!(buf.read_u8(), 20);
    assert_eq!(Chunk::buffer(&buf), &[30, 40]);
    assert_eq!(Chunk::remaining(&buf), Chunk::buffer(&buf).len());

    let seg = Chunk::segment(&buf, 0..1);
    assert_eq!(seg.buffer(), &[30]);

    let e = <Bytes as EmptyChunk>::empty();
    assert_eq!(Chunk::remaining(&e), 0);
  }

  #[cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc")))]
  #[test]
  fn smol_bytes_mut_split_inline_path() {
    use smol_bytes_01::BytesMut;

    // 11 bytes -> inline storage; smol's split returns `Err(Buffer)`, mapped to `BytesMut`.
    let mut b = BytesMut::from(&b"hello world"[..]);
    assert!(b.is_inline());
    let tail = Chunk::split_off(&mut b, 5);
    assert_eq!(Chunk::buffer(&b), b"hello");
    assert_eq!(Chunk::buffer(&tail), b" world");

    let mut b2 = BytesMut::from(&b"hello world"[..]);
    assert!(b2.is_inline());
    let head = Chunk::split_to(&mut b2, 5);
    assert_eq!(Chunk::buffer(&head), b"hello");
    assert_eq!(Chunk::buffer(&b2), b" world");
  }

  #[cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc")))]
  #[test]
  fn smol_bytes_mut_split_heap_path() {
    use smol_bytes_01::BytesMut;

    let mut b = BytesMut::with_capacity(128);
    b.extend_from_slice(b"hello world");
    assert!(b.is_heap());
    let tail = Chunk::split_off(&mut b, 5);
    assert_eq!(Chunk::buffer(&b), b"hello");
    assert_eq!(Chunk::buffer(&tail), b" world");

    let mut b2 = BytesMut::with_capacity(128);
    b2.extend_from_slice(b"hello world");
    let head = Chunk::split_to(&mut b2, 5);
    assert_eq!(Chunk::buffer(&head), b"hello");
    assert_eq!(Chunk::buffer(&b2), b" world");
  }

  // Regression: buffo's `Chunk::split_off` must panic when `len < at <= capacity`. smol's own
  // `BytesMut::split_off` would NOT panic there (its bound is capacity); the pre-check in
  // buffo's impl restores the `at > len` contract.
  #[cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc")))]
  #[test]
  #[should_panic]
  fn smol_bytes_mut_split_off_beyond_len_panics() {
    use smol_bytes_01::BytesMut;

    let mut b = BytesMut::with_capacity(128);
    b.extend_from_slice(&[1, 2, 3, 4, 5]); // len 5, capacity >= 128
    assert!(b.capacity() >= 10);
    // 10 <= capacity but 10 > len(5): buffo must panic even though smol alone would not.
    let _ = Chunk::split_off(&mut b, 10);
  }

  #[cfg(all(feature = "smol_bytes_01", any(feature = "std", feature = "alloc")))]
  #[test]
  fn smol_bytes_mut_chunk_coherence() {
    use smol_bytes_01::BytesMut;

    let mut b = BytesMut::from(&b"abcdefgh"[..]);
    assert_eq!(Chunk::remaining(&b), Chunk::buffer(&b).len());
    assert_eq!(b.read_u32_be(), 0x61626364);
    assert_eq!(Chunk::remaining(&b), Chunk::buffer(&b).len());
    Chunk::advance(&mut b, 1);
    assert_eq!(Chunk::buffer(&b), b"fgh");
    assert_eq!(Chunk::remaining(&b), Chunk::buffer(&b).len());
    Chunk::truncate(&mut b, 1);
    assert_eq!(Chunk::buffer(&b), b"f");
  }

  #[cfg(feature = "smol_bytes_01")]
  #[test]
  fn smol_buffer_chunk() {
    use smol_bytes_01::Buffer;

    let mut buf = Buffer::try_from(&b"hello world"[..]).unwrap();
    assert_eq!(Chunk::remaining(&buf), 11);
    assert!(Chunk::has_remaining(&buf));
    // coherence: buffer().len() == remaining()
    assert_eq!(Chunk::remaining(&buf), Chunk::buffer(&buf).len());

    // read/peek use the trait defaults (Buffer has no specializations, never touches TryGetError)
    assert_eq!(buf.peek_u8(), b'h');
    assert_eq!(buf.read_u8(), b'h');
    assert_eq!(Chunk::buffer(&buf), b"ello world");
    assert_eq!(Chunk::remaining(&buf), Chunk::buffer(&buf).len());

    let seg = Chunk::segment(&buf, 0..4);
    assert_eq!(Chunk::buffer(&seg), b"ello");

    let mut b2 = Buffer::try_from(&b"hello world"[..]).unwrap();
    let tail = Chunk::split_off(&mut b2, 5);
    assert_eq!(Chunk::buffer(&b2), b"hello");
    assert_eq!(Chunk::buffer(&tail), b" world");

    let mut b3 = Buffer::try_from(&b"hello world"[..]).unwrap();
    let head = Chunk::split_to(&mut b3, 5);
    assert_eq!(Chunk::buffer(&head), b"hello");
    assert_eq!(Chunk::buffer(&b3), b" world");

    Chunk::truncate(&mut buf, 3);
    assert_eq!(Chunk::buffer(&buf), b"ell");

    let e = <Buffer as EmptyChunk>::empty();
    assert_eq!(Chunk::remaining(&e), 0);
    assert!(!Chunk::has_remaining(&e));
  }

  // Buffer split_off/split_to panic iff `at > len` (exact match to smol's own bound; no
  // pre-check required, unlike BytesMut).
  #[cfg(feature = "smol_bytes_01")]
  #[test]
  #[should_panic]
  fn smol_buffer_split_off_beyond_len_panics() {
    use smol_bytes_01::Buffer;

    let mut buf = Buffer::try_from(&[1u8, 2, 3][..]).unwrap();
    let _ = Chunk::split_off(&mut buf, 4);
  }

  #[cfg(feature = "packvec_0_1")]
  #[test]
  fn packvec_vec_core_chunk() {
    use packvec_0_1::{typenum::U0, Bytes, BytesN, Vec};

    let mut buf = Bytes::try_from_slice(&[0x12u8, 0x34, 0x56, 0x78, 0x9A]).unwrap();
    assert_eq!(Chunk::remaining(&buf), 5);
    assert!(Chunk::has_remaining(&buf));
    assert_eq!(Chunk::remaining(&buf), Chunk::buffer(&buf).len());
    assert_eq!(buf.read_u8(), 0x12);
    assert_eq!(buf.read_u16_be(), 0x3456);
    assert_eq!(Chunk::buffer(&buf), &[0x78, 0x9A]);

    let err = buf.try_read_u32_le().unwrap_err();
    assert_eq!(err.requested().get(), 4);
    assert_eq!(err.available(), 2);
    assert_eq!(Chunk::buffer(&buf), &[0x78, 0x9A]);

    let mut static_buf = Bytes::from_static(b"hello world");
    assert_eq!(Chunk::segment(&static_buf, 6..11).buffer(), b"world");
    let tail = Chunk::split_off(&mut static_buf, 5);
    assert_eq!(Chunk::buffer(&static_buf), b"hello");
    assert_eq!(Chunk::buffer(&tail), b" world");

    let mut zero_budget = Vec::<u8, U0>::try_from_static(b"hello world").unwrap();
    let head = Chunk::split_to(&mut zero_budget, 5);
    assert_eq!(Chunk::buffer(&head), b"hello");
    assert_eq!(Chunk::buffer(&zero_budget), b" world");

    let mut small = BytesN::<8>::try_from_slice(&[1u8, 2, 3, 4]).unwrap();
    Chunk::advance(&mut small, 1);
    Chunk::truncate(&mut small, 2);
    assert_eq!(Chunk::buffer(&small), &[2, 3]);

    let empty = <Bytes as EmptyChunk>::empty();
    assert_eq!(Chunk::remaining(&empty), 0);
    assert!(!Chunk::has_remaining(&empty));

    let empty_zero = <Vec<u8, U0> as EmptyChunk>::empty();
    assert_eq!(Chunk::remaining(&empty_zero), 0);
    assert!(!Chunk::has_remaining(&empty_zero));
  }

  #[cfg(feature = "packvec_0_1")]
  #[test]
  fn packvec_vec_mut_core_chunk() {
    use packvec_0_1::{typenum::U0, BytesMut, BytesMutN, VecMut};

    let mut buf = BytesMut::try_from_slice(b"hello world").unwrap();
    assert_eq!(Chunk::remaining(&buf), 11);
    assert!(Chunk::has_remaining(&buf));
    assert_eq!(Chunk::remaining(&buf), Chunk::buffer(&buf).len());
    assert_eq!(Chunk::segment(&buf, 0..5).buffer(), b"hello");

    let tail = Chunk::split_off(&mut buf, 5);
    assert_eq!(Chunk::buffer(&buf), b"hello");
    assert_eq!(Chunk::buffer(&tail), b" world");

    let mut buf2 = BytesMut::try_from_slice(b"hello world").unwrap();
    let head = Chunk::split_to(&mut buf2, 5);
    assert_eq!(Chunk::buffer(&head), b"hello");
    assert_eq!(Chunk::buffer(&buf2), b" world");

    let mut buf3 = BytesMut::try_from_slice(b"hello world").unwrap();
    let short_tail = Chunk::split_off(&mut buf3, 7);
    assert_eq!(Chunk::buffer(&buf3), b"hello w");
    assert_eq!(Chunk::buffer(&short_tail), b"orld");

    let mut buf4 = BytesMut::try_from_slice(b"hello world").unwrap();
    let long_head = Chunk::split_to(&mut buf4, 7);
    assert_eq!(Chunk::buffer(&long_head), b"hello w");
    assert_eq!(Chunk::buffer(&buf4), b"orld");

    let mut small = BytesMutN::<8>::try_from_slice(&[0x12u8, 0x34, 0x56, 0x78]).unwrap();
    assert_eq!(small.read_u16_le(), 0x3412);
    assert_eq!(Chunk::buffer(&small), &[0x56, 0x78]);
    Chunk::truncate(&mut small, 1);
    assert_eq!(Chunk::buffer(&small), &[0x56]);

    let empty = <BytesMut as EmptyChunk>::empty();
    assert_eq!(Chunk::remaining(&empty), 0);
    assert!(!Chunk::has_remaining(&empty));

    let empty_zero = <VecMut<u8, U0> as EmptyChunk>::empty();
    assert_eq!(Chunk::remaining(&empty_zero), 0);
    assert!(!Chunk::has_remaining(&empty_zero));
  }

  #[cfg(feature = "packvec_0_1")]
  #[test]
  #[should_panic]
  fn packvec_vec_mut_inline_split_off_between_len_and_capacity_panics() {
    use packvec_0_1::BytesMut;

    let mut buf = BytesMut::new();
    buf.extend_from_slice(&[1, 2, 3, 4, 5]);
    assert!(buf.capacity() >= 10);
    let _ = Chunk::split_off(&mut buf, 10);
  }

  #[cfg(all(feature = "packvec_0_1", any(feature = "std", feature = "alloc")))]
  #[test]
  fn packvec_heap_and_conversions_chunk() {
    use packvec_0_1::{typenum::U0, Bytes, BytesMut, BytesN, LocalVec, LocalVecN, Vec, VecMut};
    use std::rc::Rc;
    use std::vec;

    let payload = vec![0xABu8; 64];
    if packvec_0_1_impl::has_shared_ownership() {
      let mut heap = Bytes::copy_from_slice(&payload);
      Chunk::advance(&mut heap, 4);
      Chunk::truncate(&mut heap, 40);
      let converted = heap.to_packvec();
      assert_eq!(converted.as_slice(), &payload[4..44]);
      assert!(core::ptr::eq(heap.as_ptr(), converted.as_ptr()));
      assert_eq!(heap.to_packvec_mut().as_slice(), &payload[4..44]);

      let zero_budget = Vec::<u8, U0>::copy_from_slice(&payload);
      let zero_converted = zero_budget.to_packvec();
      assert_eq!(zero_converted.as_slice(), payload.as_slice());
      assert!(core::ptr::eq(zero_budget.as_ptr(), zero_converted.as_ptr()));

      let wide_inline = BytesN::<64>::try_from_slice(&[0x42u8; 40]).unwrap();
      let wide_converted = wide_inline.to_packvec();
      assert_eq!(wide_converted.as_slice(), &[0x42u8; 40]);
    } else {
      assert!(Bytes::try_copy_from_slice(&payload).is_err());
    }

    let slice = Wrapper(&[1, 2, 3, 4, 5]);
    assert_eq!(slice.to_packvec().as_slice(), &[1, 2, 3, 4, 5]);
    assert_eq!(slice.to_packvec_mut().as_slice(), &[1, 2, 3, 4, 5]);

    // Heap `VecMut` exercises both inline and heap-growth branches of `segment`.
    let mut heap_mut = BytesMut::with_capacity(128);
    heap_mut.extend_from_slice(&payload);
    let small_seg = Chunk::segment(&heap_mut, 0..5);
    assert_eq!(Chunk::buffer(&small_seg), &payload[..5]);
    let large_seg = Chunk::segment(&heap_mut, 4..50);
    assert_eq!(Chunk::buffer(&large_seg), &payload[4..50]);

    let mut zero_mut = VecMut::<u8, U0>::with_capacity(64);
    zero_mut.extend_from_slice(b"hello world");
    assert_eq!(Chunk::segment(&zero_mut, 2..2).buffer(), b"");
    assert_eq!(Chunk::segment(&zero_mut, 6..11).buffer(), b"world");
    let tail = Chunk::split_off(&mut zero_mut, 5);
    assert_eq!(Chunk::buffer(&zero_mut), b"hello");
    assert_eq!(Chunk::buffer(&tail), b" world");

    // `LocalVec` across default and wider budgets.
    let mut local = LocalVec::from_rc(Rc::from(&b"hello world"[..]));
    assert_eq!(Chunk::remaining(&local), 11);
    assert!(Chunk::has_remaining(&local));
    assert_eq!(Chunk::segment(&local, 6..11).buffer(), b"world");
    let local_tail = Chunk::split_off(&mut local, 5);
    assert_eq!(Chunk::buffer(&local), b"hello");
    assert_eq!(Chunk::buffer(&local_tail), b" world");

    let mut local2 = LocalVec::from_rc(Rc::from(&b"hello world"[..]));
    let local_head = Chunk::split_to(&mut local2, 5);
    assert_eq!(Chunk::buffer(&local_head), b"hello");
    assert_eq!(Chunk::buffer(&local2), b" world");
    assert_eq!(local2.to_packvec().as_slice(), b" world");
    assert_eq!(local2.to_packvec_mut().as_slice(), b" world");

    let mut local_wide =
      LocalVecN::<u8, 64>::try_from_rc(Rc::from(&[0x12u8, 0x34, 0x56, 0x78][..])).unwrap();
    assert_eq!(local_wide.read_u16_le(), 0x3412);
    assert_eq!(Chunk::buffer(&local_wide), &[0x56, 0x78]);
    let err = local_wide.try_read_u32_be().unwrap_err();
    assert_eq!(err.requested().get(), 4);
    assert_eq!(err.available(), 2);
    assert_eq!(Chunk::buffer(&local_wide), &[0x56, 0x78]);
  }

  #[cfg(all(feature = "packvec_0_1", any(feature = "std", feature = "alloc")))]
  #[test]
  #[should_panic]
  fn packvec_vec_mut_heap_split_off_between_len_and_capacity_panics() {
    use packvec_0_1::BytesMut;

    let mut buf = BytesMut::with_capacity(128);
    buf.extend_from_slice(&[1, 2, 3, 4, 5]);
    assert!(buf.capacity() >= 10);
    let _ = Chunk::split_off(&mut buf, 10);
  }

  #[cfg(all(feature = "packvec_0_1", any(feature = "std", feature = "alloc")))]
  #[test]
  #[should_panic]
  fn packvec_local_vec_split_off_out_of_bounds_panics() {
    use packvec_0_1::LocalVec;
    use std::rc::Rc;

    let mut local = LocalVec::from_rc(Rc::from(&[1u8, 2, 3][..]));
    let _ = Chunk::split_off(&mut local, 4);
  }

  #[cfg(all(feature = "packvec_0_1", any(feature = "std", feature = "alloc")))]
  #[test]
  fn packvec_vec_mut_copying_splits_avoid_spare_capacity_and_quadratic_retention() {
    use packvec_0_1::{typenum::U0, BytesMut, VecMut};
    use std::vec;

    // `split_off` copies only the smaller initialized side (never spare capacity).
    let mut buf = BytesMut::with_capacity(1024);
    buf.extend_from_slice(&[0xAAu8; 100]);
    let short_tail = packvec_0_1_impl::split_off_copying(&mut buf, 90);
    assert_eq!(short_tail.as_slice(), &[0xAAu8; 10]);
    assert_eq!(short_tail.capacity(), BytesMut::INLINE_CAPACITY);
    assert_eq!(buf.len(), 90);

    // When prefix is smaller (`10 <= 80`), `split_off` copies prefix inline and returns original.
    let long_tail = packvec_0_1_impl::split_off_copying(&mut buf, 10);
    assert_eq!(long_tail.as_slice(), &[0xAAu8; 80]);
    assert_eq!(buf.as_slice(), &[0xAAu8; 10]);
    assert_eq!(buf.capacity(), BytesMut::INLINE_CAPACITY);

    // When suffix is smaller (`10 < 70`), `split_to` copies suffix inline and returns original.
    let mut buf2 = long_tail;
    let long_head = packvec_0_1_impl::split_to_copying(&mut buf2, 70);
    assert_eq!(long_head.as_slice(), &[0xAAu8; 70]);
    assert_eq!(buf2.as_slice(), &[0xAAu8; 10]);
    assert_eq!(buf2.capacity(), BytesMut::INLINE_CAPACITY);

    // Repeated 1-byte `split_to` continuing with `self` keeps every prefix inline.
    let expected: std::vec::Vec<u8> = (0..1024).map(|i| (i & 0xFF) as u8).collect();
    let mut repeated = BytesMut::with_capacity(1024);
    repeated.extend_from_slice(&expected);
    let mut prefixes = vec![];
    for _ in 0..1023 {
      let head = packvec_0_1_impl::split_to_copying(&mut repeated, 1);
      assert_eq!(head.capacity(), BytesMut::INLINE_CAPACITY);
      prefixes.push(head);
    }
    prefixes.push(Chunk::split_to(&mut repeated, 1));
    assert!(repeated.is_empty());
    let collected: std::vec::Vec<u8> = prefixes.iter().map(|p| p.buffer()[0]).collect();
    assert_eq!(collected, expected);

    // Repeated `split_off(1)` saving `current` and continuing with returned suffix on `U0`:
    // every saved 1-byte prefix has capacity 1 (does NOT retain the original 4 KiB allocation).
    let expected_4k: std::vec::Vec<u8> = (0..4096).map(|i| (i & 0xFF) as u8).collect();
    let mut current = VecMut::<u8, U0>::with_capacity(4096);
    current.extend_from_slice(&expected_4k);
    let mut saved_prefixes = vec![];
    for _ in 0..4095 {
      let next = packvec_0_1_impl::split_off_copying(&mut current, 1);
      assert_eq!(current.capacity(), 1);
      saved_prefixes.push(current);
      current = next;
    }
    saved_prefixes.push(current);
    let collected_off: std::vec::Vec<u8> = saved_prefixes.iter().map(|p| p.buffer()[0]).collect();
    assert_eq!(collected_off, expected_4k);

    // Symmetric `split_to(len - 1)` saving `current` and continuing with returned prefix on `U0`:
    // only one piece retains the original 4 KiB allocation; the other 4,095 pieces have capacity 1.
    let mut current_rev = VecMut::<u8, U0>::with_capacity(4096);
    current_rev.extend_from_slice(&expected_4k);
    let mut saved_suffixes = vec![];
    for _ in 0..4095 {
      let at = current_rev.len() - 1;
      let next = packvec_0_1_impl::split_to_copying(&mut current_rev, at);
      if at > 1 {
        assert_eq!(current_rev.capacity(), 1);
      } else {
        assert_eq!(next.capacity(), 1);
      }
      saved_suffixes.push(current_rev);
      current_rev = next;
    }
    saved_suffixes.push(current_rev);
    assert_eq!(
      saved_suffixes.iter().filter(|p| p.capacity() == 1).count(),
      4095
    );
    saved_suffixes.reverse();
    let collected_to: std::vec::Vec<u8> = saved_suffixes.iter().map(|p| p.buffer()[0]).collect();
    assert_eq!(collected_to, expected_4k);

    // Boundary splits (`at == 0` and `at == len`) short-circuit without allocating spare space.
    let mut spare = BytesMut::with_capacity(1024);
    spare.extend_from_slice(&[1, 2, 3, 4]);
    let orig_ptr = spare.as_ptr();
    let empty_tail = Chunk::split_off(&mut spare, 4);
    assert!(empty_tail.is_empty());
    assert_eq!(empty_tail.capacity(), BytesMut::INLINE_CAPACITY);
    let moved = Chunk::split_off(&mut spare, 0);
    assert!(spare.is_empty());
    assert!(core::ptr::eq(moved.as_ptr(), orig_ptr));
  }

  #[cfg(all(feature = "packvec_0_1", any(feature = "std", feature = "alloc")))]
  #[test]
  #[should_panic]
  fn packvec_local_vec_split_to_out_of_bounds_panics() {
    use packvec_0_1::LocalVec;
    use std::rc::Rc;

    let mut local = LocalVec::from_rc(Rc::from(&[1u8, 2, 3][..]));
    let _ = Chunk::split_to(&mut local, 4);
  }

  #[cfg(all(feature = "packvec_0_2", any(feature = "std", feature = "alloc")))]
  #[test]
  fn packvec_0_2_vec_mut_copying_splits_avoid_spare_capacity() {
    use packvec_0_2::{typenum::U0, BytesMut, VecMut};
    use std::vec;

    let mut buf = BytesMut::with_capacity(1024);
    buf.extend_from_slice(&[0xAAu8; 100]);
    let short_tail = packvec_0_2_impl::split_off_copying(&mut buf, 90);
    assert_eq!(short_tail.as_slice(), &[0xAAu8; 10]);
    assert_eq!(short_tail.capacity(), BytesMut::INLINE_CAPACITY);
    assert_eq!(buf.len(), 90);

    let long_tail = packvec_0_2_impl::split_off_copying(&mut buf, 10);
    assert_eq!(long_tail.as_slice(), &[0xAAu8; 80]);
    assert_eq!(buf.as_slice(), &[0xAAu8; 10]);
    assert_eq!(buf.capacity(), BytesMut::INLINE_CAPACITY);

    let mut buf2 = long_tail;
    let long_head = packvec_0_2_impl::split_to_copying(&mut buf2, 70);
    assert_eq!(long_head.as_slice(), &[0xAAu8; 70]);
    assert_eq!(buf2.as_slice(), &[0xAAu8; 10]);
    assert_eq!(buf2.capacity(), BytesMut::INLINE_CAPACITY);

    let expected: std::vec::Vec<u8> = (0..256).map(|i| (i & 0xFF) as u8).collect();
    let mut current = VecMut::<u8, U0>::with_capacity(256);
    current.extend_from_slice(&expected);
    let mut pieces = vec![];
    for _ in 0..255 {
      let next = packvec_0_2_impl::split_off_copying(&mut current, 1);
      assert_eq!(current.capacity(), 1);
      pieces.push(current);
      current = next;
    }
    pieces.push(current);
    let collected: std::vec::Vec<u8> = pieces.iter().map(|p| p.buffer()[0]).collect();
    assert_eq!(collected, expected);
  }

  #[cfg(all(feature = "packvec_0_3", any(feature = "std", feature = "alloc")))]
  #[test]
  fn packvec_0_3_vec_mut_copying_splits_avoid_spare_capacity() {
    use packvec_0_3::{typenum::U0, BytesMut, VecMut};
    use std::vec;

    let mut buf = BytesMut::with_capacity(1024);
    buf.extend_from_slice(&[0xAAu8; 100]);
    let short_tail = packvec_0_3_impl::split_off_copying(&mut buf, 90);
    assert_eq!(short_tail.as_slice(), &[0xAAu8; 10]);
    assert_eq!(short_tail.capacity(), BytesMut::INLINE_CAPACITY);
    assert_eq!(buf.len(), 90);

    let long_tail = packvec_0_3_impl::split_off_copying(&mut buf, 10);
    assert_eq!(long_tail.as_slice(), &[0xAAu8; 80]);
    assert_eq!(buf.as_slice(), &[0xAAu8; 10]);
    assert_eq!(buf.capacity(), BytesMut::INLINE_CAPACITY);

    let mut buf2 = long_tail;
    let long_head = packvec_0_3_impl::split_to_copying(&mut buf2, 70);
    assert_eq!(long_head.as_slice(), &[0xAAu8; 70]);
    assert_eq!(buf2.as_slice(), &[0xAAu8; 10]);
    assert_eq!(buf2.capacity(), BytesMut::INLINE_CAPACITY);

    let expected: std::vec::Vec<u8> = (0..256).map(|i| (i & 0xFF) as u8).collect();
    let mut current = VecMut::<u8, U0>::with_capacity(256);
    current.extend_from_slice(&expected);
    let mut pieces = vec![];
    for _ in 0..255 {
      let next = packvec_0_3_impl::split_off_copying(&mut current, 1);
      assert_eq!(current.capacity(), 1);
      pieces.push(current);
      current = next;
    }
    pieces.push(current);
    let collected: std::vec::Vec<u8> = pieces.iter().map(|p| p.buffer()[0]).collect();
    assert_eq!(collected, expected);
  }

  #[test]
  fn dyn_chunk_is_object_safe_and_usable() {
    fn read_via_dyn(chunk: &mut dyn Chunk) -> (u8, u16, usize) {
      let first = chunk.read_u8();
      let next = chunk.read_u16_be();
      let left = chunk.remaining();
      (first, next, left)
    }

    let mut slice: &[u8] = &[0x12, 0x34, 0x56, 0x78];
    assert_eq!(read_via_dyn(&mut slice), (0x12, 0x3456, 1));
    assert_eq!(slice.buffer(), &[0x78]);

    let dyn_ref: &dyn Chunk = &slice;
    let mut peeker = RefPeeker::new(dyn_ref);
    assert_eq!(peeker.read_u8(), 0x78);
    assert_eq!(peeker.remaining(), 0);

    #[cfg(all(feature = "allocator_api", any(feature = "std", feature = "alloc")))]
    {
      let copied =
        Chunk::to_vec_in(&dyn_ref.buffer(), std::alloc::Global).expect("global allocation");
      assert_eq!(copied.as_slice(), &[0x78]);
    }
  }
}
