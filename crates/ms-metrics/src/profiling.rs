//! Folded-stack profiling (`inferno`-compatible), log filtering, secret redaction,
//! SVG flamegraph rendering, and compact Markdown AI Pack generation.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Budget/filtering preset for `flamegraph.folded`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FoldedMode {
    Full,
    #[default]
    Top401Pct,
    Top25Compact,
}

impl FoldedMode {
    pub fn from_query(raw: Option<&str>) -> Self {
        match raw
            .unwrap_or("top_40_1pct")
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "full" | "complet" => Self::Full,
            "top_25_compact" | "compact" | "top25" => Self::Top25Compact,
            _ => Self::Top401Pct,
        }
    }

    pub fn min_pct(self) -> f64 {
        match self {
            Self::Full => 0.0,
            Self::Top401Pct => 1.0,
            Self::Top25Compact => 0.5,
        }
    }

    pub fn limit(self) -> Option<usize> {
        match self {
            Self::Full => None,
            Self::Top401Pct => Some(40),
            Self::Top25Compact => Some(25),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Top401Pct => "top_40_1pct",
            Self::Top25Compact => "top_25_compact",
        }
    }
}

/// One aggregated stack entry in folded format (`stack value`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FoldedEntry {
    pub stack: String,
    pub value: u64,
    pub pct: f64,
}

/// Parses and aggregates folded-stack lines (`a;b;c 1234`), summing identical stacks
/// and sorting by descending weight.
pub fn parse_and_aggregate_folded(raw: &str) -> (Vec<FoldedEntry>, u64) {
    let mut map: BTreeMap<String, u64> = BTreeMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((stack, val_str)) = trimmed.rsplit_once([' ', '\t']) else {
            continue;
        };
        let stack = stack.trim();
        if stack.is_empty() {
            continue;
        }
        let Ok(val) = val_str.trim().parse::<u64>() else {
            continue;
        };
        if val == 0 {
            continue;
        }
        *map.entry(stack.to_string()).or_insert(0) += val;
    }
    let total: u64 = map.values().sum();
    let mut entries: Vec<FoldedEntry> = map
        .into_iter()
        .map(|(stack, value)| {
            let pct = if total > 0 {
                (value as f64 / total as f64) * 100.0
            } else {
                0.0
            };
            FoldedEntry { stack, value, pct }
        })
        .collect();
    entries.sort_by(|a, b| b.value.cmp(&a.value).then_with(|| a.stack.cmp(&b.stack)));
    (entries, total)
}

/// Scope filter separating application stacks from UI/windowing stacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FoldedScope {
    #[default]
    All,
    App,
    System,
}

const SYSTEM_PREFIXES: &[&str] = &[
    "winit",
    "eframe",
    "egui",
    "egui_glow",
    "egui_wgpu",
    "wgpu_hal",
    "glutin",
    "accesskit",
    "softbuffer",
];

impl FoldedScope {
    pub fn from_query(raw: Option<&str>) -> Self {
        match raw.unwrap_or("all").trim().to_ascii_lowercase().as_str() {
            "app" | "application" => Self::App,
            "system" | "système" | "systeme" | "ui" => Self::System,
            _ => Self::All,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::App => "app",
            Self::System => "system",
        }
    }

    fn is_system_frame(frame: &str) -> bool {
        let low = frame.trim().to_ascii_lowercase();
        SYSTEM_PREFIXES.iter().any(|p| {
            low == *p
                || low.starts_with(&format!("{p}::"))
                || low.starts_with(&format!("{p}-"))
                || low.starts_with(&format!("{p}_"))
        })
    }

    fn is_app_frame(frame: &str) -> bool {
        let low = frame.trim().to_ascii_lowercase();
        low.contains("ms_")
            || low.contains("motion_studio")
            || low.contains("motionstudio")
            || low.contains("mde")
            || low.contains("sqlx")
            || low.contains("ffmpeg")
            || low.contains("mesure")
            || low.contains("render")
            || low.contains("audio")
    }

