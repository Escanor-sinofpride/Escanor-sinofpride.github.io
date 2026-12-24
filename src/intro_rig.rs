use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = IntroString, js_name = init)]
    pub fn matter_string_init(ax: f64, ry: f64);
    #[wasm_bindgen(js_namespace = IntroString, js_name = resize)]
    pub fn matter_string_resize(ax: f64, ry: f64);
    #[wasm_bindgen(js_namespace = IntroString, js_name = startDrag)]
    pub fn matter_string_start_drag(x: f64, y: f64);
    #[wasm_bindgen(js_namespace = IntroString, js_name = moveDrag)]
    pub fn matter_string_move_drag(x: f64, y: f64);
    #[wasm_bindgen(js_namespace = IntroString, js_name = endDrag)]
    pub fn matter_string_end_drag() -> bool;
    #[wasm_bindgen(js_namespace = IntroString, js_name = triggerPull)]
    pub fn matter_string_trigger_pull();
    #[wasm_bindgen(js_namespace = IntroString, js_name = step)]
    pub fn matter_string_step(dt_ms: f64) -> js_sys::Array;
    #[wasm_bindgen(js_namespace = IntroString, js_name = destroy)]
    pub fn matter_string_destroy();
}

/// Checks if `?debug=1` is present in the URL query string (slows animations to 0.25x).
pub fn is_debug_slowmo() -> bool {
    web_sys::window()
        .and_then(|w| w.location().search().ok())
        .map(|s| s.contains("debug=1"))
        .unwrap_or(false)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IntroPage {
    MeetDave,
    CardDeck,
    FiveCards,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum IntroAction {
    Idle,
    SwitchingBulb { elapsed: f64 },
    PullingString { elapsed: f64, lifted: bool },
    PressingDeck { elapsed: f64 },
    TappingCard { idx: usize, elapsed: f64 },
    ReturningToDeck { elapsed: f64, done: bool },
    ReturningToMeetDave { elapsed: f64, done: bool },
}

/// Clamped 2-bone IK: target distance is clamped to [24, L1 + L2 - 6] so the elbow never
/// hyperextends or spikes into a sharp triangle, and routes clear of Dave's head.
pub fn solve_two_bone_ik_safe(
    sx: f64,
    sy: f64,
    hx: f64,
    hy: f64,
    tx: f64,
    ty: f64,
    l1: f64,
    l2: f64,
    bend_sign: f64,
) -> (f64, f64, f64, f64) {
    let dx = tx - sx;
    let dy = ty - sy;
    let raw_d = dx.hypot(dy).max(1.0);
    let ux = dx / raw_d;
    let uy = dy / raw_d;

    let max_reach = (l1 + l2) - 6.0;
    let d = raw_d.clamp(64.0, max_reach);
    let ik_tx = sx + ux * d;
    let ik_ty = sy + uy * d;

    // Keep elbow angle obtuse/natural (never fold into a sharp V)
    let cos_a = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-0.78, 0.78);
    let a = cos_a.acos();
    let base_angle = dy.atan2(dx);
    // When pointing at a low target (e.g. bottom-right Deck Box), bend elbow upward/outward
    let effective_bend = if ty > sy - 10.0 { -bend_sign } else { bend_sign };
    let theta = base_angle + effective_bend * a;
    let mut elbow_x = sx + l1 * theta.cos();
    let mut elbow_y = sy + l1 * theta.sin();

    // Never cross Dave's head: keep elbow outside the head circle
    let hdx = elbow_x - hx;
    let hdy = elbow_y - hy;
    let hdist = hdx.hypot(hdy);
    if hdist < 32.0 {
        elbow_x = hx + bend_sign * 34.0;
        elbow_y = elbow_y.max(hy + 12.0);
    }

    (elbow_x, elbow_y, ik_tx, ik_ty)
}

pub fn ease_out_cubic(t: f64) -> f64 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

#[inline]
pub fn set_attr(el: &Option<web_sys::Element>, name: &str, val: &str) {
    if let Some(e) = el {
        let _ = e.set_attribute(name, val);
    }
}
