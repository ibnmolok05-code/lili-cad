//! The numbers a drawing reports, measured by the shared kernel.
//!
//! Every area an object has is the kernel's number: the drawn curves go to the kernel through
//! [`cadcraft_kernel_link`] and it measures them. The app's own exact integral answers only where
//! the kernel has no exact answer to give, so a reported number is never the app's when the kernel
//! gave one.
//!
//! Two shapes keep their own closed form, and for a reason the kernel states rather than hides:
//! a spline has no exact `Curve2` form yet, and the kernel declines a conic's area as integrated
//! rather than worked out. A full ellipse's πab and a spline's integral are exact where they are
//! used, and no kernel number is passed over to use them.

use cadcraft_geom::{Circle, Polyline};

/// The area a closed polyline encloses, in drawing units², positive when it runs counter-clockwise.
/// The shared kernel's Green's-theorem sum over the polyline's lines and arcs; the app's own exact
/// integral only when the kernel declines the loop (a sum that is not a finite number).
pub fn polyline_area(polyline: &Polyline) -> f64 {
    cadcraft_kernel_link::loop_area_from_polyline(polyline).unwrap_or_else(|| polyline.area())
}

/// The area a circle encloses, in drawing units²: the kernel's measure of its one full arc.
pub fn circle_area(circle: &Circle) -> f64 {
    cadcraft_kernel_link::circle_area(circle).unwrap_or(circle.radius * circle.radius * cadcraft_geom::PI)
}

/// The area a full ellipse encloses, in drawing units², from its half-axes: πab.
///
/// The kernel turns an ellipse into rational quadratic pieces and declines to report their area,
/// because it integrates a conic rather than working it out. The closed form is exact, so it is the
/// answer here; the kernel is not being worked around, it is being quoted correctly.
pub fn ellipse_area(major: f64, minor: f64) -> f64 {
    cadcraft_geom::PI * major * minor
}
