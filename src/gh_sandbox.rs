use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GhTab {
    Params,
    Geometry,
    Transform,
    Attractor,
}

impl GhTab {
    pub fn label(self) -> &'static str {
        match self {
            Self::Params => "Params",
            Self::Geometry => "Geometry",
            Self::Transform => "Transform",
            Self::Attractor => "Attractor",
        }
    }

    pub const ALL: &'static [GhTab] = &[
        Self::Params,
        Self::Geometry,
        Self::Transform,
        Self::Attractor,
    ];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GhKind {
    // Params
    NumberSlider,
    Panel,
    Series,
    // Geometry
    Point,
    PointGrid,
    Line,
    Circle,
    Rectangle,
    Box,
    Extrude,
    Loft,
    // Transform
    Move,
    Rotate,
    Scale,
    Array,
    // Attractor & Solvers
    PointAttractor,
    Waffle,
    Voronoi,
    BrickJaali,
    BouncySolver,
    AnemoneLoop,
}

impl GhKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::NumberSlider => "Number Slider",
            Self::Panel => "Panel",
            Self::Series => "Series",
            Self::Point => "Point",
            Self::PointGrid => "Point Grid",
            Self::Line => "Line",
            Self::Circle => "Circle",
            Self::Rectangle => "Rectangle",
            Self::Box => "Box",
            Self::Extrude => "Extrude",
            Self::Loft => "Loft",
            Self::Move => "Move",
            Self::Rotate => "Rotate",
            Self::Scale => "Scale",
            Self::Array => "Array",
            Self::PointAttractor => "Point Attractor",
            Self::Waffle => "Waffle",
            Self::Voronoi => "Voronoi 2D/3D",
            Self::BrickJaali => "Brick Jaali",
            Self::BouncySolver => "Bouncy Solver",
            Self::AnemoneLoop => "Anemone Loop",
        }
    }

    pub fn tab(self) -> GhTab {
        match self {
            Self::NumberSlider | Self::Panel | Self::Series => GhTab::Params,
            Self::Point
            | Self::PointGrid
            | Self::Line
            | Self::Circle
            | Self::Rectangle
            | Self::Box
            | Self::Extrude
            | Self::Loft => GhTab::Geometry,
            Self::Move | Self::Rotate | Self::Scale | Self::Array => GhTab::Transform,
            Self::PointAttractor | Self::Waffle | Self::Voronoi | Self::BrickJaali | Self::BouncySolver | Self::AnemoneLoop => GhTab::Attractor,
        }
    }

    pub fn by_tab(tab: GhTab) -> &'static [GhKind] {
        match tab {
            GhTab::Params => &[Self::NumberSlider, Self::Panel, Self::Series],
            GhTab::Geometry => &[
                Self::Point,
                Self::PointGrid,
                Self::Line,
                Self::Circle,
                Self::Rectangle,
                Self::Box,
                Self::Extrude,
                Self::Loft,
            ],
            GhTab::Transform => &[Self::Move, Self::Rotate, Self::Scale, Self::Array],
            GhTab::Attractor => &[
                Self::PointAttractor,
                Self::Waffle,
                Self::Voronoi,
                Self::BrickJaali,
                Self::BouncySolver,
                Self::AnemoneLoop,
            ],
        }
    }

    pub fn inputs(self) -> &'static [&'static str] {
        match self {
            Self::NumberSlider => &["In"],
            Self::Panel => &["Data"],
            Self::Series => &["Start", "Step", "Count"],
            Self::Point => &["X", "Y", "Z"],
            Self::PointGrid => &["Size", "Count"],
            Self::Line => &["Start", "End"],
            Self::Circle => &["Plane", "Radius"],
            Self::Rectangle => &["Plane", "X", "Y"],
            Self::Box => &["Point", "X", "Y", "Z"],
            Self::Extrude => &["Curve", "Height"],
            Self::Loft => &["Curves"],
            Self::Move => &["Geo", "Motion"],
            Self::Rotate => &["Geo", "Angle"],
            Self::Scale => &["Geo", "Factor"],
            Self::Array => &["Geo", "Count", "Step"],
            Self::PointAttractor => &["Grid", "Attractor", "Strength"],
            Self::Waffle => &["Geo", "Count"],
            Self::Voronoi => &["Seeds", "Pad", "Height"],
            Self::BrickJaali => &["Courses", "Twist", "Gap"],
            Self::BouncySolver => &["Stiff", "Gravity", "Damp"],
            Self::AnemoneLoop => &["Iter", "Scale", "Twist"],
        }
    }

    pub fn outputs(self) -> &'static [&'static str] {
        match self {
            Self::NumberSlider => &["Num"],
            Self::Panel => &["Out"],
            Self::Series => &["Series"],
            Self::Point => &["Pt"],
            Self::PointGrid => &["Points"],
            Self::Line => &["Line"],
            Self::Circle => &["Circle"],
            Self::Rectangle => &["Rect"],
            Self::Box => &["Box"],
            Self::Extrude => &["Brep"],
            Self::Loft => &["Loft"],
            Self::Move => &["Geo"],
            Self::Rotate => &["Geo"],
            Self::Scale => &["Geo"],
            Self::Array => &["Geo"],
            Self::PointAttractor => &["Weights", "Sizes"],
            Self::Waffle => &["Ribs"],
            Self::Voronoi => &["Cells"],
            Self::BrickJaali => &["Wall"],
            Self::BouncySolver => &["Mesh"],
            Self::AnemoneLoop => &["Tree"],
        }
    }

    /// Simple inline SVG icon path (16x16 viewBox) for the top ribbon.
    pub fn icon_path(self) -> &'static str {
        match self {
            Self::NumberSlider => "M2 8h12M6 5v6",
            Self::Panel => "M3 3h10v10H3zM5 6h6M5 9h4",
            Self::Series => "M2 12h2v-2h3v-3h3V4h4",
            Self::Point => "M8 8m-2 0a2 2 0 1 0 4 0a2 2 0 1 0 -4 0",
            Self::PointGrid => "M4 4h1M8 4h1M12 4h1M4 8h1M8 8h1M12 8h1M4 12h1M8 12h1M12 12h1",
            Self::Line => "M3 13L13 3",
            Self::Circle => "M8 8m-5 0a5 5 0 1 0 10 0a5 5 0 1 0 -10 0",
            Self::Rectangle => "M3 4h10v8H3z",
            Self::Box => "M8 2l5 3v6l-5 3l-5-3V5zM8 8v6M8 8l5-3M8 8L3 5",
            Self::Extrude => "M4 11h8v3H4zM4 11V4l8-2v7",
            Self::Loft => "M3 12c3-3 7-3 10 0M3 4c3 3 7 3 10 0M3 4v8M13 4v8",
            Self::Move => "M3 8h10M10 5l3 3-3 3",
            Self::Rotate => "M12 8a4 4 0 1 1-1.2-2.8M12 3v3H9",
            Self::Scale => "M3 13V7h6v6zM7 9l6-6M10 3h3v3",
            Self::Array => "M2 4h3v8H2zM6.5 4h3v8h-3zM11 4h3v8h-3z",
            Self::PointAttractor => "M8 8m-1.5 0a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0 -3 0M8 2v2M8 12v2M2 8h2M12 8h2",
            Self::Waffle => "M2 5h12M2 11h12M5 2v12M11 2v12",
            Self::Voronoi => "M3 3l5 2 5-2v10l-5-2-5 2zM8 5v6M3 8l5 2 5-2",
            Self::BrickJaali => "M2 4h5v3H2zM9 4h5v3H9zM5 9h6v3H5z",
            Self::BouncySolver => "M2 10c3-6 9-6 12 0M5 4v3M11 4v3",
            Self::AnemoneLoop => "M8 13V7M8 7L4 3M8 7l4-4M4 3h2M12 3h-2",
        }
    }
}

