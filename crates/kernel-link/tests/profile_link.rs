//! A drawing's curves, bridged to the kernel and swept: the volume and the face count each shape
//! must have.
//!
//! Every profile here is drawn the way a drawing holds it, lines, arcs, a circle, an ellipse and a
//! polyline, converted by this crate and handed to the kernel's own extrude and revolve. The
//! expected numbers are the analytic ones, and the kernel's own `tests/profile_bridge.rs` checks the
//! same shapes from hand-built `Curve2` values, so a disagreement here is the bridge's fault.
//!
//! Units are millimetres.

use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

use cadcraft_geom::{Arc, Circle, Ellipse, Line, PolyVertex, Polyline, Segment, Spline, Vec2 as CadVec2};
use cadcraft_kernel_link::{
    DrawingCurve, LinkError, area_from_drawing, check_region, circle_area, curves_from_drawing, loop_area_from_polyline,
    region_from_drawing, regions_from_drawing,
};
use lili_geom::{Body, MeshTolerance, extrude, measure_mass, revolve};
use sketcore_record::{Plane, Vec2};

fn line(from: (f64, f64), to: (f64, f64)) -> DrawingCurve<'static> {
    DrawingCurve::Segment(Segment::Line(Line::new(
        CadVec2::new(from.0, from.1),
        CadVec2::new(to.0, to.1),
    )))
}

fn rectangle(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<DrawingCurve<'static>> {
    vec![
        line((x0, y0), (x1, y0)),
        line((x1, y0), (x1, y1)),
        line((x1, y1), (x0, y1)),
        line((x0, y1), (x0, y0)),
    ]
}

fn circle(center: (f64, f64), radius: f64) -> DrawingCurve<'static> {
    DrawingCurve::Circle(Circle::new(CadVec2::new(center.0, center.1), radius))
}

fn one_body(bodies: Vec<Body>) -> Body {
    assert_eq!(bodies.len(), 1, "one region must give one body");
    bodies.into_iter().next().expect("one body")
}

fn open_edges(body: &Body) -> usize {
    let mesh = body.mesh(&MeshTolerance { chord: 0.05, angle: None }).expect("meshed");
    let key = |p: &sketcore_record::Vec3| {
        ((p.x * 1e9).round() as i64, (p.y * 1e9).round() as i64, (p.z * 1e9).round() as i64)
    };
    let mut edges: HashMap<_, usize> = HashMap::new();
    for triangle in &mesh.triangles {
        for i in 0..3 {
            let a = key(&mesh.positions[triangle[i] as usize]);
            let b = key(&mesh.positions[triangle[(i + 1) % 3] as usize]);
            *edges.entry(if a <= b { (a, b) } else { (b, a) }).or_insert(0) += 1;
        }
    }
    edges.values().filter(|count| **count != 2).count()
}

fn check(name: &str, body: &Body, expected_volume: f64, expected_faces: Option<usize>) {
    let volume = measure_mass(body).expect("measured").volume;
    let faces = body.face_count();
    let open = open_edges(body);
    let error = (volume - expected_volume).abs() / expected_volume;
    println!(
        "{name}: volume={volume:.4} expected={expected_volume:.4} err={error:.2e} faces={faces} open_edges={open}"
    );
    assert!(error < 1e-9, "{name}: volume {volume:.6} != {expected_volume:.6}");
    assert_eq!(open, 0, "{name}: the mesh has open edges");
    if let Some(expected) = expected_faces {
        assert_eq!(faces, expected, "{name}: face count");
    }
}

#[test]
fn a_drawn_rectangle_extruded() {
    let region = region_from_drawing(&[rectangle(0.0, 0.0, 100.0, 60.0)]).expect("one region");
    let body = one_body(extrude(&Plane::XY, &[region], 0.0, 25.0).expect("extruded"));
    check("rectangle 100x60x25", &body, 100.0 * 60.0 * 25.0, Some(6));
}

