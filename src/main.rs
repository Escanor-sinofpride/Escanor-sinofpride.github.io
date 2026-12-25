mod data;
mod gh_sandbox;
mod graph;
mod intro;
mod intro_cards;
mod intro_rig;
mod three_bridge;

use std::cell::RefCell;
use std::rc::Rc;

use leptos::html::Canvas;
use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use crate::data::{
    create_category_node, initial_edges, initial_nodes, LightboxItem, NodeKind, PatchEdge,
    PatchNode, PortType, SkillChartMode, BOOK_SHEETS, CERT_TILES, COPYRIGHT_TILES,
    MTECH_BOOK_PDF_URL, SHEET_PROJECTS, SKILL_RATINGS, STAGES,
};
use crate::graph::{
    compute_all_wired_3d_kinds, compute_traced_nodes, dom_cv_port_world_pos, draw_graph_canvas,
    effective_node_height, evaluate_result_viewer, hit_test_edge, port_position, CameraState,
    WirePreview,
};
use crate::gh_sandbox::{
    auto_arrange_gh_nodes, evaluate_gh_sandbox, evaluate_gh_sandbox_at, initial_gh_edges,
    initial_gh_nodes, node_status, template_graph, GhEdge, GhKind, GhNode, GhStatus, GhTab,
    GH_TEMPLATES,
};
use crate::three_bridge::{
    three_focus_model, three_init, three_isolate_model, three_orbit_delta, three_pointer_down_3d,
    three_pointer_move_3d, three_pointer_up_3d, three_set_model_config, three_set_paused,
    three_set_theme, three_update_gh_sandbox, three_update_state, three_zoom_delta,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StoryStage {
    Intro,
    Workspace,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WorkspaceMode {
    GhInterface,
    MyCv,
}

#[derive(Clone, Debug)]
enum DragMode {
    None,
    OrbitBg {
        last_x: f64,
        last_y: f64,
    },
    Pan {
        start_x: f64,
        start_y: f64,
        orig_pan_x: f64,
        orig_pan_y: f64,
    },
    Node {
        id: String,
        start_x: f64,
        start_y: f64,
        orig_nx: f64,
        orig_ny: f64,
        moved: bool,
    },
    Resize {
        id: String,
        start_x: f64,
        start_y: f64,
        orig_w: f64,
        orig_h: f64,
    },
    Wire {
        from_node: String,
        from_port: usize,
        port_type: PortType,
    },
}

fn prefers_reduced_motion() -> bool {
    let Some(win) = web_sys::window() else {
        return false;
    };
    win.match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .map(|mql| mql.matches())
        .unwrap_or(false)
}

fn load_initial_theme_is_light() -> bool {
    let Some(win) = web_sys::window() else {
        return false;
    };
    if let Ok(Some(storage)) = win.local_storage() {
        if let Ok(Some(val)) = storage.get_item("debansu_theme") {
            return val == "light";
        }
    }
    false
}

fn apply_theme_to_dom(is_light: bool) {
    let theme = if is_light { "light" } else { "dark" };
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Some(el) = doc.document_element() {
                let _ = el.set_attribute("data-theme", theme);
            }
        }
        if let Ok(Some(storage)) = win.local_storage() {
            let _ = storage.set_item("debansu_theme", theme);
        }
    }
}

fn screen_to_world(client_x: f64, client_y: f64, cam: CameraState) -> (f64, f64) {
    let (c_left, c_top) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector(".graph-canvas").ok().flatten())
        .map(|c| {
            let r = c.get_bounding_client_rect();
            (r.left(), r.top())
        })
        .unwrap_or((0.0, 0.0));
    (
        (client_x - c_left - cam.pan_x) / cam.zoom.max(0.1),
        (client_y - c_top - cam.pan_y) / cam.zoom.max(0.1),
    )
}

/// Single coordinate authority for Grasshopper socket pin centers in world/canvas space.
fn gh_socket_world_pos(n: &GhNode, is_out: bool, port_idx: usize) -> (f64, f64) {
    let x = if is_out { n.x + 229.5 } else { n.x + 0.5 };
    let y = n.y + 83.0 + (port_idx as f64) * 26.0;
    (x, y)
}

fn render_skills_visual(mode: SkillChartMode) -> AnyView {
    match mode {
        SkillChartMode::Bars => view! {
            <div>
                {SKILL_RATINGS.iter().map(|s| {
                    let pct = (s.score as u16) * 10;
                    view! {
                        <div class="skill-bar-row" title=s.name>
                            <span class="skill-bar-label">{s.short}</span>
                            <div class="skill-bar-track">
                                <div class="skill-bar-fill" style=format!("width: {pct}%;")></div>
                            </div>
                            <span class="skill-bar-val">{format!("{}/10", s.score)}</span>
                        </div>
                    }
                }).collect_view()}
            </div>
        }
        .into_any(),
        SkillChartMode::Radar => {
            let cx = 135.0_f64;
            let cy = 92.0_f64;
            let r_max = 62.0_f64;
            let n = SKILL_RATINGS.len() as f64;

            let mut poly_pts = Vec::new();
            let mut axes = Vec::new();
            for (i, s) in SKILL_RATINGS.iter().enumerate() {
                let ang = -std::f64::consts::FRAC_PI_2 + (i as f64 / n) * std::f64::consts::TAU;
                let frac = (s.score as f64) / 10.0;
                let px = cx + r_max * frac * ang.cos();
                let py = cy + r_max * frac * ang.sin();
                poly_pts.push(format!("{px:.1},{py:.1}"));

                let ax = cx + r_max * ang.cos();
                let ay = cy + r_max * ang.sin();
                let lx = cx + (r_max + 17.0) * ang.cos();
                let ly = cy + (r_max + 12.0) * ang.sin();
                axes.push((ax, ay, lx, ly, s.short, s.score));
            }
            let poly_str = poly_pts.join(" ");

            view! {
                <svg class="radar-svg" viewBox="0 0 270 185">
                    {[0.3, 0.6, 0.8, 1.0].into_iter().map(|ring| view! {
                        <circle
                            cx=cx cy=cy r=r_max * ring
                            fill="none"
                            stroke="var(--border-subtle)"
                            stroke-width="1"
                        />
                    }).collect_view()}

                    {axes.iter().map(|(ax, ay, lx, ly, label, score)| view! {
                        <g>
                            <line
                                x1=cx y1=cy x2=*ax y2=*ay
                                stroke="var(--border-subtle)"
                                stroke-width="1"
                            />
                            <text
                                x=*lx y=*ly
                                text-anchor="middle"
                                dominant-baseline="middle"
                                fill="var(--text-secondary)"
                                font-size="7.5"
                                font-family="JetBrains Mono, monospace"
                            >
                                {format!("{label} {score}")}
                            </text>
                        </g>
                    }).collect_view()}

                    <polygon
                        points=poly_str
                        fill="rgba(45, 212, 191, 0.24)"
                        stroke="var(--accent-teal)"
                        stroke-width="1.8"
                    />
                </svg>
            }
            .into_any()
        }
    }
}

