# The link to the shared kernel (lili-geom)

`crates/kernel-link` is the only place in LiliCad that knows both sides: a drawing's curves and the
shared Lili kernel. It turns drawn lines, arcs, circles, ellipses and polylines into the kernel's
`Curve2` and hands the closed loops to `lili_geom::regions_from_loops`, which extrudes and revolves
them. No geometry is computed here and no tolerance is chosen here; the kernel decides what a region
is and what it refuses.

A spline has no exact `Curve2` form yet, so the link refuses it with `LinkError::SplineNotBridged`
instead of sampling it. The kernel family decided to defer NURBS bridging until a real consumer needs
it, and to do it then with a declared error ceiling. Until then an approximation would break the
exactness every number in the bridge rests on.

## The pinned revision

`Cargo.toml`, `[workspace.dependencies]`:

```toml
lili-geom = { git = "https://github.com/ibnmolok05-code/lili-geom", rev = "fde1459ab7703a85c67d237f392a9407dcc66a75" }
```

The revision is pinned, never a branch, so the kernel cannot move under a build. Lili3D, LiliBIM and
LiliBuilding pin the same revision, and LiliBuilding carries a vendored copy of it. `sketcore-record`
is pinned the same way at the revision lili-geom itself pins.

## Switching to a vendored copy or a submodule

One line. In `Cargo.toml`, `[workspace.dependencies]`, replace the `git = ...` entry above with:

```toml
lili-geom = { path = "vendor/lili-geom/crates/lili-geom" }
```

The directory `vendor/lili-geom` is either copied in (then it is a vendored copy) or a git submodule
at `vendor/lili-geom`; the line is the same either way. Nothing else in the workspace changes,
because every crate here takes the kernel through `[workspace.dependencies]`:

```toml
lili-geom = { workspace = true }
```

Do the switch when the kernel goes private. A public repository cannot fetch a private one without a
token, and a token in a public repository is a leak.

## Running the tests

```sh
cargo test -p cadcraft-kernel-link --test profile_link -- --nocapture
```

Nine tests, every one with its analytic volume and face count: a drawn rectangle extruded, a drawn
plate with a drawn hole, a drawn circle as a cylinder, a drawn ellipse, an arc drawn the other way
round (its direction kept), a drawn half disc revolved into a sphere, a drawn polyline loop, a
spline refused, and an open loop refused by the kernel with the refusal travelling back out. The
same shapes are checked from hand-built `Curve2` values in lili-geom's own
`crates/lili-geom/tests/profile_bridge.rs`, so a disagreement here is this link's fault, not the
kernel's.

`.github/workflows/kernel-link.yml` runs them on every push and pull request.
