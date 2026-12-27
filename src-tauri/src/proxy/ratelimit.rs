//! Parse provider rate-limit headers into a precise cooldown hint.
//!
//! On a 429 most providers tell us exactly when the quota window resets.
//! We read that instead of guessing (12h/60s), in this priority order:
//! `retry-after` / `retry-after-ms`, then the OpenAI-style
//! `x-ratelimit-reset-requests` / `x-ratelimit-reset-tokens`,
//! then generic `x-ratelimit-reset`.

use chrono::{DateTime, Utc};

/// Cooldown hint derived from a 429 response's headers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CooldownHint {
    /// Seconds until the quota window resets (always >= 1).
    pub seconds: i64,
    /// True when the exhaustion looks long-window (daily quota, not per-minute).
    pub hard: bool,
}

/// A reset window longer than this is treated as a daily/hard exhaustion.
const HARD_THRESHOLD_SECONDS: i64 = 3600;
/// Sanity caps so a bogus header cannot paralyze a key forever.
const MIN_SECONDS: i64 = 1;
const MAX_SECONDS: i64 = 7 * 86_400;
/// Values above this in a numeric header are unix epoch seconds, not a duration.
const EPOCH_THRESHOLD: f64 = 100_000_000.0;

/// Parse one reset header value into seconds until reset.
///
/// Handles the formats seen across providers:
/// - plain seconds: `"60"`, `"1.5"`
/// - milliseconds: `"250ms"`
/// - Go-style durations: `"6m0s"`, `"1h2m3s"`, `"1d"`, `"30.5s"`
/// - unix epoch seconds: `"1735689600"` (OpenRouter's `x-ratelimit-reset`)
/// - HTTP-dates (RFC 2822) in `Retry-After`
pub fn parse_reset_value(raw: &str) -> Option<i64> {
    let s = raw.trim().to_lowercase();
    if s.is_empty() {
        return None;
    }

    // Milliseconds: "250ms"
    if let Some(num) = s.strip_suffix("ms") {
        let ms: f64 = num.trim().parse().ok()?;
        return Some(clamp((ms / 1000.0).ceil() as i64));
    }

    // HTTP-date (Retry-After): "Mon, 01 Jan 2026 00:00:00 GMT"
    let first = s.chars().next().unwrap_or_default();
    if !first.is_ascii_digit() && !first.is_ascii_digit() {
        if let Ok(dt) = DateTime::parse_from_rfc2822(raw.trim()) {
            let delta = (dt.with_timezone(&Utc) - Utc::now()).num_seconds();
            return Some(clamp(delta));
        }
        return None;
    }

    // Plain number: seconds or unix epoch.
    let looks_plain = s
        .chars()
        .all(|c| c.is_ascii_digit() || c == '.');
    if looks_plain {
        let v: f64 = s.parse().ok()?;
        if v > EPOCH_THRESHOLD {
            let now = Utc::now().timestamp() as f64;
            return Some(clamp((v - now).ceil() as i64));
        }
        return Some(clamp(v.ceil() as i64));
    }

    // Go-style duration: "1d", "6m0s", "1h2m3s", "1m30.5s"
    let mut total: f64 = 0.0;
    let mut rest = s.as_str();
    let mut matched = false;
    while !rest.is_empty() {
        let digits_end = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(rest.len());
        if digits_end == 0 {
            return None; // unit without a number
        }
        let (num_str, tail) = rest.split_at(digits_end);
        let num: f64 = num_str.parse().ok()?;
        let unit = tail.chars().next().unwrap_or_default();
        let mult = match unit {
            'd' => 86_400.0,
            'h' => 3_600.0,
            'm' => 60.0,
            's' => 1.0,
            _ => return None,
        };
        total += num * mult;
        matched = true;
        rest = &tail[1..];
    }
    if !matched {
        return None;
    }
    Some(clamp(total.ceil() as i64))
}

fn clamp(seconds: i64) -> i64 {
    seconds.clamp(MIN_SECONDS, MAX_SECONDS)
}

fn header_str<'a>(
    headers: &'a reqwest::header::HeaderMap,
    name: &str,
) -> Option<&'a str> {
    headers.get(name)?.to_str().ok()
}

