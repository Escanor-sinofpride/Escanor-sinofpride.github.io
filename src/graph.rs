use std::collections::{HashMap, HashSet, VecDeque};
use web_sys::CanvasRenderingContext2d;

use crate::data::{NodeKind, PatchEdge, PatchNode, STAGES};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraState {
    pub pan_x: f64,
    pub pan_y: f64,
    pub zoom: f64,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            pan_x: 36.0,
            pan_y: 44.0,
            zoom: 0.96,
        }
    }
}

#[derive(Clone, Debug)]
pub struct WirePreview {
    pub start_x: f64,
    pub start_y: f64,
    pub end_x: f64,
    pub end_y: f64,
    pub color: &'static str,
}

#[derive(Clone, Debug, Default)]
pub struct ResultEval {
    pub has_education: bool,
    pub has_projects: bool,
    pub has_experience: bool,
    pub has_skills: bool,
    pub has_certs: bool,
    pub has_copyrights: bool,
    pub has_book: bool,
    pub has_competitions: bool,
    pub filter_query: String,
    pub filtered_items: Vec<(String, String, String)>,
    pub active_3d_kinds: Vec<&'static str>,
}

pub fn evaluate_result_viewer(
    viewer_id: &str,
    nodes: &[PatchNode],
    edges: &[PatchEdge],
) -> ResultEval {
    let mut upstream = HashSet::new();
    let mut q = VecDeque::new();
    q.push_back(viewer_id.to_string());

    while let Some(curr) = q.pop_front() {
        for e in edges {
            if e.to_node == curr && upstream.insert(e.from_node.clone()) {
                q.push_back(e.from_node.clone());
            }
        }
    }

    let mut eval = ResultEval::default();
    let mut filters: Vec<String> = Vec::new();
    let mut source_nodes: Vec<&PatchNode> = Vec::new();

    for n in nodes {
        if !upstream.contains(&n.id) {
            continue;
        }
        match n.kind {
            NodeKind::Panel => {
                let txt = n.panel_text.trim();
                if !txt.is_empty() {
                    filters.push(txt.to_lowercase());
                }
            }
            NodeKind::ResultViewer | NodeKind::RootCv => {}
            _ => {
                source_nodes.push(n);
                match n.kind {
                    NodeKind::Education => eval.has_education = true,
                    NodeKind::Research => eval.has_projects = true,
                    NodeKind::Experience => eval.has_experience = true,
                    NodeKind::Skills => eval.has_skills = true,
                    NodeKind::Certifications => eval.has_certs = true,
                    NodeKind::Copyrights => eval.has_copyrights = true,
                    NodeKind::MtechBook => eval.has_book = true,
                    NodeKind::Competitions => eval.has_competitions = true,
                    _ => {}
                }
            }
        }
    }

    if eval.has_projects { eval.active_3d_kinds.push("projects"); }
    if eval.has_experience { eval.active_3d_kinds.push("experience"); }
    if eval.has_skills { eval.active_3d_kinds.push("skills"); }
    if eval.has_education { eval.active_3d_kinds.push("education"); }
    if eval.has_certs { eval.active_3d_kinds.push("certs"); }
    if eval.has_copyrights { eval.active_3d_kinds.push("copyrights"); }
    if eval.has_book { eval.active_3d_kinds.push("book"); }
    if eval.has_competitions { eval.active_3d_kinds.push("competitions"); }

    eval.filter_query = filters.join(", ");

    for n in source_nodes {
        for entry in &n.entries {
            let matches = if filters.is_empty() {
                true
            } else {
                let hay = format!(
                    "{} {} {} {}",
                    entry.title,
                    entry.org,
                    entry.period,
                    entry.highlights.join(" ")
                )
                .to_lowercase();
                filters.iter().any(|f| hay.contains(f.as_str()))
            };
            if matches {
                eval.filtered_items.push((
                    n.kind.label().to_string(),
                    entry.title.to_string(),
                    format!("{} · {}", entry.org, entry.period),
                ));
            }
        }
    }

    eval
}

