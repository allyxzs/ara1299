//! Search/filter logic over the embedded 12xx catalog (accent-insensitive, offline).
use crate::catalogo::{Entry, CATALOG};

pub fn normalize(s: &str) -> String {
    s.chars().map(|c| match c.to_lowercase().next().unwrap_or(c) {
        'á'|'à'|'â'|'ã'|'ä' => 'a', 'é'|'è'|'ê'|'ë' => 'e', 'í'|'ì'|'î' => 'i',
        'ó'|'ò'|'ô'|'õ'|'ö' => 'o', 'ú'|'ù'|'û'|'ü' => 'u', 'ç' => 'c', 'ñ' => 'n',
        other => other,
    }).collect()
}
pub fn themes() -> Vec<(&'static str, usize)> {
    let mut out: Vec<(&'static str, usize)> = Vec::new();
    for e in CATALOG {
        if let Some(t) = out.iter_mut().find(|t| t.0 == e.theme) { t.1 += 1; } else { out.push((e.theme, 1)); }
    }
    out
}
pub fn search(query: &str, theme: &str) -> Vec<&'static Entry> {
    let q = normalize(query.trim());
    CATALOG.iter().filter(|e| {
        (theme.is_empty() || normalize(e.theme) == normalize(theme))
            && (q.is_empty() || normalize(&format!("{} {} {} ara{}", e.name, e.desc, e.theme, e.n)).contains(&q))
    }).collect()
}
pub fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}
pub fn entry_json(e: &Entry) -> String {
    format!("{{\"n\":{},\"repo\":\"{}\",\"name\":\"{}\",\"desc\":\"{}\",\"theme\":\"{}\",\"url\":\"{}\"}}",
        e.n, e.repo(), esc(e.name), esc(e.desc), esc(e.theme), e.url())
}
pub fn result_json(query: &str, theme: &str) -> String {
    let hits = search(query, theme);
    let items: Vec<String> = hits.iter().map(|e| entry_json(e)).collect();
    let th: Vec<String> = themes().iter().map(|(t, c)| format!("{{\"theme\":\"{}\",\"count\":{}}}", esc(t), c)).collect();
    format!("{{\"total\":{},\"count\":{},\"query\":\"{}\",\"theme\":\"{}\",\"themes\":[{}],\"agents\":[{}]}}",
        CATALOG.len(), hits.len(), esc(query), esc(theme), th.join(","), items.join(","))
}
/// Extract a string field from a flat JSON object (stdlib only, example input).
pub fn json_string(body: &str, key: &str) -> String {
    let pat = format!("\"{}\"", key);
    if let Some(pos) = body.find(&pat) {
        if let Some(colon) = body[pos + pat.len()..].find(':') {
            let rest = &body[pos + pat.len() + colon + 1..];
            if let Some(start) = rest.find('"') {
                let mut out = String::new(); let mut chars = rest[start + 1..].chars();
                while let Some(c) = chars.next() {
                    match c { '\\' => { if let Some(n) = chars.next() { out.push(n); } }
                              '"' => return out, _ => out.push(c) }
                }
            }
        }
    }
    String::new()
}
