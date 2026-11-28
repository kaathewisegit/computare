use crate::{Float, Num};

macro_rules! impl_float_tolerance {
    ($float:ident, $u:ident, $relative:expr) => {
        impl Tolerance for $float {
            type Absolute = $float;
            type Relative = $float;
            type Ulps = $u;

            const DEFAULT_ABSOLUTE: Self::Absolute = $float::EPSILON;
            const DEFAULT_RELATIVE: Self::Relative = $relative;
            const DEFAULT_ULPS: Self::Ulps = 4;

            fn absolute_diff(&self, other: &Self) -> $float {
                (*self - *other).abs()
            }

            fn relative_diff(&self, other: &Self) -> $float {
                if self.signum() != other.signum() {
                    return $float::INFINITY;
                }

                if self == other {
                    return 0.0;
                }

                let a = self.abs();
                let b = other.abs();

                let (min, max) = (a.min(b), a.max(b));

                (max - min) / min
            }

            fn ulps_diff(&self, other: &Self) -> $u {
                let self_bits = self.to_bits();
                let other_bits = other.to_bits();

                self_bits.abs_diff(other_bits)
            }
        }
    };
}

impl_float_tolerance!(f64, u64, 1e-16);
impl_float_tolerance!(f32, u32, 1e-7);

pub trait Tolerance {
    type Absolute: Num + PartialOrd;
    type Relative: Float;
    type Ulps: Num + PartialOrd;

    const DEFAULT_ABSOLUTE: Self::Absolute;
    const DEFAULT_RELATIVE: Self::Relative;
    const DEFAULT_ULPS: Self::Ulps;

    fn absolute_diff(&self, other: &Self) -> Self::Absolute;

    fn relative_diff(&self, other: &Self) -> Self::Relative;

    fn ulps_diff(&self, other: &Self) -> Self::Ulps;
}

pub struct ToleranceConfig<T: Tolerance> {
    pub absolute: T::Absolute,
    pub relative: T::Relative,
    pub ulps: T::Ulps,
}

impl<T: Tolerance> Default for ToleranceConfig<T> {
    fn default() -> Self {
        Self {
            absolute: T::DEFAULT_ABSOLUTE,
            relative: T::DEFAULT_RELATIVE,
            ulps: T::DEFAULT_ULPS,
        }
    }
}

pub fn is_close<T>(a: &T, b: &T, config: ToleranceConfig<T>) -> bool
where
    T: Tolerance + core::fmt::Debug,
    T::Absolute: core::fmt::Display,
    T::Relative: core::fmt::Display,
{
    a.absolute_diff(b) < config.absolute
        || a.relative_diff(b) < config.relative
        || a.ulps_diff(b) < config.ulps
}

#[macro_export]
macro_rules! almost_eq {
	($a:expr, $b:expr $(, $opt:ident = $val:expr)* $(,)?) => {{
		let mut c = $crate::tolerance::ToleranceConfig::default();
		$(c.$opt = $val;)*

		$crate::tolerance::is_close(&$a, &$b, c)
	}};
}

#[macro_export]
macro_rules! assert_almost_eq {
	($a:expr, $b:expr $(, $opt:ident = $val:expr)* $(,)?) => {{
		$crate::assert_almost_eq!($a, $b $(, $opt = $val)*; "");
	}};

	($a:expr, $b:expr $(, $opt:ident = $val:expr)*; $($arg:tt)+) => {{
		if !$crate::almost_eq!($a, $b, $($opt = $val),*) {
			use $crate::tolerance::Tolerance;
			panic!(
				"assert_almost_eq!({}, {}) failed
     got: {:?}
expected: {:?}
 ---------
abs diff: {}
relative: {}
    ulps: {}
{}",
    				stringify!($a),
    				stringify!($b),
				$a,
				$b,
				$a.absolute_diff(&$b),
				$a.relative_diff(&$b),
				$a.ulps_diff(&$b),
				format_args!($($arg)+)
			);
		}
	}};
}

pub use crate::{almost_eq, assert_almost_eq};
