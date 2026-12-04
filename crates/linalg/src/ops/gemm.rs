use computare_core::{ConstZero, NumAssign};

use crate::matrix::Matrix;

/// Calculates `C = α A B + β C`
pub unsafe fn gemm_u<T, A, B, Dst>(alpha: T, a: &A, b: &B, beta: T, c: &mut Dst)
where
    T: NumAssign + ConstZero + Copy,
    A: Matrix<Item = T> + ?Sized,
    B: Matrix<Item = T> + ?Sized,
    Dst: Matrix<Item = T> + ?Sized,
{
    let n = a.num_rows();
    let m = a.num_cols();
    let p = b.num_cols();

    debug_assert_eq!(m, b.num_rows());

    for i in 0..n {
        for j in 0..p {
            let mut acc = T::ZERO;

            for k in 0..m {
                acc += unsafe { *a.at_u(i, k) * *b.at_u(k, j) };
            }

            let dst = unsafe { c.at_mut_u(i, j) };
            *dst = beta * *dst + alpha * acc;
        }
    }
}

pub fn gemm<T, A, B, Dst>(alpha: T, a: &A, b: &B, beta: T, c: &mut Dst)
where
    T: NumAssign + ConstZero + Copy,
    A: Matrix<Item = T> + ?Sized,
    B: Matrix<Item = T> + ?Sized,
    Dst: Matrix<Item = T> + ?Sized,
{
    assert_eq!(a.num_cols(), b.num_rows());
    unsafe { gemm_u(alpha, a, b, beta, c) };
}