pub fn compute_all_wired_3d_kinds(nodes: &[PatchNode], edges: &[PatchEdge]) -> String {
    let mut kinds = Vec::new();
    for n in nodes {
        if n.kind == NodeKind::ResultViewer {
            let eval = evaluate_result_viewer(&n.id, nodes, edges);
            for k in eval.active_3d_kinds {
                if !kinds.contains(&k) {
                    kinds.push(k);
                }
            }
        }
    }
    let quoted: Vec<String> = kinds.into_iter().map(|k| format!("\"{k}\"")).collect();
    format!("[{}]", quoted.join(","))
}

pub fn compute_traced_nodes(hovered: Option<&str>, edges: &[PatchEdge]) -> HashSet<String> {
    let mut traced = HashSet::new();
    let Some(start) = hovered else {
        return traced;
    };
    traced.insert(start.to_string());

    let mut q = VecDeque::new();
    q.push_back(start.to_string());
    while let Some(curr) = q.pop_front() {
        for e in edges {
            if e.to_node == curr && traced.insert(e.from_node.clone()) {
                q.push_back(e.from_node.clone());
            }
        }
    }

    q.push_back(start.to_string());
    while let Some(curr) = q.pop_front() {
        for e in edges {
            if e.from_node == curr && traced.insert(e.to_node.clone()) {
                q.push_back(e.to_node.clone());
            }
        }
    }

    traced
}

pub fn is_edge_traced(
    edge: &PatchEdge,
    hovered: Option<&str>,
    traced_nodes: &HashSet<String>,
) -> bool {
    if hovered.is_none() {
        return true;
    }
    traced_nodes.contains(&edge.from_node) && traced_nodes.contains(&edge.to_node)
}

pub fn port_rail_height(node: &PatchNode) -> f64 {
    let max_rows = node.inputs.len().max(node.outputs.len()).max(1);
    16.0 + (max_rows as f64) * 22.0
}

pub fn effective_node_height(node: &PatchNode) -> f64 {
    if node.collapsed {
        36.0 + port_rail_height(node)
    } else {
        node.height
    }
}

pub fn port_position(node: &PatchNode, is_output: bool, port_idx: usize) -> (f64, f64) {
    let x = if is_output {
        node.x + node.width
    } else {
        node.x
    };
    let eff_h = effective_node_height(node);
    let rail_h = port_rail_height(node);
    let rail_top = node.y + eff_h - rail_h;
    let y = rail_top + 8.0 + (port_idx as f64) * 22.0 + 11.0;
    (x, y)
}

#[inline]
pub fn cubic_bezier(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    let u = 1.0 - t;
    u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3
}

pub fn dom_cv_port_world_pos(
    node: &PatchNode,
    is_output: bool,
    port_idx: usize,
    cam: CameraState,
) -> (f64, f64) {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        let sel = format!(
            "[data-cv-port='{}:{}:{}']",
            node.id,
            if is_output { 1 } else { 0 },
            port_idx
        );
        if let Ok(Some(el)) = doc.query_selector(&sel) {
            let r = el.get_bounding_client_rect();
            if r.width() > 0.0 {
                let (c_left, c_top) = doc
                    .query_selector(".graph-canvas")
                    .ok()
                    .flatten()
                    .map(|c| {
                        let cr = c.get_bounding_client_rect();
                        (cr.left(), cr.top())
                    })
                    .unwrap_or((0.0, 0.0));
                let sx = r.left() + r.width() * 0.5 - c_left;
                let sy = r.top() + r.height() * 0.5 - c_top;
                return (
                    (sx - cam.pan_x) / cam.zoom.max(0.1),
                    (sy - cam.pan_y) / cam.zoom.max(0.1),
                );
            }
        }
    }
    port_position(node, is_output, port_idx)
}

