//! Text-only part of com.syh.luna.core.Tags. Null and unpaired UTF-16 stay in Java.
#![forbid(unsafe_code)]

fn space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || ('\u{1c}'..='\u{1f}').contains(&c)
}

pub fn py_strip(s: String) -> Result<String, String> {
    Ok(s.trim_matches(space).to_owned())
}
pub fn collapse_ws(s: String) -> Result<String, String> {
    let mut result = String::with_capacity(s.len());
    let mut prev = false;
    for c in s.chars() {
        let ws = space(c);
        if !ws || !prev {
            result.push(if ws { ' ' } else { c });
        }
        prev = ws;
    }
    Ok(result)
}
pub fn fix_mojibake(s: String) -> Result<String, String> {
    if s.is_ascii() {
        return Ok(s);
    }
    let mut bytes = Vec::with_capacity(s.len());
    for c in s.chars() {
        let Ok(b) = u8::try_from(u32::from(c)) else {
            return Ok(s);
        };
        bytes.push(b);
    }
    Ok(String::from_utf8(bytes).unwrap_or(s))
}
pub fn safe(name: String, fallback: String) -> Result<String, String> {
    let name = fix_mojibake(py_strip(name)?)?;
    let clean = collapse_ws(name.replace(
        [
            '\\', '/', ':', '*', '?', '"', '<', '>', '|', '\r', '\n', '\t',
        ],
        "_",
    ))?;
    if clean.is_empty() {
        return Ok(fallback);
    }
    if clean.len() <= 120 {
        return Ok(clean);
    }
    let units: Vec<_> = clean.encode_utf16().take(120).collect();
    // A split pair cannot cross the Rust String ABI. The caller uses Java for this case.
    String::from_utf16(&units).map_err(|_| "IllegalArgumentException: UTF-16 boundary".to_owned())
}
fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|x| x.is_ascii_digit())
}
fn timed(line: &str) -> Option<(&str, &str)> {
    let (stamp, body) = line.strip_prefix('[')?.split_once(']')?;
    let (start, duration) = stamp.split_once(',')?;
    (digits(start) && digits(duration)).then_some((start, body))
}
pub fn krc_to_lrc(krc: String) -> Result<String, String> {
    let mut lines = Vec::new();
    for raw in krc.split('\n') {
        let s = raw.trim_matches(space);
        let Some((num, body)) = timed(s) else {
            if s.starts_with('[') {
                lines.push(s.to_owned())
            }
            continue;
        };
        let start = num
            .parse::<i64>()
            .map_err(|_| format!("NumberFormatException: For input string: \"{num}\""))?;
        let words = if body.contains('<') {
            body.split('<')
                .filter_map(|piece| piece.split_once('>').map(|(_, t)| t))
                .collect::<String>()
        } else {
            body.to_owned()
        };
        let text = words.replace('\u{200b}', "");
        let text = text.trim_matches(space);
        if !text.is_empty() {
            let mm = start / 60000;
            let ss = (start % 60000) as f64 / 1000.;
            lines.push(format!("[{mm:02}:{ss:05.2}]{text}"));
        }
    }
    Ok(lines.join("\n"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_spaces_and_names() -> Result<(), String> {
        assert_eq!(py_strip("\u{1c}\u{85}a\u{a0}".into())?, "\u{85}a");
        assert_eq!(safe("  a/\t   b  ".into(), "x".into())?, "a__ b");
        assert_eq!(safe("  ".into(), "default".into())?, "default");
        assert_eq!(safe("😀".repeat(61), String::new())?, "😀".repeat(60));
        assert!(safe(format!("{}😀", "a".repeat(119)), String::new()).is_err());
        assert_eq!(fix_mojibake("Ã©".into())?, "é");
        assert_eq!(fix_mojibake("é".into())?, "é");
        Ok(())
    }
    #[test]
    fn timed_and_untimed() -> Result<(), String> {
        assert_eq!(
            krc_to_lrc("abc\r\n[ti:T]\n[60125,8]<1,1,0>A<2,0,0>B\n[2,3]\u{200b}".into())?,
            "[ti:T]\n[01:00.12]AB"
        );
        assert_eq!(
            krc_to_lrc("[59999,5]Q\n[1,]x".into())?,
            "[00:60.00]Q\n[1,]x"
        );
        assert!(krc_to_lrc("[9223372036854775808,1]x".into()).is_err());
        Ok(())
    }
}
