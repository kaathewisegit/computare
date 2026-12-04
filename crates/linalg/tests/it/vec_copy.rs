use computare_linalg::{StridedVectorRef, ops::vec_copy_u};
use computare_testing::arbitrary::{Result, Unstructured, arbtest};

use crate::{assert_eq_f64_slices, generate_f64_vec};

#[test]
fn copy_slices() {
    arbtest(|u| {
        let len = u.int_in_range(0..=1000usize)?;
        let src: Vec<f64> = generate_f64_vec(u, len)?;
        let mut dst: Vec<f64> = generate_f64_vec(u, len)?;

        unsafe { vec_copy_u(&src[..], &mut dst[..]) };

        assert_eq_f64_slices(&dst, &src);

        Ok(())
    })
    .size_min(2u32.pow(12));
}

fn copy_array<const N: usize>(u: &mut Unstructured<'_>) -> Result<()> {
    let src = u.arbitrary::<[f64; N]>()?;
    let mut dst = u.arbitrary::<[f64; N]>()?;

    unsafe { vec_copy_u(&src[..], &mut dst[..]) };

    assert_eq_f64_slices(&dst, &src);

    Ok(())
}

#[test]
fn copy_array_low() {
    arbtest(copy_array::<0>).size_min(2u32.pow(10));
    arbtest(copy_array::<1>).size_min(2u32.pow(10));
    arbtest(copy_array::<2>).size_min(2u32.pow(10));
    arbtest(copy_array::<3>).size_min(2u32.pow(10));
}

#[test]
fn copy_array_10() {
    arbtest(copy_array::<10>).size_min(2u32.pow(10));
}

#[test]
fn copy_array_100() {
    arbtest(copy_array::<100>).size_min(2u32.pow(10));
}

#[test]
fn copy_strided() {
    arbtest(|u| {
        let len = u.int_in_range(11..=100usize)?;
        let stride = u.int_in_range(1..=10)?;
        let mut src = vec![0.0; len];
        let mut dst = vec![0.0; len];

        for i in (0..len).step_by(stride) {
            src[i] = u.arbitrary()?;
            dst[i] = u.arbitrary()?;
        }

        let dst_old = dst.clone();

        let strided_len = len.div_ceil(stride);
        let src_strided =
            StridedVectorRef::from_slice(&src, strided_len, stride);
        let dst_strided =
            StridedVectorRef::from_slice_mut(&mut dst, strided_len, stride);

        unsafe { vec_copy_u(src_strided, dst_strided) };

        let mut expected = dst_old;
        for j in (0..len).step_by(stride) {
            expected[j] = src[j];
        }

        assert_eq_f64_slices(&dst, &expected);

        Ok(())
    })
    .size_min(2u32.pow(12));
}
