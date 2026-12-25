use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use crate::intro_cards::IntroFiveCards;
use crate::intro_rig::{
    ease_out_cubic, is_debug_slowmo, matter_string_destroy, matter_string_end_drag,
    matter_string_init, matter_string_move_drag, matter_string_resize, matter_string_start_drag,
    matter_string_step, matter_string_trigger_pull, set_attr, solve_two_bone_ik_safe, IntroAction,
    IntroPage,
};

#[derive(Clone)]
struct AnimState {
    target_x: f64,
    target_y: f64,
    smooth_x: f64,
    smooth_y: f64,
    vel_x: f64,
    vel_y: f64,
    body_x: f64,
    body_vx: f64,
    run_phase: f64,
    facing_right: bool,
    vw: f64,
    vh: f64,
    pressing: bool,
    over_interactive: bool,
    dragging_string: bool,
    drag_moved: bool,
    drag_start_y: f64,
    still_secs: f64,
    last_move_x: f64,
    last_move_y: f64,
    elapsed_secs: f64,
    last_ts: Option<f64>,
    action: IntroAction,
}

/// Persistent intro experience across Pages 1 -> 2 -> 3.
#[component]
pub fn IntroExperience(
    is_light: RwSignal<bool>,
    reduced_motion: bool,
    on_toggle_theme: Callback<()>,
    on_enter_workspace: Callback<bool>,
) -> impl IntoView {
    let debug_mode = is_debug_slowmo();
    let time_scale = if debug_mode { 0.25 } else { 1.0 };

    let (init_vw, init_vh) = web_sys::window()
        .map(|w| {
            let vw = w.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
            let vh = w.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
            (vw, vh)
        })
        .unwrap_or((1280.0, 800.0));

    let init_string_x = (init_vw * 0.64).max(init_vw * 0.36 + 160.0);
    let init_string_y = (init_vh * 0.44).max(210.0);
    matter_string_init(init_string_x, init_string_y);

    let anim = Rc::new(RefCell::new(AnimState {
        target_x: init_vw * 0.56,
        target_y: init_vh * 0.54,
        smooth_x: init_vw * 0.56,
        smooth_y: init_vh * 0.54,
        vel_x: 0.0,
        vel_y: 0.0,
        body_x: if reduced_motion {
            (init_vw * 0.36).clamp(130.0, (init_vw - 260.0).max(130.0))
        } else {
            -60.0
        },
        body_vx: 0.0,
        run_phase: 0.0,
        facing_right: true,
        vw: init_vw,
        vh: init_vh,
        pressing: false,
        over_interactive: false,
        dragging_string: false,
        drag_moved: false,
        drag_start_y: 0.0,
        still_secs: 0.0,
        last_move_x: init_vw * 0.56,
        last_move_y: init_vh * 0.54,
        elapsed_secs: if reduced_motion { 3.0 } else { 0.0 },
        last_ts: None,
        action: IntroAction::Idle,
    }));

    let page = RwSignal::new(IntroPage::MeetDave);
    let deck_dipping = RwSignal::new(false);
    let is_spreading = RwSignal::new(false);
    let is_gathering = RwSignal::new(false);
    let fan_settled = RwSignal::new(false);
    let active_card = RwSignal::new(Option::<usize>::None);
    let hovered_card = RwSignal::new(Option::<usize>::None);
    let cards_to_box = RwSignal::new(false);
    // 0 = hidden, 1 = open, 2 = lid closed, 3 = shrinking to corner
    let box_stage = RwSignal::new(0u8);
    let entering_world = RwSignal::new(false);

    let cloud_visible = RwSignal::new(false);
    let cloud_gen = RwSignal::new(0_usize);
    let is_touch_device = web_sys::window()
        .and_then(|w| w.match_media("(pointer: coarse)").ok().flatten())
        .map(|m| m.matches())
        .unwrap_or(false);

    Effect::new(move |_| {
        let act = active_card.get();
        let cur_page = page.get();
        let entering = entering_world.get();
        let to_box = cards_to_box.get();
        if act.is_some() && cur_page == IntroPage::FiveCards && !entering && !to_box {
            cloud_visible.set(true);
            let next_gen = cloud_gen.get_untracked() + 1;
            cloud_gen.set(next_gen);
            if let Some(win) = web_sys::window() {
                let cb = Closure::once(Box::new(move || {
                    if cloud_gen.get_untracked() == next_gen {
                        cloud_visible.set(false);
                    }
                }) as Box<dyn FnOnce()>);
                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                    cb.as_ref().unchecked_ref(),
                    4000,
                );
                cb.forget();
            }
        } else {
            cloud_visible.set(false);
        }
    });

    let pending_action = RwSignal::new(Option::<IntroAction>::None);
    let pending_drag = RwSignal::new(Option::<(f64, f64)>::None);

    let stage_ref = NodeRef::<leptos::html::Div>::new();
    let cloud_hint_group_ref = NodeRef::<leptos::svg::G>::new();
    let cloud_body_ref = NodeRef::<leptos::svg::G>::new();
    let cloud_dot1_ref = NodeRef::<leptos::svg::Circle>::new();
    let cloud_dot2_ref = NodeRef::<leptos::svg::Circle>::new();
    let cloud_dot3_ref = NodeRef::<leptos::svg::Circle>::new();
    let rig_svg_ref = NodeRef::<leptos::svg::Svg>::new();
    let blind_svg_ref = NodeRef::<leptos::svg::Svg>::new();
    let ctrl_svg_ref = NodeRef::<leptos::svg::Svg>::new();

    let rig_group_ref = NodeRef::<leptos::svg::G>::new();
    let leg_l_ref = NodeRef::<leptos::svg::Path>::new();
    let leg_r_ref = NodeRef::<leptos::svg::Path>::new();
    let torso_ref = NodeRef::<leptos::svg::Line>::new();
    let off_arm_ref = NodeRef::<leptos::svg::Path>::new();
    let head_circle_ref = NodeRef::<leptos::svg::Circle>::new();
    let eyes_open_ref = NodeRef::<leptos::svg::G>::new();
    let eyes_closed_ref = NodeRef::<leptos::svg::G>::new();

    let upper_arm_ref = NodeRef::<leptos::svg::Line>::new();
    let forearm_ref = NodeRef::<leptos::svg::Line>::new();
    let tether_ref = NodeRef::<leptos::svg::Path>::new();
    let upper_arm_halo_ref = NodeRef::<leptos::svg::Line>::new();
    let forearm_halo_ref = NodeRef::<leptos::svg::Line>::new();
    let tether_halo_ref = NodeRef::<leptos::svg::Path>::new();
    let arm_halo_group_ref = NodeRef::<leptos::svg::G>::new();
    let arm_ink_group_ref = NodeRef::<leptos::svg::G>::new();
    let hand_group_ref = NodeRef::<leptos::svg::G>::new();

    let string_path_ref = NodeRef::<leptos::svg::Path>::new();
    let string_twist_ref = NodeRef::<leptos::svg::Path>::new();
    let string_handle_ref = NodeRef::<leptos::svg::G>::new();
    let bubble_group_ref = NodeRef::<leptos::svg::G>::new();
    let bulb_group_ref = NodeRef::<leptos::svg::G>::new();
    let deck_box_ref = NodeRef::<leptos::svg::G>::new();

    let trigger_enter = Callback::new(move |go_gh: bool| {
        if entering_world.get_untracked() {
            return;
        }
        if reduced_motion {
            on_enter_workspace.run(go_gh);
        } else {
            entering_world.set(true);
            let delay_ms = if debug_mode { 1600 } else { 420 };
            let cb = Closure::once(move || {
                on_enter_workspace.run(go_gh);
            });
            if let Some(win) = web_sys::window() {
                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                    cb.as_ref().unchecked_ref(),
                    delay_ms,
                );
            }
            cb.forget();
        }
    });

    let anim_raf = anim.clone();
    Effect::new(move |_| {
        let alive = Arc::new(AtomicBool::new(true));
        let alive_cleanup = alive.clone();

        let raf_cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let raf_cb_inner = raf_cb.clone();
        let anim_loop = anim_raf.clone();

        *raf_cb.borrow_mut() = Some(Closure::wrap(Box::new(move |ts: f64| {
            if !alive.load(Ordering::Relaxed) {
                return;
            }
            let mut st = anim_loop.borrow_mut();
            let raw_dt = match st.last_ts {
                Some(prev) => ((ts - prev) / 1000.0).clamp(0.001, 0.05),
                None => 0.016,
            };
            st.last_ts = Some(ts);
            let dt = raw_dt * time_scale;
            st.elapsed_secs += dt;

            let cur_page = page.get_untracked();

            if let Some(w) = web_sys::window() {
                let nw = w.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(st.vw);
                let nv = w.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(st.vh);
                if (nw - st.vw).abs() > 2.0 || (nv - st.vh).abs() > 2.0 {
                    st.vw = nw;
                    st.vh = nv;
                    if cur_page == IntroPage::MeetDave {
                        let sx = (nw * 0.64).max(nw * 0.36 + 160.0);
                        let sy = (nv * 0.44).max(210.0);
                        matter_string_resize(sx, sy);
                    }
                    let vb = format!("0 0 {nw:.0} {nv:.0}");
                    set_attr(&rig_svg_ref.get_untracked().map(|e| e.unchecked_into()), "viewBox", &vb);
                    set_attr(&blind_svg_ref.get_untracked().map(|e| e.unchecked_into()), "viewBox", &vb);
                    set_attr(&ctrl_svg_ref.get_untracked().map(|e| e.unchecked_into()), "viewBox", &vb);
                }
            }

            if let Some((px, py)) = pending_drag.get_untracked() {
                pending_drag.set(None);
                st.target_x = px;
                st.target_y = py;
                st.pressing = true;
                st.dragging_string = true;
                st.drag_moved = false;
                st.drag_start_y = py;
                st.action = IntroAction::Idle;
                matter_string_start_drag(px, py);
            }
            if let Some(act) = pending_action.get_untracked() {
                pending_action.set(None);
                if matches!(act, IntroAction::PullingString { .. }) {
                    matter_string_trigger_pull();
                }
                // Interrupt any playing animation immediately!
                st.action = act;
            }

            let mut string_path = String::new();
            let mut handle_x = (st.vw * 0.64).max(st.vw * 0.36 + 160.0);
            let mut handle_y = (st.vh * 0.44).max(210.0);
            let mut handle_angle = 0.0;
            let mut tension = 0.0;
            if cur_page == IntroPage::MeetDave {
                let arr = matter_string_step(dt * 1000.0);
                let len = arr.length() as usize;
                if len >= 9 {
                    let node_floats = len - 5;
                    let mut pts = Vec::with_capacity(node_floats / 2);
                    for i in (0..node_floats).step_by(2) {
                        let px = arr.get(i as u32).as_f64().unwrap_or(handle_x);
                        let py = arr.get((i + 1) as u32).as_f64().unwrap_or(0.0);
                        pts.push((px, py));
                    }
                    if pts.len() >= 2 {
                        string_path.push_str(&format!("M {:.1} {:.1}", pts[0].0, pts[0].1));
                        for i in 1..(pts.len() - 1) {
                            let mx = (pts[i].0 + pts[i + 1].0) * 0.5;
                            let my = (pts[i].1 + pts[i + 1].1) * 0.5;
                            string_path.push_str(&format!(
                                " Q {:.1} {:.1} {:.1} {:.1}",
                                pts[i].0, pts[i].1, mx, my
                            ));
                        }
                        let last = pts[pts.len() - 1];
                        string_path.push_str(&format!(" L {:.1} {:.1}", last.0, last.1));
                    }
                    handle_x = arr.get((len - 5) as u32).as_f64().unwrap_or(handle_x);
                    handle_y = arr.get((len - 4) as u32).as_f64().unwrap_or(handle_y);
                    handle_angle = arr.get((len - 3) as u32).as_f64().unwrap_or(0.0);
                    tension = arr.get((len - 2) as u32).as_f64().unwrap_or(0.0);
                }
            }

            let bulb_x = (st.vw - 74.0).max(120.0);

            // Visual accompaniment only — primary state changes already happened immediately on pointerdown!
            let mut override_target: Option<(f64, f64)> = None;
            let mut action_pressing = false;
            match st.action {
                IntroAction::Idle => {}
                IntroAction::SwitchingBulb { mut elapsed } => {
                    elapsed += dt;
                    override_target = Some((bulb_x, 86.0));
                    if elapsed < 0.16 {
                        action_pressing = true;
                    }
                    st.action = if elapsed >= 0.28 {
                        IntroAction::Idle
                    } else {
                        IntroAction::SwitchingBulb { elapsed }
                    };
                }
                IntroAction::PullingString { mut elapsed, mut lifted } => {
                    elapsed += dt;
                    override_target = Some((handle_x, handle_y + 12.0));
                    action_pressing = elapsed < 0.24;
                    if elapsed >= 0.18 && !lifted {
                        lifted = true;
                        page.set(IntroPage::CardDeck);
                    }
                    st.action = if elapsed >= 0.55 {
                        IntroAction::Idle
                    } else {
                        IntroAction::PullingString { elapsed, lifted }
                    };
                }
                IntroAction::PressingDeck { mut elapsed } => {
                    elapsed += dt;
                    let cx = st.vw * 0.5;
                    let cy = st.vh * 0.48;
                    if reduced_motion {
                        deck_dipping.set(false);
                        is_spreading.set(false);
                        fan_settled.set(true);
                        page.set(IntroPage::FiveCards);
                        st.action = IntroAction::Idle;
                    } else if elapsed < 0.15 {
                        // Dave presses (150ms) and the deck dips
                        action_pressing = true;
                        override_target = Some((cx, cy));
                        st.action = IntroAction::PressingDeck { elapsed };
                    } else {
                        if deck_dipping.get_untracked() {
                            deck_dipping.set(false);
                            is_spreading.set(true);
                            active_card.set(None);
                            page.set(IntroPage::FiveCards);
                        }
                        // Sweep arm across the fan during the 1.45s spread (1.6s total)
                        let sweep_t = ((elapsed - 0.15) / 1.15).clamp(0.0, 1.0);
                        let sx = (cx - 190.0) + 380.0 * ease_out_cubic(sweep_t);
                        let sy = cy + (sweep_t * std::f64::consts::PI).sin() * -42.0;
                        override_target = Some((sx, sy));
                        if elapsed >= 1.60 {
                            is_spreading.set(false);
                            fan_settled.set(true);
                            st.action = IntroAction::Idle;
                        } else {
                            st.action = IntroAction::PressingDeck { elapsed };
                        }
                    }
                }
                IntroAction::TappingCard { idx, mut elapsed } => {
                    elapsed += dt;
                    let fan_x = st.vw * 0.5 + (idx as f64 - 2.0) * 86.0;
                    let fan_y = st.vh * 0.52;
                    if elapsed < 0.18 {
                        override_target = Some((fan_x, fan_y));
                    }
                    if elapsed < 0.12 {
                        action_pressing = true;
                    }
                    st.action = if elapsed >= 0.22 {
                        IntroAction::Idle
                    } else {
                        IntroAction::TappingCard { idx, elapsed }
                    };
                }
                IntroAction::ReturningToDeck { mut elapsed, mut done } => {
                    elapsed += dt;
                    override_target = Some((st.vw - 74.0, st.vh - 68.0));
                    if reduced_motion {
                        if !done {
                            is_gathering.set(false);
                            cards_to_box.set(false);
                            box_stage.set(0);
                            is_spreading.set(false);
                            fan_settled.set(false);
                            active_card.set(None);
                            hovered_card.set(None);
                            page.set(IntroPage::CardDeck);
                        }
                        st.action = IntroAction::Idle;
                    } else {
                        // Beat 1 (0..450ms): flip face down & gather into one neat stack
                        if elapsed < 0.45 {
                            if !is_gathering.get_untracked() {
                                is_gathering.set(true);
                                active_card.set(None);
                                hovered_card.set(None);
                                fan_settled.set(false);
                            }
                        } else if elapsed < 0.70 {
                            // Beat 2 (450..700ms): line-art card box pops up with lid open
                            if box_stage.get_untracked() < 1 {
                                box_stage.set(1);
                            }
                        } else if elapsed < 1.10 {
                            // Beat 3 (700..1100ms): stack slides into box & lid closes
                            if !cards_to_box.get_untracked() {
                                cards_to_box.set(true);
                            }
                            if elapsed >= 0.96 && box_stage.get_untracked() < 2 {
                                box_stage.set(2);
                            }
                        } else if elapsed < 1.40 {
                            // Beat 4 (1100..1400ms): box shrinks back into corner icon
                            if box_stage.get_untracked() < 3 {
                                box_stage.set(3);
                            }
                        } else if !done {
                            done = true;
                            is_gathering.set(false);
                            cards_to_box.set(false);
                            box_stage.set(0);
                            is_spreading.set(false);
                            fan_settled.set(false);
                            page.set(IntroPage::CardDeck);
                        }
                        st.action = if elapsed >= 1.42 {
                            IntroAction::Idle
                        } else {
                            IntroAction::ReturningToDeck { elapsed, done }
                        };
                    }
                }
                IntroAction::ReturningToMeetDave { mut elapsed, mut done } => {
                    elapsed += dt;
                    override_target = Some((st.vw - 74.0, st.vh - 68.0));
                    if elapsed >= 0.12 && !done {
                        done = true;
                        let sx = (st.vw * 0.64).max(st.vw * 0.36 + 160.0);
                        let sy = (st.vh * 0.44).max(210.0);
                        matter_string_init(sx, sy);
                        page.set(IntroPage::MeetDave);
                    }
                    st.action = if elapsed >= 0.32 {
                        IntroAction::Idle
                    } else {
                        IntroAction::ReturningToMeetDave { elapsed, done }
                    };
                }
            }

            let open_scale = (st.vh * 0.85 / 390.0).min(st.vw * 0.90 / 280.0).max(0.85);
            let open_card_idx = if cur_page == IntroPage::FiveCards {
                active_card.get_untracked()
            } else {
                None
            };
            let has_open_card = open_card_idx.is_some();

            // Fingertip follows the pointer everywhere, including over the open card, buttons, and links
            let (aim_x, aim_y) = if st.dragging_string {
                (handle_x, handle_y + 14.0)
            } else {
                override_target.unwrap_or((st.target_x, st.target_y))
            };

            let moved = (aim_x - st.last_move_x).hypot(aim_y - st.last_move_y);
            if moved > 1.5 {
                st.still_secs = 0.0;
                st.last_move_x = aim_x;
                st.last_move_y = aim_y;
            } else {
                st.still_secs += dt;
            }

            if reduced_motion {
                st.smooth_x = aim_x;
                st.smooth_y = aim_y;
            } else {
                // Direct, responsive pointer tracking with very light smoothing
                let stiffness = 1400.0;
                let damping = 74.0;
                let ax = (aim_x - st.smooth_x) * stiffness - st.vel_x * damping;
                let ay = (aim_y - st.smooth_y) * stiffness - st.vel_y * damping;
                st.vel_x += ax * dt;
                st.vel_y += ay * dt;
                st.smooth_x += st.vel_x * dt;
                st.smooth_y += st.vel_y * dt;
            }

            // Walk sideways to reach targets; on FiveCards map Dave's X directly to the clicked card side
            let walk_in_done = st.elapsed_secs >= 1.1 || reduced_motion;
            let mut desired_body_x = if !walk_in_done {
                (st.vw * 0.36).clamp(130.0, (st.vw - 260.0).max(130.0))
            } else if let Some(idx) = open_card_idx {
                let min_x = 64.0;
                let max_x = (st.vw - 64.0).max(64.0);
                match idx {
                    0 | 1 => (st.vw * 0.5 - 140.0 * open_scale - 72.0).clamp(min_x, (st.vw * 0.25).max(min_x)),
                    2 => st.vw * 0.5,
                    _ => (st.vw * 0.5 + 140.0 * open_scale + 72.0).clamp((st.vw * 0.75).min(max_x), max_x),
                }
            } else if cur_page == IntroPage::FiveCards {
                st.vw * 0.5
            } else if (st.smooth_x - st.body_x).abs() > 115.0 {
                let offset = if st.smooth_x >= st.body_x { -100.0 } else { 100.0 };
                (st.smooth_x + offset).clamp(80.0, (st.vw - 80.0).max(80.0))
            } else {
                st.body_x
            };

            if cur_page == IntroPage::MeetDave && !walk_in_done {
                desired_body_x = (st.vw * 0.36).clamp(130.0, (st.vw - 260.0).max(130.0));
            }

            if reduced_motion {
                st.body_x = desired_body_x;
                st.body_vx = 0.0;
            } else {
                let b_stiff = 130.0;
                let b_damp = 20.0;
                let bax = (desired_body_x - st.body_x) * b_stiff - st.body_vx * b_damp;
                st.body_vx += bax * dt;
                st.body_x += st.body_vx * dt;
            }

            let speed = st.body_vx.abs();
            let is_running = !reduced_motion && speed > 22.0;
            if is_running {
                st.run_phase += dt * (speed * 0.055).clamp(6.0, 18.0);
                st.facing_right = st.body_vx >= 0.0;
            } else {
                st.facing_right = st.smooth_x >= st.body_x;
            }

            let breath = if reduced_motion || is_running {
                0.0
            } else {
                let amp = (st.still_secs * 1.4).min(1.0) * 3.0;
                (st.elapsed_secs * 2.3).sin() * amp
            };
            let blink_cycle = st.elapsed_secs % 3.6;
            let blink = !reduced_motion && st.still_secs > 0.25 && blink_cycle > 3.42;

            let dir = if st.facing_right { 1.0 } else { -1.0 };
            let lean = if is_running {
                (st.body_vx * 0.032).clamp(-14.0, 14.0)
            } else {
                0.0
            };
            let run_bob = if is_running {
                st.run_phase.sin().abs() * -8.0
            } else {
                0.0
            };

            let hip_x = st.body_x;
            let hip_y = st.vh - 56.0 + run_bob - breath * 0.3;
            let shoulder_x = hip_x + lean;
            let shoulder_y = hip_y - 46.0 + breath;
            let head_x = shoulder_x + lean * 0.25;
            let head_y = shoulder_y - 24.0;

            let (l_knee_x, l_knee_y, l_foot_x, l_foot_y, r_knee_x, r_knee_y, r_foot_x, r_foot_y) =
                if is_running {
                    let s = st.run_phase.sin();
                    let c = st.run_phase.cos();
                    let l_kx = hip_x + s * 18.0 * dir + 6.0 * dir;
                    let l_ky = hip_y + 22.0 - c.max(0.0) * 10.0;
                    let l_fx = l_kx - 10.0 * dir + s * 16.0 * dir;
                    let l_fy = hip_y + 48.0 - c.max(0.0) * 14.0;

                    let r_kx = hip_x - s * 18.0 * dir + 6.0 * dir;
                    let r_ky = hip_y + 22.0 - (-c).max(0.0) * 10.0;
                    let r_fx = r_kx - 10.0 * dir - s * 16.0 * dir;
                    let r_fy = hip_y + 48.0 - (-c).max(0.0) * 14.0;
                    (l_kx, l_ky, l_fx, l_fy, r_kx, r_ky, r_fx, r_fy)
                } else {
                    (
                        hip_x - 14.0,
                        hip_y + 24.0,
                        hip_x - 20.0,
                        hip_y + 50.0,
                        hip_x + 14.0,
                        hip_y + 24.0,
                        hip_x + 20.0,
                        hip_y + 50.0,
                    )
                };

            let reach_right = st.smooth_x >= shoulder_x;
            let reach_sign = if reach_right { 1.0 } else { -1.0 };

            let wave_blend = if reduced_motion || cur_page != IntroPage::MeetDave {
                0.0
            } else if st.elapsed_secs < 0.8 {
                0.0
            } else if st.elapsed_secs < 1.2 {
                (st.elapsed_secs - 0.8) / 0.4
            } else if st.elapsed_secs < 2.5 {
                1.0
            } else if st.elapsed_secs < 3.0 {
                1.0 - (st.elapsed_secs - 2.5) / 0.5
            } else {
                0.0
            };
            let off_sign = -reach_sign;
            let off_pump = if is_running {
                st.run_phase.sin() * 18.0 * off_sign
            } else {
                0.0
            };
            let rest_off_ex = shoulder_x + off_sign * 22.0 + off_pump * 0.5;
            let rest_off_ey = shoulder_y + 20.0;
            let rest_off_hx = shoulder_x + off_sign * 28.0 + off_pump;
            let rest_off_hy = shoulder_y + 42.0 - off_pump.abs() * 0.3;

            let wave_osc = (st.elapsed_secs * 10.0).sin();
            let wave_ex = shoulder_x + off_sign * 26.0;
            let wave_ey = shoulder_y - 12.0;
            let wave_hx = shoulder_x + off_sign * 42.0 + wave_osc * 14.0;
            let wave_hy = shoulder_y - 42.0 + wave_osc.abs() * 4.0;

            let off_ex = rest_off_ex + (wave_ex - rest_off_ex) * wave_blend;
            let off_ey = rest_off_ey + (wave_ey - rest_off_ey) * wave_blend;
            let off_hx = rest_off_hx + (wave_hx - rest_off_hx) * wave_blend;
            let off_hy = rest_off_hy + (wave_hy - rest_off_hy) * wave_blend;

            // Reaching arm: clamped 2-bone IK routing clear of Dave's head
            let fx = st.smooth_x;
            let fy = st.smooth_y;
            let sdx = fx - shoulder_x;
            let sdy = fy - shoulder_y;
            let sdist = sdx.hypot(sdy).max(1.0);
            let wrist_target_x = fx - (sdx / sdist) * 46.0;
            let wrist_target_y = fy - (sdy / sdist) * 46.0;

            let bend_sign = if reach_right { 1.0 } else { -1.0 };
            let (elbow_x, elbow_y, wrist_x, wrist_y) = solve_two_bone_ik_safe(
                shoulder_x,
                shoulder_y,
                head_x,
                head_y,
                wrist_target_x,
                wrist_target_y,
                92.0,
                88.0,
                bend_sign,
            );

            let hand_angle_deg = (fy - wrist_y).atan2(fx - wrist_x).to_degrees() + 90.0;
            let hand_flip_x = if reach_right { 1.0 } else { -1.0 };
            let base_scale = if st.over_interactive { 0.78 } else { 1.0 };
            let scale = if st.pressing || action_pressing { base_scale * 0.88 } else { base_scale };

            // Fade Dave's arm to 30% while over an open card
            let arm_op = if has_open_card { "0.30" } else { "1" };
            set_attr(&arm_halo_group_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", arm_op);
            set_attr(&arm_ink_group_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", arm_op);

            let bubble_opacity = if reduced_motion {
                1.0
            } else {
                ((st.elapsed_secs - 0.85) / 0.45).clamp(0.0, 1.0)
            };
            let fade_opacity = if reduced_motion {
                1.0
            } else {
                (st.elapsed_secs / 0.3).clamp(0.0, 1.0)
            };

            if let Some(el) = rig_group_ref.get_untracked() {
                let _ = el.set_attribute("opacity", &format!("{fade_opacity:.2}"));
            }
            set_attr(
                &leg_l_ref.get_untracked().map(|e| e.unchecked_into()),
                "d",
                &format!("M {hip_x:.1} {hip_y:.1} L {l_knee_x:.1} {l_knee_y:.1} L {l_foot_x:.1} {l_foot_y:.1}"),
            );
            set_attr(
                &leg_r_ref.get_untracked().map(|e| e.unchecked_into()),
                "d",
                &format!("M {hip_x:.1} {hip_y:.1} L {r_knee_x:.1} {r_knee_y:.1} L {r_foot_x:.1} {r_foot_y:.1}"),
            );
            if let Some(t) = torso_ref.get_untracked() {
                let e: &web_sys::Element = t.as_ref();
                let _ = e.set_attribute("x1", &format!("{shoulder_x:.1}"));
                let _ = e.set_attribute("y1", &format!("{shoulder_y:.1}"));
                let _ = e.set_attribute("x2", &format!("{hip_x:.1}"));
                let _ = e.set_attribute("y2", &format!("{hip_y:.1}"));
            }
            set_attr(
                &off_arm_ref.get_untracked().map(|e| e.unchecked_into()),
                "d",
                &format!("M {shoulder_x:.1} {shoulder_y:.1} L {off_ex:.1} {off_ey:.1} L {off_hx:.1} {off_hy:.1}"),
            );
            if let Some(hc) = head_circle_ref.get_untracked() {
                let e: &web_sys::Element = hc.as_ref();
                let _ = e.set_attribute("cx", &format!("{head_x:.1}"));
                let _ = e.set_attribute("cy", &format!("{head_y:.1}"));
            }
            if let Some(eo) = eyes_open_ref.get_untracked() {
                let e: &web_sys::Element = eo.as_ref();
                let _ = e.set_attribute("transform", &format!("translate({head_x:.1}, {head_y:.1})"));
                let _ = e.set_attribute("opacity", if blink { "0" } else { "1" });
            }
            if let Some(ec) = eyes_closed_ref.get_untracked() {
                let e: &web_sys::Element = ec.as_ref();
                let _ = e.set_attribute("transform", &format!("translate({head_x:.1}, {head_y:.1})"));
                let _ = e.set_attribute("opacity", if blink { "1" } else { "0" });
            }

            // Update both ink arm and contrast halo arm
            for arm_el in [upper_arm_ref.get_untracked(), upper_arm_halo_ref.get_untracked()].into_iter().flatten() {
                let e: &web_sys::Element = arm_el.as_ref();
                let _ = e.set_attribute("x1", &format!("{shoulder_x:.1}"));
                let _ = e.set_attribute("y1", &format!("{shoulder_y:.1}"));
                let _ = e.set_attribute("x2", &format!("{elbow_x:.1}"));
                let _ = e.set_attribute("y2", &format!("{elbow_y:.1}"));
            }
            for fa_el in [forearm_ref.get_untracked(), forearm_halo_ref.get_untracked()].into_iter().flatten() {
                let e: &web_sys::Element = fa_el.as_ref();
                let _ = e.set_attribute("x1", &format!("{elbow_x:.1}"));
                let _ = e.set_attribute("y1", &format!("{elbow_y:.1}"));
                let _ = e.set_attribute("x2", &format!("{wrist_x:.1}"));
                let _ = e.set_attribute("y2", &format!("{wrist_y:.1}"));
            }

            let tdx = wrist_target_x - wrist_x;
            let tdy = wrist_target_y - wrist_y;
            let tdist = tdx.hypot(tdy);
            let (tether_d, tether_op) = if tdist < 2.0 {
                (format!("M {wrist_x:.1} {wrist_y:.1}"), "0")
            } else {
                let fdx = wrist_x - elbow_x;
                let fdy = wrist_y - elbow_y;
                let flen = fdx.hypot(fdy).max(1.0);
                let ctrl_len = (tdist * 0.42).min(120.0);
                let cx = wrist_x + (fdx / flen) * ctrl_len;
                let cy = wrist_y + (fdy / flen) * ctrl_len;
                (
                    format!("M {wrist_x:.1} {wrist_y:.1} Q {cx:.1} {cy:.1} {wrist_target_x:.1} {wrist_target_y:.1}"),
                    "1",
                )
            };
            for te_el in [tether_ref.get_untracked(), tether_halo_ref.get_untracked()].into_iter().flatten() {
                let e: &web_sys::Element = te_el.as_ref();
                let _ = e.set_attribute("d", &tether_d);
                let _ = e.set_attribute("opacity", tether_op);
            }

            if let Some(hg) = hand_group_ref.get_untracked() {
                let e: &web_sys::Element = hg.as_ref();
                let _ = e.set_attribute(
                    "transform",
                    &format!("translate({fx:.1}, {fy:.1}) rotate({hand_angle_deg:.1}) scale({hand_flip_x:.0}, 1) scale({scale:.2})"),
                );
            }

            if cur_page == IntroPage::MeetDave {
                let rope_w = 3.0 - tension * 0.65;
                if let Some(sp) = string_path_ref.get_untracked() {
                    let e: &web_sys::Element = sp.as_ref();
                    let _ = e.set_attribute("d", &string_path);
                    let _ = e.set_attribute("stroke-width", &format!("{rope_w:.2}"));
                }
                set_attr(&string_twist_ref.get_untracked().map(|e| e.unchecked_into()), "d", &string_path);
                set_attr(
                    &string_handle_ref.get_untracked().map(|e| e.unchecked_into()),
                    "transform",
                    &format!("translate({handle_x:.1}, {handle_y:.1}) rotate({handle_angle:.1})"),
                );
                if let Some(bg) = bubble_group_ref.get_untracked() {
                    let e: &web_sys::Element = bg.as_ref();
                    let _ = e.set_attribute("transform", &format!("translate({:.1}, {:.1})", head_x - 10.0, head_y - 96.0));
                    let _ = e.set_attribute("opacity", &format!("{bubble_opacity:.2}"));
                }
            }

            set_attr(
                &bulb_group_ref.get_untracked().map(|e| e.unchecked_into()),
                "transform",
                &format!("translate({bulb_x:.1}, 0)"),
            );
            set_attr(
                &deck_box_ref.get_untracked().map(|e| e.unchecked_into()),
                "transform",
                &format!("translate({:.1}, {:.1})", st.vw - 74.0, st.vh - 68.0),
            );

            // Anchor upright thought cloud directly inside Dave's coordinate group above his head top-center
            if let Some(chg) = cloud_hint_group_ref.get_untracked() {
                let e: &web_sys::Element = chg.as_ref();
                let anchor_x = head_x;
                let anchor_y = head_y - 16.0;
                let _ = e.set_attribute("transform", &format!("translate({anchor_x:.1}, {anchor_y:.1})"));

                let toward_center: f64 = if head_x < st.vw * 0.45 {
                    18.0
                } else if head_x > st.vw * 0.55 {
                    -18.0
                } else {
                    0.0
                };
                let min_shift = 102.0 - anchor_x;
                let max_shift = (st.vw - 102.0 - anchor_x).max(min_shift);
                let shift_x = toward_center.clamp(min_shift, max_shift);
                let shift_y = (114.0 - anchor_y).max(0.0);

                if let Some(cb) = cloud_body_ref.get_untracked() {
                    let be: &web_sys::Element = cb.as_ref();
                    let _ = be.set_attribute("transform", &format!("translate({shift_x:.1}, {shift_y:.1})"));
                }
                if let Some(d1) = cloud_dot1_ref.get_untracked() {
                    let de: &web_sys::Element = d1.as_ref();
                    let _ = de.set_attribute("cx", &format!("{:.1}", shift_x * 0.14));
                    let _ = de.set_attribute("cy", &format!("{:.1}", shift_y * 0.15 - 9.0));
                }
                if let Some(d2) = cloud_dot2_ref.get_untracked() {
                    let de: &web_sys::Element = d2.as_ref();
                    let _ = de.set_attribute("cx", &format!("{:.1}", shift_x * 0.44));
                    let _ = de.set_attribute("cy", &format!("{:.1}", shift_y * 0.45 - 21.0));
                }
                if let Some(d3) = cloud_dot3_ref.get_untracked() {
                    let de: &web_sys::Element = d3.as_ref();
                    let _ = de.set_attribute("cx", &format!("{:.1}", shift_x * 0.74));
                    let _ = de.set_attribute("cy", &format!("{:.1}", shift_y * 0.78 - 34.0));
                }
            }

            // Update Spot-UV pointer light & open-card 85% viewport scale
            if cur_page != IntroPage::MeetDave {
                if let Some(stage_el) = stage_ref.get_untracked() {
                    let uv_x = st.smooth_x - (st.vw * 0.5 - 140.0);
                    let uv_y = st.smooth_y - (st.vh * 0.5 - 195.0);
                    let style = web_sys::HtmlElement::style(&stage_el);
                    let _ = style.set_property("--uv-x", &format!("{uv_x:.1}px"));
                    let _ = style.set_property("--uv-y", &format!("{uv_y:.1}px"));
                    let _ = style.set_property("--open-scale", &format!("{open_scale:.3}"));
                }
            }

            if let Some(win) = web_sys::window() {
                if let Some(cb) = raf_cb_inner.borrow().as_ref() {
                    let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
                }
            }
        }) as Box<dyn FnMut(f64)>));

        if let Some(win) = web_sys::window() {
            if let Some(cb) = raf_cb.borrow().as_ref() {
                let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }

        on_cleanup(move || {
            alive_cleanup.store(false, Ordering::Relaxed);
            matter_string_destroy();
        });
    });

    let anim_move = anim.clone();
    let anim_down = anim.clone();
    let anim_up = anim.clone();
    let anim_cancel = anim.clone();

    let on_deck_press = Callback::new(move |_| {
        if page.get_untracked() != IntroPage::CardDeck {
            return;
        }
        fan_settled.set(false);
        active_card.set(None);
        if reduced_motion {
            fan_settled.set(true);
            page.set(IntroPage::FiveCards);
        } else {
            deck_dipping.set(true);
            pending_action.set(Some(IntroAction::PressingDeck { elapsed: 0.0 }));
        }
    });

    let on_slot_press = Callback::new(move |idx: usize| {
        if active_card.get_untracked() == Some(idx) {
            trigger_enter.run(idx == 4);
            return;
        }
        // Flip immediately on pointerdown (<100ms); Dave taps at the same time
        active_card.set(Some(idx));
        pending_action.set(Some(IntroAction::TappingCard { idx, elapsed: 0.0 }));
    });

    let init_vb = format!("0 0 {init_vw:.0} {init_vh:.0}");
    let init_bulb_x = (init_vw - 74.0).max(120.0);

    view! {
        <div
            node_ref=stage_ref
            class=move || {
                let mut cls = "story-stage story-stage--deck".to_string();
                if debug_mode {
                    cls.push_str(" is-debug");
                }
                cls
            }
            on:pointermove=move |ev: leptos::ev::PointerEvent| {
                let px = ev.client_x() as f64;
                let py = ev.client_y() as f64;
                let over_btn = ev
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                    .and_then(|el| el.closest("a, button").ok().flatten())
                    .is_some();
                let mut st = anim_move.borrow_mut();
                st.target_x = px;
                st.target_y = py;
                st.over_interactive = over_btn;
                if st.dragging_string {
                    if (py - st.drag_start_y).abs() > 6.0 {
                        st.drag_moved = true;
                    }
                    matter_string_move_drag(px, py);
                }
            }
            on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                ev.stop_propagation();
                let mut st = anim_down.borrow_mut();
                st.target_x = ev.client_x() as f64;
                st.target_y = ev.client_y() as f64;
                if ev.pointer_type() == "touch" {
                    st.smooth_x = st.target_x;
                    st.smooth_y = st.vh + 40.0;
                }
                st.pressing = true;
            }
            on:pointerup=move |_| {
                let mut st = anim_up.borrow_mut();
                st.pressing = false;
                if st.dragging_string {
                    st.dragging_string = false;
                    let pulled_far = matter_string_end_drag();
                    let was_click = !st.drag_moved;
                    if pulled_far || was_click {
                        matter_string_trigger_pull();
                        st.action = IntroAction::PullingString {
                            elapsed: 0.0,
                            lifted: false,
                        };
                    }
                }
            }
            on:pointercancel=move |_| {
                let mut st = anim_cancel.borrow_mut();
                st.pressing = false;
                if st.dragging_string {
                    st.dragging_string = false;
                    let _ = matter_string_end_drag();
                }
            }
        >
            // UNIFIED PAGE 2 (DECK) + PAGE 3 (FIVE CARDS): same 5 card elements stay mounted for continuous spread
            <Show when=move || page.get() != IntroPage::MeetDave>
                <IntroFiveCards
                    is_deck_view=Signal::derive(move || page.get() == IntroPage::CardDeck)
                    deck_dipping=deck_dipping
                    is_spreading=is_spreading
                    is_gathering=is_gathering
                    fan_settled=fan_settled
                    debug_mode=debug_mode
                    active_card=active_card
                    hovered_card=hovered_card
                    cards_to_box=cards_to_box
                    entering_world=entering_world
                    on_deck_press=on_deck_press
                    on_slot_press=on_slot_press
                    on_enter_world=trigger_enter
                />
            </Show>

            // STEP 3: ANIMATED LINE-ART CARD BOX POPUP (transform + opacity only)
            <svg
                class=move || {
                    match box_stage.get() {
                        1 | 2 => "deck-box-popup is-open",
                        3 => "deck-box-popup is-shrinking",
                        _ => "deck-box-popup",
                    }
                }
                viewBox="0 0 140 120"
                fill="none"
                aria-hidden="true"
            >
                <g stroke="var(--text-primary)" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
                    <rect x="24" y="36" width="92" height="66" rx="8" fill="var(--bg-void)" />
                    <path d="M 36 58 L 104 58" stroke-width="2" opacity="0.45" />
                    <g class=move || { if box_stage.get() >= 2 { "deck-box-lid is-closed" } else { "deck-box-lid" } }>
                        <path d="M 24 36 L 34 22 L 106 22 L 116 36 Z" fill="var(--bg-void)" />
                    </g>
                </g>
            </svg>

            // PAGE 1 BLIND
            <div
                class=move || {
                    let mut cls = "story-stage story-stage--deck intro-blind".to_string();
                    if debug_mode {
                        cls.push_str(" intro-blind--debug");
                    }
                    if page.get() != IntroPage::MeetDave {
                        cls.push_str(" is-lifted");
                    }
                    cls
                }
                style="z-index: 112;"
            >
                <svg
                    node_ref=blind_svg_ref
                    class="stickman-overlay"
                    style="pointer-events: none;"
                    viewBox=init_vb.clone()
                    fill="none"
                >
                    <g stroke="var(--text-primary)" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
                        <g class="intro-pull-string">
                            <path node_ref=string_path_ref d="M 820 0 L 820 340" />
                            <path
                                node_ref=string_twist_ref
                                d="M 820 0 L 820 340"
                                stroke-width="1.2"
                                stroke-dasharray="4 6"
                                opacity="0.28"
                            />
                            <g
                                node_ref=string_handle_ref
                                class="intro-interactive"
                                style="pointer-events: auto;"
                                transform="translate(820, 340)"
                                tabindex="0"
                                role="button"
                                aria-label="Pull string to open card deck"
                                on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                                    ev.stop_propagation();
                                    pending_drag.set(Some((ev.client_x() as f64, ev.client_y() as f64)));
                                }
                                on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                                    if ev.key() == "Enter" || ev.key() == " " {
                                        ev.prevent_default();
                                        pending_action.set(Some(IntroAction::PullingString {
                                            elapsed: 0.0,
                                            lifted: false,
                                        }));
                                    }
                                }
                            >
                                <circle cx="0" cy="-3" r="4" fill="var(--bg-void)" />
                                <rect x="-46" y="-2" width="92" height="36" rx="18" fill="var(--bg-void)" />
                                <text
                                    x="0"
                                    y="21"
                                    text-anchor="middle"
                                    fill="var(--text-primary)"
                                    stroke="none"
                                    style="font-family: var(--font-mono); font-size: 13px; font-weight: 600;"
                                >
                                    "Pull me"
                                </text>
                            </g>
                        </g>

                        <g node_ref=bubble_group_ref class="dave-speech-bubble" opacity="0">
                            <path
                                d="M -78 0 C -78 -24 92 -24 92 12 C 92 42 48 42 18 40 L 6 56 L -2 40 C -78 42 -78 24 -78 0 Z"
                                fill="var(--bg-void)"
                            />
                            <text
                                x="7"
                                y="17"
                                text-anchor="middle"
                                fill="var(--text-primary)"
                                stroke="none"
                                style="font-family: var(--font-sans); font-size: 15px; font-weight: 600;"
                            >
                                "Hi, I'm Debansu."
                            </text>
                        </g>
                    </g>
                </svg>
            </div>

            // PERSISTENT BULB & DECK BOX (instant pointerdown reactions)
            <svg
                node_ref=ctrl_svg_ref
                class="stickman-overlay"
                style="z-index: 150; pointer-events: none;"
                viewBox=init_vb.clone()
                fill="none"
            >
                <g stroke="var(--text-primary)" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
                    <g
                        node_ref=bulb_group_ref
                        class="intro-bulb intro-interactive"
                        style="pointer-events: auto;"
                        transform=format!("translate({init_bulb_x:.1}, 0)")
                        tabindex="0"
                        role="button"
                        aria-label="Toggle light mode"
                        on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                            ev.stop_propagation();
                            on_toggle_theme.run(());
                            pending_action.set(Some(IntroAction::SwitchingBulb { elapsed: 0.0 }));
                        }
                        on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                            if ev.key() == "Enter" || ev.key() == " " {
                                ev.prevent_default();
                                on_toggle_theme.run(());
                                pending_action.set(Some(IntroAction::SwitchingBulb { elapsed: 0.0 }));
                            }
                        }
                    >
                        <rect x="-36" y="0" width="72" height="120" fill="transparent" stroke="none" />
                        <line x1="0" y1="0" x2="0" y2="48" />
                        <rect x="-7" y="48" width="14" height="10" rx="2" fill="var(--bg-void)" />
                        <path
                            d="M -7 58 C -16 58 -14 74 -10 82 C -6 89 -4 92 0 92 C 4 92 6 89 10 82 C 14 74 16 58 7 58 Z"
                            fill="var(--bg-void)"
                        />
                        <g
                            class=move || if is_light.get() { "bulb-rays" } else { "bulb-rays is-off" }
                            stroke-width="2.4"
                            style="transform-origin: 0px 78px;"
                        >
                            <line x1="-24" y1="74" x2="-34" y2="70" />
                            <line x1="24" y1="74" x2="34" y2="70" />
                            <line x1="-20" y1="94" x2="-29" y2="101" />
                            <line x1="20" y1="94" x2="29" y2="101" />
                            <line x1="0" y1="102" x2="0" y2="114" />
                        </g>
                    </g>

                    <g
                        node_ref=deck_box_ref
                        class="intro-deck-box intro-interactive"
                        style=move || {
                            if page.get() == IntroPage::MeetDave {
                                "pointer-events: none; opacity: 0;"
                            } else {
                                "pointer-events: auto; opacity: 1;"
                            }
                        }
                        transform=format!("translate({:.1}, {:.1})", init_vw - 74.0, init_vh - 68.0)
                        tabindex="0"
                        role="button"
                        aria-label="Go back one page"
                        on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                            ev.stop_propagation();
                            if box_stage.get_untracked() != 0 || is_gathering.get_untracked() || is_spreading.get_untracked() {
                                return;
                            }
                            match page.get_untracked() {
                                IntroPage::FiveCards => {
                                    pending_action.set(Some(IntroAction::ReturningToDeck {
                                        elapsed: 0.0,
                                        done: false,
                                    }));
                                }
                                IntroPage::CardDeck => {
                                    pending_action.set(Some(IntroAction::ReturningToMeetDave {
                                        elapsed: 0.0,
                                        done: false,
                                    }));
                                }
                                IntroPage::MeetDave => {}
                            }
                        }
                        on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                            if ev.key() == "Enter" || ev.key() == " " {
                                ev.prevent_default();
                                if box_stage.get_untracked() != 0 || is_gathering.get_untracked() || is_spreading.get_untracked() {
                                    return;
                                }
                                match page.get_untracked() {
                                    IntroPage::FiveCards => {
                                        pending_action.set(Some(IntroAction::ReturningToDeck {
                                            elapsed: 0.0,
                                            done: false,
                                        }));
                                    }
                                    IntroPage::CardDeck => {
                                        pending_action.set(Some(IntroAction::ReturningToMeetDave {
                                            elapsed: 0.0,
                                            done: false,
                                        }));
                                    }
                                    IntroPage::MeetDave => {}
                                }
                            }
                        }
                    >
                        <rect x="-32" y="-32" width="64" height="64" fill="transparent" stroke="none" />
                        <rect x="-20" y="-16" width="40" height="32" rx="4" fill="var(--bg-void)" />
                        <path d="M -14 -16 L -6 -26 L 14 -22" />
                        <line x1="-10" y1="0" x2="10" y2="0" stroke-width="2.4" />
                        <path d="M -5 -5 L -10 0 L -5 5" stroke-width="2.4" />
                    </g>
                </g>
            </svg>

            // PERSISTENT DAVE SVG RIG (pointer-events: none on every child + contrast halo over black cards!)
            <svg
                node_ref=rig_svg_ref
                class="stickman-overlay"
                style="z-index: 220; pointer-events: none;"
                viewBox=init_vb
                fill="none"
            >
                <g node_ref=rig_group_ref style="pointer-events: none;" stroke-linecap="round" stroke-linejoin="round" opacity="0">
                    // Monochrome thought-cloud hint mounted directly inside Dave's rig group (moves WITH him, zero flip)
                    <g
                        node_ref=cloud_hint_group_ref
                        class=move || if cloud_visible.get() { "dave-cloud-hint is-visible" } else { "dave-cloud-hint" }
                        style="pointer-events: none;"
                    >
                        <circle node_ref=cloud_dot1_ref cx="0" cy="-9" r="2.6" fill="var(--bg-void)" stroke="currentColor" stroke-width="1.8" />
                        <circle node_ref=cloud_dot2_ref cx="0" cy="-21" r="4.0" fill="var(--bg-void)" stroke="currentColor" stroke-width="2.0" />
                        <circle node_ref=cloud_dot3_ref cx="0" cy="-34" r="5.6" fill="var(--bg-void)" stroke="currentColor" stroke-width="2.0" />
                        <g node_ref=cloud_body_ref>
                            <path
                                d="M -68 -46 C -92 -46 -100 -63 -90 -77 C -92 -95 -66 -104 -42 -93 C -24 -108 24 -108 42 -93 C 66 -104 92 -95 90 -77 C 100 -63 92 -46 68 -46 Z"
                                fill="var(--bg-void)"
                                stroke="currentColor"
                                stroke-width="2.2"
                                stroke-linejoin="round"
                            />
                            <text
                                x="0"
                                y="-71"
                                text-anchor="middle"
                                dominant-baseline="central"
                                fill="currentColor"
                                stroke="none"
                                style="font-family: 'JetBrains Mono', monospace; font-size: 11.5px; font-weight: 600;"
                            >
                                {if is_touch_device { "Double-tap to enter" } else { "Double-click to enter" }}
                            </text>
                        </g>
                    </g>
                    // Light/contrast outline halo so arm & tether stay visible over black cards
                    <g node_ref=arm_halo_group_ref class="rig-halo" stroke="var(--bg-void)" stroke-width="6.5" style="pointer-events: none;">
                        <line node_ref=upper_arm_halo_ref x1="0" y1="0" x2="0" y2="0" />
                        <line node_ref=forearm_halo_ref x1="0" y1="0" x2="0" y2="0" />
                        <path node_ref=tether_halo_ref d="M 0 0" opacity="0" />
                    </g>

                    <g stroke="var(--text-primary)" stroke-width="3" style="pointer-events: none;">
                        <g class="rig-legs" style="pointer-events: none;">
                            <path node_ref=leg_l_ref d="M 0 0 L 0 0 L 0 0" />
                            <path node_ref=leg_r_ref d="M 0 0 L 0 0 L 0 0" />
                        </g>
                        <g class="rig-body" style="pointer-events: none;">
                            <line node_ref=torso_ref x1="0" y1="0" x2="0" y2="0" />
                            <path node_ref=off_arm_ref d="M 0 0 L 0 0 L 0 0" />
                        </g>
                        <g class="rig-head" style="pointer-events: none;">
                            <circle node_ref=head_circle_ref cx="0" cy="0" r="15" fill="var(--bg-void)" />
                            <g node_ref=eyes_open_ref fill="var(--text-primary)" stroke="none">
                                <circle cx="-4.5" cy="-2" r="2.0" />
                                <circle cx="4.5" cy="-2" r="2.0" />
                            </g>
                            <g node_ref=eyes_closed_ref stroke-width="2" opacity="0">
                                <line x1="-7" y1="-2" x2="-2" y2="-2" />
                                <line x1="2" y1="-2" x2="7" y2="-2" />
                            </g>
                        </g>
                        <g node_ref=arm_ink_group_ref style="pointer-events: none;">
                            <g class="rig-upper-arm" style="pointer-events: none;">
                                <line node_ref=upper_arm_ref x1="0" y1="0" x2="0" y2="0" />
                            </g>
                            <g class="rig-forearm" style="pointer-events: none;">
                                <line node_ref=forearm_ref x1="0" y1="0" x2="0" y2="0" />
                                <path node_ref=tether_ref d="M 0 0" stroke-width="2.4" opacity="0" />
                            </g>
                        </g>
                        <g node_ref=hand_group_ref class="rig-hand" style="pointer-events: none;">
                            <path
                                d="M -5 22 L -5 25 C -9 22 -14 25 -12 31 L -9 40 C -10 45 -4 48 3 48 C 11 48 16 43 16 35 L 16 25 C 16 20 11 19 10 23 L 10 20 C 10 16 5 16 5 20"
                                fill="var(--bg-void)"
                                stroke="var(--text-primary)"
                                stroke-width="2.6"
                            />
                            <g class="rig-index-finger" style="pointer-events: none;">
                                <path
                                    d="M 0 0 C -3.8 0 -5 5 -5 12 L -5 22 L 5 22 L 5 12 C 5 5 3.8 0 0 0 Z"
                                    fill="var(--bg-void)"
                                    stroke="var(--text-primary)"
                                    stroke-width="2.6"
                                />
                            </g>
                        </g>
                    </g>
                </g>
            </svg>
        </div>
    }
}
