use crate::datetime::UtcDateTime;
use crate::palette::clamp;

pub const PARIS_LAT: f64 = 48.8566;
pub const PARIS_LON: f64 = 2.3522;

/// Compute Julian Day from a UTC datetime.
pub fn julian_day(dt_utc: &UtcDateTime) -> f64 {
    let mut y = i64::from(dt_utc.year);
    let mut m = i64::from(dt_utc.month);
    let d = f64::from(dt_utc.day)
        + (f64::from(dt_utc.hour)
            + (f64::from(dt_utc.minute)
                + (f64::from(dt_utc.second) + f64::from(dt_utc.microsecond) / 1e6) / 60.0)
                / 60.0)
            / 24.0;
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let a = y.div_euclid(100);
    let b = 2 - a + a.div_euclid(4);
    (365.25 * (y + 4716) as f64).floor() + (30.6001 * (m + 1) as f64).floor() + d + b as f64
        - 1524.5
}

/// Apparent geocentric ecliptic longitude of the Sun in degrees `[0, 360)`.
fn sun_apparent_longitude_deg(jd: f64) -> f64 {
    let t = (jd - 2_451_545.0) / 36_525.0;
    let l0 = (280.46646 + t * (36000.76983 + 0.0003032 * t)).rem_euclid(360.0);
    let m = 357.52911 + t * (35999.05029 - 0.0001537 * t);
    let m_rad = m.to_radians();
    let c = m_rad.sin() * (1.914602 - t * (0.004817 + 0.000014 * t))
        + (2.0 * m_rad).sin() * (0.019993 - 0.000101 * t)
        + (3.0 * m_rad).sin() * 0.000289;
    let true_long = l0 + c;
    let omega = 125.04 - 1_934.136 * t;
    (true_long - 0.00569 - 0.00478 * omega.to_radians().sin()).rem_euclid(360.0)
}

/// Return `(altitude_deg, azimuth_deg)` of the Sun for `(lat, lon)` at `dt_utc`.
/// Azimuth is measured clockwise from true North (0°=N, 90°=E, 180°=S, 270°=W).
pub fn solar_position(dt_utc: &UtcDateTime, lat: f64, lon: f64) -> (f64, f64) {
    let jd = julian_day(dt_utc);
    let t = (jd - 2_451_545.0) / 36_525.0;

    let l0 = (280.46646 + t * (36000.76983 + 0.0003032 * t)).rem_euclid(360.0);
    let m = 357.52911 + t * (35999.05029 - 0.0001537 * t);
    let m_rad = m.to_radians();

    let e = 0.016708634 - t * (0.000042037 + 0.0000001267 * t);

    let c = m_rad.sin() * (1.914602 - t * (0.004817 + 0.000014 * t))
        + (2.0 * m_rad).sin() * (0.019993 - 0.000101 * t)
        + (3.0 * m_rad).sin() * 0.000289;

    let true_long = l0 + c;
    let omega = 125.04 - 1_934.136 * t;
    let app_long = true_long - 0.00569 - 0.00478 * omega.to_radians().sin();

    let eps0 =
        23.0 + (26.0 + (21.448 - t * (46.8150 + t * (0.00059 - t * 0.001813))) / 60.0) / 60.0;
    let eps = eps0 + 0.00256 * omega.to_radians().cos();
    let eps_rad = eps.to_radians();
    let app_rad = app_long.to_radians();

    let sin_dec = eps_rad.sin() * app_rad.sin();
    let dec_rad = clamp(sin_dec, -1.0, 1.0).asin();

    let y = (eps_rad / 2.0).tan().powi(2);
    let l0_rad = l0.to_radians();
    let eot = 4.0
        * (y * (2.0 * l0_rad).sin() - 2.0 * e * m_rad.sin()
            + 4.0 * e * y * m_rad.sin() * (2.0 * l0_rad).cos()
            - 0.5 * y * y * (4.0 * l0_rad).sin()
            - 1.25 * e * e * (2.0 * m_rad).sin())
        .to_degrees();

    let utc_minutes = f64::from(dt_utc.hour) * 60.0
        + f64::from(dt_utc.minute)
        + (f64::from(dt_utc.second) + f64::from(dt_utc.microsecond) / 1e6) / 60.0;
    let tst = (utc_minutes + eot + 4.0 * lon).rem_euclid(1_440.0);
    let hour_angle = tst / 4.0 - 180.0;
    let ha_rad = hour_angle.to_radians();
    let lat_rad = lat.to_radians();

    let cos_zenith = clamp(
        lat_rad.sin() * dec_rad.sin() + lat_rad.cos() * dec_rad.cos() * ha_rad.cos(),
        -1.0,
        1.0,
    );
    let zenith_rad = cos_zenith.acos();
    let mut alt_deg = 90.0 - zenith_rad.to_degrees();

    if alt_deg > -0.83 {
        let clamped_alt = alt_deg.max(0.0);
        let alt_corr = alt_deg
            + 1.02
                / (clamped_alt + 10.3 / (clamped_alt + 5.11))
                    .to_radians()
                    .tan()
                / 60.0;
        if alt_deg > -0.5 {
            alt_deg = alt_corr;
        }
    }

    let denom = lat_rad.cos() * zenith_rad.sin();
    let az_deg = if denom.abs() < 1e-9 {
        180.0
    } else {
        let cos_az = clamp(
            (lat_rad.sin() * cos_zenith - dec_rad.sin()) / denom,
            -1.0,
            1.0,
        );
        let az_base = cos_az.acos().to_degrees();
        if hour_angle > 0.0 {
            (az_base + 180.0).rem_euclid(360.0)
        } else {
            (540.0 - az_base).rem_euclid(360.0)
        }
    };

    (alt_deg, az_deg)
}

