#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]
mod events;
mod ground;
mod rhythm;

include!(concat!(env!("OUT_DIR"), "/clips.rs"));
static PIX: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/pixels"));
#[derive(Default)]
struct State {
    wake_until: u64,
    hidden: bool,
    full: bool,
    drag: bool,
    focus: u64,
    action: Option<(usize, u64)>,
    music: bool,
    idle: u32,
    walking: bool,
    preview: Option<(usize, u64)>,
}
impl State {
    fn preview_clip(&mut self, i: usize, now: u64) {
        self.wake_until = 0;
        let until = if i == 3 {
            self.action = None;
            u64::MAX
        } else {
            now + duration(i).min(6000)
        };
        self.preview = Some((i, until));
    }
    fn touch(&mut self, now: u64) {
        if self.preview == Some((3, u64::MAX)) {
            self.preview = None;
            self.idle = 0;
            self.wake_until = now + 1550;
            self.action = Some((0, self.wake_until));
        }
    }
    fn awakening(&self, now: u64) -> Option<(usize, u64)> {
        if self.action != Some((0, self.wake_until)) {
            return None;
        }
        match self.wake_until.saturating_sub(now) {
            0 => None,
            t @ 1..=550 => Some((1, t)),
            t @ 551..=1250 => Some((2, t - 550)),
            t => Some((0, t - 1250)),
        }
    }

    fn clip(&self, now: u64) -> Option<usize> {
        if self.hidden || self.full {
            return None;
        }
        Some(if self.drag {
            10
        } else if let Some((i, _)) = self.preview.filter(|p| p.1 > now) {
            i
        } else if self.focus > now {
            5
        } else if let Some((i, _)) = self.action.filter(|p| p.1 > now) {
            i
        } else if self.music {
            4
        } else if self.idle >= 300000 {
            3
        } else if self.walking {
            1
        } else {
            0
        })
    }
    fn finish(&mut self, now: u64) -> bool {
        if self.focus != 0 && self.focus <= now {
            self.focus = 0;
            true
        } else {
            false
        }
    }
}
fn duration(i: usize) -> u64 {
    CLIPS[i].iter().map(|p| p.1).sum()
}
fn frame(i: usize, t: u64) -> (usize, u64) {
    let mut t = t % duration(i);
    for &(f, d) in CLIPS[i] {
        if t < d {
            return (f, d - t);
        }
        t -= d;
    }
    unreachable!()
}
fn bound(p: i32, min: i32, max: i32, size: i32) -> i32 {
    p.clamp(min, (max - size).max(min))
}
fn settings(s: &str) -> Option<[i32; 8]> {
    let a: [i32; 8] = s
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<Vec<_>, _>>()
        .ok()?
        .try_into()
        .ok()?;
    (a[0] == 4
        && [48, 64, 96].contains(&a[1])
        && (0..4).contains(&a[2])
        && (0..3).contains(&a[3])
        && [0, 30, 60, 90].contains(&a[4])
        && (0..=1).contains(&a[5])
        && a[6].unsigned_abs() < 100000
        && a[7].unsigned_abs() < 100000)
        .then_some(a)
}
fn scale(f: usize, n: usize, left: bool) -> Vec<u8> {
    let mut b = vec![0; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let mut sum = [0u32; 4];
            for j in 0..3 {
                for i in 0..3 {
                    let col = if left { n - 1 - x } else { x };
                    let sx = (6 * col + 2 * i + 1) * 160 / (6 * n);
                    let sy = (6 * y + 2 * j + 1) * 160 / (6 * n);
                    let p = f * 102400 + (sy * 160 + sx) * 4;
                    for k in 0..4 {
                        sum[k] += PIX[p + k] as u32
                    }
                }
            }
            for k in 0..4 {
                b[(y * n + x) * 4 + k] = ((sum[k] + 4) / 9) as u8
            }
        }
    }
    b
}

