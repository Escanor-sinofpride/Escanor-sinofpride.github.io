# Debansu Chatterjee — Computational Design, BIM & Research Portfolio

An interactive, strictly horizontal (`100vw × 100vh`) Grasshopper/ComfyUI-inspired node-graph portfolio built in **Rust (Leptos 0.8 CSR + WebAssembly)** and bundled with **Trunk** for static GitHub Pages hosting.

## Features

- **Left-to-Right Node Progression:** Sprouts from `ARCH_BIM_SEED` and `COMP_RESEARCH_SEED` across academics (`B.Arch @ LPU`, `M.Tech Intelligent Building Design @ MIT-ADT Pune`), core skill solvers (`BIM_ISO19650`, `GEOMETRY_KERNEL`, `SIMULATION_ML`, `REALITY_CAPTURE`), research & tooling (`DUAL_CLIMATE_ENVELOPE`, `CAPYBARA_BIM_PLUGIN`, `URBAN_ML_PDF_PARSER`, `HERITAGE_SCAN_SATARA`, `SUTRA_THESIS`, `GH_ARCHIVE_SOLVERS`), practice experience, and external links.
- **Horizontal Navigation:** Mouse wheel maps smoothly to horizontal panning (`Ctrl/Meta + Wheel` zooms), alongside drag-to-pan, draggable nodes, and `prefers-reduced-motion` support.
- **Live Canvas 2D Wires & Pulses:** Hairline dot grid, progressive horizontal Bezier wire sprouting, and flowing particle pulses.
- **Upstream/Downstream Dependency Tracing:** Hovering any node highlights its full upstream and downstream graph lineage while dimming unrelated nodes and wires.
- **Inspector Drawer & Bottom HUD:** Click any node for metrics, methods, stack tags, and links; use the bottom HUD for `Reset`, `Zoom -/+`, stage step-jumps, and `▶ RUN GRAPH` guided horizontal camera tour.

## Local Development

### Prerequisites
- Rust toolchain with `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`)
- [Trunk](https://trunkrs.dev/)

### Commands

```bash
# Serve locally with hot reload
trunk serve

# Build optimized static WebAssembly bundle into ./dist
trunk build --release
```

## GitHub Pages Deployment

Configured with `public_url = "./"` in `Trunk.toml` and `.github/workflows/deploy.yml` for zero-config GitHub Actions deployment to GitHub Pages.