/// Lunar position `(altitude_deg, azimuth_deg, phase_0_to_1)` with main perturbations.
pub fn moon_position_and_phase(dt_utc: &UtcDateTime, lat: f64, lon: f64) -> (f64, f64, f64) {
    let jd = julian_day(dt_utc);
    let d = jd - 2_451_543.5; // days since 2000 Jan 0.0 UT

    let n = (125.1228 - 0.0529538083 * d).rem_euclid(360.0).to_radians();
    let i = 5.1454_f64.to_radians();
    let w = (318.0634 + 0.1643573223 * d).rem_euclid(360.0).to_radians();
    let a = 60.2666_f64;
    let e = 0.054900_f64;
    let m = (115.3654 + 13.0649929509 * d)
        .rem_euclid(360.0)
        .to_radians();

    let mut e_anom = m + e * m.sin() * (1.0 + e * m.cos());
    e_anom -= (e_anom - e * e_anom.sin() - m) / (1.0 - e * e_anom.cos());

    let xv = a * (e_anom.cos() - e);
    let yv = a * ((1.0 - e * e).sqrt() * e_anom.sin());
    let v = yv.atan2(xv);
    let r = xv.hypot(yv);

    let xh = r * (n.cos() * (v + w).cos() - n.sin() * (v + w).sin() * i.cos());
    let yh = r * (n.sin() * (v + w).cos() + n.cos() * (v + w).sin() * i.cos());
    let zh = r * ((v + w).sin() * i.sin());

    let mut moon_lon_deg = yh.atan2(xh).to_degrees().rem_euclid(360.0);
    let mut moon_lat_deg = zh.atan2(xh.hypot(yh)).to_degrees();

    let sun_lon_deg = sun_apparent_longitude_deg(jd);
    let ls = sun_lon_deg.to_radians();
    let lm = moon_lon_deg.to_radians();
    let ms = (356.0470 + 0.9856002585 * d).rem_euclid(360.0).to_radians();
    let elong_mean = lm - ls;
    let arg_lat = lm - n;

    moon_lon_deg = (moon_lon_deg
        - 1.274 * (m - 2.0 * elong_mean).sin() // Evection
        + 0.658 * (2.0 * elong_mean).sin() // Variation
        - 0.186 * ms.sin() // Yearly equation
        - 0.059 * (2.0 * m - 2.0 * elong_mean).sin()
        - 0.057 * (m - 2.0 * elong_mean + ms).sin()
        + 0.053 * (m + 2.0 * elong_mean).sin()
        + 0.046 * (2.0 * elong_mean - ms).sin()
        + 0.041 * (m - ms).sin()
        - 0.035 * elong_mean.sin() // Parallactic equation
        - 0.031 * (m + ms).sin()
        - 0.015 * (2.0 * arg_lat - 2.0 * elong_mean).sin()
        + 0.011 * (m - 4.0 * elong_mean).sin())
    .rem_euclid(360.0);

    moon_lat_deg += -0.173 * (arg_lat - 2.0 * elong_mean).sin()
        - 0.055 * (m - arg_lat - 2.0 * elong_mean).sin()
        - 0.046 * (m + arg_lat - 2.0 * elong_mean).sin()
        + 0.033 * (arg_lat + 2.0 * elong_mean).sin()
        + 0.017 * (2.0 * m + arg_lat).sin();

    let lon_rad = moon_lon_deg.to_radians();
    let lat_ecl_rad = moon_lat_deg.to_radians();
    let ecl = (23.4393 - 3.563e-7 * d).to_radians();

    let xc = lat_ecl_rad.cos() * lon_rad.cos();
    let yc = lat_ecl_rad.cos() * lon_rad.sin();
    let zc = lat_ecl_rad.sin();

    let xe = xc;
    let ye = yc * ecl.cos() - zc * ecl.sin();
    let ze = yc * ecl.sin() + zc * ecl.cos();

    let ra = ye.atan2(xe);
    let dec = ze.atan2(xe.hypot(ye));

    let gmst = (280.46061837 + 360.98564736629 * (jd - 2_451_545.0)).rem_euclid(360.0);
    let lst = (gmst + lon).rem_euclid(360.0).to_radians();
    let ha = lst - ra;

    let lat_rad = lat.to_radians();
    let sin_alt = lat_rad.sin() * dec.sin() + lat_rad.cos() * dec.cos() * ha.cos();
    let mut alt_deg = clamp(sin_alt, -1.0, 1.0).asin().to_degrees();

    alt_deg -= (1.0 / r).asin().to_degrees() * alt_deg.max(0.0).to_radians().cos();

    let az_rad = ha
        .sin()
        .atan2(ha.cos() * lat_rad.sin() - dec.tan() * lat_rad.cos());
    let az_deg = (az_rad.to_degrees() + 180.0).rem_euclid(360.0);

    let phase = (moon_lon_deg - sun_lon_deg).rem_euclid(360.0) / 360.0;

    (alt_deg, az_deg, phase)
}