#[component]
fn App() -> impl IntoView {
    let reduced_motion = prefers_reduced_motion();
    let debug_enabled = web_sys::window()
        .and_then(|w| w.location().search().ok())
        .map(|s| s.contains("debug=1"))
        .unwrap_or(false);
    let is_light = RwSignal::new(load_initial_theme_is_light());
    apply_theme_to_dom(is_light.get_untracked());
    let story_stage = RwSignal::new(StoryStage::Intro);
    let workspace_mode = RwSignal::new(WorkspaceMode::MyCv);
    let vp_ref = NodeRef::<leptos::html::Div>::new();

    // Stage 4: GH Sandbox state
    let gh_nodes = RwSignal::new(initial_gh_nodes());
    let gh_edges = RwSignal::new(initial_gh_edges());
    let gh_active_tab = RwSignal::new(GhTab::Params);
    let gh_wire_from = RwSignal::new(Option::<(String, usize)>::None);
    // (src_id, src_port, src_is_out, x0, y0, x1, y1, snapped)
    let gh_wire_drag = RwSignal::new(Option::<(String, usize, bool, f64, f64, f64, f64, bool)>::None);
    let gh_hover_notch = RwSignal::new(Option::<(String, usize, bool)>::None);
    let gh_drag = RwSignal::new(Option::<(String, f64, f64, f64, f64)>::None);
    let dragging_3d_handle = RwSignal::new(false);
    let gh_attr_pos = RwSignal::new((0.8_f64, 0.18_f64, 0.4_f64));

    // Sync 3D draggable attractor handle continuously into readout state (no quantization / no full rebuild while dragging)
    {
        let cb = Closure::wrap(Box::new(move |x: f64, y: f64, z: f64| {
            gh_attr_pos.set((x, y, z));
        }) as Box<dyn FnMut(f64, f64, f64)>);
        if let Some(win) = web_sys::window() {
            let _ = js_sys::Reflect::set(&win, &"__ghSyncPoint".into(), cb.as_ref());
        }
        cb.forget();
    }
    let gh_uid = RwSignal::new(100_usize);
    let gh_selected = RwSignal::new(Vec::<String>::new());
    let gh_clipboard = RwSignal::new(Vec::<GhNode>::new());
    let gh_undo = RwSignal::new(Vec::<(Vec<GhNode>, Vec<GhEdge>)>::new());
    let gh_redo = RwSignal::new(Vec::<(Vec<GhNode>, Vec<GhEdge>)>::new());
    let gh_search = RwSignal::new(Option::<(f64, f64)>::None);
    let gh_search_q = RwSignal::new(String::new());
    let gh_ctx_menu = RwSignal::new(Option::<(String, f64, f64)>::None);
    let gh_tpl_replace = RwSignal::new(true);

    // Bottom-left Per-Model 3D Controls Dock state
    // (key, label, color, visible, count, twist, height)
    let active_model_pop = RwSignal::new(Option::<String>::None);
    let model_cfgs = RwSignal::new(vec![
        ("projects".to_string(), "Waffle", "#f97316", true, 8.0_f64, 0.35_f64, 1.0_f64),
        ("experience".to_string(), "Terrain", "#f472b6", true, 8.0, 0.35, 1.0),
        ("skills".to_string(), "Skill Towers", "#22c55e", true, 8.0, 0.35, 1.0),
        ("education".to_string(), "Floor Plates", "#a855f7", true, 8.0, 0.35, 1.0),
        ("planes".to_string(), "Planes", "#eab308", true, 8.0, 0.35, 1.0),
        ("competitions".to_string(), "Massing", "#38bdf8", true, 8.0, 0.35, 1.0),
    ]);

    let nodes = RwSignal::new(initial_nodes());
    let edges = RwSignal::new(initial_edges());
    let next_uid = RwSignal::new(40_usize);
    let cv_clean_mode = RwSignal::new(false);
    let waffle_isolated = RwSignal::new(true);
    let clean_btn_ref = NodeRef::<leptos::html::Button>::new();
    let cv_guide_step = RwSignal::new(0_u8);
    let cv_guide_gen = RwSignal::new(0_usize);
    let cv_guide_shown_once = RwSignal::new(false);
    let cv_step2_pos = RwSignal::new((0.0_f64, 0.0_f64, 0.0_f64));

    let update_step2_pos = move || {
        if let Some(btn) = clean_btn_ref.get_untracked() {
            let el: &web_sys::Element = btn.as_ref();
            let rect = el.get_bounding_client_rect();
            if rect.width() > 0.0 && rect.height() > 0.0 {
                let vw = web_sys::window()
                    .and_then(|w| w.inner_width().ok())
                    .and_then(|v| v.as_f64())
                    .unwrap_or(1280.0);
                let half_w = 122.0_f64;
                let btn_cx = rect.left() + rect.width() * 0.5;
                let clamped_cx = btn_cx.clamp(12.0 + half_w, (vw - 12.0 - half_w).max(12.0 + half_w));
                let arrow_dx = (btn_cx - clamped_cx).clamp(-half_w + 18.0, half_w - 18.0);
                cv_step2_pos.set((clamped_cx, rect.top(), arrow_dx));
            }
        }
    };

    let dismiss_cv_guide = move || {
        cv_guide_gen.update(|g| *g += 1);
        cv_guide_step.set(0);
    };

    let start_cv_guide = move |force: bool| {
        if !force && cv_guide_shown_once.get_untracked() {
            return;
        }
        cv_guide_shown_once.set(true);
        let next_gen = cv_guide_gen.get_untracked() + 1;
        cv_guide_gen.set(next_gen);
        cv_guide_step.set(1);

        if let Some(win) = web_sys::window() {
            let cb_fade1 = Closure::once(Box::new(move || {
                if cv_guide_gen.get_untracked() == next_gen && cv_guide_step.get_untracked() == 1 {
                    cv_guide_step.set(0);
                }
            }) as Box<dyn FnOnce()>);
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(cb_fade1.as_ref().unchecked_ref(), 7000);
            cb_fade1.forget();

            let cb_step2 = Closure::once(Box::new(move || {
                if cv_guide_gen.get_untracked() == next_gen
                    && story_stage.get_untracked() == StoryStage::Workspace
                    && workspace_mode.get_untracked() == WorkspaceMode::MyCv
                    && !cv_clean_mode.get_untracked()
                {
                    update_step2_pos();
                    cv_guide_step.set(2);
                }
            }) as Box<dyn FnOnce()>);
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(cb_step2.as_ref().unchecked_ref(), 7300);
            cb_step2.forget();

            let cb_fade2 = Closure::once(Box::new(move || {
                if cv_guide_gen.get_untracked() == next_gen && cv_guide_step.get_untracked() == 2 {
                    cv_guide_step.set(0);
                }
            }) as Box<dyn FnOnce()>);
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(cb_fade2.as_ref().unchecked_ref(), 11300);
            cb_fade2.forget();
        }
    };

    {
        let on_win_resize = Closure::<dyn FnMut()>::new(move || {
            if cv_guide_step.get_untracked() == 2 {
                update_step2_pos();
            }
        });
        if let Some(win) = web_sys::window() {
            let _ = win.add_event_listener_with_callback("resize", on_win_resize.as_ref().unchecked_ref());
        }
        on_win_resize.forget();
    }

    let param_count = RwSignal::new(8.0_f64);
    let param_twist = RwSignal::new(0.35_f64);
    let param_height = RwSignal::new(1.0_f64);

    let camera = RwSignal::new(CameraState::default());
    let target_camera = Rc::new(RefCell::new(CameraState::default()));

    let hovered_node = RwSignal::new(Option::<String>::None);
    let selected_node = RwSignal::new(Option::<String>::None);
    let lightbox = RwSignal::new(Option::<LightboxItem>::None);
    let lb_zoom = RwSignal::new(1.0_f64);
    let lb_pan = RwSignal::new((0.0_f64, 0.0_f64));
    let lb_dragging = RwSignal::new(Option::<(f64, f64, f64, f64)>::None);
    let book_group_filter = RwSignal::new("All".to_string());
    let skill_chart_mode = RwSignal::new(SkillChartMode::Radar);
    let wire_preview = RwSignal::new(Option::<WirePreview>::None);
    let is_tour_running = RwSignal::new(false);
    let is_panning = RwSignal::new(false);

    let drag_mode = RwSignal::new(DragMode::None);
    let canvas_ref = NodeRef::<Canvas>::new();

    let three_inited = RwSignal::new(false);

    // Lazy-initialize Three.js 3D scene only when entering Workspace; pause during Intro
    Effect::new(move |_| {
        let in_intro = story_stage.get() == StoryStage::Intro;
        if !in_intro && !three_inited.get_untracked() {
            three_inited.set(true);
            three_init("three-bg-canvas", is_light.get_untracked(), reduced_motion);
            if workspace_mode.get_untracked() == WorkspaceMode::MyCv {
                three_isolate_model("projects", 8.0, 0.35, 1.0);
            }
        }
        three_set_paused(in_intro);
    });

    // Sync active mode -> Three.js 3D viewport (decoupled while actively dragging 3D handle)
    Effect::new(move |_| {
        if story_stage.get() == StoryStage::Workspace && workspace_mode.get() == WorkspaceMode::GhInterface {
            let gnodes = gh_nodes.get();
            let gedges = gh_edges.get();
            let attr_pos = gh_attr_pos.get();
            if !dragging_3d_handle.get_untracked() {
                let (json, _) = evaluate_gh_sandbox_at(&gnodes, &gedges, Some(attr_pos));
                three_update_gh_sandbox(&json);
            }
        } else if story_stage.get() == StoryStage::Workspace && workspace_mode.get() == WorkspaceMode::MyCv {
            if waffle_isolated.get() && active_model_pop.get_untracked().is_none() {
                three_isolate_model("projects", param_count.get(), param_twist.get(), param_height.get());
            } else if active_model_pop.get_untracked().is_none() {
                let kinds_json = compute_all_wired_3d_kinds(&nodes.get(), &edges.get());
                three_update_state(
                    &kinds_json,
                    param_count.get(),
                    param_twist.get(),
                    param_height.get(),
                );
            }
        }
    });

    // Layout helper: arrange categories into columns that fit screen height, growing sideways only
    let arrange_sideways = move || {
        let vh = web_sys::window()
            .and_then(|w| w.inner_height().ok())
            .and_then(|v| v.as_f64())
            .unwrap_or(820.0);
        let max_y = (vh - 110.0).max(520.0);

        nodes.update(|list| {
            let mut cat_col_x: f64 = 450.0;
            let mut cat_y: f64 = 65.0;
            let mut max_cat_x: f64 = 450.0;

            for n in list.iter_mut() {
                if n.kind == NodeKind::RootCv {
                    n.x = 60.0;
                    n.y = 80.0;
                } else if n.kind != NodeKind::Panel && n.kind != NodeKind::ResultViewer {
                    let h = effective_node_height(n);
                    if cat_y + h > max_y && cat_y > 70.0 {
                        cat_col_x += 365.0;
                        cat_y = 65.0;
                    }
                    n.x = cat_col_x;
                    n.y = cat_y;
                    cat_y += h + 22.0;
                    max_cat_x = max_cat_x.max(cat_col_x + n.width);
                }
            }

            let mut pnl_y = 65.0;
            let mut res_x = (max_cat_x + 120.0).max(560.0);
            let mut has_panel = false;
            for n in list.iter_mut() {
                if n.kind == NodeKind::Panel {
                    has_panel = true;
                    n.x = max_cat_x + 90.0;
                    n.y = pnl_y;
                    pnl_y += effective_node_height(n) + 24.0;
                    res_x = res_x.max(n.x + n.width + 90.0);
                }
            }
            if !has_panel && max_cat_x > 450.0 {
                res_x = max_cat_x + 100.0;
            }

            let mut res_y = 80.0;
            for n in list.iter_mut() {
                if n.kind == NodeKind::ResultViewer {
                    n.x = res_x;
                    n.y = res_y;
                    res_y += effective_node_height(n) + 28.0;
                }
            }
        });
    };

    let fit_cv_req = RwSignal::new(0_usize);
    let compute_fit_camera = move || -> CameraState {
        let vw = web_sys::window().and_then(|w| w.inner_width().ok()).and_then(|v| v.as_f64()).unwrap_or(1280.0);
        let vh = web_sys::window().and_then(|w| w.inner_height().ok()).and_then(|v| v.as_f64()).unwrap_or(720.0);
        let list = nodes.get_untracked();
        if list.is_empty() {
            return CameraState::default();
        }
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for n in &list {
            min_x = min_x.min(n.x);
            min_y = min_y.min(n.y);
            max_x = max_x.max(n.x + n.width);
            max_y = max_y.max(n.y + effective_node_height(n));
        }
        let bw = (max_x - min_x).max(200.0);
        let bh = (max_y - min_y).max(200.0);
        let zoom = ((vw - 120.0) / bw).min((vh - 170.0) / bh).clamp(0.32, 1.0);
        let pan_x = (vw - bw * zoom) * 0.5 - min_x * zoom;
        let pan_y = (vh - bh * zoom) * 0.46 - min_y * zoom;
        CameraState { pan_x, pan_y, zoom }
    };

    arrange_sideways();
    {
        let c = compute_fit_camera();
        *target_camera.borrow_mut() = c;
        camera.set(c);
    }

    Effect::new({
        let target_cam = target_camera.clone();
        move |prev: Option<usize>| {
            let seq = fit_cv_req.get();
            if prev.is_some() && seq > 0 {
                arrange_sideways();
                let c = compute_fit_camera();
                *target_cam.borrow_mut() = c;
                camera.set(c);
            }
            seq
        }
    });

    let extrude_from_port = move |from_node_id: String,
                                  from_port_idx: usize,
                                  port_type: PortType,
                                  spawn_kind: Option<NodeKind>,
                                  custom_xy: Option<(f64, f64)>| {
        let Some(kind) = spawn_kind.or_else(|| port_type.target_kind()) else {
            return;
        };

        let existing_id = nodes
            .get_untracked()
            .iter()
            .find(|n| n.kind == kind)
            .map(|n| n.id.clone());

        let is_new = existing_id.is_none();
        let target_id = if let Some(eid) = existing_id {
            eid
        } else {
            let uid = next_uid.get_untracked();
            next_uid.set(uid + 1);
            let new_id = format!("{}_{}", kind.label(), uid);
            let (sx, sy) = custom_xy.unwrap_or((450.0, 65.0));
            let new_node = create_category_node(kind, new_id.clone(), sx, sy);
            nodes.update(|list| list.push(new_node));
            new_id
        };

        let already_wired = edges.get_untracked().iter().any(|e| {
            e.from_node == from_node_id && e.from_port == from_port_idx && e.to_node == target_id
        });
        if !already_wired {
            let uid = next_uid.get_untracked();
            next_uid.set(uid + 1);
            edges.update(|list| {
                list.push(PatchEdge {
                    id: format!("edge_{}", uid),
                    from_node: from_node_id,
                    from_port: from_port_idx,
                    to_node: target_id.clone(),
                    to_port: 0,
                    port_type,
                });
            });
        }

        let rv_id = nodes
            .get_untracked()
            .iter()
            .find(|n| n.kind == NodeKind::ResultViewer)
            .map(|n| n.id.clone());
        if let Some(rv) = rv_id {
            let rv_wired = edges
                .get_untracked()
                .iter()
                .any(|e| e.from_node == target_id && e.to_node == rv);
            if !rv_wired {
                let uid = next_uid.get_untracked();
                next_uid.set(uid + 1);
                edges.update(|list| {
                    list.push(PatchEdge {
                        id: format!("edge_rv_{}", uid),
                        from_node: target_id,
                        from_port: 0,
                        to_node: rv,
                        to_port: 0,
                        port_type: PortType::Data,
                    });
                });
            }
        }

        if is_new && custom_xy.is_none() {
            arrange_sideways();
        }
    };

    let spawn_all_categories = move || {
        let root_outputs = nodes
            .get_untracked()
            .into_iter()
            .find(|n| n.id == "CV_SOURCE")
            .map(|n| n.outputs)
            .unwrap_or_default();

        for (idx, port) in root_outputs.into_iter().enumerate() {
            extrude_from_port(
                "CV_SOURCE".into(),
                idx,
                port.port_type,
                port.spawn_kind,
                None,
            );
        }
        arrange_sideways();
        fit_cv_req.update(|s| *s += 1);
        cv_clean_mode.set(false);
        waffle_isolated.set(true);
        active_model_pop.set(Some("projects".to_string()));
        three_isolate_model("projects", 8.0, 0.35, 1.0);
    };

    // Keyboard shortcuts: Escape, ArrowLeft/Right in Lightbox, Ctrl/Cmd + (+/-/0) zoom/reset
    {
        let target_cam_key = target_camera.clone();
        let on_key = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
            move |ev: web_sys::KeyboardEvent| {
                let key = ev.key();
                if (ev.ctrl_key() || ev.meta_key()) && (key == "=" || key == "+" || key == "-" || key == "_" || key == "0") {
                    ev.prevent_default();
                    if lightbox.get_untracked().is_some() {
                        if key == "0" {
                            lb_zoom.set(1.0);
                            lb_pan.set((0.0, 0.0));
                        } else if key == "-" || key == "_" {
                            lb_zoom.update(|z| *z = (*z * 0.85).max(0.6));
                        } else {
                            lb_zoom.update(|z| *z = (*z * 1.18).min(4.5));
                        }
                        return;
                    }
                    let vw = web_sys::window().and_then(|w| w.inner_width().ok()).and_then(|v| v.as_f64()).unwrap_or(1280.0);
                    let vh = web_sys::window().and_then(|w| w.inner_height().ok()).and_then(|v| v.as_f64()).unwrap_or(720.0);
                    if key == "0" {
                        let list = nodes.get_untracked();
                        if !list.is_empty() {
                            let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                            for n in &list {
                                min_x = min_x.min(n.x);
                                min_y = min_y.min(n.y);
                                max_x = max_x.max(n.x + n.width);
                                max_y = max_y.max(n.y + effective_node_height(n));
                            }
                            let bw = (max_x - min_x).max(200.0);
                            let bh = (max_y - min_y).max(200.0);
                            let zoom = ((vw - 120.0) / bw).min((vh - 170.0) / bh).clamp(0.30, 1.0);
                            let pan_x = (vw - bw * zoom) * 0.5 - min_x * zoom;
                            let pan_y = (vh - bh * zoom) * 0.46 - min_y * zoom;
                            *target_cam_key.borrow_mut() = CameraState { pan_x, pan_y, zoom };
                        }
                    } else {
                        let factor = if key == "-" || key == "_" { 0.88 } else { 1.14 };
                        let mut tc = target_cam_key.borrow_mut();
                        let old_zoom = tc.zoom;
                        let new_zoom = (old_zoom * factor).clamp(0.30, 2.50);
                        let cx_s = vw * 0.5;
                        let cy_s = vh * 0.5;
                        tc.pan_x = cx_s - (cx_s - tc.pan_x) * (new_zoom / old_zoom);
                        tc.pan_y = cy_s - (cy_s - tc.pan_y) * (new_zoom / old_zoom);
                        tc.zoom = new_zoom;
                    }
                    return;
                }

                if key == "Escape" {
                    dismiss_cv_guide();
                    lightbox.set(None);
                    selected_node.set(None);
                    is_tour_running.set(false);
                    wire_preview.set(None);
                    if dragging_3d_handle.get_untracked() {
            dragging_3d_handle.set(false);
            three_pointer_up_3d();
            let (ax, _, _) = gh_attr_pos.get_untracked();
            gh_nodes.update(|list| {
                for n in list.iter_mut() {
                    if n.kind == GhKind::Point {
                        n.value = ax;
                    }
                }
            });
        }
        drag_mode.set(DragMode::None);
                } else if key == "ArrowRight" || key == "ArrowLeft" {
                    if let Some(cur) = lightbox.get_untracked() {
                        if let Some(idx) = cur.sheet_index {
                            let next_idx = if key == "ArrowRight" {
                                (idx + 1) % BOOK_SHEETS.len()
                            } else {
                                (idx + BOOK_SHEETS.len() - 1) % BOOK_SHEETS.len()
                            };
                            let s = &BOOK_SHEETS[next_idx];
                            lb_zoom.set(1.0);
                            lb_pan.set((0.0, 0.0));
                            lightbox.set(Some(LightboxItem {
                                title: s.title.into(),
                                subtitle: format!("{} · M.Tech Final Submission", s.group),
                                badge: format!("SHEET {:02} / 12", s.number),
                                img_src: s.full_src.into(),
                                sheet_index: Some(next_idx),
                            }));
                        }
                    }
                }
            },
        );
        if let Some(win) = web_sys::window() {
            let _ = win.add_event_listener_with_callback("keydown", on_key.as_ref().unchecked_ref());
        }
        on_key.forget();
    }

    // Non-passive window wheel listener ({ passive: false }) + Safari gesturestart/gesturechange
    {
        let target_cam_w = target_camera.clone();
        let on_win_wheel = Closure::<dyn FnMut(web_sys::WheelEvent)>::new(
            move |ev: web_sys::WheelEvent| {
                if lightbox.get_untracked().is_some() {
                    ev.prevent_default();
                    let factor = if ev.delta_y() < 0.0 { 1.12 } else { 0.88 };
                    lb_zoom.update(|z| *z = (*z * factor).clamp(0.6, 4.5));
                    return;
                }

                if ev.alt_key()
                    || (story_stage.get_untracked() == StoryStage::Workspace
                        && workspace_mode.get_untracked() == WorkspaceMode::MyCv
                        && cv_clean_mode.get_untracked())
                {
                    ev.prevent_default();
                    three_zoom_delta(ev.delta_y());
                    return;
                }

                if ev.ctrl_key() || ev.meta_key() {
                    ev.prevent_default();
                    is_tour_running.set(false);
                    let mut tc = target_cam_w.borrow_mut();
                    let old_zoom = tc.zoom;
                    let factor = (-ev.delta_y() * 0.004).exp().clamp(0.82, 1.22);
                    let new_zoom = (old_zoom * factor).clamp(0.30, 2.50);
                    let mx = ev.client_x() as f64;
                    let my = ev.client_y() as f64;
                    tc.pan_x = mx - (mx - tc.pan_x) * (new_zoom / old_zoom);
                    tc.pan_y = my - (my - tc.pan_y) * (new_zoom / old_zoom);
                    tc.zoom = new_zoom;
                    return;
                }

                if let Some(target) = ev.target() {
                    if let Ok(el) = target.dyn_into::<web_sys::Element>() {
                        if el.closest(".inspector-scroll, .infographic-body, .book-thumb-grid, .thumb-grid, .panel-input").ok().flatten().is_some() {
                            return;
                        }
                    }
                }

                ev.prevent_default();
                is_tour_running.set(false);
                let mut tc = target_cam_w.borrow_mut();
                if ev.shift_key() {
                    tc.pan_y -= ev.delta_y() * 1.15;
                    tc.pan_x -= ev.delta_x() * 1.15;
                } else if ev.delta_x().abs() > 0.0 {
                    tc.pan_x -= ev.delta_x() * 1.15;
                    tc.pan_y -= ev.delta_y() * 1.15;
                } else {
                    tc.pan_x -= ev.delta_y() * 1.15;
                }
            },
        );

        let gesture_base_zoom = Rc::new(RefCell::new(1.0_f64));
        let gbz_start = gesture_base_zoom.clone();
        let tc_gstart = target_camera.clone();
        let on_gesture_start = Closure::<dyn FnMut(web_sys::Event)>::new(move |ev: web_sys::Event| {
            ev.prevent_default();
            if lightbox.get_untracked().is_some() {
                *gbz_start.borrow_mut() = lb_zoom.get_untracked();
            } else {
                *gbz_start.borrow_mut() = tc_gstart.borrow().zoom;
            }
        });

        let gbz_chg = gesture_base_zoom.clone();
        let tc_gchg = target_camera.clone();
        let on_gesture_change = Closure::<dyn FnMut(web_sys::Event)>::new(move |ev: web_sys::Event| {
            ev.prevent_default();
            let scale = js_sys::Reflect::get(&ev, &"scale".into())
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(1.0);
            if lightbox.get_untracked().is_some() {
                lb_zoom.set((*gbz_chg.borrow() * scale).clamp(0.6, 4.5));
                return;
            }
            let cx = js_sys::Reflect::get(&ev, &"clientX".into())
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(640.0);
            let cy = js_sys::Reflect::get(&ev, &"clientY".into())
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(400.0);
            let mut tc = tc_gchg.borrow_mut();
            let old_zoom = tc.zoom;
            let new_zoom = (*gbz_chg.borrow() * scale).clamp(0.30, 2.50);
            tc.pan_x = cx - (cx - tc.pan_x) * (new_zoom / old_zoom);
            tc.pan_y = cy - (cy - tc.pan_y) * (new_zoom / old_zoom);
            tc.zoom = new_zoom;
        });

        if let Some(win) = web_sys::window() {
            let opts = web_sys::AddEventListenerOptions::new();
            opts.set_passive(false);
            let _ = win.add_event_listener_with_callback_and_add_event_listener_options(
                "wheel",
                on_win_wheel.as_ref().unchecked_ref(),
                &opts,
            );
            let _ = win.add_event_listener_with_callback_and_add_event_listener_options(
                "gesturestart",
                on_gesture_start.as_ref().unchecked_ref(),
                &opts,
            );
            let _ = win.add_event_listener_with_callback_and_add_event_listener_options(
                "gesturechange",
                on_gesture_change.as_ref().unchecked_ref(),
                &opts,
            );
        }
        on_win_wheel.forget();
        on_gesture_start.forget();
        on_gesture_change.forget();

        // Mobile two-finger pinch-to-zoom (30% - 250%)
        let pinch_dist = Rc::new(RefCell::new(Option::<f64>::None));
        let pd_start = pinch_dist.clone();
        let on_touch_start = Closure::wrap(Box::new(move |ev: web_sys::TouchEvent| {
            if story_stage.get_untracked() != StoryStage::Workspace || lightbox.get_untracked().is_some() {
                return;
            }
            let ts = ev.touches();
            if ts.length() == 2 {
                if let (Some(t0), Some(t1)) = (ts.item(0), ts.item(1)) {
                    let d = ((t1.client_x() - t0.client_x()) as f64).hypot((t1.client_y() - t0.client_y()) as f64);
                    *pd_start.borrow_mut() = Some(d.max(10.0));
                }
            } else {
                *pd_start.borrow_mut() = None;
            }
        }) as Box<dyn FnMut(web_sys::TouchEvent)>);

        let pd_move = pinch_dist.clone();
        let tcam_pinch = target_camera.clone();
        let on_touch_move = Closure::wrap(Box::new(move |ev: web_sys::TouchEvent| {
            if story_stage.get_untracked() != StoryStage::Workspace || lightbox.get_untracked().is_some() {
                return;
            }
            let ts = ev.touches();
            if ts.length() == 2 {
                ev.prevent_default();
                if let (Some(t0), Some(t1)) = (ts.item(0), ts.item(1)) {
                    let d = ((t1.client_x() - t0.client_x()) as f64).hypot((t1.client_y() - t0.client_y()) as f64).max(10.0);
                    let prev_d = *pd_move.borrow();
                    if let Some(pd) = prev_d {
                        if workspace_mode.get_untracked() == WorkspaceMode::MyCv && cv_clean_mode.get_untracked() {
                            three_zoom_delta((pd - d) * 3.0);
                        } else {
                            let factor = (d / pd).clamp(0.85, 1.18);
                            let mx = (t0.client_x() + t1.client_x()) as f64 * 0.5;
                            let my = (t0.client_y() + t1.client_y()) as f64 * 0.5;
                            let mut tc = tcam_pinch.borrow_mut();
                            let old_z = tc.zoom;
                            let new_z = (old_z * factor).clamp(0.20, 3.00);
                            tc.pan_x = mx - (mx - tc.pan_x) * (new_z / old_z);
                            tc.pan_y = my - (my - tc.pan_y) * (new_z / old_z);
                            tc.zoom = new_z;
                        }
                    }
                    *pd_move.borrow_mut() = Some(d);
                }
            }
        }) as Box<dyn FnMut(web_sys::TouchEvent)>);

        let pd_end = pinch_dist.clone();
        let on_touch_end = Closure::wrap(Box::new(move |ev: web_sys::TouchEvent| {
            if ev.touches().length() < 2 {
                *pd_end.borrow_mut() = None;
            }
        }) as Box<dyn FnMut(web_sys::TouchEvent)>);

        if let Some(win) = web_sys::window() {
            let opts = web_sys::AddEventListenerOptions::new();
            opts.set_passive(false);
            let _ = win.add_event_listener_with_callback_and_add_event_listener_options("touchstart", on_touch_start.as_ref().unchecked_ref(), &opts);
            let _ = win.add_event_listener_with_callback_and_add_event_listener_options("touchmove", on_touch_move.as_ref().unchecked_ref(), &opts);
            let _ = win.add_event_listener_with_callback_and_add_event_listener_options("touchend", on_touch_end.as_ref().unchecked_ref(), &opts);

            // Recalculate wire positions after fonts finish loading
            if let Some(doc) = win.document() {
                if let Ok(fonts) = js_sys::Reflect::get(&doc, &"fonts".into()) {
                    if let Ok(ready) = js_sys::Reflect::get(&fonts, &"ready".into()) {
                        if let Ok(promise) = ready.dyn_into::<js_sys::Promise>() {
                            let cb = Closure::once(Box::new(move |_| {
                                camera.update(|_| {});
                            }) as Box<dyn FnOnce(wasm_bindgen::JsValue)>);
                            let _ = promise.then(&cb);
                            cb.forget();
                        }
                    }
                }
            }
        }
        on_touch_start.forget();
        on_touch_move.forget();
        on_touch_end.forget();
    }

    // 60fps 2D wire overlay loop
    {
        let target_cam_raf = target_camera.clone();
        let raf_cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let raf_cb_clone = raf_cb.clone();

        let start_ms = web_sys::window()
            .and_then(|w| w.performance())
            .map(|p| p.now())
            .unwrap_or(0.0);

        let tour_start_ms = Rc::new(RefCell::new(0.0_f64));
        let was_tour = Rc::new(RefCell::new(false));

        *raf_cb.borrow_mut() = Some(Closure::new(move |now_ms: f64| {
            let time_sec = (now_ms - start_ms) / 1000.0;

            let tour_active = is_tour_running.get_untracked();
            if tour_active {
                if !*was_tour.borrow() {
                    *tour_start_ms.borrow_mut() = now_ms;
                    *was_tour.borrow_mut() = true;
                }
                let elapsed = (now_ms - *tour_start_ms.borrow()) / 1000.0;
                let t = (elapsed / 12.0).min(1.0);
                let vw = web_sys::window().and_then(|w| w.inner_width().ok()).and_then(|v| v.as_f64()).unwrap_or(1280.0);

                let start_x = 36.0;
                let end_x = -(1200.0 - vw * 0.42).max(520.0);
                let mut tc = target_cam_raf.borrow_mut();
                tc.zoom = 0.90;
                tc.pan_x = start_x + (end_x - start_x) * t;
                tc.pan_y = 44.0;

                if t >= 1.0 {
                    is_tour_running.set(false);
                    *was_tour.borrow_mut() = false;
                }
            } else {
                *was_tour.borrow_mut() = false;
            }

            let tc = *target_cam_raf.borrow();
            let mut cur = camera.get_untracked();
            let lerp = if reduced_motion { 1.0 } else { 0.18 };
            if (cur.pan_x - tc.pan_x).abs() > 0.05
                || (cur.pan_y - tc.pan_y).abs() > 0.05
                || (cur.zoom - tc.zoom).abs() > 0.0005
            {
                cur.pan_x += (tc.pan_x - cur.pan_x) * lerp;
                cur.pan_y += (tc.pan_y - cur.pan_y) * lerp;
                cur.zoom += (tc.zoom - cur.zoom) * lerp;
                camera.set(cur);
            }

            if let Some(canvas) = canvas_ref.get_untracked() {
                if let Some(win) = web_sys::window() {
                    let vw = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
                    let vh = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(720.0);
                    let dpr = win.device_pixel_ratio().clamp(1.0, 2.0);
                    let target_w = (vw * dpr) as u32;
                    let target_h = (vh * dpr) as u32;

                    if canvas.width() != target_w || canvas.height() != target_h {
                        canvas.set_width(target_w);
                        canvas.set_height(target_h);
                    }

                    if let Ok(Some(raw_ctx)) = canvas.get_context("2d") {
                        if let Ok(ctx) = raw_ctx.dyn_into::<web_sys::CanvasRenderingContext2d>() {
                            let st = story_stage.get_untracked();
                            let wm = workspace_mode.get_untracked();
                            if st == StoryStage::Workspace && wm == WorkspaceMode::MyCv && !cv_clean_mode.get_untracked() {
                                let hov = hovered_node.get_untracked();
                                let node_list = nodes.get_untracked();
                                let edge_list = edges.get_untracked();
                                let traced = compute_traced_nodes(hov.as_deref(), &edge_list);
                                let prev = wire_preview.get_untracked();

                                draw_graph_canvas(
                                    &ctx,
                                    vw,
                                    vh,
                                    dpr,
                                    cur,
                                    &node_list,
                                    &edge_list,
                                    prev.as_ref(),
                                    time_sec,
                                    hov.as_deref(),
                                    &traced,
                                    reduced_motion,
                                    is_light.get_untracked(),
                                );
                            } else if st == StoryStage::Workspace && wm == WorkspaceMode::GhInterface {
                                let cam = camera.get_untracked();
                                let light = is_light.get_untracked();
                                let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
                                ctx.clear_rect(0.0, 0.0, vw, vh);

                                // Synced moving background dot-grid (identical on Desktop & Mobile)
                                let step = 32.0 * cam.zoom.max(0.35);
                                let drift_x = if reduced_motion { 0.0 } else { (time_sec * 6.0) % step };
                                let drift_y = if reduced_motion { 0.0 } else { (time_sec * 4.0) % step };
                                let ox = (cam.pan_x + drift_x).rem_euclid(step);
                                let oy = (cam.pan_y + drift_y).rem_euclid(step);
                                ctx.set_fill_style_str(if light { "rgba(15, 23, 42, 0.14)" } else { "rgba(148, 163, 184, 0.16)" });
                                let mut gx = ox;
                                while gx < vw {
                                    let mut gy = oy;
                                    while gy < vh {
                                        ctx.fill_rect(gx, gy, 1.5, 1.5);
                                        gy += step;
                                    }
                                    gx += step;
                                }

                                let _ = ctx.set_transform(
                                    dpr * cam.zoom,
                                    0.0,
                                    0.0,
                                    dpr * cam.zoom,
                                    dpr * cam.pan_x,
                                    dpr * cam.pan_y,
                                );
                                let gnodes = gh_nodes.get_untracked();
                                let gedges = gh_edges.get_untracked();
                                ctx.set_line_width(2.1);
                                for (e_idx, e) in gedges.iter().enumerate() {
                                    if let (Some(fn_n), Some(tn_n)) = (
                                        gnodes.iter().find(|n| n.id == e.from_id),
                                        gnodes.iter().find(|n| n.id == e.to_id),
                                    ) {
                                        let wire_col = match fn_n.kind.tab() {
                                            GhTab::Params => if light { "#0284c7" } else { "#38bdf8" },
                                            GhTab::Geometry => if light { "#0d9488" } else { "#2dd4bf" },
                                            GhTab::Transform => if light { "#7c3aed" } else { "#a855f7" },
                                            GhTab::Attractor => if light { "#ea580c" } else { "#fb923c" },
                                        };
                                        ctx.set_stroke_style_str(wire_col);
                                        let (x0, y0) = gh_socket_world_pos(fn_n, true, e.from_port);
                                        let (x3, y3) = gh_socket_world_pos(tn_n, false, e.to_port);
                                        let dx = ((x3 - x0).abs() * 0.5).max(52.0);
                                        let sag = ((x3 - x0).abs() * 0.04).min(18.0);
                                        let x1 = x0 + dx;
                                        let y1 = y0 + sag;
                                        let x2 = x3 - dx;
                                        let y2 = y3 + sag;
                                        ctx.begin_path();
                                        ctx.move_to(x0, y0);
                                        ctx.bezier_curve_to(x1, y1, x2, y2, x3, y3);
                                        ctx.stroke();

                                        // Animated data-flow pulse along wire (synced Desktop & Mobile)
                                        if !reduced_motion {
                                            let t = (time_sec * 0.48 + (e_idx as f64) * 0.19) % 1.0;
                                            let mt = 1.0 - t;
                                            let px = mt * mt * mt * x0 + 3.0 * mt * mt * t * x1 + 3.0 * mt * t * t * x2 + t * t * t * x3;
                                            let py = mt * mt * mt * y0 + 3.0 * mt * mt * t * y1 + 3.0 * mt * t * t * y2 + t * t * t * y3;
                                            ctx.set_fill_style_str(wire_col);
                                            ctx.begin_path();
                                            ctx.arc(px, py, 3.2, 0.0, std::f64::consts::TAU).ok();
                                            ctx.fill();
                                        }
                                    }
                                }
                                if let Some((ref src_id, src_port, src_is_out, cached_x0, cached_y0, x1, y1, snapped)) = gh_wire_drag.get_untracked() {
                                    let (x0, y0) = gnodes
                                        .iter()
                                        .find(|n| n.id == *src_id)
                                        .map(|n| gh_socket_world_pos(n, src_is_out, src_port))
                                        .unwrap_or((cached_x0, cached_y0));
                                    ctx.set_stroke_style_str(if snapped {
                                        if light { "#ea580c" } else { "#fbbf24" }
                                    } else if light {
                                        "#0284c7"
                                    } else {
                                        "#38bdf8"
                                    });
                                    ctx.set_line_width(if snapped { 2.8 } else { 2.1 });
                                    let dir = if src_is_out { 1.0 } else { -1.0 };
                                    let dx = ((x1 - x0).abs() * 0.5).max(48.0);
                                    let sag = ((x1 - x0).abs() * 0.05).min(20.0);
                                    ctx.begin_path();
                                    ctx.move_to(x0, y0);
                                    ctx.bezier_curve_to(x0 + dir * dx, y0 + sag, x1 - dir * dx, y1 + sag, x1, y1);
                                    ctx.stroke();
                                    if snapped {
                                        ctx.begin_path();
                                        ctx.arc(x1, y1, 6.5, 0.0, std::f64::consts::TAU).ok();
                                        ctx.stroke();
                                    }
                                }
                            } else {
                                let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
                                ctx.clear_rect(0.0, 0.0, vw, vh);
                            }
                        }
                    }
                }
            }

            if let Some(win) = web_sys::window() {
                if let Some(ref cb) = *raf_cb_clone.borrow() {
                    let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
                }
            }
        }));

        if let Some(win) = web_sys::window() {
            if let Some(ref cb) = *raf_cb.borrow() {
                let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }
    }

    let traced_memo = Memo::new(move |_| {
        let hov = hovered_node.get();
        let edge_list = edges.get();
        compute_traced_nodes(hov.as_deref(), &edge_list)
    });

    // Wheel handled by non-passive window listener above; keep empty-space pointerdown here

    // Empty-space pointerdown: Left-drag = Pan XY; Right-drag = Orbit 3D
    let on_vp_pointer_down = move |ev: web_sys::PointerEvent| {
        is_tour_running.set(false);
        let cur = camera.get_untracked();
        let (wx, wy) = screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cur);

        if ev.button() == 2
            || (story_stage.get_untracked() == StoryStage::Workspace
                && workspace_mode.get_untracked() == WorkspaceMode::MyCv
                && cv_clean_mode.get_untracked())
        {
            drag_mode.set(DragMode::OrbitBg {
                last_x: ev.client_x() as f64,
                last_y: ev.client_y() as f64,
            });
            return;
        }
        if ev.button() != 0 {
            return;
        }

        if story_stage.get_untracked() == StoryStage::Workspace
            && workspace_mode.get_untracked() == WorkspaceMode::GhInterface
            && three_pointer_down_3d(ev.client_x() as f64, ev.client_y() as f64, ev.shift_key())
        {
            if let Some(vp_el) = vp_ref.get_untracked() {
                let _ = vp_el.set_pointer_capture(ev.pointer_id());
            }
            dragging_3d_handle.set(true);
            return;
        }

        if let Some(hit_edge_id) =
            hit_test_edge(wx, wy, &nodes.get_untracked(), &edges.get_untracked(), cur)
        {
            waffle_isolated.set(false);
            edges.update(|list| list.retain(|e| e.id != hit_edge_id));
            return;
        }

        drag_mode.set(DragMode::Pan {
            start_x: ev.client_x() as f64,
            start_y: ev.client_y() as f64,
            orig_pan_x: cur.pan_x,
            orig_pan_y: cur.pan_y,
        });
        is_panning.set(true);
    };

    let on_vp_pointer_move = {
        let target_cam = target_camera.clone();
        move |ev: web_sys::PointerEvent| {
            let mode = drag_mode.get_untracked();
            match mode {
                DragMode::None => {}
                DragMode::OrbitBg { last_x, last_y } => {
                    let cx = ev.client_x() as f64;
                    let cy = ev.client_y() as f64;
                    three_orbit_delta(cx - last_x, cy - last_y);
                    drag_mode.set(DragMode::OrbitBg { last_x: cx, last_y: cy });
                }
                DragMode::Pan {
                    start_x,
                    start_y,
                    orig_pan_x,
                    orig_pan_y,
                } => {
                    let dx = ev.client_x() as f64 - start_x;
                    let dy = ev.client_y() as f64 - start_y;
                    let cx = orig_pan_x + dx;
                    let cy = orig_pan_y + dy;
                    target_cam.borrow_mut().pan_x = cx;
                    target_cam.borrow_mut().pan_y = cy;
                    camera.update(|c| {
                        c.pan_x = cx;
                        c.pan_y = cy;
                    });
                }
                DragMode::Node {
                    id,
                    start_x,
                    start_y,
                    orig_nx,
                    orig_ny,
                    ..
                } => {
                    let dx = ev.client_x() as f64 - start_x;
                    let dy = ev.client_y() as f64 - start_y;
                    if dx.abs() > 4.0 || dy.abs() > 4.0 {
                        drag_mode.set(DragMode::Node {
                            id: id.clone(),
                            start_x,
                            start_y,
                            orig_nx,
                            orig_ny,
                            moved: true,
                        });
                        let zoom = camera.get_untracked().zoom;
                        nodes.update(|list| {
                            if let Some(n) = list.iter_mut().find(|n| n.id == id) {
                                n.x = orig_nx + dx / zoom;
                                n.y = orig_ny + dy / zoom;
                            }
                        });
                    }
                }
                DragMode::Resize {
                    id,
                    start_x,
                    start_y,
                    orig_w,
                    orig_h,
                } => {
                    let dx = ev.client_x() as f64 - start_x;
                    let dy = ev.client_y() as f64 - start_y;
                    let zoom = camera.get_untracked().zoom;
                    nodes.update(|list| {
                        if let Some(n) = list.iter_mut().find(|n| n.id == id) {
                            let (min_w, min_h) = n.kind.min_size();
                            n.width = (orig_w + dx / zoom).max(min_w);
                            n.height = (orig_h + dy / zoom).max(min_h);
                        }
                    });
                }
                DragMode::Wire { ref from_node, .. } => {
                    let cur = camera.get_untracked();
                    let (mut wx, mut wy) = screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cur);
                    let mut best_d = 28.0;
                    for target in nodes.get_untracked() {
                        if target.id == *from_node {
                            continue;
                        }
                        for (in_idx, _) in target.inputs.iter().enumerate() {
                            let (px, py) = dom_cv_port_world_pos(&target, false, in_idx, cur);
                            let d = (px - wx).hypot(py - wy);
                            if d < best_d {
                                best_d = d;
                                wx = px;
                                wy = py;
                            }
                        }
                    }
                    wire_preview.update(|p| {
                        if let Some(prev) = p {
                            prev.end_x = wx;
                            prev.end_y = wy;
                        }
                    });
                }
            }
        }
    };

    let on_vp_pointer_up = move |ev: web_sys::PointerEvent| {
        let mode = drag_mode.get_untracked();
        match mode {
            DragMode::Node { id, moved, .. } => {
                if !moved {
                    selected_node.set(Some(id));
                }
            }
            DragMode::Wire {
                from_node,
                from_port,
                port_type,
            } => {
                let cur = camera.get_untracked();
                let (wx, wy) = screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cur);
                let mut connected = false;
                let node_list = nodes.get_untracked();
                for target in &node_list {
                    if target.id == from_node {
                        continue;
                    }
                    for (in_idx, _) in target.inputs.iter().enumerate() {
                        let (px, py) = dom_cv_port_world_pos(target, false, in_idx, cur);
                        if (px - wx).hypot(py - wy) <= 28.0 {
                            let exists = edges.get_untracked().iter().any(|e| {
                                e.from_node == from_node
                                    && e.from_port == from_port
                                    && e.to_node == target.id
                                    && e.to_port == in_idx
                            });
                            if !exists {
                                let uid = next_uid.get_untracked();
                                next_uid.set(uid + 1);
                                edges.update(|list| {
                                    list.push(PatchEdge {
                                        id: format!("edge_{}", uid),
                                        from_node: from_node.clone(),
                                        from_port,
                                        to_node: target.id.clone(),
                                        to_port: in_idx,
                                        port_type,
                                    });
                                });
                            }
                            connected = true;
                            break;
                        }
                    }
                    if connected {
                        break;
                    }
                }

                wire_preview.set(None);
            }
            _ => {}
        }
        if dragging_3d_handle.get_untracked() {
            dragging_3d_handle.set(false);
            three_pointer_up_3d();
            let (ax, _, _) = gh_attr_pos.get_untracked();
            gh_nodes.update(|list| {
                for n in list.iter_mut() {
                    if n.kind == GhKind::Point {
                        n.value = ax;
                    }
                }
            });
        }
        drag_mode.set(DragMode::None);
        is_panning.set(false);

        if gh_drag.get_untracked().is_some() {
            gh_drag.set(None);
        }
        if let Some((src_id, src_port, src_is_out, _, _, _, _, _)) = gh_wire_drag.get_untracked() {
            let cur = camera.get_untracked();
            let (wx, wy) = screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cur);
            let mut best: Option<(String, usize, f64)> = None;
            for target in gh_nodes.get_untracked() {
                if target.id == src_id {
                    continue;
                }
                let count = if src_is_out { target.kind.inputs().len() } else { target.kind.outputs().len() };
                for idx in 0..count {
                    let (px, py) = gh_socket_world_pos(&target, !src_is_out, idx);
                    let d = (px - wx).hypot(py - wy);
                    if d <= 28.0 && best.as_ref().map(|b| d < b.2).unwrap_or(true) {
                        best = Some((target.id.clone(), idx, d));
                    }
                }
            }
            if let Some((dst_id, dst_port, _)) = best {
                let snap = (gh_nodes.get_untracked(), gh_edges.get_untracked());
                gh_undo.update(|u| {
                    u.push(snap);
                    if u.len() > 25 { u.remove(0); }
                });
                gh_redo.set(Vec::new());
                let id_n = gh_uid.get_untracked();
                gh_uid.set(id_n + 1);
                let (from_id, from_port, to_id, to_port) = if src_is_out {
                    (src_id, src_port, dst_id, dst_port)
                } else {
                    (dst_id, dst_port, src_id, src_port)
                };
                gh_edges.update(|es| {
                    if !ev.shift_key() {
                        es.retain(|e| !(e.to_id == to_id && e.to_port == to_port));
                    }
                    es.push(GhEdge {
                        id: format!("ge_{id_n}"),
                        from_id,
                        from_port,
                        to_id,
                        to_port,
                    });
                });
            }
            gh_wire_drag.set(None);
            gh_hover_notch.set(None);
        }
    };

    let adjust_zoom = {
        let target_cam = target_camera.clone();
        move |factor: f64| {
            let vw = web_sys::window().and_then(|w| w.inner_width().ok()).and_then(|v| v.as_f64()).unwrap_or(1280.0);
            let vh = web_sys::window().and_then(|w| w.inner_height().ok()).and_then(|v| v.as_f64()).unwrap_or(720.0);
            let mut tc = target_cam.borrow_mut();
            let old_zoom = tc.zoom;
            let new_zoom = (old_zoom * factor).clamp(0.30, 2.50);
            let cx_screen = vw * 0.5;
            let cy_screen = vh * 0.5;
            tc.pan_x = cx_screen - (cx_screen - tc.pan_x) * (new_zoom / old_zoom);
            tc.pan_y = cy_screen - (cy_screen - tc.pan_y) * (new_zoom / old_zoom);
            tc.zoom = new_zoom;
        }
    };

    // Reset fits all current nodes on screen
    let reset_view = {
        let target_cam = target_camera.clone();
        move |_| {
            is_tour_running.set(false);
            selected_node.set(None);
            lightbox.set(None);
            wire_preview.set(None);
            if story_stage.get_untracked() == StoryStage::Workspace && workspace_mode.get_untracked() == WorkspaceMode::MyCv {
                start_cv_guide(true);
            }
            let vw = web_sys::window().and_then(|w| w.inner_width().ok()).and_then(|v| v.as_f64()).unwrap_or(1280.0);
            let vh = web_sys::window().and_then(|w| w.inner_height().ok()).and_then(|v| v.as_f64()).unwrap_or(720.0);
            let list = nodes.get_untracked();
            if list.is_empty() {
                *target_cam.borrow_mut() = CameraState::default();
                return;
            }
            let mut min_x = f64::INFINITY;
            let mut min_y = f64::INFINITY;
            let mut max_x = f64::NEG_INFINITY;
            let mut max_y = f64::NEG_INFINITY;
            for n in &list {
                min_x = min_x.min(n.x);
                min_y = min_y.min(n.y);
                max_x = max_x.max(n.x + n.width);
                max_y = max_y.max(n.y + effective_node_height(n));
            }
            let bw = (max_x - min_x).max(200.0);
            let bh = (max_y - min_y).max(200.0);
            let zoom = ((vw - 120.0) / bw).min((vh - 170.0) / bh).clamp(0.32, 1.0);
            let pan_x = (vw - bw * zoom) * 0.5 - min_x * zoom;
            let pan_y = (vh - bh * zoom) * 0.46 - min_y * zoom;
            *target_cam.borrow_mut() = CameraState { pan_x, pan_y, zoom };
        }
    };


    let push_gh_undo = move || {
        let snap = (gh_nodes.get_untracked(), gh_edges.get_untracked());
        gh_undo.update(|u| {
            u.push(snap);
            if u.len() > 25 {
                u.remove(0);
            }
        });
        gh_redo.set(Vec::new());
    };

    view! {
        <div
            node_ref=vp_ref
            class=move || if is_panning.get() { "viewport is-panning" } else { "viewport" }
            tabindex="0"
            on:pointerdown=move |ev: web_sys::PointerEvent| {
                gh_ctx_menu.set(None);
                gh_search.set(None);
                on_vp_pointer_down(ev);
            }
            class:is-wiring=move || gh_wire_drag.get().is_some()
            on:pointermove=move |ev: web_sys::PointerEvent| {
                if dragging_3d_handle.get_untracked() {
                    three_pointer_move_3d(ev.client_x() as f64, ev.client_y() as f64, ev.shift_key());
                    return;
                }
                if let Some((gid, sx, sy, ox, oy)) = gh_drag.get_untracked() {
                    let z = camera.get_untracked().zoom.max(0.1);
                    let dx = (ev.client_x() as f64 - sx) / z;
                    let dy = (ev.client_y() as f64 - sy) / z;
                    gh_nodes.update(|list| {
                        if let Some(n) = list.iter_mut().find(|n| n.id == gid) {
                            n.x = ox + dx;
                            n.y = oy + dy;
                        }
                    });
                    return;
                }
                if let Some((src_id, src_port, src_is_out, x0, y0, _, _, _)) = gh_wire_drag.get_untracked() {
                    let cur = camera.get_untracked();
                    let (mut wx, mut wy) = screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cur);
                    let mut snapped = false;
                    let mut hover_hit: Option<(String, usize, bool)> = None;
                    let mut best_d = 28.0;
                    for target in gh_nodes.get_untracked() {
                        if target.id == src_id {
                            continue;
                        }
                        let count = if src_is_out { target.kind.inputs().len() } else { target.kind.outputs().len() };
                        for idx in 0..count {
                            let (px, py) = gh_socket_world_pos(&target, !src_is_out, idx);
                            let d = (px - wx).hypot(py - wy);
                            if d <= best_d {
                                best_d = d;
                                wx = px;
                                wy = py;
                                snapped = true;
                                hover_hit = Some((target.id.clone(), idx, !src_is_out));
                            }
                        }
                    }
                    gh_hover_notch.set(hover_hit);
                    gh_wire_drag.set(Some((src_id, src_port, src_is_out, x0, y0, wx, wy, snapped)));
                    return;
                }
                on_vp_pointer_move(ev);
            }
            on:pointerup=on_vp_pointer_up
            on:dblclick=move |ev: web_sys::MouseEvent| {
                if story_stage.get_untracked() == StoryStage::Workspace && workspace_mode.get_untracked() == WorkspaceMode::GhInterface {
                    gh_search_q.set(String::new());
                    gh_search.set(Some((ev.client_x() as f64, ev.client_y() as f64)));
                }
            }
            on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                if story_stage.get_untracked() != StoryStage::Workspace || workspace_mode.get_untracked() != WorkspaceMode::GhInterface {
                    return;
                }
                if gh_search.get_untracked().is_some() {
                    if ev.key() == "Escape" {
                        gh_search.set(None);
                    }
                    return;
                }
                let ctrl = ev.ctrl_key() || ev.meta_key();
                match ev.key().as_str() {
                    "Escape" => {
                        gh_selected.set(Vec::new());
                        gh_ctx_menu.set(None);
                        gh_wire_from.set(None);
                    }
                    "Delete" | "Backspace" => {
                        let sel = gh_selected.get_untracked();
                        if !sel.is_empty() {
                            push_gh_undo();
                            gh_edges.update(|es| es.retain(|e| !sel.contains(&e.from_id) && !sel.contains(&e.to_id)));
                            gh_nodes.update(|ns| ns.retain(|n| !sel.contains(&n.id)));
                            gh_selected.set(Vec::new());
                        }
                    }
                    "a" | "A" if ctrl => {
                        ev.prevent_default();
                        let all: Vec<String> = gh_nodes.get_untracked().into_iter().map(|n| n.id).collect();
                        gh_selected.set(all);
                    }
                    "c" | "C" if ctrl => {
                        let sel = gh_selected.get_untracked();
                        let copied: Vec<GhNode> = gh_nodes.get_untracked().into_iter().filter(|n| sel.contains(&n.id)).collect();
                        gh_clipboard.set(copied);
                    }
                    "v" | "V" if ctrl => {
                        let clip = gh_clipboard.get_untracked();
                        if !clip.is_empty() {
                            push_gh_undo();
                            let mut new_sel = Vec::new();
                            gh_nodes.update(|list| {
                                for mut n in clip {
                                    let uid = gh_uid.get_untracked();
                                    gh_uid.set(uid + 1);
                                    n.id = format!("gh_{uid}");
                                    n.x += 36.0;
                                    n.y += 36.0;
                                    new_sel.push(n.id.clone());
                                    list.push(n);
                                }
                            });
                            gh_selected.set(new_sel);
                        }
                    }
                    "z" | "Z" if ctrl => {
                        ev.prevent_default();
                        if let Some((prev_n, prev_e)) = gh_undo.get_untracked().last().cloned() {
                            let cur = (gh_nodes.get_untracked(), gh_edges.get_untracked());
                            gh_redo.update(|r| r.push(cur));
                            gh_undo.update(|u| { u.pop(); });
                            gh_nodes.set(prev_n);
                            gh_edges.set(prev_e);
                        }
                    }
                    "y" | "Y" if ctrl => {
                        ev.prevent_default();
                        if let Some((next_n, next_e)) = gh_redo.get_untracked().last().cloned() {
                            let cur = (gh_nodes.get_untracked(), gh_edges.get_untracked());
                            gh_undo.update(|u| u.push(cur));
                            gh_redo.update(|r| { r.pop(); });
                            gh_nodes.set(next_n);
                            gh_edges.set(next_e);
                        }
                    }
                    _ => {}
                }
            }
            on:contextmenu=move |ev: web_sys::MouseEvent| ev.prevent_default()
            on:pointercancel=move |_| {
                if dragging_3d_handle.get_untracked() {
            dragging_3d_handle.set(false);
            three_pointer_up_3d();
            let (ax, _, _) = gh_attr_pos.get_untracked();
            gh_nodes.update(|list| {
                for n in list.iter_mut() {
                    if n.kind == GhKind::Point {
                        n.value = ax;
                    }
                }
            });
        }
        drag_mode.set(DragMode::None);
                wire_preview.set(None);
                is_panning.set(false);
            }
        >
            // Full-screen Three.js 3D viewport behind the node canvas
            <canvas id="three-bg-canvas" />
            // 2D Bezier wires + ghost wire canvas
            <canvas class="graph-canvas" node_ref=canvas_ref />

            // PERSISTENT INTRO EXPERIENCE (Pages 1 -> 2 -> 3)
            <Show when=move || story_stage.get() == StoryStage::Intro>
                <intro::IntroExperience
                    is_light=is_light
                    reduced_motion=reduced_motion
                    on_toggle_theme=Callback::new(move |_| {
                        let next = !is_light.get_untracked();
                        is_light.set(next);
                        apply_theme_to_dom(next);
                        three_set_theme(next);
                    })
                    on_enter_workspace=Callback::new(move |go_gh: bool| {
                        workspace_mode.set(if go_gh {
                            WorkspaceMode::GhInterface
                        } else {
                            WorkspaceMode::MyCv
                        });
                        if !go_gh {
                            cv_clean_mode.set(false);
                            fit_cv_req.update(|s| *s += 1);
                            if three_inited.get_untracked() && waffle_isolated.get_untracked() {
                                three_isolate_model("projects", param_count.get_untracked(), param_twist.get_untracked(), param_height.get_untracked());
                            }
                            start_cv_guide(true);
                        } else {
                            dismiss_cv_guide();
                        }
                        story_stage.set(StoryStage::Workspace);
                    })
                />
            </Show>


            <header class="top-bar">
                <div
                    class="brand-pill"
                    class:is-graph-boxed=move || story_stage.get() == StoryStage::Workspace
                >
                    <span class="brand-name">"Debansu Chatterjee | Portfolio"</span>
                </div>

                <div
                    class="top-right-group"
                    style=move || if story_stage.get() == StoryStage::Intro { "display:none;" } else { "" }
                >
                    <Show when=move || story_stage.get() == StoryStage::Workspace && workspace_mode.get() == WorkspaceMode::GhInterface>
                        <button
                            class="skip-btn"
                            title="Clear Canvas (wipe all nodes, wires, and 3D geometry)"
                            on:pointerdown=move |ev| ev.stop_propagation()
                            on:click=move |_| {
                                push_gh_undo();
                                gh_nodes.set(Vec::new());
                                gh_edges.set(Vec::new());
                                gh_wire_from.set(None);
                                gh_wire_drag.set(None);
                                gh_hover_notch.set(None);
                                three_update_gh_sandbox("{\"points\":[],\"boxes\":[],\"waffles\":[]}");
                            }
                        >
                            "Clear Canvas"
                        </button>
                    </Show>
                    <button
                        class="skip-btn"
                        on:pointerdown=move |ev| ev.stop_propagation()
                        on:click=move |_| {
                            dismiss_cv_guide();
                            cv_guide_shown_once.set(false);
                            story_stage.set(StoryStage::Intro);
                        }
                    >
                        "↺ Intro"
                    </button>
                    <button
                        class="theme-toggle-btn"
                        on:pointerdown=move |ev| ev.stop_propagation()
                        on:click=move |_| {
                            let next = !is_light.get_untracked();
                            is_light.set(next);
                            apply_theme_to_dom(next);
                            three_set_theme(next);
                        }
                    >
                        {move || if is_light.get() { "☀ LIGHT" } else { "☾ DARK" }}
                    </button>
                </div>
            </header>

            // STAGE 4: GH INTERFACE (Top 4-Tab Ribbon + Camera-Synced Canvas + Preloaded Point Attractor)
            <Show when=move || story_stage.get() == StoryStage::Workspace && workspace_mode.get() == WorkspaceMode::GhInterface>
                <nav class="gh-ribbon" on:pointerdown=move |ev| ev.stop_propagation()>
                    <div class="gh-ribbon-tabs">
                        {GhTab::ALL.iter().map(|&tab| {
                            view! {
                                <button
                                    class=move || if gh_active_tab.get() == tab { "gh-ribbon-tab is-active" } else { "gh-ribbon-tab" }
                                    on:click=move |_| gh_active_tab.set(tab)
                                >
                                    {tab.label()}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                    <div class="gh-ribbon-items">
                        {move || GhKind::by_tab(gh_active_tab.get()).iter().map(|&kind| {
                            view! {
                                <button
                                    class="gh-ribbon-chip"
                                    on:click=move |_| {
                                        let id_num = gh_uid.get_untracked();
                                        gh_uid.set(id_num + 1);
                                        let offset = ((id_num % 6) as f64) * 28.0;
                                        let cam = camera.get_untracked();
                                        let wx = (-cam.pan_x + 260.0) / cam.zoom.max(0.3) + offset;
                                        let wy = (-cam.pan_y + 180.0) / cam.zoom.max(0.3) + offset;
                                        gh_nodes.update(|list| {
                                            list.push(GhNode {
                                                id: format!("gh_{id_num}"),
                                                kind,
                                                x: wx,
                                                y: wy,
                                                value: match kind {
                                                    GhKind::NumberSlider => 2.4,
                                                    GhKind::PointGrid => 5.0,
                                                    GhKind::Array | GhKind::Series | GhKind::Waffle => 6.0,
                                                    _ => 1.0,
                                                },
                                                preview: true,
                                            });
                                        });
                                    }
                                >
                                    <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                        <path d=kind.icon_path() />
                                    </svg>
                                    <span>{kind.label()}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </nav>

                <div
                    class="gh-canvas-layer"
                    style=move || {
                        let cam = camera.get();
                        format!("transform: translate3d({:.2}px, {:.2}px, 0) scale({:.4});", cam.pan_x, cam.pan_y, cam.zoom)
                    }
                >
                    <For
                        each=move || gh_nodes.get()
                        key=|n| n.id.clone()
                        children=move |gn| {
                            let gid_drag = gn.id.clone();
                            let gid_del = gn.id.clone();
                            let gid_val = gn.id.clone();
                            let gid_sel = gn.id.clone();
                            let gid_ctx = gn.id.clone();
                            let gid_st = gn.id.clone();
                            let gid_base = gn.id.clone();
                            let gkind = gn.kind;
                            let g_style = {
                                let gid_s = gn.id.clone();
                                move || {
                                    let (x, y) = gh_nodes.get().iter().find(|n| n.id == gid_s).map(|n| (n.x, n.y)).unwrap_or((gn.x, gn.y));
                                    format!("left: {x:.1}px; top: {y:.1}px;")
                                }
                            };

                            view! {
                                <div
                                    class=move || {
                                        if gh_selected.get().contains(&gid_sel) { "gh-node is-selected" } else { "gh-node" }
                                    }
                                    style=g_style
                                    on:pointerdown=move |ev: web_sys::PointerEvent| {
                                        ev.stop_propagation();
                                        gh_ctx_menu.set(None);
                                        if ev.shift_key() {
                                            gh_selected.update(|s| {
                                                if !s.contains(&gid_drag) { s.push(gid_drag.clone()); }
                                            });
                                        } else {
                                            gh_selected.set(vec![gid_drag.clone()]);
                                        }
                                        if let Some(n) = gh_nodes.get_untracked().iter().find(|n| n.id == gid_drag) {
                                            gh_drag.set(Some((gid_drag.clone(), ev.client_x() as f64, ev.client_y() as f64, n.x, n.y)));
                                        }
                                    }
                                    on:contextmenu=move |ev: web_sys::MouseEvent| {
                                        ev.prevent_default();
                                        ev.stop_propagation();
                                        gh_ctx_menu.set(Some((gid_ctx.clone(), ev.client_x() as f64, ev.client_y() as f64)));
                                    }
                                >
                                    <div class="gh-node-head">
                                        <span>
                                            {move || {
                                                let st = gh_nodes.get().iter().find(|x| x.id == gid_st).map(|x| node_status(x, &gh_edges.get())).unwrap_or(GhStatus::Ok);
                                                match st {
                                                    GhStatus::Ok => view! { <span class="gh-status-dot gh-status-dot--ok" title="OK" /> },
                                                    GhStatus::Warn(m) => view! { <span class="gh-status-dot gh-status-dot--warn" title=m /> },
                                                    GhStatus::Err(m) => view! { <span class="gh-status-dot gh-status-dot--err" title=m /> },
                                                }
                                            }}
                                            {gkind.label()}
                                        </span>
                                        <button
                                            class="node-action-btn"
                                            on:pointerdown=move |ev| ev.stop_propagation()
                                            on:click=move |_| {
                                                push_gh_undo();
                                                let d = gid_del.clone();
                                                gh_edges.update(|es| es.retain(|e| e.from_id != d && e.to_id != d));
                                                gh_nodes.update(|ns| ns.retain(|n| n.id != d));
                                            }
                                        >
                                            "×"
                                        </button>
                                    </div>
                                    <div class="gh-node-body" on:pointerdown=move |ev| ev.stop_propagation()>
                                        {match gkind {
                                            GhKind::Point => {
                                                let gid_s = gid_val.clone();
                                                let gid_s2 = gid_val.clone();
                                                view! {
                                                    <div class="slider-row">
                                                        <span>"PT"</span>
                                                        <input
                                                            type="range" min="-6.5" max="6.5" step="any" class="gh-slider"
                                                            prop:value=move || format!("{:.3}", gh_attr_pos.get().0)
                                                            on:input=move |ev| {
                                                                if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                                                    let (_, ay, az) = gh_attr_pos.get_untracked();
                                                                    gh_attr_pos.set((v, ay, az));
                                                                    gh_nodes.update(|list| {
                                                                        if let Some(n) = list.iter_mut().find(|n| n.id == gid_s2) {
                                                                            n.value = v;
                                                                        }
                                                                    });
                                                                    let _ = &gid_s;
                                                                }
                                                            }
                                                        />
                                                        <span>{move || {
                                                            let (ax, _, az) = gh_attr_pos.get();
                                                            format!("{ax:.2},{az:.2}")
                                                        }}</span>
                                                    </div>
                                                }.into_any()
                                            }
                                            GhKind::NumberSlider | GhKind::PointGrid | GhKind::Array | GhKind::Series | GhKind::Waffle | GhKind::Voronoi | GhKind::BrickJaali | GhKind::AnemoneLoop => {
                                                let gid_s = gid_val.clone();
                                                let gid_s2 = gid_val.clone();
                                                let (s_min, s_max, s_step) = if gkind == GhKind::NumberSlider {
                                                    ("0.05", "20", "0.05")
                                                } else {
                                                    ("0.5", "14", "0.2")
                                                };
                                                view! {
                                                    <div class="slider-row">
                                                        <span>"VAL"</span>
                                                        <input
                                                            type="range" min=s_min max=s_max step=s_step class="gh-slider"
                                                            prop:value=move || gh_nodes.get().iter().find(|n| n.id == gid_s).map(|n| n.value.to_string()).unwrap_or_default()
                                                            on:input=move |ev| {
                                                                if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                                                    gh_nodes.update(|list| {
                                                                        if let Some(n) = list.iter_mut().find(|n| n.id == gid_s2) {
                                                                            n.value = v;
                                                                        }
                                                                    });
                                                                }
                                                            }
                                                        />
                                                        <span>{move || format!("{:.1}", gh_nodes.get().iter().find(|n| n.id == gid_val).map(|n| n.value).unwrap_or(0.0))}</span>
                                                    </div>
                                                }.into_any()
                                            }
                                            GhKind::Panel => view! {
                                                <div style="color: var(--accent-teal);">
                                                    {move || evaluate_gh_sandbox_at(&gh_nodes.get(), &gh_edges.get(), Some(gh_attr_pos.get())).1}
                                                </div>
                                            }.into_any(),
                                            _ => view! {
                                                <span style="font-size: 10px; opacity: 0.78;">{gkind.tab().label()}</span>
                                            }.into_any(),
                                        }}
                                    </div>
                                    <div class="gh-ports-grid" on:pointerdown=move |ev| ev.stop_propagation()>
                                        <div class="gh-port-col">
                                            {gkind.inputs().iter().enumerate().map(|(pi, pname)| {
                                                let gid_in = gid_base.clone();
                                                let gid_in_pd = gid_base.clone();
                                                let gid_in_hv = gid_base.clone();
                                                let port_attr = format!("{}:0:{}", gid_base, pi);
                                                view! {
                                                    <button
                                                        class="gh-port-btn"
                                                        class:is-snap-hover=move || gh_hover_notch.get().as_ref().map(|h| h.0 == gid_in_hv && h.1 == pi && !h.2).unwrap_or(false)
                                                        title="Drag or click to wire (Ctrl+Click: disconnect)"
                                                        on:pointerdown=move |ev: web_sys::PointerEvent| {
                                                            ev.stop_propagation();
                                                            if let Some(vp_el) = vp_ref.get_untracked() {
                                                                let _ = vp_el.set_pointer_capture(ev.pointer_id());
                                                            }
                                                            if ev.ctrl_key() || ev.meta_key() {
                                                                push_gh_undo();
                                                                gh_edges.update(|es| es.retain(|e| !(e.to_id == gid_in_pd && e.to_port == pi)));
                                                                return;
                                                            }
                                                            if let Some(n) = gh_nodes.get_untracked().into_iter().find(|n| n.id == gid_in_pd) {
                                                                let cur = camera.get_untracked();
                                                                let (wx, wy) = screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cur);
                                                                let (x0, y0) = gh_socket_world_pos(&n, false, pi);
                                                                gh_wire_drag.set(Some((gid_in_pd.clone(), pi, false, x0, y0, wx, wy, false)));
                                                            }
                                                        }
                                                        on:click=move |ev: web_sys::MouseEvent| {
                                                            if ev.ctrl_key() || ev.meta_key() {
                                                                push_gh_undo();
                                                                gh_edges.update(|es| es.retain(|e| !(e.to_id == gid_in && e.to_port == pi)));
                                                                return;
                                                            }
                                                            if let Some((src, sp)) = gh_wire_from.get_untracked() {
                                                                if src != gid_in {
                                                                    push_gh_undo();
                                                                    let id_n = gh_uid.get_untracked();
                                                                    gh_uid.set(id_n + 1);
                                                                    gh_edges.update(|es| {
                                                                        if !ev.shift_key() {
                                                                            es.retain(|e| !(e.to_id == gid_in && e.to_port == pi));
                                                                        }
                                                                        es.push(GhEdge {
                                                                            id: format!("ge_{id_n}"),
                                                                            from_id: src,
                                                                            from_port: sp,
                                                                            to_id: gid_in.clone(),
                                                                            to_port: pi,
                                                                        });
                                                                    });
                                                                }
                                                                gh_wire_from.set(None);
                                                            }
                                                        }
                                                    >
                                                        <span><span
                                                            class="gh-pin-notch"
                                                            data-gh-port=port_attr
                                                            style=move || {
                                                                let light = is_light.get();
                                                                let col = match gkind.tab() {
                                                                    GhTab::Params => if light { "#0284c7" } else { "#38bdf8" },
                                                                    GhTab::Geometry => if light { "#0d9488" } else { "#2dd4bf" },
                                                                    GhTab::Transform => if light { "#7c3aed" } else { "#a855f7" },
                                                                    GhTab::Attractor => if light { "#ea580c" } else { "#fb923c" },
                                                                };
                                                                format!("border-color: {col};")
                                                            }
                                                        ></span></span>
                                                        <span>{*pname}</span>
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                        <div class="gh-port-col gh-port-col--out">
                                            {gkind.outputs().iter().enumerate().map(|(po, pname)| {
                                                let gid_out = gid_base.clone();
                                                let gid_out2 = gid_base.clone();
                                                let gid_out_pd = gid_base.clone();
                                                let gid_out_hv = gid_base.clone();
                                                let port_attr_out = format!("{}:1:{}", gid_base, po);
                                                view! {
                                                    <button
                                                        class=move || {
                                                            if gh_wire_from.get().as_ref().map(|(s, p)| s == &gid_out2 && *p == po).unwrap_or(false) {
                                                                "gh-port-btn is-active"
                                                            } else {
                                                                "gh-port-btn"
                                                            }
                                                        }
                                                        class:is-snap-hover=move || gh_hover_notch.get().as_ref().map(|h| h.0 == gid_out_hv && h.1 == po && h.2).unwrap_or(false)
                                                        title="Drag wire to any port"
                                                        on:pointerdown=move |ev: web_sys::PointerEvent| {
                                                            ev.stop_propagation();
                                                            if let Some(vp_el) = vp_ref.get_untracked() {
                                                                let _ = vp_el.set_pointer_capture(ev.pointer_id());
                                                            }
                                                            if let Some(n) = gh_nodes.get_untracked().into_iter().find(|n| n.id == gid_out_pd) {
                                                                let cur = camera.get_untracked();
                                                                let (wx, wy) = screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cur);
                                                                let (x0, y0) = gh_socket_world_pos(&n, true, po);
                                                                gh_wire_drag.set(Some((gid_out_pd.clone(), po, true, x0, y0, wx, wy, false)));
                                                            }
                                                        }
                                                        on:click=move |_| gh_wire_from.set(Some((gid_out.clone(), po)))
                                                    >
                                                        <span>{*pname}</span>
                                                        <span><span
                                                            class="gh-pin-notch"
                                                            data-gh-port=port_attr_out
                                                            style=move || {
                                                                let light = is_light.get();
                                                                let col = match gkind.tab() {
                                                                    GhTab::Params => if light { "#0284c7" } else { "#38bdf8" },
                                                                    GhTab::Geometry => if light { "#0d9488" } else { "#2dd4bf" },
                                                                    GhTab::Transform => if light { "#7c3aed" } else { "#a855f7" },
                                                                    GhTab::Attractor => if light { "#ea580c" } else { "#fb923c" },
                                                                };
                                                                format!("border-color: {col};")
                                                            }
                                                        ></span></span>
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                </div>
                            }
                        }
                    />
                </div>

                // Right-side Pre-Made Templates & .gh Archive Dock
                <aside class="gh-templates-dock" on:pointerdown=move |ev| ev.stop_propagation()>
                    <div style="display:flex;align-items:center;justify-content:space-between;">
                        <span style="font-weight:700;color:var(--accent-teal);">"TEMPLATES"</span>
                        <button
                            class="node-action-btn"
                            on:click=move |_| gh_tpl_replace.update(|v| *v = !*v)
                        >
                            {move || if gh_tpl_replace.get() { "Replace" } else { "+ Add" }}
                        </button>
                    </div>
                    {GH_TEMPLATES.iter().map(|tpl| {
                        let tid = tpl.id;
                        view! {
                            <button
                                class="gh-ribbon-chip"
                                style="width:100%;justify-content:flex-start;"
                                on:click=move |_| {
                                    push_gh_undo();
                                    gh_nodes.set(Vec::new());
                                    gh_edges.set(Vec::new());
                                    gh_wire_from.set(None);
                                    gh_wire_drag.set(None);
                                    three_update_gh_sandbox("{\"points\":[],\"boxes\":[],\"waffles\":[]}");
                                    let (tns, tes) = template_graph(tid);
                                    let (json, _) = evaluate_gh_sandbox(&tns, &tes);
                                    gh_nodes.set(tns);
                                    gh_edges.set(tes);
                                    three_update_gh_sandbox(&json);
                                    three_focus_model("gh");
                                }
                            >
                                <span>{tpl.icon}</span>
                                <span>{tpl.name}</span>
                            </button>
                        }
                    }).collect_view()}
                </aside>

                // Double-click Search Box ("0<5<10" creates NumberSlider)
                {move || gh_search.get().map(|(sx, sy)| {
                    let q = gh_search_q.get().to_lowercase();
                    let all_kinds = [
                        GhKind::NumberSlider, GhKind::Panel, GhKind::Series,
                        GhKind::Point, GhKind::PointGrid, GhKind::Line, GhKind::Circle,
                        GhKind::Rectangle, GhKind::Box, GhKind::Extrude, GhKind::Loft,
                        GhKind::Move, GhKind::Rotate, GhKind::Scale, GhKind::Array,
                        GhKind::PointAttractor, GhKind::Waffle,
                    ];
                    let matches: Vec<GhKind> = all_kinds.into_iter().filter(|k| q.is_empty() || k.label().to_lowercase().contains(&q)).take(7).collect();
                    let first_match = matches.first().copied();
                    view! {
                        <div
                            class="gh-search-box"
                            style=format!("left:{sx:.0}px;top:{sy:.0}px;")
                            on:pointerdown=move |ev| ev.stop_propagation()
                        >
                            <input
                                class="gh-search-input"
                                placeholder="Search or 0<5<10..."
                                autofocus=true
                                prop:value=move || gh_search_q.get()
                                on:input=move |ev| gh_search_q.set(event_target_value(&ev))
                                on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                                    if ev.key() == "Escape" {
                                        gh_search.set(None);
                                    } else if ev.key() == "Enter" {
                                        let raw = gh_search_q.get_untracked().trim().to_string();
                                        let cam = camera.get_untracked();
                                        let wx = (sx - cam.pan_x) / cam.zoom.max(0.3);
                                        let wy = (sy - cam.pan_y) / cam.zoom.max(0.3);
                                        let (kind, val) = if let Ok(num) = raw.parse::<f64>() {
                                            (GhKind::NumberSlider, num)
                                        } else if raw.contains('<') {
                                            let mid = raw.split('<').nth(1).and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(5.0);
                                            (GhKind::NumberSlider, mid)
                                        } else if let Some(k) = first_match {
                                            (k, 2.0)
                                        } else {
                                            gh_search.set(None);
                                            return;
                                        };
                                        push_gh_undo();
                                        let uid = gh_uid.get_untracked();
                                        gh_uid.set(uid + 1);
                                        gh_nodes.update(|list| list.push(GhNode {
                                            id: format!("gh_{uid}"), kind, x: wx, y: wy, value: val, preview: true,
                                        }));
                                        gh_search.set(None);
                                    }
                                }
                            />
                            {matches.into_iter().map(|k| {
                                view! {
                                    <button
                                        class="gh-ribbon-chip"
                                        style="width:100%;justify-content:flex-start;"
                                        on:click=move |_| {
                                            push_gh_undo();
                                            let cam = camera.get_untracked();
                                            let wx = (sx - cam.pan_x) / cam.zoom.max(0.3);
                                            let wy = (sy - cam.pan_y) / cam.zoom.max(0.3);
                                            let uid = gh_uid.get_untracked();
                                            gh_uid.set(uid + 1);
                                            gh_nodes.update(|list| list.push(GhNode {
                                                id: format!("gh_{uid}"), kind: k, x: wx, y: wy, value: 2.0, preview: true,
                                            }));
                                            gh_search.set(None);
                                        }
                                    >
                                        {k.label()}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    }
                })}

                // Right-click Component Context Menu
                {move || gh_ctx_menu.get().map(|(cid, cx, cy)| {
                    let c1 = cid.clone();
                    let c2 = cid.clone();
                    view! {
                        <div
                            class="gh-ctx-menu"
                            style=format!("left:{cx:.0}px;top:{cy:.0}px;")
                            on:pointerdown=move |ev| ev.stop_propagation()
                        >
                            <button
                                class="gh-ribbon-chip"
                                on:click=move |_| {
                                    push_gh_undo();
                                    gh_nodes.update(|ns| if let Some(n) = ns.iter_mut().find(|x| x.id == c1) { n.preview = !n.preview; });
                                    gh_ctx_menu.set(None);
                                }
                            >
                                "Toggle Preview"
                            </button>
                            <button
                                class="gh-ribbon-chip"
                                on:click=move |_| {
                                    push_gh_undo();
                                    gh_edges.update(|es| es.retain(|e| e.from_id != c2 && e.to_id != c2));
                                    gh_nodes.update(|ns| ns.retain(|x| x.id != c2));
                                    gh_ctx_menu.set(None);
                                }
                            >
                                "Delete"
                            </button>
                        </div>
                    }
                })}

                // MY CV 2-Step Onboarding Guide: Step 1 (Character + Cloud above bottom-left dots)
                <div
                    class=move || {
                        let mut cls = if cv_guide_step.get() == 1 {
                            "cv-guide-step1 is-visible".to_string()
                        } else {
                            "cv-guide-step1".to_string()
                        };
                        if active_model_pop.get().is_some() {
                            cls.push_str(" has-popover");
                        }
                        cls
                    }
                    aria-hidden="true"
                >
                    <svg viewBox="0 0 218 196" width="218" height="196" fill="none">
                        <path
                            d="M 46 66 C 20 66 10 49 20 35 C 18 17 44 8 68 18 C 86 4 132 4 150 18 C 174 8 200 17 198 35 C 208 49 198 66 172 66 Z"
                            fill="var(--bg-void)"
                            stroke="currentColor"
                            stroke-width="2.2"
                            stroke-linejoin="round"
                        />
                        <text
                            x="109"
                            y="41"
                            text-anchor="middle"
                            dominant-baseline="central"
                            fill="currentColor"
                            stroke="none"
                            style="font-family: 'JetBrains Mono', monospace; font-size: 11px; font-weight: 600;"
                        >
                            "Interact with Background"
                        </text>
                        <circle cx="94" cy="80" r="5.0" fill="var(--bg-void)" stroke="currentColor" stroke-width="1.9" />
                        <circle cx="84" cy="93" r="3.6" fill="var(--bg-void)" stroke="currentColor" stroke-width="1.8" />
                        <circle cx="76" cy="104" r="2.4" fill="var(--bg-void)" stroke="currentColor" stroke-width="1.6" />
                        <g stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round">
                            <line x1="68" y1="170" x2="56" y2="191" />
                            <line x1="68" y1="170" x2="80" y2="191" />
                            <line x1="68" y1="140" x2="68" y2="170" />
                            <line x1="68" y1="147" x2="54" y2="162" />
                            <line x1="68" y1="147" x2="94" y2="136" />
                            <circle cx="68" cy="127" r="12" fill="var(--bg-void)" />
                            <circle cx="64.5" cy="125" r="1.6" fill="currentColor" stroke="none" />
                            <circle cx="71.5" cy="125" r="1.6" fill="currentColor" stroke="none" />
                        </g>
                    </svg>
                </div>

                // Step 2 (Callout centered above "Clean Everything" button)
                <div
                    class=move || if cv_guide_step.get() == 2 { "cv-guide-step2 is-visible" } else { "cv-guide-step2" }
                    style=move || {
                        let (cx, ty, adx) = cv_step2_pos.get();
                        format!("--g2-x:{cx:.1}px;--g2-y:{ty:.1}px;--g2-adx:{adx:.1}px;")
                    }
                    aria-hidden="true"
                >
                    <span>"Click this to remove the script"</span>
                    <span class="cv-guide-step2-arrow"></span>
                </div>
            </Show>

            // Bottom-center Workspace Mode Switch (GH INTERFACE | MY CV)
            <Show when=move || story_stage.get() == StoryStage::Workspace>
                <div class="workspace-mode-switch" on:pointerdown=move |ev| ev.stop_propagation()>
                    <button
                        class=move || if workspace_mode.get() == WorkspaceMode::GhInterface { "ws-switch-btn is-active" } else { "ws-switch-btn" }
                        on:click=move |_| {
                            dismiss_cv_guide();
                            workspace_mode.set(WorkspaceMode::GhInterface);
                        }
                    >
                        "GH INTERFACE"
                    </button>
                    <button
                        class=move || if workspace_mode.get() == WorkspaceMode::MyCv { "ws-switch-btn is-active" } else { "ws-switch-btn" }
                        on:click=move |_| {
                            workspace_mode.set(WorkspaceMode::MyCv);
                            fit_cv_req.update(|s| *s += 1);
                            if three_inited.get_untracked() && waffle_isolated.get_untracked() {
                                three_isolate_model("projects", param_count.get_untracked(), param_twist.get_untracked(), param_height.get_untracked());
                            }
                            start_cv_guide(false);
                        }
                    >
                        "MY CV"
                    </button>
                </div>
            </Show>

            <div
                class="world-layer"
                style=move || {
                    let c = camera.get();
                    let vis = if story_stage.get() == StoryStage::Workspace && workspace_mode.get() == WorkspaceMode::MyCv && !cv_clean_mode.get() {
                        "block"
                    } else {
                        "none"
                    };
                    format!(
                        "display: {vis}; transform: translate({:.2}px, {:.2}px) scale({:.4});",
                        c.pan_x, c.pan_y, c.zoom
                    )
                }
            >
                // STAGE 5: About Card shown as starting visual card beside CV_SOURCE
                <div class="cv-about-companion" on:pointerdown=move |ev| ev.stop_propagation()>
                    <div class="about-card-role">"ABOUT // DEBANSU (DAVE) CHATTERJEE"</div>
                    <div class="about-card-edu">"M.Tech Intelligent Building Design · MIT-ADT University"</div>
                    <div class="about-card-focus">"Digital fabrication, Python & C#, Scan to BIM, AI workflows, Poems"</div>
                    <div class="about-card-links" style="justify-content: flex-start;">
                        <a class="about-link-pill" href="https://www.linkedin.com/in/debansu-chatterjeee/" target="_blank" rel="noopener noreferrer">"LinkedIn ↗"</a>
                        <a class="about-link-pill" href="https://www.behance.net/debansuchatterjee" target="_blank" rel="noopener noreferrer">"Behance ↗"</a>
                        <a class="about-link-pill" href="mailto:ar.debansuchatterjee@gmail.com">"Email ↗"</a>
                        <a class="about-link-pill" href="https://github.com/Escanor-sinofpride" target="_blank" rel="noopener noreferrer">"GitHub ↗"</a>
                    </div>
                </div>
                {STAGES.iter().map(|s| {
                    let fx = s.focus_x;
                    let label = format!("{} // {}", s.code, s.label);
                    view! {
                        <div class="stage-header" style=format!("left: {:.1}px;", fx)>
                            {label}
                        </div>
                    }
                }).collect_view()}

                <For
                    each=move || nodes.get()
                    key=|n| n.id.clone()
                    children=move |node| {
                        let node_id = node.id.clone();
                        let node_id_hover = node.id.clone();
                        let node_id_down = node.id.clone();
                        let node_id_dup = node.id.clone();
                        let node_id_del = node.id.clone();
                        let node_id_col = node.id.clone();
                        let node_id_res = node.id.clone();
                        let node_id_panel = node.id.clone();
                        let node_id_eval = node.id.clone();

                        let card_class = {
                            let nid = node.id.clone();
                            let css = node.kind.css_class();
                            move || {
                                let mut cls = format!("node-card {css}");
                                let is_col = nodes.get().iter().find(|n| n.id == nid).map(|n| n.collapsed).unwrap_or(false);
                                if is_col {
                                    cls.push_str(" is-collapsed");
                                }
                                if selected_node.get().as_deref() == Some(nid.as_str()) {
                                    cls.push_str(" is-selected");
                                }
                                if hovered_node.get().is_some() && !traced_memo.get().contains(&nid) {
                                    cls.push_str(" is-dimmed");
                                }
                                cls
                            }
                        };

                        let card_style = {
                            let nid = node.id.clone();
                            let fallback = (node.x, node.y, node.width, node.height);
                            move || {
                                let (nx, ny, nw, nh) = nodes
                                    .get()
                                    .iter()
                                    .find(|n| n.id == nid)
                                    .map(|n| (n.x, n.y, n.width, effective_node_height(n)))
                                    .unwrap_or(fallback);
                                format!(
                                    "transform: translate({:.1}px, {:.1}px); width: {:.1}px; height: {:.1}px;",
                                    nx, ny, nw, nh
                                )
                            }
                        };

                        let inputs_vec = node.inputs.clone();
                        let outputs_vec = node.outputs.clone();

                        view! {
                            <article
                                class=card_class
                                style=card_style
                                on:mouseenter=move |_| hovered_node.set(Some(node_id_hover.clone()))
                                on:mouseleave=move |_| hovered_node.set(None)
                                on:pointerdown=move |ev: web_sys::PointerEvent| {
                                    if ev.button() != 0 {
                                        return;
                                    }
                                    ev.stop_propagation();
                                    is_tour_running.set(false);
                                    let (nx, ny) = nodes
                                        .get_untracked()
                                        .iter()
                                        .find(|n| n.id == node_id_down)
                                        .map(|n| (n.x, n.y))
                                        .unwrap_or((0.0, 0.0));
                                    drag_mode.set(DragMode::Node {
                                        id: node_id_down.clone(),
                                        start_x: ev.client_x() as f64,
                                        start_y: ev.client_y() as f64,
                                        orig_nx: nx,
                                        orig_ny: ny,
                                        moved: false,
                                    });
                                }
                            >
                                // ROW 1: Header
                                <div class="node-header">
                                    <div class="node-header-left">
                                        <span class="node-badge">{node.kind.label()}</span>
                                        <span style="color: var(--text-muted);">{node.code.clone()}</span>
                                    </div>
                                    <div class="node-header-actions" on:pointerdown=move |ev| ev.stop_propagation()>
                                        <button
                                            class="node-action-btn"
                                            title="Collapse / Expand"
                                            on:click=move |ev| {
                                                ev.stop_propagation();
                                                nodes.update(|list| {
                                                    if let Some(n) = list.iter_mut().find(|n| n.id == node_id_col) {
                                                        n.collapsed = !n.collapsed;
                                                    }
                                                });
                                            }
                                        >
                                            "▾"
                                        </button>

                                        <button
                                            class="node-action-btn"
                                            title="Duplicate node"
                                            on:click=move |ev| {
                                                ev.stop_propagation();
                                                if let Some(orig) = nodes.get_untracked().into_iter().find(|n| n.id == node_id_dup) {
                                                    let uid = next_uid.get_untracked();
                                                    next_uid.set(uid + 1);
                                                    let mut clone_node = orig;
                                                    clone_node.id = format!("{}#{}", clone_node.kind.label(), uid);
                                                    clone_node.code = format!("DUP_{}", uid);
                                                    clone_node.x += 40.0;
                                                    clone_node.y += 40.0;
                                                    clone_node.is_root = false;
                                                    nodes.update(|list| list.push(clone_node));
                                                }
                                            }
                                        >
                                            "⧉"
                                        </button>

                                        {if !node.is_root {
                                            Some(view! {
                                                <button
                                                    class="node-action-btn"
                                                    title="Remove node"
                                                    on:click=move |ev| {
                                                        ev.stop_propagation();
                                                        let del_id = node_id_del.clone();
                                                        edges.update(|list| list.retain(|e| e.from_node != del_id && e.to_node != del_id));
                                                        nodes.update(|list| list.retain(|n| n.id != del_id));
                                                        if selected_node.get_untracked().as_deref() == Some(del_id.as_str()) {
                                                            selected_node.set(None);
                                                        }
                                                    }
                                                >
                                                    "×"
                                                </button>
                                            })
                                        } else {
                                            None
                                        }}
                                    </div>
                                </div>

                                // ROW 2: Visual-First Minimal-Text Body
                                {
                                    let nid_body = node.id.clone();
                                    let n_title = node.title.clone();
                                    let n_kind = node.kind;
                                    move || {
                                        let is_col = nodes.get().iter().find(|n| n.id == nid_body).map(|n| n.collapsed).unwrap_or(false);
                                        if is_col {
                                            return None;
                                        }
                                        Some(view! {
                                            <div class="node-body">
                                                {match n_kind {
                                                    NodeKind::RootCv => view! {
                                                        <div class="cv-hero-row">
                                                            <div class="cv-avatar">
                                                                <img src="assets/avatar.jpg" alt="Debansu Chatterjee" onerror="this.style.display='none'" />
                                                            </div>
                                                            <div>
                                                                <div class="node-title">"Debansu Chatterjee"</div>
                                                                <div class="node-subtitle">"Pune · Computational Designer"</div>
                                                            </div>
                                                        </div>
                                                        <div class="cv-pills-row">
                                                            <span class="metric-pill">"M.Tech IBD"</span>
                                                            <span class="metric-pill metric-pill--teal">"B.Arch"</span>
                                                        </div>
                                                        <div class="cv-icon-links" on:pointerdown=move |ev| ev.stop_propagation()>
                                                            <a class="cv-icon-link" href="https://www.linkedin.com/in/debansu-chatterjeee/" target="_blank" rel="noopener noreferrer">"in ↗"</a>
                                                            <a class="cv-icon-link" href="https://github.com/Escanor-sinofpride" target="_blank" rel="noopener noreferrer">"GitHub ↗"</a>
                                                            <a class="cv-icon-link" href="https://www.behance.net/debansuchatterjee" target="_blank" rel="noopener noreferrer">"Be ↗"</a>
                                                        </div>
                                                    }.into_any(),

                                                    NodeKind::Skills => view! {
                                                        <div class="skills-visual-wrap" on:wheel=move |ev| ev.stop_propagation()>
                                                            <div class="skills-toolbar" on:pointerdown=move |ev| ev.stop_propagation()>
                                                                <span class="metric-pill metric-pill--teal">"9 Tools · /10"</span>
                                                                <div class="mode-toggle">
                                                                    <button
                                                                        class=move || if skill_chart_mode.get() == SkillChartMode::Bars { "mode-btn is-active" } else { "mode-btn" }
                                                                        on:click=move |_| skill_chart_mode.set(SkillChartMode::Bars)
                                                                    >
                                                                        "BARS"
                                                                    </button>
                                                                    <button
                                                                        class=move || if skill_chart_mode.get() == SkillChartMode::Radar { "mode-btn is-active" } else { "mode-btn" }
                                                                        on:click=move |_| skill_chart_mode.set(SkillChartMode::Radar)
                                                                    >
                                                                        "RADAR"
                                                                    </button>
                                                                </div>
                                                            </div>
                                                            {move || render_skills_visual(skill_chart_mode.get())}
                                                            <div class="field-pills">
                                                                <span class="field-pill">"🛸 Drone Mapping"</span>
                                                                <span class="field-pill">"📐 Spatial Scan"</span>
                                                                <span class="field-pill">"📡 3D LiDAR"</span>
                                                            </div>
                                                        </div>
                                                    }.into_any(),

                                                    NodeKind::Certifications => view! {
                                                        <div class="thumb-grid" on:pointerdown=move |ev| ev.stop_propagation() on:wheel=move |ev| ev.stop_propagation()>
                                                            {CERT_TILES.iter().map(|c| {
                                                                let item = LightboxItem {
                                                                    title: c.title.into(),
                                                                    subtitle: format!("{} · {}", c.issuer, c.year),
                                                                    badge: "CERTIFICATE".into(),
                                                                    img_src: c.img_src.into(),
                                                                    sheet_index: None,
                                                                };
                                                                view! {
                                                                    <button class="thumb-tile" on:click=move |_| {
                                                                        lb_zoom.set(1.0);
                                                                        lb_pan.set((0.0, 0.0));
                                                                        lightbox.set(Some(item.clone()));
                                                                    }>
                                                                        <div class="thumb-img-slot">
                                                                            <span style="font-family: var(--font-mono); font-size: 8px; color: var(--text-muted);">"CERT ↗"</span>
                                                                            <img src=c.img_src alt=c.title onerror="this.style.display='none'" />
                                                                        </div>
                                                                        <div class="thumb-title">{c.title}</div>
                                                                        <div class="thumb-sub">{format!("{} · {}", c.issuer, c.year)}</div>
                                                                    </button>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    }.into_any(),

                                                    NodeKind::Copyrights => view! {
                                                        <div class="thumb-grid" on:pointerdown=move |ev| ev.stop_propagation() on:wheel=move |ev| ev.stop_propagation()>
                                                            {COPYRIGHT_TILES.iter().map(|c| {
                                                                let item = LightboxItem {
                                                                    title: c.title.into(),
                                                                    subtitle: format!("{} · {}", c.issuer, c.year),
                                                                    badge: "COPYRIGHT / IP".into(),
                                                                    img_src: c.img_src.into(),
                                                                    sheet_index: None,
                                                                };
                                                                view! {
                                                                    <button class="thumb-tile" on:click=move |_| {
                                                                        lb_zoom.set(1.0);
                                                                        lb_pan.set((0.0, 0.0));
                                                                        lightbox.set(Some(item.clone()));
                                                                    }>
                                                                        <div class="thumb-img-slot">
                                                                            <span style="font-family: var(--font-mono); font-size: 8px; color: var(--text-muted);">"© IP ↗"</span>
                                                                            <img src=c.img_src alt=c.title onerror="this.style.display='none'" />
                                                                        </div>
                                                                        <div class="thumb-title">{c.title}</div>
                                                                        <div class="thumb-sub">{c.year}</div>
                                                                    </button>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    }.into_any(),

                                                    NodeKind::MtechBook => view! {
                                                        <div class="book-actions-row" on:pointerdown=move |ev| ev.stop_propagation()>
                                                            <span class="metric-pill">"12 A1 Sheets"</span>
                                                            <a class="pdf-btn" href=MTECH_BOOK_PDF_URL target="_blank" rel="noopener noreferrer">"OPEN FULL PDF ↗"</a>
                                                        </div>
                                                        <div class="book-group-pills" on:pointerdown=move |ev| ev.stop_propagation()>
                                                            {["All", "Geometry logic", "Plugins & comfort analysis", "Rhino & Grasshopper", "Waffle", "Anemone", "Python attractors", "Reality capture"].into_iter().map(|grp| {
                                                                let g_str = grp.to_string();
                                                                let g_clk = g_str.clone();
                                                                let short = match grp {
                                                                    "All" => "All (12)",
                                                                    "Geometry logic" => "1: Geom",
                                                                    "Plugins & comfort analysis" => "2: Comfort",
                                                                    "Rhino & Grasshopper" => "3-4: GH",
                                                                    "Waffle" => "5-6: Waffle",
                                                                    "Anemone" => "7: Anemone",
                                                                    "Python attractors" => "8: Python",
                                                                    "Reality capture" => "9-12: Scan",
                                                                    _ => grp,
                                                                };
                                                                view! {
                                                                    <button
                                                                        class=move || if book_group_filter.get() == g_str { "mode-btn is-active" } else { "mode-btn" }
                                                                        on:click=move |_| book_group_filter.set(g_clk.clone())
                                                                    >
                                                                        {short}
                                                                    </button>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                        <div class="book-thumb-grid" on:pointerdown=move |ev| ev.stop_propagation() on:wheel=move |ev| ev.stop_propagation()>
                                                            {move || {
                                                                let grp = book_group_filter.get();
                                                                BOOK_SHEETS.iter().enumerate().filter(|(_, s)| grp == "All" || s.group == grp).map(|(idx, s)| {
                                                                    let item = LightboxItem {
                                                                        title: s.title.into(),
                                                                        subtitle: format!("{} · M.Tech Final Submission", s.group),
                                                                        badge: format!("SHEET {:02} / 12", s.number),
                                                                        img_src: s.full_src.into(),
                                                                        sheet_index: Some(idx),
                                                                    };
                                                                    view! {
                                                                        <button class="thumb-tile" on:click=move |_| {
                                                                            lb_zoom.set(1.0);
                                                                            lb_pan.set((0.0, 0.0));
                                                                            lightbox.set(Some(item.clone()));
                                                                        }>
                                                                            <div class="thumb-img-slot">
                                                                                <img src=s.thumb_src alt=s.title loading="lazy" />
                                                                            </div>
                                                                            <div class="thumb-title">{format!("S{:02}", s.number)}</div>
                                                                            <div class="thumb-sub">{s.group}</div>
                                                                        </button>
                                                                    }
                                                                }).collect_view()
                                                            }}
                                                        </div>
                                                    }.into_any(),

                                                    NodeKind::Education => view! {
                                                        <div class="cv-pills-row">
                                                            <span class="metric-pill">"2026–28 M.Tech"</span>
                                                            <span class="metric-pill metric-pill--teal">"2021–26 B.Arch"</span>
                                                        </div>
                                                        <div class="mini-timeline-bars">
                                                            <div class="mini-tbar"><span>"MIT-ADT Pune"</span><span class="mini-tbar-period">"2026–28"</span></div>
                                                            <div class="mini-tbar"><span>"LPU Punjab"</span><span class="mini-tbar-period">"2021–26"</span></div>
                                                        </div>
                                                    }.into_any(),

                                                    NodeKind::Research => view! {
                                                        <div class="cv-pills-row">
                                                            <span class="metric-pill metric-pill--amber">"Sheets 9–12"</span>
                                                            <span class="metric-pill metric-pill--teal">"Waffle 900×600"</span>
                                                        </div>
                                                        <div class="mini-timeline-bars" on:pointerdown=move |ev| ev.stop_propagation()>
                                                            {SHEET_PROJECTS.iter().map(|sp| {
                                                                let s_idx = sp.sheet_num - 1;
                                                                let s = &BOOK_SHEETS[s_idx];
                                                                let item = LightboxItem {
                                                                    title: format!("{} · {}", sp.name, s.title),
                                                                    subtitle: format!("{} · {}", sp.metric, s.group),
                                                                    badge: format!("SHEET {:02} / 12", s.number),
                                                                    img_src: s.full_src.into(),
                                                                    sheet_index: Some(s_idx),
                                                                };
                                                                view! {
                                                                    <div class="mini-tbar">
                                                                        <span>{sp.name}</span>
                                                                        <button
                                                                            class="mini-tbar-btn"
                                                                            on:click=move |_| {
                                                                                lb_zoom.set(1.0);
                                                                                lb_pan.set((0.0, 0.0));
                                                                                lightbox.set(Some(item.clone()));
                                                                            }
                                                                        >
                                                                            {format!("S{:02} ↗", sp.sheet_num)}
                                                                        </button>
                                                                    </div>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    }.into_any(),

                                                    NodeKind::Experience => view! {
                                                        <div class="cv-pills-row">
                                                            <span class="metric-pill metric-pill--teal">"100+ ac"</span>
                                                            <span class="metric-pill">"3 Roles"</span>
                                                        </div>
                                                        <div class="mini-timeline-bars">
                                                            <div class="mini-tbar"><span>"Geo Resource · Pune"</span><span class="mini-tbar-period">"100+ ac"</span></div>
                                                            <div class="mini-tbar"><span>"A2 Chicago · AGX Delhi"</span><span class="mini-tbar-period">"2025–26"</span></div>
                                                        </div>
                                                    }.into_any(),

                                                    NodeKind::Competitions => view! {
                                                        <div class="cv-pills-row">
                                                            <span class="metric-pill">"14 Entries"</span>
                                                            <span class="metric-pill metric-pill--teal">"2024–26"</span>
                                                        </div>
                                                        <div class="mini-timeline-bars">
                                                            <div class="mini-tbar"><span>"Buildner · eVolo · IGBC"</span><span class="mini-tbar-period">"14"</span></div>
                                                        </div>
                                                    }.into_any(),

                                                    NodeKind::Panel => {
                                                        let nid_p = node_id_panel.clone();
                                                        let nid_p2 = node_id_panel.clone();
                                                        view! {
                                                            <div class="node-title">{n_title.clone()}</div>
                                                            <textarea
                                                                class="panel-input"
                                                                prop:value=move || {
                                                                    nodes.get().iter().find(|n| n.id == nid_p).map(|n| n.panel_text.clone()).unwrap_or_default()
                                                                }
                                                                on:pointerdown=move |ev| ev.stop_propagation()
                                                                on:wheel=move |ev| ev.stop_propagation()
                                                                on:input=move |ev| {
                                                                    let val = event_target_value(&ev);
                                                                    nodes.update(|list| {
                                                                        if let Some(n) = list.iter_mut().find(|n| n.id == nid_p2) {
                                                                            n.panel_text = val;
                                                                        }
                                                                    });
                                                                }
                                                            />
                                                        }.into_any()
                                                    }

                                                    NodeKind::ResultViewer => {
                                                        let nid_e = node_id_eval.clone();
                                                        view! {
                                                            {move || {
                                                                let eval = evaluate_result_viewer(&nid_e, &nodes.get(), &edges.get());
                                                                let any_wired = !eval.active_3d_kinds.is_empty();

                                                                view! {
                                                                    <div class="infographic-body" on:wheel=move |ev| ev.stop_propagation()>
                                                                        // Strictly Gated KPI Pills & Widgets (No 0 or — tiles!)
                                                                        {if !any_wired {
                                                                            view! {
                                                                                <div class="chart-box" style="text-align: center; padding: 18px 12px;">
                                                                                    <div class="node-title">"3D Viewport Idle"</div>
                                                                                    <div class="node-subtitle" style="margin-top: 6px;">"Wire any CV node into stream_a to morph 3D geometry & unlock its widget."</div>
                                                                                </div>
                                                                            }.into_any()
                                                                        } else {
                                                                            view! {
                                                                                <div style="display: flex; flex-direction: column; gap: 7px;">
                                                                                    <div class="cv-pills-row">
                                                                                        {if eval.has_projects { Some(view! { <span class="metric-pill metric-pill--amber">"60% Fab Eff"</span> }) } else { None }}
                                                                                        {if eval.has_experience { Some(view! { <span class="metric-pill metric-pill--teal">"100+ ac · 3 Roles"</span> }) } else { None }}
                                                                                        {if eval.has_education { Some(view! { <span class="metric-pill">"2021–28 Edu"</span> }) } else { None }}
                                                                                        {if eval.has_certs { Some(view! { <span class="metric-pill metric-pill--amber">"4 Certs"</span> }) } else { None }}
                                                                                        {if eval.has_copyrights { Some(view! { <span class="metric-pill">"3 IP Works"</span> }) } else { None }}
                                                                                        {if eval.has_book { Some(view! { <span class="metric-pill metric-pill--teal">"M.Tech Book"</span> }) } else { None }}
                                                                                        {if eval.has_competitions { Some(view! { <span class="metric-pill">"14 Comps"</span> }) } else { None }}
                                                                                    </div>

                                                                                    {if eval.has_skills {
                                                                                        Some(view! {
                                                                                            <div class="chart-box">
                                                                                                <div class="skills-toolbar">
                                                                                                    <div class="chart-title">"Skills Proficiency"</div>
                                                                                                    <div class="mode-toggle" on:pointerdown=move |ev| ev.stop_propagation()>
                                                                                                        <button
                                                                                                            class=move || if skill_chart_mode.get() == SkillChartMode::Bars { "mode-btn is-active" } else { "mode-btn" }
                                                                                                            on:click=move |_| skill_chart_mode.set(SkillChartMode::Bars)
                                                                                                        >
                                                                                                            "BARS"
                                                                                                        </button>
                                                                                                        <button
                                                                                                            class=move || if skill_chart_mode.get() == SkillChartMode::Radar { "mode-btn is-active" } else { "mode-btn" }
                                                                                                            on:click=move |_| skill_chart_mode.set(SkillChartMode::Radar)
                                                                                                        >
                                                                                                            "RADAR"
                                                                                                        </button>
                                                                                                    </div>
                                                                                                </div>
                                                                                                {move || render_skills_visual(skill_chart_mode.get())}
                                                                                            </div>
                                                                                        })
                                                                                    } else {
                                                                                        None
                                                                                    }}

                                                                                    {if eval.has_education || eval.has_experience {
                                                                                        Some(view! {
                                                                                            <div class="timeline-strip">
                                                                                                {if eval.has_education { Some(view! { <span class="timeline-pill">"2021–26 B.Arch"</span> }) } else { None }}
                                                                                                {if eval.has_experience { Some(view! { <span class="timeline-pill">"2025–26 Practice"</span> }) } else { None }}
                                                                                                {if eval.has_education { Some(view! { <span class="timeline-pill">"2026–28 M.Tech"</span> }) } else { None }}
                                                                                            </div>
                                                                                        })
                                                                                    } else {
                                                                                        None
                                                                                    }}
                                                                                </div>
                                                                            }.into_any()
                                                                        }}
                                                                    </div>
                                                                }
                                                            }}
                                                        }.into_any()
                                                    }
                                                }}
                                            </div>
                                        })
                                    }
                                }

                                // ROW 3: Dedicated Port Rail
                                <div class="node-ports-rail">
                                    <div class="ports-col ports-col--in">
                                        {inputs_vec.into_iter().enumerate().map(|(idx, port)| {
                                            let nid_disc = node_id.clone();
                                            let port_label = port.label.clone();
                                            let port_type = port.port_type;
                                            view! {
                                                <div class="port-row port-row--in">
                                                    <span
                                                        class="port-dot"
                                                        data-cv-port=format!("{}:0:{}", nid_disc, idx)
                                                        style=move || format!("background: {};", port_type.color(is_light.get()))
                                                        title=format!("Input: {port_label}")
                                                    ></span>
                                                    <span class="port-label">{port_label}</span>
                                                    {move || {
                                                        let is_conn = edges.get().iter().any(|e| e.to_node == nid_disc && e.to_port == idx);
                                                        if is_conn {
                                                            let nid_c = nid_disc.clone();
                                                            Some(view! {
                                                                <button
                                                                    class="port-disconnect-btn"
                                                                    title="Disconnect incoming wires"
                                                                    on:pointerdown=move |ev| ev.stop_propagation()
                                                                    on:click=move |ev| {
                                                                        ev.stop_propagation();
                                                                        edges.update(|list| list.retain(|e| !(e.to_node == nid_c && e.to_port == idx)));
                                                                    }
                                                                >
                                                                    "×"
                                                                </button>
                                                            })
                                                        } else {
                                                            None
                                                        }
                                                    }}
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>

                                    <div class="ports-col ports-col--out">
                                        {outputs_vec.into_iter().enumerate().map(|(idx, port)| {
                                            let port_label = port.label.clone();
                                            let port_type = port.port_type;
                                            let spawn_kind = port.spawn_kind;
                                            let nid_drag = node_id.clone();
                                            let nid_ext = node_id.clone();

                                            view! {
                                                <div class="port-row port-row--out">
                                                    {if spawn_kind.is_some() {
                                                        Some(view! {
                                                            <button
                                                                class="port-extrude-btn"
                                                                title=format!("Extrude {port_label} node")
                                                                on:pointerdown=move |ev| ev.stop_propagation()
                                                                on:click=move |ev| {
                                                                    ev.stop_propagation();
                                                                    extrude_from_port(nid_ext.clone(), idx, port_type, spawn_kind, None);
                                                                }
                                                            >
                                                                "+"
                                                            </button>
                                                        })
                                                    } else {
                                                        None
                                                    }}
                                                    <span class="port-label">{port_label.clone()}</span>
                                                    <span
                                                        class="port-dot"
                                                        data-cv-port=format!("{}:1:{}", nid_drag, idx)
                                                        style=move || format!("background: {};", port_type.color(is_light.get()))
                                                        title=format!("Drag wire from {port_label}")
                                                        on:pointerdown=move |ev: web_sys::PointerEvent| {
                                                            ev.stop_propagation();
                                                            if let Some(vp_el) = vp_ref.get_untracked() {
                                                                let _ = vp_el.set_pointer_capture(ev.pointer_id());
                                                            }
                                                            if let Some(n) = nodes.get_untracked().into_iter().find(|n| n.id == nid_drag) {
                                                                let cur = camera.get_untracked();
                                                                let (sx, sy) = dom_cv_port_world_pos(&n, true, idx, cur);
                                                                let (wx, wy) = screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cur);
                                                                wire_preview.set(Some(WirePreview {
                                                                    start_x: sx,
                                                                    start_y: sy,
                                                                    end_x: wx,
                                                                    end_y: wy,
                                                                    color: port_type.color(is_light.get_untracked()),
                                                                }));
                                                                drag_mode.set(DragMode::Wire {
                                                                    from_node: nid_drag.clone(),
                                                                    from_port: idx,
                                                                    port_type,
                                                                });
                                                            }
                                                        }
                                                    ></span>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>

                                // Bottom-right Resize Handle
                                <div
                                    class="resize-handle"
                                    title="Drag to resize node"
                                    on:pointerdown=move |ev: web_sys::PointerEvent| {
                                        ev.stop_propagation();
                                        ev.prevent_default();
                                        if let Some(target) = ev.current_target() {
                                            if let Ok(el) = target.dyn_into::<web_sys::Element>() {
                                                let _ = el.set_pointer_capture(ev.pointer_id());
                                            }
                                        }
                                        if let Some(n) = nodes.get_untracked().into_iter().find(|n| n.id == node_id_res) {
                                            drag_mode.set(DragMode::Resize {
                                                id: node_id_res.clone(),
                                                start_x: ev.client_x() as f64,
                                                start_y: ev.client_y() as f64,
                                                orig_w: n.width,
                                                orig_h: n.height,
                                            });
                                        }
                                    }
                                    on:pointermove=move |ev: web_sys::PointerEvent| {
                                        if let DragMode::Resize { id, start_x, start_y, orig_w, orig_h } = drag_mode.get_untracked() {
                                            ev.stop_propagation();
                                            let dx = ev.client_x() as f64 - start_x;
                                            let dy = ev.client_y() as f64 - start_y;
                                            let zoom = camera.get_untracked().zoom;
                                            nodes.update(|list| {
                                                if let Some(n) = list.iter_mut().find(|n| n.id == id) {
                                                    let (min_w, min_h) = n.kind.min_size();
                                                    n.width = (orig_w + dx / zoom).max(min_w);
                                                    n.height = (orig_h + dy / zoom).max(min_h);
                                                }
                                            });
                                        }
                                    }
                                    on:pointerup=move |ev: web_sys::PointerEvent| {
                                        if matches!(drag_mode.get_untracked(), DragMode::Resize { .. }) {
                                            ev.stop_propagation();
                                            if let Some(target) = ev.current_target() {
                                                if let Ok(el) = target.dyn_into::<web_sys::Element>() {
                                                    let _ = el.release_pointer_capture(ev.pointer_id());
                                                }
                                            }
                                            if dragging_3d_handle.get_untracked() {
            dragging_3d_handle.set(false);
            three_pointer_up_3d();
            let (ax, _, _) = gh_attr_pos.get_untracked();
            gh_nodes.update(|list| {
                for n in list.iter_mut() {
                    if n.kind == GhKind::Point {
                        n.value = ax;
                    }
                }
            });
        }
        drag_mode.set(DragMode::None);
                                        }
                                    }
                                    on:pointercancel=move |_| {
                                        if dragging_3d_handle.get_untracked() {
            dragging_3d_handle.set(false);
            three_pointer_up_3d();
            let (ax, _, _) = gh_attr_pos.get_untracked();
            gh_nodes.update(|list| {
                for n in list.iter_mut() {
                    if n.kind == GhKind::Point {
                        n.value = ax;
                    }
                }
            });
        }
        drag_mode.set(DragMode::None);
                                    }
                                ></div>
                            </article>
                        }
                    }
                />
            </div>

            // Lightbox Modal with Zoom, Pan, Arrow Keys & Esc
            {move || {
                let item = lightbox.get()?;
                let sheet_idx = item.sheet_index;
                Some(view! {
                    <div
                        class="lightbox-backdrop"
                        on:pointerdown=move |ev| ev.stop_propagation()
                        on:click=move |_| lightbox.set(None)
                    >
                        <div class="lightbox-card" on:click=move |ev| ev.stop_propagation()>
                            <div class="lightbox-head">
                                <div>
                                    <div class="inspector-code">{item.badge}</div>
                                    <h3 class="inspector-title">{item.title.clone()}</h3>
                                    <div class="inspector-sub">{item.subtitle}</div>
                                </div>
                                <div class="lightbox-controls">
                                    {if let Some(idx) = sheet_idx {
                                        Some(view! {
                                            <button class="hud-btn" on:click=move |_| {
                                                let prev = (idx + BOOK_SHEETS.len() - 1) % BOOK_SHEETS.len();
                                                let s = &BOOK_SHEETS[prev];
                                                lb_zoom.set(1.0);
                                                lb_pan.set((0.0, 0.0));
                                                lightbox.set(Some(LightboxItem {
                                                    title: s.title.into(),
                                                    subtitle: format!("{} · M.Tech Final Submission", s.group),
                                                    badge: format!("SHEET {:02} / 12", s.number),
                                                    img_src: s.full_src.into(),
                                                    sheet_index: Some(prev),
                                                }));
                                            }>"‹"</button>
                                            <button class="hud-btn" on:click=move |_| {
                                                let next = (idx + 1) % BOOK_SHEETS.len();
                                                let s = &BOOK_SHEETS[next];
                                                lb_zoom.set(1.0);
                                                lb_pan.set((0.0, 0.0));
                                                lightbox.set(Some(LightboxItem {
                                                    title: s.title.into(),
                                                    subtitle: format!("{} · M.Tech Final Submission", s.group),
                                                    badge: format!("SHEET {:02} / 12", s.number),
                                                    img_src: s.full_src.into(),
                                                    sheet_index: Some(next),
                                                }));
                                            }>"›"</button>
                                        })
                                    } else {
                                        None
                                    }}
                                    <button class="hud-btn" on:click=move |_| lb_zoom.update(|z| *z = (*z * 0.82).max(0.6))>"−"</button>
                                    <span class="hud-zoom-readout">{move || format!("{}%", (lb_zoom.get() * 100.0).round() as i32)}</span>
                                    <button class="hud-btn" on:click=move |_| lb_zoom.update(|z| *z = (*z * 1.22).min(4.5))>"+"</button>
                                    <button class="hud-btn" on:click=move |_| { lb_zoom.set(1.0); lb_pan.set((0.0, 0.0)); }>"1:1"</button>
                                    <button class="inspector-close" on:click=move |_| lightbox.set(None)>"×"</button>
                                </div>
                            </div>
                            <div class="lightbox-body">
                                <div
                                    class="lightbox-img-frame"
                                    on:pointerdown=move |ev: web_sys::PointerEvent| {
                                        ev.stop_propagation();
                                        let (px, py) = lb_pan.get_untracked();
                                        lb_dragging.set(Some((ev.client_x() as f64, ev.client_y() as f64, px, py)));
                                    }
                                    on:pointermove=move |ev: web_sys::PointerEvent| {
                                        if let Some((sx, sy, ox, oy)) = lb_dragging.get_untracked() {
                                            ev.stop_propagation();
                                            lb_pan.set((ox + (ev.client_x() as f64 - sx), oy + (ev.client_y() as f64 - sy)));
                                        }
                                    }
                                    on:pointerup=move |_| lb_dragging.set(None)
                                    on:pointercancel=move |_| lb_dragging.set(None)
                                >
                                    <img
                                        src=item.img_src.clone()
                                        alt=item.title.clone()
                                        style=move || {
                                            let z = lb_zoom.get();
                                            let (px, py) = lb_pan.get();
                                            format!("transform: translate({px:.1}px, {py:.1}px) scale({z:.3});")
                                        }
                                        onerror="this.style.display='none'"
                                    />
                                </div>
                            </div>
                        </div>
                    </div>
                })
            }}

            // Right-Side Inspector Drawer
            {move || {
                let sel_id = selected_node.get()?;
                let node: PatchNode = nodes.get().into_iter().find(|n| n.id == sel_id)?;

                Some(view! {
                    <aside
                        class="inspector-drawer"
                        on:pointerdown=move |ev| ev.stop_propagation()
                        on:wheel=move |ev| ev.stop_propagation()
                    >
                        <div class="inspector-head">
                            <div>
                                <div class="inspector-code">{format!("{} · {}", node.code, node.kind.label())}</div>
                                <h2 class="inspector-title">{node.title.clone()}</h2>
                                <div class="inspector-sub">{node.subtitle.clone()}</div>
                            </div>
                            <button
                                class="inspector-close"
                                aria-label="Close inspector"
                                on:click=move |_| selected_node.set(None)
                            >
                                "×"
                            </button>
                        </div>

                        <div class="inspector-scroll">
                            <p class="inspector-summary">{node.summary.clone()}</p>

                            {if node.kind == NodeKind::ResultViewer {
                                let eval = evaluate_result_viewer(&node.id, &nodes.get(), &edges.get());
                                Some(view! {
                                    <div>
                                        <div class="inspector-section-label">"Evaluated Dossier"</div>
                                        {eval.filtered_items.into_iter().map(|(cat, title, meta)| view! {
                                            <div class="entry-card">
                                                <div class="entry-title">{title}</div>
                                                <div class="entry-meta">{format!("{cat} · {meta}")}</div>
                                            </div>
                                        }).collect_view()}
                                    </div>
                                })
                            } else {
                                None
                            }}

                            {if !node.entries.is_empty() {
                                Some(view! {
                                    <div>
                                        <div class="inspector-section-label">"CV Records"</div>
                                        {node.entries.iter().map(|e| view! {
                                            <div class="entry-card">
                                                <div class="entry-title">{e.title}</div>
                                                <div class="entry-meta">{format!("{} · {}", e.org, e.period)}</div>
                                                {if !e.highlights.is_empty() {
                                                    Some(view! {
                                                        <ul class="entry-list">
                                                            {e.highlights.iter().map(|h| view! { <li>{*h}</li> }).collect_view()}
                                                        </ul>
                                                    })
                                                } else {
                                                    None
                                                }}
                                            </div>
                                        }).collect_view()}
                                    </div>
                                })
                            } else {
                                None
                            }}

                            <div>
                                <div class="inspector-section-label">"Tags"</div>
                                <div class="tag-row">
                                    {node.tags.iter().map(|t| view! {
                                        <span class="stack-tag">{*t}</span>
                                    }).collect_view()}
                                </div>
                            </div>

                            {if !node.links.is_empty() {
                                Some(view! {
                                    <div>
                                        <div class="inspector-section-label">"Links"</div>
                                        {node.links.iter().map(|l| view! {
                                            <a class="link-btn" href=l.url target="_blank" rel="noopener noreferrer">
                                                <span>{l.label}</span>
                                                <span>"↗"</span>
                                            </a>
                                        }).collect_view()}
                                    </div>
                                })
                            } else {
                                None
                            }}
                        </div>
                    </aside>
                })
            }}

            // Bottom-Left Per-Model 3D Controls Dock (visible only on MY CV workspace)
            <Show when=move || story_stage.get() == StoryStage::Workspace && workspace_mode.get() == WorkspaceMode::MyCv>
                <div class="model-dock" on:pointerdown=move |ev| ev.stop_propagation()>
                    {move || model_cfgs.get().into_iter().map(|(key, label, color, vis, _, _, _)| {
                        let k1 = key.clone();
                        let k2 = key.clone();
                        view! {
                            <button
                                class=move || if active_model_pop.get().as_deref() == Some(k1.as_str()) { "model-dot-btn is-active" } else { "model-dot-btn" }
                                title=label
                                style=format!("color:{color};opacity:{};", if vis { "1" } else { "0.4" })
                                on:click=move |_| {
                                    let mut iso_params = (8.0_f64, 0.35_f64, 1.0_f64);
                                    model_cfgs.update(|cs| {
                                        for c in cs.iter_mut() {
                                            if c.0 == k2 {
                                                c.3 = true;
                                                iso_params = (c.4, c.5, c.6);
                                            } else {
                                                c.3 = false;
                                            }
                                        }
                                    });
                                    waffle_isolated.set(k2 == "projects");
                                    three_isolate_model(&k2, iso_params.0, iso_params.1, iso_params.2);
                                    if active_model_pop.get_untracked().as_deref() == Some(k2.as_str()) {
                                        active_model_pop.set(None);
                                    } else {
                                        active_model_pop.set(Some(k2.clone()));
                                    }
                                }
                            >
                                "●"
                            </button>
                        }
                    }).collect_view()}
                </div>

                {move || active_model_pop.get().and_then(|ak| {
                    model_cfgs.get().into_iter().find(|c| c.0 == ak)
                }).map(|(key, label, color, vis, cnt, tw, ht)| {
                    let k_vis = key.clone();
                    let k_foc = key.clone();
                    let k_rst = key.clone();
                    let k_c = key.clone();
                    let k_t = key.clone();
                    let k_h = key.clone();
                    view! {
                        <div class="model-popover" on:pointerdown=move |ev| ev.stop_propagation()>
                            <div style="display:flex;align-items:center;justify-content:space-between;">
                                <span style=format!("font-weight:700;color:{color};")>{label}</span>
                                <div style="display:flex;gap:4px;">
                                    <button class="node-action-btn" on:click=move |_| {
                                        model_cfgs.update(|cs| if let Some(c) = cs.iter_mut().find(|x| x.0 == k_vis) {
                                            c.3 = !c.3;
                                            three_set_model_config(&c.0, c.3, c.4, c.5, c.6);
                                        });
                                    }>{if vis { "Hide" } else { "Show" }}</button>
                                    <button class="node-action-btn" on:click=move |_| three_focus_model(&k_foc)>"Focus"</button>
                                    <button class="node-action-btn" on:click=move |_| {
                                        model_cfgs.update(|cs| if let Some(c) = cs.iter_mut().find(|x| x.0 == k_rst) {
                                            c.3 = true; c.4 = 8.0; c.5 = 0.35; c.6 = 1.0;
                                            three_set_model_config(&c.0, true, 8.0, 0.35, 1.0);
                                        });
                                    }>"Reset"</button>
                                </div>
                            </div>
                            <div class="slider-row">
                                <span>"CNT"</span>
                                <input type="range" min="3" max="14" step="1" class="gh-slider" prop:value=cnt.to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            model_cfgs.update(|cs| if let Some(c) = cs.iter_mut().find(|x| x.0 == k_c) {
                                                c.4 = v; three_set_model_config(&c.0, c.3, c.4, c.5, c.6);
                                            });
                                        }
                                    }
                                />
                                <span>{format!("{cnt:.0}")}</span>
                            </div>
                            <div class="slider-row">
                                <span>"TW"</span>
                                <input type="range" min="-1.5" max="1.5" step="0.05" class="gh-slider" prop:value=tw.to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            model_cfgs.update(|cs| if let Some(c) = cs.iter_mut().find(|x| x.0 == k_t) {
                                                c.5 = v; three_set_model_config(&c.0, c.3, c.4, c.5, c.6);
                                            });
                                        }
                                    }
                                />
                                <span>{format!("{tw:.2}")}</span>
                            </div>
                            <div class="slider-row">
                                <span>"HT"</span>
                                <input type="range" min="0.4" max="1.8" step="0.05" class="gh-slider" prop:value=ht.to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            model_cfgs.update(|cs| if let Some(c) = cs.iter_mut().find(|x| x.0 == k_h) {
                                                c.6 = v; three_set_model_config(&c.0, c.3, c.4, c.5, c.6);
                                            });
                                        }
                                    }
                                />
                                <span>{format!("{ht:.2}x")}</span>
                            </div>
                        </div>
                    }
                })}

                // MY CV 2-Step Onboarding Guide: Step 1 (Character + Cloud above bottom-left dots)
                <div
                    class=move || {
                        let mut cls = if cv_guide_step.get() == 1 {
                            "cv-guide-step1 is-visible".to_string()
                        } else {
                            "cv-guide-step1".to_string()
                        };
                        if active_model_pop.get().is_some() {
                            cls.push_str(" has-popover");
                        }
                        cls
                    }
                    aria-hidden="true"
                >
                    <svg viewBox="0 0 218 196" width="218" height="196" fill="none">
                        <path
                            d="M 46 66 C 20 66 10 49 20 35 C 18 17 44 8 68 18 C 86 4 132 4 150 18 C 174 8 200 17 198 35 C 208 49 198 66 172 66 Z"
                            fill="var(--bg-void)"
                            stroke="currentColor"
                            stroke-width="2.2"
                            stroke-linejoin="round"
                        />
                        <text
                            x="109"
                            y="41"
                            text-anchor="middle"
                            dominant-baseline="central"
                            fill="currentColor"
                            stroke="none"
                            style="font-family: 'JetBrains Mono', monospace; font-size: 11px; font-weight: 600;"
                        >
                            "Interact with Background"
                        </text>
                        <circle cx="94" cy="80" r="5.0" fill="var(--bg-void)" stroke="currentColor" stroke-width="1.9" />
                        <circle cx="84" cy="93" r="3.6" fill="var(--bg-void)" stroke="currentColor" stroke-width="1.8" />
                        <circle cx="76" cy="104" r="2.4" fill="var(--bg-void)" stroke="currentColor" stroke-width="1.6" />
                        <g stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round">
                            <line x1="68" y1="170" x2="56" y2="191" />
                            <line x1="68" y1="170" x2="80" y2="191" />
                            <line x1="68" y1="140" x2="68" y2="170" />
                            <line x1="68" y1="147" x2="54" y2="162" />
                            <line x1="68" y1="147" x2="94" y2="136" />
                            <circle cx="68" cy="127" r="12" fill="var(--bg-void)" />
                            <circle cx="64.5" cy="125" r="1.6" fill="currentColor" stroke="none" />
                            <circle cx="71.5" cy="125" r="1.6" fill="currentColor" stroke="none" />
                        </g>
                    </svg>
                </div>

                // Step 2 (Callout centered above "Clean Everything" button)
                <div
                    class=move || if cv_guide_step.get() == 2 { "cv-guide-step2 is-visible" } else { "cv-guide-step2" }
                    style=move || {
                        let (cx, ty, adx) = cv_step2_pos.get();
                        format!("--g2-x:{cx:.1}px;--g2-y:{ty:.1}px;--g2-adx:{adx:.1}px;")
                    }
                    aria-hidden="true"
                >
                    <span>"Click this to remove the script"</span>
                    <span class="cv-guide-step2-arrow"></span>
                </div>
            </Show>

            // Bottom HUD: GH INTERFACE shows Run Graph, Spawn All, Auto-Arrange; MY CV unchanged
            <Show when=move || story_stage.get() == StoryStage::Workspace && workspace_mode.get() == WorkspaceMode::GhInterface>
                <nav class="bottom-hud" on:pointerdown=move |ev| ev.stop_propagation()>
                    <button
                        class="hud-btn hud-btn--run"
                        on:click=move |_| {
                            let (json, _) = evaluate_gh_sandbox_at(&gh_nodes.get_untracked(), &gh_edges.get_untracked(), Some(gh_attr_pos.get_untracked()));
                            three_update_gh_sandbox(&json);
                            three_focus_model("gh");
                            let gnodes = gh_nodes.get_untracked();
                            if !gnodes.is_empty() {
                                let min_x = gnodes.iter().map(|n| n.x).fold(f64::INFINITY, f64::min);
                                let min_y = gnodes.iter().map(|n| n.y).fold(f64::INFINITY, f64::min);
                                let max_x = gnodes.iter().map(|n| n.x + 230.0).fold(f64::NEG_INFINITY, f64::max);
                                let max_y = gnodes.iter().map(|n| n.y + 180.0).fold(f64::NEG_INFINITY, f64::max);
                                if let Some(win) = web_sys::window() {
                                    let vw = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
                                    let vh = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
                                    let zoom = ((vw - 80.0) / (max_x - min_x).max(200.0)).min((vh - 220.0) / (max_y - min_y).max(200.0)).clamp(0.45, 1.0);
                                    let pan_x = (vw - (max_x - min_x) * zoom) * 0.5 - min_x * zoom;
                                    let pan_y = (vh - (max_y - min_y) * zoom) * 0.5 - min_y * zoom + 24.0;
                                    camera.set(CameraState { pan_x, pan_y, zoom });
                                }
                            }
                        }
                    >
                        "▶ Run Graph"
                    </button>
                    <button
                        class="hud-btn"
                        title="Clear all nodes, wires, and 3D preview"
                        on:click=move |_| {
                            push_gh_undo();
                            gh_nodes.set(Vec::new());
                            gh_edges.set(Vec::new());
                            gh_wire_from.set(None);
                            gh_wire_drag.set(None);
                            three_update_gh_sandbox("{\"points\":[],\"boxes\":[],\"waffles\":[]}");
                        }
                    >
                        "Clear"
                    </button>
                    <button
                        class="hud-btn"
                        title="Auto-arrange nodes left-to-right"
                        on:click=move |_| {
                            let edges_snapshot = gh_edges.get_untracked();
                            gh_nodes.update(|list| auto_arrange_gh_nodes(list, &edges_snapshot));
                        }
                    >
                        "Auto-Arrange"
                    </button>
                    <button
                        class="hud-btn"
                        title="Add live Panel readout node"
                        on:click=move |_| {
                            let id_num = gh_uid.get_untracked();
                            gh_uid.set(id_num + 1);
                            gh_nodes.update(|list| {
                                list.push(GhNode {
                                    id: format!("gh_res_{id_num}"),
                                    kind: GhKind::Panel,
                                    x: 780.0,
                                    y: 220.0,
                                    value: 1.0,
                                    preview: true,
                                });
                            });
                        }
                    >
                        "Result"
                    </button>
                </nav>
            </Show>

            <nav
                class="bottom-hud"
                style=move || {
                    if story_stage.get() == StoryStage::Workspace && workspace_mode.get() == WorkspaceMode::MyCv {
                        ""
                    } else {
                        "display: none;"
                    }
                }
                on:pointerdown=move |ev| ev.stop_propagation()
            >
                <div class="hud-group">
                    <button class="hud-btn" on:click=reset_view>"Reset"</button>
                    <button class="hud-btn" on:click={
                        let az = adjust_zoom.clone();
                        move |_| az(0.88)
                    }>"−"</button>
                    <span class="hud-zoom-readout">
                        {move || format!("{}%", (camera.get().zoom * 100.0).round() as i32)}
                    </span>
                    <button class="hud-btn" on:click={
                        let az = adjust_zoom.clone();
                        move |_| az(1.14)
                    }>"+"</button>
                </div>

                <div class="hud-divider"></div>

                <div class="hud-group">
                    <button
                        class="hud-btn"
                        title="Add Result Viewer node"
                        on:click=move |_| {
                            let uid = next_uid.get_untracked();
                            next_uid.set(uid + 1);
                            nodes.update(|list| {
                                list.push(create_category_node(NodeKind::ResultViewer, format!("RESULT_{uid}"), 1180.0, 120.0 + ((uid % 3) as f64) * 40.0));
                            });
                        }
                    >
                        "+ Result"
                    </button>
                    <button class="hud-btn" on:click=move |_| { cv_clean_mode.set(false); fit_cv_req.update(|s| *s += 1); }>"Auto-Arrange"</button>
                    <button
                        node_ref=clean_btn_ref
                        class=move || if cv_clean_mode.get() { "hud-btn is-active" } else { "hud-btn" }
                        on:click=move |_| {
                            dismiss_cv_guide();
                            let next = !cv_clean_mode.get_untracked();
                            cv_clean_mode.set(next);
                            if next {
                                selected_node.set(None);
                                hovered_node.set(None);
                                wire_preview.set(None);
                                is_tour_running.set(false);
                            }
                        }
                    >
                        {move || if cv_clean_mode.get() { "Show Nodes" } else { "Clean Everything" }}
                    </button>
                </div>

                <div class="hud-divider"></div>

                <button
                    class=move || if is_tour_running.get() { "hud-btn hud-btn--run is-active" } else { "hud-btn hud-btn--run" }
                    on:click=move |_| {
                        let next = !is_tour_running.get_untracked();
                        if next {
                            cv_clean_mode.set(false);
                            spawn_all_categories();
                        }
                        is_tour_running.set(next);
                    }
                >
                    {move || if is_tour_running.get() { "⏸ PAUSE" } else { "▶ RUN GRAPH" }}
                </button>
            </nav>

            // GraphDebugOverlay (active only with ?debug=1)
            {if debug_enabled {
                Some(view! {
                    <Show when=move || story_stage.get() == StoryStage::Workspace>
                        <div style="position:fixed;inset:0;pointer-events:none;z-index:9999;">
                            <svg width="100%" height="100%">
                                {move || {
                                    let cam = camera.get();
                                    let wm = workspace_mode.get();
                                    if wm == WorkspaceMode::GhInterface {
                                        let r_px = (28.0 * cam.zoom).max(2.0);
                                        let hover = gh_hover_notch.get();
                                        gh_nodes.get().into_iter().flat_map(|n| {
                                            let mut items = Vec::new();
                                            for (pi, _) in n.kind.inputs().iter().enumerate() {
                                                let (wx, wy) = gh_socket_world_pos(&n, false, pi);
                                                let sx = wx * cam.zoom + cam.pan_x;
                                                let sy = wy * cam.zoom + cam.pan_y;
                                                let snapped = hover.as_ref().map(|h| h.0 == n.id && h.1 == pi && !h.2).unwrap_or(false);
                                                items.push((sx, sy, wx, wy, snapped));
                                            }
                                            for (po, _) in n.kind.outputs().iter().enumerate() {
                                                let (wx, wy) = gh_socket_world_pos(&n, true, po);
                                                let sx = wx * cam.zoom + cam.pan_x;
                                                let sy = wy * cam.zoom + cam.pan_y;
                                                let snapped = hover.as_ref().map(|h| h.0 == n.id && h.1 == po && h.2).unwrap_or(false);
                                                items.push((sx, sy, wx, wy, snapped));
                                            }
                                            items
                                        }).map(|(sx, sy, wx, wy, snapped)| view! {
                                            <g>
                                                <circle
                                                    cx=format!("{sx:.1}") cy=format!("{sy:.1}") r=format!("{r_px:.1}")
                                                    fill=if snapped { "rgba(46, 204, 113, 0.18)" } else { "rgba(56, 189, 248, 0.08)" }
                                                    stroke=if snapped { "#2ecc71" } else { "#38bdf8" }
                                                    stroke-width="1" stroke-dasharray="3 3"
                                                />
                                                <circle cx=format!("{sx:.1}") cy=format!("{sy:.1}") r="2.5" fill="#f43f5e" />
                                                <text x=format!("{:.1}", sx + 6.0) y=format!("{:.1}", sy - 6.0) font-size="9" fill="#e2e8f0" font-family="monospace">
                                                    {format!("{},{}", wx.round() as i32, wy.round() as i32)}
                                                </text>
                                            </g>
                                        }).collect_view()
                                    } else {
                                        let r_px = (28.0 * cam.zoom).max(2.0);
                                        nodes.get().into_iter().flat_map(|n| {
                                            let mut items = Vec::new();
                                            for pi in 0..n.inputs.len() {
                                                let (wx, wy) = port_position(&n, false, pi);
                                                items.push((wx * cam.zoom + cam.pan_x, wy * cam.zoom + cam.pan_y, wx, wy));
                                            }
                                            for po in 0..n.outputs.len() {
                                                let (wx, wy) = port_position(&n, true, po);
                                                items.push((wx * cam.zoom + cam.pan_x, wy * cam.zoom + cam.pan_y, wx, wy));
                                            }
                                            items
                                        }).map(|(sx, sy, wx, wy)| view! {
                                            <g>
                                                <circle
                                                    cx=format!("{sx:.1}") cy=format!("{sy:.1}") r=format!("{r_px:.1}")
                                                    fill="rgba(56, 189, 248, 0.08)" stroke="#38bdf8"
                                                    stroke-width="1" stroke-dasharray="3 3"
                                                />
                                                <circle cx=format!("{sx:.1}") cy=format!("{sy:.1}") r="2.5" fill="#f43f5e" />
                                                <text x=format!("{:.1}", sx + 6.0) y=format!("{:.1}", sy - 6.0) font-size="9" fill="#e2e8f0" font-family="monospace">
                                                    {format!("{},{}", wx.round() as i32, wy.round() as i32)}
                                                </text>
                                            </g>
                                        }).collect_view()
                                    }
                                }}
                            </svg>
                            <div style="position:fixed;top:8px;left:8px;padding:6px 8px;background:rgba(15,23,42,0.85);color:#e2e8f0;font-family:monospace;font-size:10px;border-radius:6px;line-height:1.4;">
                                {move || {
                                    let cam = camera.get();
                                    let wm = workspace_mode.get();
                                    let (nc, ec, m_lbl) = if wm == WorkspaceMode::GhInterface {
                                        (gh_nodes.get().len(), gh_edges.get().len(), "GH_INTERFACE")
                                    } else {
                                        (nodes.get().len(), edges.get().len(), "MY_CV")
                                    };
                                    view! {
                                        <div>{format!("ZOOM: {:.2} (min 0.20 / max 3.00)", cam.zoom)}</div>
                                        <div>{format!("PAN: {}, {}", cam.pan_x.round() as i32, cam.pan_y.round() as i32)}</div>
                                        <div>"BOUNDS: UNBOUNDED"</div>
                                        <div>{format!("MODE: {m_lbl} | NODES: {nc} | WIRES: {ec}")}</div>
                                    }
                                }}
                            </div>
                        </div>
                    </Show>
                })
            } else {
                None
            }}
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
