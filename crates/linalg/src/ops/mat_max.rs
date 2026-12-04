use crate::matrix::Matrix;
use computare_core::Float;

/// Largest absolute value of the matrix
pub fn mat_max_abs<T, M>(m: &M) -> T
where
    T: Float,
    M: Matrix<Item = T> + ?Sized,
{
    if m.num_rows() == 0 || m.num_cols() == 0 {
        return T::NAN;
    }

    let mut max_value = T::ZERO;

    m.for_each(|v| {
        let abs = v.abs();
        if abs > max_value {
            max_value = abs;
        }
    });

    max_value
}
