// Keep the shell callback distinct from the private, one-way menu request.
// A native popup dispatches messages itself until TrackPopupMenu returns.
pub const TRAY: u32 = 0x8001;
pub const OPEN_MENU: u32 = 0x8005;
pub fn menu_event(message: u32, notification: u32) -> bool {
    message == TRAY && matches!(notification, 0x0202 | 0x0205)
}
pub fn move_needed(last: Option<(i32, i32)>, x: i32, y: i32) -> bool {
    last != Some((x, y))
}
pub fn accept_motion(pressed: bool, now: u64, last: u64) -> bool {
    pressed && now.saturating_sub(last) >= 10
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn popup_cannot_requeue_its_own_request() {
        for event in [0x0202, 0x0205] {
            assert!(menu_event(TRAY, event));
            assert!(!menu_event(OPEN_MENU, event));
        }
        assert!(!menu_event(TRAY, 0x0200));
    }
    #[test]
    fn stationary_window_never_repositions() {
        for _ in 0..10000 {
            assert!(!move_needed(Some((-20, 500)), -20, 500))
        }
        assert!(move_needed(Some((-20, 500)), -19, 500));
    }
    #[test]
    fn hover_does_not_run_the_update_loop() {
        let mut last = 0;
        let mut count = 0;
        for t in 1..=1000 {
            assert!(!accept_motion(false, t, last));
            if accept_motion(true, t, last) {
                last = t;
                count += 1
            }
        }
        assert_eq!(count, 100);
    }
}
