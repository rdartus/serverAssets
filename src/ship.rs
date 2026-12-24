use crate::ephemeris::moon_illumination;
use crate::palette::{clamp, lerp_color, Palette};

pub struct SailLightingParams<'a> {
    pub pal: &'a Palette,
    pub sun_alt: f64,
    pub sun_x: f64,
    pub sun_y: f64,
    pub moon_x: f64,
    pub moon_y: f64,
    pub moon_phase: f64,
    pub sail_cx: f64,
    pub sail_cy: f64,
    pub soft_z: f64,
}

/// Build cel-shaded radial gradients for main & aft sails tracking the Sun/Moon in 2D.
pub fn build_sail_lighting_defs(p: &SailLightingParams<'_>) -> String {
    let sun_weight = clamp((p.sun_alt + 5.0) / 7.0, 0.0, 1.0);
    let night_factor = clamp((-0.5 - p.sun_alt) / 8.0, 0.0, 1.0);
    let moon_illum = moon_illumination(p.moon_phase);
    let moon_weight = (1.0 - sun_weight) * night_factor * (0.15 + 0.85 * moon_illum);

    let sdx = p.sun_x - p.sail_cx;
    let sdy = (p.sun_y - p.sail_cy).min(p.soft_z * 0.15);
    let s_dist = (sdx * sdx + sdy * sdy + p.soft_z * p.soft_z).sqrt();
    let (slx, sly) = (sdx / s_dist, sdy / s_dist);

    let mdx = p.moon_x - p.sail_cx;
    let mdy = (p.moon_y - p.sail_cy).min(p.soft_z * 0.15);
    let m_dist = (mdx * mdx + mdy * mdy + p.soft_z * p.soft_z).sqrt();
    let (mlx, mly) = (mdx / m_dist, mdy / m_dist);

    let ambient_weight = 0.28;
    let wx = slx * sun_weight + mlx * moon_weight;
    let wy = sly * sun_weight + mly * moon_weight - ambient_weight;
    let total_w = sun_weight + moon_weight + ambient_weight;

    let lx = clamp(wx / total_w, -1.0, 1.0);
    let ly = clamp(wy / total_w, -1.0, 0.25);

    let directional_strength = clamp(sun_weight + moon_weight * 0.85, 0.0, 1.0);
    let low_sun_soften = if sun_weight > 0.2 {
        clamp((p.sun_alt + 2.0) / 10.0, 0.55, 1.0)
    } else {
        1.0
    };
    let contrast = clamp(
        0.30 + 0.70 * directional_strength * low_sun_soften,
        0.30,
        1.0,
    );

    let sail_light = &p.pal.sail_light;
    let sail_shade = &p.pal.sail_shade;
    let outline = &p.pal.outline;

    let main_lit = lerp_color(sail_shade, sail_light, 0.35 + 0.65 * contrast);
    let main_mid = lerp_color(sail_shade, &main_lit, 0.50);
    let main_deep = lerp_color(sail_shade, outline, 0.09 * contrast);

    let aft_occlusion = 0.14 + 0.22 * clamp(-lx, 0.0, 1.0);
    let aft_lit = lerp_color(&main_lit, sail_shade, aft_occlusion);
    let aft_mid = lerp_color(sail_shade, &aft_lit, 0.50);
    let aft_deep = lerp_color(sail_shade, outline, 0.13 * contrast);

    let cx = clamp(0.50 + lx * 0.42, 0.06, 0.94);
    let cy = clamp(0.50 + ly * 0.42, 0.06, 0.72);

    format!(
        r##"    <radialGradient id="sail-grad-main" cx="{cx:.3}" cy="{cy:.3}" r="0.80">
      <stop offset="0%" stop-color="{main_lit}"/>
      <stop offset="46%" stop-color="{main_lit}"/>
      <stop offset="55%" stop-color="{main_mid}"/>
      <stop offset="63%" stop-color="{sail_shade}"/>
      <stop offset="100%" stop-color="{main_deep}"/>
    </radialGradient>
    <radialGradient id="sail-grad-aft" cx="{cx:.3}" cy="{cy:.3}" r="0.72">
      <stop offset="0%" stop-color="{aft_lit}"/>
      <stop offset="42%" stop-color="{aft_lit}"/>
      <stop offset="52%" stop-color="{aft_mid}"/>
      <stop offset="60%" stop-color="{sail_shade}"/>
      <stop offset="100%" stop-color="{aft_deep}"/>
    </radialGradient>"##
    )
}

