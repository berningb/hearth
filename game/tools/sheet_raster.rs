//! CPU depth rasterizer used by the Library reference sheet generator.

/// Rasterize flat-shaded triangles in screen space. Greater Z is closer.
///
/// # Safety
/// `pixels` must point to `w * h * 3` writable RGB bytes and `triangles` must
/// point to `n * 12` readable, aligned floats. The buffers must not overlap.
/// Each triangle is three XYZ vertices followed by one RGB color in 0..255.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn render(
    pixels: *mut u8,
    w: usize,
    h: usize,
    triangles: *const f32,
    n: usize,
) {
    if w == 0 || h == 0 || n == 0 || pixels.is_null() || triangles.is_null() {
        return;
    }
    let Some(pixel_bytes) = w.checked_mul(h).and_then(|count| count.checked_mul(3)) else {
        return;
    };
    let Some(triangle_floats) = n.checked_mul(12) else {
        return;
    };
    if pixel_bytes > isize::MAX as usize || triangle_floats > isize::MAX as usize / 4 {
        return;
    }
    let pixels = unsafe { std::slice::from_raw_parts_mut(pixels, pixel_bytes) };
    let triangles = unsafe { std::slice::from_raw_parts(triangles, triangle_floats) };
    let mut depth = vec![f32::NEG_INFINITY; w * h];
    for t in triangles.chunks_exact(12) {
        let [x0, y0, z0, x1, y1, z1, x2, y2, z2, r, g, b] = t else {
            unreachable!();
        };
        let left = (x0.min(*x1).min(*x2).floor() as usize).min(w);
        let right = (x0.max(*x1).max(*x2).ceil() as usize).min(w);
        let top = (y0.min(*y1).min(*y2).floor() as usize).min(h);
        let bottom = (y0.max(*y1).max(*y2).ceil() as usize).min(h);
        if left >= right || top >= bottom {
            continue;
        }
        let (ax, ay, az) = (x1 - x0, y1 - y0, z1 - z0);
        let (bx, by, bz) = (x2 - x0, y2 - y0, z2 - z0);
        let determinant = ax * by - ay * bx;
        if !determinant.is_finite() || determinant.abs() < 1e-8 {
            continue;
        }
        let reciprocal = determinant.recip();
        let color = [*r as u8, *g as u8, *b as u8];
        for y in top..bottom {
            let dy = y as f32 + 0.5 - y0;
            let (offset_u, offset_v) = (-dy * bx, dy * ax);
            for x in left..right {
                let dx = x as f32 + 0.5 - x0;
                let u = (dx * by + offset_u) * reciprocal;
                let v = (offset_v - dx * ay) * reciprocal;
                if u < -1e-7 || v < -1e-7 || u + v > 1.000_000_1 {
                    continue;
                }
                let z = z0 + az * u + bz * v;
                let index = y * w + x;
                if z > depth[index] {
                    depth[index] = z;
                    pixels[index * 3..index * 3 + 3].copy_from_slice(&color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_both_windings_and_resolves_depth_per_pixel() {
        let triangles: [[f32; 12]; 3] = [
            [-2., -2., 0., 4., -2., 0., -2., 4., 0., 10., 20., 30.],
            [-2., 4., 12., 4., -2., -10., -2., -2., -4., 40., 50., 60.],
            [0., 0., 4., 3., 3., 4., 4., 4., 4., 70., 80., 90.],
        ];
        let mut pixels = [255; 3 * 3 * 3];
        unsafe {
            render(
                pixels.as_mut_ptr(),
                3,
                3,
                triangles.as_ptr().cast(),
                triangles.len(),
            );
        }
        assert_eq!(&pixels[..3], &[40, 50, 60]);
        assert_eq!(&pixels[3..6], &[10, 20, 30]);
        assert_eq!(&pixels[9..12], &[40, 50, 60]);
        assert_eq!(&pixels[24..], &[255, 255, 255]);
    }
}


