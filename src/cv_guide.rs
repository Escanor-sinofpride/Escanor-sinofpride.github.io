use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

#[derive(Clone, Debug)]
struct TravAnchor {
    start_x: f64,
    start_y: f64,
    target_x: f64,
    floor_y: f64,
    btn_cx: f64,
    btn_top: f64,
    vw: f64,
    vh: f64,
}

impl Default for TravAnchor {
    fn default() -> Self {
        Self {
            start_x: 96.0,
            start_y: 720.0,
            target_x: 980.0,
            floor_y: 740.0,
            btn_cx: 1020.0,
            btn_top: 748.0,
            vw: 1280.0,
            vh: 800.0,
        }
    }
}

/// Measures bottom-left .model-dock and bottom-right [data-action="clean-toggle"].
/// Returns (anchors, true) when both elements have valid non-zero bounding rects;
/// otherwise returns safe viewport-relative coordinates with false so the rAF loop can retry.
fn measure_anchors(has_popover: bool) -> (TravAnchor, bool) {
    let mut a = TravAnchor::default();
    let Some(win) = web_sys::window() else {
        return (a, false);
    };
    a.vw = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
    a.vh = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
    a.start_x = 96.0;
    a.start_y = (a.vh - 70.0).max(160.0);
    a.target_x = (a.vw - 190.0).max(a.start_x + 140.0);
    a.floor_y = (a.vh - 64.0).max(160.0);
    a.btn_cx = a.target_x + 38.0;
    a.btn_top = a.floor_y + 4.0;

    let Some(doc) = win.document() else {
        return (a, false);
    };

    let mut dock_ok = false;
    if let Ok(Some(dock)) = doc.query_selector(".model-dock") {
        let r = dock.get_bounding_client_rect();
        if r.width() > 0.0 && r.height() > 0.0 {
            a.start_x = (r.left() + 68.0).clamp(64.0, (a.vw - 140.0).max(64.0));
            a.start_y = (r.top() - 10.0).clamp(150.0, a.vh - 18.0);
            dock_ok = true;
        }
    }
    if has_popover {
        if let Ok(Some(pop)) = doc.query_selector(".model-popover") {
            let r = pop.get_bounding_client_rect();
            if r.width() > 0.0 && r.height() > 0.0 {
                a.start_y = (r.top() - 10.0).clamp(150.0, a.vh - 18.0);
            }
        }
    }

    let mut btn_ok = false;
    if let Ok(Some(btn)) = doc.query_selector("[data-action=\"clean-toggle\"]") {
        let r = btn.get_bounding_client_rect();
        if r.width() > 0.0 && r.height() > 0.0 {
            a.btn_cx = r.left() + r.width() * 0.5;
            a.btn_top = r.top();
            a.target_x = (r.left() - 26.0).clamp((a.start_x + 120.0).min(a.vw - 48.0), (a.vw - 44.0).max(80.0));
            a.floor_y = (r.top() - 2.0).clamp(160.0, a.vh - 16.0);
            btn_ok = true;
        }
    }

    (a, dock_ok && btn_ok)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn ease_in_out(t: f64) -> f64 {
    let u = t.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn ease_out_quad(t: f64) -> f64 {
    let u = t.clamp(0.0, 1.0);
    1.0 - (1.0 - u) * (1.0 - u)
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

/// Choreographed 5-phase MY CV onboarding sequence:
/// Phase 0 (0..7s): stand above bottom-left dots + "Interact with Background" cloud
/// Phase 1 (7.0..8.8s): tuck cloud -> sprint right along floor -> arc jump onto lower ledge
/// Phase 2 (8.8..11.4s): climb sketched contour -> slide down slope -> hop back to floor
/// Phase 3 (11.4..13.0s): shorter climb/hop -> settle right beside "Clean Everything" button
/// Phase 4 (13.0..18.0s): point at button + "Click this to remove the script" callout -> auto-hide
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

    // Sample anchors cleanly on resize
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
    let last_ms = Rc::new(RefCell::new(0.0_f64));

    // Build rAF closure once; only runs while active
    {
        let anc = anchor_rc.clone();
        let st_r = state_rc.clone();
        let raf_inner = raf_cb.clone();
        let raf_id_c = raf_id_rc.clone();
        let alive_c = alive_rc.clone();
        let last_ms_c = last_ms.clone();

        *raf_cb.borrow_mut() = Some(Closure::wrap(Box::new(move |now_ms: f64| {
            raf_id_c.store(0, Ordering::Relaxed);
            if !alive_c.load(Ordering::Relaxed) {
                return;
            }

            let prev = *last_ms_c.borrow();
            let dt = if prev <= 0.0 {
                0.016
            } else {
                ((now_ms - prev) / 1000.0).clamp(0.001, 0.05)
            };
            *last_ms_c.borrow_mut() = now_ms;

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

            st.elapsed += dt;
            let t = st.elapsed;
            let a = anc.borrow().clone();

            if let Some(svg) = overlay_svg_ref.get_untracked() {
                let e: &web_sys::Element = svg.as_ref();
                let _ = e.set_attribute("viewBox", &format!("0 0 {:.0} {:.0}", a.vw, a.vh));
            }

            // Contour waypoints between bottom-left dock and Clean Everything button
            let dx = (a.target_x - a.start_x).max(160.0);
            let x0 = a.start_x;
            let y0 = a.start_y;
            let yf = a.floor_y;
            let x1 = x0 + dx * 0.34;
            let x2 = x0 + dx * 0.44;
            let y2 = yf - 46.0;
            let x3 = x0 + dx * 0.54;
            let y3 = yf - 108.0;
            let x4 = x0 + dx * 0.68;
            let y4 = yf - 42.0;
            let x5 = x0 + dx * 0.76;
            let x6 = x0 + dx * 0.87;
            let y6 = yf - 52.0;
            let x7 = a.target_x;

            let contour_d = format!(
                "M {x1:.1} {yf:.1} L {x2:.1} {y2:.1} L {x3:.1} {y3:.1} L {x4:.1} {y4:.1} L {x5:.1} {yf:.1} L {x6:.1} {y6:.1} L {x7:.1} {yf:.1}"
            );
            set_attr(&contour_path_ref.get_untracked().map(|e| e.unchecked_into()), "d", &contour_d);

            if reduced_motion {
                if t >= 12.3 {
                    st.active = false;
                    set_attr(&root_g_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", "0");
                    if let Some(s4) = step4_ref.get_untracked() {
                        let _ = web_sys::HtmlElement::style(&s4).set_property("opacity", "0");
                    }
                    return;
                }
                set_attr(&contour_path_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", "0");
                let show_char = t < 7.0;
                let show_btn = t >= 7.3;
                set_attr(&root_g_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", if show_char { "1" } else { "0" });
                set_attr(&cloud_g_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", if show_char { "1" } else { "0" });
                set_attr(&char_g_ref.get_untracked().map(|e| e.unchecked_into()), "transform", &format!("translate({x0:.1}, {y0:.1})"));
                set_attr(&leg_l_ref.get_untracked().map(|e| e.unchecked_into()), "d", "M 0 -22 L -10 0");
                set_attr(&leg_r_ref.get_untracked().map(|e| e.unchecked_into()), "d", "M 0 -22 L 10 0");
                set_attr(&torso_ref.get_untracked().map(|e| e.unchecked_into()), "y1", "-48");
                set_attr(&arm_l_ref.get_untracked().map(|e| e.unchecked_into()), "d", "M 0 -44 L -12 -28");
                set_attr(&arm_r_ref.get_untracked().map(|e| e.unchecked_into()), "d", "M 0 -44 L 22 -52");
                set_attr(&head_g_ref.get_untracked().map(|e| e.unchecked_into()), "transform", "translate(0, -60)");

                if let Some(s4) = step4_ref.get_untracked() {
                    let half_w = 122.0_f64;
                    let cx = a.btn_cx.clamp(12.0 + half_w, (a.vw - 12.0 - half_w).max(12.0 + half_w));
                    let adx = (a.btn_cx - cx).clamp(-half_w + 18.0, half_w - 18.0);
                    let style = web_sys::HtmlElement::style(&s4);
                    let _ = style.set_property("--g2-x", &format!("{cx:.1}px"));
                    let _ = style.set_property("--g2-y", &format!("{:.1}px", a.btn_top));
                    let _ = style.set_property("--g2-adx", &format!("{adx:.1}px"));
                    let _ = style.set_property("opacity", if show_btn { "1" } else { "0" });
                }
            } else if t >= 18.2 {
                st.active = false;
                set_attr(&root_g_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", "0");
                if let Some(s4) = step4_ref.get_untracked() {
                    let _ = web_sys::HtmlElement::style(&s4).set_property("opacity", "0");
                }
                return;
            } else {
                let fade_in = (t / 0.25).clamp(0.0, 1.0);
                let fade_out = ((18.2 - t) / 0.35).clamp(0.0, 1.0);
                let root_op = fade_in.min(fade_out);
                set_attr(&root_g_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", &format!("{root_op:.2}"));

                let cloud_op = if t < 7.0 {
                    (t / 0.25).clamp(0.0, 1.0)
                } else if t < 7.28 {
                    (1.0 - (t - 7.0) / 0.28).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                set_attr(&cloud_g_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", &format!("{cloud_op:.2}"));

                let contour_op = if t >= 7.2 && t < 13.0 {
                    ((t - 7.2) / 0.35).clamp(0.0, 0.34)
                } else if t >= 13.0 && t < 13.6 {
                    (0.34 * (1.0 - (t - 13.0) / 0.6)).max(0.0)
                } else {
                    0.0
                };
                set_attr(&contour_path_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", &format!("{contour_op:.2}"));

                let (px, py, mode, phase) = if t < 7.0 {
                    (x0, y0, 0_u8, t)
                } else if t < 8.1 {
                    let u = ease_in_out((t - 7.0) / 1.1);
                    (lerp(x0, x1, u), lerp(y0, yf, u), 1, (t - 7.0) * 15.0)
                } else if t < 8.8 {
                    let u = (t - 8.1) / 0.7;
                    let arc = -46.0 * (u * std::f64::consts::PI).sin();
                    (lerp(x1, x2, u), lerp(yf, y2, u) + arc, 2, u)
                } else if t < 9.8 {
                    let u = ease_in_out((t - 8.8) / 1.0);
                    (lerp(x2, x3, u), lerp(y2, y3, u), 3, (t - 8.8) * 11.0)
                } else if t < 10.7 {
                    let u = ease_out_quad((t - 9.8) / 0.9);
                    (lerp(x3, x4, u), lerp(y3, y4, u), 4, u)
                } else if t < 11.4 {
                    let u = (t - 10.7) / 0.7;
                    let arc = -28.0 * (u * std::f64::consts::PI).sin();
                    (lerp(x4, x5, u), lerp(y4, yf, u) + arc, 2, u)
                } else if t < 12.2 {
                    let u = ease_in_out((t - 11.4) / 0.8);
                    (lerp(x5, x6, u), lerp(yf, y6, u), 3, (t - 11.4) * 11.0)
                } else if t < 13.0 {
                    let u = (t - 12.2) / 0.8;
                    let arc = -30.0 * (u * std::f64::consts::PI).sin();
                    (lerp(x6, x7, u), lerp(y6, yf, u) + arc, 2, u)
                } else {
                    (x7, yf, 5, t - 13.0)
                };

                let (lean, bob, leg_l_d, leg_r_d, arm_l_d, arm_r_d) = match mode {
                    0 => {
                        let br = (phase * 2.3).sin() * 1.8;
                        let sw = (phase * 2.8).sin() * 4.0;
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
                        5.0,
                        0.0,
                        "M 0 -22 L -4 -14 L -11 -6".to_string(),
                        "M 0 -22 L 10 -14 L 8 -4".to_string(),
                        "M 5 -43 L -8 -50 L -14 -42".to_string(),
                        "M 5 -43 L 16 -54 L 22 -48".to_string(),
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
                    4 => (
                        -4.0,
                        4.0,
                        "M 0 -18 L 10 -10 L 14 -2".to_string(),
                        "M 0 -18 L 14 -8 L 20 -1".to_string(),
                        "M -4 -39 L -16 -46 L -22 -40".to_string(),
                        "M -4 -39 L 10 -44 L 16 -38".to_string(),
                    ),
                    _ => {
                        let settle = if phase < 0.25 {
                            (phase / 0.25 * std::f64::consts::PI).sin() * 4.0
                        } else {
                            (phase * 2.5).sin() * 1.4
                        };
                        (
                            2.0,
                            settle,
                            "M 0 -22 L -7 -11 L -9 0".to_string(),
                            "M 0 -22 L 7 -11 L 10 0".to_string(),
                            "M 2 -43 L -9 -30 L -11 -18".to_string(),
                            "M 2 -43 L 15 -34 L 24 -20".to_string(),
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
                if t < 7.35 {
                    set_attr(
                        &cloud_g_ref.get_untracked().map(|e| e.unchecked_into()),
                        "transform",
                        &format!("translate({:.1}, {:.1})", lean * 1.15 + 32.0, -72.0 + bob),
                    );
                }

                if let Some(s4) = step4_ref.get_untracked() {
                    let half_w = 122.0_f64;
                    let cx = a.btn_cx.clamp(12.0 + half_w, (a.vw - 12.0 - half_w).max(12.0 + half_w));
                    let adx = (a.btn_cx - cx).clamp(-half_w + 18.0, half_w - 18.0);
                    let show_step4 = t >= 13.0 && t < 18.0;
                    let style = web_sys::HtmlElement::style(&s4);
                    let _ = style.set_property("--g2-x", &format!("{cx:.1}px"));
                    let _ = style.set_property("--g2-y", &format!("{:.1}px", a.btn_top));
                    let _ = style.set_property("--g2-adx", &format!("{adx:.1}px"));
                    let _ = style.set_property("opacity", if show_step4 { "1" } else { "0" });
                    let _ = style.set_property(
                        "transform",
                        if show_step4 {
                            "translate3d(calc(var(--g2-x) - 50%), calc(var(--g2-y) - 100% - 12px), 0) scale(1)"
                        } else {
                            "translate3d(calc(var(--g2-x) - 50%), calc(var(--g2-y) - 100% - 4px), 0) scale(0.96)"
                        },
                    );
                }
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
        let last_ms_c = last_ms.clone();
        move |_| {
            let seq = run_seq.get();
            let vis = visible.get();
            let pop = has_popover.get();
            let mut st = st_r.borrow_mut();

            if !vis || seq == 0 {
                st.active = false;
                st.last_seq = 0;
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
                *last_ms_c.borrow_mut() = 0.0;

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