pub fn edge_control_points_live(
    from_node: &PatchNode,
    from_port: usize,
    to_node: &PatchNode,
    to_port: usize,
    cam: CameraState,
) -> (f64, f64, f64, f64, f64, f64, f64, f64) {
    let (x0, y0) = dom_cv_port_world_pos(from_node, true, from_port, cam);
    let (x3, y3) = dom_cv_port_world_pos(to_node, false, to_port, cam);
    let dx = ((x3 - x0).abs() * 0.52).max(65.0);
    (x0, y0, x0 + dx, y0, x3 - dx, y3, x3, y3)
}

pub fn hit_test_edge(
    world_x: f64,
    world_y: f64,
    nodes: &[PatchNode],
    edges: &[PatchEdge],
    camera: CameraState,
) -> Option<String> {
    let node_map: HashMap<&str, &PatchNode> = nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let threshold_sq = 10.0 * 10.0;

    for edge in edges {
        let (Some(fn_node), Some(tn_node)) = (
            node_map.get(edge.from_node.as_str()),
            node_map.get(edge.to_node.as_str()),
        ) else {
            continue;
        };
        let (x0, y0, x1, y1, x2, y2, x3, y3) =
            edge_control_points_live(fn_node, edge.from_port, tn_node, edge.to_port, camera);

        for s in 0..=24 {
            let t = s as f64 / 24.0;
            let px = cubic_bezier(x0, x1, x2, x3, t);
            let py = cubic_bezier(y0, y1, y2, y3, t);
            let d2 = (px - world_x).powi(2) + (py - world_y).powi(2);
            if d2 <= threshold_sq {
                return Some(edge.id.clone());
            }
        }
    }
    None
}

