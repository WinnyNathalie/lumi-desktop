use super::State;
#[derive(Default)]
pub struct Smart {
    rng: u32,
    next_face: u64,
    next_walk: u64,
    last: u64,
    pose: usize,
    until: u64,
    wave_after: u64,
    pub target: Option<i32>,
    peek_from: Option<i32>,
    peek_until: u64,
    peek_after: u64,
    look_at: Option<i32>,
    look_until: u64,
}
impl Smart {
    pub fn new(seed: u32) -> Self {
        Self {
            rng: seed,
            ..Self::default()
        }
    }
    pub fn looking(&mut self, now: u64, x: i32) -> bool {
        if let (Some(mark), Some(target)) = (self.look_at, self.target) {
            if (target - mark).signum() == (target - x).signum()
                && (target - x).abs() <= (target - mark).abs()
            {
                self.look_at = None;
                self.look_until = now + 950;
            }
        }
        self.target.is_some() && now < self.look_until
    }
    fn pick(&mut self, span: u32) -> u64 {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.rng as u64) * span as u64) >> 32
    }
    fn schedule(&mut self, t: u64) {
        self.next_face = t + 8000 + self.pick(10001);
        self.next_walk = t + 15000 + self.pick(10001);
        self.target = None;
        self.until = 0;
        self.peek_from = None;
        self.peek_until = 0;
        self.look_at = None;
        self.look_until = 0;
    }
    // Called on the existing UI timer. Drop stale deadlines instead of replaying missed actions.
    pub fn tick(
        &mut self,
        t: u64,
        enabled: bool,
        x: i32,
        span: (i32, i32),
        n: i32,
    ) -> Option<(usize, u64)> {
        if !enabled {
            self.next_face = 0;
            self.target = None;
            self.until = 0;
            self.peek_from = None;
            self.peek_until = 0;
            self.look_at = None;
            self.look_until = 0;
            return None;
        }
        if self.next_face == 0 || t.saturating_sub(self.last) > 3000 {
            self.schedule(t)
        }
        self.last = t;
        if self.peek_until > 0 {
            if t < self.peek_until {
                return Some((2, self.peek_until - t));
            }
            self.peek_until = 0;
            self.target = self
                .peek_from
                .take()
                .filter(|q| (span.0..=span.1).contains(q));
        }
        if let Some(q) = self.target {
            if (q - x).abs() < 3 || q < span.0 || q > span.1 {
                self.target = None;
                if self.peek_from.is_some() && (q - x).abs() < 3 && (span.0..=span.1).contains(&q) {
                    self.pose = 2;
                    self.peek_until = t + 1150;
                    return Some((2, 1150));
                }
                self.peek_from = None;
                self.next_face = self.next_face.max(t + 5000)
            }
            return None;
        }
        if t < self.until {
            return Some(if self.pose == 33 {
                super::frame(11, t + super::duration(11) - self.until)
            } else {
                (self.pose, self.until - t)
            });
        }
        if t >= self.next_walk {
            self.next_walk = t + 15000 + self.pick(10001);
            let d = (n * (500 + self.pick(301) as i32) / 100).min((span.1 - span.0) / 2);
            let sign = if self.pick(2) == 0 { 1 } else { -1 };
            self.target = [x + sign * d, x - sign * d]
                .into_iter()
                .find(|v| (span.0..=span.1).contains(v));
            if self.pick(3) == 0 {
                self.look_at = self.target.map(|q| x + (q - x) / 2);
            }
            if t >= self.peek_after
                && self
                    .target
                    .is_some_and(|q| (q - span.0).min(span.1 - q) < n / 2)
            {
                self.peek_from = Some(x);
                self.peek_after = t + 150000;
            }
            self.next_face = self.next_face.max(t + 6500);
        } else if t >= self.next_face {
            let roll = self.pick(10);
            let mut pose = if roll == 0 && t >= self.wave_after {
                33
            } else if roll < 5 {
                2
            } else {
                1
            };
            if pose == self.pose {
                pose = if pose == 1 { 2 } else { 1 }
            }
            self.pose = pose;
            let len = if pose == 33 {
                self.wave_after = t + 90000;
                super::duration(11)
            } else {
                600 + self.pick(451)
            };
            self.until = t + len;
            self.next_face = t + 8000 + self.pick(10001);
            self.next_walk = self.next_walk.max(self.until + 2500);
            return Some((
                pose,
                if pose == 33 {
                    super::frame(11, 0).1
                } else {
                    len
                },
            ));
        }
        None
    }
}
pub fn allowed(s: &State, t: u64, mode: i32, quiet: bool, pressed: bool) -> bool {
    mode == 0
        && !quiet
        && !pressed
        && s.idle < 60000
        && s.clip(t) == Some(0)
        && s.preview.is_none_or(|p| p.1 <= t)
        && s.action.is_none_or(|p| p.1 <= t)
}
pub fn clear_path(x: i32, to: i32, y: i32, n: i32, mouse: (i32, i32)) -> bool {
    let pad = n * 3 / 4;
    mouse.0 < x.min(to) - pad
        || mouse.0 > x.max(to) + n + pad
        || mouse.1 < y - pad
        || mouse.1 > y + n + pad
}
// Half-beat phrases. Hold the neutral pose between bursts. No audio input.
pub fn music(t: u64, beat: u64, quiet: bool) -> (usize, i32, u64) {
    if quiet {
        return (12, 0, 1000);
    }
    const PARTS: [(usize, i32, u64); 21] = [
        (12, 0, 1),
        (13, -1, 1),
        (14, -2, 1),
        (12, -1, 1),
        (12, 0, 1),
        (13, 1, 1),
        (14, 2, 1),
        (14, 1, 1),
        (12, 0, 4),
        (13, 0, 1),
        (12, 1, 1),
        (14, 2, 2),
        (12, 1, 1),
        (12, 0, 1),
        (13, -1, 1),
        (14, -2, 2),
        (12, -1, 1),
        (12, 0, 3),
        (13, 0, 1),
        (14, 0, 2),
        (12, 0, 4),
    ];
    let cycle: u64 = PARTS.iter().map(|p| p.2).sum();
    let mut phase = (2 * t) % (beat * cycle);
    for (f, lean, units) in PARTS {
        let len = units * beat;
        if phase < len {
            return (f, lean, (len - phase).div_ceil(2));
        }
        phase -= len;
    }
    unreachable!()
}
// Subpixel horizontal shift above the feet only. Interpolate premultiplied channels.
pub fn sway(mut pixels: Vec<u8>, n: usize, lean: i32) -> Vec<u8> {
    if lean == 0 {
        return pixels;
    }
    let base = n * 4 / 5;
    for y in 0..base {
        let shift = (base - y) * lean.unsigned_abs() as usize * 256 / 40;
        let row = &mut pixels[y * n * 4..(y + 1) * n * 4];
        for j in 0..n {
            let x = if lean > 0 { n - 1 - j } else { j };
            let src = if lean > 0 {
                x as isize * 256 - shift as isize
            } else {
                x as isize * 256 + shift as isize
            };
            let l = src.div_euclid(256);
            let mix = src.rem_euclid(256) as u32;
            for k in 0..4 {
                let at = |p: isize| {
                    if p >= 0 && (p as usize) < n {
                        row[p as usize * 4 + k] as u32
                    } else {
                        0
                    }
                };
                row[4 * x + k] = ((at(l) * (256 - mix) + at(l + 1) * mix + 128) / 256) as u8;
            }
        }
    }
    pixels
}