/// Clean vector pirate fox emblem (crossed cyan crystal swords, eyepatch, bandana).
fn build_fox_emblem(cx: f64, cy: f64, size: f64, tilt_deg: f64) -> String {
    let ink = "#091e35";
    let fur = "#fb7522";
    let fur_dark = "#e25d15";
    let white = "#ffffff";
    let white_shade = "#c8d7e6";
    let cyan_hi = "#7df8ff";
    let cyan_mid = "#27d5ee";
    let cyan_dark = "#13a7cc";
    let gold = "#ffbf24";
    let gold_hi = "#ffe375";
    let gold_dark = "#d47d09";
    let grip = "#8f3b26";
    let gem = "#e6248b";
    let bandana = "#d626a6";
    let bandana_dark = "#9e1478";
    let patch_bg = "#3b2836";
    let patch_red = "#fe212c";

    let sword_half = |mirror: bool| -> String {
        let tx = if mirror {
            r#" transform="translate(100, 0) scale(-1, 1)""#
        } else {
            ""
        };
        format!(
            r##"    <g{tx}>
      <!-- Upper cyan crystal blade -->
      <path d="M 5.5 14.2 L 19.5 17.8 L 43 40 L 34 49 L 9.2 29.2 Z"
            fill="{cyan_mid}" stroke="{ink}" stroke-width="2.7" stroke-linejoin="round"/>
      <path d="M 7.2 15.6 L 19 19 L 37 36.5 L 18 26.5 Z" fill="{cyan_hi}"/>
      <path d="M 10.2 28.4 L 18 26.5 L 39 43 L 34 47.5 Z" fill="{cyan_dark}"/>
      <path d="M 10.2 28.0 L 17.5 26.2 L 19.2 19.0 M 17.5 26.2 L 33 39"
            fill="none" stroke="#e9fdff" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round"/>

      <!-- Lower blade stub emerging behind the bandana -->
      <path d="M 30 62.5 L 38.5 70 L 28.5 78.5 L 22 71.5 Z"
            fill="{cyan_mid}" stroke="{ink}" stroke-width="2.5" stroke-linejoin="round"/>
      <path d="M 30.5 64 L 34.5 67.5 L 26 75.5 L 23.5 72 Z" fill="{cyan_hi}"/>

      <!-- Wrapped brown handle & golden pommel -->
      <path d="M 22 74 L 10.0 84.8" stroke="{ink}" stroke-width="8.2" stroke-linecap="round"/>
      <path d="M 22 74 L 10.0 84.8" stroke="{grip}" stroke-width="4.4" stroke-linecap="round"/>
      <line x1="17.8" y1="74.8" x2="20.8" y2="78.1" stroke="{ink}" stroke-width="1.5" stroke-linecap="round"/>
      <line x1="14.2" y1="78.1" x2="17.2" y2="81.4" stroke="{ink}" stroke-width="1.5" stroke-linecap="round"/>
      <circle cx="11.0" cy="84.8" r="3.6" fill="{gold}" stroke="{ink}" stroke-width="2.2"/>
      <circle cx="10.2" cy="83.9" r="1.2" fill="{gold_hi}"/>

      <!-- Golden crossguard wings & magenta gem medallion -->
      <path d="M 22.5 71 L 19.0 62.0 L 14.0 67.6 L 21.5 74 Z"
            fill="{gold}" stroke="{ink}" stroke-width="2.5" stroke-linejoin="round"/>
      <line x1="19.1" y1="64.8" x2="21.4" y2="70.8" stroke="{gold_dark}" stroke-width="1.2" stroke-linecap="round"/>
      <path d="M 25.5 75 L 34.6 80.5 L 28.5 85.4 L 23.5 77 Z"
            fill="{gold}" stroke="{ink}" stroke-width="2.5" stroke-linejoin="round"/>
      <line x1="25.8" y1="77.4" x2="31.6" y2="80.8" stroke="{gold_dark}" stroke-width="1.2" stroke-linecap="round"/>
      <circle cx="24.2" cy="74.4" r="5.0" fill="{gold}" stroke="{ink}" stroke-width="2.3"/>
      <circle cx="24.2" cy="74.4" r="2.5" fill="{gem}" stroke="{ink}" stroke-width="1.4"/>
      <circle cx="23.4" cy="73.6" r="0.85" fill="#ff9ad0"/>
    </g>"##
        )
    };

    let scale = size / 100.0;
    let sword_l = sword_half(false);
    let sword_r = sword_half(true);
    format!(
        r##"<g id="fox-emblem" transform="translate({cx:.2}, {cy:.2}) rotate({tilt_deg:.1}) scale({scale:.4}) translate(-50, -50)">
  <!-- 1. Crossed Crystal Swords -->
  <g id="fox-swords">
{sword_l}
{sword_r}
  </g>

  <!-- 2. Magenta Pirate Bandana -->
  <g id="fox-bandana">
    <path d="M 35 67 Q 50 75 65 67 C 68.5 70.5, 68 75, 65.5 78.5 Q 58 84 50 86.5 Q 42 84 34.5 78.5 C 32 75, 31.5 70.5, 35 67 Z"
          fill="{bandana}" stroke="{ink}" stroke-width="2.7" stroke-linejoin="round"/>
    <path d="M 35 67.5 Q 50 75 65 67.5 Q 67 71 65 73.5 Q 50 81.5 35 73.5 Q 33 71 35 67.5 Z"
          fill="{bandana_dark}" opacity="0.55"/>
    <path d="M 38 72.5 Q 50 77.5 62 72.5" fill="none" stroke="{ink}" stroke-width="1.8" stroke-linecap="round"/>
    <path d="M 41 79.5 Q 50 83 59 79.5" fill="none" stroke="{bandana_dark}" stroke-width="1.8" stroke-linecap="round"/>
    <path d="M 59 76.5 Q 64 74 66 71.5" fill="none" stroke="{ink}" stroke-width="1.8" stroke-linecap="round"/>
  </g>

  <!-- 3. Pirate Fox Head -->
  <g id="fox-head">
    <path d="M 29.5 18.8
             C 26.2 26.5, 25.5 37.0, 28.8 45.2
             L 23.6 50.8 L 26.8 53.6 L 23.8 55.2
             C 28.2 63.0, 38.2 68.5, 50.0 71.5
             C 61.8 68.5, 71.8 63.0, 76.2 55.2
             L 73.2 53.6 L 76.4 50.8 L 71.2 45.2
             C 74.5 37.0, 73.8 26.5, 70.5 18.8
             C 65.5 20.5, 59.5 25.5, 56.2 29.8
             L 56.8 24.5 C 51.8 26.5, 47.2 28.5, 44.5 30.8
             C 40.5 25.8, 34.8 20.8, 29.5 18.8 Z"
          fill="{fur}" stroke="{ink}" stroke-width="2.7" stroke-linejoin="round"/>
    <path d="M 26.2 52.8 Q 37 56.5 50 56.5 Q 63 56.5 73.8 52.8 L 76.0 50.8 L 71.0 46.5 Q 63 54 50 54 Q 37 54 29 46.5 L 24.0 50.8 Z"
          fill="{fur_dark}" opacity="0.55"/>

    <!-- White inner ears -->
    <path d="M 30.8 23.5 C 28.8 29.0, 29.0 36.2, 31.8 41.2 L 34.2 37.2 L 36.4 38.2 L 34.0 33.4 L 38.5 33.8 C 36.8 29.4, 34.0 25.6, 30.8 23.5 Z"
          fill="{white}"/>
    <path d="M 30.8 24.5 C 33.2 27.2, 35.6 30.8, 37.2 33.6 L 34.0 33.4 L 35.2 36.0 C 33.4 32.0, 32.2 28.0, 30.8 24.5 Z"
          fill="{white_shade}"/>
    <path d="M 31.8 41.2 L 34.2 37.2 L 36.4 38.2 L 34.0 33.4 L 38.5 33.8 C 36.8 29.4, 34.0 25.6, 30.8 23.5"
          fill="none" stroke="{ink}" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>

    <path d="M 69.2 23.5 C 71.2 29.0, 71.0 36.2, 68.2 41.2 L 65.8 37.2 L 63.6 38.2 L 66.0 33.4 L 61.5 33.8 C 63.2 29.4, 66.0 25.6, 69.2 23.5 Z"
          fill="{white}"/>
    <path d="M 69.2 24.5 C 66.8 27.2, 64.4 30.8, 62.8 33.6 L 66.0 33.4 L 64.8 36.0 C 66.6 32.0, 67.8 28.0, 69.2 24.5 Z"
          fill="{white_shade}"/>
    <path d="M 68.2 41.2 L 65.8 37.2 L 63.6 38.2 L 66.0 33.4 L 61.5 33.8 C 63.2 29.4, 66.0 25.6, 69.2 23.5"
          fill="none" stroke="{ink}" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>

    <!-- White cheeks & chin -->
    <path d="M 26.2 53.0 Q 37.5 56.5 46.5 55.2 Q 50.0 52.8 53.5 55.2 Q 62.5 56.5 73.8 53.0
             L 76.2 55.2 C 71.8 63.0, 61.8 68.5, 50.0 71.5 C 38.2 68.5, 28.2 63.0, 23.8 55.2 Z"
          fill="{white}"/>
    <path d="M 29.5 60.5 C 35.5 65.5, 42.5 68.5, 50.0 70.6 C 57.5 68.5, 64.5 65.5, 70.5 60.5
             C 64.5 64.2, 57.5 66.8, 50.0 67.8 C 42.5 66.8, 35.5 64.2, 29.5 60.5 Z"
          fill="{white_shade}"/>

    <!-- Re-stroke clean head perimeter -->
    <path d="M 29.5 18.8
             C 26.2 26.5, 25.5 37.0, 28.8 45.2
             L 23.6 50.8 L 26.8 53.6 L 23.8 55.2
             C 28.2 63.0, 38.2 68.5, 50.0 71.5
             C 61.8 68.5, 71.8 63.0, 76.2 55.2
             L 73.2 53.6 L 76.4 50.8 L 71.2 45.2
             C 74.5 37.0, 73.8 26.5, 70.5 18.8
             C 65.5 20.5, 59.5 25.5, 56.2 29.8
             L 56.8 24.5 C 51.8 26.5, 47.2 28.5, 44.5 30.8
             C 40.5 25.8, 34.8 20.8, 29.5 18.8 Z"
          fill="none" stroke="{ink}" stroke-width="2.7" stroke-linejoin="round"/>

    <!-- Forehead tuft -->
    <path d="M 44.0 31.8 C 44.5 28.2, 50.5 26.5, 56.8 24.5 C 56.4 27.6, 55.6 29.6, 54.8 30.8
             C 57.5 30.6, 60.4 30.4, 62.6 30.2 C 61.2 33.4, 59.4 35.4, 57.5 36.8
             C 59.6 37.4, 61.4 38.4, 62.4 39.2 C 58.6 41.2, 55.2 41.2, 52.4 39.8
             C 52.6 41.6, 53.0 43.0, 53.6 44.2 C 50.4 43.2, 47.4 41.0, 45.5 38.4"
          fill="{fur}" stroke="{ink}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>

    <!-- Left eye, nose & smile -->
    <ellipse cx="40.6" cy="49.2" rx="3.1" ry="4.5" fill="{ink}"/>
    <circle cx="41.4" cy="47.5" r="1.25" fill="{white}"/>
    <path d="M 46.5 53.6 C 46.5 51.8, 53.5 51.8, 53.5 53.6 C 53.5 55.6, 51.4 57.2, 50.0 57.2 C 48.6 57.2, 46.5 55.6, 46.5 53.6 Z"
          fill="{ink}"/>
    <ellipse cx="50.0" cy="53.4" rx="1.7" ry="0.8" fill="#8b422d"/>
    <path d="M 50.0 56.8 L 50.0 59.5 M 44.5 58.6 C 45.4 61.5, 49.4 61.5, 50.0 59.2 C 50.6 61.5, 54.6 61.5, 55.5 58.6"
          fill="none" stroke="{ink}" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>

    <!-- Pirate eyepatch & red symbol -->
    <path d="M 33.8 37.2 Q 46.5 39.8 56.5 45.2 M 69.8 47.2 L 74.0 46.2"
          fill="none" stroke="{ink}" stroke-width="2.5" stroke-linecap="round"/>
    <path d="M 56.2 44.5 C 59.8 42.8, 66.5 43.4, 70.0 46.4 C 71.2 51.5, 67.2 55.6, 62.5 55.4 C 57.6 55.2, 55.0 50.2, 56.2 44.5 Z"
          fill="{patch_bg}" stroke="{ink}" stroke-width="2.3" stroke-linejoin="round"/>
    <g stroke="{patch_red}" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round" fill="none">
      <line x1="59.0" y1="49.5" x2="66.5" y2="49.5"/>
      <path d="M 61.0 49.4 L 61.0 47.8 L 62.8 46.6 M 61.0 45.6 L 64.5 48.0 L 66.4 46.6 M 64.5 48.0 L 64.5 49.4"/>
      <path d="M 59.1 52.0 L 61.0 50.8 L 61.0 53.2 M 64.5 50.8 L 64.5 53.2"/>
    </g>
  </g>
</g>"##
    )
}

/// Trailing stern wake with a left-to-right scrolling foam ribbon behind the hull.
fn build_ship_wake_stern(foam_color: &str, outline_color: &str) -> String {
    let period = 96.0;
    let start_u = 4.0;
    let mut ribbon_cmds = vec![format!("M {start_u:.1} 66.0")];
    let mut top_cmds = vec![format!("M {start_u:.1} 60.0")];
    let mut streak_paths = Vec::with_capacity(4);

    let mut u0 = start_u;
    for _ in 0..4 {
        let u_mid = u0 + 0.42 * period;
        let u1 = u0 + period;
        ribbon_cmds.push(format!(
            "C {:.1} 66.0, {:.1} 57.5, {:.1} 57.5 C {:.1} 57.5, {:.1} 66.0, {:.1} 66.0",
            u0 + 0.16 * period,
            u_mid - 0.14 * period,
            u_mid,
            u_mid + 0.18 * period,
            u1 - 0.18 * period,
            u1
        ));
        top_cmds.push(format!(
            "C {:.1} 60.5, {:.1} 54.5, {:.1} 54.5 C {:.1} 54.5, {:.1} 60.5, {:.1} 60.5",
            u0 + 0.18 * period,
            u_mid - 0.14 * period,
            u_mid,
            u_mid + 0.20 * period,
            u1 - 0.20 * period,
            u1
        ));
        streak_paths.push(format!(
            r#"<path d="M {:.1} 65.5 Q {:.1} 62.0 {:.1} 65.0" fill="none" stroke="{foam_color}" stroke-width="2.6" stroke-linecap="round" opacity="0.65"/>"#,
            u_mid - 8.0,
            u_mid + 16.0,
            u_mid + 42.0
        ));
        u0 = u1;
    }

    let end_u = u0;
    let ribbon_d = format!(
        "{} L {end_u:.1} 78.0 L {start_u:.1} 78.0 Z",
        ribbon_cmds.join(" ")
    );
    let top_d = top_cmds.join(" ");
    let streaks = streak_paths.join(" ");

    format!(
        r##"<g id="ship-wake-stern" class="wake-flow">
  <linearGradient id="stern-fade-grad" gradientUnits="userSpaceOnUse" x1="100" y1="0" x2="288" y2="0">
    <stop offset="0%" stop-color="#ffffff" stop-opacity="1"/>
    <stop offset="62%" stop-color="#ffffff" stop-opacity="0.92"/>
    <stop offset="100%" stop-color="#ffffff" stop-opacity="0"/>
  </linearGradient>
  <mask id="stern-wake-mask" maskUnits="userSpaceOnUse" x="96" y="48" width="200" height="34">
    <path d="M 100 54 C 154 50, 224 52, 286 56 L 286 78 L 98 78 Z" fill="url(#stern-fade-grad)"/>
  </mask>
  <g mask="url(#stern-wake-mask)">
    <g class="bow-scroll">
      <path d="{ribbon_d}" fill="{foam_color}" opacity="0.72"/>
      <path d="{top_d}" fill="none" stroke="{foam_color}" stroke-width="3.2" stroke-linecap="round" opacity="0.55"/>
      <path d="{top_d}" fill="none" stroke="{outline_color}" stroke-width="2.0" stroke-linecap="round" opacity="0.30"/>
      {streaks}
    </g>
  </g>
</g>"##
    )
}

fn catmull_rom_segments(pts: &[(f64, f64)]) -> String {
    let n = pts.len();
    let mut cmds = Vec::with_capacity(n.saturating_sub(1));
    for i in 0..n.saturating_sub(1) {
        let p0 = if i > 0 { pts[i - 1] } else { pts[0] };
        let p1 = pts[i];
        let p2 = pts[i + 1];
        let p3 = if i + 2 < n { pts[i + 2] } else { pts[n - 1] };
        let c1x = p1.0 + (p2.0 - p0.0) / 6.0;
        let c1y = p1.1 + (p2.1 - p0.1) / 6.0;
        let c2x = p2.0 - (p3.0 - p1.0) / 6.0;
        let c2y = p2.1 - (p3.1 - p1.1) / 6.0;
        cmds.push(format!(
            "C {c1x:.2} {c1y:.2}, {c2x:.2} {c2y:.2}, {:.2} {:.2}",
            p2.0, p2.1
        ));
    }
    cmds.join(" ")
}

