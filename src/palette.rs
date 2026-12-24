pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    v.max(lo).min(hi)
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Convert a `#RRGGBB` hex color string to an `(r, g, b)` tuple.
pub fn hex_to_rgb(h: &str) -> (u8, u8, u8) {
    let h = h.strip_prefix('#').unwrap_or(h);
    let r = u8::from_str_radix(&h[0..2], 16).expect("valid hex red");
    let g = u8::from_str_radix(&h[2..4], 16).expect("valid hex green");
    let b = u8::from_str_radix(&h[4..6], 16).expect("valid hex blue");
    (r, g, b)
}

/// Convert an `(r, g, b)` float tuple to a clamped `#RRGGBB` hex string
/// using round-half-to-even to match Python's `round()`.
pub fn rgb_to_hex(r: f64, g: f64, b: f64) -> String {
    let clamp_byte = |c: f64| c.round_ties_even().clamp(0.0, 255.0) as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        clamp_byte(r),
        clamp_byte(g),
        clamp_byte(b)
    )
}

/// Linearly interpolate between two `#RRGGBB` hex colors.
pub fn lerp_color(c1: &str, c2: &str, t: f64) -> String {
    let (r1, g1, b1) = hex_to_rgb(c1);
    let (r2, g2, b2) = hex_to_rgb(c2);
    rgb_to_hex(
        lerp(f64::from(r1), f64::from(r2), t),
        lerp(f64::from(g1), f64::from(g2), t),
        lerp(f64::from(b1), f64::from(b2), t),
    )
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round_ties_even() / 1000.0
}

#[derive(Debug, Clone)]
pub struct Palette {
    pub sky_top: String,
    pub sky_mid: String,
    pub sky_horizon: String,
    pub sun_color: String,
    pub sun_glow: String,
    pub horizon_glow_opacity: f64,
    pub star_opacity: f64,
    pub cloud_fill: String,
    pub cloud_opacity: f64,
    pub water_base: String,
    pub water_light: String,
    pub water_dark: String,
    pub foam: String,
    pub hull: String,
    pub hull_dark: String,
    pub sail_light: String,
    pub sail_shade: String,
    pub outline: String,
    pub ambient_tint: String,
    pub ambient_opacity: f64,
    pub lantern_opacity: f64,
    pub reflection_color: String,
    pub reflection_opacity: f64,
}

#[derive(Clone, Copy)]
struct PaletteStop {
    alt_deg: f64,
    sky_top: &'static str,
    sky_mid: &'static str,
    sky_horizon: &'static str,
    sun_color: &'static str,
    sun_glow: &'static str,
    horizon_glow_opacity: f64,
    star_opacity: f64,
    cloud_fill: &'static str,
    cloud_opacity: f64,
    water_base: &'static str,
    water_light: &'static str,
    water_dark: &'static str,
    foam: &'static str,
    hull: &'static str,
    hull_dark: &'static str,
    sail_light: &'static str,
    sail_shade: &'static str,
    outline: &'static str,
    ambient_tint: &'static str,
    ambient_opacity: f64,
    lantern_opacity: f64,
    reflection_color: &'static str,
    reflection_opacity: f64,
}

impl PaletteStop {
    fn to_palette(self) -> Palette {
        Palette {
            sky_top: self.sky_top.to_string(),
            sky_mid: self.sky_mid.to_string(),
            sky_horizon: self.sky_horizon.to_string(),
            sun_color: self.sun_color.to_string(),
            sun_glow: self.sun_glow.to_string(),
            horizon_glow_opacity: self.horizon_glow_opacity,
            star_opacity: self.star_opacity,
            cloud_fill: self.cloud_fill.to_string(),
            cloud_opacity: self.cloud_opacity,
            water_base: self.water_base.to_string(),
            water_light: self.water_light.to_string(),
            water_dark: self.water_dark.to_string(),
            foam: self.foam.to_string(),
            hull: self.hull.to_string(),
            hull_dark: self.hull_dark.to_string(),
            sail_light: self.sail_light.to_string(),
            sail_shade: self.sail_shade.to_string(),
            outline: self.outline.to_string(),
            ambient_tint: self.ambient_tint.to_string(),
            ambient_opacity: self.ambient_opacity,
            lantern_opacity: self.lantern_opacity,
            reflection_color: self.reflection_color.to_string(),
            reflection_opacity: self.reflection_opacity,
        }
    }