    /// True if a folded stack (`parent;child;leaf`) belongs to this scope.
    pub fn matches_stack(self, stack: &str) -> bool {
        match self {
            Self::All => true,
            Self::App => {
                let mut has_app = false;
                let mut has_non_sys = false;
                for frame in stack.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                    if Self::is_app_frame(frame) {
                        has_app = true;
                        break;
                    }
                    if !Self::is_system_frame(frame) {
                        has_non_sys = true;
                    }
                }
                has_app || has_non_sys
            }
            Self::System => {
                let frames: Vec<&str> = stack
                    .split(';')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect();
                !frames.is_empty()
                    && frames.iter().all(|f| Self::is_system_frame(f))
                    && !frames.iter().any(|f| Self::is_app_frame(f))
            }
        }
    }
}

/// Filters aggregated folded entries according to `mode` and `scope`.
pub fn filter_folded_scoped(
    raw: &str,
    mode: FoldedMode,
    scope: FoldedScope,
) -> (Vec<FoldedEntry>, u64, String) {
    let (all, _) = parse_and_aggregate_folded(raw);
    let scoped: Vec<FoldedEntry> = all
        .into_iter()
        .filter(|e| scope.matches_stack(&e.stack))
        .collect();
    let total: u64 = scoped.iter().map(|e| e.value).sum();
    let min_pct = mode.min_pct();
    let mut filtered: Vec<FoldedEntry> = scoped
        .into_iter()
        .map(|mut e| {
            e.pct = if total > 0 {
                (e.value as f64 / total as f64) * 100.0
            } else {
                0.0
            };
            e
        })
        .filter(|e| e.pct >= min_pct)
        .collect();
    if let Some(lim) = mode.limit() {
        filtered.truncate(lim);
    }
    let mut out = String::new();
    for e in &filtered {
        let _ = writeln!(out, "{} {}", e.stack, e.value);
    }
    (filtered, total, out)
}

/// Filters aggregated folded entries according to `mode` (or explicit `min_pct` / `top_n`).
pub fn filter_folded(raw: &str, mode: FoldedMode) -> (Vec<FoldedEntry>, u64, String) {
    filter_folded_scoped(raw, mode, FoldedScope::All)
}

/// Diff between a target session (`B`) and a baseline session (`A`) for one call stack.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FoldedDiffEntry {
    pub stack: String,
    pub base_value: u64,
    pub target_value: u64,
    pub delta: i64,
    pub delta_pct: f64,
}

/// Result of comparing two folded-stack captures (`target - base`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoldedDiffReport {
    pub base_total: u64,
    pub target_total: u64,
    pub total_delta: i64,
    pub total_delta_pct: f64,
    pub regressions: Vec<FoldedDiffEntry>,
    pub gains: Vec<FoldedDiffEntry>,
    pub text: String,
}

