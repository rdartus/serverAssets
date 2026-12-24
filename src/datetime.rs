use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UtcDateTime {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub microsecond: u32,
}

impl UtcDateTime {
    pub fn now() -> Self {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(dur) => {
                let secs = i64::try_from(dur.as_secs()).unwrap_or(i64::MAX);
                Self::from_unix_secs(secs, dur.subsec_micros())
            }
            Err(err) => {
                let dur = err.duration();
                let mut secs = -i64::try_from(dur.as_secs()).unwrap_or(0);
                let mut micros = dur.subsec_micros();
                if micros > 0 {
                    secs -= 1;
                    micros = 1_000_000 - micros;
                }
                Self::from_unix_secs(secs, micros)
            }
        }
    }

    pub fn from_unix_secs(secs: i64, microsecond: u32) -> Self {
        let days = secs.div_euclid(86_400);
        let sod = secs.rem_euclid(86_400);
        let (year, month, day) = civil_from_days(days);
        let hour = (sod / 3_600) as u8;
        let minute = ((sod % 3_600) / 60) as u8;
        let second = (sod % 60) as u8;
        Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
            microsecond,
        }
    }

    pub fn format_title_utc(&self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02} UTC",
            self.year, self.month, self.day, self.hour, self.minute
        )
    }

    pub fn format_log_utc(&self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

/// Howard Hinnant's civil-from-days algorithm (days since 1970-01-01).
fn civil_from_days(z: i64) -> (i32, u8, u8) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u8, d as u8)
}

/// Howard Hinnant's days-from-civil algorithm (days since 1970-01-01).
pub fn days_from_civil(year: i32, month: u8, day: u8) -> i64 {
    let y = i64::from(year) - i64::from(month <= 2);
    let m = i64::from(month);
    let d = i64::from(day);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400; // [0, 399]
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146_097 + doe - 719_468
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn parse_fixed_digits(s: &str) -> Option<u32> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<u32>().ok()
}

fn parse_tz_offset(tz: &str) -> Result<i64, String> {
    if tz.is_empty() || tz.eq_ignore_ascii_case("Z") {
        return Ok(0);
    }
    let (sign, rest) = if let Some(r) = tz.strip_prefix('+') {
        (1_i64, r)
    } else if let Some(r) = tz.strip_prefix('-') {
        (-1_i64, r)
    } else {
        return Err(format!("Invalid timezone offset: {tz}"));
    };

    let (hh_str, mm_str, ss_str) = if let Some((h, tail)) = rest.split_once(':') {
        if let Some((m, s)) = tail.split_once(':') {
            (h, m, Some(s))
        } else {
            (h, tail, None)
        }
    } else if rest.len() == 2 {
        (rest, "00", None)
    } else if rest.len() == 4 {
        (&rest[..2], &rest[2..4], None)
    } else if rest.len() == 6 {
        (&rest[..2], &rest[2..4], Some(&rest[4..6]))
    } else {
        return Err(format!("Invalid timezone offset: {tz}"));
    };

    if hh_str.len() != 2 || mm_str.len() != 2 {
        return Err(format!("Invalid timezone offset: {tz}"));
    }
    let hh = parse_fixed_digits(hh_str).ok_or_else(|| format!("Invalid timezone offset: {tz}"))?;
    let mm = parse_fixed_digits(mm_str).ok_or_else(|| format!("Invalid timezone offset: {tz}"))?;
    let ss = match ss_str {
        Some(s) => {
            if s.len() != 2 {
                return Err(format!("Invalid timezone offset: {tz}"));
            }
            parse_fixed_digits(s).ok_or_else(|| format!("Invalid timezone offset: {tz}"))?
        }
        None => 0,
    };
    if hh >= 24 || mm >= 60 || ss >= 60 {
        return Err(format!("Timezone offset out of range: {tz}"));
    }
    Ok(sign * (i64::from(hh) * 3_600 + i64::from(mm) * 60 + i64::from(ss)))
}