#[test]
fn a_drawn_plate_with_a_drawn_hole() {
    // The island is drawn as a circle of its own, so the kernel has to make it a hole.
    let loops = [rectangle(0.0, 0.0, 100.0, 60.0), vec![circle((50.0, 30.0), 10.0)]];
    let region = region_from_drawing(&loops).expect("one region");
    let body = one_body(extrude(&Plane::XY, &[region], 0.0, 20.0).expect("extruded"));
    let expected = (100.0 * 60.0 - PI * 10.0 * 10.0) * 20.0;
    check("plate 100x60x20 with a drawn r10 hole", &body, expected, Some(7));
}

#[test]
fn a_drawn_circle_extruded_is_a_cylinder() {
    let region = region_from_drawing(&[vec![circle((0.0, 0.0), 30.0)]]).expect("one region");
    let body = one_body(extrude(&Plane::XY, &[region], 0.0, 50.0).expect("extruded"));
    check("cylinder r30 h50", &body, PI * 30.0 * 30.0 * 50.0, Some(3));
}

#[test]
fn a_drawn_ellipse_extruded() {
    let ellipse = Ellipse::full(CadVec2::new(50.0, 50.0), CadVec2::new(40.0, 0.0), 0.5);
    let region = region_from_drawing(&[vec![DrawingCurve::Ellipse(ellipse)]]).expect("one region");
    let body = one_body(extrude(&Plane::XY, &[region], 0.0, 30.0).expect("extruded"));
    check("ellipse 40x20 x30", &body, PI * 40.0 * 20.0 * 30.0, Some(6));
}

#[test]
fn an_arc_drawn_the_other_way_keeps_its_direction() {
    // A half disc: the diameter drawn left to right, then the arc that runs from its right end back
    // to its left one through the top. A drawing stores that arc as the counter-clockwise one from
    // PI to a full turn, read backwards.
    let arc = Arc::new(CadVec2::ZERO, 20.0, PI, TAU);
    let loops = [vec![
        line((-20.0, 0.0), (20.0, 0.0)),
        DrawingCurve::Segment(Segment::Arc { arc, ccw: false }),
    ]];
    let region = region_from_drawing(&loops).expect("one region");
    let body = one_body(extrude(&Plane::XY, &[region], 0.0, 10.0).expect("extruded"));
    check("half disc r20 x10", &body, PI * 20.0 * 20.0 / 2.0 * 10.0, Some(4));
}

#[test]
fn a_drawn_half_disc_revolved_into_a_sphere() {
    // The right half of a disc of radius 20, revolved about its diameter, which the sketch's y axis
    // is.
    let arc = Arc::new(CadVec2::ZERO, 20.0, -PI / 2.0, PI / 2.0);
    let loops = [vec![
        DrawingCurve::Segment(Segment::Arc { arc, ccw: true }),
        line((0.0, 20.0), (0.0, -20.0)),
    ]];
    let region = region_from_drawing(&loops).expect("one region");
    let body = one_body(revolve(&Plane::XY, &[region], Vec2::ZERO, Vec2::Y, TAU).expect("revolved"));
    check("sphere r20 from a drawn half disc", &body, 4.0 / 3.0 * PI * 20.0 * 20.0 * 20.0, Some(1));
}

#[test]
fn a_drawn_polyline_loop_extruded() {
    let polyline = Polyline::from_points(
        &[
            CadVec2::new(0.0, 0.0),
            CadVec2::new(100.0, 0.0),
            CadVec2::new(100.0, 60.0),
            CadVec2::new(0.0, 60.0),
        ],
        true,
    );
    let region =
        region_from_drawing(&[vec![DrawingCurve::Polyline(&polyline)]]).expect("one region");
    let body = one_body(extrude(&Plane::XY, &[region], 0.0, 25.0).expect("extruded"));
    check("polyline rectangle 100x60x25", &body, 100.0 * 60.0 * 25.0, Some(6));
}

