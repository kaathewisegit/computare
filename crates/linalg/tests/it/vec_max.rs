use core::cmp::Ordering;

use computare_linalg::ops::{
    vec_max, vec_max_abs, vec_max_abs_idx, vec_max_idx,
};
use computare_testing::arbitrary::arbtest;

fn assert_eq_nan(left: f64, right: f64) {
    assert_eq!(left.to_bits(), right.to_bits(), "{left} != {right}");
}

#[test]
fn vec_max_arbitrary() {
    arbtest(|u| {
        let values: Vec<f64> = u.arbitrary()?;

        let mut max = values.first().copied().unwrap_or(f64::NAN);
        for value in values.iter().skip(1) {
            if *value > max {
                max = *value;
            }
        }

        assert_eq_nan(max, vec_max(&values[..]));
        Ok(())
    })
    .size_min(2u32.pow(12));
}

#[test]
fn vec_max_abs_arbitrary() {
    arbtest(|u| {
        let values: Vec<f64> = u.arbitrary()?;

        let mut max_abs = values.first().map(|v| v.abs()).unwrap_or(f64::NAN);
        for value in values.iter().skip(1) {
            if value.abs() > max_abs {
                max_abs = value.abs();
            }
        }

        assert_eq_nan(max_abs, vec_max_abs(&values[..]));
        Ok(())
    })
    .size_min(2u32.pow(12));
}

#[test]
fn vec_max_idx_arbitrary() {
    arbtest(|u| {
        let values: Vec<f64> = u.arbitrary()?;

        let max_index = values
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| {
                a.partial_cmp(b).unwrap_or(Ordering::Greater)
            })
            .map(|(index, _)| index)
            .unwrap_or(0);

        assert_eq!(max_index, vec_max_idx(&values[..]));
        Ok(())
    })
    .size_min(2u32.pow(12));
}

#[test]
fn vec_max_abs_idx_arbitrary() {
    arbtest(|u| {
        let values: Vec<f64> = u.arbitrary()?;

        let max_index = values
            .iter()
            .map(|v| v.abs())
            .enumerate()
            .max_by(|(_, a), (_, b)| {
                a.partial_cmp(b).unwrap_or(Ordering::Greater)
            })
            .map(|(index, _)| index)
            .unwrap_or(0);

        assert_eq!(max_index, vec_max_abs_idx(&values[..]));
        Ok(())
    })
    .size_min(2u32.pow(12));
}
