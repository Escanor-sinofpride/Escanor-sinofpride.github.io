use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__rhinoViewport"], js_name = init)]
    pub fn three_init(canvas_id: &str, is_light: bool, reduced_motion: bool);

    #[wasm_bindgen(js_namespace = ["window", "__rhinoViewport"], js_name = updateState)]
    pub fn three_update_state(kinds_json: &str, count: f64, twist: f64, height: f64);

    #[wasm_bindgen(js_namespace = ["window", "__rhinoViewport"], js_name = orbitDelta)]
    pub fn three_orbit_delta(dx: f64, dy: f64);

    #[wasm_bindgen(js_namespace = ["window", "__rhinoViewport"], js_name = zoomDelta)]
    pub fn three_zoom_delta(delta: f64);

    #[wasm_bindgen(js_namespace = ["window", "__rhinoViewport"], js_name = pointerDown3d)]
    pub fn three_pointer_down_3d(cx: f64, cy: f64, shift_key: bool) -> bool;

    #[wasm_bindgen(js_namespace = ["window", "__rhinoViewport"], js_name = pointerMove3d)]
    pub fn three_pointer_move_3d(cx: f64, cy: f64, shift_key: bool) -> bool;

    #[wasm_bindgen(js_namespace = ["window", "__rhinoViewport"], js_name = pointerUp3d)]
    pub fn three_pointer_up_3d() -> bool;

    #[wasm_bindgen(js_namespace = ["window", "__rhinoViewport"], js_name = setTheme)]
    pub fn three_set_theme(is_light: bool);

    #[wasm_bindgen(js_namespace = ["window", "__rhinoViewport"], js_name = setPaused)]
    pub fn three_set_paused(paused: bool);

    #[wasm_bindgen(js_namespace = ["window", "__rhinoViewport"], js_name = updateGhSandbox)]
    pub fn three_update_gh_sandbox(payload_json: &str);

    #[wasm_bindgen(js_namespace = ["window", "__rhinoViewport"], js_name = setModelConfig)]
    pub fn three_set_model_config(key: &str, visible: bool, count: f64, twist: f64, height: f64);

    #[wasm_bindgen(js_namespace = ["window", "__rhinoViewport"], js_name = focusModel)]
    pub fn three_focus_model(key: &str);

    #[wasm_bindgen(js_namespace = ["window", "__rhinoViewport"], js_name = isolateModel)]
    pub fn three_isolate_model(key: &str, count: f64, twist: f64, height: f64);
}