fn teardrop_spine_y(x: f64) -> f64 {
    let y_line = 61.0 + 0.140 * (x + 46.0);
    let bulb = -11.8 * (-((x + 83.0) / 16.5).powi(2)).exp();
    let front_drop = 30.0 * ((-87.0 - x) / 31.0).max(0.0).powf(2.2);
    y_line + bulb + front_drop
}

/// Seamless single-path teardrop bow wave animated with a continuous left-to-right traveling swell.
fn build_ship_bow_wave(
    water_light: &str,
    water_dark: &str,
    foam_color: &str,
    outline_color: &str,
    offset_x: f64,
) -> String {
    let period = 96.0;
    let x_start = -118.0;
    let x_end = 74.0;
    let num_samples = 19usize;
    let num_frames = 12usize;
    let bottom_y = 90.0;

    let xs: Vec<f64> = (0..num_samples)
        .map(|i| x_start + (x_end - x_start) * i as f64 / (num_samples - 1) as f64)
        .collect();

    let mut body_frames = Vec::with_capacity(num_frames + 1);
    let mut shadow_frames = Vec::with_capacity(num_frames + 1);
    let mut foam_frames = Vec::with_capacity(num_frames + 1);
    let mut outline_frames = Vec::with_capacity(num_frames + 1);

    for frame_idx in 0..=num_frames {
        let phi = 2.0 * std::f64::consts::PI * (frame_idx % num_frames) as f64 / num_frames as f64;
        let mut top_pts = Vec::with_capacity(num_samples);
        let mut foam_bot_pts = Vec::with_capacity(num_samples);
        let mut shadow_pts = Vec::with_capacity(num_samples);

        for &x in &xs {
            let base_y = teardrop_spine_y(x);
            let bulb_w = (-((x + 82.0) / 26.0).powi(2)).exp();
            let amp = 2.0 + 1.1 * (-((x + 80.0) / 34.0).powi(2)).exp();

            let theta = 2.0 * std::f64::consts::PI * (x - x_start) / period - phi;
            let wave = -theta.cos() - 0.16 * (2.0 * theta).sin();

            let y_top = base_y + amp * wave;
            let foam_thick = (4.0 + 3.2 * bulb_w) - (1.0 + 0.9 * bulb_w) * wave;
            let y_foam = y_top + foam_thick;
            let y_shadow = y_foam + 5.2 + 1.4 * bulb_w;

            top_pts.push((x, y_top));
            foam_bot_pts.push((x, y_foam));
            shadow_pts.push((x, y_shadow));
        }

        let top_open = format!(
            "M {:.2} {:.2} {}",
            top_pts[0].0,
            top_pts[0].1,
            catmull_rom_segments(&top_pts)
        );
        let body_d =
            format!("{top_open} L {x_end:.1} {bottom_y:.1} L {x_start:.1} {bottom_y:.1} Z");

        let sh_open = format!(
            "M {:.2} {:.2} {}",
            shadow_pts[0].0,
            shadow_pts[0].1,
            catmull_rom_segments(&shadow_pts)
        );
        let shadow_d =
            format!("{sh_open} L {x_end:.1} {bottom_y:.1} L {x_start:.1} {bottom_y:.1} Z");

        foam_bot_pts.reverse();
        let foam_d = format!(
            "{top_open} L {:.2} {:.2} {} Z",
            foam_bot_pts[0].0,
            foam_bot_pts[0].1,
            catmull_rom_segments(&foam_bot_pts)
        );

        body_frames.push(body_d);
        shadow_frames.push(shadow_d);
        foam_frames.push(foam_d);
        outline_frames.push(top_open);
    }

    let inner_pts: Vec<(f64, f64)> = xs.iter().map(|&x| (x, teardrop_spine_y(x) + 6.0)).collect();
    let inner_clip_d = format!(
        "M {:.2} {:.2} {} L {x_end:.1} {bottom_y:.1} L {x_start:.1} {bottom_y:.1} Z",
        inner_pts[0].0,
        inner_pts[0].1,
        catmull_rom_segments(&inner_pts)
    );

    let mut streak_items = Vec::with_capacity(12);
    let mut u0 = -240.0;
    for _ in 0..4 {
        let sx1 = u0 + 14.0;
        let sx2 = u0 + 44.0;
        streak_items.push(format!(
            r#"<path d="M {sx1:.1} 61.5 Q {:.1} 63.6 {sx2:.1} 61.8" fill="none" stroke="{foam_color}" stroke-width="2.2" stroke-linecap="round" opacity="0.65"/>"#,
            (sx1 + sx2) * 0.5
        ));
        streak_items.push(format!(
            r#"<circle cx="{:.1}" cy="60.4" r="1.9" fill="{foam_color}" opacity="0.70"/>"#,
            u0 + 58.0
        ));
        streak_items.push(format!(
            r#"<circle cx="{:.1}" cy="64.0" r="1.5" fill="{foam_color}" opacity="0.55"/>"#,
            u0 + 82.0
        ));
        u0 += period;
    }

    let body0 = &body_frames[0];
    let shadow0 = &shadow_frames[0];
    let foam0 = &foam_frames[0];
    let outline0 = &outline_frames[0];
    let body_vals = body_frames.join(";");
    let shadow_vals = shadow_frames.join(";");
    let foam_vals = foam_frames.join(";");
    let outline_vals = outline_frames.join(";");
    let streaks = streak_items.join(" ");

    format!(
        r##"<g id="ship-bow-wave" transform="translate({offset_x:.1}, 0)">
  <defs>
    <clipPath id="bow-inner-clip">
      <path d="{inner_clip_d}"/>
    </clipPath>
  </defs>
  <g class="bow-heave">
    <!-- 1. Seamless teardrop water body -->
    <path d="{body0}" fill="{water_light}">
      <animate attributeName="d" dur="1.65s" repeatCount="indefinite" values="{body_vals}"/>
    </path>
    <!-- 2. Seamless internal depth shading -->
    <path d="{shadow0}" fill="{water_dark}" opacity="0.24">
      <animate attributeName="d" dur="1.65s" repeatCount="indefinite" values="{shadow_vals}"/>
    </path>
    <!-- 3. Scrolling foam streaks & bubbles tucked smoothly beneath the foam cap -->
    <g clip-path="url(#bow-inner-clip)">
      <g transform="translate(-83, 56) rotate(8.5) translate(83, -56)">
        <g class="bow-scroll">
          {streaks}
        </g>
      </g>
    </g>
    <!-- 4. Seamless animated white foam cap (lush on bulb, refined on tail) -->
    <path d="{foam0}" fill="{foam_color}" opacity="0.95">
      <animate attributeName="d" dur="1.65s" repeatCount="indefinite" values="{foam_vals}"/>
    </path>
    <!-- 5. Single unbroken crisp cartoon outline -->
    <path d="{outline0}" fill="none" stroke="{outline_color}" stroke-width="4.2"
          stroke-linecap="round" stroke-linejoin="round">
      <animate attributeName="d" dur="1.65s" repeatCount="indefinite" values="{outline_vals}"/>
    </path>
  </g>
  <!-- Bow spray droplets launching off the hull-water contact bulb -->
  <circle class="spray-pop-a" cx="-104" cy="52" r="2.3" fill="{foam_color}"/>
  <circle class="spray-pop-b" cx="-96" cy="42" r="2.0" fill="{foam_color}"/>
  <circle class="spray-pop-c" cx="-108" cy="60" r="1.8" fill="{foam_color}"/>
  <circle class="spray-pop-a" cx="-86" cy="39" r="1.7" fill="{foam_color}"/>
</g>"##
    )
}

struct LanternSpec {
    x: f64,
    y: f64,
    rope_len: f64,
    scale: f64,
    flicker_cls: &'static str,
    inertia_cls: &'static str,
    bracket_dx: f64,
    include_halo: bool,
    include_body: bool,
}

fn render_hanging_lantern(
    spec: &LanternSpec,
    ink: &str,
    iron_dark: &str,
    lantern_glow: &str,
    lantern_op: f64,
    night_lantern_op: f64,
) -> String {
    let body_y = spec.rope_len;
    let glow_cy = body_y + 6.5 * spec.scale;
    let bracket_svg = if spec.include_body && spec.bracket_dx.abs() > 0.1 {
        format!(
            r#"<path d="M {:.1},0 L 0,0 M {:.1},3.2 L {:.1},0" fill="none" stroke="{ink}" stroke-width="2.0" stroke-linecap="round" stroke-linejoin="round"/>"#,
            spec.bracket_dx,
            spec.bracket_dx,
            spec.bracket_dx * 0.35
        )
    } else {
        String::new()
    };

    let mut inner_parts = Vec::new();
    if spec.include_halo {
        inner_parts.push(format!(
            r#"<circle class="{}" cx="0" cy="{glow_cy:.1}" r="{:.1}" fill="{lantern_glow}" fill-opacity="{:.3}" stroke="none"/>"#,
            spec.flicker_cls,
            15.0 * spec.scale,
            0.38 * night_lantern_op
        ));
        inner_parts.push(format!(
            r#"<circle class="{}" cx="0" cy="{glow_cy:.1}" r="{:.1}" fill="{lantern_glow}" fill-opacity="{:.3}" stroke="none"/>"#,
            spec.flicker_cls,
            8.0 * spec.scale,
            0.56 * night_lantern_op
        ));
    }
    if spec.include_body {
        inner_parts.push(format!(
            r#"<line x1="0" y1="0" x2="0" y2="{body_y:.1}" stroke="{ink}" stroke-width="1.6" stroke-linecap="round"/>"#
        ));
        inner_parts.push(format!(
            r##"<g transform="translate(0, {body_y:.1}) scale({:.2})" stroke="{ink}" stroke-linejoin="round" stroke-linecap="round">
            <!-- Corps vitré trapézoïdal (évasé en haut comme le fanal de poupe) -->
            <polygon points="-5.0,1.8 5.0,1.8 3.9,11.2 -3.9,11.2" fill="#463E33" stroke-width="1.9"/>
            <polygon points="-5.0,1.8 5.0,1.8 3.9,11.2 -3.9,11.2" fill="{lantern_glow}" fill-opacity="{lantern_op:.3}" stroke="none"/>
            <line x1="0" y1="1.8" x2="0" y2="11.2" stroke-width="1.3"/>
            <polygon points="-5.0,1.8 5.0,1.8 3.9,11.2 -3.9,11.2" fill="none" stroke-width="1.9"/>
            <!-- Chapeau & socle en métal identique au fanal de poupe (iron_dark) -->
            <path d="M -6.4,1.8 L 0,-3.4 L 6.4,1.8 Z" fill="{iron_dark}" stroke-width="1.9"/>
            <rect x="-4.5" y="11.2" width="9.0" height="2.8" rx="0.9" fill="{iron_dark}" stroke-width="1.8"/>
          </g>"##,
            spec.scale
        ));
    }

    let inner_svg = inner_parts.join("\n          ");
    format!(
        r#"    <g transform="translate({:.1}, {:.1})">
      {bracket_svg}
      <g class="lantern-level">
        <g class="{}">
          {inner_svg}
        </g>
      </g>
    </g>"#,
        spec.x, spec.y, spec.inertia_cls
    )
}

