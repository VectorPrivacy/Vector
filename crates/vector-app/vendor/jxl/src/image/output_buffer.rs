// Copyright (c) the JPEG XL Project Authors. All rights reserved.
//
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.

use std::fmt::Debug;
use std::marker::PhantomData;

use super::internal::RawImageBuffer;
use super::{RawImageRectMut, Rect};
use crate::image::ImageDataType;

/// Takes a picture as the tiles it is rendered in, each finished pixel once, in no set order.
pub trait TileSink: std::fmt::Debug + Sync {
    /// A buffer of exactly this many bytes, for a tile to be rendered into.
    fn tile(&self, bytes: usize) -> Vec<u8>;
    /// The tile at `origin`, `size` bytes wide and rows high, its rows packed.
    fn put(&self, origin: (usize, usize), size: (usize, usize), tile: Vec<u8>);
}

#[derive(Debug)]
pub struct JxlOutputBuffer<'a> {
    // Safety invariant: `self` has exclusive (write) access to the accessible bytes of `inner`.
    inner: RawImageBuffer,
    // With a sink, `inner` holds no accessible bytes: only its size means anything.
    sink: Option<&'a dyn TileSink>,
    _ph: PhantomData<&'a mut u8>,
}

impl<'a> JxlOutputBuffer<'a> {
    /// Creates a new JxlOutputBuffer from raw pointers.
    ///
    /// # Safety
    /// - `buf` must be valid for writes for all bytes in the range
    ///   `buf[i*bytes_between_rows..i*bytes_between_rows+bytes_per_row]` for all values of `i`
    ///   from `0` to `num_rows-1`.
    /// - `buf` must be initialized for all the bytes in these ranges.
    /// - The bytes in these ranges must not be accessed as long as the returned `Self` is in scope.
    /// - All the bytes in those ranges (and in between) must be part of the same allocated object.
    pub unsafe fn new_from_ptr(
        buf: *mut u8,
        num_rows: usize,
        bytes_per_row: usize,
        bytes_between_rows: usize,
    ) -> Self {
        JxlOutputBuffer {
            // SAFETY: the safety conditions on RawImageBuffer::new_from_ptr are strictly weaker.
            // We are promised write access to the underlying data, so our own safety invariant is
            // respected.
            inner: unsafe {
                RawImageBuffer::new_from_ptr(
                    buf.cast(),
                    num_rows,
                    bytes_per_row,
                    bytes_between_rows,
                )
            },
            sink: None,
            _ph: PhantomData,
        }
    }

    /// A buffer of this size that hands what is rendered to `sink` and holds nothing itself. For
    /// 8-bit samples: a tile is aligned for bytes.
    pub fn from_sink(sink: &'a dyn TileSink, num_rows: usize, bytes_per_row: usize) -> Self {
        Self {
            inner: RawImageBuffer::sized(num_rows, bytes_per_row),
            sink: Some(sink),
            _ph: PhantomData,
        }
    }

    pub(crate) fn sink(&self) -> Option<&'a dyn TileSink> {
        self.sink
    }

    pub fn from_image_rect_mut(raw: RawImageRectMut<'a>) -> Self {
        Self {
            // Safety note: since `raw` has exclusive access to the data, we are just transferring
            // this access.
            inner: raw.data,
            sink: None,
            _ph: PhantomData,
        }
    }

    pub fn new_with_stride(
        buf: &'a mut [u8],
        num_rows: usize,
        bytes_per_row: usize,
        byte_stride: usize,
    ) -> Self {
        assert_ne!(num_rows, 0);
        assert!(
            buf.len()
                >= byte_stride
                    .checked_mul(num_rows - 1)
                    .unwrap()
                    .checked_add(bytes_per_row)
                    .unwrap()
        );
        // SAFETY: The assert above guarantees that `buf` has enough space to satisfy the first
        // safety requirement, and the rest follow from borrowing from a &mut [].
        unsafe { Self::new_from_ptr(buf.as_mut_ptr(), num_rows, bytes_per_row, byte_stride) }
    }

    pub fn new(buf: &'a mut [u8], num_rows: usize, bytes_per_row: usize) -> Self {
        Self::new_with_stride(buf, num_rows, bytes_per_row, bytes_per_row)
    }

    pub(crate) fn reborrow(lender: &'a mut JxlOutputBuffer<'_>) -> JxlOutputBuffer<'a> {
        // Safety note: this is effectively equivalent to a reborrow.
        Self {
            _ph: PhantomData,
            ..*lender
        }
    }

    pub(crate) fn typed_row_mut<T: ImageDataType>(&mut self, row: usize) -> &mut [T] {
        T::cast_slice_mut(self.row_mut(row))
    }

    pub(crate) fn row_mut(&mut self, row: usize) -> &mut [u8] {
        assert!(self.sink.is_none());
        // SAFETY: we have write access to the data due to safety invariant.
        unsafe { self.inner.row_mut(row) }
    }

    pub fn byte_size(&self) -> (usize, usize) {
        self.inner.byte_size()
    }

    /// # Safety
    /// The caller must guarantee that there are no outstanding lends
    /// of the provided `rect`.
    pub(crate) unsafe fn rect(&self, rect: Rect) -> JxlOutputBuffer<'_> {
        assert!(self.sink.is_none());
        // Safety note: the return value borrows from `self`, so we are lending our memory to the
        // returned JxlOutputBuffer. The caller guarantees that the region identified by
        // `rect` does not overlap with other regions with outstanding borrows, so we have
        // exclusive access to that region.
        Self {
            inner: self.inner.rect(rect),
            sink: None,
            _ph: PhantomData,
        }
    }
}
