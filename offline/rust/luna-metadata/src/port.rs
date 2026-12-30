//! Ordered tags and synthetic image header inspection.
#![forbid(unsafe_code)]
use indexmap::IndexMap;

fn entries(pairs: &[String]) -> Result<IndexMap<&str, &str>, String> {
    let (rows, extra) = pairs.as_chunks::<2>();
    if !extra.is_empty() {
        return Err("IllegalArgumentException: incomplete tag entry".into());
    }
    Ok(rows.iter().map(|[k, v]| (k.as_str(), v.as_str())).collect())
}

pub fn normalize(pairs: Vec<String>) -> Result<Vec<String>, String> {
    let normalized: IndexMap<_, _> = entries(&pairs)?
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| (k.to_uppercase(), v.to_owned()))
        .collect();
    Ok(normalized.into_iter().flat_map(|(k, v)| [k, v]).collect())
}

pub fn comments(pairs: Vec<String>) -> Result<Vec<i64>, String> {
    let fields = entries(&pairs)?;
    let rows = fields
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .collect::<Vec<_>>();
    let vendor = b"luna_decrypt";
    let mut out = Vec::new();
    out.extend((vendor.len() as u32).to_le_bytes());
    out.extend(vendor);
    out.extend((rows.len() as u32).to_le_bytes());
    for (key, value) in rows {
        let text = format!("{key}={value}");
        out.extend((text.len() as u32).to_le_bytes());
        out.extend(text.bytes());
    }
    Ok(out.into_iter().map(i64::from).collect())
}

fn jpeg(d: &[u8]) -> Vec<i64> {
    let mut i = 2;
    while i + 9 < d.len() {
        if d[i] != 255 {
            i += 1;
            continue;
        }
        let marker = d[i + 1];
        if matches!(marker, 0xd8 | 1 | 0xd0..=0xd7) {
            i += 2;
            continue;
        }
        let word = |n: usize| u16::from_be_bytes([d[i + n], d[i + n + 1]]);
        if matches!(marker,0xc0..=0xc3|0xc5..=0xc7|0xc9..=0xcb|0xcd..=0xcf) {
            return vec![1, word(7).into(), word(5).into(), 24, 0];
        }
        i += 2 + usize::from(word(2));
    }
    vec![1, 0, 0, 24, 0]
}
pub fn image(raw: Vec<i64>) -> Result<Vec<i64>, String> {
    let d: Vec<_> = raw.into_iter().map(|x| x as u8).collect();
    if d.starts_with(&[255, 216]) {
        return Ok(jpeg(&d));
    }
    if !d.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Ok(vec![0, 0, 0, 24, 0]);
    }
    let size = |offset: usize| {
        d.get(offset..offset + 4)
            .and_then(|bytes| bytes.try_into().ok())
            .map_or(-1, |a| i64::from(i32::from_be_bytes(a)))
    };
    let bits = i64::from(d.get(24).copied().unwrap_or(0));
    let channels = if d.get(25) == Some(&6) { 4 } else { 3 };
    Ok(vec![2, size(16), size(20), bits * channels, 0])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordering() -> Result<(), String> {
        let fields = ["a", "1", "B", "2", "A", "3"].map(String::from).to_vec();
        assert_eq!(normalize(fields)?, ["A", "3", "B", "2"]);
        assert!(comments(vec!["X".into()]).is_err());
        assert_eq!(
            &comments(vec!["T".into(), "中".into()])?[20..24],
            &[5, 0, 0, 0]
        );
        Ok(())
    }
    #[test]
    fn short_headers() -> Result<(), String> {
        assert_eq!(image(vec![255, 216])?, [1, 0, 0, 24, 0]);
        assert_eq!(
            image(vec![137, 80, 78, 71, 13, 10, 26, 10])?,
            [2, -1, -1, 0, 0]
        );
        Ok(())
    }
}
