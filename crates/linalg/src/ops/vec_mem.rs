use castaway::{LifetimeFree, cast};

use core::{hint::assert_unchecked, mem};

use crate::Vector;

/// Copy elements of `src` into `dst`
///
/// # Safety
///
/// - `src` and `dst` must have the same length.
pub unsafe fn vec_copy_u<T, A, B>(src: &A, dst: &mut B)
where
    T: Copy + LifetimeFree,
    A: Vector<Item = T> + ?Sized,
    B: Vector<Item = T> + ?Sized,
{
    debug_assert_eq!(src.length(), dst.length());

    if let Ok(src) = cast!(src, &[T])
        && let Ok(dst_slice) = cast!(&mut *dst, &mut [T])
    {
        dst_slice.copy_from_slice(src);
    } else {
        for i in 0..src.length() {
            unsafe { *dst.at_mut(i) = *src.at_u(i) };
        }
    }
}

/// Swap elements of `a` and `b`
///
/// # Safety
///
/// - `a` and `b` must have the same length.
pub unsafe fn vec_swap_u<T, A, B>(a: &mut A, b: &mut B)
where
    T: LifetimeFree,
    A: Vector<Item = T> + ?Sized,
    B: Vector<Item = T> + ?Sized,
{
    debug_assert_eq!(a.length(), b.length());

    if let Ok(a) = cast!(&mut *a, &mut [T])
        && let Ok(b) = cast!(&mut *b, &mut [T])
    {
        // SAFETY: assumed by function's invariant
        unsafe { assert_unchecked(a.len() == b.len()) }
        a.swap_with_slice(b);
    } else {
        for i in 0..a.length() {
            unsafe { mem::swap(a.at_mut_u(i), b.at_mut_u(i)) }
        }
    }
}
