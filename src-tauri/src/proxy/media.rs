//! Media (audio + image) passthrough routing for OpenAI-compatible providers.
//!
//! The proxy routes `/v1/audio/*` and `/v1/images/*` requests through lists,
//! same as chat: the incoming `model` field (form field or JSON key) names a
//! list (or an alias); the chosen candidate's remote model replaces it before
//! forwarding. Multipart bodies are rebuilt at the byte level — no re-parsing,
//! files stream through untouched.

use crate::models::ModelCapabilities;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Transcription,
    Translation,
    Speech,
    ImageGen,
    ImageEdit,
}

impl MediaKind {
    /// Upstream path appended to the provider's base URL.
    pub fn path_suffix(&self) -> &'static str {
        match self {
            MediaKind::Transcription => "/audio/transcriptions",
            MediaKind::Translation => "/audio/translations",
            MediaKind::Speech => "/audio/speech",
            MediaKind::ImageGen => "/images/generations",
            MediaKind::ImageEdit => "/images/edits",
        }
    }

    /// Multipart (file-upload) endpoints vs JSON bodies.
    pub fn is_multipart(&self) -> bool {
        matches!(self, MediaKind::Transcription | MediaKind::Translation | MediaKind::ImageEdit)
    }

    /// Whether the incoming model name lives in a multipart text field.
    pub fn model_in_multipart(&self) -> bool {
        self.is_multipart()
    }

    /// Capability a candidate must advertise to serve this media kind.
    pub fn item_supports(&self, caps: &ModelCapabilities) -> bool {
        match self {
            MediaKind::Transcription | MediaKind::Translation => caps.audio_in,
            MediaKind::Speech => caps.audio_out,
            MediaKind::ImageGen | MediaKind::ImageEdit => caps.image_gen,
        }
    }
}

/// Extract the boundary parameter from a `multipart/form-data; boundary=...`
/// content-type header value.
pub fn parse_boundary(content_type: &str) -> Option<String> {
    let lower = content_type.to_lowercase();
    if !lower.starts_with("multipart/form-data") {
        return None;
    }
    for part in content_type.split(';') {
        let part = part.trim();
        if let Some(rest) = part.strip_prefix("boundary=") {
            let b = rest.trim().trim_matches('"');
            if !b.is_empty() {
                return Some(b.to_string());
            }
        }
    }
    None
}

/// Read the value of a text form field from a multipart body.
///
/// Returns `None` when the field is absent (or is a file part). This handles
/// the common encodings produced by OpenAI SDKs and curl.
pub fn read_multipart_text_field(body: &[u8], boundary: &str, field: &str) -> Option<String> {
    let sep = format!("--{boundary}");
    let sep_bytes = sep.as_bytes();
    if body.len() < sep_bytes.len() || !body.starts_with(sep_bytes) {
        return None;
    }

    let needle = format!("name=\"{field}\"");
    let mut cursor = 0usize;

    // Split into parts at each boundary occurrence.
    while let Some(rel) = find_sub(&body[cursor..], sep_bytes) {
        let part_start = cursor + rel + sep_bytes.len();
        let part_end = find_sub(&body[part_start..], sep_bytes)
            .map(|e| part_start + e)
            .unwrap_or(body.len());
        let part = &body[part_start..part_end];

        // Headers end at the first blank line.
        if let Some(hdr_end) = find_sub(part, b"\r\n\r\n") {
            let headers = &part[..hdr_end];
            let headers_str = String::from_utf8_lossy(headers);
            let disp = headers_str
                .lines()
                .find(|l| l.to_lowercase().starts_with("content-disposition"))?;
            if disp.contains(&needle) && !disp.contains("filename=") {
                let mut value_start = hdr_end + 4;
                // Some clients use bare LF line endings.
                if part.len() > value_start && part[value_start..].starts_with(b"\n") {
                    value_start += 1;
                } else if part.len() > value_start + 1
                    && part[value_start..].starts_with(b"\r\n")
                {
                    value_start += 2;
                }
                let value_end = find_sub(&part[value_start..], b"\r\n--")
                    .map(|e| value_start + e)
                    .unwrap_or_else(|| {
                        // Last field before the closing boundary: strip trailing CRLF/LF.
                        let mut end = part.len();
                        if end > value_start {
                            if part[end - 1] == b'\n' {
                                end -= 1;
                            }
                            if end > value_start && part[end - 1] == b'\r' {
                                end -= 1;
                            }
                        }
                        end
                    });
                return Some(String::from_utf8_lossy(&part[value_start..value_end]).into_owned());
            }
        }
        if part_end >= body.len() {
            break;
        }
        cursor = part_end;
    }
    None
}

