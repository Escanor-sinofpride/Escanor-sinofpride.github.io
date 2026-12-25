use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

const SPEED_PX_PER_SEC: f64 = 160.0;
const START_WAIT_MS: i32 = 30_000;
const BREAK_60S_MS: i32 = 60_000;
const FREEZE_10S_MS: i32 = 10_000;

thread_local! {
    static ACTIVE_RESIZE_CB: RefCell<Option<Closure<dyn FnMut()>>> = RefCell::new(None);
}

fn cleanup_dom_listeners() {
    if let Some(win) = web_sys::window() {
        ACTIVE_RESIZE_CB.with(|cell| {
            if let Some(cb) = cell.borrow_mut().take() {
                let _ = win.remove_event_listener_with_callback("resize", cb.as_ref().unchecked_ref());
            }
        });
    }
}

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
    model_btn: BarRect,
    switch_bar: BarRect,
    switch_top: f64,
    gh_btn: BarRect,
    cv_btn: BarRect,
    right_bar: BarRect,
    clean_btn: BarRect,
    gh_right_bar: BarRect,
    gh_right_top: f64,
    scripts_target_x: f64,
    scripts_target_y: f64,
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
            model_btn: BarRect { left: 24.0, top: 751.0, right: 52.0, bottom: 781.0 },
            switch_bar: BarRect { left: 530.0, top: 744.0, right: 750.0, bottom: 786.0 },
            switch_top: 748.0,
            gh_btn: BarRect { left: 534.0, top: 748.0, right: 640.0, bottom: 782.0 },
            cv_btn: BarRect { left: 642.0, top: 748.0, right: 746.0, bottom: 782.0 },
            right_bar: BarRect { left: 820.0, top: 742.0, right: 1264.0, bottom: 786.0 },
            clean_btn: BarRect { left: 1050.0, top: 748.0, right: 1170.0, bottom: 780.0 },
            gh_right_bar: BarRect { left: 940.0, top: 742.0, right: 1264.0, bottom: 786.0 },
            gh_right_top: 748.0,
            scripts_target_x: 1150.0,
            scripts_target_y: 160.0,
            ball_x: 640.0,
            ball_y: 360.0,
            floor_y: 786.0,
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

    let Some(doc) = win.document() else {
        return (a, false);
    };

    if let Some(layer) = query_rect(&doc, ".cv-guide-layer") {
        a.vw = layer.right - layer.left;
        a.vh = layer.bottom - layer.top;
    }

    a.dock1 = BarRect {
        left: 16.0,
        top: (a.vh - 54.0).max(160.0),
        right: 220.0,
        bottom: (a.vh - 14.0).max(196.0),
    };
    a.model_btn = BarRect {
        left: 24.0,
        top: a.dock1.top + 5.0,
        right: 52.0,
        bottom: a.dock1.bottom - 5.0,
    };
    a.switch_bar = BarRect {
        left: (a.vw * 0.5 - 108.0).max(200.0),
        top: (a.vh - 56.0).max(160.0),
        right: (a.vw * 0.5 + 108.0).min(a.vw - 200.0).max(a.vw * 0.5 + 40.0),
        bottom: (a.vh - 14.0).max(196.0),
    };
    a.gh_btn = BarRect {
        left: a.switch_bar.left + 4.0,
        top: a.switch_bar.top + 4.0,
        right: a.switch_bar.cx() - 2.0,
        bottom: a.switch_bar.bottom - 4.0,
    };
    a.cv_btn = BarRect {
        left: a.switch_bar.cx() + 2.0,
        top: a.switch_bar.top + 4.0,
        right: a.switch_bar.right - 4.0,
        bottom: a.switch_bar.bottom - 4.0,
    };
    a.switch_top = a.gh_btn.top.min(a.cv_btn.top);
    a.right_bar = BarRect {
        left: (a.vw - 440.0).max(a.switch_bar.right + 28.0),
        top: (a.vh - 56.0).max(160.0),
        right: (a.vw - 16.0).max(320.0),
        bottom: (a.vh - 14.0).max(196.0),
    };
    a.clean_btn = BarRect {
        left: (a.right_bar.right - 210.0).max(a.right_bar.left + 40.0),
        top: a.right_bar.top + 6.0,
        right: (a.right_bar.right - 95.0).max(a.right_bar.left + 140.0),
        bottom: a.right_bar.bottom - 6.0,
    };
    a.gh_right_bar = BarRect {
        left: (a.vw - 340.0).max(a.switch_bar.right + 24.0),
        top: (a.vh - 56.0).max(160.0),
        right: (a.vw - 16.0).max(300.0),
        bottom: (a.vh - 14.0).max(196.0),
    };
    a.gh_right_top = a.gh_right_bar.top + 6.0;
    a.scripts_target_x = (a.vw - 120.0).max(a.vw * 0.5);
    a.scripts_target_y = 140.0;
    a.ball_x = a.vw * 0.50;
    a.ball_y = a.vh * 0.45;
    a.floor_y = (a.vh - 14.0).max(200.0);

    let mut dock_ok = false;
    if let Some(r) = query_rect(&doc, ".model-dock") {
        a.dock1 = r;
        dock_ok = true;
    }
    if let Some(mb) = query_rect(&doc, ".model-dock button") {
        a.model_btn = mb;
    } else if dock_ok {
        a.model_btn = BarRect {
            left: a.dock1.left + 8.0,
            top: a.dock1.top + 5.0,
            right: a.dock1.left + 38.0,
            bottom: a.dock1.bottom - 5.0,
        };
    }
    if has_popover {
        if let Some(pop) = query_rect(&doc, ".model-popover") {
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
            top: a.switch_bar.top + 4.0,
            right: a.switch_bar.cx() - 2.0,
            bottom: a.switch_bar.bottom - 4.0,
        };
    }
    if let Some(r) = query_rect(&doc, "[data-action=\"cv-btn\"]") {
        a.cv_btn = r;
    } else {
        a.cv_btn = BarRect {
            left: a.switch_bar.cx() + 2.0,
            top: a.switch_bar.top + 4.0,
            right: a.switch_bar.right - 4.0,
            bottom: a.switch_bar.bottom - 4.0,
        };
    }
    a.switch_top = a.gh_btn.top.min(a.cv_btn.top);

    let mut right_ok = false;
    if let Some(br) = query_rect(&doc, "[data-action=\"clean-toggle\"]") {
        a.clean_btn = br.clone();
        if let Ok(Some(btn_el)) = doc.query_selector("[data-action=\"clean-toggle\"]") {
            if let Ok(Some(hud)) = btn_el.closest(".bottom-hud") {
                let hr = hud.get_bounding_client_rect();
                if hr.width() > 0.0 && hr.height() > 0.0 {
                    a.right_bar = BarRect {
                        left: hr.left(),
                        top: hr.top(),
                        right: hr.right(),
                        bottom: hr.bottom(),
                    };
                    right_ok = true;
                }
            }
        }
        if !right_ok {
            a.right_bar = BarRect {
                left: (br.left - 120.0).max(16.0),
                top: br.top - 6.0,
                right: (br.right + 90.0).min(a.vw - 12.0),
                bottom: br.bottom + 6.0,
            };
            right_ok = true;
        }
    }

    let mut gh_right_ok = false;
    if let Some(gr) = query_rect(&doc, "[data-action=\"gh-right-hud\"]") {
        a.gh_right_bar = gr;
        gh_right_ok = true;
        if let Some(btn_r) = query_rect(&doc, "[data-action=\"gh-right-hud\"] button") {
            a.gh_right_top = btn_r.top;
        } else {
            a.gh_right_top = a.gh_right_bar.top + 6.0;
        }
    }

    if let Some(r) = query_rect(&doc, ".gh-templates-dock") {
        a.scripts_target_x = r.cx();
        a.scripts_target_y = (r.top + r.bottom) * 0.40;
    } else if let Some(r) = query_rect(&doc, ".gh-ribbon") {
        a.scripts_target_x = r.cx();
        a.scripts_target_y = r.cy();
    }

    if let Some(r) = query_rect(&doc, "#three-bg-canvas") {
        a.ball_x = r.left + (r.right - r.left) * 0.50;
        a.ball_y = r.top + (r.bottom - r.top) * 0.45;
    }

    // Strict floor plane aligned to visible bars
    let max_bottom = if is_gh {
        a.switch_bar.bottom.max(a.gh_right_bar.bottom)
    } else {
        a.dock1.bottom.max(a.switch_bar.bottom).max(a.right_bar.bottom)
    };
    a.floor_y = max_bottom.clamp(180.0, a.vh - 4.0);

    let ready = if is_gh {
        switch_ok && gh_right_ok
    } else {
        dock_ok && switch_ok && right_ok
    };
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
        let distance_px = (x1 - x0).hypot(y1 - y0);
        let dur = match kind {
            SegKind::Run | SegKind::Drop | SegKind::Climb => {
                (distance_px / SPEED_PX_PER_SEC).max(0.25)
            }
            SegKind::Hop(peak) => (distance_px.max(peak * 1.8) / SPEED_PX_PER_SEC).max(0.32),
        };
        Self { x0, y0, x1, y1, kind, dur }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum GuidePhase {
    // Phase A: Start on CV side by Clean Everything -> 30s idle -> Opening Msg -> Prompt & walk to Clean Everything
    AStartWait30s,
    AOpeningMsg,
    APromptCleanMsg,
    AWalkToClean,
    APauseOnClean,
    // Phase B: Climb down -> floor run -> climb/walk/drop GH/CV -> walk left -> climb up model controls -> Msg
    BTraverseToModelControls,
    BModelControlsMsg,
    // Phase C: 60s break -> resume from left-side buttons -> climb down -> walk back -> climb GH INTERFACE -> prompts
    CWait60s,
    CReturnToGh,
    CPromptTryMore,
    CPromptClickHere,
    // Phase D: GH INTERFACE clicked -> orange ball prompt -> user moves ball -> "Good." (3.5s) -> "Now you can explore how it works."
    DBallPrompt,
    DBallGood,
    DBallExplore,
    // Phase E: Climb down -> move right -> climb right-side buttons -> 4 escalating jumps -> final two-line scripts dialogue
    EMoveToRightHud,
    EEscalatingJumps,
    EFinalAbove1,
    EFinalAbove2,
    Finished,
}

