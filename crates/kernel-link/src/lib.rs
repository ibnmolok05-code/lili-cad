//! The bridge from a drawing's curves to the shared kernel.
//!
//! A drawing holds curves, not regions: lines, arcs, circles, ellipses and polylines, drawn in any
//! order and with either winding, with islands drawn inside other loops. The kernel ([`lili_geom`])
//! extrudes and revolves *regions*, and its entry point takes its own [`Curve2`] values. This crate
//! is the one place that knows both sides: it turns drawn [`Segment`]s, [`Circle`]s, [`Ellipse`]s
//! and [`Polyline`]s into [`Curve2`] values and hands the closed loops to the kernel.
//!
//! The conversion is exact where the drawing is exact. A line stays a line, a circular arc stays an
//! arc in the direction the drawing runs it, a circle stays one full arc, and an ellipse keeps its
//! axes (the kernel itself turns it into rational quadratic pieces, exactly). A spline has no exact
//! `Curve2` form yet, so it is refused with [`LinkError::SplineNotBridged`] instead of being
//! quietly sampled: the numbers this bridge produces are exact, and an approximation would break
//! that.
//!
//! Nothing here is kernel work. No geometry is computed and no tolerance is chosen: the loops go to
//! [`lili_geom::regions_from_loops`], and it decides what a region is and what it refuses.
//!
//! ```no_run
//! use cadcraft_geom::{Line, Segment, Vec2};
//! use cadcraft_kernel_link::{DrawingCurve, region_from_drawing};
//! use lili_geom::extrude;
//! use sketcore_record::Plane;
//!
//! let square = vec![
//!     DrawingCurve::Segment(Segment::Line(Line::new(Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0)))),
//!     DrawingCurve::Segment(Segment::Line(Line::new(Vec2::new(10.0, 0.0), Vec2::new(10.0, 10.0)))),
//!     DrawingCurve::Segment(Segment::Line(Line::new(Vec2::new(10.0, 10.0), Vec2::new(0.0, 10.0)))),
//!     DrawingCurve::Segment(Segment::Line(Line::new(Vec2::new(0.0, 10.0), Vec2::new(0.0, 0.0)))),
//! ];
//! let region = region_from_drawing(&[square])?;
//! let bodies = extrude(&Plane::XY, &[region], 0.0, 5.0)?;
//! assert_eq!(bodies.len(), 1);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use cadcraft_geom::{Arc, Circle, Ellipse, Line, Polyline, Segment, Spline, Vec2 as CadVec2};
use lili_geom::{Curve2, KernelError};
use sketcore_record::{Loop2, Region2, Seg2, Vec2};

