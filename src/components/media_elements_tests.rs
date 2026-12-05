//! GPUI integration tests for `ViewportSlot`, `TimelineScrubber`, `CompactSlider`,
//! `OsdBanner`, and `PreviewCard`.

use std::sync::{Arc, Mutex};

use gpui_kit::base::ElementExt as _;
use gpui_kit::base::Root;
use gpui_kit::{
    AppContext as _, Bounds, Context, InteractiveElement as _, IntoElement, Modifiers,
    ParentElement as _, Pixels, Render, Styled as _, TestAppContext, Window, div, px,
};

use super::{
    feedback::{OsdBanner, OsdPosition},
    forms::{CompactSlider, TimelineHoverPoint, TimelineMarker, TimelineScrubber},
    layout::ViewportSlot,
    overlays::PreviewCard,
    shared::AlertTone,
};
use crate::theme::apply_theme;

#[gpui_kit::test]
fn timeline_scrubber_and_compact_slider_interactions(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let sought = Arc::new(Mutex::new(None::<f64>));
    let hovered = Arc::new(Mutex::new(None::<TimelineHoverPoint>));
    let slider_val = Arc::new(Mutex::new(0.5_f64));
    let scrub_bounds_cell = Arc::new(Mutex::new(None::<Bounds<Pixels>>));
    let vol_bounds_cell = Arc::new(Mutex::new(None::<Bounds<Pixels>>));

    let sought_cb = sought.clone();
    let hovered_cb = hovered.clone();
    let slider_cb = slider_val.clone();
    let sb_cb = scrub_bounds_cell.clone();
    let vb_cb = vol_bounds_cell.clone();

    let (_root, vcx) = cx.add_window_view(|window, cx| {
        apply_theme("chronophotographic", window.appearance(), false, cx);

        struct Probe {
            sought: Arc<Mutex<Option<f64>>>,
            hovered: Arc<Mutex<Option<TimelineHoverPoint>>>,
            slider_val: Arc<Mutex<f64>>,
            scrub_bounds: Arc<Mutex<Option<Bounds<Pixels>>>>,
            vol_bounds: Arc<Mutex<Option<Bounds<Pixels>>>>,
        }

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let s = self.sought.clone();
                let h = self.hovered.clone();
                let v = self.slider_val.clone();
                let sb = self.scrub_bounds.clone();
                let vb = self.vol_bounds.clone();
                let cur = *v.lock().unwrap();
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("scrub-wrap")
                            .on_prepaint(move |b, _, _| *sb.lock().unwrap() = Some(b))
                            .child(
                                TimelineScrubber::new("scrub")
                                    .progress(0.25)
                                    .buffered(0.6)
                                    .loop_range(Some((0.1, 0.4)))
                                    .markers(vec![TimelineMarker::new(0.5).label("Ch 2")])
                                    .on_seek(move |pos, _, _| {
                                        *s.lock().unwrap() = Some(pos);
                                    })
                                    .on_hover(move |pt, _, _| {
                                        *h.lock().unwrap() = pt;
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .id("vol-wrap")
                            .on_prepaint(move |b, _, _| *vb.lock().unwrap() = Some(b))
                            .child(
                                CompactSlider::new("vol")
                                    .min(0.0)
                                    .max(1.5)
                                    .value(cur)
                                    .threshold(1.0)
                                    .on_change(move |next, _, _| {
                                        *v.lock().unwrap() = next;
                                    }),
                            ),
                    )
            }
        }

        let inner = cx.new(|_| Probe {
            sought: sought_cb,
            hovered: hovered_cb,
            slider_val: slider_cb,
            scrub_bounds: sb_cb,
            vol_bounds: vb_cb,
        });
        Root::new(inner, window, cx)
    });
    vcx.run_until_parked();
    vcx.update(|window, cx| window.draw(cx).clear(cx));

    let scrub_bounds = scrub_bounds_cell.lock().unwrap().expect("scrub bounds");
    let vol_bounds = vol_bounds_cell.lock().unwrap().expect("vol bounds");
    assert!(scrub_bounds.size.height >= px(24.0));
    assert!(vol_bounds.size.height >= px(24.0));

    vcx.simulate_click(scrub_bounds.center(), Modifiers::default());
    let got_seek = *sought.lock().unwrap();
    assert!(got_seek.is_some_and(|p| (p - 0.5).abs() < 0.05));

    vcx.simulate_click(vol_bounds.center(), Modifiers::default());
    let got_vol = *slider_val.lock().unwrap();
    assert!((got_vol - 0.75).abs() < 0.1);
}

#[gpui_kit::test]
fn viewport_slot_osd_banner_and_preview_card_render(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let reported = Arc::new(Mutex::new(None::<Bounds<Pixels>>));
    let reported_cb = reported.clone();

    let (_root, vcx) = cx.add_window_view(|window, cx| {
        apply_theme("chronophotographic", window.appearance(), false, cx);

        struct SurfaceProbe(Arc<Mutex<Option<Bounds<Pixels>>>>);

        impl Render for SurfaceProbe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let rep = self.0.clone();
                div()
                    .size_full()
                    .relative()
                    .child(
                        ViewportSlot::new("vp-slot")
                            .active(false)
                            .fallback(div().child("IDLE"))
                            .on_bounds_changed(move |b, _, _| {
                                *rep.lock().unwrap() = Some(b);
                            }),
                    )
                    .child(
                        OsdBanner::new("osd-test", "PLAY")
                            .value("00:01:23")
                            .tone(AlertTone::Success)
                            .position(OsdPosition::TopStart),
                    )
                    .child(
                        PreviewCard::new("prev-test", "00:02:00")
                            .caption("Chapter 1")
                            .x_offset(px(40.0)),
                    )
            }
        }

        let inner = cx.new(|_| SurfaceProbe(reported_cb));
        Root::new(inner, window, cx)
    });
    vcx.run_until_parked();
    vcx.update(|window, cx| window.draw(cx).clear(cx));

    assert!(reported.lock().unwrap().is_some());
}
