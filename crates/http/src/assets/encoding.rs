use http::{header, HeaderMap, HeaderValue};

pub(super) enum Encoding {
    Identity,
    Gzip,
}

/// Choose a stored representation using the client's coding preferences.
/// Explicit exclusions override wildcards; conflicting duplicate preferences
/// use the lower weight so an explicit zero cannot be accidentally undone.
pub(super) fn select(headers: &HeaderMap, gzip_available: bool) -> Option<Encoding> {
    let mut gzip = None;
    let mut identity = None;
    let mut wildcard = None;
    for value in headers.get_all(header::ACCEPT_ENCODING) {
        let Ok(value) = value.to_str() else {
            continue;
        };
        for item in value.split(',') {
            let mut parts = item.split(';');
            let coding = parts.next().unwrap_or_default().trim();
            let quality = match (parts.next(), parts.next()) {
                (None, _) => Some(1000),
                (Some(parameter), None) => parameter.split_once('=').and_then(|(name, value)| {
                    name.trim()
                        .eq_ignore_ascii_case("q")
                        .then(|| weight(value.trim()))
                        .flatten()
                }),
                _ => None,
            }
            .unwrap_or(0);
            let slot = if coding.eq_ignore_ascii_case("gzip") {
                &mut gzip
            } else if coding.eq_ignore_ascii_case("identity") {
                &mut identity
            } else if coding == "*" {
                &mut wildcard
            } else {
                continue;
            };
            *slot = Some(slot.map_or(quality, |previous: u16| previous.min(quality)));
        }
    }
    let identity = identity.unwrap_or(if wildcard == Some(0) { 0 } else { 1000 });
    let gzip = gzip.or(wildcard).unwrap_or(0);
    if gzip_available && gzip > 0 && gzip >= identity {
        Some(Encoding::Gzip)
    } else if identity > 0 {
        Some(Encoding::Identity)
    } else {
        None
    }
}

fn weight(value: &str) -> Option<u16> {
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    if fraction.len() > 3 || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let fraction_value = fraction
        .bytes()
        .fold(0_u16, |value, byte| value * 10 + u16::from(byte - b'0'));
    match whole {
        "0" => Some(fraction_value * 10_u16.pow(3 - fraction.len() as u32)),
        "1" if fraction_value == 0 => Some(1000),
        _ => None,
    }
}

/// GET/HEAD validators use weak comparison, but only after the complete field
/// list is valid. A quoted comma is part of an opaque tag, not a list boundary.
pub(super) fn not_modified(headers: &HeaderMap, etag: &HeaderValue) -> bool {
    let mut values = Vec::new();
    for value in headers.get_all(header::IF_NONE_MATCH) {
        let Ok(value) = value.to_str() else {
            return false;
        };
        values.push(value);
    }
    if values.len() == 1 && values[0].trim() == "*" {
        return true;
    }
    let etag = etag.to_str().expect("generated ASCII validator");
    let mut matched = false;
    for value in values {
        let Some(matches) = matches_list(value, etag) else {
            return false;
        };
        matched |= matches;
    }
    matched
}

fn matches_list(value: &str, etag: &str) -> Option<bool> {
    let bytes = value.as_bytes();
    let mut cursor = 0;
    let mut matched = false;
    loop {
        // HTTP list parsing tolerates empty elements, including repeated fields.
        while matches!(bytes.get(cursor), Some(b' ' | b'\t' | b',')) {
            cursor += 1;
        }
        if cursor == bytes.len() {
            return Some(matched);
        }
        if bytes[cursor..].starts_with(b"W/") {
            cursor += 2;
        }
        if bytes.get(cursor) != Some(&b'"') {
            return None;
        }
        let start = cursor;
        cursor += 1;
        while let Some(&byte) = bytes.get(cursor) {
            if byte == b'"' {
                break;
            }
            if byte != 0x21 && !(0x23..=0x7e).contains(&byte) {
                return None;
            }
            cursor += 1;
        }
        if bytes.get(cursor) != Some(&b'"') {
            return None;
        }
        cursor += 1;
        matched |= &value[start..cursor] == etag;
        while matches!(bytes.get(cursor), Some(b' ' | b'\t')) {
            cursor += 1;
        }
        if cursor != bytes.len() && bytes[cursor] != b',' {
            return None;
        }
    }
}
