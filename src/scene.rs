use crate::datetime::UtcDateTime;
use crate::ephemeris::{
    map_altitude_to_y, map_azimuth_to_x, moon_bright_limb_angle, moon_illumination,
    moon_phase_label, moon_position_and_phase, resolve_moon_position, solar_position, PARIS_LAT,
    PARIS_LON,
};
use crate::palette::{clamp, compute_palette, lerp, lerp_color, sample_sky_color, Palette};
use crate::ship::{build_pirate_ship, build_sail_lighting_defs, SailLightingParams};

type Pt = (f64, f64);
type CubicBezier = (Pt, Pt, Pt, Pt);

fn lerp_pt(p0: Pt, p1: Pt, t: f64) -> Pt {
    (lerp(p0.0, p1.0, t), lerp(p0.1, p1.1, t))
}

fn bezier_split_right(p0: Pt, p1: Pt, p2: Pt, p3: Pt, t: f64) -> CubicBezier {
    let q01 = lerp_pt(p0, p1, t);
    let q12 = lerp_pt(p1, p2, t);
    let q23 = lerp_pt(p2, p3, t);
    let r0 = lerp_pt(q01, q12, t);
    let r1 = lerp_pt(q12, q23, t);
    let s = lerp_pt(r0, r1, t);
    (s, r1, q23, p3)
}

fn bezier_split_left(p0: Pt, p1: Pt, p2: Pt, p3: Pt, t: f64) -> CubicBezier {
    let q01 = lerp_pt(p0, p1, t);
    let q12 = lerp_pt(p1, p2, t);
    let q23 = lerp_pt(p2, p3, t);
    let r0 = lerp_pt(q01, q12, t);
    let r1 = lerp_pt(q12, q23, t);
    let s = lerp_pt(r0, r1, t);
    (p0, q01, r0, s)
}

struct WaveLayerParams<'a> {
    layer_id: &'a str,
    base_y: f64,
    period: f64,
    amp: f64,
    phase_x: f64,
    fill_color: &'a str,
    shadow_color: &'a str,
    foam_color: &'a str,
    outline_color: &'a str,
    stroke_width: f64,
    foam_thickness: f64,
    heave_class: &'a str,
    scroll_class: &'a str,
    stroke_opacity: f64,
    foam_opacity: f64,
    streak_opacity: f64,
    shadow_opacity: f64,
    peak_ratio: f64,
}