/// One drawn curve, as a drawing holds it.
#[derive(Clone, Copy, Debug)]
pub enum DrawingCurve<'a> {
    /// A line or a circular arc, with the direction it is drawn in.
    Segment(Segment),
    /// A whole circle.
    Circle(Circle),
    /// An ellipse, or an elliptical arc.
    Ellipse(Ellipse),
    /// A polyline: lines, and arcs where a vertex carries a bulge.
    Polyline(&'a Polyline),
    /// A NURBS spline, which the bridge does not take yet.
    Spline(&'a Spline),
}

/// Why a drawing could not be handed to the kernel.
#[derive(Debug, thiserror::Error)]
pub enum LinkError {
    /// A spline has no exact `Curve2` form yet.
    #[error("a spline has no exact Curve2 form yet, so it is refused rather than sampled")]
    SplineNotBridged,
    /// The kernel refused the loops: open, flat, self-crossing, or nested too deep.
    #[error("the kernel refused the profile: {0}")]
    Kernel(#[from] KernelError),
}

/// The same point on the kernel's side.
fn point(p: CadVec2) -> Vec2 {
    Vec2::new(p.x, p.y)
}

/// A straight segment as a kernel line.
pub fn curve2_from_line(line: &Line) -> Curve2 {
    Curve2::Line { a: point(line.a), b: point(line.b) }
}

/// A circular arc as a kernel arc, in the direction the drawing runs it.
pub fn curve2_from_arc(arc: &Arc, ccw: bool) -> Curve2 {
    let center = point(arc.center);
    let sweep = arc.sweep();
    if ccw {
        Curve2::Arc { center, radius: arc.radius, start: arc.start, sweep }
    } else {
        Curve2::Arc { center, radius: arc.radius, start: arc.start + sweep, sweep: -sweep }
    }
}

/// A whole circle as one full kernel arc.
pub fn curve2_from_circle(circle: &Circle) -> Curve2 {
    Curve2::Arc {
        center: point(circle.center),
        radius: circle.radius,
        start: 0.0,
        sweep: std::f64::consts::TAU,
    }
}

/// An ellipse, or an elliptical arc, as a kernel elliptical arc: the same axes and parameters.
pub fn curve2_from_ellipse(ellipse: &Ellipse) -> Curve2 {
    Curve2::EllipseArc {
        center: point(ellipse.center),
        x_axis: point(ellipse.major),
        y_axis: point(ellipse.minor()),
        start: ellipse.start,
        sweep: ellipse.sweep(),
    }
}

/// One segment, in its own direction.
pub fn curve2_from_segment(segment: &Segment) -> Curve2 {
    match *segment {
        Segment::Line(line) => curve2_from_line(&line),
        Segment::Arc { arc, ccw } => curve2_from_arc(&arc, ccw),
    }
}

/// A polyline as kernel curves, one per vertex pair, including the closing piece of a closed one.
pub fn curves_from_polyline(polyline: &Polyline) -> Vec<Curve2> {
    polyline.segments().iter().map(curve2_from_segment).collect()
}

/// One drawn curve as the kernel curves it makes: a polyline makes one per piece, a spline makes
/// none.
pub fn curves_from_drawing(curve: &DrawingCurve<'_>) -> Result<Vec<Curve2>, LinkError> {
    match *curve {
        DrawingCurve::Segment(segment) => Ok(vec![curve2_from_segment(&segment)]),
        DrawingCurve::Circle(circle) => Ok(vec![curve2_from_circle(&circle)]),
        DrawingCurve::Ellipse(ellipse) => Ok(vec![curve2_from_ellipse(&ellipse)]),
        DrawingCurve::Polyline(polyline) => Ok(curves_from_polyline(polyline)),
        DrawingCurve::Spline(_) => Err(LinkError::SplineNotBridged),
    }
}

/// Every loop of a drawing as a kernel loop, in the order the drawing holds its curves.
pub fn loops_from_drawing(loops: &[Vec<DrawingCurve<'_>>]) -> Result<Vec<Vec<Curve2>>, LinkError> {
    let mut bridged = Vec::with_capacity(loops.len());
    for drawn in loops {
        let mut curves = Vec::with_capacity(drawn.len());
        for curve in drawn {
            curves.extend(curves_from_drawing(curve)?);
        }
        bridged.push(curves);
    }
    Ok(bridged)
}

/// The regions a drawing's loops enclose, with the loops drawn inside them as their holes.
pub fn regions_from_drawing(loops: &[Vec<DrawingCurve<'_>>]) -> Result<Vec<Region2>, LinkError> {
    Ok(lili_geom::regions_from_loops(&loops_from_drawing(loops)?)?)
}

/// The area the drawing's loops enclose, mm², by the kernel's own Green's-theorem sum over their
/// segments: exact for lines and arcs, and `None` when a loop holds a segment the kernel integrates
/// rather than works out (a Bézier or a conic), or when the loops do not make one region.
pub fn area_from_drawing(loops: &[Vec<DrawingCurve<'_>>]) -> Result<Option<f64>, LinkError> {
    let region = region_from_drawing(loops)?;
    let mut rings = region.loops();
    let Some(outer) = rings.next() else { return Ok(None) };
    let Some(outer_area) = lili_geom::loop_area(outer) else { return Ok(None) };
    let mut total = outer_area.abs();
    for hole in rings {
        let Some(hole_area) = lili_geom::loop_area(hole) else { return Ok(None) };
        total -= hole_area.abs();
    }
    Ok(Some(total))
}

/// A drawn segment as the kernel's own segment: the same line, or the same arc in the direction
/// the drawing runs it. A conversion, not a computation.
fn seg2_from_segment(segment: &Segment) -> Seg2 {
    match *segment {
        Segment::Line(line) => Seg2::Line { a: point(line.a), b: point(line.b) },
        Segment::Arc { arc, ccw } => {
            let sweep = arc.sweep();
            if ccw {
                Seg2::Arc { center: point(arc.center), radius: arc.radius, start: arc.start, sweep }
            } else {
                Seg2::Arc { center: point(arc.center), radius: arc.radius, start: arc.start + sweep, sweep: -sweep }
            }
        }
    }
}

/// A closed polyline as one kernel loop: its lines and its arc bulges in the order the drawing runs
/// them, with the closing piece of a closed one.
fn loop2_from_polyline(polyline: &Polyline) -> Loop2 {
    Loop2 { segs: polyline.segments().iter().map(seg2_from_segment).collect() }
}

/// The area a closed polyline encloses, in drawing units², by the kernel's own Green's-theorem sum
/// over its segments: exact for lines and arcs, positive when the polyline runs counter-clockwise,
/// and `None` when the sum is not a finite number.
pub fn loop_area_from_polyline(polyline: &Polyline) -> Option<f64> {
    lili_geom::loop_area(&loop2_from_polyline(polyline))
}

/// The area a circle encloses, in drawing units², as the kernel measures its one full arc.
pub fn circle_area(circle: &Circle) -> Option<f64> {
    lili_geom::loop_area(&Loop2::circle(point(circle.center), circle.radius))
}

/// Whether the drawing's loops make a region the kernel accepts, in the kernel's own terms: each
/// loop finite and of some size, closed within the kernel's join tolerance, not crossing itself, and
/// enclosing some area. `Err` carries the kernel's refusal, which names what a person has to fix;
/// `Err(LinkError::SplineNotBridged)` means the kernel has no opinion on this drawing, because a
/// spline has no exact `Curve2` form yet.
pub fn check_region(loops: &[Vec<DrawingCurve<'_>>]) -> Result<(), LinkError> {
    regions_from_drawing(loops).map(|_| ())
}

/// One region from a drawing's loops, refusing a drawing that encloses more than one.
pub fn region_from_drawing(loops: &[Vec<DrawingCurve<'_>>]) -> Result<Region2, LinkError> {
    Ok(lili_geom::region_from_loops(&loops_from_drawing(loops)?)?)
}
