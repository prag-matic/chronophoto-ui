use std::time::{Duration, Instant};

use super::PanelMotion;

#[test]
fn panel_motion_interpolates_and_yields_to_immediate_drag() {
    let mut motion = PanelMotion::new();
    let t0 = Instant::now();
    motion.animate_sidebar(52.0, 220.0);
    motion.animate_track("right-inspector", 0.0, 300.0);
    assert!(motion.step(t0 + Duration::from_millis(16)));
    let mid = motion.current_sidebar_width(220.0);
    assert!(mid > 52.0 && mid < 220.0);
    let custom_mid = motion.current_track("right-inspector", 300.0);
    assert!(custom_mid > 0.0 && custom_mid < 300.0);

    // Pointer drag clears animation immediately with zero lag.
    motion.set_sidebar_immediate();
    motion.set_track_immediate("right-inspector");
    assert_eq!(motion.current_sidebar_width(245.0), 245.0);
    assert_eq!(motion.current_track("right-inspector", 280.0), 280.0);

    // Detent flash decays cleanly.
    motion.trigger_sash_detent(t0);
    assert!(motion.sash_detent_flash(t0 + Duration::from_millis(40)) > 0.5);
    assert_eq!(
        motion.sash_detent_flash(t0 + Duration::from_millis(300)),
        0.0
    );
}

#[test]
fn panel_motion_table_scroll_steps_and_clears() {
    let mut motion = PanelMotion::new();
    let t0 = Instant::now();
    motion.animate_table_scroll(0.0, 300.0);
    assert!(motion.step(t0 + Duration::from_millis(16)));
    let y = motion.take_table_scroll_y().expect("pending scroll offset");
    assert!(y > 0.0 && y < 300.0);
    assert!(motion.take_table_scroll_y().is_none());

    motion.clear_table_scroll();
    assert!(motion.current_table_scroll().is_none());
}

#[test]
fn panel_motion_snaps_all_tracks_and_clears_flash_under_reduced_motion() {
    let mut snap_first = PanelMotion::new();
    let t0 = Instant::now();
    snap_first.animate_sidebar(100.0, 256.0);
    snap_first.animate_inspector(80.0, 180.0);
    snap_first.animate_track("drawer", 0.0, 320.0);
    snap_first.animate_table_scroll(0.0, 420.0);
    snap_first.trigger_sash_detent(t0);
    assert!(!snap_first.step_with_motion(t0, true));
    assert_eq!(snap_first.current_sidebar_width(256.0), 256.0);
    assert_eq!(snap_first.current_inspector_height(180.0), 180.0);
    assert_eq!(snap_first.current_track("drawer", 320.0), 320.0);
    assert!(snap_first.current_table_scroll().is_none());
    assert_eq!(snap_first.take_table_scroll_y(), Some(420.0));
    assert_eq!(snap_first.sash_detent_flash(t0), 0.0);

    let mut motion = PanelMotion::new();
    motion.animate_sidebar(100.0, 256.0);
    motion.trigger_sash_detent(t0);
    assert!(motion.step_with_motion(t0 + Duration::from_millis(16), false));
    assert!(motion.current_sidebar_width(256.0) < 256.0);
    assert!(motion.sash_detent_flash(t0 + Duration::from_millis(16)) > 0.5);
    assert_eq!(
        motion.sash_detent_flash_with_motion(t0 + Duration::from_millis(16), true),
        0.0
    );
}

#[cfg(feature = "test-support")]
#[gpui_kit::test]
fn panel_motion_step_for_app_honors_reduce_motion(cx: &mut gpui_kit::TestAppContext) {
    cx.update(|cx| {
        let mut motion = PanelMotion::new();
        let t0 = Instant::now();
        motion.animate_sidebar(120.0, 256.0);
        motion.animate_table_scroll(0.0, 200.0);
        motion.trigger_sash_detent(t0);

        cx.set_reduce_motion(false);
        assert!(motion.step_for_app(t0 + Duration::from_millis(16), cx));
        assert!(motion.sash_detent_flash_for_app(t0 + Duration::from_millis(16), cx) > 0.5);

        cx.set_reduce_motion(true);
        assert_eq!(
            motion.sash_detent_flash_for_app(t0 + Duration::from_millis(16), cx),
            0.0
        );
        assert!(!motion.step_for_app(t0 + Duration::from_millis(32), cx));
        assert_eq!(motion.current_sidebar_width(256.0), 256.0);
        assert_eq!(motion.take_table_scroll_y(), Some(200.0));
        assert_eq!(
            motion.sash_detent_flash(t0 + Duration::from_millis(32)),
            0.0
        );
    });
}