fn build_periodic_wave(p: &WaveLayerParams<'_>) -> String {
    let offset = p.phase_x.rem_euclid(p.period);
    let start_x = offset - 2.0 * p.period;
    let y_trough = p.base_y + p.amp * 0.42;
    let y_peak = p.base_y - p.amp * 0.58;

    let mut top_cmds = vec![format!("M {start_x:.1} {y_trough:.1}")];
    let mut foam_paths = Vec::new();
    let mut streak_paths = Vec::new();
    let mut shadow_cmds = vec![format!(
        "M {start_x:.1} {:.1}",
        y_trough + p.foam_thickness * 2.4
    )];

    let mut x0 = start_x;
    while x0 < 1920.0 + p.period {
        let x_peak = x0 + p.peak_ratio * p.period;
        let x1 = x0 + p.period;

        let f0 = (x0, y_trough);
        let f1 = (x0 + 0.17 * p.period, y_trough);
        let f2 = (x_peak - 0.13 * p.period, y_peak);
        let f3 = (x_peak, y_peak);

        let b0 = (x_peak, y_peak);
        let b1 = (x_peak + 0.20 * p.period, y_peak);
        let b2 = (x1 - 0.22 * p.period, y_trough);
        let b3 = (x1, y_trough);

        top_cmds.push(format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
            f1.0, f1.1, f2.0, f2.1, f3.0, f3.1, b1.0, b1.1, b2.0, b2.1, b3.0, b3.1
        ));

        let sy_t = y_trough + p.foam_thickness * 2.4;
        let sy_p = y_peak + p.foam_thickness * 3.1;
        shadow_cmds.push(format!(
            "C {:.1} {sy_t:.1}, {:.1} {sy_p:.1}, {:.1} {sy_p:.1} C {:.1} {sy_p:.1}, {:.1} {sy_t:.1}, {:.1} {sy_t:.1}",
            f1.0, f2.0, f3.0, b1.0, b2.0, b3.0
        ));

        if p.foam_thickness > 0.5 {
            let fa = bezier_split_right(f0, f1, f2, f3, 0.36);
            let fb = bezier_split_left(b0, b1, b2, b3, 0.58);
            let p_start = fa.0;
            let p_end = fb.3;
            let mid_x = x_peak + 0.04 * p.period;
            let mid_y = y_peak + p.foam_thickness;
            let foam_d = format!(
                "M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} Q {:.1} {:.1} {mid_x:.1} {mid_y:.1} Q {:.1} {:.1} {:.1} {:.1} Z",
                p_start.0,
                p_start.1 + 1.0,
                fa.1 .0,
                fa.1 .1 + 1.0,
                fa.2 .0,
                fa.2 .1 + 1.0,
                fa.3 .0,
                fa.3 .1 + 1.0,
                fb.1 .0,
                fb.1 .1 + 1.0,
                fb.2 .0,
                fb.2 .1 + 1.0,
                p_end.0,
                p_end.1 + 1.0,
                lerp(p_end.0, mid_x, 0.55),
                lerp(p_end.1, mid_y, 0.72) + p.foam_thickness * 0.25,
                lerp(mid_x, p_start.0, 0.55),
                lerp(mid_y, p_start.1, 0.72) + p.foam_thickness * 0.15,
                p_start.0,
                p_start.1 + 1.0
            );
            foam_paths.push(format!(
                r#"<path d="{foam_d}" fill="{}" opacity="{:.2}"/>"#,
                p.foam_color, p.foam_opacity
            ));
        }

        if p.streak_opacity > 0.02 {
            let sx1 = x_peak + 0.14 * p.period;
            let sy1 = y_peak + p.amp * 0.48 + p.foam_thickness * 0.9;
            let sx2 = x_peak + 0.36 * p.period;
            let sy2 = y_trough + p.foam_thickness * 0.65;
            streak_paths.push(format!(
                r#"<path d="M {sx1:.1} {sy1:.1} Q {:.1} {:.1} {sx2:.1} {sy2:.1}" fill="none" stroke="{}" stroke-width="3.2" stroke-linecap="round" opacity="{:.2}"/>"#,
                (sx1 + sx2) * 0.5,
                sy1 + 5.0,
                p.foam_color,
                p.streak_opacity
            ));
            let sx3 = x0 + 0.14 * p.period;
            let sy3 = y_trough + p.foam_thickness * 1.1;
            let sx4 = x0 + 0.26 * p.period;
            let sy4 = y_trough + p.foam_thickness * 0.5;
            streak_paths.push(format!(
                r#"<path d="M {sx3:.1} {sy3:.1} Q {:.1} {:.1} {sx4:.1} {sy4:.1}" fill="none" stroke="{}" stroke-width="2.6" stroke-linecap="round" opacity="{:.2}"/>"#,
                (sx3 + sx4) * 0.5,
                sy3 - 3.0,
                p.foam_color,
                p.streak_opacity * 0.75
            ));
        }

        x0 = x1;
    }

    let end_x = x0;
    let top_str = top_cmds.join(" ");
    let body_d = format!("{top_str} L {end_x:.1} 1120.0 L {start_x:.1} 1120.0 Z");
    let shadow_d = format!(
        "{} L {end_x:.1} 1120.0 L {start_x:.1} 1120.0 Z",
        shadow_cmds.join(" ")
    );
    let foams = foam_paths.join(" ");
    let streaks = streak_paths.join(" ");

    format!(
        r#"<g id="{}" class="{}">
  <g class="{}">
    <path d="{body_d}" fill="{}"/>
    <path d="{shadow_d}" fill="{}" opacity="{:.2}"/>
    {foams}
    {streaks}
    <path d="{top_str}" fill="none" stroke="{}" stroke-width="{:.1}"
          stroke-linecap="round" stroke-linejoin="round" opacity="{:.2}"/>
  </g>
</g>"#,
        p.layer_id,
        p.heave_class,
        p.scroll_class,
        p.fill_color,
        p.shadow_color,
        p.shadow_opacity,
        p.outline_color,
        p.stroke_width,
        p.stroke_opacity
    )
}

enum StarKind {
    Star,
    Dot,
}

