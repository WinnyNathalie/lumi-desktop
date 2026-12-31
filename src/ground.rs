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
            self.until = now + 1300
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
        assert_eq!(l.stand(false, true, 140), 1300);
        assert_eq!(l.stand(false, true, 1420), 20);
        assert_eq!(l.stand(false, true, 1440), 0);
        l.stand(true, false, 1700);
        assert_eq!(l.stand(false, false, 1710), 0);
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

#[derive(Default)]
pub struct Fall {
    start: u64,
    from: i32,
    land: i32,
    duration: u64,
    hop: i32,
}
impl Fall {
    pub fn release(&mut self, now: u64, from: i32, floor: i32, n: i32, dpi: i32) {
        let height = (floor - from).max(0);
        self.duration = if height < 4 {
            0
        } else {
            ((height as f64 * 96.0 / dpi.max(1) as f64 / 2100.).sqrt() * 1000.)
                .round()
                .clamp(90., 1100.) as u64
        };
        self.start = now;
        self.from = from;
        self.land = floor;
        self.hop = if height < n / 2 {
            0
        } else {
            (height / 18).min(n / 5)
        };
    }
    pub fn tick(&mut self, now: u64, floor: i32, cancel: bool) -> Option<(i32, usize, bool)> {
        if cancel || floor != self.land {
            self.duration = 0
        }
        if self.duration == 0 {
            return None;
        }
        let t = now.saturating_sub(self.start);
        if t < self.duration {
            let u = t as f64 / self.duration as f64;
            let y = self.from + ((floor - self.from) as f64 * u * u).round() as i32;
            let f = if self.duration < 230 {
                30
            } else {
                [30, 31, 30, 32][(t / 115 % 4) as usize]
            };
            return Some((y, f, false));
        }
        let elapsed = t - self.duration;
        if elapsed < 75 {
            return Some((floor, 1, true));
        }
        if self.hop > 0 && elapsed < 295 {
            let z = (elapsed - 75) as f64 / 220.;
            return Some((
                floor - (4. * z * (1. - z) * self.hop as f64).round() as i32,
                0,
                false,
            ));
        }
        if elapsed < if self.hop > 0 { 445 } else { 205 } {
            return Some((floor, 1, false));
        }
        self.duration = 0;
        None
    }
}
pub fn compress(mut b: Vec<u8>, n: usize) -> Vec<u8> {
    let margin = n / 12;
    for y in (margin..n).rev() {
        let src = (y - margin) * (n - 1) / (n - margin - 1);
        b.copy_within(src * n * 4..(src + 1) * n * 4, y * n * 4);
    }
    b[..margin * n * 4].fill(0);
    b
}
#[cfg(test)]
mod fall_tests {
    use super::*;
    #[test]
    fn drop_bounce_and_rest() {
        let mut a = Fall::default();
        a.release(200, -400, 650, 64, 96);
        let d = a.duration;
        assert_eq!(a.tick(200, 650, false).unwrap().0, -400);
        assert!((a.tick(200 + d / 2, 650, false).unwrap().0 + 138).abs() < 3);
        assert_eq!(a.tick(200 + d, 650, false), Some((650, 1, true)));
        assert_eq!(a.tick(385 + d, 650, false).unwrap().0, 638);
        assert!(a.tick(700 + d, 650, false).is_none());
    }
    #[test]
    fn reduce_or_redrag() {
        for (floor, cancel) in [(690, false), (650, true)] {
            let mut a = Fall::default();
            a.release(100, 0, 650, 64, 96);
            assert!(a.tick(150, floor, cancel).is_none());
            assert!(a.tick(160, 650, false).is_none())
        }
    }
    #[test]
    fn small_drop_stays_grounded() {
        let mut a = Fall::default();
        a.release(10, 640, 650, 64, 96);
        let d = a.duration;
        assert_eq!(a.tick(110 + d, 650, false).unwrap().0, 650);
        let b = vec![240; 64 * 64 * 4];
        let c = compress(b, 64);
        assert_eq!(c[0], 0);
        assert_eq!(c.last(), Some(&240));
    }
}