fn may_roam(idle: u32) -> bool {
    (60000..300000).contains(&idle)
}
fn playing(mode: i32, until: u64, now: u64) -> bool {
    mode == 1 || (mode == 0 && until > now)
}
fn tap(t: &mut Vec<u64>, at: u64) -> u64 {
    if t.last().is_some_and(|x| at - *x > 2000) {
        t.clear()
    }
    t.push(at);
    if t.len() > 6 {
        t.remove(0);
    }
    if t.len() < 3 {
        return 625;
    }
    let mut a = t.windows(2).map(|p| p[1] - p[0]).collect::<Vec<_>>();
    a.sort_unstable();
    ((a[a.len() / 2] + a[(a.len() - 1) / 2]) / 2).clamp(334, 1000)
}
#[cfg(windows)]
mod win;
fn main() {
    #[cfg(windows)]
    win::start();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn priority() {
        let mut s = State {
            music: true,
            drag: true,
            focus: 400,
            hidden: true,
            ..Default::default()
        };
        assert_eq!(s.clip(0), None);
        s.hidden = false;
        assert_eq!(s.clip(0), Some(10));
        s.drag = false;
        assert_eq!(s.clip(0), Some(5));
        assert!(s.finish(90000));
        assert!(!s.finish(90001));
        assert_eq!(s.clip(90002), Some(4));
    }
    #[test]
    fn idle() {
        let mut s = State {
            idle: 299999,
            action: Some((8, 30)),
            ..Default::default()
        };
        assert_eq!(s.clip(29), Some(8));
        assert_eq!(s.clip(30), Some(0));
        s.idle += 1;
        assert_eq!(s.clip(30), Some(3));
        assert!(!s.finish(60000))
    }
    #[test]
    fn monitors() {
        assert_eq!(bound(-5, -1920, 0, 96), -96);
        assert_eq!(bound(-950, 0, 1920, 64), 0)
    }
    #[test]
    fn config() {
        assert!(settings("4 64 1 1 0 0 -120 120").is_some());
        assert!(settings("4 0 4").is_none());
    }
    #[test]
    fn animation() {
        for (i, _) in CLIPS.iter().enumerate() {
            assert_eq!(frame(i, 0), frame(i, duration(i)));
            for &(f, d) in CLIPS[i] {
                assert!(d > 0 && (f + 1) * 102400 <= PIX.len())
            }
        }
        assert_eq!(duration(7), 5000);
        assert_eq!(duration(4), 1250)
    }

    #[test]
    fn mirrored() {
        for n in [48, 64, 96, 144] {
            let a = scale(3, n, false);
            let b = scale(3, n, true);
            for (y, row) in a.chunks_exact(n * 4).enumerate() {
                for (x, p) in row.chunks_exact(4).enumerate() {
                    let k = (y * n + n - 1 - x) * 4;
                    assert_eq!(&b[k..k + 4], p);
                    assert!(p[..3].iter().all(|v| *v <= p[3]))
                }
            }
        }
    }
    #[test]
    fn tempo() {
        let mut taps = vec![];
        for i in 0..5 {
            tap(&mut taps, i * 500);
        }
        assert_eq!(tap(&mut taps, 2500), 500);
        assert_eq!(tap(&mut taps, 8000), 625);
        assert!(!playing(0, 1000, 1000));
        assert!(playing(1, 0, 5000));
        assert!(!playing(2, 5001, 5000));
    }
    #[test]
    fn interrupt() {
        let mut s = State {
            preview: Some((6, 500)),
            focus: 2000,
            ..Default::default()
        };
        assert_eq!(s.clip(0), Some(6));
        s.drag = true;
        assert_eq!(s.clip(1), Some(10));
        s.full = true;
        assert_eq!(s.clip(1), None);
        s.full = false;
        s.drag = false;
        assert_eq!(s.clip(500), Some(5));
        s.focus = 0;
        assert!(!s.finish(3000));
    }

    #[test]
    fn roam() {
        assert!(!may_roam(59999));
        assert!(may_roam(60000));
        assert!(!may_roam(300000))
    }
    #[test]
    fn every_frame() {
        for (i, seq) in CLIPS.iter().enumerate() {
            let mut t = 0;
            for &(f, d) in *seq {
                assert_eq!(frame(i, t), (f, d));
                assert_eq!(frame(i, t + d - 1), (f, 1));
                t += d
            }
            assert_eq!(frame(i, t * 1000), seq[0])
        }
    }
}

#[test]
fn manual_sleep_waits_for_touch() {
    let mut s = State::default();
    s.preview_clip(3, 100);
    s.music = true;
    s.focus = 500000;
    s.walking = true;
    for t in [101, 6500, 300001, 86_400_000] {
        assert_eq!(s.clip(t), Some(3));
    }
    s.full = true;
    assert_eq!(s.clip(500), None);
    s.full = false;
    assert_eq!(s.clip(600), Some(3));
    s.touch(601);
    assert_eq!(s.clip(601), Some(5));
    s.preview_clip(1, 602);
    assert_eq!(s.clip(7000), Some(5));
}
#[test]
fn automatic_nap_still_ends_on_activity() {
    let mut s = State {
        idle: 300001,
        ..Default::default()
    };
    assert_eq!(s.clip(0), Some(3));
    s.idle = 0;
    assert_eq!(s.clip(1), Some(0));
}
#[test]
fn wake_sequence_ends_once() {
    let mut s = State::default();
    s.preview_clip(3, 1);
    s.touch(100);
    assert_eq!(s.awakening(100), Some((0, 300)));
    assert_eq!(s.awakening(400), Some((2, 700)));
    assert_eq!(s.awakening(1100), Some((1, 550)));
    assert_eq!(s.awakening(1650), None);
    s.touch(2000);
    assert_eq!(s.awakening(2000), None);
}
