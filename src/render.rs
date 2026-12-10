//! Software rasterizer for the crosshair. The settings preview and the real overlay use the
//! exact same pixels, so what you see in the app is what you get in game.
//! 4x4 supersampling: axis-aligned parts on whole pixels stay perfectly crisp,
//! circles and diagonal arms get smooth edges.

use crate::config::{ArmStyle, Crosshair};

pub struct Image {
    pub size: usize,
    /// straight (non-premultiplied) RGBA, row-major
    pub rgba: Vec<u8>,
    /// pixel index of the crosshair center (the screen-center pixel lands here)
    pub center: i32,
}

#[derive(Clone, Copy)]
enum Shape {
    /// x0, y0, x1, y1 in pixel units relative to the center pixel's top-left corner
    Rect(f32, f32, f32, f32),
    /// rect tested in a frame rotated 45 degrees around (cx, cy)
    RotRect(f32, f32, f32, f32, f32, f32),
    /// center x, y, inner radius, outer radius
    Ring(f32, f32, f32, f32),
}

impl Shape {
    fn grow(self, o: f32) -> Shape {
        match self {
            Shape::Rect(a, b, c, d) => Shape::Rect(a - o, b - o, c + o, d + o),
            Shape::RotRect(a, b, c, d, cx, cy) => Shape::RotRect(a - o, b - o, c + o, d + o, cx, cy),
            Shape::Ring(x, y, r0, r1) => Shape::Ring(x, y, (r0 - o).max(-1.0), r1 + o),
        }
    }

    fn hit(&self, x: f32, y: f32) -> bool {
        match *self {
            Shape::Rect(x0, y0, x1, y1) => x >= x0 && x < x1 && y >= y0 && y < y1,
            Shape::RotRect(x0, y0, x1, y1, cx, cy) => {
                let (dx, dy) = (x - cx, y - cy);
                let s = std::f32::consts::FRAC_1_SQRT_2;
                let rx = cx + (dx + dy) * s;
                let ry = cy + (dy - dx) * s;
                rx >= x0 && rx < x1 && ry >= y0 && ry < y1
            }
            Shape::Ring(cx, cy, r0, r1) => {
                let d2 = (x - cx).powi(2) + (y - cy).powi(2);
                d2 <= r1 * r1 && (r0 <= 0.0 || d2 >= r0 * r0)
            }
        }
    }
}

struct Layer {
    shapes: Vec<Shape>,
    color: [u8; 4],
}

