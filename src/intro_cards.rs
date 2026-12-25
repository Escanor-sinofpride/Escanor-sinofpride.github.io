use leptos::prelude::*;
use wasm_bindgen::JsCast;

fn render_spotuv_back(top_left: &'static str, top_right: &'static str, bottom_right: &'static str) -> impl IntoView {
    view! {
        <div class="fan-card-face fan-card-face--back fan-card-face--spotuv">
            <svg class="spotuv-svg" viewBox="0 0 280 390" aria-hidden="true">
                <use href="#spot-uv-back-ornament" transform="translate(1.1, 1.1)" class="spotuv-shadow" />
                <use href="#spot-uv-back-ornament" transform="translate(-1.0, -1.0)" class="spotuv-highlight" />
                <use href="#spot-uv-back-ornament" class="spotuv-base" />
                <g mask="url(#spot-uv-ornament-mask)">
                    <circle class="spotuv-light-orb" cx="0" cy="0" r="135" fill="url(#spotuv-radial-light)" />
                </g>
            </svg>
            <div class="spotuv-back-labels">
                <div class="spotuv-front-head">
                    <span>{top_left}</span>
                    <span>{top_right}</span>
                </div>
                <div class="spotuv-front-head">
                    <span>""</span>
                    <span>{bottom_right}</span>
                </div>
            </div>
        </div>
    }
}

fn render_emblem_svg(emblem_id: &'static str) -> impl IntoView {
    view! {
        <svg width="34" height="34" viewBox="0 0 48 48" fill="none" aria-hidden="true">
            <use href=emblem_id transform="translate(0.9, 0.9)" class="spotuv-shadow" />
            <use href=emblem_id transform="translate(-0.8, -0.8)" class="spotuv-highlight" />
            <use href=emblem_id stroke="var(--spotuv-ink)" />
        </svg>
    }
}

