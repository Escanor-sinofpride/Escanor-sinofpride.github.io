use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

#[derive(Clone, Debug)]
struct BarRect {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

#[derive(Clone, Debug)]
struct TravAnchor {
    dock1: BarRect,      // .model-dock (or .model-popover top if open)
    center_bar: BarRect, // .workspace-mode-switch (GH INTERFACE | MY CV)
    right_bar: BarRect,  // .bottom-hud containing [data-action="clean-toggle"]
    clean_cx: f64,
    clean_top: f64,
    floor_y: f64,
    vw: f64,
    vh: f64,
}

impl Default for TravAnchor {
    fn default() -> Self {
        Self {
            dock1: BarRect { left: 16.0, top: 746.0, right: 224.0, bottom: 786.0 },
            center_bar: BarRect { left: 530.0, top: 744.0, right: 750.0, bottom: 786.0 },
            right_bar: BarRect { left: 820.0, top: 742.0, right: 1264.0, bottom: 786.0 },
            clean_cx: 1110.0,
            clean_top: 748.0,
            floor_y: 788.0,
            vw: 1280.0,
            vh: 800.0,
        }
    }
}

/// Samples getBoundingClientRect() for all three bottom bars:
/// 1) Dock 1: .model-dock (adjusting top if .model-popover is open)
/// 2) Dock 2: .workspace-mode-switch (GH INTERFACE | MY CV)
/// 3) Dock 3: [data-action="clean-toggle"].closest(".bottom-hud") and exact button rect
fn measure_anchors(has_popover: bool) -> (TravAnchor, bool) {
    let mut a = TravAnchor::default();
    let Some(win) = web_sys::window() else {
        return (a, false);
    };
    let vw = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
    let vh = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
    a.vw = vw;
    a.vh = vh;
    a.dock1 = BarRect { left: 16.0, top: (vh - 54.0).max(160.0), right: 220.0, bottom: (vh - 14.0).max(196.0) };
    a.center_bar = BarRect {
        left: (vw * 0.5 - 108.0).max(240.0),
        top: (vh - 56.0).max(160.0),
        right: (vw * 0.5 + 108.0).min(vw - 260.0).max(vw * 0.5 + 40.0),
        bottom: (vh - 14.0).max(196.0),
    };
    a.right_bar = BarRect {
        left: (vw - 440.0).max(a.center_bar.right + 28.0),
        top: (vh - 56.0).max(160.0),
        right: (vw - 16.0).max(320.0),
        bottom: (vh - 14.0).max(196.0),
    };
    a.clean_cx = (a.right_bar.right - 135.0).max(a.right_bar.left + 80.0);
    a.clean_top = a.right_bar.top;
    a.floor_y = (vh - 8.0).max(200.0);

    let Some(doc) = win.document() else {
        return (a, false);
    };

    let mut d1_ok = false;
    if let Ok(Some(el)) = doc.query_selector(".model-dock") {
        let r = el.get_bounding_client_rect();
        if r.width() > 0.0 && r.height() > 0.0 {
            a.dock1 = BarRect {
                left: r.left(),
                top: r.top(),
                right: r.right(),
                bottom: r.bottom(),
            };
            d1_ok = true;
        }
    }
    if has_popover {
        if let Ok(Some(pop)) = doc.query_selector(".model-popover") {
            let r = pop.get_bounding_client_rect();
            if r.width() > 0.0 && r.height() > 0.0 {
                a.dock1.top = r.top();
                a.dock1.right = a.dock1.right.max(r.right());
            }
        }
    }

    let mut d2_ok = false;
    if let Ok(Some(el)) = doc.query_selector(".workspace-mode-switch") {
        let r = el.get_bounding_client_rect();
        if r.width() > 0.0 && r.height() > 0.0 {
            a.center_bar = BarRect {
                left: r.left(),
                top: r.top(),
                right: r.right(),
                bottom: r.bottom(),
            };
            d2_ok = true;
        }
    }

    let mut d3_ok = false;
    if let Ok(Some(btn)) = doc.query_selector("[data-action=\"clean-toggle\"]") {
        let br = btn.get_bounding_client_rect();
        if br.width() > 0.0 && br.height() > 0.0 {
            a.clean_cx = br.left() + br.width() * 0.5;
            a.clean_top = br.top();
            if let Ok(Some(hud)) = btn.closest(".bottom-hud") {
                let hr = hud.get_bounding_client_rect();
                if hr.width() > 0.0 && hr.height() > 0.0 {
                    a.right_bar = BarRect {
                        left: hr.left(),
                        top: hr.top(),
                        right: hr.right(),
                        bottom: hr.bottom(),
                    };
                    a.clean_top = hr.top().min(br.top());
                    d3_ok = true;
                }
            } else {
                a.right_bar = BarRect {
                    left: br.left() - 160.0,
                    top: br.top() - 6.0,
                    right: br.right() + 90.0,
                    bottom: br.bottom() + 6.0,
                };
                d3_ok = true;
            }
        }
    }

    let max_bottom = a.dock1.bottom.max(a.center_bar.bottom).max(a.right_bar.bottom);
    a.floor_y = (max_bottom + 2.0).clamp(180.0, vh - 4.0);

    (a, d1_ok && d2_ok && d3_ok)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn ease_in_out(t: f64) -> f64 {
    let u = t.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn set_attr(el: &Option<web_sys::Element>, name: &str, val: &str) {
    if let Some(e) = el {
        let _ = e.set_attribute(name, val);
    }
}

#[derive(Clone, Debug, Default)]
struct GuideAnimState {
    last_seq: usize,
    elapsed: f64,
    active: bool,
    anchors_ready: bool,
    retry_count: u8,
}

/// Choreographed 6-phase MY CV traversal across the real bottom bars (0.0s – 17.5s at 60fps):
/// Phase 0 (0.0..3.5s): Stand on .model-dock with "Interact with Background" cloud
/// Phase 1 (3.5..5.0s): Cloud fades -> drop off .model-dock right edge to floor -> sprint right to .workspace-mode-switch left
/// Phase 2 (5.0..7.5s): Climb .workspace-mode-switch left -> run across top of GH INTERFACE | MY CV -> drop off right to floor
/// Phase 3 (7.5..9.0s): Floor sprint right to [data-action="clean-toggle"]'s .bottom-hud left edge
/// Phase 4 (9.0..12.0s): Climb .bottom-hud left -> run across buttons -> hop/pop directly onto top of Clean Everything
/// Phase 5 (12.0..17.5s): Point down at Clean Everything + show "Click this to remove the script" callout -> auto-hide
#[component]
pub fn CvOnboardingGuide(
    visible: Signal<bool>,
    run_seq: RwSignal<usize>,
    has_popover: Signal<bool>,
    reduced_motion: bool,
) -> impl IntoView {
    let anchor_rc = Rc::new(RefCell::new(TravAnchor::default()));
    let state_rc = Rc::new(RefCell::new(GuideAnimState::default()));
    let raf_id_rc = Arc::new(AtomicI32::new(0));
    let alive_rc = Arc::new(AtomicBool::new(true));

    let overlay_svg_ref = NodeRef::<leptos::svg::Svg>::new();
    let root_g_ref = NodeRef::<leptos::svg::G>::new();
    let contour_path_ref = NodeRef::<leptos::svg::Path>::new();
    let char_g_ref = NodeRef::<leptos::svg::G>::new();
    let leg_l_ref = NodeRef::<leptos::svg::Path>::new();
    let leg_r_ref = NodeRef::<leptos::svg::Path>::new();
    let torso_ref = NodeRef::<leptos::svg::Line>::new();
    let arm_l_ref = NodeRef::<leptos::svg::Path>::new();
    let arm_r_ref = NodeRef::<leptos::svg::Path>::new();
    let head_g_ref = NodeRef::<leptos::svg::G>::new();
    let cloud_g_ref = NodeRef::<leptos::svg::G>::new();
    let step4_ref = NodeRef::<leptos::html::Div>::new();

    // Re-sample all three bottom bars on resize
    {
        let anc = anchor_rc.clone();
        let st_r = state_rc.clone();
        let alive_res = alive_rc.clone();
        let on_resize = Closure::<dyn FnMut()>::new(move || {
            if !alive_res.load(Ordering::Relaxed) {
                return;
            }
            let mut st = st_r.borrow_mut();
            if st.active {
                let (next_a, ready) = measure_anchors(has_popover.get_untracked());
                *anc.borrow_mut() = next_a;
                st.anchors_ready = ready;
                st.retry_count = 0;
            }
        });
        if let Some(win) = web_sys::window() {
            let _ = win.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref());
        }
        on_resize.forget();
    }

    let raf_cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let start_ms: Rc<RefCell<Option<f64>>> = Rc::new(RefCell::new(None));

    // Build rAF closure once; runs smoothly at 60fps while active
    {
        let anc = anchor_rc.clone();
        let st_r = state_rc.clone();
        let raf_inner = raf_cb.clone();
        let raf_id_c = raf_id_rc.clone();
        let alive_c = alive_rc.clone();
        let start_ms_c = start_ms.clone();

        *raf_cb.borrow_mut() = Some(Closure::wrap(Box::new(move |now_ms: f64| {
            raf_id_c.store(0, Ordering::Relaxed);
            if !alive_c.load(Ordering::Relaxed) {
                return;
            }

            let is_vis = visible.get_untracked();
            let mut st = st_r.borrow_mut();
            if !is_vis || !st.active {
                return;
            }

            if !st.anchors_ready && st.retry_count < 10 {
                let (next_a, ready) = measure_anchors(has_popover.get_untracked());
                *anc.borrow_mut() = next_a;
                st.anchors_ready = ready;
                st.retry_count = st.retry_count.saturating_add(1);
            }

            let s_ms = *start_ms_c.borrow_mut().get_or_insert(now_ms);
            let t = ((now_ms - s_ms) / 1000.0).max(0.0);
            st.elapsed = t;
            let a = anc.borrow().clone();

            if let Some(svg) = overlay_svg_ref.get_untracked() {
                let e: &web_sys::Element = svg.as_ref();
                let _ = e.set_attribute("viewBox", &format!("0 0 {:.0} {:.0}", a.vw, a.vh));
            }

            // Key landmarks derived directly from real DOM bar rects
            let d1_x = (a.dock1.left + (a.dock1.right - a.dock1.left) * 0.42).clamp(48.0, (a.vw - 120.0).max(48.0));
            let d1_top = a.dock1.top;
            let d1_drop_x = (a.dock1.right + 12.0).min(a.vw - 60.0);

            let d2_l_floor = (a.center_bar.left - 12.0).max(d1_drop_x);
            let d2_l_top = a.center_bar.left + 8.0;
            let d2_r_top = (a.center_bar.right - 8.0).max(d2_l_top + 10.0);
            let d2_r_floor = (a.center_bar.right + 14.0).min(a.vw - 40.0);
            let d2_top = a.center_bar.top;

            let d3_l_floor = (a.right_bar.left - 12.0).max(24.0);
            let d3_l_top = a.right_bar.left + 10.0;
            let d3_top = a.right_bar.top;
            let clean_x = a.clean_cx.clamp(d3_l_top, (a.right_bar.right - 12.0).max(d3_l_top));
            let clean_y = a.clean_top;
            let yf = a.floor_y;

            // Subtle dashed trace showing physical path over the bottom bars
            let contour_d = format!(
                "M {d1_x:.1} {d1_top:.1} L {d1_drop_x:.1} {d1_top:.1} L {d1_drop_x:.1} {yf:.1} L {d2_l_floor:.1} {yf:.1} L {d2_l_top:.1} {d2_top:.1} L {d2_r_top:.1} {d2_top:.1} L {d2_r_floor:.1} {yf:.1} L {d3_l_floor:.1} {yf:.1} L {d3_l_top:.1} {d3_top:.1} L {clean_x:.1} {clean_y:.1}"
            );
            set_attr(&contour_path_ref.get_untracked().map(|e| e.unchecked_into()), "d", &contour_d);

            if t >= 17.5 {
                st.active = false;
                set_attr(&root_g_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", "0");
                set_attr(&contour_path_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", "0");
                if let Some(s4) = step4_ref.get_untracked() {
                    let _ = web_sys::HtmlElement::style(&s4).set_property("opacity", "0");
                }
                return;
            }

            let fade_in = (t / 0.25).clamp(0.0, 1.0);
            let fade_out = ((17.5 - t) / 0.35).clamp(0.0, 1.0);
            let root_op = fade_in.min(fade_out);
            set_attr(&root_g_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", &format!("{root_op:.2}"));

            let cloud_op = if t < 3.5 {
                (t / 0.25).clamp(0.0, 1.0)
            } else if t < 3.78 {
                (1.0 - (t - 3.5) / 0.28).clamp(0.0, 1.0)
            } else {
                0.0
            };
            set_attr(&cloud_g_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", &format!("{cloud_op:.2}"));

            let contour_op = if t >= 3.6 && t < 12.0 {
                ((t - 3.6) / 0.35).clamp(0.0, 0.28)
            } else if t >= 12.0 && t < 12.6 {
                (0.28 * (1.0 - (t - 12.0) / 0.6)).max(0.0)
            } else {
                0.0
            };
            set_attr(&contour_path_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", &format!("{contour_op:.2}"));

            // Modes: 0=idle/cloud, 1=run right, 2=drop/hop arc, 3=climb up, 4=point down at Clean Everything
            let (px, py, mode, phase) = if t < 3.5 {
                // Phase 0 (0.0s - 3.5s): Stand on .model-dock with cloud
                (d1_x, d1_top, 0_u8, t)
            } else if t < 4.15 {
                // Phase 1a (3.5s - 4.15s): Step to .model-dock right edge & drop down onto floor_y
                let u = (t - 3.5) / 0.65;
                let arc = -18.0 * (u * std::f64::consts::PI).sin();
                (lerp(d1_x, d1_drop_x, u), lerp(d1_top, yf, u * u) + arc, 2, u)
            } else if t < 5.0 {
                // Phase 1b (4.15s - 5.0s): Sprint right along floor_y to left side of GH INTERFACE / MY CV bar
                let u = ease_in_out((t - 4.15) / 0.85);
                (lerp(d1_drop_x, d2_l_floor, u), yf, 1, (t - 4.15) * 16.0)
            } else if t < 5.8 {
                // Phase 2a (5.0s - 5.8s): Climb up left side of .workspace-mode-switch
                let u = ease_in_out((t - 5.0) / 0.8);
                (lerp(d2_l_floor, d2_l_top, u), lerp(yf, d2_top, u), 3, (t - 5.0) * 12.0)
            } else if t < 6.8 {
                // Phase 2b (5.8s - 6.8s): Run across top edge of GH INTERFACE and MY CV buttons
                let u = ease_in_out((t - 5.8) / 1.0);
                (lerp(d2_l_top, d2_r_top, u), d2_top, 1, (t - 5.8) * 16.0)
            } else if t < 7.5 {
                // Phase 2c (6.8s - 7.5s): Drop down off right edge of .workspace-mode-switch back to floor_y
                let u = (t - 6.8) / 0.7;
                let arc = -16.0 * (u * std::f64::consts::PI).sin();
                (lerp(d2_r_top, d2_r_floor, u), lerp(d2_top, yf, u * u) + arc, 2, u)
            } else if t < 9.0 {
                // Phase 3 (7.5s - 9.0s): Floor sprint right from center bar to left edge of right-hand .bottom-hud bar
                let u = ease_in_out((t - 7.5) / 1.5);
                (lerp(d2_r_floor, d3_l_floor, u), yf, 1, (t - 7.5) * 15.0)
            } else if t < 9.9 {
                // Phase 4a (9.0s - 9.9s): Climb up left side of right-hand .bottom-hud bar
                let u = ease_in_out((t - 9.0) / 0.9);
                (lerp(d3_l_floor, d3_l_top, u), lerp(yf, d3_top, u), 3, (t - 9.0) * 12.0)
            } else if t < 11.4 {
                // Phase 4b (9.9s - 11.4s): Run across top of Reset / zoom / + Result / Auto-Arrange right to Clean Everything
                let u = ease_in_out((t - 9.9) / 1.5);
                (lerp(d3_l_top, clean_x, u), lerp(d3_top, clean_y, u), 1, (t - 9.9) * 16.0)
            } else if t < 12.0 {
                // Phase 4c (11.4s - 12.0s): Stop & cheerful hop/pop directly above Clean Everything
                let u = (t - 11.4) / 0.6;
                let pop_arc = -26.0 * (u * std::f64::consts::PI).sin();
                (clean_x, clean_y + pop_arc, 2, u)
            } else {
                // Phase 5 (12.0s - 17.5s): Stand above Clean Everything pointing down at it
                (clean_x, clean_y, 4, t - 12.0)
            };

            let amp = if reduced_motion { 0.45 } else { 1.0 };
            let (lean, bob, leg_l_d, leg_r_d, arm_l_d, arm_r_d) = match mode {
                0 => {
                    let br = (phase * 2.3).sin() * 1.8 * amp;
                    let sw = (phase * 2.8).sin() * 4.0 * amp;
                    (
                        0.0,
                        br,
                        "M 0 -22 L -6 -10 L -10 0".to_string(),
                        "M 0 -22 L 6 -10 L 10 0".to_string(),
                        format!("M 0 -43 L -11 -31 L -13 {:.1}", -18.0 + sw * 0.4),
                        format!("M 0 -43 L 14 -48 L 24 {:.1}", -54.0 + sw),
                    )
                }
                1 => {
                    let s = phase.sin();
                    let c = phase.cos();
                    let rb = -s.abs() * 5.0;
                    let lkx = s * 11.0 + 4.0;
                    let lky = -11.0 - c.max(0.0) * 5.0;
                    let lfx = lkx - 5.0 + s * 9.0;
                    let rkx = -s * 11.0 + 4.0;
                    let rky = -11.0 - (-c).max(0.0) * 5.0;
                    let rfx = rkx - 5.0 - s * 9.0;
                    (
                        8.0,
                        rb,
                        format!("M 0 -22 L {lkx:.1} {lky:.1} L {lfx:.1} 0"),
                        format!("M 0 -22 L {rkx:.1} {rky:.1} L {rfx:.1} 0"),
                        format!("M 8 -43 L {:.1} -33 L {:.1} -24", 8.0 - s * 11.0, 12.0 - s * 14.0),
                        format!("M 8 -43 L {:.1} -33 L {:.1} -24", 8.0 + s * 11.0, 14.0 + s * 14.0),
                    )
                }
                2 => (
                    4.0,
                    0.0,
                    "M 0 -22 L -5 -13 L -10 -4".to_string(),
                    "M 0 -22 L 9 -13 L 8 -3".to_string(),
                    "M 4 -43 L -9 -50 L -14 -42".to_string(),
                    "M 4 -43 L 15 -52 L 20 -44".to_string(),
                ),
                3 => {
                    let s = phase.sin();
                    (
                        4.0,
                        s.abs() * -2.5,
                        format!("M 0 -22 L -5 {:.1} L -2 {:.1}", -12.0 + s * 5.0, s * 6.0 - 2.0),
                        format!("M 0 -22 L 8 {:.1} L 6 {:.1}", -12.0 - s * 5.0, -s * 6.0 - 2.0),
                        format!("M 4 -43 L 10 {:.1} L 14 {:.1}", -48.0 - s * 9.0, -56.0 - s * 10.0),
                        format!("M 4 -43 L 10 {:.1} L 14 {:.1}", -48.0 + s * 9.0, -56.0 + s * 10.0),
                    )
                }
                _ => {
                    // Phase 5: Landed right on/above Clean Everything, leaning down slightly pointing straight at the button!
                    let nod = (phase * 3.0).sin() * 2.2 * amp;
                    (
                        2.0,
                        nod * 0.4,
                        "M 0 -22 L -7 -11 L -9 0".to_string(),
                        "M 0 -22 L 7 -11 L 9 0".to_string(),
                        "M 2 -43 L -10 -31 L -12 -18".to_string(),
                        format!("M 2 -43 L 10 -26 L 4 {:.1}", -6.0 + nod),
                    )
                }
            };

            set_attr(&char_g_ref.get_untracked().map(|e| e.unchecked_into()), "transform", &format!("translate({px:.1}, {py:.1})"));
            set_attr(&leg_l_ref.get_untracked().map(|e| e.unchecked_into()), "d", &leg_l_d);
            set_attr(&leg_r_ref.get_untracked().map(|e| e.unchecked_into()), "d", &leg_r_d);
            if let Some(t_el) = torso_ref.get_untracked() {
                let e: &web_sys::Element = t_el.as_ref();
                let _ = e.set_attribute("x1", &format!("{lean:.1}"));
                let _ = e.set_attribute("y1", &format!("{:.1}", -46.0 + bob));
                let _ = e.set_attribute("x2", "0");
                let _ = e.set_attribute("y2", &format!("{:.1}", -22.0 + bob * 0.4));
            }
            set_attr(&arm_l_ref.get_untracked().map(|e| e.unchecked_into()), "d", &arm_l_d);
            set_attr(&arm_r_ref.get_untracked().map(|e| e.unchecked_into()), "d", &arm_r_d);
            set_attr(
                &head_g_ref.get_untracked().map(|e| e.unchecked_into()),
                "transform",
                &format!("translate({:.1}, {:.1})", lean * 1.15, -59.0 + bob),
            );
            if t < 3.85 {
                set_attr(
                    &cloud_g_ref.get_untracked().map(|e| e.unchecked_into()),
                    "transform",
                    &format!("translate({:.1}, {:.1})", lean * 1.15 + 32.0, -72.0 + bob),
                );
            }

            // Phase 5 callout positioned clearly above Debansu & [data-action="clean-toggle"] (12.0s - 17.15s)
            if let Some(s4) = step4_ref.get_untracked() {
                let half_w = 122.0_f64;
                let cx = clean_x.clamp(12.0 + half_w, (a.vw - 12.0 - half_w).max(12.0 + half_w));
                let adx = (clean_x - cx).clamp(-half_w + 18.0, half_w - 18.0);
                let callout_y = (clean_y - 78.0).max(52.0);
                let show_step5 = t >= 12.0 && t < 17.15;
                let style = web_sys::HtmlElement::style(&s4);
                let _ = style.set_property("--g2-x", &format!("{cx:.1}px"));
                let _ = style.set_property("--g2-y", &format!("{callout_y:.1}px"));
                let _ = style.set_property("--g2-adx", &format!("{adx:.1}px"));
                let _ = style.set_property("opacity", if show_step5 { "1" } else { "0" });
                let _ = style.set_property(
                    "transform",
                    if show_step5 {
                        "translate3d(calc(var(--g2-x) - 50%), calc(var(--g2-y) - 100% - 8px), 0) scale(1)"
                    } else {
                        "translate3d(calc(var(--g2-x) - 50%), calc(var(--g2-y) - 100% - 2px), 0) scale(0.96)"
                    },
                );
            }

            if alive_c.load(Ordering::Relaxed) && st.active {
                if let Some(win) = web_sys::window() {
                    if let Some(cb) = raf_inner.borrow().as_ref() {
                        if let Ok(id) = win.request_animation_frame(cb.as_ref().unchecked_ref()) {
                            raf_id_c.store(id, Ordering::Relaxed);
                        }
                    }
                }
            }
        }) as Box<dyn FnMut(f64)>));
    }

    // Trigger / cancel rAF cleanly when visible, run_seq, or popover changes
    Effect::new({
        let anc = anchor_rc.clone();
        let st_r = state_rc.clone();
        let raf_c = raf_cb.clone();
        let raf_id_c = raf_id_rc.clone();
        let start_ms_c = start_ms.clone();
        move |_| {
            let seq = run_seq.get();
            let vis = visible.get();
            let pop = has_popover.get();
            let mut st = st_r.borrow_mut();

            if !vis || seq == 0 {
                st.active = false;
                st.last_seq = 0;
                *start_ms_c.borrow_mut() = None;
                let id = raf_id_c.swap(0, Ordering::Relaxed);
                if id != 0 {
                    if let Some(win) = web_sys::window() {
                        let _ = win.cancel_animation_frame(id);
                    }
                }
                set_attr(&root_g_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", "0");
                set_attr(&contour_path_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", "0");
                if let Some(s4) = step4_ref.get_untracked() {
                    let style = web_sys::HtmlElement::style(&s4);
                    let _ = style.set_property("opacity", "0");
                }
                return;
            }

            let (next_a, ready) = measure_anchors(pop);
            *anc.borrow_mut() = next_a;
            st.anchors_ready = ready;
            st.retry_count = 0;

            if st.last_seq != seq || !st.active {
                st.last_seq = seq;
                st.elapsed = 0.0;
                st.active = true;
                *start_ms_c.borrow_mut() = None;

                let old_id = raf_id_c.swap(0, Ordering::Relaxed);
                if old_id != 0 {
                    if let Some(win) = web_sys::window() {
                        let _ = win.cancel_animation_frame(old_id);
                    }
                }
                if let Some(win) = web_sys::window() {
                    if let Some(cb) = raf_c.borrow().as_ref() {
                        if let Ok(id) = win.request_animation_frame(cb.as_ref().unchecked_ref()) {
                            raf_id_c.store(id, Ordering::Relaxed);
                        }
                    }
                }
            }
        }
    });

    on_cleanup({
        let alive_c = alive_rc.clone();
        let raf_id_c = raf_id_rc.clone();
        move || {
            alive_c.store(false, Ordering::Relaxed);
            let id = raf_id_c.swap(0, Ordering::Relaxed);
            if id != 0 {
                if let Some(win) = web_sys::window() {
                    let _ = win.cancel_animation_frame(id);
                }
            }
        }
    });

    view! {
        <div class="cv-guide-layer" aria-hidden="true">
            <svg node_ref=overlay_svg_ref class="cv-guide-svg" viewBox="0 0 1280 800" fill="none">
                <g node_ref=root_g_ref opacity="0">
                    <path
                        node_ref=contour_path_ref
                        d="M 0 0"
                        stroke="currentColor"
                        stroke-width="1.6"
                        stroke-dasharray="5 5"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        opacity="0"
                    />
                    <g node_ref=char_g_ref stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round">
                        <path node_ref=leg_l_ref d="M 0 -22 L -10 0" />
                        <path node_ref=leg_r_ref d="M 0 -22 L 10 0" />
                        <line node_ref=torso_ref x1="0" y1="-46" x2="0" y2="-22" />
                        <path node_ref=arm_l_ref d="M 0 -43 L -12 -24" />
                        <path node_ref=arm_r_ref d="M 0 -43 L 18 -50" />
                        <g node_ref=head_g_ref transform="translate(0, -59)">
                            <circle cx="0" cy="0" r="12" fill="var(--bg-void)" />
                            <circle cx="-3.5" cy="-1.5" r="1.6" fill="currentColor" stroke="none" />
                            <circle cx="3.5" cy="-1.5" r="1.6" fill="currentColor" stroke="none" />
                        </g>
                        // Unmirrored Phase 0 cloud anchored to Debansu's head
                        <g node_ref=cloud_g_ref transform="translate(32, -72)" opacity="1">
                            <circle cx="-24" cy="-7" r="2.4" fill="var(--bg-void)" stroke-width="1.6" />
                            <circle cx="-16" cy="-18" r="3.6" fill="var(--bg-void)" stroke-width="1.8" />
                            <circle cx="-6" cy="-30" r="5.0" fill="var(--bg-void)" stroke-width="1.9" />
                            <path
                                d="M -60 -42 C -86 -42 -96 -59 -86 -73 C -88 -91 -62 -100 -38 -90 C -20 -104 26 -104 44 -90 C 68 -100 94 -91 92 -73 C 102 -59 92 -42 66 -42 Z"
                                fill="var(--bg-void)"
                                stroke="currentColor"
                                stroke-width="2.2"
                                stroke-linejoin="round"
                            />
                            <text
                                x="3"
                                y="-67"
                                text-anchor="middle"
                                dominant-baseline="central"
                                fill="currentColor"
                                stroke="none"
                                style="font-family: 'JetBrains Mono', monospace; font-size: 11px; font-weight: 600;"
                            >
                                "Interact with Background"
                            </text>
                        </g>
                    </g>
                </g>
            </svg>

            <div node_ref=step4_ref class="cv-guide-step2" style="opacity:0;">
                <span>"Click this to remove the script"</span>
                <span class="cv-guide-step2-arrow"></span>
            </div>
        </div>
    }
}