/// Computes `target - base` per stack, sorted to highlight largest regressions and gains.
pub fn diff_folded(base_raw: &str, target_raw: &str, limit: usize) -> FoldedDiffReport {
    let (base_entries, base_total) = parse_and_aggregate_folded(base_raw);
    let (target_entries, target_total) = parse_and_aggregate_folded(target_raw);

    let mut base_map: BTreeMap<String, u64> = BTreeMap::new();
    let mut target_map: BTreeMap<String, u64> = BTreeMap::new();
    for e in base_entries {
        base_map.insert(e.stack, e.value);
    }
    for e in target_entries {
        target_map.insert(e.stack, e.value);
    }

    let mut all_keys: Vec<String> = base_map.keys().chain(target_map.keys()).cloned().collect();
    all_keys.sort();
    all_keys.dedup();

    let mut regressions = Vec::new();
    let mut gains = Vec::new();
    for stack in all_keys {
        let bv = base_map.get(&stack).copied().unwrap_or(0);
        let tv = target_map.get(&stack).copied().unwrap_or(0);
        if bv == tv {
            continue;
        }
        let delta = tv as i64 - bv as i64;
        let delta_pct = if bv > 0 {
            (delta as f64 / bv as f64) * 100.0
        } else {
            100.0
        };
        let entry = FoldedDiffEntry {
            stack,
            base_value: bv,
            target_value: tv,
            delta,
            delta_pct,
        };
        if delta > 0 {
            regressions.push(entry);
        } else {
            gains.push(entry);
        }
    }
    regressions.sort_by_key(|a| std::cmp::Reverse(a.delta));
    gains.sort_by_key(|a| a.delta);
    if limit > 0 {
        regressions.truncate(limit);
        gains.truncate(limit);
    }

    let total_delta = target_total as i64 - base_total as i64;
    let total_delta_pct = if base_total > 0 {
        (total_delta as f64 / base_total as f64) * 100.0
    } else if target_total > 0 {
        100.0
    } else {
        0.0
    };

    let mut text = String::new();
    let _ = writeln!(
        text,
        "# Diff total: {:+} us ({:+.1}%) [base={} us, target={} us]",
        total_delta, total_delta_pct, base_total, target_total
    );
    if !regressions.is_empty() {
        let _ = writeln!(text, "## Regressions");
        for r in &regressions {
            let _ = writeln!(
                text,
                "+{} ({:+.1}%)  {}  [{} -> {}]",
                r.delta, r.delta_pct, r.stack, r.base_value, r.target_value
            );
        }
    }
    if !gains.is_empty() {
        let _ = writeln!(text, "## Gains");
        for g in &gains {
            let _ = writeln!(
                text,
                "{} ({:+.1}%)  {}  [{} -> {}]",
                g.delta, g.delta_pct, g.stack, g.base_value, g.target_value
            );
        }
    }

    FoldedDiffReport {
        base_total,
        target_total,
        total_delta,
        total_delta_pct,
        regressions,
        gains,
        text,
    }
}

/// Filters `log.txt`: either full content or only `WARN`/`ERROR` lines with `±context` lines.
pub fn filter_log_lines(raw: &str, errors_only: bool, context: usize, max_bytes: usize) -> String {
    let selected = if !errors_only {
        raw.to_string()
    } else {
        let lines: Vec<&str> = raw.lines().collect();
        if lines.is_empty() {
            return String::new();
        }
        let mut keep = vec![false; lines.len()];
        for (i, line) in lines.iter().enumerate() {
            let upper = line.to_ascii_uppercase();
            let hit = upper.contains("WARN")
                || upper.contains("ERROR")
                || upper.contains("PANIC")
                || upper.contains("ERREUR")
                || upper.contains("ATTENTION");
            if hit {
                let start = i.saturating_sub(context);
                let end = (i + context + 1).min(lines.len());
                for slot in &mut keep[start..end] {
                    *slot = true;
                }
            }
        }
        let mut out = String::new();
        let mut prev_kept = true;
        for (i, line) in lines.iter().enumerate() {
            if keep[i] {
                if !prev_kept && !out.is_empty() {
                    let _ = writeln!(out, "---");
                }
                let _ = writeln!(out, "{line}");
                prev_kept = true;
            } else {
                prev_kept = false;
            }
        }
        out
    };

    if max_bytes == 0 || selected.len() <= max_bytes {
        return selected;
    }
    let mut end = selected.len().min(max_bytes);
    while end > 0 && !selected.is_char_boundary(end) {
        end -= 1;
    }
    format!(
        "{}\n... [truncated to {} bytes]\n",
        &selected[..end],
        max_bytes
    )
}