/// Unified Page 2 (Card Deck) + Page 3 (Five Cards) component.
/// Keeps the exact same 5 `.fan-card` DOM elements mounted across the deck-to-fan
/// transition so the cards spread in one continuous motion around the shared pivot.
#[component]
pub fn IntroFiveCards(
    is_deck_view: Signal<bool>,
    deck_dipping: RwSignal<bool>,
    is_spreading: RwSignal<bool>,
    is_gathering: RwSignal<bool>,
    fan_settled: RwSignal<bool>,
    debug_mode: bool,
    active_card: RwSignal<Option<usize>>,
    hovered_card: RwSignal<Option<usize>>,
    cards_to_box: RwSignal<bool>,
    entering_world: RwSignal<bool>,
    on_deck_press: Callback<()>,
    on_slot_press: Callback<usize>,
    on_enter_world: Callback<bool>,
) -> impl IntoView {
    let slot_style = |idx: usize| -> String {
        let base_deg = (idx as f64 - 2.0) * 11.0;
        let base_x = (idx as f64 - 2.0) * 68.0;
        let base_y = (idx as f64 - 2.0).abs().powi(2) * 5.0;
        format!(
            "transform: rotateZ({base_deg:.1}deg) translateX({base_x:.1}px) translateY({base_y:.1}px); z-index: {};",
            130 + idx
        )
    };

    let card_style = move |idx: usize| -> String {
        if active_card.get() == Some(idx) || cards_to_box.get() {
            return String::new();
        }
        let delay_ms = if is_spreading.get() {
            idx * if debug_mode { 400 } else { 100 }
        } else {
            0
        };

        if is_deck_view.get() || is_gathering.get() {
            let (dx, dy, dz, deg, z_idx) = match idx {
                0 => (0.0, 0.0, 0.0, 0.0, 108),
                1 => (3.0, 2.0, -6.0, 1.2, 107),
                2 => (-5.0, 4.0, -12.0, -1.8, 106),
                3 => (7.0, 7.0, -18.0, 3.0, 105),
                _ => (-9.0, 10.0, -24.0, -4.0, 104),
            };
            return format!(
                "transform: rotateZ({deg:.1}deg) translate3d({dx:.1}px, {dy:.1}px, {dz:.1}px); z-index: {z_idx}; transition-delay: 0ms;"
            );
        }

        let base_deg = (idx as f64 - 2.0) * 11.0;
        let base_x = (idx as f64 - 2.0) * 68.0;
        let base_y = (idx as f64 - 2.0).abs().powi(2) * 5.0;
        let base_z = -24.0 + (idx as f64) * 4.0;

        let mut extra_x = 0.0;
        let mut extra_y = 0.0;
        let mut extra_deg = 0.0;
        let mut extra_z = 0.0;
        let mut z_idx = 103 + idx;
        if fan_settled.get() {
            if let Some(h) = hovered_card.get() {
                if h == idx {
                    extra_y = -28.0;
                    extra_z = 68.0;
                    extra_deg = (idx as f64 - 2.0) * 1.6;
                    z_idx = 125;
                } else if idx < h {
                    extra_x = -24.0;
                } else {
                    extra_x = 24.0;
                }
            }
        }
        format!(
            "transform: rotateZ({:.1}deg) translateX({:.1}px) translateY({:.1}px) translateZ({:.1}px); z-index: {}; transition-delay: {}ms;",
            base_deg + extra_deg,
            base_x + extra_x,
            base_y + extra_y,
            base_z + extra_z,
            z_idx,
            delay_ms
        )
    };

    let card_class = move |idx: usize| -> String {
        let mut cls = format!("fan-card fan-card--{idx}");
        if is_spreading.get() {
            cls.push_str(" is-spreading");
        }
        if is_gathering.get() {
            cls.push_str(" is-gathering");
        }
        if cards_to_box.get() {
            cls.push_str(" is-sliding-to-box");
        } else if active_card.get() == Some(idx) {
            cls.push_str(" is-active");
            if entering_world.get() {
                cls.push_str(" is-entering-world");
            }
        }
        cls
    };

    // Shared parametric ornament paths (waffle ribs, Voronoi cells, weave, attractor dots)
    let mut waffle_d = String::new();
    for i in 0..=8 {
        let x = 28.0 + (i as f64) * 28.0;
        waffle_d.push_str(&format!("M {x:.1} 26 L {x:.1} 364 "));
    }
    for j in 0..=11 {
        let y = 26.0 + (j as f64) * 30.7;
        waffle_d.push_str(&format!("M 28 {y:.1} L 252 {y:.1} "));
    }

    let q_edges = [
        ((28.0, 28.0), (66.0, 52.0)),
        ((66.0, 52.0), (108.0, 38.0)),
        ((108.0, 38.0), (140.0, 62.0)),
        ((66.0, 52.0), (54.0, 98.0)),
        ((54.0, 98.0), (96.0, 114.0)),
        ((96.0, 114.0), (108.0, 38.0)),
        ((96.0, 114.0), (140.0, 102.0)),
        ((54.0, 98.0), (28.0, 134.0)),
        ((28.0, 134.0), (68.0, 152.0)),
        ((68.0, 152.0), (96.0, 114.0)),
        ((68.0, 152.0), (106.0, 162.0)),
        ((28.0, 180.0), (68.0, 152.0)),
        ((68.0, 152.0), (74.0, 195.0)),
    ];
    let mut voronoi_d = String::new();
    for ((x1, y1), (x2, y2)) in q_edges {
        for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let ax = if sx > 0.0 { x1 } else { 280.0 - x1 };
            let ay = if sy > 0.0 { y1 } else { 390.0 - y1 };
            let bx = if sx > 0.0 { x2 } else { 280.0 - x2 };
            let by = if sy > 0.0 { y2 } else { 390.0 - y2 };
            voronoi_d.push_str(&format!("M {ax:.1} {ay:.1} L {bx:.1} {by:.1} "));
        }
    }

    let mut weave_d = String::new();
    for k in 0..4 {
        let r = 56.0 + (k as f64) * 26.0;
        let ry = r * 1.32;
        weave_d.push_str(&format!(
            "M 140 {:.1} C {:.1} {:.1} {:.1} {:.1} {:.1} 195 C {:.1} {:.1} {:.1} {:.1} 140 {:.1} C {:.1} {:.1} {:.1} {:.1} {:.1} 195 C {:.1} {:.1} {:.1} {:.1} 140 {:.1} ",
            195.0 - ry,
            140.0 + r * 0.65, 195.0 - ry * 0.85,
            140.0 + r * 0.85, 195.0 - ry * 0.35,
            140.0 + r,
            140.0 + r * 0.85, 195.0 + ry * 0.35,
            140.0 + r * 0.65, 195.0 + ry * 0.85,
            195.0 + ry,
            140.0 - r * 0.65, 195.0 + ry * 0.85,
            140.0 - r * 0.85, 195.0 + ry * 0.35,
            140.0 - r,
            140.0 - r * 0.85, 195.0 - ry * 0.35,
            140.0 - r * 0.65, 195.0 - ry * 0.85,
            195.0 - ry
        ));
    }

    let mut dots = Vec::new();
    for ring in 1..=5 {
        let count = 8 + ring * 4;
        let rad = 36.0 + (ring as f64) * 22.0;
        for j in 0..count {
            let ang = (j as f64 / count as f64) * std::f64::consts::TAU;
            let dx = 140.0 + rad * ang.cos();
            let dy = 195.0 + rad * 1.28 * ang.sin();
            if dx > 24.0 && dx < 256.0 && dy > 24.0 && dy < 366.0 {
                let r = 1.0 + (1.0 - (ring as f64 / 6.0)) * 1.1;
                dots.push((dx, dy, r));
            }
        }
    }

    let email_popup_open = RwSignal::new(false);
    let email_subject = RwSignal::new("Portfolio Inquiry".to_string());
    let email_body = RwSignal::new("Hi Debansu, I saw your computational design portfolio and would like to connect.".to_string());
    let email_copied = RwSignal::new(false);

    let cloud_visible = RwSignal::new(false);
    let cloud_gen = RwSignal::new(0_usize);
    let is_touch_device = web_sys::window()
        .and_then(|w| w.match_media("(pointer: coarse)").ok().flatten())
        .map(|m| m.matches())
        .unwrap_or(false);

    Effect::new(move |_| {
        let act = active_card.get();
        let in_deck = is_deck_view.get();
        let entering = entering_world.get();
        let to_box = cards_to_box.get();
        if act.is_some() && !in_deck && !entering && !to_box {
            cloud_visible.set(true);
            let next_gen = cloud_gen.get_untracked() + 1;
            cloud_gen.set(next_gen);
            if let Some(win) = web_sys::window() {
                let cb = wasm_bindgen::closure::Closure::once(Box::new(move || {
                    if cloud_gen.get_untracked() == next_gen {
                        cloud_visible.set(false);
                    }
                }) as Box<dyn FnOnce()>);
                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                    cb.as_ref().unchecked_ref(),
                    3500,
                );
                cb.forget();
            }
        } else {
            cloud_visible.set(false);
        }
    });

    view! {
        <div
            class="story-stage story-stage--deck"
            style="z-index: 106;"
            on:pointerdown=move |_| {
                if !is_deck_view.get_untracked() {
                    active_card.set(None);
                }
            }
        >
            // Shared reusable SVG ornament, face emblems & spot-UV mask defined ONCE
            <svg class="spot-uv-defs" aria-hidden="true" width="0" height="0">
                <defs>
                    <symbol id="spot-uv-back-ornament" viewBox="0 0 280 390" fill="none">
                        <rect x="12" y="12" width="256" height="366" rx="12" stroke-width="1.3" />
                        <rect x="18" y="18" width="244" height="354" rx="9" stroke-width="0.85" />
                        <path d=waffle_d stroke-width="0.6" opacity="0.52" />
                        <path d=voronoi_d stroke-width="0.95" opacity="0.85" />
                        <path d=weave_d stroke-width="1.1" opacity="0.92" />
                        <g fill="currentColor" stroke="none">
                            {dots.into_iter().map(|(cx, cy, r)| {
                                view! { <circle cx=format!("{cx:.1}") cy=format!("{cy:.1}") r=format!("{r:.2}") /> }
                            }).collect_view()}
                        </g>
                        <circle cx="140" cy="195" r="34" fill="var(--spotuv-fill, #222222)" stroke-width="1.4" />
                        <circle cx="140" cy="195" r="28" fill="none" stroke-width="0.9" />
                        <text
                            x="140"
                            y="195"
                            text-anchor="middle"
                            dominant-baseline="central"
                            fill="var(--spotuv-ink, rgba(255,255,255,0.82))"
                            stroke="none"
                            style="font-family: var(--font-mono); font-size: 20px; font-weight: 700; letter-spacing: 0.12em;"
                        >
                            "DC"
                        </text>
                    </symbol>

                    <symbol id="spot-uv-face-frame" viewBox="0 0 280 390" fill="none">
                        <rect x="10" y="10" width="260" height="370" rx="13" stroke-width="1.2" />
                        <rect x="15" y="15" width="250" height="360" rx="10" stroke-width="0.7" opacity="0.6" />
                    </symbol>

                    // 5 Face Emblems: 01 Portrait Frame, 02 Compass, 03 Voronoi Flower, 04 Contours, 05 Wireframe Cube
                    <symbol id="emblem-0" viewBox="0 0 48 48" fill="none">
                        <rect x="10" y="7" width="28" height="34" rx="4" stroke-width="2" />
                        <circle cx="24" cy="19" r="5.5" stroke-width="2" />
                        <path d="M 14 35 C 14 28 34 28 34 35" stroke-width="2" stroke-linecap="round" />
                    </symbol>
                    <symbol id="emblem-1" viewBox="0 0 48 48" fill="none">
                        <circle cx="24" cy="11" r="3" stroke-width="2" />
                        <path d="M 22 14 L 12 39 M 26 14 L 36 39 M 16 29 L 32 29" stroke-width="2" stroke-linecap="round" />
                        <line x1="24" y1="5" x2="24" y2="8" stroke-width="2" stroke-linecap="round" />
                    </symbol>
                    <symbol id="emblem-2" viewBox="0 0 48 48" fill="none">
                        <circle cx="24" cy="24" r="4" stroke-width="2" />
                        <path d="M 24 8 L 30 18 L 40 24 L 30 30 L 24 40 L 18 30 L 8 24 L 18 18 Z" stroke-width="1.8" stroke-linejoin="round" />
                        <circle cx="24" cy="24" r="16" stroke-width="1.2" opacity="0.65" />
                    </symbol>
                    <symbol id="emblem-3" viewBox="0 0 48 48" fill="none">
                        <path d="M 8 28 C 12 14 36 12 40 26 C 42 36 14 40 8 28 Z" stroke-width="1.8" />
                        <path d="M 14 27 C 16 18 32 17 34 26 C 35 32 17 34 14 27 Z" stroke-width="1.6" />
                        <circle cx="24" cy="25" r="4" stroke-width="1.6" />
                    </symbol>
                    <symbol id="emblem-4" viewBox="0 0 48 48" fill="none">
                        <polygon points="24,7 39,15 39,33 24,41 9,33 9,15" stroke-width="1.9" stroke-linejoin="round" />
                        <path d="M 24 24 L 24 41 M 24 24 L 39 15 M 24 24 L 9 15" stroke-width="1.8" />
                    </symbol>

                    <mask id="spot-uv-ornament-mask">
                        <use href="#spot-uv-back-ornament" stroke="#ffffff" color="#ffffff" />
                    </mask>
                    <mask id="spot-uv-face-mask">
                        <use href="#spot-uv-face-frame" stroke="#ffffff" color="#ffffff" />
                    </mask>

                    <radialGradient id="spotuv-radial-light" cx="50%" cy="50%" r="50%">
                        <stop offset="0%" stop-color="#ffffff" stop-opacity="0.78" />
                        <stop offset="45%" stop-color="#ffffff" stop-opacity="0.32" />
                        <stop offset="100%" stop-color="#ffffff" stop-opacity="0" />
                    </radialGradient>
                </defs>
            </svg>

            <div class="fan-stage">
                <div class=move || {
                    if deck_dipping.get() {
                        "fan-cards-arena is-deck-dipping"
                    } else {
                        "fan-cards-arena"
                    }
                }>
                    <button
                        class="fan-card-slot"
                        style=move || {
                            if is_deck_view.get() || is_gathering.get() {
                                "z-index: 140; pointer-events: auto; border: none; background: transparent;"
                            } else {
                                "z-index: 140; pointer-events: none; border: none; background: transparent;"
                            }
                        }
                        aria-label="Open five cards"
                        on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                            ev.stop_propagation();
                            on_deck_press.run(());
                        }
                        on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                            if ev.key() == "Enter" || ev.key() == " " {
                                ev.prevent_default();
                                on_deck_press.run(());
                            }
                        }
                    />

                    {(0..5).map(|idx| {
                        view! {
                            <div
                                class="fan-card-slot"
                                style=move || {
                                    let mut s = slot_style(idx);
                                    if is_deck_view.get() || !fan_settled.get() || active_card.get().is_some() {
                                        s.push_str(" pointer-events: none;");
                                    }
                                    s
                                }
                                on:pointerenter=move |_| {
                                    if fan_settled.get_untracked() {
                                        hovered_card.set(Some(idx));
                                    }
                                }
                                on:pointerleave=move |_| {
                                    if hovered_card.get_untracked() == Some(idx) {
                                        hovered_card.set(None);
                                    }
                                }
                                on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                                    ev.stop_propagation();
                                    if fan_settled.get_untracked() {
                                        on_slot_press.run(idx);
                                    }
                                }
                                on:dblclick=move |ev: leptos::ev::MouseEvent| {
                                    ev.stop_propagation();
                                    if fan_settled.get_untracked() {
                                        on_enter_world.run(idx == 4);
                                    }
                                }
                            />
                        }
                    }).collect_view()}

                    // CARD 1: INTRO
                    <div class=move || card_class(0) style=move || card_style(0)>
                        {render_spotuv_back("01 // INTRO", "MIT-ADT · M.TECH", "Tap to flip")}
                        <div class="fan-card-face fan-card-face--front fan-card-face--spotuv" on:pointerdown=move |ev| ev.stop_propagation() on:dblclick=move |ev| { ev.stop_propagation(); on_enter_world.run(false); }>
                            <svg class="spotuv-svg" style="position: absolute; inset: 0;" viewBox="0 0 280 390" aria-hidden="true">
                                <use href="#spot-uv-face-frame" transform="translate(1.0, 1.0)" class="spotuv-shadow" />
                                <use href="#spot-uv-face-frame" transform="translate(-0.9, -0.9)" class="spotuv-highlight" />
                                <use href="#spot-uv-face-frame" class="spotuv-base" />
                                <g mask="url(#spot-uv-face-mask)"><circle class="spotuv-light-orb" cx="0" cy="0" r="135" fill="url(#spotuv-radial-light)" /></g>
                            </svg>
                            <div class="spotuv-front-wrap">
                                <div class="spotuv-front-head"><span>"01 ▣"</span><span>"MIT-ADT · M.TECH"</span></div>
                                <div class="spotuv-emblem-bar">
                                    {render_emblem_svg("#emblem-0")}
                                    <div class="spotuv-emblem-title">"01 // INTRO"</div>
                                </div>
                                <div
                                    class="fan-card-white-inset"
                                    style="position:relative;"
                                    on:pointerdown=move |_| email_popup_open.set(false)
                                    on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                                        if ev.key() == "Escape" {
                                            email_popup_open.set(false);
                                        }
                                    }
                                >
                                    <div class="about-card-photo"><img src="assets/avatar.jpg" alt="Debansu Chatterjee" /></div>
                                    <div class="about-card-name">"DEBANSU CHATTERJEE"</div>
                                    <div class="about-card-role">
                                        "Computational / Parametric / Digital - Designer"
                                        <br />
                                        "Computational Researcher"
                                    </div>
                                    <div class="about-card-edu">"M.Tech Intelligent Building Design, MIT-ADT"</div>
                                    <div class="about-card-links" on:pointerdown=move |ev| ev.stop_propagation() on:click=move |ev| ev.stop_propagation() on:dblclick=move |ev| ev.stop_propagation()>
                                        <a class="about-icon-btn" href="https://www.linkedin.com/in/debansu-chatterjeee/" target="_blank" rel="noopener noreferrer" aria-label="LinkedIn" title="LinkedIn">
                                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                <rect x="3" y="3" width="18" height="18" rx="3" />
                                                <path d="M8 11v5M8 8v.01M12 16v-5M16 16v-3a2 2 0 0 0-4 0" />
                                            </svg>
                                        </a>
                                        <a class="about-icon-btn" href="https://www.behance.net/debansuchatterjee" target="_blank" rel="noopener noreferrer" aria-label="Behance" title="Behance">
                                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                <path d="M3 7h5a2.5 2.5 0 0 1 0 5H3V7zM3 12h5.5a2.5 2.5 0 0 1 0 5H3v-5zM14 9h6M14 14.5a3 3 0 1 1 6 0H14zm0 0a3 3 0 0 0 5.4 1.8" />
                                            </svg>
                                        </a>
                                        <a
                                            class="about-icon-btn"
                                            href="https://mail.google.com/mail/?view=cm&fs=1&to=ar.debansuchatterjee@gmail.com&su=Portfolio%20Inquiry&body=Hi%20Debansu%2C"
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            aria-label="Email via Gmail"
                                            title="Email (Gmail + Quick Compose)"
                                            on:click=move |ev| {
                                                ev.stop_propagation();
                                                email_copied.set(false);
                                                email_popup_open.update(|v| *v = !*v);
                                            }
                                        >
                                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                <rect x="3" y="5" width="18" height="14" rx="2" />
                                                <path d="M3 7l9 6 9-6" />
                                            </svg>
                                        </a>
                                        <a class="about-icon-btn" href="https://github.com/Escanor-sinofpride" target="_blank" rel="noopener noreferrer" aria-label="GitHub" title="GitHub">
                                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                <path d="M9 19c-4.3 1.4-4.3-2.5-6-3m12 5v-3.5c0-1 .1-1.4-.5-2 2.8-.3 5.5-1.4 5.5-6a4.6 4.6 0 0 0-1.3-3.2 4.2 4.2 0 0 0-.1-3.2s-1.1-.3-3.5 1.3a12.3 12.3 0 0 0-6.2 0C6.5 2.8 5.4 3.1 5.4 3.1a4.2 4.2 0 0 0-.1 3.2A4.6 4.6 0 0 0 4 9.5c0 4.6 2.7 5.7 5.5 6-.6.6-.6 1.2-.5 2V21" />
                                            </svg>
                                        </a>
                                    </div>
                                    {move || if email_popup_open.get() {
                                        let sub = email_subject.get();
                                        let body = email_body.get();
                                        let gmail_url = format!(
                                            "https://mail.google.com/mail/?view=cm&fs=1&to=ar.debansuchatterjee@gmail.com&su={}&body={}",
                                            js_sys::encode_uri_component(&sub),
                                            js_sys::encode_uri_component(&body)
                                        );
                                        let mailto_url = format!(
                                            "mailto:ar.debansuchatterjee@gmail.com?subject={}&body={}",
                                            js_sys::encode_uri_component(&sub),
                                            js_sys::encode_uri_component(&body)
                                        );
                                        Some(view! {
                                            <div
                                                class="email-compose-pop"
                                                on:pointerdown=move |ev| ev.stop_propagation()
                                                on:click=move |ev| ev.stop_propagation()
                                                on:dblclick=move |ev| ev.stop_propagation()
                                            >
                                                <div class="email-compose-head">
                                                    <span>"ar.debansuchatterjee@gmail.com"</span>
                                                    <button class="email-compose-close" type="button" on:click=move |_| email_popup_open.set(false)>"×"</button>
                                                </div>
                                                <input
                                                    class="email-compose-input"
                                                    type="text"
                                                    prop:value=move || email_subject.get()
                                                    on:input=move |ev| email_subject.set(event_target_value(&ev))
                                                />
                                                <textarea
                                                    class="email-compose-textarea"
                                                    rows="2"
                                                    prop:value=move || email_body.get()
                                                    on:input=move |ev| email_body.set(event_target_value(&ev))
                                                />
                                                <div class="email-compose-actions">
                                                    <button
                                                        type="button"
                                                        class="email-compose-btn"
                                                        on:click=move |_| {
                                                            if let Some(win) = web_sys::window() {
                                                                if let Ok(nav) = js_sys::Reflect::get(&win, &"navigator".into()) {
                                                                    if let Ok(clip) = js_sys::Reflect::get(&nav, &"clipboard".into()) {
                                                                        if let Ok(func) = js_sys::Reflect::get(&clip, &"writeText".into()) {
                                                                            if let Ok(f) = func.dyn_into::<js_sys::Function>() {
                                                                                let _ = f.call1(&clip, &"ar.debansuchatterjee@gmail.com".into());
                                                                                email_copied.set(true);
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    >
                                                        {move || if email_copied.get() { "Copied ✓" } else { "Copy Email" }}
                                                    </button>
                                                    <a class="email-compose-btn" href=gmail_url target="_blank" rel="noopener noreferrer">"Gmail ↗"</a>
                                                    <a class="email-compose-btn" href=mailto_url>"Mailto"</a>
                                                </div>
                                            </div>
                                        })
                                    } else {
                                        None
                                    }}
                                </div>
                            </div>
                        </div>
                    </div>

                    // CARD 2: ABOUT ME
                    <div class=move || card_class(1) style=move || card_style(1)>
                        {render_spotuv_back("02 // ABOUT ME", "SUMMARY", "Tap to flip")}
                        <div class="fan-card-face fan-card-face--front fan-card-face--spotuv" on:pointerdown=move |ev| ev.stop_propagation() on:dblclick=move |ev| { ev.stop_propagation(); on_enter_world.run(false); }>
                            <svg class="spotuv-svg" style="position: absolute; inset: 0;" viewBox="0 0 280 390" aria-hidden="true">
                                <use href="#spot-uv-face-frame" transform="translate(1.0, 1.0)" class="spotuv-shadow" />
                                <use href="#spot-uv-face-frame" transform="translate(-0.9, -0.9)" class="spotuv-highlight" />
                                <use href="#spot-uv-face-frame" class="spotuv-base" />
                                <g mask="url(#spot-uv-face-mask)"><circle class="spotuv-light-orb" cx="0" cy="0" r="135" fill="url(#spotuv-radial-light)" /></g>
                            </svg>
                            <div class="spotuv-front-wrap">
                                <div class="spotuv-front-head"><span>"02 ⌖"</span><span>"SUMMARY"</span></div>
                                <div class="spotuv-emblem-bar">
                                    {render_emblem_svg("#emblem-1")}
                                    <div class="spotuv-emblem-title">"About Me"</div>
                                </div>
                                <div class="fan-card-white-inset">
                                    <div class="about-small-text">
                                        "Computational designer with experience in parametric modelling, generative geometry, digital fabrication, BIM coordination and reality capture. Builds Grasshopper and Rhino workflows that turn surface analysis into fabrication-ready output such as nested laser-cutting sheets, component schedules and assembly drawings. Has worked on high-rise, residential and infrastructure projects, and processed point cloud, LiDAR and drone photogrammetry data for heritage and site documentation. Pursuing an M.Tech in Intelligent Building Design, researching parametric envelope design and multi-criteria assessment for energy-efficient buildings in hot-dry climates."
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    // CARD 3: RESEARCH
                    <div class=move || card_class(2) style=move || card_style(2)>
                        {render_spotuv_back("03 // RESEARCH", "12 A1 SHEETS", "Tap to flip")}
                        <div class="fan-card-face fan-card-face--front fan-card-face--spotuv" on:pointerdown=move |ev| ev.stop_propagation() on:dblclick=move |ev| { ev.stop_propagation(); on_enter_world.run(false); }>
                            <svg class="spotuv-svg" style="position: absolute; inset: 0;" viewBox="0 0 280 390" aria-hidden="true">
                                <use href="#spot-uv-face-frame" transform="translate(1.0, 1.0)" class="spotuv-shadow" />
                                <use href="#spot-uv-face-frame" transform="translate(-0.9, -0.9)" class="spotuv-highlight" />
                                <use href="#spot-uv-face-frame" class="spotuv-base" />
                                <g mask="url(#spot-uv-face-mask)"><circle class="spotuv-light-orb" cx="0" cy="0" r="135" fill="url(#spotuv-radial-light)" /></g>
                            </svg>
                            <div class="spotuv-front-wrap">
                                <div class="spotuv-front-head"><span>"03 ✿"</span><span>"12 A1 SHEETS"</span></div>
                                <div class="spotuv-emblem-bar">
                                    {render_emblem_svg("#emblem-2")}
                                    <div class="spotuv-emblem-title">"Research & Capture"</div>
                                </div>
                                <div class="fan-card-white-inset">
                                    <div class="mini-timeline-bars" style="width: 100%;">
                                        <div class="mini-tbar"><span>"Hot-Dry Envelopes"</span><span class="mini-tbar-period">"M.Tech"</span></div>
                                        <div class="mini-tbar"><span>"Waffle Fabrication"</span><span class="mini-tbar-period">"60% Eff"</span></div>
                                        <div class="mini-tbar"><span>"Paranda Fort (179.5m)"</span><span class="mini-tbar-period">"Sheet 11"</span></div>
                                        <div class="mini-tbar"><span>"Char Bhinti (9.33M)"</span><span class="mini-tbar-period">"Sheet 10"</span></div>
                                        <div class="mini-tbar"><span>"Narasimha Temple (20.6M)"</span><span class="mini-tbar-period">"Sheet 12"</span></div>
                                        <div class="mini-tbar"><span>"Veepra & Sindhudurg"</span><span class="mini-tbar-period">"Sheet 9"</span></div>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    // CARD 4: EXPERIENCE
                    <div class=move || card_class(3) style=move || card_style(3)>
                        {render_spotuv_back("04 // EXPERIENCE", "3 ROLES", "Tap to flip")}
                        <div class="fan-card-face fan-card-face--front fan-card-face--spotuv" on:pointerdown=move |ev| ev.stop_propagation() on:dblclick=move |ev| { ev.stop_propagation(); on_enter_world.run(false); }>
                            <svg class="spotuv-svg" style="position: absolute; inset: 0;" viewBox="0 0 280 390" aria-hidden="true">
                                <use href="#spot-uv-face-frame" transform="translate(1.0, 1.0)" class="spotuv-shadow" />
                                <use href="#spot-uv-face-frame" transform="translate(-0.9, -0.9)" class="spotuv-highlight" />
                                <use href="#spot-uv-face-frame" class="spotuv-base" />
                                <g mask="url(#spot-uv-face-mask)"><circle class="spotuv-light-orb" cx="0" cy="0" r="135" fill="url(#spotuv-radial-light)" /></g>
                            </svg>
                            <div class="spotuv-front-wrap">
                                <div class="spotuv-front-head"><span>"04 ◎"</span><span>"3 ROLES"</span></div>
                                <div class="spotuv-emblem-bar">
                                    {render_emblem_svg("#emblem-3")}
                                    <div class="spotuv-emblem-title">"Work Experience"</div>
                                </div>
                                <div class="fan-card-white-inset">
                                    <div class="mini-timeline-bars" style="width: 100%;">
                                        <div class="mini-tbar"><span>"Geo Resource (Pune)"</span><span class="mini-tbar-period">"100+ ac"</span></div>
                                        <div class="mini-tbar"><span>"A2 Engineering (Chicago)"</span><span class="mini-tbar-period">"2026"</span></div>
                                        <div class="mini-tbar"><span>"AGX Design (Delhi)"</span><span class="mini-tbar-period">"2025"</span></div>
                                    </div>
                                    <div class="about-small-text">
                                        "Drone mapping, LiDAR scanning (Satara Fort), high-rise BIM coordination, and environmental performance simulation."
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    // CARD 5: MORE
                    <div class=move || card_class(4) style=move || card_style(4)>
                        {render_spotuv_back("05 // MORE", "CHOOSE WORLD", "Tap to flip")}
                        <div class="fan-card-face fan-card-face--front fan-card-face--spotuv" on:pointerdown=move |ev| ev.stop_propagation()>
                            <svg class="spotuv-svg" style="position: absolute; inset: 0;" viewBox="0 0 280 390" aria-hidden="true">
                                <use href="#spot-uv-face-frame" transform="translate(1.0, 1.0)" class="spotuv-shadow" />
                                <use href="#spot-uv-face-frame" transform="translate(-0.9, -0.9)" class="spotuv-highlight" />
                                <use href="#spot-uv-face-frame" class="spotuv-base" />
                                <g mask="url(#spot-uv-face-mask)"><circle class="spotuv-light-orb" cx="0" cy="0" r="135" fill="url(#spotuv-radial-light)" /></g>
                            </svg>
                            <div class="spotuv-front-wrap">
                                <div class="spotuv-front-head"><span>"05 ⬡"</span><span>"CHOOSE WORLD"</span></div>
                                <div class="spotuv-emblem-bar">
                                    {render_emblem_svg("#emblem-4")}
                                    <div class="spotuv-emblem-title">"Enter Workspace"</div>
                                </div>
                                <div class="fan-card-white-inset">
                                    <div class="portal-pair" on:pointerdown=move |ev| ev.stop_propagation()>
                                        <button
                                            class="portal-card-btn"
                                            on:pointerdown=move |ev| { ev.stop_propagation(); on_enter_world.run(true); }
                                        >
                                            <span class="portal-card-title">"01 // ENTER 3D WORLD ↗"</span>
                                            <span class="portal-card-sub">"Grasshopper parametric sandbox + live Three.js"</span>
                                        </button>
                                        <button
                                            class="portal-card-btn"
                                            on:pointerdown=move |ev| { ev.stop_propagation(); on_enter_world.run(false); }
                                        >
                                            <span class="portal-card-title">"02 // MY NODE CV ↗"</span>
                                            <span class="portal-card-sub">"Interactive CV node graph, 12 A1 sheets & Radar"</span>
                                        </button>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>

            // Dave's monochrome cloud hint callout when a card is opened
            <div
                class="dave-cloud-hint"
                class:is-visible=move || cloud_visible.get()
                aria-hidden="true"
            >
                <svg viewBox="0 0 210 108" width="196" height="100" fill="none">
                    <path
                        d="M 46 66 C 24 66 16 48 26 34 C 24 18 46 10 64 20 C 78 6 114 6 128 20 C 148 12 174 22 174 40 C 188 48 182 68 162 68 L 52 68 Z"
                        fill="var(--bg-void)"
                        stroke="currentColor"
                        stroke-width="2.2"
                        stroke-linejoin="round"
                    />
                    <circle cx="52" cy="82" r="5.5" fill="var(--bg-void)" stroke="currentColor" stroke-width="2.0" />
                    <circle cx="38" cy="94" r="3.5" fill="var(--bg-void)" stroke="currentColor" stroke-width="1.8" />
                    <text
                        x="100"
                        y="44"
                        text-anchor="middle"
                        fill="currentColor"
                        font-family="'JetBrains Mono', monospace"
                        font-size="11.5"
                        font-weight="600"
                    >
                        {if is_touch_device { "Double-tap to enter" } else { "Double-click to enter" }}
                    </text>
                </svg>
            </div>
        </div>
    }
}