// Only react to a fresh transition into the pointer margin. No coordinates retained.
#[derive(Default)]
pub struct Attention {
    armed: bool,
    end: u64,
    cool: u64,
    last: u64,
}
impl Attention {
    pub fn tick(
        &mut self,
        now: u64,
        eligible: bool,
        near: bool,
        far: bool,
    ) -> Option<(usize, u64)> {
        if !eligible || now.saturating_sub(self.last) > 3000 {
            self.end = 0;
            self.armed = false
        }
        self.last = now;
        if !eligible {
            return None;
        }
        if far {
            self.armed = true
        }
        if near && self.armed {
            self.armed = false;
            if now >= self.cool {
                self.end = now + 1450;
                self.cool = now + 30000;
            }
        }
        if now >= self.end {
            return None;
        }
        let left = self.end - now;
        if left > 650 {
            Some((2, left - 650))
        } else {
            Some((1, left))
        }
    }
}

#[derive(Default)]
pub struct Companion {
    away: bool,
    click_index: usize,
    wave_after: u64,
    pub face: usize,
}
impl Companion {
    pub fn welcome(&mut self, idle: u32, enabled: bool) -> bool {
        let back = self.away && idle < 5000;
        self.away = idle >= 120000;
        back && enabled
    }
    pub fn click(&mut self, now: u64) -> (usize, u64) {
        self.click_index = (self.click_index + 1) % 5;
        if self.click_index == 3 && now >= self.wave_after {
            self.wave_after = now + 12000;
            return (11, now + super::duration(11));
        }
        self.face = if self.click_index == 2 || self.click_index == 4 {
            2
        } else {
            1
        };
        (0, now + 850)
    }
}
// Keep the laptop in view. Rest with eyes forward between groups of typing bursts.
pub fn focus(mut t: u64) -> (usize, u64) {
    let cycle = super::duration(5);
    let blocks = [(4, 1700), (6, 2100), (5, 1400)];
    t %= blocks.iter().map(|(n, p)| n * cycle + p).sum::<u64>();
    for (count, rest) in blocks {
        if t < count * cycle {
            return super::frame(5, t);
        }
        t -= count * cycle;
        if t < rest {
            return if t < 150 {
                (17, 150 - t)
            } else {
                (37, rest - t)
            };
        }
        t -= rest;
    }
    unreachable!()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn varied_deadlines() {
        let mut r = Smart::new(17);
        let mut faces = std::collections::BTreeSet::new();
        for t in 0..500 {
            r.schedule(t);
            assert!((8000..=18000).contains(&(r.next_face - t)));
            assert!((15000..=25000).contains(&(r.next_walk - t)));
            faces.insert(r.next_face - t);
        }
        assert!(faces.len() > 300);
    }
    #[test]
    fn priority() {
        let mut s = State::default();
        let ok = |s: &State| allowed(s, 10, 0, false, false);
        assert!(ok(&s));
        for mode in 1..4 {
            assert!(!allowed(&s, 10, mode, false, false))
        }
        assert!(!allowed(&s, 10, 0, true, false));
        assert!(!allowed(&s, 10, 0, false, true));
        s.focus = 11;
        assert!(!ok(&s));
        s.focus = 0;
        s.music = true;
        assert!(!ok(&s));
        s.music = false;
        s.preview = Some((0, 12));
        assert!(!ok(&s));
        s.preview = None;
        s.action = Some((0, 11));
        assert!(!ok(&s));
        s.action = None;
        s.drag = true;
        assert!(!ok(&s));
        s.drag = false;
        s.full = true;
        assert!(!ok(&s));
        s.full = false;
        s.hidden = true;
        assert!(!ok(&s));
        s.hidden = false;
        s.idle = 59999;
        assert!(ok(&s));
        s.idle += 1;
        assert!(!ok(&s));
        s.idle = 300000;
        assert!(!ok(&s));
    }
    #[test]
    fn no_catchup() {
        let mut r = Smart::new(33);
        let step = |r: &mut Smart, t, en| r.tick(t, en, 100, (0, 800), 64);
        step(&mut r, 0, true);
        r.next_face = 100;
        assert!(step(&mut r, 100, true).is_some());
        assert!(step(&mut r, 110, false).is_none());
        assert!(step(&mut r, 200, true).is_none());
        assert!(r.next_face >= 8200);
        r.next_walk = 300;
        step(&mut r, 300, true);
        assert!(r.target.is_some());
        step(&mut r, 301, false);
        assert!(r.target.is_none());
        step(&mut r, 400, true);
        assert!(step(&mut r, 90000, true).is_none());
        assert!(r.next_walk >= 105000);
        assert!(r.target.is_none());
    }
    #[test]
    fn pauses_once_mid_route_and_keeps_destination() {
        for (start, midpoint, end) in [(0, 200, 400), (400, 200, 0)] {
            let mut smart = Smart {
                target: Some(end),
                look_at: Some(midpoint),
                ..Smart::default()
            };
            assert!(!smart.looking(100, start));
            assert!(smart.looking(200, midpoint));
            assert!(smart.looking(1149, midpoint));
            assert!(!smart.looking(1150, midpoint));
            assert!(!smart.looking(1151, midpoint));
            assert_eq!(smart.target, Some(end));
        }
    }

    #[test]
    fn balanced_workday() {
        let mut r = Smart::new(32);
        let (mut x, mut walks, mut waves, mut last_wave, mut poses) = (-64, 0, 0, 0, 0);
        for t in (0..3600000).step_by(100) {
            let before = r.until;
            let pose = r.tick(t, true, x, (-1920, -64), 64);
            if pose.is_some() && before <= t && r.until > t {
                poses += 1;
                if r.pose == 33 {
                    assert!(waves == 0 || t - last_wave >= 90000);
                    waves += 1;
                    last_wave = t;
                }
            }
            if let Some(q) = r.target {
                assert!(pose.is_none());
                assert!((-1920..=-64).contains(&q));
                assert!((320..=512).contains(&(q - x).abs()));
                x = q;
                walks += 1
            }
        }
        assert!((145..=240).contains(&walks));
        assert!((120..450).contains(&poses));
        assert!((1..41).contains(&waves));
    }
    #[test]
    fn pointer_corridor() {
        assert!(!clear_path(-320, -260, 400, 64, (-230, 440)));
        assert!(!clear_path(-260, -320, 400, 64, (-285, 410)));
        assert!(clear_path(-320, -260, 400, 64, (0, 50)))
    }
    #[test]
    fn music_phrases() {
        for beat in [334, 625, 1000] {
            let mut t = 0;
            let mut phases = std::collections::BTreeSet::new();
            let mut rest = false;
            for _ in 0..21 {
                let (f, d, span) = music(t, beat, false);
                phases.insert((f, d));
                assert!((12..=14).contains(&f));
                assert!(span > 0);
                rest |= span >= beat * 2;
                t += span
            }
            assert!(rest && phases.contains(&(14, -2)) && phases.contains(&(14, 2)));
            assert_eq!(music(t, beat, false), music(0, beat, false));
            assert_eq!(music(t + beat, beat, true), (12, 0, 1000));
        }
    }
    #[test]
    fn feet_fixed() {
        for n in [48, 64, 96, 144] {
            let original = crate::scale(14, n, false);
            for d in [-2, -1, 1, 2] {
                let b = sway(original.clone(), n, d);
                assert_ne!(b, original);
                let feet = n * 4 / 5 * n * 4;
                assert!(b[feet..] == original[feet..]);
                assert!(b.chunks_exact(4).all(|p| p[..3].iter().all(|v| *v <= p[3])));
            }
        }
    }

    #[test]
    fn attention_is_edge_triggered() {
        let mut a = Attention::default();
        assert_eq!(a.tick(1, true, true, false), None);
        a.tick(20, true, false, true);
        assert_eq!(a.tick(100, true, true, false), Some((2, 800)));
        assert_eq!(a.tick(900, true, true, false), Some((1, 650)));
        assert_eq!(a.tick(1550, true, true, false), None);
        a.tick(1600, true, false, true);
        assert_eq!(a.tick(1700, true, true, false), None);
        for t in (2000..32000).step_by(500) {
            assert!(a.tick(t, true, true, false).is_none())
        }
        a.tick(32000, true, false, true);
        assert!(a.tick(32100, true, true, false).is_some());
        assert_eq!(a.tick(32120, false, true, false), None);
        assert_eq!(a.tick(32200, true, true, false), None);
    }

    #[test]
    fn greetings() {
        let mut c = Companion::default();
        assert!(!c.welcome(0, true));
        assert!(!c.welcome(120000, true));
        assert!(c.welcome(1, true));
        assert!(!c.welcome(2, true));
        c.welcome(200000, true);
        assert!(!c.welcome(0, false));
        assert!(!c.welcome(30, true));
        assert_eq!(c.click(1).0, 0);
        assert_eq!(c.face, 1);
        c.click(2);
        assert_eq!(c.face, 2);
        assert_eq!(c.click(3).0, 11);
        for t in 4..20 {
            assert_eq!(c.click(t).0, 0)
        }
    }
    #[test]
    fn laptop_pause() {
        let t = 4 * super::super::duration(5);
        assert_eq!(focus(t), (17, 150));
        assert_eq!(focus(t + 150), (37, 1550));
        assert_eq!(focus(t + 1700), focus(0));
    }
    #[test]
    fn peek_returns_or_cancels() {
        let mut r = Smart::new(8);
        r.schedule(0);
        r.target = Some(-1900);
        r.peek_from = Some(-1840);
        assert_eq!(r.tick(100, true, -1900, (-1920, -64), 64), Some((2, 1150)));
        r.tick(1250, true, -1900, (-1920, -64), 64);
        assert_eq!(r.target, Some(-1840));
        r.tick(1300, false, -1898, (-1920, -64), 64);
        assert_eq!(r.target, None);
        assert_eq!(r.peek_from, None);
    }
}
