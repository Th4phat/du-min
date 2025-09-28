pub fn normalize_ext(s: &str) -> String {
    let s = s.trim();
    if let Some(stripped) = s.strip_prefix('.') {
        stripped.to_ascii_lowercase()
    } else {
        s.to_ascii_lowercase()
    }
}