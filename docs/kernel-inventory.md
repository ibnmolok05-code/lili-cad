# The kernel inventory: where lili-cad still works geometry out for itself

Read from the tree on `main` (after the v0.3.1 pin), with the two open kernel pull requests #7 and
#8 taken as they stand. Every line below was read in the source; the commands that produced the
counts are at the end, so the list can be re-run as the tree moves.

The aim is one number for one shape across the family. This file is the list of the places that
still make their own number, what the shared kernel answers today, and what it does not answer yet.

## The short version

- The app carries its own 2D geometry library: `crates/geom`, 7,035 lines (890 of them tests), 200
  public functions. Vectors and transforms, bounds, lines, arcs, circles, ellipses, polylines with
  bulges, tessellation, line/line, line/circle and circle/circle intersection, tangent circles for
  fillets, NURBS, least-squares spline fitting, and boundary outlining from picked edges.
- App code reaches that library from 723 places: engine 415, io 93, render 67, doc 63, ui-egui 54,
  constraints 20, fonts 11.
- The shared kernel is reached from one crate, `crates/kernel-link` (155 lines, plus 174 lines of
  tests). Until #7 no other crate used it: the bridge existed and nothing called it.
- So 100% on the kernel is not a matter of redirecting a few calls. It is three jobs:
  1. every **reported** number (area, length, volume, centroid) asked of the kernel where the kernel
     has an exact answer;
  2. the 2D operations the app needs (length, containment, closest point, intersection, offset,
     tessellation) exposed by the kernel, because most of them already exist in `lili-geom-core`
     and are not reachable through `lili-geom`;
  3. the app's own library kept only for what the kernel does not do: screen-space work, DXF glue,
     snapping and hit-test policy.

## What the kernel answers today

Read from `lili-geom` v0.3.1 (`crates/lili-geom/src/lib.rs`, `cad2d.rs`, `measure.rs`, `prism.rs`).

| The app's question | The kernel's function | What it promises |
| --- | --- | --- |
| area a closed loop of lines and arcs encloses | `loop_area(&Loop2)` | exact by Green's theorem; `None` for a Bézier or a conic, which it integrates rather than works out |
| volume a profile sweeps | `swept_volume(&Region2, height)` | exact; tested against the solid it extrudes |
| is this a region at all? | `region_from_loops`, `regions_from_loops` | closed, flat, nested, self-crossing: the kernel decides and orients the loops |
| union, subtract, intersect of planar regions | `planar_regions_boolean(a, b, op, tol)` | exact for lines, arcs and free-form; every boundary of the result is a boundary of an operand, cut at the crossing |
| a solid from a region | `extrude`, `revolve`, primitives, `boolean`, fillet and chamfer | |
| volume, area, centroid, box of a solid | `measure`, `measure_mass` | SMLib integration on the exact surfaces |
| how far apart two bodies are | `body_distance` | |
| STEP and IGES | `step_export`, `step_import`, `iges_import`, `iges_export_bodies` | |

That is a solid-modelling kernel. What a drafting app asks most of the time is 2D, and that is
where the list below comes from.

## Where the app computes it itself

### 1. The numbers a user reads