struct ShroudQuad {
    x_tl: f64,
    y_tl: f64,
    x_tr: f64,
    y_tr: f64,
    x_bl: f64,
    y_bl: f64,
    x_br: f64,
    y_br: f64,
    strands: usize,
    rungs: usize,
}

fn shroud_ladder(q: &ShroudQuad, hull: &str, ink: &str, deadeyes: bool) -> String {
    let mut parts = Vec::new();
    let denom_s = (q.strands.saturating_sub(1)).max(1) as f64;
    for s in 0..q.strands {
        let u = s as f64 / denom_s;
        let xb = q.x_bl + (q.x_br - q.x_bl) * u;
        let yb = q.y_bl + (q.y_br - q.y_bl) * u;
        let xt = q.x_tl + (q.x_tr - q.x_tl) * u;
        let yt = q.y_tl + (q.y_tr - q.y_tl) * u;
        parts.push(format!(
            r#"<line x1="{xb:.1}" y1="{yb:.1}" x2="{xt:.1}" y2="{yt:.1}"/>"#
        ));
    }
    for i in 1..q.rungs {
        let t = i as f64 / q.rungs as f64;
        let lx = q.x_bl + (q.x_tl - q.x_bl) * t;
        let ly = q.y_bl + (q.y_tl - q.y_bl) * t;
        let rx = q.x_br + (q.x_tr - q.x_br) * t;
        let ry = q.y_br + (q.y_tr - q.y_br) * t;
        parts.push(format!(
            r#"<line x1="{lx:.1}" y1="{ly:.1}" x2="{rx:.1}" y2="{ry:.1}"/>"#
        ));
    }
    if deadeyes {
        for s in 0..q.strands {
            let u = s as f64 / denom_s;
            let dx = q.x_bl + (q.x_br - q.x_bl) * u;
            let dy = q.y_bl + (q.y_br - q.y_bl) * u;
            parts.push(format!(
                r#"<ellipse cx="{dx:.1}" cy="{dy:.1}" rx="2.3" ry="3.0" fill="{hull}" stroke="{ink}" stroke-width="1.8"/>"#
            ));
        }
    }
    parts.join("\n      ")
}

fn near_shroud_channel(q: &ShroudQuad, rung_stop_t: f64, hull: &str, ink: &str) -> String {
    let mut parts = Vec::new();
    let denom_s = (q.strands.saturating_sub(1)).max(1) as f64;
    let denom_r = (q.rungs.saturating_sub(1)).max(1) as f64;

    parts.push(format!(
        r#"<g fill="none" stroke="{ink}" stroke-width="1.9" stroke-linecap="round">"#
    ));
    for s in 0..q.strands {
        let u = s as f64 / denom_s;
        let xt = q.x_tl + (q.x_tr - q.x_tl) * u;
        let yt = q.y_tl + (q.y_tr - q.y_tl) * u;
        let xb = q.x_bl + (q.x_br - q.x_bl) * u;
        let yb = q.y_bl + (q.y_br - q.y_bl) * u;
        parts.push(format!(
            r#"<line x1="{xt:.1}" y1="{yt:.1}" x2="{xb:.1}" y2="{yb:.1}"/>"#
        ));
    }
    parts.push("</g>".to_string());

    parts.push(format!(
        r#"<g fill="none" stroke="{ink}" stroke-width="1.5" stroke-linecap="round">"#
    ));
    for i in 0..q.rungs {
        let t = rung_stop_t + (0.94 - rung_stop_t) * (i as f64 / denom_r);
        let lx = q.x_bl + (q.x_tl - q.x_bl) * t;
        let ly = q.y_bl + (q.y_tl - q.y_bl) * t;
        let rx = q.x_br + (q.x_tr - q.x_br) * t;
        let ry = q.y_br + (q.y_tr - q.y_br) * t;
        let mx = (lx + rx) / 2.0;
        let my = (ly + ry) / 2.0 + 1.0;
        parts.push(format!(
            r#"<path d="M {lx:.1},{ly:.1} Q {mx:.1},{my:.1} {rx:.1},{ry:.1}"/>"#
        ));
    }
    parts.push("</g>".to_string());

    let lanyard_h = 6.2;
    let plank_h = 3.8;
    let cadene_h = 4.4;
    let dx_dir = q.x_br - q.x_bl;
    let dy_dir = q.y_br - q.y_bl;
    let pad_x = 5.6;
    let pad_y = pad_x * (dy_dir / dx_dir.abs().max(1.0));
    let (px0, py0) = (q.x_bl - pad_x, q.y_bl + lanyard_h - pad_y);
    let (px1, py1) = (q.x_br + pad_x, q.y_br + lanyard_h + pad_y);

    parts.push(format!(
        r#"<g stroke="{ink}" stroke-width="2.0" stroke-linecap="round" stroke-linejoin="round">"#
    ));
    for s in 0..q.strands {
        let u = s as f64 / denom_s;
        let cx = q.x_bl + (q.x_br - q.x_bl) * u;
        let cy = q.y_bl + (q.y_br - q.y_bl) * u + lanyard_h + plank_h;
        parts.push(format!(
            r#"<line x1="{cx:.1}" y1="{:.1}" x2="{cx:.1}" y2="{:.1}" stroke="{ink}" stroke-width="2.6"/>"#,
            cy - 0.5,
            cy + cadene_h
        ));
        parts.push(format!(
            r#"<line x1="{cx:.1}" y1="{:.1}" x2="{cx:.1}" y2="{:.1}" stroke="{hull}" stroke-width="0.9"/>"#,
            cy - 0.5,
            cy + cadene_h
        ));
    }
    parts.push(format!(
        r#"<path d="M {px0:.1},{py0:.1} L {px1:.1},{py1:.1} A {:.1},{:.1} 0 0,1 {px1:.1},{:.1} L {px0:.1},{:.1} A {:.1},{:.1} 0 0,1 {px0:.1},{py0:.1} Z" fill="{hull}" stroke="{ink}" stroke-width="2.2"/>"#,
        plank_h / 2.0,
        plank_h / 2.0,
        py1 + plank_h,
        py0 + plank_h,
        plank_h / 2.0,
        plank_h / 2.0
    ));
    for s in 0..q.strands {
        let u = s as f64 / denom_s;
        let cx = q.x_bl + (q.x_br - q.x_bl) * u;
        let cy_top = q.y_bl + (q.y_br - q.y_bl) * u;
        let cy_bot = cy_top + lanyard_h;
        parts.push(format!(
            r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{ink}" stroke-width="1.5"/>"#,
            cx - 1.2,
            cy_top + 1.8,
            cx - 1.2,
            cy_bot - 0.8
        ));
        parts.push(format!(
            r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{ink}" stroke-width="1.5"/>"#,
            cx + 1.2,
            cy_top + 1.8,
            cx + 1.2,
            cy_bot - 0.8
        ));
        parts.push(format!(
            r#"<circle cx="{cx:.1}" cy="{:.1}" r="2.0" fill="{hull}" stroke="{ink}" stroke-width="1.7"/>"#,
            cy_bot - 1.0
        ));
        parts.push(format!(
            r#"<ellipse cx="{cx:.1}" cy="{cy_top:.1}" rx="2.3" ry="2.8" fill="{hull}" stroke="{ink}" stroke-width="1.9"/>"#
        ));
    }
    parts.push("</g>".to_string());
    parts.join("\n      ")
}

fn turned_baluster(cx: f64, y_bot: f64, height: f64, half_w: f64, hull: &str, ink: &str) -> String {
    let y_top = y_bot - height;
    let y1 = y_top + height * 0.22;
    let y2 = y_bot - height * 0.28;
    let nw = half_w * 0.52;
    format!(
        r#"<path d="M {:.1},{y_top:.1} L {:.1},{y_top:.1} C {:.1},{y1:.1} {:.1},{y1:.1} {:.1},{y2:.1} C {:.1},{:.1} {:.1},{y_bot:.1} {:.1},{y_bot:.1} L {:.1},{y_bot:.1} C {:.1},{y_bot:.1} {:.1},{:.1} {:.1},{y2:.1} C {:.1},{y1:.1} {:.1},{y1:.1} {:.1},{y_top:.1} Z" fill="{hull}" stroke="{ink}" stroke-width="1.8" stroke-linejoin="round"/>"#,
        cx - nw,
        cx + nw,
        cx + nw,
        cx + half_w,
        cx + half_w,
        cx + half_w,
        y_bot - 1.2,
        cx + nw,
        cx + nw,
        cx - nw,
        cx - nw,
        cx - half_w,
        y_bot - 1.2,
        cx - half_w,
        cx - half_w,
        cx - nw,
        cx - nw
    )
}

fn bowsprit_hoop(t: f64, half_len: f64, iron: &str, ink: &str) -> String {
    let (x0, y0, r0) = (-158.0_f64, 6.0_f64, 6.5_f64);
    let (x1, y1, r1) = (-288.0_f64, -68.0_f64, 3.1_f64);
    let (dx, dy) = (x1 - x0, y1 - y0);
    let length = (dx * dx + dy * dy).sqrt();
    let (ux, uy) = (dx / length, dy / length);
    let (nx, ny) = (-uy, ux);
    let ta = (t - half_len / length).max(0.0);
    let tb = (t + half_len / length).min(1.0);
    let ra = r0 + (r1 - r0) * ta + 0.4;
    let rb = r0 + (r1 - r0) * tb + 0.4;
    let (xa, ya) = (x0 + dx * ta, y0 + dy * ta);
    let (xb, yb) = (x0 + dx * tb, y0 + dy * tb);
    let p1 = (xa + nx * ra, ya + ny * ra);
    let p2 = (xb + nx * rb, yb + ny * rb);
    let p3 = (xb - nx * rb, yb - ny * rb);
    let p4 = (xa - nx * ra, ya - ny * ra);
    format!(
        r#"<polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="{iron}" stroke="{ink}" stroke-width="2.4" stroke-linejoin="round"/>"#,
        p1.0, p1.1, p2.0, p2.1, p3.0, p3.1, p4.0, p4.1
    )
}

