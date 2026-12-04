use crate::generate_f64_vec;
use computare_linalg::{MatrixRef, ops::mat_max_abs};
use computare_testing::arbitrary::arbtest;

#[test]
fn max_abs_arbitrary() {
    arbtest(|u| {
        let num_rows = u.int_in_range(1..=1000)?;
        let num_cols = u.int_in_range(1..=1000)?;
        println!("{num_rows} x {num_cols}");

        let values = generate_f64_vec(u, num_rows * num_cols)?;
        let matrix = MatrixRef::from_slice(&values, num_rows, num_cols);

        let expected = values
            .iter()
            .fold(0.0_f64, |acc, value| acc.max(value.abs()));

        assert_eq!(mat_max_abs(matrix), expected, "{values:?}");
        Ok(())
    })
    .size_min(2u32.pow(10));
}

#[test]
fn max_abs_empty() {
    let matrix = MatrixRef::<f64>::from_slice(&[], 0, 0);
    assert!(mat_max_abs(matrix).is_nan());
}