    fn lerp_with(self, other: Self, t: f64) -> Palette {
        Palette {
            sky_top: lerp_color(self.sky_top, other.sky_top, t),
            sky_mid: lerp_color(self.sky_mid, other.sky_mid, t),
            sky_horizon: lerp_color(self.sky_horizon, other.sky_horizon, t),
            sun_color: lerp_color(self.sun_color, other.sun_color, t),
            sun_glow: lerp_color(self.sun_glow, other.sun_glow, t),
            horizon_glow_opacity: round3(lerp(
                self.horizon_glow_opacity,
                other.horizon_glow_opacity,
                t,
            )),
            star_opacity: round3(lerp(self.star_opacity, other.star_opacity, t)),
            cloud_fill: lerp_color(self.cloud_fill, other.cloud_fill, t),
            cloud_opacity: round3(lerp(self.cloud_opacity, other.cloud_opacity, t)),
            water_base: lerp_color(self.water_base, other.water_base, t),
            water_light: lerp_color(self.water_light, other.water_light, t),
            water_dark: lerp_color(self.water_dark, other.water_dark, t),
            foam: lerp_color(self.foam, other.foam, t),
            hull: lerp_color(self.hull, other.hull, t),
            hull_dark: lerp_color(self.hull_dark, other.hull_dark, t),
            sail_light: lerp_color(self.sail_light, other.sail_light, t),
            sail_shade: lerp_color(self.sail_shade, other.sail_shade, t),
            outline: lerp_color(self.outline, other.outline, t),
            ambient_tint: lerp_color(self.ambient_tint, other.ambient_tint, t),
            ambient_opacity: round3(lerp(self.ambient_opacity, other.ambient_opacity, t)),
            lantern_opacity: round3(lerp(self.lantern_opacity, other.lantern_opacity, t)),
            reflection_color: lerp_color(self.reflection_color, other.reflection_color, t),
            reflection_opacity: round3(lerp(self.reflection_opacity, other.reflection_opacity, t)),
        }
    }
}

