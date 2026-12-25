use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

const RUN_SPEED_PX: f64 = 160.0;
const CLIMB_SPEED_PX: f64 = 110.0;
const IDLE_REAPPEAR_MS: i32 = 60_000;

#[derive(Clone, Debug)]
struct BarRect {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl BarRect {
    fn cx(&self) -> f64 {
        (self.left + self.right) * 0.5
    }
    fn cy(&self) -> f64 {
        (self.top + self.bottom) * 0.5
    }
}

#[derive(Clone, Debug)]
struct TravAnchor {
    dock1: BarRect,
    switch_bar: BarRect,
    gh_btn: BarRect,
    cv_btn: BarRect,
    right_bar: BarRect,
    clean_btn: BarRect,
    scripts_dock: BarRect,
    ball_x: f64,
    ball_y: f64,
    floor_y: f64,
    vw: f64,
    vh: f64,
}

impl Default for TravAnchor {
    fn default() -> Self {
        Self {
            dock1: BarRect { left: 16.0, top: 746.0, right: 224.0, bottom: 786.0 },
            switch_bar: BarRect { left: 530.0, top: 744.0, right: 750.0, bottom: 786.0 },
            gh_btn: BarRect { left: 534.0, top: 748.0, right: 640.0, bottom: 782.0 },
            cv_btn: BarRect { left: 642.0, top: 748.0, right: 746.0, bottom: 782.0 },
            right_bar: BarRect { left: 820.0, top: 742.0, right: 1264.0, bottom: 786.0 },
            clean_btn: BarRect { left: 1050.0, top: 748.0, right: 1170.0, bottom: 780.0 },
            scripts_dock: BarRect { left: 1054.0, top: 64.0, right: 1264.0, bottom: 520.0 },
            ball_x: 640.0,
            ball_y: 360.0,
            floor_y: 790.0,
            vw: 1280.0,
            vh: 800.0,
        }
    }
}

fn query_rect(doc: &web_sys::Document, sel: &str) -> Option<BarRect> {
    let el = doc.query_selector(sel).ok()??;
    let r = el.get_bounding_client_rect();
    if r.width() > 0.0 && r.height() > 0.0 {
        Some(BarRect {
            left: r.left(),
            top: r.top(),
            right: r.right(),
            bottom: r.bottom(),
        })
    } else {
        None
    }
}

fn measure_anchors(has_popover: bool, is_gh: bool) -> (TravAnchor, bool) {
    let mut a = TravAnchor::default();
    let Some(win) = web_sys::window() else {
        return (a, false);
    };
    let vw = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
    let vh = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
    a.vw = vw;
    a.vh = vh;
    a.dock1 = BarRect {
        left: 16.0,
        top: (vh - 54.0).max(160.0),
        right: 220.0,
        bottom: (vh - 14.0).max(196.0),
    };
    a.switch_bar = BarRect {
        left: (vw * 0.5 - 108.0).max(200.0),
        top: (vh - 56.0).max(160.0),
        right: (vw * 0.5 + 108.0).min(vw - 200.0).max(vw * 0.5 + 40.0),
        bottom: (vh - 14.0).max(196.0),
    };
    a.gh_btn = BarRect {
        left: a.switch_bar.left + 4.0,
        top: a.switch_bar.top,
        right: a.switch_bar.cx() - 2.0,
        bottom: a.switch_bar.bottom,
    };
    a.cv_btn = BarRect {
        left: a.switch_bar.cx() + 2.0,
        top: a.switch_bar.top,
        right: a.switch_bar.right - 4.0,
        bottom: a.switch_bar.bottom,
    };
    a.right_bar = BarRect {
        left: (vw - 440.0).max(a.switch_bar.right + 28.0),
        top: (vh - 56.0).max(160.0),
        right: (vw - 16.0).max(320.0),
        bottom: (vh - 14.0).max(196.0),
    };
    a.clean_btn = BarRect {
        left: (a.right_bar.right - 210.0).max(a.right_bar.left + 40.0),
        top: a.right_bar.top,
        right: (a.right_bar.right - 95.0).max(a.right_bar.left + 140.0),
        bottom: a.right_bar.bottom,
    };
    a.scripts_dock = BarRect {
        left: (vw - 226.0).max(120.0),
        top: 64.0,
        right: (vw - 16.0).max(220.0),
        bottom: (vh - 120.0).max(240.0),
    };
    a.ball_x = vw * 0.50;
    a.ball_y = vh * 0.45;
    a.floor_y = (vh - 6.0).max(200.0);

    let Some(doc) = win.document() else {
        return (a, false);
    };

    if let Some(r) = query_rect(&doc, ".model-dock") {
        a.dock1 = r;
    }
    if has_popover {
        if let Some(pop) = query_rect(&doc, ".model-popover") {
            a.dock1.top = pop.top;
            a.dock1.right = a.dock1.right.max(pop.right);
        }
    }

    let mut switch_ok = false;
    if let Some(r) = query_rect(&doc, ".workspace-mode-switch") {
        a.switch_bar = r;
        switch_ok = true;
    }
    if let Some(r) = query_rect(&doc, "[data-action=\"gh-btn\"]") {
        a.gh_btn = r;
    } else {
        a.gh_btn = BarRect {
            left: a.switch_bar.left + 4.0,
            top: a.switch_bar.top,
            right: a.switch_bar.cx() - 2.0,
            bottom: a.switch_bar.bottom,
        };
    }
    if let Some(r) = query_rect(&doc, "[data-action=\"cv-btn\"]") {
        a.cv_btn = r;
    } else {
        a.cv_btn = BarRect {
            left: a.switch_bar.cx() + 2.0,
            top: a.switch_bar.top,
            right: a.switch_bar.right - 4.0,
            bottom: a.switch_bar.bottom,
        };
    }

    let mut right_ok = false;
    if let Ok(Some(btn)) = doc.query_selector("[data-action=\"clean-toggle\"]") {
        let br = btn.get_bounding_client_rect();
        if br.width() > 0.0 && br.height() > 0.0 {
            a.clean_btn = BarRect {
                left: br.left(),
                top: br.top(),
                right: br.right(),
                bottom: br.bottom(),
            };
            if let Ok(Some(hud)) = btn.closest(".bottom-hud") {
                let hr = hud.get_bounding_client_rect();
                if hr.width() > 0.0 && hr.height() > 0.0 {
                    a.right_bar = BarRect {
                        left: hr.left(),
                        top: hr.top(),
                        right: hr.right(),
                        bottom: hr.bottom(),
                    };
                    a.clean_btn.top = hr.top().min(br.top());
                    right_ok = true;
                }
            } else {
                a.right_bar = BarRect {
                    left: (br.left() - 120.0).max(16.0),
                    top: br.top() - 6.0,
                    right: (br.right() + 90.0).min(vw - 12.0),
                    bottom: br.bottom() + 6.0,
                };
                right_ok = true;
            }
        }
    }

    let mut scripts_ok = false;
    if let Some(r) = query_rect(&doc, ".gh-templates-dock") {
        a.scripts_dock = r;
        scripts_ok = true;
    } else if let Some(r) = query_rect(&doc, ".gh-ribbon") {
        a.scripts_dock = BarRect {
            left: (vw - 190.0).max(110.0),
            top: r.bottom + 80.0,
            right: (vw - 16.0).max(200.0),
            bottom: (vh - 140.0).max(260.0),
        };
    }

    if let Some(r) = query_rect(&doc, "#three-bg-canvas") {
        a.ball_x = r.left + (r.right - r.left) * 0.50;
        a.ball_y = r.top + (r.bottom - r.top) * 0.45;
    }

    let max_bottom = a.dock1.bottom.max(a.switch_bar.bottom).max(a.right_bar.bottom);
    a.floor_y = (max_bottom + 2.0).clamp(180.0, vh - 4.0);

    let ready = if is_gh { switch_ok && (scripts_ok || vw < 640.0) } else { switch_ok && right_ok };
    (a, ready)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum SegKind {
    Run,
    Drop,
    Climb,
    Hop(f64),
}

#[derive(Clone, Debug)]
struct Segment {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    kind: SegKind,
    dur: f64,
}

impl Segment {
    fn new(x0: f64, y0: f64, x1: f64, y1: f64, kind: SegKind) -> Self {
        let dist = (x1 - x0).hypot(y1 - y0);
        let dur = match kind {
            SegKind::Run => (dist / RUN_SPEED_PX).max(0.06),
            SegKind::Drop | SegKind::Climb => (dist / CLIMB_SPEED_PX).max(0.06),
            SegKind::Hop(peak) => (dist.max(peak * 1.8) / RUN_SPEED_PX).max(0.32),
        };
        Self { x0, y0, x1, y1, kind, dur }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum GuidePhase {
    AIntro,
    ARunToClean,
    APointClean,
    BMoveToSwitch,
    BExplain1,
    BExplain2,
    BReactRun,
    BReactHold,
    BPaused60s,
    CEnjoyed,
    CWantMore,
    CMoveToGh,
    CPromptGh,
    DBallGuide,
    EApproachScripts,
    EClimbLedges,
    EEscalatingJumps,
    EFinalScripts,
    Finished,
}

#[derive(Clone, Copy, Debug)]
enum PoseMode {
    IdleWave,
    Run(i8),      // facing: +1 right, -1 left
    DropOrClimb,
    Jump,
    PointAt(f64, f64), // screen target (tx, ty)
}

#[derive(Clone, Debug)]
struct GuideState {
    last_seq: usize,
    last_is_gh: bool,
    active: bool,
    phase: GuidePhase,
    phase_t: f64,
    segs: Vec<Segment>,
    seg_idx: usize,
    seg_t: f64,
    cur_x: f64,
    cur_y: f64,
    reacted_to_click: bool,
    click_tx: f64,
    click_ty: f64,
    anchors_ready: bool,
    retry_count: u8,
}

impl Default for GuideState {
    fn default() -> Self {
        Self {
            last_seq: 0,
            last_is_gh: false,
            active: false,
            phase: GuidePhase::Finished,
            phase_t: 0.0,
            segs: Vec::new(),
            seg_idx: 0,
            seg_t: 0.0,
            cur_x: 1000.0,
            cur_y: 740.0,
            reacted_to_click: false,
            click_tx: 640.0,
            click_ty: 740.0,
            anchors_ready: false,
            retry_count: 0,
        }
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn smoothstep(t: f64) -> f64 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn scripts_ledge_metrics(a: &TravAnchor) -> (f64, f64, f64, f64, f64, f64) {
    let s_left = a.scripts_dock.left.clamp(90.0, (a.vw - 96.0).max(90.0));
    let s_cx = a.scripts_dock.cx().clamp(110.0, (a.vw - 44.0).max(110.0));
    let ledge3_y = if a.scripts_dock.top >= 186.0 {
        a.scripts_dock.top.min(a.vh - 120.0)
    } else {
        (a.scripts_dock.top + 132.0)
            .min(a.scripts_dock.bottom - 16.0)
            .max(186.0)
            .min(a.vh - 120.0)
    };
    let ledge1_y = lerp(a.floor_y, ledge3_y, 0.35);
    let ledge2_y = lerp(a.floor_y, ledge3_y, 0.68);
    let max_jump_h = (ledge3_y - 78.0).clamp(30.0, 148.0);
    (s_left, s_cx, ledge1_y, ledge2_y, ledge3_y, max_jump_h)
}

fn build_a_run_to_clean(a: &TravAnchor, from_x: f64, from_y: f64) -> Vec<Segment> {
    let tx = (a.clean_btn.cx() - 8.0).clamp(28.0, (a.vw - 28.0).max(28.0));
    let ty = a.clean_btn.top;
    vec![Segment::new(from_x, from_y, tx, ty, SegKind::Run)]
}

fn build_b_move_to_switch(a: &TravAnchor, from_x: f64, from_y: f64) -> Vec<Segment> {
    let edge_x = (a.right_bar.left - 6.0).clamp(24.0, (a.vw - 24.0).max(24.0));
    let sw_edge_x = if edge_x >= a.switch_bar.right {
        (a.switch_bar.right + 8.0).clamp(24.0, (a.vw - 24.0).max(24.0))
    } else {
        (a.switch_bar.left - 8.0).clamp(24.0, (a.vw - 24.0).max(24.0))
    };
    let target_x = a.cv_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
    vec![
        Segment::new(from_x, from_y, edge_x, a.right_bar.top, SegKind::Run),
        Segment::new(edge_x, a.right_bar.top, edge_x, a.floor_y, SegKind::Drop),
        Segment::new(edge_x, a.floor_y, sw_edge_x, a.floor_y, SegKind::Run),
        Segment::new(sw_edge_x, a.floor_y, sw_edge_x, a.switch_bar.top, SegKind::Climb),
        Segment::new(sw_edge_x, a.switch_bar.top, target_x, a.switch_bar.top, SegKind::Run),
    ]
}

fn build_e_approach_scripts(a: &TravAnchor, from_x: f64, from_y: f64) -> Vec<Segment> {
    let (s_left, _, _, _, _, _) = scripts_ledge_metrics(a);
    let drop_x = (a.switch_bar.right + 8.0).clamp(24.0, (a.vw - 40.0).max(24.0));
    let wait_x = (s_left - 12.0).clamp(24.0, (a.vw - 40.0).max(24.0));
    vec![
        Segment::new(from_x, from_y, drop_x, a.switch_bar.top, SegKind::Run),
        Segment::new(drop_x, a.switch_bar.top, drop_x, a.floor_y, SegKind::Drop),
        Segment::new(drop_x, a.floor_y, wait_x, a.floor_y, SegKind::Run),
    ]
}

fn build_e_climb_ledges(a: &TravAnchor, from_x: f64, from_y: f64) -> Vec<Segment> {
    let (s_left, s_cx, ledge1_y, ledge2_y, ledge3_y, _) = scripts_ledge_metrics(a);
    let x0 = from_x;
    let x1 = (s_left + 16.0).min(a.vw - 36.0);
    let x2 = (s_left + 44.0).min(a.vw - 32.0);
    vec![
        Segment::new(x0, from_y, x0, ledge1_y, SegKind::Climb),
        Segment::new(x0, ledge1_y, x1, ledge1_y, SegKind::Run),
        Segment::new(x1, ledge1_y, x1, ledge2_y, SegKind::Climb),
        Segment::new(x1, ledge2_y, x2, ledge2_y, SegKind::Run),
        Segment::new(x2, ledge2_y, x2, ledge3_y, SegKind::Climb),
        Segment::new(x2, ledge3_y, s_cx, ledge3_y, SegKind::Run),
    ]
}

fn build_e_escalating_jumps(a: &TravAnchor) -> Vec<Segment> {
    let (_, s_cx, _, _, ledge3_y, max_jump_h) = scripts_ledge_metrics(a);
    [0.25, 0.50, 0.75, 1.00]
        .into_iter()
        .map(|frac| {
            let peak = (max_jump_h * frac).max(16.0);
            let mut s = Segment::new(s_cx, ledge3_y, s_cx, ledge3_y, SegKind::Hop(peak));
            s.dur = 0.38 + frac * 0.28;
            s
        })
        .collect()
}

fn set_attr(el: &Option<web_sys::Element>, name: &str, val: &str) {
    if let Some(e) = el {
        let _ = e.set_attribute(name, val);
    }
}

fn schedule_60s_timer(
    timer_id_arc: &Arc<AtomicI32>,
    timer_fired_arc: &Arc<AtomicBool>,
    alive_arc: &Arc<AtomicBool>,
) {
    let Some(win) = web_sys::window() else {
        return;
    };
    let old = timer_id_arc.swap(0, Ordering::Relaxed);
    if old != 0 {
        win.clear_timeout_with_handle(old);
    }
    timer_fired_arc.store(false, Ordering::Relaxed);

    let fired_c = timer_fired_arc.clone();
    let alive_c = alive_arc.clone();
    let cb = Closure::once(move || {
        if alive_c.load(Ordering::Relaxed) {
            fired_c.store(true, Ordering::Relaxed);
        }
    });
    if let Ok(id) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
        cb.as_ref().unchecked_ref(),
        IDLE_REAPPEAR_MS,
    ) {
        timer_id_arc.store(id, Ordering::Relaxed);
    }
    cb.forget();
}

fn cancel_60s_timer(timer_id_arc: &Arc<AtomicI32>, timer_fired_arc: &Arc<AtomicBool>) {
    let old = timer_id_arc.swap(0, Ordering::Relaxed);
    if old != 0 {
        if let Some(win) = web_sys::window() {
            win.clear_timeout_with_handle(old);
        }
    }
    timer_fired_arc.store(false, Ordering::Relaxed);
}

#[component]
pub fn CvOnboardingGuide(
    visible: Signal<bool>,
    run_seq: RwSignal<usize>,
    is_gh: Signal<bool>,
    has_popover: Signal<bool>,
    reduced_motion: bool,
) -> impl IntoView {
    let anchor_rc = Rc::new(RefCell::new(TravAnchor::default()));
    let state_rc = Rc::new(RefCell::new(GuideState::default()));

    let raf_id_arc = Arc::new(AtomicI32::new(0));
    let timer_id_arc = Arc::new(AtomicI32::new(0));
    let timer_fired_arc = Arc::new(AtomicBool::new(false));
    let resize_dirty_arc = Arc::new(AtomicBool::new(false));
    let doc_click_flag = Arc::new(AtomicBool::new(false));
    let doc_click_x10 = Arc::new(AtomicI32::new(0));
    let doc_click_y10 = Arc::new(AtomicI32::new(0));
    let alive_arc = Arc::new(AtomicBool::new(true));

    let overlay_svg_ref = NodeRef::<leptos::svg::Svg>::new();
    let root_g_ref = NodeRef::<leptos::svg::G>::new();
    let char_g_ref = NodeRef::<leptos::svg::G>::new();
    let leg_l_ref = NodeRef::<leptos::svg::Path>::new();
    let leg_r_ref = NodeRef::<leptos::svg::Path>::new();
    let torso_ref = NodeRef::<leptos::svg::Line>::new();
    let arm_l_ref = NodeRef::<leptos::svg::Path>::new();
    let arm_r_ref = NodeRef::<leptos::svg::Path>::new();
    let head_g_ref = NodeRef::<leptos::svg::G>::new();
    let bubble_ref = NodeRef::<leptos::html::Div>::new();
    let bubble_text_ref = NodeRef::<leptos::html::Span>::new();

    // Window resize listener -> mark anchors dirty
    {
        let dirty_c = resize_dirty_arc.clone();
        let alive_c = alive_arc.clone();
        if let Some(win) = web_sys::window() {
            let cb = Closure::<dyn FnMut()>::new(move || {
                if alive_c.load(Ordering::Relaxed) {
                    dirty_c.store(true, Ordering::Relaxed);
                }
            });
            let _ = win.add_event_listener_with_callback("resize", cb.as_ref().unchecked_ref());
            cb.forget();
        }
    }

    // Delegated UI button click listener for Phase B user-click reaction ("Okay, you can move these.")
    {
        let flag_c = doc_click_flag.clone();
        let x_c = doc_click_x10.clone();
        let y_c = doc_click_y10.clone();
        let alive_c = alive_arc.clone();
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            let cb = Closure::<dyn FnMut(web_sys::Event)>::new(move |ev: web_sys::Event| {
                if !alive_c.load(Ordering::Relaxed) {
                    return;
                }
                let Some(target) = ev.target() else {
                    return;
                };
                let Ok(el) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                let Ok(Some(btn)) = el.closest(
                    ".model-dock button, .model-popover button, .bottom-hud button:not([data-action=\"cv-reset\"]), [data-action=\"clean-toggle\"]",
                ) else {
                    return;
                };
                let r = btn.get_bounding_client_rect();
                if r.width() > 0.0 && r.height() > 0.0 {
                    let cx = r.left() + r.width() * 0.5;
                    let top = r.top();
                    x_c.store((cx * 10.0).round() as i32, Ordering::Relaxed);
                    y_c.store((top * 10.0).round() as i32, Ordering::Relaxed);
                    flag_c.store(true, Ordering::Relaxed);
                }
            });
            let _ = doc.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }
    }

    type RafCell = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;
    let raf_cell: RafCell = Rc::new(RefCell::new(None));
    let last_ms_rc = Rc::new(RefCell::new(None::<f64>));
    let last_msg_rc = Rc::new(RefCell::new(String::new()));

    {
        let raf_c = raf_cell.clone();
        let anc_c = anchor_rc.clone();
        let st_c = state_rc.clone();
        let last_ms_c = last_ms_rc.clone();
        let last_msg_c = last_msg_rc.clone();
        let raf_id_c = raf_id_arc.clone();
        let timer_id_c = timer_id_arc.clone();
        let timer_fired_c = timer_fired_arc.clone();
        let resize_dirty_c = resize_dirty_arc.clone();
        let click_flag_c = doc_click_flag.clone();
        let click_x_c = doc_click_x10.clone();
        let click_y_c = doc_click_y10.clone();
        let alive_c = alive_arc.clone();

        *raf_cell.borrow_mut() = Some(Closure::new(move |now_ms: f64| {
            if !alive_c.load(Ordering::Relaxed) {
                return;
            }
            let vis = visible.get_untracked();
            if !vis {
                st_c.borrow_mut().active = false;
                set_attr(&root_g_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", "0");
                if let Some(b) = bubble_ref.get_untracked() {
                    let _ = web_sys::HtmlElement::style(&b).set_property("opacity", "0");
                }
                raf_id_c.store(0, Ordering::Relaxed);
                return;
            }

            let gh_now = is_gh.get_untracked();
            let pop_now = has_popover.get_untracked();

            // Retry anchor measurement or re-measure on resize
            {
                let mut st = st_c.borrow_mut();
                if resize_dirty_c.swap(false, Ordering::Relaxed)
                    || (!st.anchors_ready && st.retry_count < 10)
                {
                    let (next_a, ready) = measure_anchors(pop_now, gh_now);
                    *anc_c.borrow_mut() = next_a;
                    st.anchors_ready = ready;
                    if !ready {
                        st.retry_count = st.retry_count.saturating_add(1);
                    }
                }
            }

            let dt = {
                let mut lm = last_ms_c.borrow_mut();
                let prev = lm.unwrap_or(now_ms);
                *lm = Some(now_ms);
                ((now_ms - prev) / 1000.0).clamp(0.0, 0.05)
            };

            let a = anc_c.borrow().clone();
            if let Some(svg) = overlay_svg_ref.get_untracked() {
                let e: &web_sys::Element = svg.as_ref();
                let _ = e.set_attribute("viewBox", &format!("0 0 {} {}", a.vw as i32, a.vh as i32));
            }

            let mut st = st_c.borrow_mut();

            // Handle 60s timer firing while paused in MY CV
            if !gh_now && st.phase == GuidePhase::BPaused60s && timer_fired_c.swap(false, Ordering::Relaxed) {
                cancel_60s_timer(&timer_id_c, &timer_fired_c);
                st.cur_x = a.cv_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                st.cur_y = a.switch_bar.top;
                st.phase = GuidePhase::CEnjoyed;
                st.phase_t = 0.0;
                st.segs.clear();
                st.seg_idx = 0;
                st.seg_t = 0.0;
            }

            // Handle first user button click during MY CV Phase B (or while paused in BPaused60s)
            if !gh_now
                && !st.reacted_to_click
                && matches!(
                    st.phase,
                    GuidePhase::BMoveToSwitch
                        | GuidePhase::BExplain1
                        | GuidePhase::BExplain2
                        | GuidePhase::BPaused60s
                )
                && click_flag_c.swap(false, Ordering::Relaxed)
            {
                st.reacted_to_click = true;
                cancel_60s_timer(&timer_id_c, &timer_fired_c);
                let tx = (click_x_c.load(Ordering::Relaxed) as f64 / 10.0)
                    .clamp(36.0, (a.vw - 36.0).max(36.0));
                let ty = (click_y_c.load(Ordering::Relaxed) as f64 / 10.0)
                    .clamp(110.0, (a.vh - 12.0).max(110.0));
                st.click_tx = tx;
                st.click_ty = ty;
                let stand_x = (tx - 16.0).clamp(28.0, (a.vw - 28.0).max(28.0));
                let stand_y = ty;
                st.segs = vec![Segment::new(
                    st.cur_x,
                    st.cur_y,
                    stand_x,
                    stand_y,
                    SegKind::Hop(28.0),
                )];
                st.seg_idx = 0;
                st.seg_t = 0.0;
                st.phase = GuidePhase::BReactRun;
                st.phase_t = 0.0;
            } else if click_flag_c.load(Ordering::Relaxed) && st.reacted_to_click {
                click_flag_c.store(false, Ordering::Relaxed);
            }

            // Advance active phase & compute (px, py, pose, msg, char_opacity, bubble_opacity)
            st.phase_t += dt;
            let mut msg: &'static str = "";
            let mut char_op = 1.0_f64;
            let mut bubble_op = 0.0_f64;
            let mut pose = PoseMode::IdleWave;
            let mut need_raf = true;

            match st.phase {
                GuidePhase::AIntro => {
                    st.cur_x = (a.clean_btn.left - 44.0)
                        .max(a.right_bar.left + 14.0)
                        .clamp(28.0, (a.vw - 28.0).max(28.0));
                    st.cur_y = a.right_bar.top;
                    msg = "Do you want to interact with the background?";
                    bubble_op = 1.0;
                    pose = PoseMode::IdleWave;
                    if st.phase_t >= 3.0 {
                        st.segs = build_a_run_to_clean(&a, st.cur_x, st.cur_y);
                        st.seg_idx = 0;
                        st.seg_t = 0.0;
                        st.phase = GuidePhase::ARunToClean;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::ARunToClean => {
                    if let Some((nx, ny, pm, done)) = advance_segments(&mut st, dt) {
                        st.cur_x = nx;
                        st.cur_y = ny;
                        pose = pm;
                        if done {
                            st.phase = GuidePhase::APointClean;
                            st.phase_t = 0.0;
                        }
                    } else {
                        st.phase = GuidePhase::APointClean;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::APointClean => {
                    msg = "If yes, click this";
                    bubble_op = 1.0;
                    pose = PoseMode::PointAt(a.clean_btn.cx(), a.clean_btn.cy());
                    if st.phase_t >= 2.0 {
                        st.segs = build_b_move_to_switch(&a, st.cur_x, st.cur_y);
                        st.seg_idx = 0;
                        st.seg_t = 0.0;
                        st.phase = GuidePhase::BMoveToSwitch;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::BMoveToSwitch => {
                    if let Some((nx, ny, pm, done)) = advance_segments(&mut st, dt) {
                        st.cur_x = nx;
                        st.cur_y = ny;
                        pose = pm;
                        if done {
                            st.phase = GuidePhase::BExplain1;
                            st.phase_t = 0.0;
                        }
                    } else {
                        st.phase = GuidePhase::BExplain1;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::BExplain1 => {
                    msg = "These all are buttons. You can click them.";
                    bubble_op = 1.0;
                    pose = PoseMode::PointAt(a.gh_btn.cx(), a.switch_bar.bottom);
                    if st.phase_t >= 2.5 {
                        st.phase = GuidePhase::BExplain2;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::BExplain2 => {
                    msg = "You can interact with them and play with them.";
                    bubble_op = 1.0;
                    pose = PoseMode::IdleWave;
                    if st.phase_t >= 3.2 {
                        st.phase = GuidePhase::BPaused60s;
                        st.phase_t = 0.0;
                        schedule_60s_timer(&timer_id_c, &timer_fired_c, &alive_c);
                    }
                }
                GuidePhase::BReactRun => {
                    if let Some((nx, ny, pm, done)) = advance_segments(&mut st, dt) {
                        st.cur_x = nx;
                        st.cur_y = ny;
                        pose = pm;
                        if done {
                            st.phase = GuidePhase::BReactHold;
                            st.phase_t = 0.0;
                        }
                    } else {
                        st.phase = GuidePhase::BReactHold;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::BReactHold => {
                    msg = "Okay, you can move these.";
                    bubble_op = 1.0;
                    pose = PoseMode::PointAt(st.click_tx, st.click_ty + 14.0);
                    if st.phase_t >= 2.0 {
                        st.phase = GuidePhase::BPaused60s;
                        st.phase_t = 0.0;
                        schedule_60s_timer(&timer_id_c, &timer_fired_c, &alive_c);
                    }
                }
                GuidePhase::BPaused60s => {
                    char_op = 0.0;
                    bubble_op = 0.0;
                }
                GuidePhase::CEnjoyed => {
                    msg = "Hi, I hope you enjoyed it.";
                    bubble_op = 1.0;
                    pose = PoseMode::IdleWave;
                    if st.phase_t >= 2.5 {
                        st.phase = GuidePhase::CWantMore;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::CWantMore => {
                    msg = "Do you want to see more?";
                    bubble_op = 1.0;
                    pose = PoseMode::IdleWave;
                    if st.phase_t >= 2.2 {
                        let tx = a.gh_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                        st.segs = vec![Segment::new(
                            st.cur_x,
                            st.cur_y,
                            tx,
                            a.gh_btn.top,
                            SegKind::Hop(26.0),
                        )];
                        st.seg_idx = 0;
                        st.seg_t = 0.0;
                        st.phase = GuidePhase::CMoveToGh;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::CMoveToGh => {
                    if let Some((nx, ny, pm, done)) = advance_segments(&mut st, dt) {
                        st.cur_x = nx;
                        st.cur_y = ny;
                        pose = pm;
                        if done {
                            st.phase = GuidePhase::CPromptGh;
                            st.phase_t = 0.0;
                        }
                    } else {
                        st.phase = GuidePhase::CPromptGh;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::CPromptGh => {
                    msg = "Click here, you can try more.";
                    bubble_op = 1.0;
                    pose = PoseMode::PointAt(a.gh_btn.cx(), a.gh_btn.cy() + 10.0);
                }
                GuidePhase::DBallGuide => {
                    st.cur_x = a.gh_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                    st.cur_y = a.gh_btn.top;
                    msg = "Okay, now you can click on the ball, hold it and move around to explore more.";
                    bubble_op = 1.0;
                    pose = PoseMode::PointAt(a.ball_x, a.ball_y);
                    if st.phase_t >= 3.2 {
                        st.segs = build_e_approach_scripts(&a, st.cur_x, st.cur_y);
                        st.seg_idx = 0;
                        st.seg_t = 0.0;
                        st.phase = GuidePhase::EApproachScripts;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::EApproachScripts => {
                    if let Some((nx, ny, pm, done)) = advance_segments(&mut st, dt) {
                        st.cur_x = nx;
                        st.cur_y = ny;
                        pose = pm;
                        if done {
                            st.segs = build_e_climb_ledges(&a, st.cur_x, st.cur_y);
                            st.seg_idx = 0;
                            st.seg_t = 0.0;
                            st.phase = GuidePhase::EClimbLedges;
                            st.phase_t = 0.0;
                        }
                    } else {
                        st.segs = build_e_climb_ledges(&a, st.cur_x, st.cur_y);
                        st.seg_idx = 0;
                        st.seg_t = 0.0;
                        st.phase = GuidePhase::EClimbLedges;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::EClimbLedges => {
                    if let Some((nx, ny, pm, done)) = advance_segments(&mut st, dt) {
                        st.cur_x = nx;
                        st.cur_y = ny;
                        pose = pm;
                        if done {
                            st.segs = build_e_escalating_jumps(&a);
                            st.seg_idx = 0;
                            st.seg_t = 0.0;
                            st.phase = GuidePhase::EEscalatingJumps;
                            st.phase_t = 0.0;
                        }
                    } else {
                        st.segs = build_e_escalating_jumps(&a);
                        st.seg_idx = 0;
                        st.seg_t = 0.0;
                        st.phase = GuidePhase::EEscalatingJumps;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::EEscalatingJumps => {
                    if let Some((nx, ny, pm, done)) = advance_segments(&mut st, dt) {
                        st.cur_x = nx;
                        st.cur_y = ny;
                        pose = pm;
                        if done {
                            st.phase = GuidePhase::EFinalScripts;
                            st.phase_t = 0.0;
                        }
                    } else {
                        st.phase = GuidePhase::EFinalScripts;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::EFinalScripts => {
                    msg = "These are all the scripts. You can go through them also.";
                    bubble_op = if st.phase_t < 4.7 { 1.0 } else { ((5.0 - st.phase_t) / 0.3).clamp(0.0, 1.0) };
                    char_op = bubble_op;
                    pose = PoseMode::PointAt(a.scripts_dock.cx(), a.scripts_dock.top + 80.0);
                    if st.phase_t >= 5.0 {
                        st.phase = GuidePhase::Finished;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::Finished => {
                    char_op = 0.0;
                    bubble_op = 0.0;
                    st.active = false;
                    need_raf = false;
                }
            }

            // Render character pose
            render_character(
                &st,
                now_ms / 1000.0,
                pose,
                char_op,
                reduced_motion,
                &root_g_ref,
                &char_g_ref,
                &leg_l_ref,
                &leg_r_ref,
                &torso_ref,
                &arm_l_ref,
                &arm_r_ref,
                &head_g_ref,
            );

            // Render wrapping HTML speech bubble centered above Debansu, clamped inside viewport
            if let Some(b_el) = bubble_ref.get_untracked() {
                if let Some(txt_el) = bubble_text_ref.get_untracked() {
                    let mut last_m = last_msg_c.borrow_mut();
                    if *last_m != msg {
                        txt_el.set_text_content(Some(msg));
                        *last_m = msg.to_string();
                    }
                }
                let style = web_sys::HtmlElement::style(&b_el);
                let half_w = 124.0_f64;
                let bx = st.cur_x.clamp(12.0 + half_w, (a.vw - 12.0 - half_w).max(12.0 + half_w));
                let by = (st.cur_y - 78.0).clamp(58.0, (a.vh - 20.0).max(58.0));
                let adx = (st.cur_x - bx).clamp(-half_w + 18.0, half_w - 18.0);
                let _ = style.set_property("--bx", &format!("{bx:.1}px"));
                let _ = style.set_property("--by", &format!("{by:.1}px"));
                let _ = style.set_property("--badx", &format!("{adx:.1}px"));
                let _ = style.set_property("opacity", &format!("{bubble_op:.2}"));
            }

            if need_raf {
                if let Some(win) = web_sys::window() {
                    if let Some(cb) = raf_c.borrow().as_ref() {
                        if let Ok(id) = win.request_animation_frame(cb.as_ref().unchecked_ref()) {
                            raf_id_c.store(id, Ordering::Relaxed);
                        }
                    }
                }
            } else {
                raf_id_c.store(0, Ordering::Relaxed);
            }
        }));
    }

    // Lifecycle Effect: starts Phase A on MY CV entry / Reset, transitions immediately to Phase D on GH INTERFACE click
    Effect::new({
        let anc_c = anchor_rc.clone();
        let st_c = state_rc.clone();
        let raf_c = raf_cell.clone();
        let raf_id_c = raf_id_arc.clone();
        let timer_id_c = timer_id_arc.clone();
        let timer_fired_c = timer_fired_arc.clone();
        let last_ms_c = last_ms_rc.clone();
        let click_flag_c = doc_click_flag.clone();
        move |_| {
            let vis = visible.get();
            let seq = run_seq.get();
            let gh_now = is_gh.get();
            let pop = has_popover.get();

            if !vis || seq == 0 {
                let mut st = st_c.borrow_mut();
                st.active = false;
                st.phase = GuidePhase::Finished;
                cancel_60s_timer(&timer_id_c, &timer_fired_c);
                let old_id = raf_id_c.swap(0, Ordering::Relaxed);
                if old_id != 0 {
                    if let Some(win) = web_sys::window() {
                        let _ = win.cancel_animation_frame(old_id);
                    }
                }
                set_attr(&root_g_ref.get_untracked().map(|e| e.unchecked_into()), "opacity", "0");
                if let Some(b) = bubble_ref.get_untracked() {
                    let _ = web_sys::HtmlElement::style(&b).set_property("opacity", "0");
                }
                return;
            }

            let (next_a, ready) = measure_anchors(pop, gh_now);
            *anc_c.borrow_mut() = next_a.clone();
            let mut st = st_c.borrow_mut();
            st.anchors_ready = ready;
            st.retry_count = 0;

            let seq_changed = st.last_seq != seq;
            let switched_to_gh = gh_now && !st.last_is_gh;
            let switched_to_cv = !gh_now && st.last_is_gh;
            st.last_seq = seq;
            st.last_is_gh = gh_now;

            let should_restart_cv = !gh_now && (seq_changed || switched_to_cv || !st.active);

            if switched_to_gh {
                cancel_60s_timer(&timer_id_c, &timer_fired_c);
                click_flag_c.store(false, Ordering::Relaxed);
                st.active = true;
                st.phase = GuidePhase::DBallGuide;
                st.phase_t = 0.0;
                st.segs.clear();
                st.seg_idx = 0;
                st.seg_t = 0.0;
                st.cur_x = next_a.gh_btn.cx().clamp(28.0, (next_a.vw - 28.0).max(28.0));
                st.cur_y = next_a.gh_btn.top;
                *last_ms_c.borrow_mut() = None;
                ensure_raf_running(&raf_c, &raf_id_c);
            } else if should_restart_cv {
                cancel_60s_timer(&timer_id_c, &timer_fired_c);
                click_flag_c.store(false, Ordering::Relaxed);
                st.active = true;
                st.reacted_to_click = false;
                st.phase = GuidePhase::AIntro;
                st.phase_t = 0.0;
                st.segs.clear();
                st.seg_idx = 0;
                st.seg_t = 0.0;
                st.cur_x = (next_a.clean_btn.left - 44.0)
                    .max(next_a.right_bar.left + 14.0)
                    .clamp(28.0, (next_a.vw - 28.0).max(28.0));
                st.cur_y = next_a.right_bar.top;
                *last_ms_c.borrow_mut() = None;
                ensure_raf_running(&raf_c, &raf_id_c);
            }
        }
    });

    on_cleanup({
        let alive_c = alive_arc.clone();
        let raf_id_c = raf_id_arc.clone();
        let timer_id_c = timer_id_arc.clone();
        let timer_fired_c = timer_fired_arc.clone();
        move || {
            alive_c.store(false, Ordering::Relaxed);
            cancel_60s_timer(&timer_id_c, &timer_fired_c);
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
                    </g>
                </g>
            </svg>

            <div node_ref=bubble_ref class="cv-guide-bubble" style="opacity:0;">
                <span node_ref=bubble_text_ref>""</span>
                <span class="cv-guide-bubble-arrow"></span>
            </div>
        </div>
    }
}

fn ensure_raf_running(
    raf_c: &Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>,
    raf_id_c: &Arc<AtomicI32>,
) {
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

fn advance_segments(st: &mut GuideState, dt: f64) -> Option<(f64, f64, PoseMode, bool)> {
    if st.segs.is_empty() || st.seg_idx >= st.segs.len() {
        return None;
    }
    st.seg_t += dt;
    while st.seg_idx < st.segs.len() && st.seg_t >= st.segs[st.seg_idx].dur {
        st.seg_t -= st.segs[st.seg_idx].dur;
        st.seg_idx += 1;
    }
    if st.seg_idx >= st.segs.len() {
        let last = st.segs.last().unwrap();
        return Some((last.x1, last.y1, PoseMode::IdleWave, true));
    }
    let seg = &st.segs[st.seg_idx];
    let u = (st.seg_t / seg.dur).clamp(0.0, 1.0);
    let nx = lerp(seg.x0, seg.x1, u);
    let ny = match seg.kind {
        SegKind::Hop(peak) => {
            lerp(seg.y0, seg.y1, u) - (std::f64::consts::PI * u).sin() * peak
        }
        _ => lerp(seg.y0, seg.y1, u),
    };
    let pose = match seg.kind {
        SegKind::Run => {
            let dir = if seg.x1 >= seg.x0 { 1 } else { -1 };
            PoseMode::Run(dir)
        }
        SegKind::Drop | SegKind::Climb => PoseMode::DropOrClimb,
        SegKind::Hop(_) => PoseMode::Jump,
    };
    Some((nx, ny, pose, false))
}

#[allow(clippy::too_many_arguments)]
fn render_character(
    st: &GuideState,
    time_s: f64,
    pose: PoseMode,
    char_op: f64,
    reduced_motion: bool,
    root_g_ref: &NodeRef<leptos::svg::G>,
    char_g_ref: &NodeRef<leptos::svg::G>,
    leg_l_ref: &NodeRef<leptos::svg::Path>,
    leg_r_ref: &NodeRef<leptos::svg::Path>,
    torso_ref: &NodeRef<leptos::svg::Line>,
    arm_l_ref: &NodeRef<leptos::svg::Path>,
    arm_r_ref: &NodeRef<leptos::svg::Path>,
    head_g_ref: &NodeRef<leptos::svg::G>,
) {
    set_attr(
        &root_g_ref.get_untracked().map(|e| e.unchecked_into()),
        "opacity",
        &format!("{char_op:.2}"),
    );

    let amp = if reduced_motion { 0.4 } else { 1.0 };
    let px = st.cur_x;
    let py = st.cur_y;

    let (lean, bob, leg_l_d, leg_r_d, arm_l_d, arm_r_d) = match pose {
        PoseMode::IdleWave => {
            let br = (time_s * 2.4).sin() * 1.8 * amp;
            let sw = (time_s * 3.0).sin() * 4.5 * amp;
            (
                0.0,
                br,
                "M 0 -22 L -6 -11 L -10 0".to_string(),
                "M 0 -22 L 6 -11 L 10 0".to_string(),
                format!("M 0 -43 L -11 -31 L -13 {:.1}", -18.0 + sw * 0.4),
                format!("M 0 -43 L 14 -48 L 24 {:.1}", -54.0 + sw),
            )
        }
        PoseMode::Run(dir) => {
            let d = dir as f64;
            let p = time_s * 11.5;
            let s = p.sin();
            let c = p.cos();
            let rb = -s.abs() * 4.8 * amp;
            let lean = 7.5 * d;
            let lkx = (s * 10.5 + 3.5) * d;
            let lky = -11.0 - c.max(0.0) * 5.0;
            let lfx = (lkx * d - 4.5 + s * 8.5) * d;
            let rkx = (-s * 10.5 + 3.5) * d;
            let rky = -11.0 - (-c).max(0.0) * 5.0;
            let rfx = (rkx * d - 4.5 - s * 8.5) * d;
            (
                lean,
                rb,
                format!("M 0 -22 L {lkx:.1} {lky:.1} L {lfx:.1} 0"),
                format!("M 0 -22 L {rkx:.1} {rky:.1} L {rfx:.1} 0"),
                format!("M {lean:.1} -43 L {:.1} -33 L {:.1} -24", lean - s * 10.0 * d, lean + (4.0 - s * 13.0) * d),
                format!("M {lean:.1} -43 L {:.1} -33 L {:.1} -24", lean + s * 10.0 * d, lean + (6.0 + s * 13.0) * d),
            )
        }
        PoseMode::DropOrClimb => {
            let p = time_s * 9.5;
            let s = p.sin();
            (
                3.0,
                s.abs() * -2.2,
                format!("M 0 -22 L -5 {:.1} L -2 {:.1}", -12.0 + s * 5.0, s * 5.5 - 2.0),
                format!("M 0 -22 L 8 {:.1} L 6 {:.1}", -12.0 - s * 5.0, -s * 5.5 - 2.0),
                format!("M 3 -43 L 9 {:.1} L 13 {:.1}", -48.0 - s * 8.0, -56.0 - s * 9.0),
                format!("M 3 -43 L 9 {:.1} L 13 {:.1}", -48.0 + s * 8.0, -56.0 + s * 9.0),
            )
        }
        PoseMode::Jump => (
            2.0,
            -3.0,
            "M 0 -22 L -8 -14 L -11 -4".to_string(),
            "M 0 -22 L 9 -14 L 11 -4".to_string(),
            "M 2 -43 L -12 -54 L -18 -64".to_string(),
            "M 2 -43 L 14 -54 L 19 -64".to_string(),
        ),
        PoseMode::PointAt(tx, ty) => {
            let dx = tx - px;
            let dy = (ty - py).clamp(-180.0, 60.0);
            let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
            let lean = 3.0 * dir;
            let sh_x = lean;
            let sh_y = -43.0;
            let ang = dy.atan2(dx.abs().max(8.0));
            let len = (dx.hypot(dy)).clamp(20.0, 34.0);
            let ex = sh_x + dir * ang.cos() * (len * 0.55);
            let ey = sh_y + ang.sin() * (len * 0.55);
            let hx = sh_x + dir * ang.cos() * len;
            let hy = sh_y + ang.sin() * len + smoothstep(((time_s * 3.0).sin() + 1.0) * 0.5) * 1.8 * amp;
            (
                lean,
                0.8 * (time_s * 2.5).sin() * amp,
                "M 0 -22 L -6 -11 L -9 0".to_string(),
                "M 0 -22 L 6 -11 L 9 0".to_string(),
                format!("M {lean:.1} -43 L {:.1} -30 L {:.1} -18", lean - 10.0 * dir, lean - 12.0 * dir),
                format!("M {sh_x:.1} {sh_y:.1} L {ex:.1} {ey:.1} L {hx:.1} {hy:.1}"),
            )
        }
    };

    set_attr(
        &char_g_ref.get_untracked().map(|e| e.unchecked_into()),
        "transform",
        &format!("translate({px:.1}, {py:.1})"),
    );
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
}
