use bytemuck::Zeroable;

use alloc::alloc::{Allocator, Global, Layout, handle_alloc_error};
use core::ptr::{
    NonNull, copy_nonoverlapping, slice_from_raw_parts,
    slice_from_raw_parts_mut,
};

/// A contiguous array allocation for `T`
///
/// Welcome to the undefined behavior galore.
pub struct RawBuffer<T, const ALIGN: usize = 0, A: Allocator = Global> {
    ptr: NonNull<T>,
    alloc: A,
}

// SAFETY: it's only an allocation
unsafe impl<T, const ALIGN: usize, A: Allocator> Send for RawBuffer<T, ALIGN, A>
where
    T: Send,
    A: Send,
{
}
// SAFETY: same as above
unsafe impl<T, const ALIGN: usize, A: Allocator> Sync for RawBuffer<T, ALIGN, A>
where
    T: Sync,
    A: Sync,
{
}

impl<T: Copy, const ALIGN: usize, A: Allocator> RawBuffer<T, ALIGN, A> {
    pub const ALIGNMENT: usize =
        { if ALIGN == 0 { align_of::<T>() } else { ALIGN } };

    /// ```compile_fail
    /// buffer::Buffer::<u8, 3>::new(10);
    /// ```
    const _CHECK_ALIGN_POW2: () = assert!(
        ALIGN == 0 || ALIGN.is_power_of_two(),
        "ALIGN must be a power of two"
    );

    /// ```compile_fail
    /// buffer::Buffer::<u64, 2>::new(10);
    /// ```
    const _CHECK_ALIGN_SIZE: () = assert!(
        ALIGN == 0 || ALIGN >= align_of::<T>(),
        "ALIGN be equal to or bigger than `T`'s required alignment"
    );

    fn layout(capacity: usize) -> Layout {
        assert_ne!(capacity, 0);
        Layout::from_size_align(capacity * size_of::<T>(), Self::ALIGNMENT)
            .expect("`capacity` too big")
    }

    pub fn dangling_in(alloc: A) -> Self {
        #[expect(unused)]
        {
            Self::_CHECK_ALIGN_POW2;
            Self::_CHECK_ALIGN_SIZE;
        }
        Self {
            ptr: NonNull::dangling(),
            alloc,
        }
    }

    /// Allocate a new uninitialized buffer of size `capacity`.
    pub fn uninit_in(capacity: usize, alloc: A) -> Self {
        #[expect(unused)]
        {
            Self::_CHECK_ALIGN_POW2;
            Self::_CHECK_ALIGN_SIZE;
        }

        if capacity == 0 || size_of::<T>() == 0 {
            return Self::dangling_in(alloc);
        }

        let layout = Self::layout(capacity);

        // SAFETY: we've checked above that capacity/size isn't 0 and there's a
        // const assertion that size_of::<T> isn't 0.
        let ptr = match alloc.allocate(layout) {
            Ok(ptr) => ptr.cast(),
            Err(_) => handle_alloc_error(layout),
        };

        Self { ptr, alloc }
    }

    /// Allocates a new buffer of size `capacity` with all bits set to 0
    pub fn zeroed_in(capacity: usize, alloc: A) -> Self
    where
        T: Zeroable,
    {
        #[expect(unused)]
        {
            Self::_CHECK_ALIGN_POW2;
            Self::_CHECK_ALIGN_SIZE;
        }

        if capacity == 0 || size_of::<T>() == 0 {
            return Self::dangling_in(alloc);
        }

        let layout = Self::layout(capacity);

        // SAFETY: same as in `Self::uninit_in`
        let ptr = match alloc.allocate_zeroed(layout) {
            Ok(ptr) => ptr.cast(),
            Err(_) => handle_alloc_error(layout),
        };

        Self { ptr, alloc }
    }

    /// Allocates a buffer of different length and copies elements into it
    ///
    /// Note that if `new_capacity < old_capacity` the buffer will shrink and
    /// the elements which don't fit into the new buffer will be forgotten.  If
    /// `new_capacity > old_capacity` the remaining space will be filled by
    /// poisoned values, which must not be read or included in slices.
    ///
    /// # Safety
    ///
    /// - `old_capacity` must be the current capacity of the buffer.
    pub unsafe fn reallocate(
        &mut self,
        old_capacity: usize,
        new_capacity: usize,
    ) {
        if new_capacity == 0 || size_of::<T>() == 0 {
            self.ptr = NonNull::dangling();
            return;
        }

        let new_layout = Self::layout(new_capacity);

        if old_capacity == 0 {
            // SAFETY: `new_capacity` is not zero per the check above
            let ptr = match self.alloc.allocate(new_layout) {
                Ok(ptr) => ptr,
                Err(_) => handle_alloc_error(new_layout),
            };

            self.ptr = ptr.cast();
            return;
        }

        let old_layout = Self::layout(old_capacity);
        // SAFETY: the pointer points to a live allocation described by
        // `old_layout`, which fits inside `new_layout`.
        let ptr = if new_capacity > old_capacity {
            unsafe { self.alloc.grow(self.ptr.cast(), old_layout, new_layout) }
        } else {
            unsafe {
                self.alloc.shrink(self.ptr.cast(), old_layout, new_layout)
            }
        };

        self.ptr = match ptr {
            Ok(ptr) => ptr.cast(),
            Err(_) => handle_alloc_error(new_layout),
        };
    }