/// Redacts obvious secrets (Bearer tokens, Authorization headers, API keys, cookies, passwords)
/// before exporting logs into an AI Pack.
pub fn redact_secrets(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for (idx, line) in input.lines().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let mut s = line.to_string();
        let lower = s.to_ascii_lowercase();

        // Authorization: Bearer ... / Cookie: ... / X-Api-Key: ...
        for header in [
            "authorization:",
            "cookie:",
            "set-cookie:",
            "x-api-key:",
            "xi-api-key:",
        ] {
            if let Some(pos) = lower.find(header) {
                let prefix = &s[..pos + header.len()];
                s = format!("{prefix} [REDACTED]");
                break;
            }
        }

        // Key-value secrets (`api_key=...`, `password=...`, `token=...`, `secret=...`)
        for key in [
            "api_key=",
            "apikey=",
            "password=",
            "passwd=",
            "token=",
            "secret=",
            "access_token=",
            "client_secret=",
        ] {
            let mut cur_lower = s.to_ascii_lowercase();
            let mut search_from = 0;
            while let Some(rel) = cur_lower[search_from..].find(key) {
                let pos = search_from + rel + key.len();
                let end = s[pos..]
                    .find(|c: char| {
                        c.is_whitespace() || matches!(c, '&' | ';' | ',' | '"' | '\'' | '}')
                    })
                    .map_or(s.len(), |off| pos + off);
                if end > pos && &s[pos..end] != "[REDACTED]" {
                    s.replace_range(pos..end, "[REDACTED]");
                    cur_lower = s.to_ascii_lowercase();
                    search_from = pos + "[REDACTED]".len();
                } else {
                    search_from = end.max(pos + 1);
                }
                if search_from >= s.len() {
                    break;
                }
            }
        }

        // Standalone common token prefixes (`sk-`, `ghp_`, `AIza`, `Bearer `)
        s = redact_bearer_token(&s);
        for prefix in ["sk-", "ghp_", "gho_", "AIza", "xoxb-"] {
            s = redact_prefixed_token(&s, prefix);
        }

        out.push_str(&s);
    }
    out
}

fn redact_bearer_token(s: &str) -> String {
    let lower = s.to_ascii_lowercase();
    let Some(pos) = lower.find("bearer ") else {
        return s.to_string();
    };
    let start = pos + "bearer ".len();
    let end = s[start..]
        .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ',' | ';'))
        .map_or(s.len(), |off| start + off);
    if end <= start || &s[start..end] == "[REDACTED]" {
        return s.to_string();
    }
    let mut out = s.to_string();
    out.replace_range(start..end, "[REDACTED]");
    out
}