/// Inspect a 429 response's headers for a precise cooldown.
///
/// Returns `None` when the provider sent nothing usable; the caller then
/// falls back to its existing heuristic.
pub fn cooldown_from_headers(headers: &reqwest::header::HeaderMap) -> Option<CooldownHint> {
    // 1) Retry-After: seconds or HTTP-date. Prefer ms precision when present.
    if let Some(v) = header_str(headers, "retry-after-ms") {
        if let Some(seconds) = parse_reset_value(&format!("{}ms", v)) {
            return Some(hint(seconds));
        }
    }
    if let Some(v) = header_str(headers, "retry-after") {
        if let Some(seconds) = parse_reset_value(v) {
            return Some(hint(seconds));
        }
    }

    // 2) Prefer the window(s) that are actually exhausted (remaining == 0).
    //    When both requests and tokens are exhausted, the longer reset binds.
    let rem_req = header_str(headers, "x-ratelimit-remaining-requests");
    let rem_tok = header_str(headers, "x-ratelimit-remaining-tokens");
    let mut exhausted: Vec<i64> = Vec::new();
    if rem_req == Some("0") {
        if let Some(v) = header_str(headers, "x-ratelimit-reset-requests") {
            if let Some(seconds) = parse_reset_value(v) {
                exhausted.push(seconds);
            }
        }
    }
    if rem_tok == Some("0") {
        if let Some(v) = header_str(headers, "x-ratelimit-reset-tokens") {
            if let Some(seconds) = parse_reset_value(v) {
                exhausted.push(seconds);
            }
        }
    }
    if let Some(seconds) = exhausted.iter().max() {
        return Some(hint(*seconds));
    }

    // 3) Any reset hint, in order of specificity.
    for name in [
        "x-ratelimit-reset-requests",
        "x-ratelimit-reset-tokens",
        "x-ratelimit-reset",
        "x-ratelimit-reset-after",
    ] {
        if let Some(v) = header_str(headers, name) {
            if let Some(seconds) = parse_reset_value(v) {
                return Some(hint(seconds));
            }
        }
    }

    // 4) Daily-window exhaustion with no usable reset value: Groq and friends
    //    expose day-level remaining counters. Zero there means a long cooldown.
    for name in [
        "x-ratelimit-remaining-day-requests",
        "x-ratelimit-day-requests-remaining",
        "x-ratelimit-remaining-day-tokens",
    ] {
        if header_str(headers, name) == Some("0") {
            return Some(hint(4 * 3_600));
        }
    }

    None
}

fn hint(seconds: i64) -> CooldownHint {
    CooldownHint {
        seconds,
        hard: seconds > HARD_THRESHOLD_SECONDS,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_seconds() {
        assert_eq!(parse_reset_value("60"), Some(60));
        assert_eq!(parse_reset_value("1.5"), Some(2));
        assert_eq!(parse_reset_value("  7  "), Some(7));
    }

    #[test]
    fn parses_milliseconds() {
        assert_eq!(parse_reset_value("250ms"), Some(1));
        assert_eq!(parse_reset_value("90000ms"), Some(90));
    }

    #[test]
    fn parses_go_durations() {
        assert_eq!(parse_reset_value("6m0s"), Some(360));
        assert_eq!(parse_reset_value("1h2m3s"), Some(3723));
        assert_eq!(parse_reset_value("1d"), Some(86_400));
        assert_eq!(parse_reset_value("30.5s"), Some(31));
        assert_eq!(parse_reset_value("1h"), Some(3_600));
    }

    #[test]
    fn parses_unix_epoch() {
        // Far-future epoch (2100) clamps to the max; a past epoch clamps to 1s.
        assert_eq!(parse_reset_value("4102444800"), Some(MAX_SECONDS));
        assert_eq!(parse_reset_value("1735689600"), Some(1));
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(parse_reset_value(""), None);
        assert_eq!(parse_reset_value("soon"), None);
        assert_eq!(parse_reset_value("abc123"), None);
        assert_eq!(parse_reset_value("1x2y"), None);
    }

    #[test]
    fn short_reset_is_soft() {
        let h = cooldown_from_headers(&headers(&[
            ("retry-after", "29"),
        ]));
        assert_eq!(h, Some(CooldownHint { seconds: 29, hard: false }));
    }

    #[test]
    fn long_reset_is_hard() {
        let h = cooldown_from_headers(&headers(&[
            ("x-ratelimit-reset-requests", "1d"),
        ]));
        assert_eq!(h, Some(CooldownHint { seconds: 86_400, hard: true }));
    }

    #[test]
    fn prefers_exhausted_window() {
        // Tokens exhausted (remaining 0) with requests also present:
        // the token reset must win.
        let h = cooldown_from_headers(&headers(&[
            ("x-ratelimit-remaining-requests", "0"),
            ("x-ratelimit-reset-requests", "1s"),
            ("x-ratelimit-remaining-tokens", "0"),
            ("x-ratelimit-reset-tokens", "6m0s"),
        ]));
        assert_eq!(h.map(|x| x.seconds), Some(360));
    }

    #[test]
    fn daily_remaining_zero_is_hard() {
        let h = cooldown_from_headers(&headers(&[
            ("x-ratelimit-remaining-day-requests", "0"),
        ]));
        assert_eq!(h, Some(CooldownHint { seconds: 14_400, hard: true }));
    }

    #[test]
    fn no_headers_is_none() {
        assert_eq!(cooldown_from_headers(&reqwest::header::HeaderMap::new()), None);
    }

    fn headers(pairs: &[(&str, &str)]) -> reqwest::header::HeaderMap {
        let mut m = reqwest::header::HeaderMap::new();
        for (k, v) in pairs {
            minsert(&mut m, k, v);
        }
        m
    }

    fn minsert(m: &mut reqwest::header::HeaderMap, k: &str, v: &str) {
        use reqwest::header::{HeaderName, HeaderValue};
        let name = HeaderName::from_bytes(k.as_bytes()).unwrap();
        let val = HeaderValue::from_str(v).unwrap();
        m.insert(name, val);
    }
}