struct BalusterRunSpec {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    count: usize,
    height: f64,
    post_w: f64,
    mid_bar: bool,
}

fn baluster_run(spec: &BalusterRunSpec, hull: &str, ink: &str) -> String {
    let mut parts = Vec::new();
    if spec.mid_bar {
        let ym0 = spec.y0 - spec.height * 0.48;
        let ym1 = spec.y1 - spec.height * 0.48;
        parts.push(format!(
            r#"<line x1="{:.1}" y1="{ym0:.1}" x2="{:.1}" y2="{ym1:.1}" stroke="{ink}" stroke-width="2.4"/>"#,
            spec.x0, spec.x1
        ));
    }
    let denom = (spec.count.saturating_sub(1)).max(1) as f64;
    for i in 0..spec.count {
        let t = i as f64 / denom;
        let px = spec.x0 + (spec.x1 - spec.x0) * t;
        let py = spec.y0 + (spec.y1 - spec.y0) * t;
        parts.push(format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="{hull}" stroke="{ink}" stroke-width="1.9"/>"#,
            px - spec.post_w / 2.0,
            py - spec.height,
            spec.post_w,
            spec.height
        ));
    }
    parts.join("\n      ")
}

fn cannon_port(
    cx: f64,
    cy: f64,
    hull: &str,
    hull_dark: &str,
    iron: &str,
    iron_dark: &str,
    ink: &str,
) -> String {
    format!(
        r#"<g><path d="M {:.1},{:.1} L {:.1},{:.1} L {:.1},{:.1} L {:.1},{:.1} Z" fill="{hull}" stroke="{ink}" stroke-width="2.4" stroke-linejoin="round"/><rect x="{:.1}" y="{:.1}" width="16.0" height="13.8" rx="1.5" fill="{hull_dark}" stroke="{ink}" stroke-width="2.6"/><circle cx="{:.1}" cy="{:.1}" r="5.1" fill="{iron_dark}" stroke="{ink}" stroke-width="2.2"/><circle cx="{:.1}" cy="{:.1}" r="2.3" fill="{ink}" stroke="{iron}" stroke-width="1.0"/></g>"#,
        cx - 8.5,
        cy - 6.8,
        cx + 8.5,
        cy - 6.8,
        cx + 11.0,
        cy - 13.0,
        cx - 6.0,
        cy - 13.0,
        cx - 8.0,
        cy - 6.8,
        cx - 0.5,
        cy + 0.5,
        cx + 1.0,
        cy + 0.5
    )
}

struct SternWindowSpec {
    cx: f64,
    cy: f64,
    w: f64,
    h: f64,
    tilt: f64,
}

fn stern_window(s: &SternWindowSpec, ink: &str, lantern_glow: &str, lantern_op: f64) -> String {
    let hw = s.w / 2.0;
    let hh = s.h / 2.0;
    let arch_d = format!(
        "M {:.1},{hh:.1} L {:.1},{:.1} A {hw:.1},{hw:.1} 0 0,1 {hw:.1},{:.1} L {hw:.1},{hh:.1} Z",
        -hw,
        -hw,
        -hh * 0.25,
        -hh * 0.25
    );
    format!(
        r##"<g transform="translate({:.1},{:.1}) skewY({:.1})"><path d="{arch_d}" fill="#3A332A" stroke="{ink}" stroke-width="2.6" stroke-linejoin="round"/><path d="{arch_d}" fill="{lantern_glow}" fill-opacity="{lantern_op:.3}" stroke="none"/><line x1="0" y1="{:.1}" x2="0" y2="{hh:.1}" stroke="{ink}" stroke-width="2.0"/><line x1="{:.1}" y1="{:.1}" x2="{hw:.1}" y2="{:.1}" stroke="{ink}" stroke-width="2.0"/><line x1="{:.1}" y1="{:.1}" x2="{hw:.1}" y2="{:.1}" stroke="{ink}" stroke-width="2.0"/><path d="{arch_d}" fill="none" stroke="{ink}" stroke-width="2.6" stroke-linejoin="round"/></g>"##,
        s.cx,
        s.cy,
        s.tilt,
        -hh,
        -hw,
        -hh * 0.08,
        -hh * 0.08,
        -hw,
        hh * 0.46,
        hh * 0.46
    )
}

