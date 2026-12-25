#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeKind {
    RootCv,
    Education,
    Research,
    Experience,
    Skills,
    Certifications,
    Copyrights,
    MtechBook,
    Competitions,
    Panel,
    ResultViewer,
}

impl NodeKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::RootCv => "CV",
            Self::Education => "EDUCATION",
            Self::Research => "PROJECTS",
            Self::Experience => "EXPERIENCE",
            Self::Skills => "SKILLS",
            Self::Certifications => "CERTS",
            Self::Copyrights => "COPYRIGHTS",
            Self::MtechBook => "MTECH_BOOK",
            Self::Competitions => "COMPETITIONS",
            Self::Panel => "PANEL",
            Self::ResultViewer => "RESULT_VIEWER",
        }
    }

    pub fn css_class(self) -> &'static str {
        match self {
            Self::RootCv => "node--root",
            Self::Education => "node--education",
            Self::Research => "node--research",
            Self::Experience => "node--experience",
            Self::Skills => "node--skills",
            Self::Certifications => "node--certs",
            Self::Copyrights => "node--copyrights",
            Self::MtechBook => "node--book",
            Self::Competitions => "node--competitions",
            Self::Panel => "node--panel",
            Self::ResultViewer => "node--result",
        }
    }

    pub fn min_size(self) -> (f64, f64) {
        match self {
            Self::RootCv => (300.0, 340.0),
            Self::Skills => (320.0, 320.0),
            Self::Certifications | Self::Copyrights | Self::MtechBook => (300.0, 240.0),
            Self::Panel => (235.0, 175.0),
            Self::ResultViewer => (440.0, 380.0),
            _ => (275.0, 185.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResultMode {
    Infographic,
    View3D,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SkillChartMode {
    Bars,
    Radar,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PortType {
    Academics,
    Research,
    Experience,
    Skills,
    Certs,
    Copyrights,
    Book,
    Competitions,
    Data,
}

impl PortType {
    pub fn color(self, is_light: bool) -> &'static str {
        if is_light {
            match self {
                Self::Academics => "#7c3aed",
                Self::Research => "#d97706",
                Self::Experience => "#db2777",
                Self::Skills => "#059669",
                Self::Certs => "#ca8a04",
                Self::Copyrights => "#e11d48",
                Self::Book => "#4f46e5",
                Self::Competitions => "#2563eb",
                Self::Data => "#0d9488",
            }
        } else {
            match self {
                Self::Academics => "#a78bfa",
                Self::Research => "#fb923c",
                Self::Experience => "#f472b6",
                Self::Skills => "#34d399",
                Self::Certs => "#facc15",
                Self::Copyrights => "#fb7185",
                Self::Book => "#818cf8",
                Self::Competitions => "#60a5fa",
                Self::Data => "#2dd4bf",
            }
        }
    }

    pub fn target_kind(self) -> Option<NodeKind> {
        match self {
            Self::Academics => Some(NodeKind::Education),
            Self::Research => Some(NodeKind::Research),
            Self::Experience => Some(NodeKind::Experience),
            Self::Skills => Some(NodeKind::Skills),
            Self::Certs => Some(NodeKind::Certifications),
            Self::Copyrights => Some(NodeKind::Copyrights),
            Self::Book => Some(NodeKind::MtechBook),
            Self::Competitions => Some(NodeKind::Competitions),
            Self::Data => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PortDef {
    pub id: String,
    pub label: String,
    pub port_type: PortType,
    pub spawn_kind: Option<NodeKind>,
}

#[derive(Clone, Debug)]
pub struct CvEntry {
    pub title: &'static str,
    pub org: &'static str,
    pub period: &'static str,
    pub highlights: &'static [&'static str],
}

#[derive(Clone, Debug)]
pub struct LinkItem {
    pub label: &'static str,
    pub url: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LightboxItem {
    pub title: String,
    pub subtitle: String,
    pub badge: String,
    pub img_src: String,
    pub sheet_index: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
pub struct SkillRating {
    pub name: &'static str,
    pub short: &'static str,
    pub score: u8,
}

pub const SKILL_RATINGS: &[SkillRating] = &[
    SkillRating { name: "Rhino 3D", short: "Rhino 3D", score: 8 },
    SkillRating { name: "Autodesk Forma — Coordination", short: "Forma Coord", score: 8 },
    SkillRating { name: "Autodesk Forma — Management", short: "Forma Mgmt", score: 8 },
    SkillRating { name: "Autodesk Forma — Design", short: "Forma Design", score: 8 },
    SkillRating { name: "Affinity by Canva", short: "Affinity", score: 7 },
    SkillRating { name: "Adobe InDesign", short: "InDesign", score: 7 },
    SkillRating { name: "Grasshopper", short: "Grasshopper", score: 6 },
    SkillRating { name: "Archicad", short: "Archicad", score: 6 },
    SkillRating { name: "Adobe Photoshop", short: "Photoshop", score: 5 },
];

pub const MTECH_BOOK_PDF_URL: &str =
    "https://drive.google.com/file/d/1aeTAo3oExYvhwzSMT8CJCR2AMYOhSo4y/view?usp=sharing";

#[derive(Clone, Debug)]
pub struct CertTile {
    pub title: &'static str,
    pub issuer: &'static str,
    pub year: &'static str,
    pub img_src: &'static str,
}

pub const CERT_TILES: &[CertTile] = &[
    CertTile { title: "Revit Arch/Struct/MEP", issuer: "Autodesk", year: "Mar 2025", img_src: "assets/certs/revit_mep.jpg" },
    CertTile { title: "Advanced BIM Management", issuer: "Autodesk", year: "May 2025", img_src: "assets/certs/bim_mgmt.jpg" },
    CertTile { title: "Revit Arch & Navisworks", issuer: "Autodesk", year: "Feb 2026", img_src: "assets/certs/revit_navisworks.jpg" },
    CertTile { title: "Info Manager L01", issuer: "Plannerly", year: "Mar 2026", img_src: "assets/certs/plannerly_cim.jpg" },
];

pub const COPYRIGHT_TILES: &[CertTile] = &[
    CertTile { title: "Capybara BIM Automation", issuer: "Software / Automation", year: "Submitted · 2026", img_src: "assets/certs/copyright_1.jpg" },
    CertTile { title: "Dual-Climate Envelope v8", issuer: "Literary-Technical", year: "Registered · 2026", img_src: "assets/certs/copyright_2.jpg" },
    CertTile { title: "Urban ML Zoning Parser", issuer: "Software / Automation", year: "Submitted · 2026", img_src: "assets/certs/copyright_3.jpg" },
];

#[derive(Clone, Copy, Debug)]
pub struct BookSheet {
    pub number: usize,
    pub group: &'static str,
    pub title: &'static str,
    pub thumb_src: &'static str,
    pub full_src: &'static str,
}

pub const BOOK_SHEETS: &[BookSheet] = &[
    BookSheet { number: 1, group: "Geometry logic", title: "Sheet 01 · Geometry Extraction & Logic", thumb_src: "assets/book/sheet_01_thumb.webp", full_src: "assets/book/sheet_01_full.webp" },
    BookSheet { number: 2, group: "Plugins & comfort analysis", title: "Sheet 02 · Thermal Comfort & Solar EUI", thumb_src: "assets/book/sheet_02_thumb.webp", full_src: "assets/book/sheet_02_full.webp" },
    BookSheet { number: 3, group: "Rhino & Grasshopper", title: "Sheet 03 · Rhino Exploration", thumb_src: "assets/book/sheet_03_thumb.webp", full_src: "assets/book/sheet_03_full.webp" },
    BookSheet { number: 4, group: "Rhino & Grasshopper", title: "Sheet 04 · Grasshopper & Data Trees", thumb_src: "assets/book/sheet_04_thumb.webp", full_src: "assets/book/sheet_04_full.webp" },
    BookSheet { number: 5, group: "Waffle", title: "Sheet 05 · Waffle & OpenNest Scripting", thumb_src: "assets/book/sheet_05_thumb.webp", full_src: "assets/book/sheet_05_full.webp" },
    BookSheet { number: 6, group: "Waffle", title: "Sheet 06 · Waffle Showcase (900×600 mm)", thumb_src: "assets/book/sheet_06_thumb.webp", full_src: "assets/book/sheet_06_full.webp" },
    BookSheet { number: 7, group: "Anemone", title: "Sheet 07 · Anemone Loops & Kinetic Facade", thumb_src: "assets/book/sheet_07_thumb.webp", full_src: "assets/book/sheet_07_full.webp" },
    BookSheet { number: 8, group: "Python attractors", title: "Sheet 08 · Python Point Attractors", thumb_src: "assets/book/sheet_08_thumb.webp", full_src: "assets/book/sheet_08_full.webp" },
    BookSheet { number: 9, group: "Reality capture", title: "Sheet 09 · Veepra Agro & Sindhudurg", thumb_src: "assets/book/sheet_09_thumb.webp", full_src: "assets/book/sheet_09_full.webp" },
    BookSheet { number: 10, group: "Reality capture", title: "Sheet 10 · Char Bhinti, Satara", thumb_src: "assets/book/sheet_10_thumb.webp", full_src: "assets/book/sheet_10_full.webp" },
    BookSheet { number: 11, group: "Reality capture", title: "Sheet 11 · Paranda Fort", thumb_src: "assets/book/sheet_11_thumb.webp", full_src: "assets/book/sheet_11_full.webp" },
    BookSheet { number: 12, group: "Reality capture", title: "Sheet 12 · Narasimha Tirth Temple", thumb_src: "assets/book/sheet_12_thumb.webp", full_src: "assets/book/sheet_12_full.webp" },
];

#[derive(Clone, Copy, Debug)]
pub struct SheetProject {
    pub name: &'static str,
    pub sheet_num: usize,
    pub metric: &'static str,
}

pub const SHEET_PROJECTS: &[SheetProject] = &[
    SheetProject { name: "Paranda Fort", sheet_num: 11, metric: "179.5m width · LiDAR" },
    SheetProject { name: "Char Bhinti, Satara", sheet_num: 10, metric: "222 imgs · 9.33M pts" },
    SheetProject { name: "Narasimha Tirth Temple", sheet_num: 12, metric: "281 imgs · 20.6M pts" },
    SheetProject { name: "Veepra Agro Foods", sheet_num: 9, metric: "99 imgs · 6.35M pts" },
    SheetProject { name: "Sindhudurg GIS", sheet_num: 9, metric: "UTM · DSM/DEM · 5m" },
];

#[derive(Clone, Debug)]
pub struct PatchNode {
    pub id: String,
    pub code: String,
    pub title: String,
    pub subtitle: String,
    pub kind: NodeKind,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub collapsed: bool,
    pub result_mode: ResultMode,
    pub summary: String,
    pub entries: Vec<CvEntry>,
    pub tags: Vec<&'static str>,
    pub links: Vec<LinkItem>,
    pub panel_text: String,
    pub inputs: Vec<PortDef>,
    pub outputs: Vec<PortDef>,
    pub is_root: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PatchEdge {
    pub id: String,
    pub from_node: String,
    pub from_port: usize,
    pub to_node: String,
    pub to_port: usize,
    pub port_type: PortType,
}

#[derive(Clone, Copy, Debug)]
pub struct StageWaypoint {
    pub index: usize,
    pub code: &'static str,
    pub label: &'static str,
    pub focus_x: f64,
}

pub const STAGES: &[StageWaypoint] = &[
    StageWaypoint { index: 0, code: "01", label: "PROFILE", focus_x: 60.0 },
    StageWaypoint { index: 1, code: "02", label: "CATEGORIES", focus_x: 470.0 },
    StageWaypoint { index: 2, code: "03", label: "RESULTS", focus_x: 920.0 },
];

pub fn create_root_cv_node() -> PatchNode {
    PatchNode {
        id: "CV_SOURCE".to_string(),
        code: "CV_00".to_string(),
        title: "Debansu Chatterjee".to_string(),
        subtitle: "Computational Designer · Pune, India".to_string(),
        kind: NodeKind::RootCv,
        x: 60.0,
        y: 80.0,
        width: 320.0,
        height: 390.0,
        collapsed: false,
        result_mode: ResultMode::Infographic,
        summary: "Computational designer with experience in parametric modelling, generative geometry, digital fabrication, BIM coordination and reality capture. Pursuing M.Tech in Intelligent Building Design at MIT-ADT Pune.".to_string(),
        entries: vec![
            CvEntry {
                title: "Research Interests",
                org: "Climate- & Code-Aware Generative Design",
                period: "Ongoing",
                highlights: &[
                    "Human-centred comfort optimisation & simulation-driven AI-assisted design",
                    "Parametric & digital fabrication of climate-responsive building components",
                    "Intelligent buildings and digital twins",
                ],
            },
            CvEntry {
                title: "Proposed Postgraduate Research",
                org: "MIT ADT University, Pune",
                period: "2026 – 2028",
                highlights: &[
                    "Framework taking climate data, local building codes, and occupant comfort criteria as inputs to generate ranked, compliant building options",
                ],
            },
        ],
        tags: vec!["M.Tech IBD", "B.Arch", "Pune, India"],
        links: vec![
            LinkItem { label: "LinkedIn", url: "https://www.linkedin.com/in/debansu-chatterjeee/" },
            LinkItem { label: "GitHub", url: "https://github.com/Escanor-sinofpride" },
            LinkItem { label: "Behance", url: "https://www.behance.net/debansuchatterjee" },
        ],
        panel_text: String::new(),
        inputs: vec![],
        outputs: vec![
            PortDef { id: "academics".into(), label: "academics".into(), port_type: PortType::Academics, spawn_kind: Some(NodeKind::Education) },
            PortDef { id: "research".into(), label: "research".into(), port_type: PortType::Research, spawn_kind: Some(NodeKind::Research) },
            PortDef { id: "experience".into(), label: "experience".into(), port_type: PortType::Experience, spawn_kind: Some(NodeKind::Experience) },
            PortDef { id: "skills".into(), label: "skills".into(), port_type: PortType::Skills, spawn_kind: Some(NodeKind::Skills) },
            PortDef { id: "certs".into(), label: "certs".into(), port_type: PortType::Certs, spawn_kind: Some(NodeKind::Certifications) },
            PortDef { id: "copyrights".into(), label: "copyrights".into(), port_type: PortType::Copyrights, spawn_kind: Some(NodeKind::Copyrights) },
            PortDef { id: "book".into(), label: "mtech_book".into(), port_type: PortType::Book, spawn_kind: Some(NodeKind::MtechBook) },
            PortDef { id: "competitions".into(), label: "competitions".into(), port_type: PortType::Competitions, spawn_kind: Some(NodeKind::Competitions) },
        ],
        is_root: true,
    }
}

pub fn create_category_node(kind: NodeKind, id: String, x: f64, y: f64) -> PatchNode {
    match kind {
        NodeKind::RootCv => create_root_cv_node(),
        NodeKind::Education => PatchNode {
            id,
            code: "EDU_01".into(),
            title: "EDUCATION".into(),
            subtitle: "MIT-ADT Pune · LPU Punjab".into(),
            kind,
            x,
            y,
            width: 315.0,
            height: 195.0,
            collapsed: false,
            result_mode: ResultMode::Infographic,
            summary: "Master of Technology in Intelligent Building Design (MIT ADT University, Aug 2026–May 2028) & Bachelor of Architecture (Lovely Professional University, Aug 2021–May 2026).".into(),
            entries: vec![
                CvEntry {
                    title: "Master of Technology (M.Tech), Intelligent Building Design",
                    org: "MIT Art Design and Technology University, Maharashtra, India",
                    period: "Aug 2026 – May 2028",
                    highlights: &["Parametric envelope design & multi-criteria assessment for hot-dry climates"],
                },
                CvEntry {
                    title: "Bachelor of Architecture (B.Arch)",
                    org: "Lovely Professional University, Punjab, India",
                    period: "Aug 2021 – May 2026",
                    highlights: &["B.Arch Thesis: SUTRA: A Cultural Weave, Yamuna Waterfront (Delhi)"],
                },
            ],
            tags: vec!["2026–28 M.Tech IBD", "2021–26 B.Arch"],
            links: vec![],
            panel_text: String::new(),
            inputs: vec![PortDef { id: "in_edu".into(), label: "academics_in".into(), port_type: PortType::Academics, spawn_kind: None }],
            outputs: vec![PortDef { id: "out_edu".into(), label: "edu_stream".into(), port_type: PortType::Data, spawn_kind: None }],
            is_root: false,
        },
        NodeKind::Research => PatchNode {
            id,
            code: "PROJ_02".into(),
            title: "PROJECTS & RESEARCH".into(),
            subtitle: "Paranda · Char Bhinti · Parbhani · Veepra · Sindhudurg".into(),
            kind,
            x,
            y,
            width: 345.0,
            height: 285.0,
            collapsed: false,
            result_mode: ResultMode::Infographic,
            summary: "Reality capture & parametric research backed by M.Tech A1 Sheets 05–12: Paranda Fort, Char Bhinti (Satara), Shri Narasimha Tirth Temple (Parbhani), Veepra Agro Foods, Sindhudurg GIS, Hot-Dry Envelopes, Waffle Fabrication, and SUTRA.".into(),
            entries: vec![
                CvEntry {
                    title: "Paranda Fort (Sheet 11)",
                    org: "Integrated 3D Photogrammetry & LiDAR",
                    period: "Sheet 11",
                    highlights: &[
                        "Fort overall width: 179.5 m; documented Narsinh Mandir Gate, NW Buruj, Circular Barav, Central Wada Ruins, Kacheri, NE Barbican Gate & Khandak moat",
                    ],
                },
                CvEntry {
                    title: "Char Bhinti, Satara (Sheet 10)",
                    org: "Drone Photogrammetry & FJD Trion P2 LiDAR",
                    period: "Sheet 10",
                    highlights: &[
                        "222 drone images in Agisoft Metashape Pro -> 35,510 tie points, ~9.33M-point dense cloud, DSM, DEM, 5m contours & orthomosaic",
                    ],
                },
                CvEntry {
                    title: "Shri Narasimha Tirth Temple, Parbhani (Sheet 12)",
                    org: "Chalukya Era · Agisoft Metashape Pro",
                    period: "Sheet 12",
                    highlights: &[
                        "281 photographs -> 102,531 tie points, ~20.6M-point dense cloud, 3D textured model, orthomosaic & 2D CAD elevations",
                    ],
                },
                CvEntry {
                    title: "Veepra Agro Foods Pvt. Ltd. (Sheet 9)",
                    org: "Photogrammetry Survey & CAD Documentation",
                    period: "Sheet 9",
                    highlights: &[
                        "99 photographs in Agisoft Metashape -> 6.35M-point cloud, DEM & orthomosaic; Existing 668.84 sq.m, New 200.50 sq.m, Triangulation 2145.12 sq.m",
                    ],
                },
                CvEntry {
                    title: "Sindhudurg (Sheet 9)",
                    org: "2D GIS Mapping, Drone Survey & Terrain",
                    period: "Sheet 9",
                    highlights: &[
                        "UTM metric CRS; Orthomosaic, KML/KMZ, DSM, DEM, 5-metre interval contours, LAS point cloud & ESRI Shapefiles (.SHP)",
                    ],
                },
                CvEntry {
                    title: "Parametric Waffle Fabrication (Sheets 5–6)",
                    org: "Grasshopper & OpenNest",
                    period: "Sheets 5–6",
                    highlights: &["900 × 600 mm nested sheets, 5mm white acrylic base + 2mm blue acrylic fins; 60% fabrication efficiency"],
                },
                CvEntry {
                    title: "Parametric Prototyping Building Envelopes for Hot-Dry Climates",
                    org: "Research in progress · India",
                    period: "2026 – present",
                    highlights: &["Multi-criteria simulation for energy-efficient high-rise office envelopes"],
                },
                CvEntry {
                    title: "SUTRA: A Cultural Weave, Yamuna Waterfront",
                    org: "Delhi, India (B.Arch Thesis)",
                    period: "Jan 2026",
                    highlights: &["Rhino/Grasshopper form-finding & Revit BIM documentation"],
                },
            ],
            tags: vec!["Sheet 9–12", "60% Fab Eff", "DEM / LiDAR"],
            links: vec![],
            panel_text: String::new(),
            inputs: vec![PortDef { id: "in_res".into(), label: "research_in".into(), port_type: PortType::Research, spawn_kind: None }],
            outputs: vec![PortDef { id: "out_res".into(), label: "proj_stream".into(), port_type: PortType::Data, spawn_kind: None }],
            is_root: false,
        },
        NodeKind::Experience => PatchNode {
            id,
            code: "EXP_03".into(),
            title: "EXPERIENCE".into(),
            subtitle: "3 Roles · 100+ ac · Pune / Chicago / Delhi".into(),
            kind,
            x,
            y,
            width: 325.0,
            height: 205.0,
            collapsed: false,
            result_mode: ResultMode::Infographic,
            summary: "Digital Processor at Geo Resource Aerial Mapping (100+ acres, Satara Fort), Junior Architect at A2 Engineering Chicago (remote), and Research Intern at AGX Design Studio Delhi.".into(),
            entries: vec![
                CvEntry {
                    title: "Digital Processor",
                    org: "Geo Resource Aerial Mapping Technology and Solutions, Pune",
                    period: "Aug 2026",
                    highlights: &["100+ acres drone mapping, photogrammetry & LiDAR (Satara Fort, temples)"],
                },
                CvEntry {
                    title: "Junior Architect",
                    org: "A2 Engineering, Chicago, USA (REMOTE)",
                    period: "Jan 2026 – Jul 2026",
                    highlights: &["High-rise interiors, residential, infrastructure & scaffolding docs"],
                },
                CvEntry {
                    title: "Architecture Research Intern",
                    org: "AGX DESIGN STUDIO, Delhi",
                    period: "Jun 2025 – Dec 2025",
                    highlights: &["Server room facility, Uttarakhand resort BIM & hostel simulations"],
                },
            ],
            tags: vec!["100+ ac", "3 Roles", "2025–26"],
            links: vec![],
            panel_text: String::new(),
            inputs: vec![PortDef { id: "in_exp".into(), label: "exp_in".into(), port_type: PortType::Experience, spawn_kind: None }],
            outputs: vec![PortDef { id: "out_exp".into(), label: "exp_stream".into(), port_type: PortType::Data, spawn_kind: None }],
            is_root: false,
        },
        NodeKind::Skills => PatchNode {
            id,
            code: "SKL_04".into(),
            title: "SKILLS_MATRIX".into(),
            subtitle: "9 Tools · Field Reality Capture".into(),
            kind,
            x,
            y,
            width: 350.0,
            height: 365.0,
            collapsed: false,
            result_mode: ResultMode::Infographic,
            summary: "Proficiency breakdown across Rhino 3D (8/10), Autodesk Forma Coordination/Management/Design (8/10), Affinity (7/10), InDesign (7/10), Grasshopper (6/10), Archicad (6/10), Photoshop (5/10), plus Drone Mapping, Spatial Scanning & 3D LiDAR.".into(),
            entries: vec![
                CvEntry {
                    title: "Field & Reality Capture",
                    org: "Agisoft Metashape · LiDAR · UAV",
                    period: "Core",
                    highlights: &["Drone Mapping, Spatial Scanning, 3D LiDAR Scanning, point clouds, DEMs, orthophotos"],
                },
            ],
            tags: vec!["Rhino 8/10", "Forma 8/10", "LiDAR", "Drone"],
            links: vec![],
            panel_text: String::new(),
            inputs: vec![PortDef { id: "in_skl".into(), label: "skills_in".into(), port_type: PortType::Skills, spawn_kind: None }],
            outputs: vec![PortDef { id: "out_skl".into(), label: "skills_stream".into(), port_type: PortType::Data, spawn_kind: None }],
            is_root: false,
        },
        NodeKind::Certifications => PatchNode {
            id,
            code: "CRT_05".into(),
            title: "CERTIFICATIONS".into(),
            subtitle: "4 Credentials · Click Tile to Inspect".into(),
            kind,
            x,
            y,
            width: 325.0,
            height: 270.0,
            collapsed: false,
            result_mode: ResultMode::Infographic,
            summary: "Verified BIM authoring, clash coordination, and ISO 19650 information management certificates.".into(),
            entries: vec![
                CvEntry { title: "Autodesk Revit Architecture, Structure and MEP", org: "Autodesk", period: "Mar 2025", highlights: &[] },
                CvEntry { title: "Advanced BIM Management", org: "Autodesk", period: "May 2025", highlights: &[] },
                CvEntry { title: "Autodesk Revit Architecture and Navisworks", org: "Autodesk", period: "Feb 2026", highlights: &[] },
                CvEntry { title: "Certified Information Manager Level 01", org: "Plannerly", period: "Mar 2026", highlights: &[] },
            ],
            tags: vec!["4 Certs", "Autodesk", "Plannerly"],
            links: vec![],
            panel_text: String::new(),
            inputs: vec![PortDef { id: "in_crt".into(), label: "certs_in".into(), port_type: PortType::Certs, spawn_kind: None }],
            outputs: vec![PortDef { id: "out_crt".into(), label: "certs_stream".into(), port_type: PortType::Data, spawn_kind: None }],
            is_root: false,
        },
        NodeKind::Copyrights => PatchNode {
            id,
            code: "IP_06".into(),
            title: "COPYRIGHTS_IP".into(),
            subtitle: "3 Works · Software & Literary-Technical".into(),
            kind,
            x,
            y,
            width: 325.0,
            height: 255.0,
            collapsed: false,
            result_mode: ResultMode::Infographic,
            summary: "Registered and submitted automation software, BIM plugins, and parametric research manuscripts.".into(),
            entries: vec![
                CvEntry { title: "Capybara BIM Automation", org: "Software / Automation", period: "Submitted · 2026", highlights: &[] },
                CvEntry { title: "Dual-Climate Envelope v8", org: "Literary-Technical", period: "Registered · 2026", highlights: &[] },
                CvEntry { title: "Urban ML Zoning Parser", org: "Software / Automation", period: "Submitted · 2026", highlights: &[] },
            ],
            tags: vec!["3 IP Works", "Registered", "Submitted"],
            links: vec![],
            panel_text: String::new(),
            inputs: vec![
                PortDef { id: "in_ip".into(), label: "ip_in".into(), port_type: PortType::Copyrights, spawn_kind: None },
                PortDef { id: "in_ip_res".into(), label: "research_in".into(), port_type: PortType::Data, spawn_kind: None },
            ],
            outputs: vec![PortDef { id: "out_ip".into(), label: "ip_stream".into(), port_type: PortType::Data, spawn_kind: None }],
            is_root: false,
        },
        NodeKind::MtechBook => PatchNode {
            id,
            code: "BOOK_07".into(),
            title: "M.TECH FINAL SUBMISSION".into(),
            subtitle: "12 A1 Sheets · MIT-ADT University".into(),
            kind,
            x,
            y,
            width: 390.0,
            height: 360.0,
            collapsed: false,
            result_mode: ResultMode::Infographic,
            summary: "12 A1 sheets covering Geometry logic (1), Plugins & comfort analysis (2), Rhino & Grasshopper (3–4), Waffle (5–6), Anemone (7), Python attractors (8), and Reality capture (9–12).".into(),
            entries: vec![
                CvEntry { title: "M.Tech Final Submission (12 A1 Sheets)", org: "MIT-ADT University, Pune", period: "2026–2028", highlights: &["Full PDF hosted on Google Drive"] },
            ],
            tags: vec!["12 A1 Sheets", "MIT-ADT", "WebP"],
            links: vec![LinkItem { label: "OPEN FULL PDF", url: MTECH_BOOK_PDF_URL }],
            panel_text: String::new(),
            inputs: vec![PortDef { id: "in_bk".into(), label: "book_in".into(), port_type: PortType::Book, spawn_kind: None }],
            outputs: vec![PortDef { id: "out_bk".into(), label: "book_stream".into(), port_type: PortType::Data, spawn_kind: None }],
            is_root: false,
        },
        NodeKind::Competitions => PatchNode {
            id,
            code: "CMP_08".into(),
            title: "COMPETITIONS".into(),
            subtitle: "14 Entries · 2024–2026".into(),
            kind,
            x,
            y,
            width: 315.0,
            height: 190.0,
            collapsed: false,
            result_mode: ResultMode::Infographic,
            summary: "14 international & national architectural design competition entries across Buildner, eVolo, TerraViva, Volume Zero, Archibest, Mind Rain, and IGBC.".into(),
            entries: vec![
                CvEntry { title: "Vancouver Tall Challenge: Building Higher Downtown", org: "Buildner", period: "Nov 2026", highlights: &[] },
                CvEntry { title: "Home of Shadows #4", org: "Buildner", period: "Mar 2026", highlights: &[] },
                CvEntry { title: "Museum of Emotions #9", org: "Buildner", period: "2026", highlights: &[] },
                CvEntry { title: "Unbox 2026", org: "Volume Zero", period: "2026", highlights: &[] },
                CvEntry { title: "House of the Future", org: "Archibest", period: "2026", highlights: &[] },
                CvEntry { title: "Schrödinger's Room #3", org: "Buildner", period: "2026", highlights: &[] },
                CvEntry { title: "Skyscraper Competition", org: "eVolo", period: "2026", highlights: &[] },
                CvEntry { title: "The Architecture of Play", org: "Mind Rain", period: "2026", highlights: &[] },
                CvEntry { title: "MICROHOME 2026", org: "Buildner", period: "2026", highlights: &[] },
                CvEntry { title: "Underbridge #2", org: "Buildner", period: "2026", highlights: &[] },
                CvEntry { title: "Unbuilt Award", org: "Buildner", period: "2025", highlights: &[] },
                CvEntry { title: "The Unreal House", org: "Competition Entry", period: "2025", highlights: &[] },
                CvEntry { title: "The Students' Apartment", org: "TerraViva Competitions", period: "2025", highlights: &[] },
                CvEntry { title: "18th Green Design Competition", org: "IGBC", period: "2024", highlights: &[] },
            ],
            tags: vec!["14 Entries", "Buildner", "eVolo", "IGBC"],
            links: vec![],
            panel_text: String::new(),
            inputs: vec![PortDef { id: "in_cmp".into(), label: "comp_in".into(), port_type: PortType::Competitions, spawn_kind: None }],
            outputs: vec![PortDef { id: "out_cmp".into(), label: "comp_stream".into(), port_type: PortType::Data, spawn_kind: None }],
            is_root: false,
        },
        NodeKind::Panel => PatchNode {
            id,
            code: "GH_PNL".into(),
            title: "PANEL".into(),
            subtitle: "Filter String".into(),
            kind,
            x,
            y,
            width: 250.0,
            height: 195.0,
            collapsed: false,
            result_mode: ResultMode::Infographic,
            summary: "Grasshopper-style Panel node. Edit the text below to filter upstream CV entries in RESULT_VIEWER.".into(),
            entries: vec![],
            tags: vec!["Filter", "String"],
            links: vec![],
            panel_text: "2026".into(),
            inputs: vec![PortDef { id: "in_pnl".into(), label: "in".into(), port_type: PortType::Data, spawn_kind: None }],
            outputs: vec![PortDef { id: "out_pnl".into(), label: "text".into(), port_type: PortType::Data, spawn_kind: None }],
            is_root: false,
        },
        NodeKind::ResultViewer => PatchNode {
            id,
            code: "OUT_09".into(),
            title: "RESULT_VIEWER".into(),
            subtitle: "Infographic & 3D Geometry".into(),
            kind,
            x,
            y,
            width: 495.0,
            height: 430.0,
            collapsed: false,
            result_mode: ResultMode::Infographic,
            summary: "Live Rust evaluation node. Switch between vector Infographic CV synthesis and interactive 3D procedural geometry.".into(),
            entries: vec![],
            tags: vec!["Infographic", "3D View"],
            links: vec![],
            panel_text: String::new(),
            inputs: vec![
                PortDef { id: "in_data_a".into(), label: "stream_a".into(), port_type: PortType::Data, spawn_kind: None },
                PortDef { id: "in_data_b".into(), label: "filter_panel".into(), port_type: PortType::Data, spawn_kind: None },
            ],
            outputs: vec![],
            is_root: false,
        },
    }
}

pub fn initial_nodes() -> Vec<PatchNode> {
    let cv = create_root_cv_node();
    let mut nodes = Vec::with_capacity(10);
    for (idx, port) in cv.outputs.iter().enumerate() {
        if let Some(kind) = port.spawn_kind {
            let uid = 10 + idx * 2;
            nodes.push(create_category_node(
                kind,
                format!("{}_{}", kind.label(), uid),
                450.0,
                65.0 + (idx as f64) * 90.0,
            ));
        }
    }
    nodes.insert(0, cv);
    nodes.push(create_category_node(
        NodeKind::ResultViewer,
        "RESULT_VIEWER_1".into(),
        1220.0,
        80.0,
    ));
    nodes
}

pub fn initial_edges() -> Vec<PatchEdge> {
    let cv = create_root_cv_node();
    let mut edges = Vec::with_capacity(cv.outputs.len() * 2);
    for (idx, port) in cv.outputs.iter().enumerate() {
        if let Some(kind) = port.spawn_kind {
            let uid = 10 + idx * 2;
            let cat_id = format!("{}_{}", kind.label(), uid);
            edges.push(PatchEdge {
                id: format!("edge_init_{idx}"),
                from_node: "CV_SOURCE".into(),
                from_port: idx,
                to_node: cat_id.clone(),
                to_port: 0,
                port_type: port.port_type,
            });
            edges.push(PatchEdge {
                id: format!("edge_rv_init_{idx}"),
                from_node: cat_id,
                from_port: 0,
                to_node: "RESULT_VIEWER_1".into(),
                to_port: 0,
                port_type: PortType::Data,
            });
        }
    }
    edges
}
