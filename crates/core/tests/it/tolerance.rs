use computare_core::tolerance::{Tolerance, assert_almost_eq};

#[test]
fn absolute_diff() {
    assert_eq!(1.0f64.absolute_diff(&3.0), 2.0);
    assert_eq!(3.0f64.absolute_diff(&1.0), 2.0);
    assert_eq!((-1.0f64).absolute_diff(&1.0), 2.0);

    assert_eq!(1.0f32.absolute_diff(&3.0), 2.0);
    assert_eq!((-1.0f32).absolute_diff(&1.0), 2.0);
}

#[test]
fn relative_diff() {
    assert_eq!(1.0f64.relative_diff(&1.0), 0.0);
    assert_eq!(2.0f64.relative_diff(&1.0), 1.0);
    assert_eq!(1.0f64.relative_diff(&2.0), 1.0);
    assert_eq!((-2.0f64).relative_diff(&-1.0), 1.0);

    assert_eq!(1.0f64.relative_diff(&-1.0), f64::INFINITY);
    assert_eq!((-1.0f32).relative_diff(&1.0), f32::INFINITY);

    assert_eq!(1.0f32.relative_diff(&1.0), 0.0);
    assert_eq!(2.0f32.relative_diff(&1.0), 1.0);
}

#[test]
fn ulps_diff() {
    assert_eq!(1.0f64.ulps_diff(&1.0), 0);
    assert_eq!(1.0f32.ulps_diff(&1.0), 0);

    let mut up = 1.0f64;
    let mut down = 1.0f64;
    for offset in 0..100 {
        assert_eq!(1.0f64.ulps_diff(&up), offset as u64);
        assert_eq!(up.ulps_diff(&1.0), offset as u64);
        assert_eq!(1.0f64.ulps_diff(&down), offset as u64);
        assert_eq!(down.ulps_diff(&1.0), offset as u64);

        up = up.next_up();
        down = down.next_down();
    }

    let mut up = 1.0f32;
    let mut down = 1.0f32;
    for offset in 0..100 {
        assert_eq!(1.0f32.ulps_diff(&up), offset as u32);
        assert_eq!(up.ulps_diff(&1.0), offset as u32);
        assert_eq!(1.0f32.ulps_diff(&down), offset as u32);
        assert_eq!(down.ulps_diff(&1.0), offset as u32);

        up = up.next_up();
        down = down.next_down();
    }
}

#[test]
fn almost_eq_macro() {
    assert!(computare_core::almost_eq!(1.0f64, 1.0));
    assert!(computare_core::almost_eq!(1.0f32, 1.0));

    assert!(!computare_core::almost_eq!(1.0f64, 1.1));
    assert!(!computare_core::almost_eq!(1.0f32, 1.1));

    assert!(computare_core::almost_eq!(1.0f64, 1.1, absolute = 0.2));
    assert!(computare_core::almost_eq!(1.0f32, 1.1, absolute = 0.2));

    assert!(computare_core::almost_eq!(1.0f64, 1.1, relative = 0.2));
    assert!(computare_core::almost_eq!(1.0f32, 1.1, relative = 0.2));

    assert!(computare_core::almost_eq!(1.0f64, 1.1, ulps = u64::MAX));
    assert!(computare_core::almost_eq!(1.0f32, 1.1, ulps = u32::MAX));
}

#[test]
fn assert_almost_eq_macro() {
    assert_almost_eq!(1.0f64, 1.0);
    assert_almost_eq!(1.0f32, 1.0);
    assert_almost_eq!(1.0f64, 1.1, absolute = 0.2);
    assert_almost_eq!(1.0f32, 1.1, absolute = 0.2);
    assert_almost_eq!(1.0f64, 1.1, relative = 0.2);
    assert_almost_eq!(1.0f32, 1.1, relative = 0.2);
}