fn redact_prefixed_token(s: &str, prefix: &str) -> String {
    let mut out = s.to_string();
    let mut from = 0;
    while let Some(rel) = out[from..].find(prefix) {
        let pos = from + rel;
        let end = out[pos..]
            .find(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_' | '.'))
            .map_or(out.len(), |off| pos + off);
        if end - pos >= prefix.len() + 8 {
            out.replace_range(pos..end, "[REDACTED]");
            from = pos + "[REDACTED]".len();
        } else {
            from = end.max(pos + 1);
        }
        if from >= out.len() {
            break;
        }
    }
    out
}

/// Estimates token count from UTF-8 byte length (conservative `~4 bytes/token`).
pub fn estimate_tokens(text: &str) -> usize {
    text.len().div_ceil(4)
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Renders a crisp, zero-dependency, `inferno`-style SVG flamegraph from folded-stack text.
/// Includes native `<title>` tooltips for every bar and handles empty captures gracefully.
pub fn render_flamegraph_svg(folded_raw: &str, title: &str) -> String {
    let (entries, total) = parse_and_aggregate_folded(folded_raw);
    let width = 1200.0f64;
    let margin = 16.0f64;
    let inner_w = width - margin * 2.0;
    let row_h = 20.0f64;
    let header_h = 44.0f64;

    if entries.is_empty() || total == 0 {
        return format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1200\" height=\"120\" viewBox=\"0 0 1200 120\">\
<rect width=\"1200\" height=\"120\" fill=\"#141416\"/>\
<text x=\"24\" y=\"42\" fill=\"#e4e4e7\" font-family=\"monospace\" font-size=\"15\" font-weight=\"600\">{}</text>\
<text x=\"24\" y=\"76\" fill=\"#a1a1aa\" font-family=\"monospace\" font-size=\"13\">No profiling samples recorded for this session.</text>\
</svg>",
            escape_xml(title)
        );
    }

    // Build merged prefix intervals sorted alphabetically per depth for classic flamegraph layout.
    #[derive(Default)]
    struct Node {
        name: String,
        value: u64,
        children: BTreeMap<String, Node>,
    }
    let mut root = Node {
        name: "all".to_string(),
        value: total,
        children: BTreeMap::new(),
    };
    for e in &entries {
        let mut cur = &mut root;
        for part in e.stack.split(';').filter(|p| !p.is_empty()) {
            let child = cur
                .children
                .entry(part.to_string())
                .or_insert_with(|| Node {
                    name: part.to_string(),
                    value: 0,
                    children: BTreeMap::new(),
                });
            child.value += e.value;
            cur = child;
        }
    }

    let mut rects = Vec::new();
    let mut max_depth = 0usize;
    fn walk(
        node: &Node,
        depth: usize,
        x: f64,
        w: f64,
        rects: &mut Vec<(usize, f64, f64, String, u64)>,
        max_depth: &mut usize,
    ) {
        if w < 1.5 {
            return;
        }
        if depth > *max_depth {
            *max_depth = depth;
        }
        rects.push((depth, x, w, node.name.clone(), node.value));
        let mut cx = x;
        for child in node.children.values() {
            let cw = w * (child.value as f64 / node.value.max(1) as f64);
            if cw >= 1.5 {
                walk(child, depth + 1, cx, cw, rects, max_depth);
            }
            cx += cw;
        }
    }
    walk(&root, 0, margin, inner_w, &mut rects, &mut max_depth);

    let height = header_h + ((max_depth + 2) as f64) * row_h + 16.0;
    let mut svg = String::new();
    let _ = write!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\
<style>\
.fg-label {{ font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 11px; fill: #101014; pointer-events: none; }}\
.fg-bar:hover rect {{ stroke: #ffffff; stroke-width: 1; opacity: 0.92; }}\
</style>\
<rect width=\"{width}\" height=\"{height}\" fill=\"#141416\"/>\
<text x=\"{margin}\" y=\"27\" fill=\"#f4f4f5\" font-family=\"ui-monospace, monospace\" font-size=\"14\" font-weight=\"600\">{} ({:.1} ms total)</text>",
        escape_xml(title),
        total as f64 / 1000.0
    );

    for (depth, x, w, name, val) in rects {
        let y = header_h + (max_depth.saturating_sub(depth)) as f64 * row_h;
        let pct = (val as f64 / total as f64) * 100.0;
        let hash = name
            .bytes()
            .fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
        let r = 210 + (hash % 40);
        let g = 90 + ((hash >> 5) % 115);
        let b = 40 + ((hash >> 11) % 60);
        let color = if depth == 0 {
            "#4f8dff".to_string()
        } else {
            format!("rgb({r},{g},{b})")
        };
        let escaped = escape_xml(&name);
        let label_limit = ((w - 8.0) / 6.6).max(0.0) as usize;
        let label = if w >= 38.0 && label_limit >= 3 {
            if name.chars().count() > label_limit {
                let short: String = name.chars().take(label_limit.saturating_sub(1)).collect();
                format!("{}…", escape_xml(&short))
            } else {
                escaped.clone()
            }
        } else {
            String::new()
        };
        let _ = write!(
            svg,
            "<g class=\"fg-bar\"><title>{escaped} — {val} us ({pct:.2}%)</title>\
<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{:.1}\" rx=\"2\" fill=\"{color}\"/>",
            row_h - 1.5
        );
        if !label.is_empty() {
            let _ = write!(
                svg,
                "<text class=\"fg-label\" x=\"{:.1}\" y=\"{:.1}\">{label}</text>",
                x + 4.0,
                y + row_h - 6.0
            );
        }
        svg.push_str("</g>");
    }
    svg.push_str("</svg>");
    svg
}
