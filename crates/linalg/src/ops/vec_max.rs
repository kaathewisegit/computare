use crate::vector::Vector;
use computare_core::Float;

/// Maximum value in a vector
///
/// Returns NaN if the vector is empty.
pub fn vec_max<T, V>(v: &V) -> T
where
    T: Float,
    V: Vector<Item = T> + ?Sized,
{
    if v.length() == 0 {
        return T::NAN;
    }

    // SAFETY: we checked above that the vector isn't empty
    let mut max_value = unsafe { *v.at_u(0) };

    for i in 1..v.length() {
        let value = unsafe { *v.at_u(i) };
        if value > max_value {
            max_value = value;
        }
    }
    max_value
}

/// Maximum absolute value in a vector
///
/// Returns NaN if the vector is empty.
pub fn vec_max_abs<T, V>(v: &V) -> T
where
    T: Float,
    V: Vector<Item = T> + ?Sized,
{
    if v.length() == 0 {
        return T::NAN;
    }

    // SAFETY: we checked above that the vector isn't empty
    let mut max_value = unsafe { *v.at_u(0) }.abs();

    for i in 1..v.length() {
        let value = unsafe { *v.at_u(i) }.abs();
        if value > max_value {
            max_value = value;
        }
    }
    max_value
}

/// The index of the maximum value in a vector
///
/// Returns 0 if the vector is empty.
pub fn vec_max_idx<T, V>(v: &V) -> usize
where
    T: Float,
    V: Vector<Item = T> + ?Sized,
{
    if v.length() == 0 {
        return 0;
    }

    // SAFETY: we checked above that the vector isn't empty
    let mut max_value = unsafe { *v.at_u(0) };
    let mut max_index = 0;

    for i in 1..v.length() {
        let value = unsafe { *v.at_u(i) };
        if value > max_value {
            max_value = value;
            max_index = i;
        }
    }
    max_index
}

/// The index of the maximum absolute value in a vector
///
/// Returns 0 if the vector is empty.
pub fn vec_max_abs_idx<T, V>(v: &V) -> usize
where
    T: Float,
    V: Vector<Item = T> + ?Sized,
{
    if v.length() == 0 {
        return 0;
    }

    // SAFETY: we checked above that the vector isn't empty
    let mut max_value = unsafe { *v.at_u(0) }.abs();
    let mut max_index = 0;

    for i in 1..v.length() {
        let value = unsafe { *v.at_u(i) }.abs();
        if value > max_value {
            max_value = value;
            max_index = i;
        }
    }
    max_index
}