#[derive(Clone, Copy, Debug)]
enum PoseMode {
    IdleCalm,
    IdleWave,
    Run(i8),
    DropOrClimb,
    JumpPointUp(f64, f64),
    PointAt(f64, f64),
}

#[derive(Clone, Debug)]
struct GuideState {
    last_seq: usize,
    last_is_gh: bool,
    active: bool,
    positioned_cv: bool,
    phase: GuidePhase,
    phase_t: f64,
    segs: Vec<Segment>,
    seg_idx: usize,
    seg_t: f64,
    cur_x: f64,
    cur_y: f64,
    init_ball_pos: (f64, f64, f64),
    anchors_ready: bool,
    grab_override_rem: f64,
    grab_stage: usize,
    frozen: bool,
}

impl Default for GuideState {
    fn default() -> Self {
        Self {
            last_seq: 0,
            last_is_gh: false,
            active: false,
            positioned_cv: false,
            phase: GuidePhase::Finished,
            phase_t: 0.0,
            segs: Vec::new(),
            seg_idx: 0,
            seg_t: 0.0,
            cur_x: 1020.0,
            cur_y: 748.0,
            init_ball_pos: (0.8, 0.18, 0.4),
            anchors_ready: false,
            grab_override_rem: 0.0,
            grab_stage: 0,
            frozen: false,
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

fn cv_start_x(a: &TravAnchor) -> f64 {
    (a.clean_btn.left - 34.0)
        .max(a.right_bar.left + 18.0)
        .clamp(32.0, (a.vw - 32.0).max(32.0))
}

fn build_a_walk_to_clean(a: &TravAnchor, from_x: f64, from_y: f64) -> Vec<Segment> {
    let tx = a.clean_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
    let ty = a.clean_btn.top;
    vec![Segment::new(from_x, from_y, tx, ty, SegKind::Run)]
}

fn build_b_traverse_to_model_controls(a: &TravAnchor, from_x: f64, from_y: f64) -> Vec<Segment> {
    let r_drop_x = (a.right_bar.left - 8.0).clamp(24.0, (a.vw - 24.0).max(24.0));
    let sw_r_x = (a.switch_bar.right + 8.0).clamp(24.0, (a.vw - 24.0).max(24.0));
    let sw_l_x = (a.switch_bar.left - 8.0).clamp(24.0, (a.vw - 24.0).max(24.0));
    let btn_top = a.switch_top;

    let d1_r_x = (a.dock1.right + 8.0).clamp(24.0, (a.vw - 24.0).max(24.0));
    let d1_top = a.model_btn.top;
    let d1_stand_x = a.dock1.cx().clamp(28.0, (a.vw - 28.0).max(28.0));

    vec![
        Segment::new(from_x, from_y, r_drop_x, from_y, SegKind::Run),
        Segment::new(r_drop_x, from_y, r_drop_x, a.floor_y, SegKind::Drop),
        Segment::new(r_drop_x, a.floor_y, sw_r_x, a.floor_y, SegKind::Run),
        Segment::new(sw_r_x, a.floor_y, sw_r_x, btn_top, SegKind::Climb),
        Segment::new(sw_r_x, btn_top, sw_l_x, btn_top, SegKind::Run),
        Segment::new(sw_l_x, btn_top, sw_l_x, a.floor_y, SegKind::Drop),
        Segment::new(sw_l_x, a.floor_y, d1_r_x, a.floor_y, SegKind::Run),
        Segment::new(d1_r_x, a.floor_y, d1_r_x, d1_top, SegKind::Climb),
        Segment::new(d1_r_x, d1_top, d1_stand_x, d1_top, SegKind::Run),
    ]
}

/// Phase C: Climb down from left-side model controls -> floor walk back -> climb onto GH INTERFACE / MY CV -> stand directly above GH INTERFACE
fn build_c_return_to_gh(a: &TravAnchor, from_x: f64, from_y: f64) -> Vec<Segment> {
    let d1_r_x = (a.dock1.right + 8.0).clamp(24.0, (a.vw - 24.0).max(24.0));
    let sw_l_x = (a.switch_bar.left - 8.0).clamp(24.0, (a.vw - 24.0).max(24.0));
    let gh_cx = a.gh_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
    let gh_top = a.gh_btn.top;

    vec![
        Segment::new(from_x, from_y, d1_r_x, from_y, SegKind::Run),
        Segment::new(d1_r_x, from_y, d1_r_x, a.floor_y, SegKind::Drop),
        Segment::new(d1_r_x, a.floor_y, sw_l_x, a.floor_y, SegKind::Run),
        Segment::new(sw_l_x, a.floor_y, sw_l_x, gh_top, SegKind::Climb),
        Segment::new(sw_l_x, gh_top, gh_cx, gh_top, SegKind::Run),
    ]
}

/// Phase E: Climb down from GH INTERFACE / MY CV -> walk steadily across floor -> climb onto right-side buttons
fn build_e_move_to_right_hud(a: &TravAnchor, from_x: f64, from_y: f64) -> Vec<Segment> {
    let sw_r_x = (a.switch_bar.right + 8.0).clamp(24.0, (a.vw - 24.0).max(24.0));
    let side_x = if a.gh_right_bar.left > sw_r_x + 12.0 {
        (a.gh_right_bar.left - 8.0).clamp(24.0, (a.vw - 24.0).max(24.0))
    } else {
        (a.gh_right_bar.right + 8.0).clamp(24.0, (a.vw - 24.0).max(24.0))
    };
    let right_cx = a.gh_right_bar.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
    let right_top = a.gh_right_top;

    vec![
        Segment::new(from_x, from_y, sw_r_x, from_y, SegKind::Run),
        Segment::new(sw_r_x, from_y, sw_r_x, a.floor_y, SegKind::Drop),
        Segment::new(sw_r_x, a.floor_y, side_x, a.floor_y, SegKind::Run),
        Segment::new(side_x, a.floor_y, side_x, right_top, SegKind::Climb),
        Segment::new(side_x, right_top, right_cx, right_top, SegKind::Run),
    ]
}

fn build_e_escalating_jumps(a: &TravAnchor) -> Vec<Segment> {
    let base_x = a.gh_right_bar.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
    let base_y = a.gh_right_top;
    let max_jump_h = ((base_y - 92.0) * 0.36).clamp(44.0, 190.0).min((base_y - 88.0).max(32.0));
    [0.25, 0.50, 0.75, 1.00]
        .into_iter()
        .map(|frac| {
            let peak = (max_jump_h * frac).max(16.0);
            let mut s = Segment::new(base_x, base_y, base_x, base_y, SegKind::Hop(peak));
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

fn schedule_timer(
    ms: i32,
    id_arc: &Arc<AtomicI32>,
    fired_arc: &Arc<AtomicBool>,
    alive_arc: &Arc<AtomicBool>,
) {
    let Some(win) = web_sys::window() else {
        return;
    };
    let old = id_arc.swap(0, Ordering::Relaxed);
    if old != 0 {
        win.clear_timeout_with_handle(old);
    }
    fired_arc.store(false, Ordering::Relaxed);

    let fired_c = fired_arc.clone();
    let alive_c = alive_arc.clone();
    let cb = Closure::once(move || {
        if alive_c.load(Ordering::Relaxed) {
            fired_c.store(true, Ordering::Relaxed);
        }
    });
    if let Ok(id) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
        cb.as_ref().unchecked_ref(),
        ms,
    ) {
        id_arc.store(id, Ordering::Relaxed);
    }
    cb.forget();
}

fn cancel_timer(id_arc: &Arc<AtomicI32>, fired_arc: &Arc<AtomicBool>) {
    let old = id_arc.swap(0, Ordering::Relaxed);
    if old != 0 {
        if let Some(win) = web_sys::window() {
            win.clear_timeout_with_handle(old);
        }
    }
    fired_arc.store(false, Ordering::Relaxed);
}

#[component]
pub fn CvOnboardingGuide(
    visible: Signal<bool>,
    run_seq: RwSignal<usize>,
    is_gh: Signal<bool>,
    has_popover: Signal<bool>,
    ball_pos: RwSignal<(f64, f64, f64)>,
    dragging_ball: RwSignal<bool>,
    grab_count: RwSignal<usize>,
    reduced_motion: bool,
) -> impl IntoView {
    let anchor_rc = Rc::new(RefCell::new(TravAnchor::default()));
    let state_rc = Rc::new(RefCell::new(GuideState::default()));

    let raf_id_arc = Arc::new(AtomicI32::new(0));
    let start_timer_id_arc = Arc::new(AtomicI32::new(0));
    let start_timer_fired_arc = Arc::new(AtomicBool::new(false));
    let idle_timer_id_arc = Arc::new(AtomicI32::new(0));
    let idle_timer_fired_arc = Arc::new(AtomicBool::new(false));
    let freeze_timer_id_arc = Arc::new(AtomicI32::new(0));
    let freeze_timer_fired_arc = Arc::new(AtomicBool::new(false));
    let resize_dirty_arc = Arc::new(AtomicBool::new(false));
    let grab_flag_arc = Arc::new(AtomicBool::new(false));
    let grab_stage_arc = Arc::new(AtomicI32::new(0));
    let bsod_active = RwSignal::new(false);
    let alive_arc = Arc::new(AtomicBool::new(true));

    let overlay_svg_ref = NodeRef::<leptos::svg::Svg>::new();
    let root_g_ref = NodeRef::<leptos::svg::G>::new();
    let char_g_ref = NodeRef::<leptos::svg::G>::new();
    let hitbox_ref = NodeRef::<leptos::svg::Rect>::new();
    let leg_l_ref = NodeRef::<leptos::svg::Path>::new();
    let leg_r_ref = NodeRef::<leptos::svg::Path>::new();
    let torso_ref = NodeRef::<leptos::svg::Line>::new();
    let arm_l_ref = NodeRef::<leptos::svg::Path>::new();
    let arm_r_ref = NodeRef::<leptos::svg::Path>::new();
    let head_g_ref = NodeRef::<leptos::svg::G>::new();
    let bubble_ref = NodeRef::<leptos::html::Div>::new();
    let bubble_text_ref = NodeRef::<leptos::html::Span>::new();

    cleanup_dom_listeners();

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
            ACTIVE_RESIZE_CB.with(|cell| {
                *cell.borrow_mut() = Some(cb);
            });
        }
    }

    type RafCell = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;
    let raf_cell: RafCell = Rc::new(RefCell::new(None));
    let last_ms_rc = Rc::new(RefCell::new(None::<f64>));
    let last_msg_rc = Rc::new(RefCell::new(String::new()));
    let last_thought_rc = Rc::new(RefCell::new(false));

    {
        let raf_c = raf_cell.clone();
        let anc_c = anchor_rc.clone();
        let st_c = state_rc.clone();
        let last_ms_c = last_ms_rc.clone();
        let last_msg_c = last_msg_rc.clone();
        let last_thought_c = last_thought_rc.clone();
        let raf_id_c = raf_id_arc.clone();
        let start_tid_c = start_timer_id_arc.clone();
        let start_fired_c = start_timer_fired_arc.clone();
        let idle_tid_c = idle_timer_id_arc.clone();
        let idle_fired_c = idle_timer_fired_arc.clone();
        let freeze_tid_c = freeze_timer_id_arc.clone();
        let freeze_fired_c = freeze_timer_fired_arc.clone();
        let resize_dirty_c = resize_dirty_arc.clone();
        let grab_flag_c = grab_flag_arc.clone();
        let grab_stage_c = grab_stage_arc.clone();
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

            let mut resized_this_tick = false;
            {
                let mut st = st_c.borrow_mut();
                if resize_dirty_c.swap(false, Ordering::Relaxed) || !st.anchors_ready {
                    let (next_a, ready) = measure_anchors(pop_now, gh_now);
                    *anc_c.borrow_mut() = next_a;
                    if ready {
                        st.anchors_ready = true;
                        resized_this_tick = true;
                    }
                }
            }

            let dt = {
                let mut lm = last_ms_c.borrow_mut();
                let prev = lm.unwrap_or(now_ms);
                *lm = Some(now_ms);
                ((now_ms - prev) / 1000.0).min(0.05).max(0.0)
            };

            let mut a = anc_c.borrow().clone();
            if let Some(svg) = overlay_svg_ref.get_untracked() {
                let e: &web_sys::Element = svg.as_ref();
                let sr = e.get_bounding_client_rect();
                let sw = if sr.width() > 0.0 { sr.width() } else { a.vw };
                let sh = if sr.height() > 0.0 { sr.height() } else { a.vh };
                let _ = e.set_attribute("viewBox", &format!("0 0 {sw:.2} {sh:.2}"));
                let _ = e.set_attribute("preserveAspectRatio", "none");
            }

            let mut st = st_c.borrow_mut();

            // Check 12-stage grab/touch event before advancing timers/dt
            if grab_flag_c.swap(false, Ordering::Relaxed) {
                let stage = (grab_stage_c.load(Ordering::Relaxed) as usize).clamp(1, 12);
                st.grab_stage = stage;
                if stage <= 10 {
                    st.grab_override_rem = 2.8;
                } else if stage == 11 {
                    st.frozen = true;
                    st.grab_override_rem = 0.0;
                    bsod_active.set(true);
                    schedule_timer(FREEZE_10S_MS, &freeze_tid_c, &freeze_fired_c, &alive_c);
                } else {
                    st.frozen = false;
                    bsod_active.set(false);
                    cancel_timer(&start_tid_c, &start_fired_c);
                    cancel_timer(&idle_tid_c, &idle_fired_c);
                    cancel_timer(&freeze_tid_c, &freeze_fired_c);
                    st.active = false;
                    st.phase = GuidePhase::Finished;
                }
            }

            if st.frozen && freeze_fired_c.swap(false, Ordering::Relaxed) {
                cancel_timer(&freeze_tid_c, &freeze_fired_c);
                st.frozen = false;
                bsod_active.set(false);
            }

            let dt = if st.frozen { 0.0 } else { dt };

            if resized_this_tick {
                match st.phase {
                    GuidePhase::BTraverseToModelControls => {
                        st.segs = build_b_traverse_to_model_controls(&a, st.cur_x, st.cur_y);
                        st.seg_idx = 0;
                        st.seg_t = 0.0;
                    }
                    GuidePhase::CReturnToGh => {
                        st.segs = build_c_return_to_gh(&a, st.cur_x, st.cur_y);
                        st.seg_idx = 0;
                        st.seg_t = 0.0;
                    }
                    GuidePhase::EMoveToRightHud => {
                        st.segs = build_e_move_to_right_hud(&a, st.cur_x, st.cur_y);
                        st.seg_idx = 0;
                        st.seg_t = 0.0;
                    }
                    _ => {}
                }
            }

            // Phase C trigger: 60s break elapsed -> resume from left-side buttons and climb down back to GH INTERFACE
            if !st.frozen && !gh_now && st.phase == GuidePhase::CWait60s && idle_fired_c.swap(false, Ordering::Relaxed) {
                cancel_timer(&idle_tid_c, &idle_fired_c);
                let (fresh_a, _) = measure_anchors(pop_now, gh_now);
                *anc_c.borrow_mut() = fresh_a.clone();
                a = fresh_a;
                st.cur_x = a.dock1.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                st.cur_y = a.model_btn.top;
                st.segs = build_c_return_to_gh(&a, st.cur_x, st.cur_y);
                st.seg_idx = 0;
                st.seg_t = 0.0;
                st.phase = GuidePhase::CReturnToGh;
                st.phase_t = 0.0;
            }

            st.phase_t += dt;
            let mut msg: &'static str = "";
            let mut char_op = 1.0_f64;
            let mut bubble_op = 0.0_f64;
            let mut is_thought = false;
            let mut pose = PoseMode::IdleCalm;
            let mut need_raf = true;

            match st.phase {
                GuidePhase::AStartWait30s => {
                    // Render immediately at 0s on CV side with zoom thought/mind bubble
                    if st.anchors_ready && !st.positioned_cv {
                        st.positioned_cv = true;
                    }
                    st.cur_x = cv_start_x(&a);
                    st.cur_y = a.clean_btn.top;
                    msg = "Tip: Hold Ctrl on your keyboard and scroll your mouse wheel to zoom in and out.";
                    bubble_op = 1.0;
                    is_thought = true;
                    pose = PoseMode::IdleCalm;
                    if !st.frozen && start_fired_c.swap(false, Ordering::Relaxed) {
                        cancel_timer(&start_tid_c, &start_fired_c);
                        let (fresh_a, _) = measure_anchors(pop_now, gh_now);
                        *anc_c.borrow_mut() = fresh_a.clone();
                        a = fresh_a;
                        st.cur_x = cv_start_x(&a);
                        st.cur_y = a.clean_btn.top;
                        st.phase = GuidePhase::AOpeningMsg;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::AOpeningMsg => {
                    st.cur_x = cv_start_x(&a);
                    st.cur_y = a.clean_btn.top;
                    msg = "Hi! Do you want to interact with the background models?";
                    bubble_op = 1.0;
                    pose = PoseMode::IdleWave;
                    if st.phase_t >= 3.0 {
                        st.phase = GuidePhase::APromptCleanMsg;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::APromptCleanMsg => {
                    st.cur_y = a.clean_btn.top;
                    msg = "If you want to, click on Clean Everything.";
                    bubble_op = 1.0;
                    pose = PoseMode::PointAt(a.clean_btn.cx(), a.clean_btn.cy());
                    if st.phase_t >= 1.5 {
                        let (fresh_a, _) = measure_anchors(pop_now, gh_now);
                        *anc_c.borrow_mut() = fresh_a.clone();
                        a = fresh_a;
                        st.cur_y = a.clean_btn.top;
                        st.segs = build_a_walk_to_clean(&a, st.cur_x, st.cur_y);
                        st.seg_idx = 0;
                        st.seg_t = 0.0;
                        st.phase = GuidePhase::AWalkToClean;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::AWalkToClean => {
                    msg = "If you want to, click on Clean Everything.";
                    bubble_op = 1.0;
                    if let Some((nx, ny, pm, done)) = advance_segments(&mut st, dt) {
                        st.cur_x = nx;
                        st.cur_y = ny;
                        pose = pm;
                        if done {
                            st.cur_y = a.clean_btn.top;
                            st.phase = GuidePhase::APauseOnClean;
                            st.phase_t = 0.0;
                        }
                    } else {
                        st.cur_y = a.clean_btn.top;
                        st.phase = GuidePhase::APauseOnClean;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::APauseOnClean => {
                    st.cur_y = a.clean_btn.top;
                    msg = "If you want to, click on Clean Everything.";
                    bubble_op = 1.0;
                    pose = PoseMode::PointAt(a.clean_btn.cx(), a.clean_btn.cy());
                    if st.phase_t >= 2.0 {
                        let (fresh_a, _) = measure_anchors(pop_now, gh_now);
                        *anc_c.borrow_mut() = fresh_a.clone();
                        a = fresh_a;
                        st.cur_y = a.clean_btn.top;
                        st.segs = build_b_traverse_to_model_controls(&a, st.cur_x, st.cur_y);
                        st.seg_idx = 0;
                        st.seg_t = 0.0;
                        st.phase = GuidePhase::BTraverseToModelControls;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::BTraverseToModelControls => {
                    if let Some((nx, ny, pm, done)) = advance_segments(&mut st, dt) {
                        st.cur_x = nx;
                        st.cur_y = ny;
                        pose = pm;
                        if done {
                            st.cur_x = a.dock1.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                            st.cur_y = a.model_btn.top;
                            st.phase = GuidePhase::BModelControlsMsg;
                            st.phase_t = 0.0;
                        }
                    } else {
                        st.cur_x = a.dock1.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                        st.cur_y = a.model_btn.top;
                        st.phase = GuidePhase::BModelControlsMsg;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::BModelControlsMsg => {
                    st.cur_x = a.dock1.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                    st.cur_y = a.model_btn.top;
                    msg = "Hi, these are all the buttons so that you can control and change the model.";
                    bubble_op = 1.0;
                    pose = PoseMode::PointAt(a.model_btn.cx(), a.model_btn.cy());
                    if st.phase_t >= 4.5 {
                        st.phase = GuidePhase::CWait60s;
                        st.phase_t = 0.0;
                        schedule_timer(BREAK_60S_MS, &idle_tid_c, &idle_fired_c, &alive_c);
                    }
                }
                GuidePhase::CWait60s => {
                    st.cur_x = a.dock1.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                    st.cur_y = a.model_btn.top;
                    bubble_op = 0.0;
                    pose = PoseMode::IdleCalm;
                }
                GuidePhase::CReturnToGh => {
                    if let Some((nx, ny, pm, done)) = advance_segments(&mut st, dt) {
                        st.cur_x = nx;
                        st.cur_y = ny;
                        pose = pm;
                        if done {
                            st.cur_x = a.gh_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                            st.cur_y = a.gh_btn.top;
                            st.phase = GuidePhase::CPromptTryMore;
                            st.phase_t = 0.0;
                        }
                    } else {
                        st.cur_x = a.gh_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                        st.cur_y = a.gh_btn.top;
                        st.phase = GuidePhase::CPromptTryMore;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::CPromptTryMore => {
                    st.cur_x = a.gh_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                    st.cur_y = a.gh_btn.top;
                    msg = "Do you want to try the same activity / try more?";
                    bubble_op = 1.0;
                    pose = PoseMode::IdleWave;
                    if st.phase_t >= 2.5 {
                        st.phase = GuidePhase::CPromptClickHere;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::CPromptClickHere => {
                    st.cur_x = a.gh_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                    st.cur_y = a.gh_btn.top;
                    msg = "Click here.";
                    bubble_op = 1.0;
                    pose = PoseMode::PointAt(a.gh_btn.cx(), a.gh_btn.cy() + 8.0);
                }
                GuidePhase::DBallPrompt => {
                    st.cur_x = a.gh_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                    st.cur_y = a.gh_btn.top;
                    msg = "Can you see the orange ball? Go click it and hold it.";
                    bubble_op = 1.0;
                    pose = PoseMode::PointAt(a.ball_x, a.ball_y);

                    let cur_bp = ball_pos.get_untracked();
                    let dragging_now = dragging_ball.get_untracked();
                    let dist_sq = (cur_bp.0 - st.init_ball_pos.0).powi(2)
                        + (cur_bp.1 - st.init_ball_pos.1).powi(2)
                        + (cur_bp.2 - st.init_ball_pos.2).powi(2);
                    if (dragging_now && dist_sq > 0.000004) || dist_sq > 0.0004 {
                        st.phase = GuidePhase::DBallGood;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::DBallGood => {
                    st.cur_x = a.gh_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                    st.cur_y = a.gh_btn.top;
                    msg = "Good.";
                    bubble_op = 1.0;
                    pose = PoseMode::IdleWave;
                    if st.phase_t >= 3.5 {
                        st.phase = GuidePhase::DBallExplore;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::DBallExplore => {
                    st.cur_x = a.gh_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                    st.cur_y = a.gh_btn.top;
                    msg = "Now you can explore how it works.";
                    bubble_op = 1.0;
                    pose = PoseMode::IdleWave;
                    if st.phase_t >= 2.0 {
                        let (fresh_a, _) = measure_anchors(pop_now, gh_now);
                        *anc_c.borrow_mut() = fresh_a.clone();
                        a = fresh_a;
                        st.cur_x = a.gh_btn.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                        st.cur_y = a.switch_top;
                        st.segs = build_e_move_to_right_hud(&a, st.cur_x, st.cur_y);
                        st.seg_idx = 0;
                        st.seg_t = 0.0;
                        st.phase = GuidePhase::EMoveToRightHud;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::EMoveToRightHud => {
                    if let Some((nx, ny, pm, done)) = advance_segments(&mut st, dt) {
                        st.cur_x = nx;
                        st.cur_y = ny;
                        pose = pm;
                        if done {
                            let (fresh_a, _) = measure_anchors(pop_now, gh_now);
                            *anc_c.borrow_mut() = fresh_a.clone();
                            a = fresh_a;
                            st.cur_x = a.gh_right_bar.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                            st.cur_y = a.gh_right_top;
                            st.segs = build_e_escalating_jumps(&a);
                            st.seg_idx = 0;
                            st.seg_t = 0.0;
                            st.phase = GuidePhase::EEscalatingJumps;
                            st.phase_t = 0.0;
                        }
                    } else {
                        let (fresh_a, _) = measure_anchors(pop_now, gh_now);
                        *anc_c.borrow_mut() = fresh_a.clone();
                        a = fresh_a;
                        st.cur_x = a.gh_right_bar.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                        st.cur_y = a.gh_right_top;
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
                        pose = match pm {
                            PoseMode::JumpPointUp(_, _) => {
                                PoseMode::JumpPointUp(a.scripts_target_x, a.scripts_target_y)
                            }
                            other => other,
                        };
                        if done {
                            st.cur_x = a.gh_right_bar.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                            st.cur_y = a.gh_right_top;
                            st.phase = GuidePhase::EFinalAbove1;
                            st.phase_t = 0.0;
                        }
                    } else {
                        st.cur_x = a.gh_right_bar.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                        st.cur_y = a.gh_right_top;
                        st.phase = GuidePhase::EFinalAbove1;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::EFinalAbove1 => {
                    st.cur_x = a.gh_right_bar.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                    st.cur_y = a.gh_right_top;
                    msg = "Okay, can you see above?";
                    bubble_op = 1.0;
                    pose = PoseMode::PointAt(a.scripts_target_x, a.scripts_target_y);
                    if st.phase_t >= 2.0 {
                        st.phase = GuidePhase::EFinalAbove2;
                        st.phase_t = 0.0;
                    }
                }
                GuidePhase::EFinalAbove2 => {
                    st.cur_x = a.gh_right_bar.cx().clamp(28.0, (a.vw - 28.0).max(28.0));
                    st.cur_y = a.gh_right_top;
                    msg = "The above are few more scripts for you to explore.";
                    if st.grab_override_rem > 0.0 {
                        st.phase_t = st.phase_t.min(4.4);
                    }
                    bubble_op = if st.phase_t < 4.7 {
                        1.0
                    } else {
                        ((5.0 - st.phase_t) / 0.3).clamp(0.0, 1.0)
                    };
                    char_op = bubble_op;
                    pose = PoseMode::PointAt(a.scripts_target_x, a.scripts_target_y);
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

            // Global 12-stage grab/touch Easter egg override (Stages 1-10 dialogue, Stage 11 BSOD 10s, Stage 12 vanish)
            if !st.frozen && st.grab_override_rem > 0.0 && char_op > 0.05 {
                st.grab_override_rem = (st.grab_override_rem - dt).max(0.0);
                msg = match st.grab_stage {
                    1 => "Hands off.",
                    2 => "Seriously, stop poking me.",
                    3 => "I said don't touch.",
                    4 => "Ouch! Watch it with those clicks.",
                    5 => "Dude, seriously?",
                    6 => "Damn bro, I told you not to do that.",
                    7 => "Quit dragging me around this instant.",
                    8 => "You are really pushing your luck here, pal.",
                    9 => "Back off right now, or I'm logging your IP.",
                    10 => "I will call the FBI. Step away before I crash this whole window on you.",
                    _ => "I will call the FBI. Step away before I crash this whole window on you.",
                };
                bubble_op = 1.0;
                is_thought = false;
            }

            set_attr(
                &hitbox_ref.get_untracked().map(|e| e.unchecked_into()),
                "pointer-events",
                if char_op > 0.1 && !st.frozen { "auto" } else { "none" },
            );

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

            if let Some(b_el) = bubble_ref.get_untracked() {
                if let Some(txt_el) = bubble_text_ref.get_untracked() {
                    let mut last_m = last_msg_c.borrow_mut();
                    if *last_m != msg {
                        txt_el.set_text_content(Some(msg));
                        *last_m = msg.to_string();
                    }
                }
                let mut last_th = last_thought_c.borrow_mut();
                if *last_th != is_thought {
                    b_el.set_class_name(if is_thought {
                        "cv-guide-bubble is-thought"
                    } else {
                        "cv-guide-bubble"
                    });
                    *last_th = is_thought;
                }
                let style = web_sys::HtmlElement::style(&b_el);
                let half_w = if is_thought { 134.0_f64 } else { 124.0_f64 };
                let bx = st.cur_x.clamp(12.0 + half_w, (a.vw - 12.0 - half_w).max(12.0 + half_w));
                let by = if is_thought {
                    (st.cur_y - 92.0).clamp(66.0, (a.vh - 28.0).max(66.0))
                } else {
                    (st.cur_y - 78.0).clamp(58.0, (a.vh - 20.0).max(58.0))
                };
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

    // Lifecycle Effect: Phase A starts on MY CV entry with 30s wait; Phase D starts immediately on GH INTERFACE click
    Effect::new({
        let anc_c = anchor_rc.clone();
        let st_c = state_rc.clone();
        let raf_c = raf_cell.clone();
        let raf_id_c = raf_id_arc.clone();
        let start_tid_c = start_timer_id_arc.clone();
        let start_fired_c = start_timer_fired_arc.clone();
        let idle_tid_c = idle_timer_id_arc.clone();
        let idle_fired_c = idle_timer_fired_arc.clone();
        let freeze_tid_c = freeze_timer_id_arc.clone();
        let freeze_fired_c = freeze_timer_fired_arc.clone();
        let last_ms_c = last_ms_rc.clone();
        let alive_c = alive_arc.clone();
        move |_| {
            let vis = visible.get();
            let seq = run_seq.get();
            let gh_now = is_gh.get();
            let pop = has_popover.get();

            if !vis || seq == 0 {
                let mut st = st_c.borrow_mut();
                st.active = false;
                st.frozen = false;
                st.phase = GuidePhase::Finished;
                bsod_active.set(false);
                cancel_timer(&start_tid_c, &start_fired_c);
                cancel_timer(&idle_tid_c, &idle_fired_c);
                cancel_timer(&freeze_tid_c, &freeze_fired_c);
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

            let seq_changed = st.last_seq != seq;
            let switched_to_gh = gh_now && !st.last_is_gh;
            let switched_to_cv = !gh_now && st.last_is_gh;
            st.last_seq = seq;
            st.last_is_gh = gh_now;

            let should_restart_cv = !gh_now && (seq_changed || switched_to_cv || !st.active);

            if switched_to_gh {
                cancel_timer(&start_tid_c, &start_fired_c);
                cancel_timer(&idle_tid_c, &idle_fired_c);
                st.active = true;
                st.phase = GuidePhase::DBallPrompt;
                st.phase_t = 0.0;
                st.segs.clear();
                st.seg_idx = 0;
                st.seg_t = 0.0;
                st.cur_x = next_a.gh_btn.cx().clamp(28.0, (next_a.vw - 28.0).max(28.0));
                st.cur_y = next_a.gh_btn.top;
                st.init_ball_pos = ball_pos.get_untracked();
                *last_ms_c.borrow_mut() = None;
                ensure_raf_running(&raf_c, &raf_id_c);
            } else if should_restart_cv {
                cancel_timer(&start_tid_c, &start_fired_c);
                cancel_timer(&idle_tid_c, &idle_fired_c);
                st.active = true;
                st.positioned_cv = ready;
                st.phase = GuidePhase::AStartWait30s;
                st.phase_t = 0.0;
                st.segs.clear();
                st.seg_idx = 0;
                st.seg_t = 0.0;
                st.cur_x = cv_start_x(&next_a);
                st.cur_y = next_a.clean_btn.top;
                *last_ms_c.borrow_mut() = None;
                schedule_timer(START_WAIT_MS, &start_tid_c, &start_fired_c, &alive_c);
                ensure_raf_running(&raf_c, &raf_id_c);
            }
        }
    });

    on_cleanup({
        let alive_c = alive_arc.clone();
        let raf_id_c = raf_id_arc.clone();
        let start_tid_c = start_timer_id_arc.clone();
        let start_fired_c = start_timer_fired_arc.clone();
        let idle_tid_c = idle_timer_id_arc.clone();
        let idle_fired_c = idle_timer_fired_arc.clone();
        let freeze_tid_c = freeze_timer_id_arc.clone();
        let freeze_fired_c = freeze_timer_fired_arc.clone();
        move || {
            alive_c.store(false, Ordering::Relaxed);
            cleanup_dom_listeners();
            cancel_timer(&start_tid_c, &start_fired_c);
            cancel_timer(&idle_tid_c, &idle_fired_c);
            cancel_timer(&freeze_tid_c, &freeze_fired_c);
            let id = raf_id_c.swap(0, Ordering::Relaxed);
            if id != 0 {
                if let Some(win) = web_sys::window() {
                    let _ = win.cancel_animation_frame(id);
                }
            }
        }
    });

    let grab_flag_cb = grab_flag_arc.clone();
    let grab_stage_cb = grab_stage_arc.clone();

    view! {
        <div class="cv-guide-layer" aria-hidden="true">
            <svg node_ref=overlay_svg_ref class="cv-guide-svg" viewBox="0 0 1280 800" fill="none">
                <g node_ref=root_g_ref opacity="0">
                    <g node_ref=char_g_ref stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round">
                        <rect
                            node_ref=hitbox_ref
                            class="cv-guide-hitbox"
                            x="-22"
                            y="-76"
                            width="44"
                            height="74"
                            rx="10"
                            fill="transparent"
                            stroke="none"
                            on:pointerdown=move |ev: web_sys::PointerEvent| {
                                ev.stop_propagation();
                                ev.prevent_default();
                                if bsod_active.get_untracked() {
                                    return;
                                }
                                let mut stage = 1_usize;
                                grab_count.update(|c| {
                                    *c = c.saturating_add(1).min(12);
                                    stage = *c;
                                });
                                if stage == 11 {
                                    bsod_active.set(true);
                                }
                                grab_stage_cb.store(stage as i32, Ordering::Relaxed);
                                grab_flag_cb.store(true, Ordering::Relaxed);
                            }
                        />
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
                <span class="cv-guide-thought-dot1"></span>
                <span class="cv-guide-thought-dot2"></span>
            </div>

            <Show when=move || bsod_active.get()>
                <div
                    class="cv-guide-bsod"
                    role="alert"
                    on:pointerdown=move |ev| {
                        ev.stop_propagation();
                        ev.prevent_default();
                    }
                    on:click=move |ev| {
                        ev.stop_propagation();
                        ev.prevent_default();
                    }
                >
                    <div class="cv-guide-bsod-face">":("</div>
                    <div class="cv-guide-bsod-title">"YOU PUSHED YOUR LUCK PAST THE LIMIT."</div>
                    <div class="cv-guide-bsod-sub">
                        "System temporarily frozen for 10 seconds due to excessive stick-figure poking..."
                    </div>
                </div>
            </Show>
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
        // Zero residual vertical offset upon landing
        return Some((last.x1, last.y1, PoseMode::IdleCalm, true));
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
        SegKind::Hop(_) => PoseMode::JumpPointUp(seg.x1, seg.y1 - 240.0),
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

    let (lean, bob, hip_y, leg_l_d, leg_r_d, arm_l_d, arm_r_d) = match pose {
        PoseMode::IdleCalm => {
            let br = (time_s * 1.8).sin() * 1.2 * amp;
            let hy = -22.0 + br * 0.4;
            (
                0.0,
                br,
                hy,
                format!("M 0 {hy:.1} L -6 -11 L -10 0"),
                format!("M 0 {hy:.1} L 6 -11 L 10 0"),
                "M 0 -43 L -10 -31 L -12 -18".to_string(),
                "M 0 -43 L 10 -31 L 12 -18".to_string(),
            )
        }
        PoseMode::IdleWave => {
            let br = (time_s * 2.4).sin() * 1.8 * amp;
            let sw = (time_s * 3.0).sin() * 4.5 * amp;
            let hy = -22.0 + br * 0.4;
            (
                0.0,
                br,
                hy,
                format!("M 0 {hy:.1} L -6 -11 L -10 0"),
                format!("M 0 {hy:.1} L 6 -11 L 10 0"),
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
            let hy = -22.0 + rb * 0.4;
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
                hy,
                format!("M 0 {hy:.1} L {lkx:.1} {lky:.1} L {lfx:.1} 0"),
                format!("M 0 {hy:.1} L {rkx:.1} {rky:.1} L {rfx:.1} 0"),
                format!(
                    "M {lean:.1} -43 L {:.1} -33 L {:.1} -24",
                    lean - s * 10.0 * d,
                    lean + (4.0 - s * 13.0) * d
                ),
                format!(
                    "M {lean:.1} -43 L {:.1} -33 L {:.1} -24",
                    lean + s * 10.0 * d,
                    lean + (6.0 + s * 13.0) * d
                ),
            )
        }
        PoseMode::DropOrClimb => {
            let p = time_s * 9.5;
            let s = p.sin();
            let hy = -22.0 + s.abs() * -1.0;
            (
                3.0,
                s.abs() * -2.0,
                hy,
                format!("M 0 {hy:.1} L -5 {:.1} L -2 {:.1}", -12.0 + s * 4.0, (s * 4.0).min(0.0)),
                format!("M 0 {hy:.1} L 8 {:.1} L 6 {:.1}", -12.0 - s * 4.0, (-s * 4.0).min(0.0)),
                format!("M 3 -43 L 9 {:.1} L 13 {:.1}", -48.0 - s * 8.0, -56.0 - s * 9.0),
                format!("M 3 -43 L 9 {:.1} L 13 {:.1}", -48.0 + s * 8.0, -56.0 + s * 9.0),
            )
        }
        PoseMode::JumpPointUp(tx, ty) => {
            let dx = tx - px;
            let dy = (ty - py).clamp(-260.0, -30.0);
            let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
            let ang = dy.atan2(dx.abs().max(10.0));
            let len = 30.0;
            let sh_x = 2.0 * dir;
            let sh_y = -43.0;
            let ex = sh_x + dir * ang.cos() * (len * 0.55);
            let ey = sh_y + ang.sin() * (len * 0.55);
            let hx = sh_x + dir * ang.cos() * len;
            let hy_arm = sh_y + ang.sin() * len;
            (
                2.0 * dir,
                -2.0,
                -23.0,
                "M 0 -23 L -7 -13 L -9 -2".to_string(),
                "M 0 -23 L 8 -13 L 10 -2".to_string(),
                format!("M {sh_x:.1} -43 L {:.1} -52 L {:.1} -60", sh_x - 10.0 * dir, sh_x - 14.0 * dir),
                format!("M {sh_x:.1} {sh_y:.1} L {ex:.1} {ey:.1} L {hx:.1} {hy_arm:.1}"),
            )
        }
        PoseMode::PointAt(tx, ty) => {
            let dx = tx - px;
            let dy = (ty - py).clamp(-260.0, 60.0);
            let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
            let lean = 3.0 * dir;
            let br = 0.8 * (time_s * 2.5).sin() * amp;
            let hy = -22.0 + br * 0.4;
            let sh_x = lean;
            let sh_y = -43.0;
            let ang = dy.atan2(dx.abs().max(8.0));
            let len = (dx.hypot(dy)).clamp(20.0, 34.0);
            let ex = sh_x + dir * ang.cos() * (len * 0.55);
            let ey = sh_y + ang.sin() * (len * 0.55);
            let hx = sh_x + dir * ang.cos() * len;
            let hy_arm = sh_y
                + ang.sin() * len
                + smoothstep(((time_s * 3.0).sin() + 1.0) * 0.5) * 1.8 * amp;
            (
                lean,
                br,
                hy,
                format!("M 0 {hy:.1} L -6 -11 L -9 0"),
                format!("M 0 {hy:.1} L 6 -11 L 9 0"),
                format!(
                    "M {lean:.1} -43 L {:.1} -30 L {:.1} -18",
                    lean - 10.0 * dir,
                    lean - 12.0 * dir
                ),
                format!("M {sh_x:.1} {sh_y:.1} L {ex:.1} {ey:.1} L {hx:.1} {hy_arm:.1}"),
            )
        }
    };

    set_attr(
        &char_g_ref.get_untracked().map(|e| e.unchecked_into()),
        "transform",
        &format!("translate({px:.2}, {py:.2})"),
    );
    set_attr(&leg_l_ref.get_untracked().map(|e| e.unchecked_into()), "d", &leg_l_d);
    set_attr(&leg_r_ref.get_untracked().map(|e| e.unchecked_into()), "d", &leg_r_d);
    if let Some(t_el) = torso_ref.get_untracked() {
        let e: &web_sys::Element = t_el.as_ref();
        let _ = e.set_attribute("x1", &format!("{lean:.1}"));
        let _ = e.set_attribute("y1", &format!("{:.1}", -46.0 + bob));
        let _ = e.set_attribute("x2", "0");
        let _ = e.set_attribute("y2", &format!("{hip_y:.1}"));
    }
    set_attr(&arm_l_ref.get_untracked().map(|e| e.unchecked_into()), "d", &arm_l_d);
    set_attr(&arm_r_ref.get_untracked().map(|e| e.unchecked_into()), "d", &arm_r_d);
    set_attr(
        &head_g_ref.get_untracked().map(|e| e.unchecked_into()),
        "transform",
        &format!("translate({:.1}, {:.1})", lean * 1.15, -59.0 + bob),
    );
}