/// Return illuminated fraction of the Moon's disc in `[0.0, 1.0]`.
pub fn moon_illumination(phase: f64) -> f64 {
    0.5 * (1.0 - (2.0 * std::f64::consts::PI * phase.rem_euclid(1.0)).cos())
}

/// Human-readable French name for the lunar phase.
pub fn moon_phase_label(phase: f64) -> &'static str {
    let p = phase.rem_euclid(1.0);
    if !(0.03..0.97).contains(&p) {
        "Nouvelle Lune"
    } else if p < 0.22 {
        "Premier croissant"
    } else if p < 0.28 {
        "Premier quartier"
    } else if p < 0.47 {
        "Gibbeuse croissante"
    } else if p < 0.53 {
        "Pleine Lune"
    } else if p < 0.72 {
        "Gibbeuse décroissante"
    } else if p < 0.78 {
        "Dernier quartier"
    } else {
        "Dernier croissant"
    }
}

fn altaz_to_enu(alt_deg: f64, az_deg: f64) -> (f64, f64, f64) {
    let alt = alt_deg.to_radians();
    let az = az_deg.to_radians();
    let ca = alt.cos();
    (ca * az.sin(), ca * az.cos(), alt.sin())
}

/// Return SVG rotation angle (degrees clockwise from +x) pointing the lit limb toward the Sun.
pub fn moon_bright_limb_angle(
    sun_alt: f64,
    sun_az: f64,
    moon_alt: f64,
    moon_az: f64,
    moon_phase: f64,
) -> f64 {
    let (sx, sy, sz) = altaz_to_enu(sun_alt, sun_az);
    let maz = moon_az.to_radians();
    let malt = moon_alt.to_radians();

    let (rx, ry, rz) = (maz.cos(), -maz.sin(), 0.0);
    let (ux, uy, uz) = (-malt.sin() * maz.sin(), -malt.sin() * maz.cos(), malt.cos());

    let s_right = sx * rx + sy * ry + sz * rz;
    let s_up = sx * ux + sy * uy + sz * uz;

    if s_right.hypot(s_up) < 1e-6 {
        if moon_phase.rem_euclid(1.0) < 0.5 {
            0.0
        } else {
            180.0
        }
    } else {
        (-s_up).atan2(s_right).to_degrees()
    }
}

/// Map azimuth (East ~60-90° -> left, South 180° -> center, West ~270-300° -> right).
pub fn map_azimuth_to_x(az_deg: f64, x_left: f64, x_right: f64) -> f64 {
    let offset = (az_deg - 180.0 + 180.0).rem_euclid(360.0) - 180.0;
    let norm = clamp(offset / 120.0, -1.0, 1.0);
    let mid = (x_left + x_right) * 0.5;
    let half = (x_right - x_left) * 0.5;
    mid + norm * half
}

/// Map solar/lunar altitude (`0° -> y_horizon`, `max_alt -> y_zenith`).
pub fn map_altitude_to_y(alt_deg: f64, y_horizon: f64, y_zenith: f64, max_alt: f64) -> f64 {
    let frac = alt_deg / max_alt;
    y_horizon - frac * (y_horizon - y_zenith)
}

/// Return `(mx, my, using_fallback)` shared between moon rendering and sail lighting.
pub fn resolve_moon_position(
    moon_alt: f64,
    moon_x: f64,
    moon_y: f64,
    moon_r: f64,
) -> (f64, f64, bool) {
    if moon_alt < 4.0 {
        let mx = if moon_r > 25.0 { 1480.0 } else { 355.0 };
        let my = if moon_r > 25.0 { 195.0 } else { 155.0 };
        (mx, my, true)
    } else {
        (moon_x, moon_y, false)
    }
}