/// Clean geometric pirate ship in canonical local space centered around `(0, 0)`.
pub fn build_pirate_ship(
    pal: &Palette,
    lantern_opacity: f64,
    include_wake: bool,
    bow_offset_x: f64,
) -> String {
    let outline = &pal.outline;
    let hull = &pal.hull;
    let hull_dark = &pal.hull_dark;

    let ink = "#000000";
    let iron = "#7B8494";
    let iron_dark = "#3C424F";
    let flag_col = "#333142";
    let lantern_glow = "#FFE07A";
    let lantern_op = lantern_opacity.clamp(0.0, 1.0);
    let halo_op = lantern_op * 0.42;

    let night_lantern_op = clamp((lantern_op - 0.25) / 0.70, 0.0, 1.0);

    let (between_railings_halos_svg, hanging_lanterns_svg) = if night_lantern_op > 0.01 {
        let mid_halos = [
            LanternSpec {
                x: -132.5,
                y: -40.5,
                rope_len: 4.0,
                scale: 0.76,
                flicker_cls: "lantern-flicker-b",
                inertia_cls: "lantern-inertia-short",
                bracket_dx: 0.0,
                include_halo: true,
                include_body: false,
            },
            LanternSpec {
                x: 91.0,
                y: -30.0,
                rope_len: 4.5,
                scale: 0.76,
                flicker_cls: "lantern-flicker-a",
                inertia_cls: "lantern-inertia-short",
                bracket_dx: 0.0,
                include_halo: true,
                include_body: false,
            },
        ]
        .iter()
        .map(|s| {
            render_hanging_lantern(
                s,
                ink,
                iron_dark,
                lantern_glow,
                lantern_op,
                night_lantern_op,
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

        let bodies = [
            LanternSpec {
                x: -287.0,
                y: -68.0,
                rope_len: 14.0,
                scale: 0.86,
                flicker_cls: "lantern-flicker-a",
                inertia_cls: "lantern-inertia-long",
                bracket_dx: 0.0,
                include_halo: true,
                include_body: true,
            },
            LanternSpec {
                x: -132.5,
                y: -40.5,
                rope_len: 4.0,
                scale: 0.76,
                flicker_cls: "lantern-flicker-b",
                inertia_cls: "lantern-inertia-short",
                bracket_dx: 3.5,
                include_halo: false,
                include_body: true,
            },
            LanternSpec {
                x: -7.5,
                y: -174.5,
                rope_len: 3.5,
                scale: 0.74,
                flicker_cls: "lantern-flicker-a",
                inertia_cls: "lantern-inertia-short",
                bracket_dx: 2.5,
                include_halo: true,
                include_body: true,
            },
            LanternSpec {
                x: -14.5,
                y: -19.5,
                rope_len: 4.5,
                scale: 0.78,
                flicker_cls: "lantern-flicker-b",
                inertia_cls: "lantern-inertia-short",
                bracket_dx: 3.5,
                include_halo: true,
                include_body: true,
            },
            LanternSpec {
                x: 91.0,
                y: -30.0,
                rope_len: 4.5,
                scale: 0.76,
                flicker_cls: "lantern-flicker-a",
                inertia_cls: "lantern-inertia-short",
                bracket_dx: 3.0,
                include_halo: false,
                include_body: true,
            },
        ]
        .iter()
        .map(|s| {
            render_hanging_lantern(
                s,
                ink,
                iron_dark,
                lantern_glow,
                lantern_op,
                night_lantern_op,
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

        (
            format!(
                r#"<g id="night-lantern-halos-mid" opacity="{night_lantern_op:.3}">
{mid_halos}
  </g>"#
            ),
            format!(
                r#"<g id="night-lanterns" opacity="{night_lantern_op:.3}">
{bodies}
  </g>"#
            ),
        )
    } else {
        (String::new(), String::new())
    };

    let emblem = build_fox_emblem(-18.0, -83.0, 74.0, -4.0);
    let wake_stern_svg = if include_wake {
        build_ship_wake_stern(&pal.foam, outline)
    } else {
        String::new()
    };
    let bow_wave_svg = if include_wake {
        build_ship_bow_wave(
            &pal.water_light,
            &pal.water_dark,
            &pal.foam,
            outline,
            bow_offset_x,
        )
    } else {
        String::new()
    };

    let shrouds_far_svg = [
        shroud_ladder(
            &ShroudQuad {
                x_bl: -151.0,
                y_bl: -21.0,
                x_br: -135.0,
                y_br: -20.0,
                x_tl: -136.0,
                y_tl: -138.0,
                x_tr: -128.0,
                y_tr: -138.0,
                strands: 3,
                rungs: 8,
            },
            hull,
            ink,
            false,
        ),
        shroud_ladder(
            &ShroudQuad {
                x_bl: -35.0,
                y_bl: 3.5,
                x_br: -19.0,
                y_br: 4.0,
                x_tl: -17.0,
                y_tl: -142.0,
                x_tr: -9.0,
                y_tr: -142.0,
                strands: 3,
                rungs: 10,
            },
            hull,
            ink,
            true,
        ),
        shroud_ladder(
            &ShroudQuad {
                x_bl: 74.0,
                y_bl: -22.0,
                x_br: 85.0,
                y_br: -24.0,
                x_tl: 92.0,
                y_tl: -116.0,
                x_tr: 97.0,
                y_tr: -116.0,
                strands: 3,
                rungs: 8,
            },
            hull,
            ink,
            false,
        ),
    ]
    .join("\n      ");

    let shrouds_near_svg = [
        near_shroud_channel(
            &ShroudQuad {
                x_tl: -122.0,
                y_tl: -138.0,
                x_tr: -106.0,
                y_tr: -138.0,
                x_bl: -103.0,
                y_bl: 4.5,
                x_br: -75.0,
                y_br: 6.5,
                strands: 4,
                rungs: 11,
            },
            0.14,
            hull,
            ink,
        ),
        near_shroud_channel(
            &ShroudQuad {
                x_tl: -2.0,
                y_tl: -142.0,
                x_tr: 16.0,
                y_tr: -142.0,
                x_bl: 16.0,
                y_bl: 12.2,
                x_br: 44.0,
                y_br: 12.2,
                strands: 4,
                rungs: 11,
            },
            0.12,
            hull,
            ink,
        ),
    ]
    .join("\n      ");

    let shroud_mizzen_near_svg = shroud_ladder(
        &ShroudQuad {
            x_bl: 110.0,
            y_bl: -34.0,
            x_br: 123.0,
            y_br: -38.0,
            x_tl: 98.0,
            y_tl: -116.0,
            x_tr: 104.0,
            y_tr: -116.0,
            strands: 3,
            rungs: 9,
        },
        hull,
        ink,
        false,
    );

    let fc_far_balusters = [
        (-172.0, -20.5),
        (-161.0, -21.2),
        (-150.0, -21.2),
        (-139.0, -21.0),
        (-114.5, -20.2),
        (-104.5, -19.8),
    ]
    .iter()
    .map(|&(x, y)| turned_baluster(x, y, 12.2, 1.7, hull, ink))
    .collect::<Vec<_>>()
    .join("\n      ");

    let fc_near_balusters = [
        (-181.5, -17.2, 11.4, 1.5),
        (-175.5, -13.8, 11.8, 1.8),
        (-168.0, -11.7, 12.0, 1.9),
        (-159.0, -10.5, 12.0, 2.0),
        (-149.0, -9.8, 12.0, 2.0),
        (-139.0, -9.1, 12.0, 2.0),
        (-128.5, -8.4, 12.0, 2.0),
        (-118.0, -7.7, 12.0, 2.0),
        (-107.5, -7.0, 12.0, 2.0),
        (-97.0, -6.3, 12.0, 2.0),
        (-86.5, -5.6, 12.0, 2.0),
        (-76.0, -4.8, 12.0, 2.0),
    ]
    .iter()
    .map(|&(x, y, h, hw)| turned_baluster(x, y, h, hw, hull, ink))
    .collect::<Vec<_>>()
    .join("\n      ");

    let bowsprit_hoops_svg = [(0.24, 2.8), (0.49, 2.7), (0.71, 2.5), (0.91, 2.2)]
        .iter()
        .map(|&(t, hl)| bowsprit_hoop(t, hl, iron, ink))
        .collect::<Vec<_>>()
        .join("\n      ");

    let cannons_svg = [
        (-86.0, 38.5),
        (-55.0, 41.0),
        (-24.0, 42.5),
        (7.0, 42.5),
        (38.0, 41.5),
        (69.0, 38.0),
        (100.0, 34.0),
    ]
    .iter()
    .map(|&(cx, cy)| cannon_port(cx, cy, hull, hull_dark, iron, iron_dark, ink))
    .collect::<Vec<_>>()
    .join("\n      ");

    let wheel_cx = 74.0_f64;
    let wheel_cy = -21.5_f64;
    let wheel_rx = 9.4_f64;
    let wheel_ry = 12.2_f64;
    let wheel_spokes = [
        (1.0, 0.0),
        (0.707, 0.707),
        (0.0, 1.0),
        (-0.707, 0.707),
        (-1.0, 0.0),
        (-0.707, -0.707),
        (0.0, -1.0),
        (0.707, -0.707),
    ]
    .iter()
    .map(|&(c, s)| {
        format!(
            r#"<line x1="{wheel_cx:.1}" y1="{wheel_cy:.1}" x2="{:.1}" y2="{:.1}"/>"#,
            wheel_cx + (wheel_rx + 4.2) * c,
            wheel_cy + (wheel_ry + 4.2) * s
        )
    })
    .collect::<Vec<_>>()
    .join("\n      ");

    let qdeck_front_posts = baluster_run(
        &BalusterRunSpec {
            x0: 47.0,
            y0: -1.0,
            x1: 69.0,
            y1: 2.0,
            count: 5,
            height: 10.5,
            post_w: 2.8,
            mid_bar: false,
        },
        hull,
        ink,
    );
    let poop_far_posts = baluster_run(
        &BalusterRunSpec {
            x0: 104.0,
            y0: -40.0,
            x1: 157.0,
            y1: -52.5,
            count: 7,
            height: 10.5,
            post_w: 3.0,
            mid_bar: false,
        },
        hull,
        ink,
    );
    let poop_near_posts = baluster_run(
        &BalusterRunSpec {
            x0: 117.0,
            y0: -23.0,
            x1: 176.0,
            y1: -38.0,
            count: 8,
            height: 10.5,
            post_w: 3.0,
            mid_bar: true,
        },
        hull,
        ink,
    );

    let windows_svg = [
        SternWindowSpec {
            cx: 131.0,
            cy: 4.0,
            w: 13.5,
            h: 22.0,
            tilt: -8.0,
        },
        SternWindowSpec {
            cx: 149.0,
            cy: 1.0,
            w: 13.5,
            h: 22.0,
            tilt: -8.0,
        },
        SternWindowSpec {
            cx: 167.0,
            cy: -2.0,
            w: 12.5,
            h: 21.0,
            tilt: -8.0,
        },
    ]
    .iter()
    .map(|spec| stern_window(spec, ink, lantern_glow, lantern_op))
    .collect::<Vec<_>>()
    .join("\n      ");

    format!(
        r##"<g id="pirate-ship">
  {wake_stern_svg}

  <!-- Gréement arrière, étais, balancines hautes & haubans tribord -->
  <g id="rigging-back" fill="none" stroke="{ink}" stroke-linecap="round" stroke-linejoin="round">
    <g stroke-width="1.6" opacity="0.92">
      {shrouds_far_svg}
    </g>
    <g stroke-width="2.0">
      <!-- Étais avant amurés sur le bord supérieur des cerceaux 4 et 3 -->
      <line x1="-274.4" y1="-64.6" x2="-126" y2="-238"/>
      <line x1="-248.1" y1="-50.4" x2="-126" y2="-198"/>
      <!-- Sous-barbe partant du bord inférieur du cerceau extérieur et contournant le museau/menton -->
      <path d="M -278.2,-58.0 C -264,-22 -242,14 -198,25"/>
      <!-- Étais inter-mâts -->
      <line x1="-126" y1="-238" x2="-6" y2="-288"/>
      <line x1="-126" y1="-210" x2="-6" y2="-156"/>
      <line x1="-126" y1="-152" x2="-6" y2="-220"/>
      <line x1="-6" y1="-288" x2="96" y2="-218"/>
      <line x1="-6" y1="-220" x2="96" y2="-182"/>
      <line x1="-6" y1="-156" x2="96" y2="-212"/>
      <!-- Drisse de pic de la brigantine (séparée de la balancine du hunier d'artimon) & pataras -->
      <line x1="96" y1="-204" x2="162" y2="-176"/>
      <line x1="96" y1="-218" x2="178" y2="-56"/>
      <line x1="162" y1="-176" x2="172" y2="-54"/>
    </g>
    <!-- Balancines hautes (derrière les mâts et les hunes) -->
    <g stroke-width="1.9">
      <!-- Hunier de misaine -->
      <line x1="-161" y1="-204" x2="-126" y2="-238"/>
      <line x1="-90" y1="-217" x2="-126" y2="-238"/>
      <!-- Perroquet & hunier de grand-mât -->
      <line x1="-40" y1="-261" x2="-6" y2="-288"/>
      <line x1="25" y1="-272" x2="-6" y2="-288"/>
      <line x1="-55" y1="-214" x2="-6" y2="-262"/>
      <line x1="39" y1="-227" x2="-6" y2="-262"/>
      <!-- Hunier d'artimon (tête de mât distincte de la drisse de pic) -->
      <line x1="59" y1="-182" x2="96" y2="-224"/>
      <line x1="129" y1="-193" x2="96" y2="-224"/>
    </g>
  </g>

  <!-- Coque intérieure & gaillard tribord (derrière les mâts) -->
  <g id="hull-interior" stroke="{ink}" stroke-linejoin="round" stroke-linecap="round">
    <g id="forecastle-far">
      <path d="M -182,-16
               C -182,-20 -164,-21.5 -140,-21
               L -98,-19.5
               L -72,-5.5
               L -172,-7.5 Z"
            fill="{hull}" stroke-width="2.6"/>
      {fc_far_balusters}
      <path d="M -170,-34.8
               C -160,-35.6 -148,-35.4 -136,-34.8
               L -100,-33.0
               A 2.2,2.2 0 0,1 -100,-28.6
               L -136,-30.4
               C -148,-31.0 -160,-31.2 -170,-30.4 Z"
            fill="{hull}" stroke-width="2.6"/>
    </g>

    <path d="M -68,3
             C -20,6 24,6 49,3
             L 56,18
             L -68,18 Z"
          fill="{hull}" stroke-width="2.8"/>
    <path d="M -66,10 C -20,12 22,12 49,10" fill="none" stroke-width="2.0"/>
    <path d="M -68,3 C -20,6 24,6 49,3 L 49,7 C 24,10 -20,10 -68,7 Z"
          fill="{hull}" stroke-width="2.4"/>

    <g id="deck-far-perspective">
      <path d="M 81,-18 C 88,-24 94,-35 103,-39 L 179,-57 L 180,-34 L 78,-6 Z"
            fill="{hull}" stroke-width="2.8"/>
      <path d="M 101,-40 L 160,-54 L 160,-44 L 101,-30 Z"
            fill="{hull_dark}" stroke-width="2.2"/>
      <g>{poop_far_posts}</g>
      <path d="M 155,-47 C 160,-68 178,-68 184,-50 L 155,-44 Z"
            fill="{hull}" stroke-width="2.8"/>
      <path d="M 158,-51 C 164,-63 175,-63 180,-50" fill="none" stroke-width="2.2"/>
      <path d="M 79,-17
               C 87,-23 93,-38 103,-49
               L 158,-61.5
               L 159,-56.5
               L 105,-44
               C 96,-34 90,-19 83,-13 Z"
            fill="{hull}" stroke-width="2.8"/>
    </g>
  </g>

  <!-- Mâts, hunes & pavillons (entre coque intérieure et extérieure) -->
  <g id="masts" stroke="{ink}" stroke-linejoin="round" stroke-linecap="round">
    <polygon points="-131,-6 -121,-6 -123.5,-246 -128.5,-246" fill="{hull}" stroke-width="3.2"/>
    <polygon points="-12,18 0,18 -3.2,-296 -8.8,-296" fill="{hull}" stroke-width="3.4"/>
    <rect x="-12.2" y="-13" width="12.4" height="7.5" rx="1.2" fill="{iron}" stroke-width="2.4"/>
    <polygon points="92,-14 101,-14 98.5,-228 94.5,-228" fill="{hull}" stroke-width="3.2"/>

    <path d="M -126,-244 C -112,-250 -102,-234 -84,-242 C -94,-230 -108,-228 -126,-228 Z"
          fill="{flag_col}" stroke-width="2.6"/>
    <path d="M -6,-294 C 12,-302 22,-282 44,-290 C 32,-276 14,-274 -6,-276 Z"
          fill="{flag_col}" stroke-width="2.8"/>
    <path d="M 96,-226 C 110,-232 118,-218 136,-224 C 126,-212 112,-210 96,-212 Z"
          fill="{flag_col}" stroke-width="2.6"/>

    <g id="crows-nest-fore">
      <path d="M -144,-158 L -108,-161 L -113,-141 L -139,-139 Z" fill="{hull}" stroke-width="3.0"/>
      <line x1="-142" y1="-149" x2="-110" y2="-151" stroke-width="2.2"/>
      <line x1="-132" y1="-158" x2="-131" y2="-140" stroke-width="1.8"/>
      <line x1="-120" y1="-159" x2="-121" y2="-141" stroke-width="1.8"/>
    </g>

    <g id="crows-nest-main">
      <path d="M -26,-162 L 14,-165 L 9,-143 L -21,-141 Z" fill="{hull}" stroke-width="3.2"/>
      <line x1="-24" y1="-152" x2="12" y2="-154" stroke-width="2.2"/>
      <line x1="-13" y1="-162" x2="-12" y2="-142" stroke-width="1.8"/>
      <line x1="1" y1="-163" x2="0" y2="-143" stroke-width="1.8"/>
    </g>

    <rect x="87" y="-131" width="19" height="8" rx="2" fill="{hull}" stroke-width="2.6"/>
  </g>

  <!-- Halos des lanternes avant (misaine) et arrière (artimon) placés entre les balustrades tribord et bâbord -->
  {between_railings_halos_svg}

  <!-- Gaillard avant courbe (devant le mât de misaine), oreille arrière & beaupré -->
  <g id="forecastle-near-and-bowsprit" stroke="{ink}" stroke-linejoin="round" stroke-linecap="round">
    <path d="M -185,-16
             C -187,-5 -188,2 -192,8
             L -152,8
             L -152,-10
             C -168,-11 -181,-13 -185,-16 Z"
          fill="{hull}" stroke-width="3.0"/>
    <path d="M -181,-11 C -182,-5 -183,0 -185,5" fill="none" stroke-width="2.2"/>

    <g id="forecastle-railing-near">
      <path d="M -185,-18.5
               C -183,-13.5 -170,-11.5 -150,-10.2
               L -72,-5.0
               L -72,-1.0
               L -152,-6.5
               C -172,-7.8 -186,-10.5 -187,-16.5 Z"
            fill="{hull}" stroke-width="2.4"/>
      {fc_near_balusters}
      <path d="M -170,-34.8
               C -180,-34.2 -186,-32.2 -186,-28.5
               C -186,-22.5 -168,-21.2 -148,-19.8
               L -72,-14.6
               A 2.4,2.4 0 0,0 -72,-19.4
               L -148,-24.6
               C -166,-25.8 -179,-26.8 -179.5,-29.2
               C -179.8,-30.6 -175,-31.0 -170,-30.4"
            fill="{hull}" stroke="{ink}" stroke-width="2.6"/>
      <rect x="-171.6" y="-33.6" width="3.8" height="2.4" fill="{hull}" stroke="none"/>
    </g>

    <!-- Oreille arrière du renard isolée derrière le beaupré -->
    <g id="figurehead-back-ear">
      <polygon points="-210,-14 -201,-29 -197,-11" fill="{hull}" stroke-width="3.0"/>
    </g>

    <g id="bowsprit">
      <path d="M -154.8,0.4
               L -286.4,-70.6
               A 3.1,3.1 0 1,0 -289.6,-65.4
               L -161.2,11.6 Z"
            fill="{hull}" stroke-width="3.4"/>
      {bowsprit_hoops_svg}
    </g>
  </g>

  <!-- Demi-pont (barre à roue 3/4, cloison avec porte cintrée & garde-corps) -->
  <g id="quarterdeck-structure" stroke="{ink}" stroke-linejoin="round" stroke-linecap="round">
    <g id="ships-wheel">
      <path d="M 70,-20 L 78,-20 L 80,-5 L 68,-5 Z" fill="{hull}" stroke-width="2.6"/>
      <g fill="none" stroke-width="2.6">{wheel_spokes}</g>
      <ellipse cx="{wheel_cx:.1}" cy="{wheel_cy:.1}" rx="{wheel_rx:.1}" ry="{wheel_ry:.1}"
               fill="none" stroke="{ink}" stroke-width="5.6"/>
      <ellipse cx="{wheel_cx:.1}" cy="{wheel_cy:.1}" rx="{wheel_rx:.1}" ry="{wheel_ry:.1}"
               fill="none" stroke="{hull}" stroke-width="2.2"/>
      <ellipse cx="{wheel_cx:.1}" cy="{wheel_cy:.1}" rx="3.0" ry="3.6"
               fill="{hull}" stroke="{ink}" stroke-width="2.2"/>
    </g>

    <path d="M 44,16 L 44,-2 L 73,2 L 73,16 Z" fill="{hull}" stroke-width="2.8"/>
    <path d="M 49,15 L 49,5.5 A 4.5,5.0 0 0,1 58,5.5 L 58,15 Z" fill="{hull_dark}" stroke-width="2.4"/>

    <g>{qdeck_front_posts}</g>
    <path d="M 43,-12.5 L 72,-9.5 L 72,-4.5 L 43,-7.5 Z" fill="{hull}" stroke-width="2.6"/>
  </g>

  <!-- Fanal de poupe -->
  <g id="stern-lantern" stroke="{ink}" stroke-linejoin="round" stroke-linecap="round">
    <circle cx="188" cy="-71" r="14.5" fill="{lantern_glow}" fill-opacity="{halo_op:.3}" stroke="none"/>
    <path d="M 181,-57 L 187,-62" fill="none" stroke-width="2.8"/>
    <polygon points="183,-64 193,-64 195,-77 181,-77" fill="#463E33" stroke-width="2.4"/>
    <polygon points="183,-64 193,-64 195,-77 181,-77" fill="{lantern_glow}" fill-opacity="{lantern_op:.3}" stroke="none"/>
    <line x1="188" y1="-77" x2="188" y2="-64" stroke-width="1.8"/>
    <polygon points="183,-64 193,-64 195,-77 181,-77" fill="none" stroke-width="2.4"/>
    <path d="M 179,-77 L 188,-84 L 197,-77 Z" fill="{iron_dark}" stroke-width="2.4"/>
    <rect x="182" y="-64" width="12" height="3.5" rx="1" fill="{iron_dark}" stroke-width="2.2"/>
  </g>

  <!-- Coque extérieure (#hull) -->
  <g id="hull" stroke="{ink}" stroke-linejoin="round" stroke-linecap="round">
    <g id="rudder">
      <path d="M 140,36 L 154,32 L 160,74 Q 158,82 146,82 L 136,82 Z"
            fill="{hull}" stroke-width="3.6"/>
      <rect x="137" y="47" width="19" height="4.5" rx="1" fill="{iron_dark}" stroke-width="2.2"/>
      <rect x="135" y="64" width="22" height="4.5" rx="1" fill="{iron_dark}" stroke-width="2.2"/>
    </g>

    <path d="M -212,-6
             C -194,8 -176,10 -164,1
             C -158,-3 -154,-8 -151,-9
             L -70,-2
             C -64,7 -60,15 -52,15
             L 55,15
             C 62,15 65,6 70,-4
             C 73,-9 79,-10 92,-12
             C 103,-14 108,-21 114,-35
             L 183,-51
             L 186,-42
             L 174,16
             C 167,24 156,28 150,42
             C 144,58 140,74 134,82
             L -126,82
             C -152,82 -172,62 -184,38
             C -194,18 -204,6 -212,-6 Z"
          fill="{hull}" stroke-width="4.2"/>

    <g id="poop-near-railing">
      <path d="M 115,-23 L 179,-39 L 181,-48 L 117,-33 Z" fill="{hull_dark}" stroke-width="2.4"/>
      {poop_near_posts}
    </g>

    <path d="M -166,10 C -96,26 30,28 118,18" fill="none" stroke-width="2.2"/>
    <path d="M -182,42 C -100,56 36,56 148,37" fill="none" stroke-width="2.8"/>
    <path d="M -172,56 C -94,69 40,69 142,55" fill="none" stroke-width="2.6"/>
    <path d="M -158,68 C -82,78 44,78 136,68" fill="none" stroke-width="2.0"/>

    <g id="bow-rails">
      <rect x="-199" y="2" width="4.4" height="14" fill="{hull}" stroke-width="2.2"/>
      <rect x="-187" y="7" width="4.6" height="15" fill="{hull}" stroke-width="2.2"/>
      <rect x="-175" y="9" width="4.6" height="16" fill="{hull}" stroke-width="2.2"/>
      <path d="M -206,10
               C -190,20 -172,25 -150,27
               A 2.6,2.6 0 0,1 -150,32.2
               C -173,30.2 -192,24.8 -208,14.8 Z"
            fill="{hull}" stroke-width="2.8"/>
    </g>

    <path d="M -213,-8
             C -194,7 -174,8 -161,-4
             C -157,-8 -154,-11 -151,-11
             L -68,-3
             C -62,6 -58,14 -51,14
             L 54,14
             C 60,14 63,6 68,-5
             C 71,-11 78,-12 91,-14
             C 101,-16 106,-23 113,-37
             L 185,-54
             L 186,-48
             L 116,-31
             C 110,-18 103,-10 92,-8
             C 80,-6 75,-5 72,1
             C 67,12 63,20 53,20
             L -52,20
             C -62,20 -66,11 -72,3
             L -148,-4.5
             C -152,0 -156,5 -162,9
             C -177,17 -198,13 -215,-2 Z"
          fill="{hull}" stroke-width="2.8"/>

    <path d="M 118,18 L 173,10 L 168,21 L 122,25 Z"
          fill="{hull_dark}" stroke-width="2.4"/>

    <!-- Tête et oreille avant du renard (devant le beaupré) -->
    <g id="figurehead">
      <path d="M -215,12
               C -215,24 -203,35 -189,33
               C -194,25 -199,18 -201,8 Z"
            fill="{hull}" stroke-width="3.2"/>
      <path d="M -237,-14
               L -220,-17
               L -208,-30
               L -202,-11
               C -196,-5 -196,6 -202,14
               L -217,15
               L -212,5
               L -224,1
               L -235,-7 Z"
            fill="{hull}" stroke-width="3.4"/>
      <path d="M -224,-3 Q -214,-2 -206,-6" fill="none" stroke-width="2.2"/>
      <path d="M -221,-11 L -215,-12" fill="none" stroke-width="2.4"/>
      <circle cx="-235.5" cy="-13.5" r="2.2" fill="{ink}" stroke="none"/>
    </g>

    <g id="anchor" stroke="{ink}" stroke-linejoin="round" stroke-linecap="round">
      <circle cx="-126" cy="5.0" r="6.2" fill="{hull}" stroke-width="2.6"/>
      <circle cx="-126" cy="5.0" r="3.0" fill="{hull_dark}" stroke-width="2.0"/>
      <line x1="-126" y1="6.0" x2="-126" y2="14.0" stroke="{ink}" stroke-width="5.2"/>
      <line x1="-126" y1="6.0" x2="-126" y2="14.0" stroke="{hull}" stroke-width="1.8"/>
      <circle cx="-126" cy="15.8" r="3.8" fill="none" stroke="{ink}" stroke-width="4.4"/>
      <circle cx="-126" cy="15.8" r="3.8" fill="none" stroke="{iron}" stroke-width="1.8"/>
      <path d="M -126,19 L -126,46
               M -135,24.5 L -117,24.5
               M -140,34 C -139,43 -131,47 -126,49 C -121,47 -113,43 -112,34"
            fill="none" stroke="{ink}" stroke-width="6.8"/>
      <path d="M -126,19 L -126,46
               M -135,24.5 L -117,24.5
               M -140,34 C -139,43 -131,47 -126,49 C -121,47 -113,43 -112,34"
            fill="none" stroke="{iron}" stroke-width="2.8"/>
      <circle cx="-135.5" cy="24.5" r="2.3" fill="{iron}" stroke="{ink}" stroke-width="2.0"/>
      <circle cx="-116.5" cy="24.5" r="2.3" fill="{iron}" stroke="{ink}" stroke-width="2.0"/>
      <polygon points="-145,36 -140,29 -136,37" fill="{iron}" stroke-width="2.2"/>
      <polygon points="-107,36 -112,29 -116,37" fill="{iron}" stroke-width="2.2"/>
    </g>

    <g id="cannons">
      {cannons_svg}
    </g>

    <g id="porthole">
      <circle cx="96" cy="3" r="6.5" fill="{hull}" stroke-width="2.6"/>
      <circle cx="96" cy="3" r="3.4" fill="{hull_dark}" stroke-width="2.2"/>
    </g>

    <g id="stern-cabin">
      <path d="M 118,-14 L 179,-27 L 175,13 L 114,21 Z"
            fill="{hull}" stroke-width="3.4"/>
      <path d="M 117,-15
               C 119,-23 125,-26 134,-28
               L 181,-38
               L 182,-27
               L 117,-14 Z"
            fill="{hull}" stroke-width="3.0"/>
      <path d="M 114,-11 L 183,-25 L 182,-29 L 114,-15 Z"
            fill="{hull}" stroke-width="2.4"/>
      <path d="M 112,18 L 177,10 L 176,16 L 112,24 Z"
            fill="{hull}" stroke-width="2.8"/>
      {windows_svg}
    </g>
  </g>

  <!-- Haubans bâbord + porte-haubans, caps-de-mouton & cadènes -->
  <g id="shrouds-near">
    {shrouds_near_svg}
  </g>

  <!-- Cordages d'attache des voiles (écoutes & amures nettoyées) -->
  <g id="sail-rigging" fill="none" stroke="{ink}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">
    <!-- Écoutes des focs -->
    <line x1="-194" y1="-58" x2="-165" y2="-28"/>
    <line x1="-172" y1="-38" x2="-148" y2="-24"/>

    <!-- Misaine : écoutes basses & écoutes du hunier recalées aux bouts de la basse vergue -->
    <line x1="-174" y1="-34" x2="-164" y2="-25"/>
    <line x1="-80" y1="-38" x2="-52" y2="14"/>
    <line x1="-162" y1="-158" x2="-180.5" y2="-124.5"/>
    <line x1="-92" y1="-162" x2="-77.5" y2="-138.5"/>

    <!-- Grand-mât : écoutes basses & écoutes supérieures recalées aux bouts des vergues inférieures -->
    <path d="M -64,-24 Q -46,1 -14,13"/>
    <path d="M 46,-28 Q 56,-14 68,-7"/>
    <line x1="-52" y1="-160" x2="-73.5" y2="-133.5"/>
    <line x1="38" y1="-166" x2="51.5" y2="-142.5"/>
    <line x1="-38" y1="-222" x2="-55.5" y2="-214.0"/>
    <line x1="24" y1="-228" x2="38.5" y2="-227.0"/>

    <!-- Artimon : écoutes basses & écoutes du hunier recalées aux bouts de la vergue barrée -->
    <path d="M 52,-52 Q 72,-40 92,-26"/>
    <line x1="128" y1="-58" x2="144" y2="-45"/>
    <line x1="60" y1="-134" x2="50.5" y2="-112.0"/>
    <line x1="128" y1="-140" x2="136.5" y2="-120.0"/>

    <!-- Brigantine : balancine & écoute de bôme -->
    <line x1="98" y1="-148" x2="168" y2="-71"/>
    <line x1="168" y1="-71" x2="174" y2="-54"/>
  </g>

  <!-- Voile arrière aurique (brigantine + corne + bôme) -->
  <g id="sail-spanker" stroke="{ink}" stroke-linejoin="round" stroke-linecap="round">
    <path d="M 98,-122
             L 161,-175
             Q 152,-120 166,-71
             Q 132,-68 98,-65 Z"
          fill="url(#sail-grad-aft)" stroke-width="3.6"/>
    <path d="M 96,-121 L 164,-178" fill="none" stroke="{ink}" stroke-width="7.0"/>
    <path d="M 96,-121 L 164,-178" fill="none" stroke="{hull}" stroke-width="2.4"/>
    <path d="M 96,-65 L 170,-71" fill="none" stroke="{ink}" stroke-width="7.0"/>
    <path d="M 96,-65 L 170,-71" fill="none" stroke="{hull}" stroke-width="2.4"/>
    <g fill="none" stroke="{ink}" stroke-width="1.6">
      {shroud_mizzen_near_svg}
    </g>
  </g>

  <!-- Voiles d'avant (focs amurés sur les cerceaux 4 et 3, guindants alignés sur les étais) -->
  <g id="sails-jib" stroke="{ink}" stroke-linejoin="round" stroke-linecap="round">
    <path d="M -167.6,-189.4
             L -274.4,-64.6
             Q -232,-64 -194,-58
             Q -190,-122 -167.6,-189.4 Z"
          fill="url(#sail-grad-main)" stroke-width="3.6"/>
    <path d="M -168.7,-146.3
             L -248.1,-50.4
             Q -208,-48 -172,-38
             Q -172,-92 -168.7,-146.3 Z"
          fill="url(#sail-grad-main)" stroke-width="3.6"/>
  </g>

  <!-- Voiles carrées -->
  <g id="sails-square" stroke="{ink}" stroke-linejoin="round" stroke-linecap="round">
    <path d="M -154,-204
             L -96,-215
             Q -106,-188 -92,-162
             Q -126,-172 -162,-158
             Q -172,-182 -154,-204 Z"
          fill="url(#sail-grad-main)" stroke-width="3.6"/>
    <path d="M -132,-208 Q -144,-184 -138,-164" fill="none" stroke-width="1.6" stroke-opacity="0.45"/>
    <path d="M -112,-212 Q -122,-186 -114,-166" fill="none" stroke-width="1.6" stroke-opacity="0.45"/>
    <path d="M -161,-201 L -90,-214 L -91,-220 L -162,-207 Z" fill="{hull}" stroke-width="2.8"/>

    <path d="M -172,-124
             L -84,-136
             Q -98,-88 -80,-38
             Q -126,-50 -174,-34
             Q -190,-78 -172,-124 Z"
          fill="url(#sail-grad-main)" stroke-width="3.8"/>
    <path d="M -144,-128 Q -158,-82 -146,-40" fill="none" stroke-width="1.7" stroke-opacity="0.45"/>
    <path d="M -112,-132 Q -126,-84 -112,-42" fill="none" stroke-width="1.7" stroke-opacity="0.45"/>
    <path d="M -180,-121 L -77,-135 L -78,-142 L -181,-128 Z" fill="{hull}" stroke-width="3.0"/>

    <path d="M -34,-262
             L 20,-271
             Q 12,-248 24,-228
             Q -6,-236 -38,-222
             Q -46,-244 -34,-262 Z"
          fill="url(#sail-grad-main)" stroke-width="3.4"/>
    <path d="M -10,-266 Q -18,-246 -12,-230" fill="none" stroke-width="1.5" stroke-opacity="0.45"/>
    <path d="M -40,-259 L 25,-270 L 24,-275 L -41,-264 Z" fill="{hull}" stroke-width="2.6"/>

    <path d="M -48,-214
             L 32,-225
             Q 20,-194 38,-166
             Q -8,-178 -52,-160
             Q -64,-188 -48,-214 Z"
          fill="url(#sail-grad-main)" stroke-width="3.6"/>
    <path d="M -22,-218 Q -34,-190 -24,-166" fill="none" stroke-width="1.6" stroke-opacity="0.45"/>
    <path d="M 8,-222 Q -4,-194 8,-170" fill="none" stroke-width="1.6" stroke-opacity="0.45"/>
    <path d="M -55,-211 L 39,-224 L 38,-230 L -56,-217 Z" fill="{hull}" stroke-width="2.8"/>

    <path d="M -64,-133
             L 44,-141
             Q 28,-88 46,-28
             Q -10,-42 -64,-24
             Q -82,-78 -64,-133 Z"
          fill="url(#sail-grad-main)" stroke-width="4.0"/>
    <path d="M -36,-135 Q -50,-82 -36,-30" fill="none" stroke-width="1.6" stroke-opacity="0.38"/>
    <path d="M 10,-139 Q -4,-84 12,-33" fill="none" stroke-width="1.6" stroke-opacity="0.38"/>
    {emblem}
    <path d="M -73,-130 L 52,-139 L 51,-146 L -74,-137 Z" fill="{hull}" stroke-width="3.2"/>

    <path d="M 66,-182
             L 124,-191
             Q 114,-164 128,-140
             Q 96,-148 60,-134
             Q 50,-158 66,-182 Z"
          fill="url(#sail-grad-aft)" stroke-width="3.6"/>
    <path d="M 94,-186 Q 84,-162 92,-142" fill="none" stroke-width="1.6" stroke-opacity="0.45"/>
    <path d="M 59,-179 L 130,-190 L 129,-196 L 58,-185 Z" fill="{hull}" stroke-width="2.8"/>

    <path d="M 58,-112
             L 130,-119
             Q 118,-88 128,-58
             Q 90,-66 52,-52
             Q 42,-82 58,-112 Z"
          fill="url(#sail-grad-aft)" stroke-width="3.6"/>
    <path d="M 86,-115 Q 76,-86 84,-59" fill="none" stroke-width="1.6" stroke-opacity="0.42"/>
    <path d="M 108,-117 Q 100,-88 106,-60" fill="none" stroke-width="1.6" stroke-opacity="0.42"/>
    <path d="M 51,-109 L 137,-117 L 136,-123 L 50,-115 Z" fill="{hull}" stroke-width="2.8"/>
  </g>

  {hanging_lanterns_svg}
  {bow_wave_svg}
</g>"##
    )
}
