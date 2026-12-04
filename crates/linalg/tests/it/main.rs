// I use it to test dynamic versions of routines
mod eucledian_norm;
mod gemm;
mod givens_rotation;
mod mat_max;
mod matrix;
mod matrix_buf;
mod strided_vec_ref;
mod vec_add_scaled;
mod vec_copy;
mod vec_dot;
mod vec_hadamard;
mod vec_max;
mod vec_swap;
mod vector;

use computare_testing::arbitrary::{Result, Unstructured, f64_range};

pub fn generate_f64_vec(u: &mut Unstructured, len: usize) -> Result<Vec<f64>> {
    let mut out = vec![0.0; len];
    for item in &mut out {
        *item = u.arbitrary()?;
    }
    Ok(out)
}

pub fn generate_f64_vec_nonnan(
    u: &mut Unstructured,
    len: usize,
) -> Result<Vec<f64>> {
    let mut out = vec![f64::NAN; len];
    for item in &mut out {
        while item.is_nan() {
            *item = u.arbitrary()?;
        }
    }
    Ok(out)
}

pub fn generate_f64_vec_range(
    u: &mut Unstructured,
    len: usize,
    lower: f64,
    upper: f64,
) -> Result<Vec<f64>> {
    let mut out = vec![0.0; len];
    for item in &mut out {
        *item = f64_range(u, lower, upper)?;
    }
    Ok(out)
}

pub fn assert_eq_f64_slices(a: &[f64], b: &[f64]) {
    assert_eq!(a.len(), b.len());
    for i in 0..a.len() {
        assert_eq!(a[i].to_be_bytes(), b[i].to_be_bytes(), "index {i}");
    }
}