    /// Zeroed version of `reallocate`
    ///
    /// # Safety
    ///
    /// See [`Self::reallocate`].
    pub unsafe fn reallocate_zeroed(
        &mut self,
        old_capacity: usize,
        new_capacity: usize,
    ) {
        if new_capacity == 0 || size_of::<T>() == 0 {
            self.ptr = NonNull::dangling();
            return;
        }

        let new_layout = Self::layout(new_capacity);

        if old_capacity == 0 {
            // SAFETY: `new_capacity` is not zero per the check above
            let ptr = match self.alloc.allocate_zeroed(new_layout) {
                Ok(ptr) => ptr,
                Err(_) => handle_alloc_error(new_layout),
            };

            self.ptr = ptr.cast();
            return;
        }

        let old_layout = Self::layout(old_capacity);
        // SAFETY: the pointer points to a live allocation described by
        // `old_layout`, which fits inside `new_layout`.
        let ptr = if new_capacity > old_capacity {
            unsafe {
                self.alloc
                    .grow_zeroed(self.ptr.cast(), old_layout, new_layout)
            }
        } else {
            unsafe {
                self.alloc.shrink(self.ptr.cast(), old_layout, new_layout)
            }
        };

        self.ptr = match ptr {
            Ok(ptr) => ptr.cast(),
            Err(_) => handle_alloc_error(new_layout),
        };
    }

    /// Clone the buffer
    ///
    /// # Safety
    ///
    /// `capacity` must be the capacity of `self`.
    pub unsafe fn duplicate(&self, capacity: usize) -> Self
    where
        A: Clone,
    {
        let out = Self::uninit_in(capacity, self.alloc.clone());

        // SAFETY: `self` and `out` are of size `capacity` and do not overlap
        unsafe {
            copy_nonoverlapping::<T>(
                self.ptr.as_ptr(),
                out.ptr.as_ptr(),
                capacity,
            )
        }

        out
    }

    pub fn from_slice_in(slice: &[T], alloc: A) -> Self {
        let len = slice.len();
        if len == 0 {
            return Self::dangling_in(alloc);
        }
        // SAFETY: we'll overwrite them
        let out = Self::uninit_in(len, alloc);
        // SAFETY: both `slice` and `out` have the length of `len`,
        // `out` is writeable
        unsafe {
            copy_nonoverlapping::<T>(slice.as_ptr(), out.ptr().as_ptr(), len)
        }
        out
    }

    pub fn repeat_in(value: T, len: usize, alloc: A) -> Self {
        if len == 0 {
            return Self::dangling_in(alloc);
        }

        let out = Self::uninit_in(len, alloc);

        for index in 0..len {
            // SAFETY: `index` is less than the buffer capacity
            unsafe { out.ptr().as_ptr().add(index).write(value) };
        }

        // SAFETY: all of the uninitialized elements have been overwritten
        out
    }

    /// # Safety
    ///
    /// - `index * size_of::<T>()` must not overflow `isize`.
    /// - `index` must be less than the buffer capacity.
    ///
    /// Additionally, the resulting pointer is only valid if `idx` is
    /// within the buffer's capacity.
    pub unsafe fn get(&self, index: usize) -> *const T {
        // SAFETY: function's unsafe invariant
        unsafe { self.ptr.add(index) }.as_ptr()
    }

    /// # Safety
    ///
    /// See [`Self::get`].
    pub unsafe fn get_mut(&self, index: usize) -> *mut T {
        // SAFETY: same as `get`
        (unsafe { self.get(index) }) as *mut T
    }

    pub fn ptr(&self) -> NonNull<T> {
        self.ptr
    }

    pub fn ptr_raw(&self) -> *mut T {
        self.ptr.as_ptr()
    }

    pub fn allocator(&self) -> &A {
        &self.alloc
    }

    /// # Safety
    ///
    /// For the resulting `[T]` to be usable, the following must be satisfied:
    ///
    /// - `offset + len` must be less or equal to the buffer's capacity.
    /// - All elements in the slice must be initialized.
    pub unsafe fn get_raw_slice_mut(
        &mut self,
        offset: usize,
        len: usize,
    ) -> *mut [T] {
        // SAFETY: (from `slice::from_raw_parts_mut`)
        // - `ptr` is non-null, valid, and points to an allocation
        //   `capacity * size_of::<T>()` large.
        // - The data is aligned
        // - The reference is unique
        // - Total size is less than `isize::MAX`, checked by
        //   `Layout::from_size_align`
        slice_from_raw_parts_mut(unsafe { self.ptr_raw().add(offset) }, len)
    }

    /// # Safety
    ///
    /// See [`Self::as_raw_slice_mut`].
    pub unsafe fn get_raw_slice(
        &self,
        offset: usize,
        len: usize,
    ) -> *const [T] {
        // SAFETY: same as `as_raw_slice_mut`
        slice_from_raw_parts(unsafe { self.ptr_raw().add(offset) }, len)
    }

    /// Deallocate the buffer
    ///
    /// # Safety
    ///
    /// The `capacity` must be correct.  The slice **must not be used** after
    /// this method is called.
    pub unsafe fn deallocate(&mut self, capacity: usize) {
        if capacity == 0 || size_of::<T>() == 0 {
            return;
        }

        let layout = Self::layout(capacity);
        // SAFETY: capacity (and thus layout) should be valid by the
        // function invariant.
        unsafe { self.alloc.deallocate(self.ptr.cast(), layout) };
    }
}

impl<T: Copy, const ALIGN: usize> RawBuffer<T, ALIGN, Global> {
    pub fn dangling() -> Self {
        Self::dangling_in(Global)
    }

    pub fn uninit(capacity: usize) -> Self {
        Self::uninit_in(capacity, Global)
    }

    pub fn zeroed(capacity: usize) -> Self
    where
        T: Zeroable,
    {
        Self::zeroed_in(capacity, Global)
    }

    pub fn from_slice(slice: &[T]) -> Self {
        Self::from_slice_in(slice, Global)
    }

    pub fn repeat(value: T, len: usize) -> Self {
        Self::repeat_in(value, len, Global)
    }
}
