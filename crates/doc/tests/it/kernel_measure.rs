//! The area the app reports and the area the kernel measures are one number.
//!
//! Each case asks both sides for the same shape: [`cadcraft_doc::measure`], which is the path every
//! area the app shows now takes, against the app's own exact integral (`Polyline::area`, πab) and
//! against the closed form where there is one. A kernel revision that measures a profile
//! differently from the drawing fails here before a user sees the number.

use std::f64::consts::PI;

use cadcraft_doc::measure::{circle_area, ellipse_area, polyline_area};
use cadcraft_geom::{Circle, PolyVertex, Polyline, Vec2};

/// A polyline through `points`, each vertex carrying its bulge (tan θ/4, positive is
/// counter-clockwise).
fn poly(points: &[(f64, f64)], bulges: &[f64], closed: bool) -> Polyline {
    let vertices = points
        .iter()
        .zip(bulges)
        .map(|(&(x, y), &bulge)| PolyVertex { p: Vec2::new(x, y), bulge, ..PolyVertex::default() })
        .collect();
    Polyline { vertices, closed }
}

/// Every case, printed: the kernel's number, the app's integral, and the closed form.
fn report(name: &str, kernel: f64, app: f64, exact: f64) {
    println!("{name}: kernel={kernel:.9} app={app:.9} exact={exact:.9} delta={:.3e}", (kernel - exact).abs());
}

/// The kernel's area and the app's own integral are one number on every shape the app draws, and
/// both are the closed form.
#[test]
fn the_kernel_area_is_the_app_area() {
    let cases: Vec<(&str, Polyline, f64)> = vec![
        ("rectangle 100x60", poly(&[(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (0.0, 60.0)], &[0.0; 4], true), 6_000.0),
        ("triangle", poly(&[(0.0, 0.0), (30.0, 0.0), (0.0, 40.0)], &[0.0; 3], true), 600.0),
        // A circle drawn as two vertices, each a half-circle bulge: radius 50.
        ("circle from bulges r=50", poly(&[(-50.0, 0.0), (50.0, 0.0)], &[1.0, 1.0], true), PI * 50.0 * 50.0),
        // A stadium: a 100 x 50 body with a half-circle end on each side, r = 25.
        (
            "stadium 100x50",
            poly(&[(0.0, 25.0), (100.0, 25.0), (100.0, -25.0), (0.0, -25.0)], &[0.0, -1.0, 0.0, -1.0], true),
            100.0 * 50.0 + PI * 25.0 * 25.0,
        ),
    ];
    let mut worst: f64 = 0.0;
    for (name, p, exact) in cases {
        let kernel = polyline_area(&p);
        let app = p.area();
        let (kernel, app) = (kernel.abs(), app.abs());
        report(name, kernel, app, exact);
        assert!((kernel - app).abs() < 1e-9 * exact.max(1.0), "{name}: kernel {kernel}, app {app}");
        assert!((kernel - exact).abs() < 1e-9 * exact.max(1.0), "{name}: kernel {kernel}, exact {exact}");
        worst = worst.max((kernel - exact).abs());
    }
    assert!(worst < 1e-9 * 10_000.0, "the worst case is off by {worst}");
}

/// The sign is the drawing's: a ring drawn the other way round measures the same and signs the
/// other way, on both sides.
#[test]
fn the_kernel_keeps_the_direction_the_polyline_is_drawn_in() {
    let ccw = poly(&[(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (0.0, 60.0)], &[0.0; 4], true);
    let cw = poly(&[(0.0, 60.0), (100.0, 60.0), (100.0, 0.0), (0.0, 0.0)], &[0.0; 4], true);
    let (a, b) = (polyline_area(&ccw), polyline_area(&cw));
    report("counter-clockwise", a, ccw.area(), 6_000.0);
    report("clockwise", b, cw.area(), -6_000.0);
    assert!(a > 0.0 && b < 0.0, "kernel signs: {a}, {b}");
    assert!((a + b).abs() < 1e-9, "the two directions do not cancel: {a} {b}");
}

/// A circle's area is the kernel's measure of its one full arc, and a circle drawn as bulges
/// measures the same through the polyline path: two ways in, one number.
#[test]
fn the_kernel_circle_is_the_kernel_loop() {
    let c = Circle { center: Vec2::new(120.0, -40.0), radius: 50.0 };
    let kernel = circle_area(&c);
    let drawn = poly(&[(70.0, -40.0), (170.0, -40.0)], &[1.0, 1.0], true);
    let loop_area = polyline_area(&drawn).abs();
    report("circle r=50", kernel, loop_area, PI * 50.0 * 50.0);
    assert!((kernel - PI * 2_500.0).abs() < 1e-6, "circle: {kernel}");
    assert!((kernel - loop_area).abs() < 1e-9, "circle {kernel} against the bulge loop {loop_area}");
}

/// A full ellipse keeps its closed form: the kernel declines a conic's area rather than integrate
/// it, so πab is the answer the app reports, and it is exact.
#[test]
fn the_ellipse_keeps_its_closed_form() {
    let (major, minor) = (80.0, 30.0);
    let app = ellipse_area(major, minor);
    report("ellipse 80x30", app, app, PI * major * minor);
    assert!((app - PI * major * minor).abs() < 1e-9, "ellipse: {app}");
}