pub fn draw_graph_canvas(
    ctx: &CanvasRenderingContext2d,
    width: f64,
    height: f64,
    dpr: f64,
    camera: CameraState,
    nodes: &[PatchNode],
    edges: &[PatchEdge],
    wire_preview: Option<&WirePreview>,
    time_sec: f64,
    hovered_node: Option<&str>,
    traced_nodes: &HashSet<String>,
    reduced_motion: bool,
    is_light: bool,
) {
    let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
    // Transparent clear so Three.js WebGL canvas behind it is visible!
    ctx.clear_rect(0.0, 0.0, width, height);

    let _ = ctx.save();
    let _ = ctx.translate(camera.pan_x, camera.pan_y);
    let _ = ctx.scale(camera.zoom, camera.zoom);

    // Stage vertical drafting lines
    ctx.set_stroke_style_str(if is_light {
        "rgba(15, 23, 42, 0.14)"
    } else {
        "rgba(148, 163, 184, 0.14)"
    });
    ctx.set_line_width(1.0 / camera.zoom.max(0.5));
    let dash = js_sys::Array::new();
    dash.push(&4.0.into());
    dash.push(&6.0.into());
    let _ = ctx.set_line_dash(&dash);
    for stage in STAGES {
        let x = stage.focus_x - 20.0;
        ctx.begin_path();
        ctx.move_to(x, -300.0);
        ctx.line_to(x, 1800.0);
        ctx.stroke();
    }
    let _ = ctx.set_line_dash(&js_sys::Array::new());

    let node_map: HashMap<&str, &PatchNode> = nodes.iter().map(|n| (n.id.as_str(), n)).collect();

    // Animated ghost wire on first load when no edges are connected
    if edges.is_empty() && wire_preview.is_none() {
        if let (Some(cv), Some(rv)) = (node_map.get("CV_SOURCE"), node_map.get("RESULT_VIEWER_1")) {
            let (x0, y0, x1, y1, x2, y2, x3, y3) = edge_control_points_live(cv, 1, rv, 0, camera);
            let pulse = if reduced_motion {
                0.65
            } else {
                0.35 + 0.45 * (time_sec * 2.4).sin().abs()
            };
            ctx.set_stroke_style_str(if is_light { "#0284c7" } else { "#38bdf8" });
            ctx.set_global_alpha(pulse);
            ctx.set_line_width(2.0);
            let gd = js_sys::Array::new();
            gd.push(&7.0.into());
            gd.push(&5.0.into());
            let _ = ctx.set_line_dash(&gd);
            if !reduced_motion {
                ctx.set_line_dash_offset(-time_sec * 28.0);
            }
            ctx.begin_path();
            ctx.move_to(x0, y0);
            ctx.bezier_curve_to(x1, y1, x2, y2, x3, y3);
            ctx.stroke();
            let _ = ctx.set_line_dash(&js_sys::Array::new());
            ctx.set_line_dash_offset(0.0);

            // "Drag to connect" label at midpoint
            let mx = cubic_bezier(x0, x1, x2, x3, 0.5);
            let my = cubic_bezier(y0, y1, y2, y3, 0.5) - 12.0;
            ctx.set_global_alpha(0.92);
            ctx.set_font("600 12px 'JetBrains Mono', monospace");
            ctx.set_fill_style_str(if is_light { "#0284c7" } else { "#7dd3fc" });
            let _ = ctx.fill_text("Drag to connect →", mx - 62.0, my);
        }
    }

    // Connected Bezier wires + particle pulses
    for (idx, edge) in edges.iter().enumerate() {
        let (Some(fn_node), Some(tn_node)) = (
            node_map.get(edge.from_node.as_str()),
            node_map.get(edge.to_node.as_str()),
        ) else {
            continue;
        };
        let (x0, y0, x1, y1, x2, y2, x3, y3) =
            edge_control_points_live(fn_node, edge.from_port, tn_node, edge.to_port, camera);

        let traced = is_edge_traced(edge, hovered_node, traced_nodes);
        let color = edge.port_type.color(is_light);
        let alpha = if hovered_node.is_some() {
            if traced { 0.96 } else { 0.12 }
        } else if is_light {
            0.85
        } else {
            0.72
        };
        let lw = if hovered_node.is_some() && traced {
            2.8
        } else {
            2.0
        };

        ctx.set_stroke_style_str(color);
        ctx.set_global_alpha(alpha);
        ctx.set_line_width(lw);
        ctx.begin_path();
        ctx.move_to(x0, y0);
        ctx.bezier_curve_to(x1, y1, x2, y2, x3, y3);
        ctx.stroke();

        if !reduced_motion && (hovered_node.is_none() || traced) {
            let speed = 0.34 + ((idx % 3) as f64) * 0.06;
            for p in 0..2 {
                let phase = (time_sec * speed + (idx as f64) * 0.21 + (p as f64) * 0.5) % 1.0;
                let px = cubic_bezier(x0, x1, x2, x3, phase);
                let py = cubic_bezier(y0, y1, y2, y3, phase);

                ctx.set_global_alpha(0.95);
                ctx.set_fill_style_str(if is_light { "#0f172a" } else { "#ffffff" });
                ctx.begin_path();
                let _ = ctx.arc(px, py, 2.3, 0.0, std::f64::consts::TAU);
                ctx.fill();

                ctx.set_global_alpha(0.32);
                ctx.set_fill_style_str(color);
                ctx.begin_path();
                let _ = ctx.arc(px, py, 5.2, 0.0, std::f64::consts::TAU);
                ctx.fill();
            }
        }
    }

    // Live wire drag preview
    if let Some(prev) = wire_preview {
        let dx = ((prev.end_x - prev.start_x).abs() * 0.52).max(65.0);
        ctx.set_stroke_style_str(prev.color);
        ctx.set_global_alpha(0.94);
        ctx.set_line_width(2.4);
        let dash_prev = js_sys::Array::new();
        dash_prev.push(&6.0.into());
        dash_prev.push(&4.0.into());
        let _ = ctx.set_line_dash(&dash_prev);
        ctx.begin_path();
        ctx.move_to(prev.start_x, prev.start_y);
        ctx.bezier_curve_to(
            prev.start_x + dx,
            prev.start_y,
            prev.end_x - dx,
            prev.end_y,
            prev.end_x,
            prev.end_y,
        );
        ctx.stroke();
        let _ = ctx.set_line_dash(&js_sys::Array::new());
    }

    ctx.set_global_alpha(1.0);
    let _ = ctx.restore();
}