const PALETTE_STOPS: [PaletteStop; 5] = [
    PaletteStop {
        alt_deg: -12.0,
        sky_top: "#090c22",
        sky_mid: "#151b42",
        sky_horizon: "#242c62",
        sun_color: "#ffd29b",
        sun_glow: "#3a4f8f",
        horizon_glow_opacity: 0.14,
        star_opacity: 0.95,
        cloud_fill: "#1e2757",
        cloud_opacity: 0.45,
        water_base: "#0b2e42",
        water_light: "#1f8599",
        water_dark: "#0f475c",
        foam: "#b2dbe6",
        hull: "#8d5530",
        hull_dark: "#6d3f22",
        sail_light: "#8c93b0",
        sail_shade: "#5e6585",
        outline: "#160b29",
        ambient_tint: "#10173d",
        ambient_opacity: 0.28,
        lantern_opacity: 0.95,
        reflection_color: "#b8d4ff",
        reflection_opacity: 0.28,
    },
    PaletteStop {
        alt_deg: -6.0,
        sky_top: "#1c1f4f",
        sky_mid: "#5c366e",
        sky_horizon: "#cf6f78",
        sun_color: "#ff9e78",
        sun_glow: "#ff6f69",
        horizon_glow_opacity: 0.36,
        star_opacity: 0.55,
        cloud_fill: "#884e77",
        cloud_opacity: 0.65,
        water_base: "#14495e",
        water_light: "#36a6ab",
        water_dark: "#156378",
        foam: "#dce9ef",
        hull: "#b86b3a",
        hull_dark: "#945229",
        sail_light: "#cfc6d9",
        sail_shade: "#9d92b3",
        outline: "#23123d",
        ambient_tint: "#3f225c",
        ambient_opacity: 0.14,
        lantern_opacity: 0.65,
        reflection_color: "#ff9e85",
        reflection_opacity: 0.36,
    },
    PaletteStop {
        alt_deg: 2.0,
        sky_top: "#7669a3",
        sky_mid: "#f0a095",
        sky_horizon: "#ffc9bb",
        sun_color: "#ffe8ad",
        sun_glow: "#ff9c75",
        horizon_glow_opacity: 0.45,
        star_opacity: 0.22,
        cloud_fill: "#ffe0d4",
        cloud_opacity: 0.72,
        water_base: "#187a8c",
        water_light: "#72e9df",
        water_dark: "#1a97a8",
        foam: "#f8fafa",
        hull: "#e58d45",
        hull_dark: "#c57030",
        sail_light: "#f2edf2",
        sail_shade: "#c7bfd4",
        outline: "#2b174a",
        ambient_tint: "#ff9a76",
        ambient_opacity: 0.05,
        lantern_opacity: 0.18,
        reflection_color: "#ffd099",
        reflection_opacity: 0.55,
    },
    PaletteStop {
        alt_deg: 15.0,
        sky_top: "#3e82cc",
        sky_mid: "#85c2ec",
        sky_horizon: "#ffebd4",
        sun_color: "#fff3b8",
        sun_glow: "#ffd480",
        horizon_glow_opacity: 0.32,
        star_opacity: 0.0,
        cloud_fill: "#ffffff",
        cloud_opacity: 0.80,
        water_base: "#1a8fa3",
        water_light: "#72e9df",
        water_dark: "#1a97a8",
        foam: "#f8fafa",
        hull: "#e58d45",
        hull_dark: "#c87434",
        sail_light: "#eef2f7",
        sail_shade: "#c2cde0",
        outline: "#2b174a",
        ambient_tint: "#ffffff",
        ambient_opacity: 0.0,
        lantern_opacity: 0.0,
        reflection_color: "#fff0b3",
        reflection_opacity: 0.42,
    },
    PaletteStop {
        alt_deg: 40.0,
        sky_top: "#2371cb",
        sky_mid: "#68b4f0",
        sky_horizon: "#d6efff",
        sun_color: "#fff9d2",
        sun_glow: "#ffe599",
        horizon_glow_opacity: 0.25,
        star_opacity: 0.0,
        cloud_fill: "#ffffff",
        cloud_opacity: 0.88,
        water_base: "#1592a8",
        water_light: "#79f0e5",
        water_dark: "#199cb0",
        foam: "#ffffff",
        hull: "#ec954b",
        hull_dark: "#ce7836",
        sail_light: "#f2f5f9",
        sail_shade: "#c5d1e3",
        outline: "#2b174a",
        ambient_tint: "#ffffff",
        ambient_opacity: 0.0,
        lantern_opacity: 0.0,
        reflection_color: "#fff8d6",
        reflection_opacity: 0.35,
    },
];

/// Interpolate all scene colors and opacities smoothly from solar altitude.
pub fn compute_palette(alt_deg: f64) -> Palette {
    if alt_deg <= PALETTE_STOPS[0].alt_deg {
        return PALETTE_STOPS[0].to_palette();
    }
    if alt_deg >= PALETTE_STOPS[PALETTE_STOPS.len() - 1].alt_deg {
        return PALETTE_STOPS[PALETTE_STOPS.len() - 1].to_palette();
    }

    for pair in PALETTE_STOPS.windows(2) {
        let p0 = pair[0];
        let p1 = pair[1];
        if p0.alt_deg <= alt_deg && alt_deg <= p1.alt_deg {
            let t = (alt_deg - p0.alt_deg) / (p1.alt_deg - p0.alt_deg);
            return p0.lerp_with(p1, t);
        }
    }
    PALETTE_STOPS[PALETTE_STOPS.len() - 1].to_palette()
}

/// Sample vertical sky gradient at coordinate `y` so the Moon's dark side blends naturally.
pub fn sample_sky_color(pal: &Palette, y: f64, sky_height: f64, mid_stop: f64) -> String {
    let t = clamp(y / sky_height.max(1.0), 0.0, 1.0);
    if t <= mid_stop {
        lerp_color(&pal.sky_top, &pal.sky_mid, t / mid_stop.max(1e-6))
    } else {
        lerp_color(
            &pal.sky_mid,
            &pal.sky_horizon,
            (t - mid_stop) / (1.0 - mid_stop).max(1e-6),
        )
    }
}