pub fn render(c: &Crosshair) -> Image {
    let t = c.thickness as f32;
    // Screen center = the pixel corner at (width/2, height/2), which is coordinate 0 here.
    // Even thickness: the line is split evenly around that point -> mathematically exact center.
    // Odd thickness: an odd line can't be split on a pixel grid, so it covers the pixel
    // right/below the point (same as most games do), the minimum possible error of 0.5 px.
    let lo = -((c.thickness / 2) as f32);
    let hi = lo + t;
    let mid = (lo + hi) / 2.0;
    let gap = c.gap as f32;
    let len = c.length as f32;

    let mut layers: Vec<Layer> = Vec::new();

    if c.circle {
        let r = c.circle_radius as f32;
        let ct = c.circle_thickness as f32 / 2.0;
        layers.push(Layer { shapes: vec![Shape::Ring(mid, mid, r - ct, r + ct)], color: c.circle_color });
    }

    if c.arms != ArmStyle::Off && len > 0.0 {
        let mut s = Vec::new();
        let e = c.arm_enabled;
        // top, right, bottom, left
        if e[0] { s.push((lo, lo - gap - len, hi, lo - gap)); }
        if e[1] { s.push((hi + gap, lo, hi + gap + len, hi)); }
        if e[2] { s.push((lo, hi + gap, hi, hi + gap + len)); }
        if e[3] { s.push((lo - gap - len, lo, lo - gap, hi)); }
        if c.gap <= 0 && e.iter().any(|v| *v) {
            s.push((lo, lo, hi, hi));
        }
        let shapes = s
            .into_iter()
            .map(|(a, b, cc, d)| match c.arms {
                ArmStyle::Diagonal => Shape::RotRect(a, b, cc, d, mid, mid),
                _ => Shape::Rect(a, b, cc, d),
            })
            .collect();
        layers.push(Layer { shapes, color: c.color });
    }

    if c.dot {
        let ds = c.dot_size as f32;
        let shape = if c.dot_round {
            Shape::Ring(mid, mid, -1.0, ds / 2.0)
        } else {
            let d0 = (mid - ds / 2.0).round();
            Shape::Rect(d0, d0, d0 + ds, d0 + ds)
        };
        layers.push(Layer { shapes: vec![shape], color: c.dot_color });
    }

    // canvas size: big enough for every part plus outline, odd so there is a true center
    let o = if c.outline { c.outline_thickness as f32 } else { 0.0 };
    let mut ext = 2.0f32;
    if c.arms != ArmStyle::Off {
        ext = ext.max((gap.max(0.0) + len + t) * if c.arms == ArmStyle::Diagonal { 1.5 } else { 1.0 });
    }
    if c.circle {
        ext = ext.max(c.circle_radius as f32 + c.circle_thickness as f32);
    }
    if c.dot {
        ext = ext.max(c.dot_size as f32);
    }
    let half = (ext + o + 3.0).ceil() as i32;
    let size = (half * 2 + 1) as usize;
    let center = half;

    let mut rgba = vec![0u8; size * size * 4];
    const N: usize = 4;
    let inv = 1.0 / (N * N) as f32;

    let mut passes: Vec<(f32, [u8; 4])> = Vec::with_capacity(layers.len() * 2);
    for py in 0..size {
        for px in 0..size {
            // straight color accumulated with "over" compositing in premultiplied float
            let (mut r, mut g, mut b, mut a) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            let mut any = false;
            // outline of every layer first, then layers on top (in order)
            passes.clear();
            for pass in 0..2 {
                for layer in &layers {
                    if pass == 0 && o == 0.0 {
                        continue;
                    }
                    let mut hits = 0;
                    for sy in 0..N {
                        for sx in 0..N {
                            let x = (px as i32 - center) as f32 + (sx as f32 + 0.5) / N as f32;
                            let y = (py as i32 - center) as f32 + (sy as f32 + 0.5) / N as f32;
                            if layer.shapes.iter().any(|s| if pass == 0 { s.grow(o).hit(x, y) } else { s.hit(x, y) }) {
                                hits += 1;
                            }
                        }
                    }
                    if hits > 0 {
                        any = true;
                        let col = if pass == 0 {
                            // outline follows the opacity of the part it surrounds
                            let mut oc = c.outline_color;
                            oc[3] = ((oc[3] as u32 * layer.color[3] as u32) / 255) as u8;
                            oc
                        } else {
                            layer.color
                        };
                        passes.push((hits as f32 * inv, col));
                    }
                }
            }
            if !any {
                continue;
            }
            for &(cov, col) in &passes {
                let sa = cov * col[3] as f32 / 255.0;
                r = col[0] as f32 * sa + r * (1.0 - sa);
                g = col[1] as f32 * sa + g * (1.0 - sa);
                b = col[2] as f32 * sa + b * (1.0 - sa);
                a = sa + a * (1.0 - sa);
            }
            let i = (py * size + px) * 4;
            if a > 0.0 {
                rgba[i] = (r / a).round().clamp(0.0, 255.0) as u8;
                rgba[i + 1] = (g / a).round().clamp(0.0, 255.0) as u8;
                rgba[i + 2] = (b / a).round().clamp(0.0, 255.0) as u8;
                rgba[i + 3] = (a * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }

    Image { size, rgba, center }
}