#[test]
fn a_spline_is_refused_rather_than_sampled() {
    let spline = Spline::from_fit_points(&[
        CadVec2::new(0.0, 0.0),
        CadVec2::new(10.0, 20.0),
        CadVec2::new(20.0, -10.0),
        CadVec2::new(30.0, 15.0),
        CadVec2::new(40.0, 0.0),
    ]);
    let error =
        curves_from_drawing(&DrawingCurve::Spline(&spline)).expect_err("a spline has no Curve2");
    assert!(matches!(error, LinkError::SplineNotBridged), "got {error:?}");
}

#[test]
fn an_open_loop_is_refused_and_the_refusal_travels() {
    let loops = [vec![line((0.0, 0.0), (10.0, 0.0)), line((10.0, 0.0), (10.0, 10.0))]];
    let error = regions_from_drawing(&loops).expect_err("an open loop is not a region");
    assert!(matches!(error, LinkError::Kernel(_)), "got {error:?}");
}

/// The number the app shows for a closed shape and the number the kernel measures for it are one
/// number: this is the comparison `cadcraft_doc::Region::area` is switched onto the kernel on, and the
/// test that fails first if a later kernel revision measures a profile differently from the drawing.
#[test]
fn the_kernel_area_matches_the_app_area() {
    // A rectangle drawn as four lines, against the app's own exact integral of the same ring.
    let app = Polyline::from_points(&[(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (0.0, 60.0)].map(|(x, y)| CadVec2::new(x, y)), true);
    let kernel = area_from_drawing(&[rectangle(0.0, 0.0, 100.0, 60.0)]).expect("bridged").expect("measured");
    assert!((kernel - app.area().abs()).abs() < 1e-9, "rectangle: kernel {kernel}, app {}", app.area().abs());

    // A circle: pi r^2, the app's analytic area against the kernel's integral over the same arc.
    let kernel = area_from_drawing(&[vec![circle((0.0, 0.0), 50.0)]]).expect("bridged").expect("measured");
    let app = std::f64::consts::PI * 50.0 * 50.0;
    assert!((kernel - app).abs() < 1e-6, "circle: kernel {kernel}, app {app}");

    // A square with a square island: the outer loop adds, the hole takes away.
    let outer = rectangle(0.0, 0.0, 100.0, 100.0);
    let hole = rectangle(25.0, 25.0, 75.0, 75.0);
    let kernel = area_from_drawing(&[outer, hole]).expect("bridged").expect("measured");
    assert!((kernel - (10_000.0 - 2_500.0)).abs() < 1e-9, "island: kernel {kernel}");
}

/// A polyline through `points`, each vertex carrying its bulge (tan θ/4, positive counter-clockwise).
fn bulged(points: &[(f64, f64)], bulges: &[f64]) -> Polyline {
    let vertices =
        points.iter().zip(bulges).map(|(&(x, y), &bulge)| PolyVertex { p: CadVec2::new(x, y), bulge, ..PolyVertex::default() }).collect();
    Polyline { vertices, closed: true }
}

/// A closed polyline's area and a circle's, measured by the kernel and by the app's own exact
/// integral: the two numbers `cadcraft_doc::measure` puts on the same shape are the same number.
///
/// This is the comparison the app's AREA, props, LIST facts, properties panel and quick properties
/// are switched onto. It runs here, in the job that runs on every push, because the app's own test
/// binary is not built by CI today.
#[test]
fn the_kernel_measures_a_bulged_polyline_like_the_app() {
    let cases: Vec<(&str, Polyline, f64)> = vec![
        ("rectangle 100x60", bulged(&[(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (0.0, 60.0)], &[0.0; 4]), 6_000.0),
        // A circle drawn as two vertices, each a half-circle bulge: radius 50.
        ("circle from bulges r=50", bulged(&[(-50.0, 0.0), (50.0, 0.0)], &[1.0, 1.0]), PI * 50.0 * 50.0),
        // A stadium: a 100 x 50 body with a half-circle end on each side, r = 25.
        ("stadium 100x50", bulged(&[(0.0, 25.0), (100.0, 25.0), (100.0, -25.0), (0.0, -25.0)], &[0.0, -1.0, 0.0, -1.0]), 5_000.0 + PI * 625.0),
    ];
    for (name, polyline, exact) in cases {
        let kernel = loop_area_from_polyline(&polyline).expect("measured").abs();
        let app = polyline.area().abs();
        println!("{name}: kernel={kernel:.9} app={app:.9} exact={exact:.9}");
        assert!((kernel - app).abs() < 1e-9 * exact.max(1.0), "{name}: kernel {kernel}, app {app}");
        assert!((kernel - exact).abs() < 1e-9 * exact.max(1.0), "{name}: kernel {kernel}, exact {exact}");
    }

    // The sign is the drawing's: the same ring the other way round signs the other way, both sides.
    let ccw = bulged(&[(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (0.0, 60.0)], &[0.0; 4]);
    let cw = bulged(&[(0.0, 60.0), (100.0, 60.0), (100.0, 0.0), (0.0, 0.0)], &[0.0; 4]);
    let (a, b) = (loop_area_from_polyline(&ccw).expect("measured"), loop_area_from_polyline(&cw).expect("measured"));
    assert!(a > 0.0 && b < 0.0, "kernel signs: {a}, {b}");
    assert!((a + b).abs() < 1e-9, "the two directions do not cancel: {a} {b}");

    // A circle: the kernel's own full arc against the same circle drawn as two bulges.
    let kernel = circle_area(&Circle { center: CadVec2::new(120.0, -40.0), radius: 50.0 }).expect("measured");
    let drawn = loop_area_from_polyline(&bulged(&[(70.0, -40.0), (170.0, -40.0)], &[1.0, 1.0])).expect("measured").abs();
    println!("circle r=50: kernel={kernel:.9} bulge-loop={drawn:.9} exact={:.9}", PI * 2_500.0);
    assert!((kernel - PI * 2_500.0).abs() < 1e-6, "circle: {kernel}");
    assert!((kernel - drawn).abs() < 1e-9, "circle {kernel} against the bulge loop {drawn}");
}

/// What the kernel says about the loops REGION is handed, printed: the verdicts the command now
/// takes instead of accepting every closed loop it finds.
#[test]
fn the_kernel_decides_whether_loops_are_a_region() {
    let square = rectangle(0.0, 0.0, 100.0, 100.0);
    let island = vec![square.clone(), rectangle(25.0, 25.0, 75.0, 75.0)];

    // A bow tie: the two lobes wind opposite ways, so it encloses nothing, and the kernel says why.
    let bowtie = vec![
        line((0.0, 0.0), (100.0, 100.0)),
        line((100.0, 100.0), (100.0, 0.0)),
        line((100.0, 0.0), (0.0, 100.0)),
        line((0.0, 100.0), (0.0, 0.0)),
    ];
    // Three sides of a square: a gap a person can see.
    let open = vec![line((0.0, 0.0), (100.0, 0.0)), line((100.0, 0.0), (100.0, 100.0)), line((100.0, 100.0), (0.0, 100.0))];

    let cases: Vec<(&str, Vec<Vec<DrawingCurve<'static>>>, Option<&str>)> = vec![
        ("square", vec![square], None),
        ("square with an island", island, None),
        ("bow tie", vec![bowtie], Some("crosses itself")),
        ("open chain", vec![open], Some("is open")),
    ];
    for (name, loops, expected) in cases {
        let verdict = match check_region(&loops) {
            Ok(()) => "accepted".to_string(),
            Err(e) => format!("refused: {e}"),
        };
        println!("{name}: kernel={verdict}");
        match expected {
            None => assert!(check_region(&loops).is_ok(), "{name} must be a region: {verdict}"),
            Some(phrase) => {
                let refusal = check_region(&loops).expect_err(name).to_string();
                assert!(refusal.contains(phrase), "{name}: the refusal must say {phrase:?}, it said {refusal:?}");
            }
        }
    }
}