/// Replace the value of a multipart text field, returning the new body and the
/// previous value. File parts are never touched; part lengths are rebuilt by
/// splicing since multipart is delimiter-based (no length prefixes).
pub fn replace_multipart_text_field(
    body: &[u8],
    boundary: &str,
    field: &str,
    new_value: &str,
) -> (Option<String>, Vec<u8>) {
    let Some(old) = read_multipart_text_field(body, boundary, field) else {
        return (None, body.to_vec());
    };
    // Rebuild: find the exact value occurrence inside the target part and splice.
    let sep = format!("--{boundary}");
    let sep_bytes = sep.as_bytes();
    let needle = format!("name=\"{field}\"");

    let mut cursor = 0usize;
    while let Some(rel) = find_sub(&body[cursor..], sep_bytes) {
        let part_start = cursor + rel + sep_bytes.len();
        let part_end = find_sub(&body[part_start..], sep_bytes)
            .map(|e| part_start + e)
            .unwrap_or(body.len());
        let part = &body[part_start..part_end];

        if let Some(hdr_end) = find_sub(part, b"\r\n\r\n") {
            let headers_str = String::from_utf8_lossy(&part[..hdr_end]).into_owned();
            if let Some(disp) = headers_str
                .lines()
                .find(|l| l.to_lowercase().starts_with("content-disposition"))
            {
                if disp.contains(&needle) && !disp.contains("filename=") {
                    let mut value_start = hdr_end + 4;
                    if part.len() > value_start && part[value_start..].starts_with(b"\n") {
                        value_start += 1;
                    } else if part.len() > value_start + 1
                        && part[value_start..].starts_with(b"\r\n")
                    {
                        value_start += 2;
                    }
                    let old_bytes = old.as_bytes();
                    let abs_start = part_start + value_start;
                    if body[abs_start..].starts_with(old_bytes) {
                        let mut out = Vec::with_capacity(body.len() - old.len() + new_value.len());
                        out.extend_from_slice(&body[..abs_start]);
                        out.extend_from_slice(new_value.as_bytes());
                        out.extend_from_slice(&body[abs_start + old_bytes.len()..]);
                        return (Some(old), out);
                    }
                }
            }
        }
        if part_end >= body.len() {
            break;
        }
        cursor = part_end;
    }
    (Some(old), body.to_vec())
}

fn find_sub(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_body(model_value: &str) -> Vec<u8> {
        let b = "----XYZ123";
        format!(
            "--{b}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.mp3\"\r\nContent-Type: audio/mpeg\r\n\r\n<BINARY>\r\n--{b}\r\nContent-Disposition: form-data; name=\"model\"\r\n\r\n{model_value}\r\n--{b}\r\nContent-Disposition: form-data; name=\"language\"\r\n\r\nar\r\n--{b}--\r\n"
        )
        .into_bytes()
    }

    #[test]
    fn parses_boundary() {
        assert_eq!(
            parse_boundary("multipart/form-data; boundary=----XYZ123"),
            Some("----XYZ123".into())
        );
        assert_eq!(
            parse_boundary("multipart/form-data; boundary=\"----XYZ 123\""),
            Some("----XYZ 123".into())
        );
        assert_eq!(parse_boundary("application/json"), None);
    }

    #[test]
    fn reads_model_field() {
        let body = sample_body("coding");
        let v = read_multipart_text_field(&body, "----XYZ123", "model");
        assert_eq!(v.as_deref(), Some("coding"));
        // File parts are not read as text fields.
        assert_eq!(read_multipart_text_field(&body, "----XYZ123", "file"), None);
        assert_eq!(read_multipart_text_field(&body, "----XYZ123", "missing"), None);
    }

    #[test]
    fn replaces_model_field_preserving_files() {
        let body = sample_body("coding");
        let (old, new) = replace_multipart_text_field(&body, "----XYZ123", "model", "whisper-large-v3");
        assert_eq!(old.as_deref(), Some("coding"));
        assert!(new.windows(8).any(|w| w == b"<BINARY>"), "file payload must survive");
        assert!(String::from_utf8_lossy(&new).contains("whisper-large-v3"));
        assert!(String::from_utf8_lossy(&new).contains("name=\"language\""));
        // Round-trip: reading the new body yields the remote model.
        assert_eq!(
            read_multipart_text_field(&new, "----XYZ123", "model").as_deref(),
            Some("whisper-large-v3")
        );
    }

    #[test]
    fn missing_model_returns_body_unchanged() {
        let body = sample_body("coding");
        let (old, new) = replace_multipart_text_field(&body, "----XYZ123", "nope", "x");
        assert_eq!(old, None);
        assert_eq!(new, body);
    }

    #[test]
    fn capability_mapping() {
        let mut caps = ModelCapabilities::default();
        assert!(!MediaKind::Transcription.item_supports(&caps));
        caps.audio_in = true;
        assert!(MediaKind::Transcription.item_supports(&caps));
        assert!(!MediaKind::Speech.item_supports(&caps));
        caps.audio_out = true;
        assert!(MediaKind::Speech.item_supports(&caps));
        caps.image_gen = true;
        assert!(MediaKind::ImageGen.item_supports(&caps));
        assert_eq!(MediaKind::ImageGen.path_suffix(), "/images/generations");
        assert!(MediaKind::ImageEdit.is_multipart());
        assert!(!MediaKind::Speech.is_multipart());
    }
}
