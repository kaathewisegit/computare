use crate::generate_f64_vec_range;
use computare_core::assert_almost_eq;
use computare_linalg::{MatrixRef, ops::gemm_u};
use computare_testing::arbitrary::{arbtest, f64_range};

#[test]
fn gemm_basic_arbitrary() {
    arbtest(|u| {
        let num_rows = u.int_in_range(1..=100)?;
        let num_inner = u.int_in_range(1..=100)?;
        let num_cols = u.int_in_range(1..=100)?;

        let a = generate_f64_vec_range(u, num_rows * num_inner, 0.0, 1000.0)?;
        let b = generate_f64_vec_range(u, num_inner * num_cols, 0.0, 1000.0)?;
        let mut dst = vec![0.0; num_rows * num_cols];

        let a_matrix = MatrixRef::from_slice(&a, num_rows, num_inner);
        let b_matrix = MatrixRef::from_slice(&b, num_inner, num_cols);
        let dst_matrix =
            MatrixRef::from_slice_mut(&mut dst, num_rows, num_cols);

        unsafe { gemm_u(1.0, a_matrix, b_matrix, 0.0, dst_matrix) };

        for i in 0..num_rows {
            for j in 0..num_cols {
                let mut expected = 0.0;
                for k in 0..num_inner {
                    expected += a[i * num_inner + k] * b[k * num_cols + j];
                }

                assert_almost_eq!(
                    dst[i * num_cols + j],
                    expected,
                    relative = 1e-14;
                    "a = {a:?}, b = {b:?}, index = ({i}, {j})"
                );
            }
        }

        Ok(())
    })
    .size_min(2u32.pow(12));
}

#[test]
fn gemm_arbitrary() {
    arbtest(|u| {
        let num_rows = u.int_in_range(1..=100)?;
        let num_inner = u.int_in_range(1..=100)?;
        let num_cols = u.int_in_range(1..=100)?;

        let alpha = f64_range(u, 0.0, 2.0)?;
        let beta = f64_range(u, 0.0, 2.0)?;

        let a = generate_f64_vec_range(u, num_rows * num_inner, 0.0, 1000.0)?;
        let b = generate_f64_vec_range(u, num_inner * num_cols, 0.0, 1000.0)?;
        let c = generate_f64_vec_range(u, num_rows * num_cols, 0.0, 1000.0)?;
        let mut dst = c.clone();

        let a_matrix = MatrixRef::from_slice(&a, num_rows, num_inner);
        let b_matrix = MatrixRef::from_slice(&b, num_inner, num_cols);
        let dst_matrix =
            MatrixRef::from_slice_mut(&mut dst, num_rows, num_cols);

        unsafe { gemm_u(alpha, a_matrix, b_matrix, beta, dst_matrix) };

        for i in 0..num_rows {
            for j in 0..num_cols {
                let mut expected = 0.0;
                for k in 0..num_inner {
                    expected += a[i * num_inner + k] * b[k * num_cols + j];
                }
                expected = alpha * expected + beta * c[i * num_cols + j];

                assert_almost_eq!(
                    dst[i * num_cols + j],
                    expected,
                    relative = 1e-14;
                    "a = {a:?}, b = {b:?}, c = {c:?}, alpha = {alpha}, beta = {beta}, index = ({i}, {j})"
                );
            }
        }

        Ok(())
    })
    .size_min(2u32.pow(12));
}
