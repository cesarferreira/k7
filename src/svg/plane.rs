//! SVG transforms are affine. Project the window outline directly and give each
//! text row its own local basis instead of flattening CSS perspective to a skew.
use crate::render::Bounds;

pub(super) type Project<'a> = &'a dyn Fn(f32, f32) -> (f32, f32);

pub(super) fn outline(project: Project, b: Bounds, radius: f32) -> String {
    let point = |x, y| {
        let (x, y) = project(x, y);
        format!("{x:.2},{y:.2}")
    };
    let (x, y) = (b.x, b.y);
    let (u, v) = (x + b.w, y + b.h);
    let r = radius.min(b.w / 2.).min(b.h / 2.);
    if r <= 0. {
        return format!(
            "M{}L{} {} {}Z",
            point(x, y),
            point(u, y),
            point(u, v),
            point(x, v)
        );
    }
    format!(
        "M{}L{}Q{} {}L{}Q{} {}L{}Q{} {}L{}Q{} {}Z",
        point(x + r, y),
        point(u - r, y),
        point(u, y),
        point(u, y + r),
        point(u, v - r),
        point(u, v),
        point(u - r, v),
        point(x + r, v),
        point(x, v),
        point(x, v - r),
        point(x, y + r),
        point(x, y),
        point(x + r, y)
    )
}

/// Map a horizontal span at (x,y) to its projected endpoints. Estimate the
/// perpendicular scale and shear at the midpoint of the span.
pub(super) fn matrix(project: Project, x: f32, y: f32, width: f32) -> String {
    let (px, py) = project(x, y);
    let (qx, qy) = project(x + width, y);
    let mid = x + width / 2.;
    let (tx, ty) = project(mid, y - 0.5);
    let (bx, by) = project(mid, y + 0.5);
    let (a, b, c, d) = ((qx - px) / width, (qy - py) / width, bx - tx, by - ty);
    let (e, f) = (px - a * x - c * y, py - b * x - d * y);
    format!("matrix({a:.6} {b:.6} {c:.6} {d:.6} {e:.3} {f:.3})")
}