/// Parse an ISO-8601 timestamp string into a UTC `UtcDateTime`.
/// Accepts `YYYY-MM-DD` and `YYYY-MM-DD[T|t| ]HH:MM[:SS[.fraction]][Z|z|±HH:MM|±HHMM]`.
pub fn parse_utc_datetime(value: Option<&str>) -> Result<UtcDateTime, String> {
    let raw = match value {
        Some(v) if !v.trim().is_empty() => v.trim(),
        _ => return Ok(UtcDateTime::now()),
    };

    if raw.len() < 10 {
        return Err(format!("Invalid ISO-8601 datetime: {raw}"));
    }
    let bytes = raw.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(format!("Invalid ISO-8601 date format: {raw}"));
    }

    let year_u =
        parse_fixed_digits(&raw[0..4]).ok_or_else(|| format!("Invalid year in datetime: {raw}"))?;
    let year = i32::try_from(year_u).map_err(|_| format!("Year out of range: {raw}"))?;
    let month = parse_fixed_digits(&raw[5..7])
        .ok_or_else(|| format!("Invalid month in datetime: {raw}"))? as u8;
    let day = parse_fixed_digits(&raw[8..10])
        .ok_or_else(|| format!("Invalid day in datetime: {raw}"))? as u8;

    if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
        return Err(format!("Date out of range: {raw}"));
    }
    let max_day = days_in_month(year, month);
    if day < 1 || day > max_day {
        return Err(format!("Day out of range for {year:04}-{month:02}: {raw}"));
    }

    let rest = &raw[10..];
    if rest.is_empty() {
        return Ok(UtcDateTime {
            year,
            month,
            day,
            hour: 0,
            minute: 0,
            second: 0,
            microsecond: 0,
        });
    }

    let sep = rest.as_bytes()[0];
    if !matches!(sep, b'T' | b't' | b' ') {
        return Err(format!("Invalid date/time separator in: {raw}"));
    }
    let time_and_tz = &rest[1..];
    if time_and_tz.is_empty() {
        return Err(format!("Missing time component in: {raw}"));
    }

    let tz_pos = time_and_tz
        .find(['Z', 'z', '+', '-'])
        .unwrap_or(time_and_tz.len());
    let time_str = &time_and_tz[..tz_pos];
    let tz_str = &time_and_tz[tz_pos..];

    let (main_time, frac_str) = match time_str.split_once('.') {
        Some((m, f)) => (m, Some(f)),
        None => (time_str, None),
    };

    let mut parts = main_time.split(':');
    let hh_str = parts
        .next()
        .ok_or_else(|| format!("Invalid time component in: {raw}"))?;
    let mm_str = parts
        .next()
        .ok_or_else(|| format!("Invalid time component in: {raw}"))?;
    let ss_str = parts.next();
    if parts.next().is_some() {
        return Err(format!("Invalid time component in: {raw}"));
    }

    if hh_str.len() != 2 || mm_str.len() != 2 {
        return Err(format!("Invalid time component in: {raw}"));
    }
    let hour = parse_fixed_digits(hh_str).ok_or_else(|| format!("Invalid hour in: {raw}"))? as u8;
    let minute =
        parse_fixed_digits(mm_str).ok_or_else(|| format!("Invalid minute in: {raw}"))? as u8;
    let second = match ss_str {
        Some(s) => {
            if s.len() != 2 {
                return Err(format!("Invalid second in: {raw}"));
            }
            parse_fixed_digits(s).ok_or_else(|| format!("Invalid second in: {raw}"))? as u8
        }
        None => 0,
    };

    if hour >= 24 || minute >= 60 || second >= 60 {
        return Err(format!("Time out of range in: {raw}"));
    }

    let microsecond = match frac_str {
        Some(f) => {
            if f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("Invalid fractional seconds in: {raw}"));
            }
            let mut padded = String::with_capacity(6);
            for b in f.bytes().take(6) {
                padded.push(b as char);
            }
            while padded.len() < 6 {
                padded.push('0');
            }
            padded
                .parse::<u32>()
                .map_err(|_| format!("Invalid fractional seconds in: {raw}"))?
        }
        None => 0,
    };

    let offset_secs = parse_tz_offset(tz_str)?;
    let local_unix = days_from_civil(year, month, day) * 86_400
        + i64::from(hour) * 3_600
        + i64::from(minute) * 60
        + i64::from(second);
    let utc_unix = local_unix - offset_secs;

    Ok(UtcDateTime::from_unix_secs(utc_unix, microsecond))
}