| What | Where | Today | Kernel? |
| --- | --- | --- | --- |
| area of a region | `cadcraft_doc::Region::area` | the kernel (#7) | yes |
| area of a hatch loop | `HatchLoop::area`, AREA's hatch branch | the kernel (#8) | yes |
| area of a closed LwPolyline | AREA, `props`, LIST facts, properties panel, quick properties | the app's integral | **yes: this change** |
| area of a circle | the same five surfaces | πr² | **yes: this change** |
| area of a full ellipse | AREA | πab | no: the kernel declines a conic by design, and πab is exact |
| area of a spline | AREA, LIST facts | shoelace over a tessellation | no: a spline has no `Curve2` form yet |
| perimeter and length | `Region::perimeter`, hatch perimeter, AREA, `props`, properties panel, quick properties, LENGTHEN, MEASUREGEOM | the app's integral over its own segments | **no: the kernel has `Seg2Geom::length` in core and exposes no length at all** |
| centroid and second moments | `RegionProps`, MASSPROP | the app's integral | no: `Loop2Geom::centroid` is in core, not exposed |
| bounds and extents | `cadcraft_doc::extents`, `Bounds2` | the app | no: `Aabb2` is in core, not exposed |
| a distance between two points or curves | DIST | the app | no: no 2D distance in the kernel's API |

### 2. The geometry the app computes in order to decide something

| Operation | Where | Kernel? |
| --- | --- | --- |
| line/line, line/circle, circle/circle intersection | `crates/geom/src/intersect.rs`; TRIM, EXTEND, FILLET, BREAK, snap to intersection | no: the 2D boolean intersects internally, there is no public curve-curve intersection |
| offsetting a line, an arc, a polyline | `Line::offset`, the OFFSET command | no: the kernel's offset module is 3D surfaces |
| the tangent circles a FILLET turns on | `crates/geom/src/fillet.rs` | no |
| tracing a boundary from picked edges | `crates/geom/src/region.rs` (1,189 lines) with `cmd/hatch.rs` (BOUNDARY, HATCH, REGION) | in part: the kernel booleans regions it is given, and it has no edge-network-to-loop tracing with a gap tolerance |
| tessellating a curve for display or for a chorded area | `arc_segments`, `tessellate`, `crates/render` | `Seg2Geom::polyline(tol)` is in core, not exposed |
| least-squares spline fitting | `crates/geom/src/spline_fit.rs` (1,569 lines) | `fair_*` is for surfaces; no 2D fit is exposed |
| snapping, picking, grip points | `engine/snap.rs` (2,299 lines), `select.rs` | no, and an app's own pick policy legitimately lives here |

## The gaps, in the order that unblocks the most

1. **Length.** `lili_geom` should expose the length of a loop and of one curve: `loop_length(&Loop2)`
   as the sum of `Seg2Geom::length` over its segments. The arithmetic is already in the kernel
   (`lili-geom-core/src/profile.rs:340`); only the public function is missing. This one function
   unblocks every perimeter and length the app reports, which is the largest single group left.
2. **Containment and closest point.** `Loop2Geom::contains` and `Seg2Geom::closest_param` are in
   core (`profile.rs:346`, `:728`). Exposed, they replace the app's point-in-polygon tests on a
   tessellation with the kernel's answer on the exact curve.
3. **Re-export the 2D core surface.** `lili-geom` re-exports nothing from `lili_geom_core::profile`:
   `Seg2Geom`, `Loop2Geom`, `Region2Geom`, `Similarity2` and `Aabb2` are all unreachable from
   outside. `BodyMeasure::bbox` is an `Aabb3` a caller cannot even name. One `pub use` line in
   `lili-geom/src/lib.rs` makes items 1 and 2 reachable and stops the app depending on the kernel's
   sub-crates directly.
4. **Curve-curve intersection in 2D.** Needed by TRIM, EXTEND, FILLET, BREAK and snap-to-intersection.
   The 2D boolean already cuts curves at their crossings inside the kernel; a public
   `intersections(&Curve2, &Curve2, tol)` would put the app's `intersect.rs` out of work.
5. **2D offset.** OFFSET has no kernel counterpart. `offset` and `surface_offset` are surfaces.
6. **Spline to `Curve2`.** The family deferred NURBS bridging, and `kernel-link` refuses a spline
   rather than sampling it. Until it lands, every spline entity (area, length, offset, trim) stays
   on the app's own arithmetic, and that is the one refusal the app should keep.
7. **Tessellation.** `Seg2Geom::polyline(tol)` would let the app draw the kernel's curve rather than
   its own approximation of it, and would end the two tolerances (the app's `arc_segments` and the
   kernel's chord error) that can disagree.

## What is closed, and by what

- Region area: #7, `cadcraft_kernel_link::area_from_drawing` over `lili_geom::loop_area`.
- Hatch loop area: #8, the same function through `HatchLoop::area`.
- Closed LwPolyline and circle area, on every surface that shows them: this change, through
  `cadcraft_doc::measure`. The test is `crates/doc/tests/it/kernel_measure.rs`, which asks the
  kernel and the app for the same shape and prints both numbers.

## Re-running the counts

```sh
# the app's own geometry library
wc -l crates/geom/src/*.rs | tail -1
grep -rn 'pub fn' crates/geom/src/*.rs | grep -v tests | wc -l

# how far app code reaches into it
for c in engine io render doc ui-egui constraints fonts; do
  printf '%s %s\n' "$c" "$(grep -rn 'cadcraft_geom::' crates/$c/src | wc -l)"
done

# what reaches the kernel
grep -rln 'lili_geom' --include=*.rs crates apps

# the reported-number sites
grep -rn '\.area()' --include=*.rs crates/*/src | grep -v tests
grep -rn '\.len()' --include=*.rs crates/{doc,engine,ui-egui}/src | grep -i 'poly\|hatch\|region'
```