#[derive(Clone, Debug)]
pub struct GhNode {
    pub id: String,
    pub kind: GhKind,
    pub x: f64,
    pub y: f64,
    pub value: f64,
    pub preview: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GhStatus {
    Ok,
    Warn(&'static str),
    Err(&'static str),
}

pub struct GhTemplate {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
}

pub const GH_TEMPLATES: &[GhTemplate] = &[
    GhTemplate { id: "attractor_2d", name: "2D Point Attractor", icon: "◎" },
    GhTemplate { id: "voronoi", name: "Voronoi 2D/3D", icon: "⬡" },
    GhTemplate { id: "brick_jaali", name: "Brick Jaali", icon: "▦" },
    GhTemplate { id: "waffle_pavilion", name: "Waffle Pavilion", icon: "⊞" },
    GhTemplate { id: "loft_curves", name: "Curves → Loft", icon: "∿" },
    GhTemplate { id: "bouncy_solver", name: "Bouncy Solver", icon: "⌁" },
    GhTemplate { id: "anemone_loop", name: "Anemone Loop", icon: "⑂" },
    GhTemplate { id: "series_array", name: "Series → Array", icon: "▥" },
    GhTemplate { id: "curve_extrude", name: "Curve → Extrude", icon: "▮" },
    GhTemplate { id: "circle_attractor", name: "Grid → Circle", icon: "◯" },
];

pub fn template_graph(id: &str) -> (Vec<GhNode>, Vec<GhEdge>) {
    match id {
        "series_array" => (
            vec![
                GhNode { id: "t_s".into(), kind: GhKind::NumberSlider, x: 70.0, y: 150.0, value: 6.0, preview: true },
                GhNode { id: "t_ser".into(), kind: GhKind::Series, x: 350.0, y: 150.0, value: 6.0, preview: true },
                GhNode { id: "t_box".into(), kind: GhKind::Box, x: 350.0, y: 310.0, value: 0.7, preview: true },
                GhNode { id: "t_arr".into(), kind: GhKind::Array, x: 640.0, y: 220.0, value: 6.0, preview: true },
            ],
            vec![
                GhEdge { id: "te1".into(), from_id: "t_s".into(), from_port: 0, to_id: "t_ser".into(), to_port: 2 },
                GhEdge { id: "te2".into(), from_id: "t_box".into(), from_port: 0, to_id: "t_arr".into(), to_port: 0 },
                GhEdge { id: "te3".into(), from_id: "t_ser".into(), from_port: 0, to_id: "t_arr".into(), to_port: 1 },
            ],
        ),
        "voronoi" => archive_graph("VORONOI.gh"),
        "brick_jaali" => archive_graph("brick jali.gh"),
        "bouncy_solver" => archive_graph("Bouncy Solver.gh"),
        "anemone_loop" => archive_graph("Anemone.gh"),
        "loft_curves" => (
            vec![
                GhNode { id: "t_s1".into(), kind: GhKind::NumberSlider, x: 40.0, y: 90.0, value: 2.2, preview: true },
                GhNode { id: "t_s2".into(), kind: GhKind::NumberSlider, x: 40.0, y: 240.0, value: 1.0, preview: true },
                GhNode { id: "t_c1".into(), kind: GhKind::Circle, x: 310.0, y: 90.0, value: 2.2, preview: true },
                GhNode { id: "t_c2".into(), kind: GhKind::Circle, x: 310.0, y: 240.0, value: 1.0, preview: true },
                GhNode { id: "t_loft".into(), kind: GhKind::Loft, x: 610.0, y: 165.0, value: 3.4, preview: true },
            ],
            vec![
                GhEdge { id: "te0".into(), from_id: "t_s1".into(), from_port: 0, to_id: "t_c1".into(), to_port: 1 },
                GhEdge { id: "te0b".into(), from_id: "t_s2".into(), from_port: 0, to_id: "t_c2".into(), to_port: 1 },
                GhEdge { id: "te1".into(), from_id: "t_c1".into(), from_port: 0, to_id: "t_loft".into(), to_port: 0 },
                GhEdge { id: "te2".into(), from_id: "t_c2".into(), from_port: 0, to_id: "t_loft".into(), to_port: 0 },
            ],
        ),
        "curve_extrude" => (
            vec![
                GhNode { id: "t_c".into(), kind: GhKind::Circle, x: 100.0, y: 160.0, value: 1.8, preview: true },
                GhNode { id: "t_h".into(), kind: GhKind::NumberSlider, x: 100.0, y: 310.0, value: 3.2, preview: true },
                GhNode { id: "t_ext".into(), kind: GhKind::Extrude, x: 420.0, y: 220.0, value: 3.2, preview: true },
            ],
            vec![
                GhEdge { id: "te1".into(), from_id: "t_c".into(), from_port: 0, to_id: "t_ext".into(), to_port: 0 },
                GhEdge { id: "te2".into(), from_id: "t_h".into(), from_port: 0, to_id: "t_ext".into(), to_port: 1 },
            ],
        ),
        "waffle_pavilion" => (
            vec![
                GhNode { id: "t_ws".into(), kind: GhKind::NumberSlider, x: 100.0, y: 200.0, value: 8.0, preview: true },
                GhNode { id: "t_wf".into(), kind: GhKind::Waffle, x: 420.0, y: 200.0, value: 8.0, preview: true },
            ],
            vec![GhEdge { id: "te1".into(), from_id: "t_ws".into(), from_port: 0, to_id: "t_wf".into(), to_port: 1 }],
        ),
        "circle_attractor" => (
            vec![
                GhNode { id: "t_g".into(), kind: GhKind::PointGrid, x: 100.0, y: 140.0, value: 5.0, preview: true },
                GhNode { id: "t_p".into(), kind: GhKind::Point, x: 100.0, y: 300.0, value: 0.6, preview: true },
                GhNode { id: "t_a".into(), kind: GhKind::PointAttractor, x: 390.0, y: 200.0, value: 2.0, preview: true },
                GhNode { id: "t_ci".into(), kind: GhKind::Circle, x: 680.0, y: 200.0, value: 0.4, preview: true },
            ],
            vec![
                GhEdge { id: "te1".into(), from_id: "t_g".into(), from_port: 0, to_id: "t_a".into(), to_port: 0 },
                GhEdge { id: "te2".into(), from_id: "t_p".into(), from_port: 0, to_id: "t_a".into(), to_port: 1 },
                GhEdge { id: "te3".into(), from_id: "t_a".into(), from_port: 1, to_id: "t_ci".into(), to_port: 1 },
            ],
        ),
        _ => (initial_gh_nodes(), initial_gh_edges()),
    }
}

/// Maps any ingested `.gh` archive definition to a live, interactive in-browser node graph (no download).
pub fn archive_graph(name: &str) -> (Vec<GhNode>, Vec<GhEdge>) {
    match name {
        "VORONOI.gh" => (
            vec![
                GhNode { id: "v_seeds".into(), kind: GhKind::NumberSlider, x: 80.0, y: 110.0, value: 14.0, preview: true },
                GhNode { id: "v_pad".into(), kind: GhKind::NumberSlider, x: 80.0, y: 230.0, value: 0.14, preview: true },
                GhNode { id: "v_h".into(), kind: GhKind::NumberSlider, x: 80.0, y: 350.0, value: 0.85, preview: true },
                GhNode { id: "v_sol".into(), kind: GhKind::Voronoi, x: 410.0, y: 210.0, value: 14.0, preview: true },
            ],
            vec![
                GhEdge { id: "ve1".into(), from_id: "v_seeds".into(), from_port: 0, to_id: "v_sol".into(), to_port: 0 },
                GhEdge { id: "ve2".into(), from_id: "v_pad".into(), from_port: 0, to_id: "v_sol".into(), to_port: 1 },
                GhEdge { id: "ve3".into(), from_id: "v_h".into(), from_port: 0, to_id: "v_sol".into(), to_port: 2 },
            ],
        ),
        "brick jali.gh" => (
            vec![
                GhNode { id: "j_crs".into(), kind: GhKind::NumberSlider, x: 80.0, y: 110.0, value: 8.0, preview: true },
                GhNode { id: "j_amp".into(), kind: GhKind::NumberSlider, x: 80.0, y: 230.0, value: 0.65, preview: true },
                GhNode { id: "j_gap".into(), kind: GhKind::NumberSlider, x: 80.0, y: 350.0, value: 0.18, preview: true },
                GhNode { id: "j_sol".into(), kind: GhKind::BrickJaali, x: 410.0, y: 210.0, value: 8.0, preview: true },
            ],
            vec![
                GhEdge { id: "je1".into(), from_id: "j_crs".into(), from_port: 0, to_id: "j_sol".into(), to_port: 0 },
                GhEdge { id: "je2".into(), from_id: "j_amp".into(), from_port: 0, to_id: "j_sol".into(), to_port: 1 },
                GhEdge { id: "je3".into(), from_id: "j_gap".into(), from_port: 0, to_id: "j_sol".into(), to_port: 2 },
            ],
        ),
        "Bouncy Solver.gh" => (
            vec![
                GhNode { id: "b_stf".into(), kind: GhKind::NumberSlider, x: 80.0, y: 110.0, value: 0.45, preview: true },
                GhNode { id: "b_grv".into(), kind: GhKind::NumberSlider, x: 80.0, y: 230.0, value: 0.35, preview: true },
                GhNode { id: "b_dmp".into(), kind: GhKind::NumberSlider, x: 80.0, y: 350.0, value: 0.92, preview: true },
                GhNode { id: "b_sol".into(), kind: GhKind::BouncySolver, x: 410.0, y: 210.0, value: 1.0, preview: true },
            ],
            vec![
                GhEdge { id: "be1".into(), from_id: "b_stf".into(), from_port: 0, to_id: "b_sol".into(), to_port: 0 },
                GhEdge { id: "be2".into(), from_id: "b_grv".into(), from_port: 0, to_id: "b_sol".into(), to_port: 1 },
                GhEdge { id: "be3".into(), from_id: "b_dmp".into(), from_port: 0, to_id: "b_sol".into(), to_port: 2 },
            ],
        ),
        "Anemone.gh" | "Tree.gh" => (
            vec![
                GhNode { id: "a_itr".into(), kind: GhKind::NumberSlider, x: 80.0, y: 110.0, value: 6.0, preview: true },
                GhNode { id: "a_scl".into(), kind: GhKind::NumberSlider, x: 80.0, y: 230.0, value: 0.76, preview: true },
                GhNode { id: "a_tws".into(), kind: GhKind::NumberSlider, x: 80.0, y: 350.0, value: 0.55, preview: true },
                GhNode { id: "a_sol".into(), kind: GhKind::AnemoneLoop, x: 410.0, y: 210.0, value: 6.0, preview: true },
            ],
            vec![
                GhEdge { id: "ae1".into(), from_id: "a_itr".into(), from_port: 0, to_id: "a_sol".into(), to_port: 0 },
                GhEdge { id: "ae2".into(), from_id: "a_scl".into(), from_port: 0, to_id: "a_sol".into(), to_port: 1 },
                GhEdge { id: "ae3".into(), from_id: "a_tws".into(), from_port: 0, to_id: "a_sol".into(), to_port: 2 },
            ],
        ),
        "waffel.gh" | "Extract section lines.gh" => template_graph("waffle_pavilion"),
        "Loft.gh" | "Dragon Fly.gh" => template_graph("loft_curves"),
        "orient the array point attractor.gh" | "spred.gh" => template_graph("series_array"),
        "Panel.gh" | "Panel JJ.gh" | "1010.gh" | "normal solver.gh" => template_graph("circle_attractor"),
        _ => template_graph("attractor_2d"),
    }
}

pub fn node_status(n: &GhNode, edges: &[GhEdge]) -> GhStatus {
    let has_in = edges.iter().any(|e| e.to_id == n.id);
    match n.kind {
        GhKind::NumberSlider | GhKind::Point | GhKind::PointGrid | GhKind::Circle | GhKind::Rectangle | GhKind::Box | GhKind::Waffle => {
            if n.value <= 0.0 && n.kind != GhKind::Point {
                GhStatus::Err("Value must be > 0")
            } else {
                GhStatus::Ok
            }
        }
        GhKind::Loft => {
            let curve_cnt = edges.iter().filter(|e| e.to_id == n.id).count();
            if curve_cnt == 0 {
                GhStatus::Warn("Needs 2+ curves")
            } else if curve_cnt == 1 {
                GhStatus::Warn("Add 1 more curve")
            } else {
                GhStatus::Ok
            }
        }
        _ => {
            if !has_in {
                GhStatus::Warn("Missing input wire")
            } else {
                GhStatus::Ok
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GhEdge {
    pub id: String,
    pub from_id: String,
    pub from_port: usize,
    pub to_id: String,
    pub to_port: usize,
}

/// Preloaded Point Attractor example:
/// Sliders -> Point Grid + Point -> Point Attractor -> Box (+ Panel readout)
pub fn initial_gh_nodes() -> Vec<GhNode> {
    vec![
        GhNode { id: "gh_slider_grid".into(), kind: GhKind::NumberSlider, x: 70.0, y: 120.0, value: 5.0, preview: true },
        GhNode { id: "gh_slider_str".into(), kind: GhKind::NumberSlider, x: 70.0, y: 240.0, value: 2.4, preview: true },
        GhNode { id: "gh_pt".into(), kind: GhKind::Point, x: 70.0, y: 360.0, value: 0.8, preview: true },
        GhNode { id: "gh_grid".into(), kind: GhKind::PointGrid, x: 350.0, y: 130.0, value: 5.0, preview: true },
        GhNode { id: "gh_attr".into(), kind: GhKind::PointAttractor, x: 640.0, y: 210.0, value: 1.0, preview: true },
        GhNode { id: "gh_box".into(), kind: GhKind::Box, x: 930.0, y: 210.0, value: 1.0, preview: true },
        GhNode { id: "gh_panel".into(), kind: GhKind::Panel, x: 1210.0, y: 225.0, value: 0.0, preview: true },
    ]
}

pub fn initial_gh_edges() -> Vec<GhEdge> {
    vec![
        GhEdge { id: "ge1".into(), from_id: "gh_slider_grid".into(), from_port: 0, to_id: "gh_grid".into(), to_port: 1 },
        GhEdge { id: "ge2".into(), from_id: "gh_grid".into(), from_port: 0, to_id: "gh_attr".into(), to_port: 0 },
        GhEdge { id: "ge3".into(), from_id: "gh_pt".into(), from_port: 0, to_id: "gh_attr".into(), to_port: 1 },
        GhEdge { id: "ge4".into(), from_id: "gh_slider_str".into(), from_port: 0, to_id: "gh_attr".into(), to_port: 2 },
        GhEdge { id: "ge5".into(), from_id: "gh_attr".into(), from_port: 0, to_id: "gh_box".into(), to_port: 0 },
        GhEdge { id: "ge6".into(), from_id: "gh_attr".into(), from_port: 1, to_id: "gh_box".into(), to_port: 3 },
        GhEdge { id: "ge7".into(), from_id: "gh_box".into(), from_port: 0, to_id: "gh_panel".into(), to_port: 0 },
    ]
}

/// Orders GH nodes left-to-right by topological depth.
pub fn auto_arrange_gh_nodes(nodes: &mut [GhNode], edges: &[GhEdge]) {
    let mut depth: HashMap<String, usize> = nodes.iter().map(|n| (n.id.clone(), 0)).collect();
    for _ in 0..nodes.len() {
        for e in edges {
            let d_from = *depth.get(&e.from_id).unwrap_or(&0);
            let d_to = depth.entry(e.to_id.clone()).or_insert(0);
            if d_from + 1 > *d_to {
                *d_to = d_from + 1;
            }
        }
    }
    let mut col_counts: HashMap<usize, usize> = HashMap::new();
    for n in nodes.iter_mut() {
        let col = *depth.get(&n.id).unwrap_or(&0);
        let row = *col_counts.entry(col).or_insert(0);
        *col_counts.get_mut(&col).unwrap() += 1;
        n.x = 70.0 + (col as f64) * 285.0;
        n.y = 120.0 + (row as f64) * 145.0;
    }
}

fn upstream_value(target: &str, to_port: Option<usize>, kind: GhKind, nodes: &[GhNode], edges: &[GhEdge]) -> Option<f64> {
    for e in edges {
        if e.to_id == target && (to_port.is_none() || Some(e.to_port) == to_port) {
            if let Some(n) = nodes.iter().find(|n| n.id == e.from_id && n.kind == kind) {
                return Some(n.value);
            }
        }
    }
    None
}

fn has_upstream(target: &str, kind: GhKind, nodes: &[GhNode], edges: &[GhEdge]) -> Option<f64> {
    let mut visited = HashSet::new();
    let mut stack = vec![target.to_string()];
    while let Some(cur) = stack.pop() {
        if !visited.insert(cur.clone()) {
            continue;
        }
        if let Some(n) = nodes.iter().find(|n| n.id == cur) {
            if n.kind == kind && n.id != target {
                return Some(n.value);
            }
        }
        for e in edges {
            if e.to_id == cur {
                stack.push(e.from_id.clone());
            }
        }
    }
    None
}

pub fn evaluate_gh_sandbox(nodes: &[GhNode], edges: &[GhEdge]) -> (String, String) {
    evaluate_gh_sandbox_at(nodes, edges, None)
}

pub fn evaluate_gh_sandbox_at(
    nodes: &[GhNode],
    edges: &[GhEdge],
    attr_xyz: Option<(f64, f64, f64)>,
) -> (String, String) {
    let mut points: Vec<[f64; 3]> = Vec::new();
    let mut lines: Vec<[f64; 6]> = Vec::new();
    let mut circles: Vec<String> = Vec::new();
    let mut lofts: Vec<String> = Vec::new();
    let mut boxes: Vec<String> = Vec::new();
    let mut waffle_count: usize = 0;
    let mut voronoi_cfg: Option<(usize, f64, f64)> = None;
    let mut jaali_cfg: Option<(usize, f64, f64)> = None;
    let mut bouncy_cfg: Option<(f64, f64, f64)> = None;
    let mut anemone_cfg: Option<(usize, f64, f64)> = None;

    // 1. PointGrid & Point nodes
    let pt_fallback = nodes
        .iter()
        .find(|n| n.kind == GhKind::Point)
        .map(|n| n.value)
        .unwrap_or(0.8);
    let (ax, ay, az) = attr_xyz.unwrap_or((pt_fallback, 0.18, pt_fallback * 0.5));
    let mut attr_strength = 2.0_f64;
    if let Some(a_node) = nodes.iter().find(|n| n.kind == GhKind::PointAttractor) {
        attr_strength = upstream_value(&a_node.id, Some(2), GhKind::NumberSlider, nodes, edges)
            .or_else(|| has_upstream(&a_node.id, GhKind::NumberSlider, nodes, edges))
            .unwrap_or(2.0);
    }
    let has_attr_node = nodes.iter().any(|n| n.kind == GhKind::PointAttractor || n.kind == GhKind::Point);
    let mut grid_pts: Vec<[f64; 3]> = Vec::new();
    for n in nodes {
        if !n.preview {
            continue;
        }
        if n.kind == GhKind::PointGrid {
            let side = upstream_value(&n.id, Some(1), GhKind::NumberSlider, nodes, edges)
                .or_else(|| has_upstream(&n.id, GhKind::NumberSlider, nodes, edges))
                .unwrap_or(n.value)
                .round()
                .clamp(2.0, 9.0) as i32;
            let half = (side - 1) as f64 * 0.5;
            for ix in 0..side {
                for iz in 0..side {
                    let pt = [(ix as f64 - half) * 0.9, 0.08, (iz as f64 - half) * 0.9];
                    grid_pts.push(pt);
                    points.push(pt);
                }
            }
        } else if n.kind == GhKind::Point {
            points.push([ax, ay.max(0.18), az]);
        } else if n.kind == GhKind::Line {
            let len = n.value.clamp(0.5, 5.0);
            lines.push([-len, 0.2, 0.0, len, 0.2 + len * 0.4, 0.0]);
        } else if n.kind == GhKind::Rectangle {
            let s = n.value.clamp(0.5, 4.0);
            lines.push([-s, 0.1, -s, s, 0.1, -s]);
            lines.push([s, 0.1, -s, s, 0.1, s]);
            lines.push([s, 0.1, s, -s, 0.1, s]);
            lines.push([-s, 0.1, s, -s, 0.1, -s]);
        } else if n.kind == GhKind::Circle {
            let has_attr = has_upstream(&n.id, GhKind::PointAttractor, nodes, edges).is_some();
            if has_attr && !grid_pts.is_empty() {
                let strength = nodes
                    .iter()
                    .find(|a| a.kind == GhKind::PointAttractor)
                    .and_then(|a| {
                        upstream_value(&a.id, Some(2), GhKind::NumberSlider, nodes, edges)
                            .or_else(|| has_upstream(&a.id, GhKind::NumberSlider, nodes, edges))
                    })
                    .unwrap_or(2.0);
                attr_strength = strength;
                for p in &grid_pts {
                    let d = ((p[0] - ax).powi(2) + (p[2] - az).powi(2)).sqrt();
                    let r = (0.12 + (0.18 * strength) / (1.0 + d * 0.75)).clamp(0.12, 0.48);
                    circles.push(format!("{{\"x\":{:.4},\"y\":0.12,\"z\":{:.4},\"r\":{:.4},\"attr\":true}}", p[0], p[2], r));
                }
            } else {
                let r = upstream_value(&n.id, Some(1), GhKind::NumberSlider, nodes, edges)
                    .or_else(|| has_upstream(&n.id, GhKind::NumberSlider, nodes, edges))
                    .unwrap_or(n.value)
                    .clamp(0.3, 3.5);
                circles.push(format!("{{\"x\":0,\"y\":0.15,\"z\":0,\"r\":{r:.3}}}"));
            }
        } else if n.kind == GhKind::Loft {
            let radii: Vec<f64> = edges
                .iter()
                .filter(|e| e.to_id == n.id)
                .filter_map(|e| nodes.iter().find(|src| src.id == e.from_id))
                .map(|src| {
                    upstream_value(&src.id, Some(1), GhKind::NumberSlider, nodes, edges)
                        .or_else(|| has_upstream(&src.id, GhKind::NumberSlider, nodes, edges))
                        .unwrap_or(src.value)
                        .clamp(0.35, 3.5)
                })
                .collect();
            if radii.len() >= 2 {
                let h = n.value.clamp(1.2, 5.5);
                let r_list: Vec<String> = radii.iter().map(|r| format!("{r:.3}")).collect();
                lofts.push(format!(
                    "{{\"x\":0,\"z\":0,\"r1\":{:.3},\"r2\":{:.3},\"h\":{h:.3},\"radii\":[{}]}}",
                    radii[0], radii[radii.len() - 1], r_list.join(",")
                ));
            }
        } else if n.kind == GhKind::Extrude {
            let h = upstream_value(&n.id, Some(1), GhKind::NumberSlider, nodes, edges)
                .or_else(|| has_upstream(&n.id, GhKind::NumberSlider, nodes, edges))
                .unwrap_or(n.value)
                .clamp(0.4, 4.5);
            let r = has_upstream(&n.id, GhKind::Circle, nodes, edges).unwrap_or(1.4).clamp(0.4, 3.2);
            lofts.push(format!("{{\"x\":0,\"z\":0,\"r1\":{r:.3},\"r2\":{r:.3},\"h\":{h:.3}}}"));
        }
    }

    // 2. Box, Array & Waffle nodes
    for n in nodes {
        if !n.preview {
            continue;
        }
        if n.kind == GhKind::Box || n.kind == GhKind::Array {
            let has_attr = has_upstream(&n.id, GhKind::PointAttractor, nodes, edges).is_some();
            let strength = nodes
                .iter()
                .find(|a| a.kind == GhKind::PointAttractor)
                .and_then(|a| {
                    upstream_value(&a.id, Some(2), GhKind::NumberSlider, nodes, edges)
                        .or_else(|| has_upstream(&a.id, GhKind::NumberSlider, nodes, edges))
                })
                .unwrap_or(2.4);
            let _has_arr = if n.kind == GhKind::Array { Some(n.value) } else { has_upstream(&n.id, GhKind::Array, nodes, edges) };
            let has_ser = has_upstream(&n.id, GhKind::Series, nodes, edges)
                .or_else(|| has_upstream(&n.id, GhKind::NumberSlider, nodes, edges));

            if has_attr && !grid_pts.is_empty() && n.kind == GhKind::Box {
                attr_strength = strength;
                for p in &grid_pts {
                    let d = ((p[0] - ax).powi(2) + (p[2] - az).powi(2)).sqrt();
                    let sy = (0.3 + (strength * 1.35) / (1.0 + d * 0.85)).clamp(0.25, 3.8);
                    boxes.push(format!(
                        "{{\"x\":{:.4},\"y\":0,\"z\":{:.4},\"sx\":0.52,\"sy\":{:.4},\"sz\":0.52,\"attr\":true}}",
                        p[0], p[2], sy
                    ));
                }
            } else if n.kind == GhKind::Array {
                let c = has_ser.unwrap_or(n.value).round().clamp(2.0, 12.0) as i32;
                let mv = has_upstream(&n.id, GhKind::Move, nodes, edges).unwrap_or(0.0);
                for i in 0..c {
                    let x = (i as f64 - (c - 1) as f64 * 0.5) * 0.85 + mv;
                    let sy = 0.4 + (i as f64) * 0.22;
                    boxes.push(format!(
                        "{{\"x\":{:.3},\"y\":0,\"z\":0,\"sx\":0.55,\"sy\":{:.3},\"sz\":0.55}}",
                        x, sy
                    ));
                }
            } else if n.kind == GhKind::Box && !nodes.iter().any(|x| x.kind == GhKind::Array) {
                let s = n.value.clamp(0.4, 2.5);
                boxes.push(format!(
                    "{{\"x\":0,\"y\":0,\"z\":0,\"sx\":{s:.3},\"sy\":{s:.3},\"sz\":{s:.3}}}"
                ));
            }
        } else if n.kind == GhKind::Waffle {
            waffle_count = has_upstream(&n.id, GhKind::NumberSlider, nodes, edges)
                .unwrap_or(n.value)
                .round()
                .clamp(3.0, 14.0) as usize;
        } else if n.kind == GhKind::Voronoi {
            let seeds = upstream_value(&n.id, Some(0), GhKind::NumberSlider, nodes, edges).unwrap_or(n.value).round().clamp(4.0, 28.0) as usize;
            let pad = upstream_value(&n.id, Some(1), GhKind::NumberSlider, nodes, edges).unwrap_or(0.14).clamp(0.02, 0.45);
            let h = upstream_value(&n.id, Some(2), GhKind::NumberSlider, nodes, edges).unwrap_or(0.85).clamp(0.15, 2.8);
            voronoi_cfg = Some((seeds, pad, h));
        } else if n.kind == GhKind::BrickJaali {
            let courses = upstream_value(&n.id, Some(0), GhKind::NumberSlider, nodes, edges).unwrap_or(n.value).round().clamp(3.0, 14.0) as usize;
            let amp = upstream_value(&n.id, Some(1), GhKind::NumberSlider, nodes, edges).unwrap_or(0.65).clamp(0.0, 1.4);
            let gap = upstream_value(&n.id, Some(2), GhKind::NumberSlider, nodes, edges).unwrap_or(0.18).clamp(0.02, 0.5);
            jaali_cfg = Some((courses, amp, gap));
        } else if n.kind == GhKind::BouncySolver {
            let stiff = upstream_value(&n.id, Some(0), GhKind::NumberSlider, nodes, edges).unwrap_or(0.45).clamp(0.05, 1.2);
            let grav = upstream_value(&n.id, Some(1), GhKind::NumberSlider, nodes, edges).unwrap_or(0.35).clamp(0.0, 1.2);
            let damp = upstream_value(&n.id, Some(2), GhKind::NumberSlider, nodes, edges).unwrap_or(0.92).clamp(0.75, 0.99);
            bouncy_cfg = Some((stiff, grav, damp));
        } else if n.kind == GhKind::AnemoneLoop {
            let iters = upstream_value(&n.id, Some(0), GhKind::NumberSlider, nodes, edges).unwrap_or(n.value).round().clamp(2.0, 8.0) as usize;
            let scl = upstream_value(&n.id, Some(1), GhKind::NumberSlider, nodes, edges).unwrap_or(0.76).clamp(0.45, 0.92);
            let tws = upstream_value(&n.id, Some(2), GhKind::NumberSlider, nodes, edges).unwrap_or(0.55).clamp(0.0, 1.6);
            anemone_cfg = Some((iters, scl, tws));
        }
    }

    let pts_json: Vec<String> = points
        .iter()
        .map(|p| format!("[{:.3},{:.3},{:.3}]", p[0], p[1], p[2]))
        .collect();
    let lines_json: Vec<String> = lines
        .iter()
        .map(|l| format!("[{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}]", l[0], l[1], l[2], l[3], l[4], l[5]))
        .collect();
    let vor_json = voronoi_cfg
        .map(|(s, p, h)| format!("{{\"seeds\":{s},\"pad\":{p:.3},\"height\":{h:.3}}}"))
        .unwrap_or_else(|| "null".to_string());
    let jaali_json = jaali_cfg
        .map(|(c, a, g)| format!("{{\"courses\":{c},\"amp\":{a:.3},\"gap\":{g:.3}}}"))
        .unwrap_or_else(|| "null".to_string());
    let bnc_json = bouncy_cfg
        .map(|(s, g, d)| format!("{{\"stiff\":{s:.3},\"grav\":{g:.3},\"damp\":{d:.3}}}"))
        .unwrap_or_else(|| "null".to_string());
    let ane_json = anemone_cfg
        .map(|(i, s, t)| format!("{{\"iters\":{i},\"scale\":{s:.3},\"twist\":{t:.3}}}"))
        .unwrap_or_else(|| "null".to_string());
    let attr_json = if has_attr_node {
        format!("[{ax:.4},{ay:.4},{az:.4}]")
    } else {
        "null".to_string()
    };
    let json = format!(
        "{{\"points\":[{}],\"lines\":[{}],\"circles\":[{}],\"lofts\":[{}],\"boxes\":[{}],\"waffle\":{},\"voronoi\":{},\"jaali\":{},\"bouncy\":{},\"anemone\":{},\"attractor\":{},\"attrStrength\":{attr_strength:.4}}}",
        pts_json.join(","),
        lines_json.join(","),
        circles.join(","),
        lofts.join(","),
        boxes.join(","),
        waffle_count,
        vor_json,
        jaali_json,
        bnc_json,
        ane_json,
        attr_json
    );
    let summary = format!(
        "Pts: {} | Boxes: {} | Circles: {} | Waffle: {}",
        points.len(),
        boxes.len(),
        circles.len(),
        waffle_count
    );
    (json, summary)
}
