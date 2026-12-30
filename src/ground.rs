// Keep the rendered feet on a single monitor's work-area floor.
pub fn y(bottom: i32, height: i32, dragging: bool, mouse_y: i32) -> i32 {
    if dragging {
        mouse_y
    } else {
        bottom - height
    }
}
// Prefer a full stride in the opposite direction over clipping to a nearby edge.
pub fn destination(x: i32, lo: i32, hi: i32, distance: i32, right: bool) -> i32 {
    let f = if right { distance } else { -distance };
    for end in [x + f, x - f] {
        if (lo..=hi).contains(&end) {
            return end;
        }
    }
    if x - lo > hi - x {
        lo
    } else {
        hi
    }
}
pub fn margin(mut data: Vec<u8>, n: usize) -> Vec<u8> {
    // Fixed padding from the shared 320x320 sprite canvas. Preserve jump offsets.
    let offset = (n * 10 / 320) * n * 4;
    let limit = data.len() - offset;
    data.copy_within(..limit, offset);
    data[..offset].fill(0);
    data
}
#[derive(Default)]
pub struct Landing {
    moving: bool,
    until: u64,
}
impl Landing {
    pub fn stand(&mut self, walking: bool, idle: bool, now: u64) -> u64 {
        if !idle || walking {
            self.until = 0
        } else if self.moving {
            self.until = now + 420
        }
        self.moving = walking;
        self.until.saturating_sub(now)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_always_lands() {
        for bottom in [-120, 760, 1080] {
            for n in [48, 64, 96, 144] {
                let start = bottom - 350;
                assert_eq!(y(bottom, n, true, start), start);
                assert_eq!(y(bottom, n, false, start) + n, bottom);
            }
        }
    }
    #[test]
    fn route_reverses_instead_of_short_shuffle() {
        for x in -1920..=-64 {
            for dir in [true, false] {
                let q = destination(x, -1920, -64, 600, dir);
                assert_eq!((x - q).abs(), 600);
                assert!((-1920..=-64).contains(&q));
            }
        }
        assert_eq!(destination(10, 0, 260, 800, false), 260);
    }
    #[test]
    fn pause_once_then_sit() {
        let mut l = Landing::default();
        assert_eq!(l.stand(true, false, 100), 0);
        assert_eq!(l.stand(false, true, 140), 420);
        assert_eq!(l.stand(false, true, 540), 20);
        assert_eq!(l.stand(false, true, 560), 0);
        l.stand(true, false, 700);
        assert_eq!(l.stand(false, false, 710), 0);
    }
    #[test]
    fn feet_visible() {
        for n in [48, 64, 96, 144] {
            for f in [0, 1, 2, 3, 4, 5, 12, 15] {
                let b = margin(crate::scale(f, n, false), n);
                assert!(b[(n - 2) * n * 4..].chunks_exact(4).any(|p| p[3] > 100));
            }
        }
    }
}