fn build_stars_group(positions: &[(f64, f64, f64, StarKind)], color: &str, opacity: f64) -> String {
    if opacity <= 0.01 {
        return r#"<g id="stars" opacity="0"></g>"#.to_string();
    }
    let mut items = Vec::with_capacity(positions.len());
    for (idx, &(x, y, sz, ref kind)) in positions.iter().enumerate() {
        let cls = if idx % 2 == 0 {
            "star-twinkle-a"
        } else {
            "star-twinkle-b"
        };
        match kind {
            StarKind::Star => {
                let r_in = sz * 0.28;
                let d = format!(
                    "M {x:.1} {:.1} Q {:.1} {:.1} {:.1} {y:.1} Q {:.1} {:.1} {x:.1} {:.1} Q {:.1} {:.1} {:.1} {y:.1} Q {:.1} {:.1} {x:.1} {:.1} Z",
                    y - sz,
                    x + r_in,
                    y - r_in,
                    x + sz,
                    x + r_in,
                    y + r_in,
                    y + sz,
                    x - r_in,
                    y + r_in,
                    x - sz,
                    x - r_in,
                    y - r_in,
                    y - sz
                );
                items.push(format!(r#"  <path class="{cls}" d="{d}" fill="{color}"/>"#));
            }
            StarKind::Dot => {
                items.push(format!(
                    r#"  <circle class="{cls}" cx="{x:.1}" cy="{y:.1}" r="{sz:.1}" fill="{color}"/>"#
                ));
            }
        }
    }
    format!(
        "<g id=\"stars\" opacity=\"{opacity:.3}\">\n{}\n</g>",
        items.join("\n")
    )
}

fn build_moon_phase_path(r: f64, phase: f64) -> String {
    let elong = 2.0 * std::f64::consts::PI * phase.rem_euclid(1.0);
    let c = elong.cos();
    let illum = 0.5 * (1.0 - c);

    if illum <= 0.004 {
        return String::new();
    }
    if illum >= 0.996 {
        return format!(
            "M 0 {:.2} A {r:.2} {r:.2} 0 1 1 0 {r:.2} A {r:.2} {r:.2} 0 1 1 0 {:.2} Z",
            -r, -r
        );
    }

    let rx = c.abs() * r;
    if rx < 0.05 {
        return format!(
            "M 0 {:.2} A {r:.2} {r:.2} 0 0 1 0 {r:.2} L 0 {:.2} Z",
            -r, -r
        );
    }

    let term_sweep = if c > 0.0 { 0 } else { 1 };
    format!(
        "M 0 {:.2} A {r:.2} {r:.2} 0 0 1 0 {r:.2} A {rx:.2} {r:.2} 0 0 {term_sweep} 0 {:.2} Z",
        -r, -r
    )
}

fn build_moon_svg(
    mx: f64,
    my: f64,
    moon_r: f64,
    moon_phase: f64,
    limb_angle_deg: f64,
    night_factor: f64,
    sky_bg_color: &str,
) -> String {
    let illum = moon_illumination(moon_phase);
    let lit_path = build_moon_phase_path(moon_r, moon_phase);

    let glow_scale = 0.12 + 0.88 * illum;
    let outer_glow_op = 0.14 * glow_scale;
    let inner_glow_op = 0.24 * glow_scale;

    let earthshine_op = ((0.05 + 0.07 * (1.0 - illum)) * 1000.0).round_ties_even() / 1000.0;
    let rim_op = ((0.10 + 0.14 * (1.0 - illum)) * 1000.0).round_ties_even() / 1000.0;

    let lit_elements = if lit_path.is_empty() {
        String::new()
    } else {
        format!(
            r##"      <clipPath id="moon-lit-clip">
        <path d="{lit_path}"/>
      </clipPath>
      <path d="{lit_path}" fill="#f5f8ff"/>
      <g clip-path="url(#moon-lit-clip)" fill="#c9d8f0" opacity="0.22">
        <circle cx="{:.1}" cy="{:.1}" r="{:.1}"/>
        <circle cx="{:.1}" cy="{:.1}" r="{:.1}"/>
        <circle cx="{:.1}" cy="{:.1}" r="{:.1}"/>
      </g>"##,
            moon_r * 0.26,
            -moon_r * 0.22,
            moon_r * 0.22,
            -moon_r * 0.18,
            moon_r * 0.14,
            moon_r * 0.28,
            moon_r * 0.16,
            moon_r * 0.36,
            moon_r * 0.14
        )
    };

    format!(
        r##"  <g id="moon" opacity="{night_factor:.3}" transform="translate({mx:.1}, {my:.1})">
    <circle cx="0" cy="0" r="{:.1}" fill="#cfe2ff" opacity="{outer_glow_op:.3}"/>
    <circle cx="0" cy="0" r="{:.1}" fill="#dcebff" opacity="{inner_glow_op:.3}"/>
    <circle cx="0" cy="0" r="{moon_r:.1}" fill="{sky_bg_color}"/>
    <circle cx="0" cy="0" r="{moon_r:.1}" fill="#9eb8e8" opacity="{earthshine_op:.3}"/>
    <circle cx="0" cy="0" r="{:.1}" fill="none" stroke="#c8dcff" stroke-width="1.0" opacity="{rim_op:.3}"/>
    <g transform="rotate({limb_angle_deg:.1})">
{lit_elements}
    </g>
  </g>"##,
        moon_r * 2.4,
        moon_r * 1.5,
        moon_r - 0.5
    )
}

struct CelestialParams<'a> {
    sun_alt: f64,
    sun_az: f64,
    sun_x: f64,
    sun_y: f64,
    sun_r: f64,
    moon_alt: f64,
    moon_az: f64,
    moon_x: f64,
    moon_y: f64,
    moon_r: f64,
    moon_phase: f64,
    pal: &'a Palette,
    horizon_y: f64,
    sky_height: f64,
    sky_mid_stop: f64,
    phase_overridden: bool,
}

fn build_celestial_body(p: &CelestialParams<'_>) -> String {
    let mut parts = vec![r#"<g id="celestial">"#.to_string()];

    let sun_vis = clamp((p.sun_alt + 5.0) / 6.0, 0.0, 1.0);
    if sun_vis > 0.01 && p.sun_y < p.horizon_y + p.sun_r * 1.4 {
        parts.push(format!(
            r#"  <g id="sun" opacity="{sun_vis:.3}">
    <circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="{}" opacity="0.16"/>
    <circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="{}" opacity="0.28"/>
    <circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="{}" opacity="0.45"/>
    <circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="{}"/>
  </g>"#,
            p.sun_x,
            p.sun_y,
            p.sun_r * 3.1,
            p.pal.sun_glow,
            p.sun_x,
            p.sun_y,
            p.sun_r * 2.0,
            p.pal.sun_glow,
            p.sun_x,
            p.sun_y,
            p.sun_r * 1.35,
            p.pal.sun_color,
            p.sun_x,
            p.sun_y,
            p.sun_r,
            p.pal.sun_color
        ));
    }

    let night_factor = clamp((-0.5 - p.sun_alt) / 8.0, 0.0, 1.0);
    if night_factor > 0.01 {
        let (mx, my, using_fallback) =
            resolve_moon_position(p.moon_alt, p.moon_x, p.moon_y, p.moon_r);
        let limb_angle = if using_fallback || p.phase_overridden {
            if p.moon_phase.rem_euclid(1.0) < 0.5 {
                0.0
            } else {
                180.0
            }
        } else {
            moon_bright_limb_angle(p.sun_alt, p.sun_az, p.moon_alt, p.moon_az, p.moon_phase)
        };

        let sky_bg = sample_sky_color(p.pal, my, p.sky_height, p.sky_mid_stop);
        parts.push(build_moon_svg(
            mx,
            my,
            p.moon_r,
            p.moon_phase,
            limb_angle,
            night_factor,
            &sky_bg,
        ));
    }

    parts.push("</g>".to_string());
    parts.join("\n")
}

/// Format float the same way Python's `{x}` renders clean numbers (e.g. `0.35`, `0.0`).
fn fmt_py_opacity(v: f64) -> String {
    if v == 0.0 {
        "0.0".to_string()
    } else {
        format!("{v}")
    }
}

/// Render the full 1920x1080 animated pirate ship scene synchronized with Paris ephemeris.
pub fn render_scene_svg(
    dt_utc: &UtcDateTime,
    ship_x: f64,
    moon_phase_override: Option<f64>,
    bow_offset_x: f64,
) -> String {
    let (sun_alt, sun_az) = solar_position(dt_utc, PARIS_LAT, PARIS_LON);
    let (moon_alt, moon_az, real_phase) = moon_position_and_phase(dt_utc, PARIS_LAT, PARIS_LON);
    let moon_phase = moon_phase_override
        .map(|p| p.rem_euclid(1.0))
        .unwrap_or(real_phase);
    let pal = compute_palette(sun_alt);

    let horizon_y = 650.0;
    let sun_x = map_azimuth_to_x(sun_az, 180.0, 1740.0);
    let sun_y = map_altitude_to_y(sun_alt, horizon_y, 130.0, 65.0);
    let moon_x = map_azimuth_to_x(moon_az, 220.0, 1700.0);
    let moon_y = map_altitude_to_y(moon_alt, horizon_y - 30.0, 145.0, 65.0);
    let (eff_moon_x, eff_moon_y, _) = resolve_moon_position(moon_alt, moon_x, moon_y, 40.0);

    let sail_defs = build_sail_lighting_defs(&SailLightingParams {
        pal: &pal,
        sun_alt,
        sun_x,
        sun_y,
        moon_x: eff_moon_x,
        moon_y: eff_moon_y,
        moon_phase,
        sail_cx: ship_x,
        sail_cy: 595.0,
        soft_z: 220.0,
    });

    let illum = moon_illumination(moon_phase);
    let refl_x = if sun_alt > -4.0 { sun_x } else { eff_moon_x };
    let refl_opacity = if sun_alt <= -4.0 {
        ((pal.reflection_opacity * (0.15 + 0.85 * illum)) * 1000.0).round_ties_even() / 1000.0
    } else {
        pal.reflection_opacity
    };

    let scene_stars = [
        (185.0, 135.0, 12.0, StarKind::Star),
        (340.0, 240.0, 8.0, StarKind::Star),
        (510.0, 115.0, 10.0, StarKind::Star),
        (690.0, 210.0, 13.0, StarKind::Star),
        (860.0, 105.0, 8.0, StarKind::Star),
        (1090.0, 145.0, 12.0, StarKind::Star),
        (1270.0, 95.0, 10.0, StarKind::Star),
        (1465.0, 220.0, 13.0, StarKind::Star),
        (1640.0, 130.0, 11.0, StarKind::Star),
        (1785.0, 260.0, 9.0, StarKind::Star),
        (120.0, 310.0, 4.0, StarKind::Dot),
        (260.0, 180.0, 3.5, StarKind::Dot),
        (425.0, 290.0, 4.0, StarKind::Dot),
        (595.0, 170.0, 3.5, StarKind::Dot),
        (760.0, 130.0, 3.5, StarKind::Dot),
        (945.0, 185.0, 4.0, StarKind::Dot),
        (1165.0, 220.0, 3.5, StarKind::Dot),
        (1345.0, 175.0, 4.0, StarKind::Dot),
        (1555.0, 140.0, 3.5, StarKind::Dot),
        (1715.0, 195.0, 4.0, StarKind::Dot),
        (1830.0, 145.0, 3.5, StarKind::Dot),
        (230.0, 380.0, 3.0, StarKind::Dot),
        (1620.0, 355.0, 3.0, StarKind::Dot),
    ];
    let stars_svg = build_stars_group(&scene_stars, "#fff7e6", pal.star_opacity);

    let celestial_svg = build_celestial_body(&CelestialParams {
        sun_alt,
        sun_az,
        sun_x,
        sun_y,
        sun_r: 58.0,
        moon_alt,
        moon_az,
        moon_x,
        moon_y,
        moon_r: 40.0,
        moon_phase,
        pal: &pal,
        horizon_y,
        sky_height: horizon_y,
        sky_mid_stop: 0.58,
        phase_overridden: moon_phase_override.is_some(),
    });

    let ship_svg = build_pirate_ship(&pal, pal.lantern_opacity, true, bow_offset_x);

    let outline = &pal.outline;
    let water_base = &pal.water_base;
    let water_light = &pal.water_light;
    let water_dark = &pal.water_dark;
    let foam = &pal.foam;
    let water_mid = lerp_color(water_base, water_light, 0.45);

    let waves_far = build_periodic_wave(&WaveLayerParams {
        layer_id: "waves-far",
        base_y: 692.0,
        period: 480.0,
        amp: 11.0,
        phase_x: 40.0,
        fill_color: water_base,
        shadow_color: water_dark,
        foam_color: foam,
        outline_color: outline,
        stroke_width: 3.5,
        foam_thickness: 3.5,
        heave_class: "heave-far",
        scroll_class: "scroll-480",
        stroke_opacity: 0.45,
        foam_opacity: 0.35,
        streak_opacity: 0.18,
        shadow_opacity: 0.22,
        peak_ratio: 0.42,
    });
    let waves_mid_back = build_periodic_wave(&WaveLayerParams {
        layer_id: "waves-mid-back",
        base_y: 782.0,
        period: 640.0,
        amp: 14.0,
        phase_x: 290.0,
        fill_color: &water_mid,
        shadow_color: water_dark,
        foam_color: foam,
        outline_color: outline,
        stroke_width: 5.5,
        foam_thickness: 7.0,
        heave_class: "heave-mid-back",
        scroll_class: "scroll-640-slow",
        stroke_opacity: 0.85,
        foam_opacity: 0.82,
        streak_opacity: 0.42,
        shadow_opacity: 0.28,
        peak_ratio: 0.38,
    });
    let waves_mid_front = build_periodic_wave(&WaveLayerParams {
        layer_id: "waves-mid-front",
        base_y: 818.0,
        period: 640.0,
        amp: 16.0,
        phase_x: 60.0,
        fill_color: water_light,
        shadow_color: water_dark,
        foam_color: foam,
        outline_color: outline,
        stroke_width: 6.5,
        foam_thickness: 9.0,
        heave_class: "heave-mid-front",
        scroll_class: "scroll-640-fast",
        stroke_opacity: 1.0,
        foam_opacity: 0.95,
        streak_opacity: 0.58,
        shadow_opacity: 0.38,
        peak_ratio: 0.36,
    });
    let waves_front = build_periodic_wave(&WaveLayerParams {
        layer_id: "waves-front",
        base_y: 942.0,
        period: 960.0,
        amp: 34.0,
        phase_x: 420.0,
        fill_color: water_dark,
        shadow_color: outline,
        foam_color: foam,
        outline_color: outline,
        stroke_width: 7.0,
        foam_thickness: 12.0,
        heave_class: "heave-front",
        scroll_class: "scroll-960",
        stroke_opacity: 1.0,
        foam_opacity: 0.92,
        streak_opacity: 0.48,
        shadow_opacity: 0.28,
        peak_ratio: 0.35,
    });

    let title_utc = dt_utc.format_title_utc();
    let phase_txt = format!("{}, {:.0}%", moon_phase_label(moon_phase), illum * 100.0);
    let ocean_h = 1080.0 - horizon_y;
    let horizon_glow_cx = sun_x / 1920.0;
    let horizon_glow_op = fmt_py_opacity(pal.horizon_glow_opacity);
    let cloud_op = fmt_py_opacity(pal.cloud_opacity);
    let refl_op = fmt_py_opacity(refl_opacity);
    let ambient_op = fmt_py_opacity(pal.ambient_opacity);

    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1920 1080" width="1920" height="1080"
     preserveAspectRatio="xMidYMid slice" role="img" aria-label="Authentik Pirate Ship Panorama">
  <title>Authentik Pirate Scene — Paris ({title_utc}, Sun alt={sun_alt:.1}°, az={sun_az:.1}°, Lune : {phase_txt})</title>
  <defs>
    <linearGradient id="sky-grad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="{sky_top}"/>
      <stop offset="58%" stop-color="{sky_mid}"/>
      <stop offset="100%" stop-color="{sky_horizon}"/>
    </linearGradient>
    <linearGradient id="ocean-grad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="{water_base}"/>
      <stop offset="55%" stop-color="{water_dark}"/>
      <stop offset="100%" stop-color="{outline}"/>
    </linearGradient>
    <radialGradient id="horizon-glow" cx="{horizon_glow_cx:.3}" cy="1" r="0.55">
      <stop offset="0%" stop-color="{sun_glow}" stop-opacity="{horizon_glow_op}"/>
      <stop offset="100%" stop-color="{sun_glow}" stop-opacity="0"/>
    </radialGradient>
{sail_defs}
    <clipPath id="sky-clip">
      <rect x="0" y="0" width="1920" height="{horizon_y:.0}"/>
    </clipPath>
    <style>
      .ship-bob {{
        transform-box: view-box;
        transform-origin: 0px 0px;
        animation: shipBob 6.5s ease-in-out infinite;
      }}
      .flag-wave {{
        transform-box: fill-box;
        transform-origin: 0% 50%;
        animation: flagWave 2.8s ease-in-out infinite;
      }}
      .lantern-level {{
        transform-box: view-box;
        transform-origin: 0px 0px;
        animation: lanternLevel 6.5s ease-in-out infinite;
      }}
      .lantern-inertia-long {{
        transform-box: view-box;
        transform-origin: 0px 0px;
        animation: lanternInertiaLong 6.5s ease-in-out -5.3s infinite;
      }}
      .lantern-inertia-short {{
        transform-box: view-box;
        transform-origin: 0px 0px;
        animation: lanternInertiaShort 6.5s ease-in-out -5.6s infinite;
      }}
      .lantern-flicker-a {{
        animation: lanternFlicker 2.6s ease-in-out infinite;
      }}
      .lantern-flicker-b {{
        animation: lanternFlicker 3.1s ease-in-out -1.1s infinite;
      }}
      .cloud-drift-a {{ animation: cloudDrift 48s ease-in-out infinite; }}
      .cloud-drift-b {{ animation: cloudDrift 62s ease-in-out -18s infinite; }}

      .heave-far       {{ animation: heaveFar 7.0s ease-in-out infinite; }}
      .heave-mid-back  {{ animation: heaveMid 5.8s ease-in-out -1.5s infinite; }}
      .heave-mid-front {{ animation: heaveMid 4.9s ease-in-out -0.6s infinite; }}
      .heave-front     {{ animation: heaveFront 4.4s ease-in-out -2.2s infinite; }}

      .scroll-480      {{ animation: scroll480 22s linear infinite; }}
      .scroll-640-slow {{ animation: scroll640 14s linear infinite; }}
      .scroll-640-fast {{ animation: scroll640 9.0s linear infinite; }}
      .scroll-960      {{ animation: scroll960 6.8s linear infinite; }}

      .bow-heave {{
        animation: bowHeave 6.5s ease-in-out infinite;
      }}
      .bow-scroll {{
        animation: bowScroll96 1.65s linear infinite;
      }}
      .wake-flow {{
        animation: wakeHeave 4.2s ease-in-out infinite;
      }}
      .spray-pop-a {{
        transform-box: fill-box;
        transform-origin: center;
        animation: sprayArc 1.9s ease-out infinite;
      }}
      .spray-pop-b {{
        transform-box: fill-box;
        transform-origin: center;
        animation: sprayArc 2.1s ease-out -0.7s infinite;
      }}
      .spray-pop-c {{
        transform-box: fill-box;
        transform-origin: center;
        animation: sprayArc 1.75s ease-out -1.2s infinite;
      }}
      .shimmer {{ animation: shimmer 4.2s ease-in-out infinite; }}
      .star-twinkle-a {{ animation: twinkle 4.5s ease-in-out infinite; }}
      .star-twinkle-b {{ animation: twinkle 6.0s ease-in-out 1.5s infinite; }}

      @keyframes shipBob {{
        0%, 100% {{ transform: translateY(3px) rotate(-1.8deg); }}
        50%      {{ transform: translateY(-4px) rotate(1.9deg); }}
      }}
      @keyframes lanternLevel {{
        0%, 100% {{ transform: rotate(1.8deg); }}
        50%      {{ transform: rotate(-1.9deg); }}
      }}
      @keyframes lanternInertiaLong {{
        0%, 100% {{ transform: rotate(1.6deg); }}
        50%      {{ transform: rotate(-1.6deg); }}
      }}
      @keyframes lanternInertiaShort {{
        0%, 100% {{ transform: rotate(0.85deg); }}
        50%      {{ transform: rotate(-0.85deg); }}
      }}
      @keyframes lanternFlicker {{
        0%, 100% {{ opacity: 1; }}
        35%      {{ opacity: 0.78; }}
        68%      {{ opacity: 0.94; }}
        82%      {{ opacity: 0.72; }}
      }}
      @keyframes bowHeave {{
        0%, 100% {{ transform: translateY(-0.8px); }}
        30%      {{ transform: translateY(-1.8px); }}
        70%      {{ transform: translateY(1.4px); }}
      }}
      @keyframes bowScroll96 {{
        from {{ transform: translateX(0px); }}
        to   {{ transform: translateX(96px); }}
      }}
      @keyframes wakeHeave {{
        0%, 100% {{ transform: translateY(0px); opacity: 0.90; }}
        50%      {{ transform: translateY(1.2px); opacity: 1; }}
      }}
      @keyframes flagWave {{
        0%, 100% {{ transform: scaleX(1) skewY(0deg); }}
        50%      {{ transform: scaleX(0.91) skewY(-4.5deg); }}
      }}
      @keyframes cloudDrift {{
        0%, 100% {{ transform: translateX(-18px); }}
        50%      {{ transform: translateX(22px); }}
      }}
      @keyframes heaveFar   {{ 0%, 100% {{ transform: translateY(-2px); }} 50% {{ transform: translateY(3px); }} }}
      @keyframes heaveMid   {{ 0%, 100% {{ transform: translateY(-3px); }} 50% {{ transform: translateY(3px); }} }}
      @keyframes heaveFront {{ 0%, 100% {{ transform: translateY(-5px); }} 50% {{ transform: translateY(5px); }} }}
      @keyframes scroll480  {{ from {{ transform: translateX(0px); }} to {{ transform: translateX(480px); }} }}
      @keyframes scroll640  {{ from {{ transform: translateX(0px); }} to {{ transform: translateX(640px); }} }}
      @keyframes scroll960  {{ from {{ transform: translateX(0px); }} to {{ transform: translateX(960px); }} }}
      @keyframes shimmer    {{ 0%, 100% {{ opacity: 1; }} 50% {{ opacity: 0.65; }} }}
      @keyframes sprayArc {{
        0%   {{ transform: translate(0px, 2px) scale(0.55); opacity: 0; }}
        25%  {{ transform: translate(3px, -5px) scale(1.00); opacity: 0.88; }}
        65%  {{ transform: translate(12px, -6px) scale(0.80); opacity: 0.55; }}
        100% {{ transform: translate(22px, 1px) scale(0.35); opacity: 0; }}
      }}
      @keyframes twinkle {{
        0%, 100% {{ opacity: 1; }}
        50%      {{ opacity: 0.42; }}
      }}
      @media (prefers-reduced-motion: reduce) {{
        * {{ animation: none !important; }}
      }}
    </style>
  </defs>

  <!-- 1. Sky & Horizon Glow -->
  <g id="sky" clip-path="url(#sky-clip)">
    <rect x="0" y="0" width="1920" height="{horizon_y:.0}" fill="url(#sky-grad)"/>
    <rect x="0" y="0" width="1920" height="{horizon_y:.0}" fill="url(#horizon-glow)"/>
    {stars_svg}
    {celestial_svg}
    <!-- Stylized Cartoon Clouds -->
    <g id="clouds" fill="{cloud_fill}" opacity="{cloud_op}">
      <g class="cloud-drift-a">
        <path d="M 180 280 Q 210 245 255 252 Q 285 215 340 228 Q 385 218 410 255 Q 445 258 455 280 Z"/>
        <path d="M 1340 230 Q 1370 198 1418 205 Q 1455 170 1510 185 Q 1560 180 1585 212 Q 1620 214 1630 230 Z"/>
      </g>
      <g class="cloud-drift-b">
        <path d="M 650 355 Q 675 330 715 336 Q 742 308 788 320 Q 825 322 840 355 Z" opacity="0.72"/>
        <path d="M 1110 330 Q 1140 298 1190 306 Q 1225 278 1272 292 Q 1305 298 1318 330 Z" opacity="0.78"/>
      </g>
    </g>
  </g>

  <!-- 2. Ocean Base & Celestial Reflection -->
  <g id="ocean-base">
    <rect x="0" y="{horizon_y:.0}" width="1920" height="{ocean_h:.0}" fill="url(#ocean-grad)"/>
    <line x1="0" y1="{horizon_y:.0}" x2="1920" y2="{horizon_y:.0}" stroke="{outline}" stroke-width="4" opacity="0.40"/>
    <g id="water-reflection" fill="{reflection_color}" opacity="{refl_op}">
      <g class="shimmer">
        <ellipse cx="{refl_x:.1}" cy="668" rx="135" ry="6"/>
        <ellipse cx="{refl_x_p8:.1}" cy="692" rx="102" ry="5"/>
        <ellipse cx="{refl_x_m10:.1}" cy="718" rx="76" ry="4.5"/>
        <ellipse cx="{refl_x_p6:.1}" cy="744" rx="52" ry="3.8"/>
      </g>
    </g>
  </g>

  <!-- 3. Far & Mid-Back Parallax Swell -->
  {waves_far}
  {waves_mid_back}

  <!-- 4. Pirate Ship + Stern Wake + Hull-Hugging Bow Wave (waterline clipped behind waves-mid-front) -->
  <g transform="translate({ship_x:.1}, 815.3) scale(1.22)">
    <g class="ship-bob">
      <g transform="translate(0, -65)">
        {ship_svg}
      </g>
    </g>
  </g>

  <!-- 5. Foreground Parallax Swell -->
  {waves_mid_front}
  {waves_front}

  <!-- 6. Subtle Atmospheric Ambient Tint -->
  <rect id="ambient-tint" x="0" y="0" width="1920" height="1080"
        fill="{ambient_tint}" opacity="{ambient_op}" pointer-events="none"/>
</svg>
"#,
        sky_top = pal.sky_top,
        sky_mid = pal.sky_mid,
        sky_horizon = pal.sky_horizon,
        sun_glow = pal.sun_glow,
        cloud_fill = pal.cloud_fill,
        reflection_color = pal.reflection_color,
        ambient_tint = pal.ambient_tint,
        refl_x_p8 = refl_x + 8.0,
        refl_x_m10 = refl_x - 10.0,
        refl_x_p6 = refl_x + 6.0,
    )
}
