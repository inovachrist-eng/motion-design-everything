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

/// Classifies a profiling frame name into a Motion Studio subsystem or runtime category.
pub fn classify_subsystem(name: &str) -> &'static str {
    let low = name.trim().to_ascii_lowercase();
    let norm = low.replace('-', "_");
    if norm.contains("ms_procedural_world") || norm.contains("procedural_world") {
        "ms_procedural_world"
    } else if norm.contains("ms_uv_atlas") || norm.contains("uv_atlas") {
        "ms_uv_atlas"
    } else if norm.contains("ms_mde_lang")
        || norm.contains("mde_lang")
        || norm.contains("compile_mdsl")
    {
        "ms_mde_lang"
    } else if norm.contains("ms_physics") || norm.contains("physics") {
        "ms_physics"
    } else if norm.contains("ms_scene") || norm.contains("render_3d") {
        "ms_scene"
    } else if norm.contains("ms_audio") {
        "ms_audio"
    } else if norm.contains("ms_2d") {
        "ms_2d"
    } else if norm.contains("ms_films") {
        "ms_films"
    } else if norm.contains("ms_app") {
        "ms_app"
    } else if norm.contains("ms_api") {
        "ms_api"
    } else if norm.contains("ms_db") || norm.contains("sqlx") || norm.contains("sqlite") {
        "ms_db"
    } else if norm.contains("egui")
        || norm.contains("eframe")
        || norm.contains("winit")
        || norm.contains("glutin")
        || norm.contains("accesskit")
        || norm.contains("softbuffer")
    {
        "ui_egui"
    } else if norm.contains("wgpu")
        || norm.contains("dx12")
        || norm.contains("vulkan")
        || norm.contains("metal")
        || norm.contains("naga")
        || norm.contains("shader")
    {
        "wgpu_gpu"
    } else {
        "other"
    }
}

fn hotspot_severity(self_pct: f64) -> &'static str {
    if self_pct >= 20.0 {
        "critical"
    } else if self_pct >= 10.0 {
        "high"
    } else if self_pct >= 3.0 {
        "moderate"
    } else {
        "low"
    }
}

/// Per-function CPU cost metrics derived from folded call stacks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FunctionHotspot {
    pub name: String,
    pub category: String,
    pub self_us: u64,
    pub self_pct: f64,
    pub inclusive_us: u64,
    pub inclusive_pct: f64,
    pub stack_count: usize,
    pub max_depth: usize,
    pub top_callers: Vec<String>,
    pub severity: String,
}

/// Aggregated exclusive cost for one Motion Studio subsystem / runtime category.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubsystemCost {
    pub category: String,
    pub self_us: u64,
    pub self_pct: f64,
    pub function_count: usize,
}

/// Full hotspot analysis report computed from folded-stack profiling data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HotspotReport {
    pub scope: String,
    pub total_us: u64,
    pub unique_functions: usize,
    pub bottleneck_count: usize,
    pub top_by_self: Vec<FunctionHotspot>,
    pub top_by_inclusive: Vec<FunctionHotspot>,
    pub subsystems: Vec<SubsystemCost>,
}

/// Analyzes folded call stacks (`a;b;c value`) for a given scope into per-function
/// self/inclusive hotspots, top direct callers, severity ratings, and subsystem costs.
pub fn analyze_hotspots(raw_folded: &str, scope: FoldedScope) -> HotspotReport {
    let (all_entries, _) = parse_and_aggregate_folded(raw_folded);
    let scoped: Vec<FoldedEntry> = all_entries
        .into_iter()
        .filter(|e| scope.matches_stack(&e.stack))
        .collect();
    let total_us: u64 = scoped.iter().map(|e| e.value).sum();

    if scoped.is_empty() || total_us == 0 {
        return HotspotReport {
            scope: scope.as_str().to_string(),
            total_us: 0,
            unique_functions: 0,
            bottleneck_count: 0,
            top_by_self: Vec::new(),
            top_by_inclusive: Vec::new(),
            subsystems: Vec::new(),
        };
    }

    #[derive(Default)]
    struct FnAgg {
        self_us: u64,
        inclusive_us: u64,
        stack_count: usize,
        max_depth: usize,
        callers: BTreeMap<String, u64>,
    }

    let mut fn_map: BTreeMap<String, FnAgg> = BTreeMap::new();
    for entry in &scoped {
        let frames: Vec<&str> = entry
            .stack
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if frames.is_empty() {
            continue;
        }
        let leaf_idx = frames.len() - 1;
        let mut seen_in_stack: Vec<&str> = Vec::with_capacity(frames.len());
        for (idx, frame) in frames.iter().enumerate() {
            let agg = fn_map.entry((*frame).to_string()).or_default();
            let depth = idx + 1;
            if depth > agg.max_depth {
                agg.max_depth = depth;
            }
            if !seen_in_stack.contains(frame) {
                agg.inclusive_us += entry.value;
                agg.stack_count += 1;
                seen_in_stack.push(frame);
            }
            if idx == leaf_idx {
                agg.self_us += entry.value;
            }
            if idx > 0 {
                let caller = frames[idx - 1];
                *agg.callers.entry(caller.to_string()).or_insert(0) += entry.value;
            }
        }
    }

    let mut sub_map: BTreeMap<&'static str, (u64, usize)> = BTreeMap::new();
    let mut all_hotspots: Vec<FunctionHotspot> = Vec::with_capacity(fn_map.len());
    let mut bottleneck_count = 0usize;

    for (name, agg) in fn_map {
        let category = classify_subsystem(&name);
        let self_pct = (agg.self_us as f64 / total_us as f64) * 100.0;
        let inclusive_pct = (agg.inclusive_us as f64 / total_us as f64) * 100.0;
        let severity = hotspot_severity(self_pct);
        if matches!(severity, "critical" | "high") {
            bottleneck_count += 1;
        }
        let sub_entry = sub_map.entry(category).or_insert((0, 0));
        sub_entry.0 += agg.self_us;
        sub_entry.1 += 1;

        let mut callers: Vec<(String, u64)> = agg.callers.into_iter().collect();
        callers.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let top_callers = callers.into_iter().take(5).map(|(c, _)| c).collect();

        all_hotspots.push(FunctionHotspot {
            name,
            category: category.to_string(),
            self_us: agg.self_us,
            self_pct,
            inclusive_us: agg.inclusive_us,
            inclusive_pct,
            stack_count: agg.stack_count,
            max_depth: agg.max_depth,
            top_callers,
            severity: severity.to_string(),
        });
    }

    let unique_functions = all_hotspots.len();

    let mut top_by_self = all_hotspots.clone();
    top_by_self.sort_by(|a, b| {
        b.self_us
            .cmp(&a.self_us)
            .then_with(|| b.inclusive_us.cmp(&a.inclusive_us))
            .then_with(|| a.name.cmp(&b.name))
    });
    top_by_self.truncate(30);

    let mut top_by_inclusive = all_hotspots;
    top_by_inclusive.sort_by(|a, b| {
        b.inclusive_us
            .cmp(&a.inclusive_us)
            .then_with(|| b.self_us.cmp(&a.self_us))
            .then_with(|| a.name.cmp(&b.name))
    });
    top_by_inclusive.truncate(30);

    let mut subsystems: Vec<SubsystemCost> = sub_map
        .into_iter()
        .map(|(category, (self_us, function_count))| SubsystemCost {
            category: category.to_string(),
            self_us,
            self_pct: (self_us as f64 / total_us as f64) * 100.0,
            function_count,
        })
        .collect();
    subsystems.sort_by(|a, b| {
        b.self_us
            .cmp(&a.self_us)
            .then_with(|| a.category.cmp(&b.category))
    });

    HotspotReport {
        scope: scope.as_str().to_string(),
        total_us,
        unique_functions,
        bottleneck_count,
        top_by_self,
        top_by_inclusive,
        subsystems,
    }
}

/// Minimum duration (in milliseconds) counted in `LogDiagnostics::slow_op_count`.
const SLOW_OP_THRESHOLD_MS: f64 = 50.0;

/// Grouped repeated `ERROR`/`WARN`/`PANIC` log signature (redacted and normalized).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogSignature {
    pub message: String,
    pub level: String,
    pub count: usize,
    pub first_seen: Option<String>,
    pub last_seen: Option<String>,
}

/// One duration-bearing operation extracted from `log.txt`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlowOpEntry {
    pub duration_ms: f64,
    pub summary: String,
    pub line_number: usize,
}

/// Structured diagnostics extracted from raw session logs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogDiagnostics {
    pub total_lines: usize,
    pub error_count: usize,
    pub warn_count: usize,
    pub info_count: usize,
    pub panic_count: usize,
    pub slow_op_count: usize,
    pub top_signatures: Vec<LogSignature>,
    pub slowest_ops: Vec<SlowOpEntry>,
    pub resource_highlights: Vec<String>,
}

fn has_level_token(upper: &str, token: &str) -> bool {
    let mut from = 0;
    let bytes = upper.as_bytes();
    while let Some(rel) = upper[from..].find(token) {
        let pos = from + rel;
        let before_ok = pos == 0 || matches!(bytes[pos - 1], b' ' | b'\t' | b'[');
        let end = pos + token.len();
        let after_ok = end == bytes.len()
            || matches!(bytes[end], b' ' | b'\t' | b']' | b':' | b'-')
            || (token == "WARN" && upper[end..].starts_with("ING"));
        if before_ok && after_ok {
            return true;
        }
        from = end;
    }
    false
}

fn extract_timestamp(line: &str) -> (Option<String>, &str) {
    let trimmed = line.trim();
    let b = trimmed.as_bytes();
    let has_iso_prefix = b.len() >= 19
        && b[0..4].iter().all(|c| c.is_ascii_digit())
        && b[4] == b'-'
        && b[5..7].iter().all(|c| c.is_ascii_digit())
        && b[7] == b'-'
        && b[8..10].iter().all(|c| c.is_ascii_digit())
        && matches!(b[10], b' ' | b'T')
        && b[11..13].iter().all(|c| c.is_ascii_digit())
        && b[13] == b':'
        && b[14..16].iter().all(|c| c.is_ascii_digit())
        && b[16] == b':'
        && b[17..19].iter().all(|c| c.is_ascii_digit());
    if !has_iso_prefix {
        return (None, trimmed);
    }
    let mut end = 19;
    if end < b.len() && b[end] == b'.' {
        let frac_start = end + 1;
        let mut frac_end = frac_start;
        while frac_end < b.len() && b[frac_end].is_ascii_digit() {
            frac_end += 1;
        }
        if frac_end > frac_start {
            end = frac_end;
        }
    }
    if end < b.len() && b[end] == b'Z' {
        end += 1;
    } else if end + 6 <= b.len()
        && matches!(b[end], b'+' | b'-')
        && b[end + 1..end + 3].iter().all(|c| c.is_ascii_digit())
        && b[end + 3] == b':'
        && b[end + 4..end + 6].iter().all(|c| c.is_ascii_digit())
    {
        end += 6;
    }
    (
        Some(trimmed[..end].to_string()),
        trimmed[end..].trim_start(),
    )
}

fn is_uuid_bytes(b: &[u8]) -> bool {
    b.len() == 36
        && b[8] == b'-'
        && b[13] == b'-'
        && b[18] == b'-'
        && b[23] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| matches!(i, 8 | 13 | 18 | 23) || c.is_ascii_hexdigit())
}

fn strip_leading_level_prefix(s: &str) -> &str {
    let trimmed = s.trim_start();
    for prefix in [
        "[PANIC]",
        "[ERROR]",
        "[WARNING]",
        "[WARN]",
        "PANIC:",
        "ERROR:",
        "WARNING:",
        "WARN:",
    ] {
        if trimmed.len() >= prefix.len() && trimmed[..prefix.len()].eq_ignore_ascii_case(prefix) {
            return trimmed[prefix.len()..].trim_start();
        }
    }
    trimmed
}

fn normalize_log_signature(body: &str) -> String {
    let redacted = redact_secrets(body);
    let stripped = strip_leading_level_prefix(&redacted);
    let bytes = stripped.as_bytes();
    let mut out = String::with_capacity(stripped.len());
    let mut i = 0;

    while i < bytes.len() {
        let ch = stripped[i..].chars().next().unwrap_or(' ');
        if ch.is_whitespace() {
            if !out.ends_with(' ') && !out.is_empty() {
                out.push(' ');
            }
            i += ch.len_utf8();
            continue;
        }
        // Check UUIDs starting at a token boundary
        let prev_is_word = i > 0 && bytes[i - 1].is_ascii_alphanumeric();
        if !prev_is_word && i + 36 <= bytes.len() && is_uuid_bytes(&bytes[i..i + 36]) {
            let after_ok = i + 36 == bytes.len() || !bytes[i + 36].is_ascii_alphanumeric();
            if after_ok {
                out.push_str("<uuid>");
                i += 36;
                continue;
            }
        }
        // Check hex literals (0x...)
        if !prev_is_word
            && i + 3 <= bytes.len()
            && bytes[i] == b'0'
            && matches!(bytes[i + 1], b'x' | b'X')
            && bytes[i + 2].is_ascii_hexdigit()
        {
            let mut end = i + 2;
            while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                end += 1;
            }
            out.push_str("0x*");
            i = end;
            continue;
        }
        // Normalize numeric values (preserving crate names like `ms_2d` or `dx12`)
        if ch.is_ascii_digit() {
            let mut end = i;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            if end + 1 < bytes.len() && bytes[end] == b'.' && bytes[end + 1].is_ascii_digit() {
                end += 1;
                while end < bytes.len() && bytes[end].is_ascii_digit() {
                    end += 1;
                }
            }
            let prev_is_alpha = i > 0 && bytes[i - 1].is_ascii_alphabetic();
            let rest_lower = stripped[end..].to_ascii_lowercase();
            let unit_suffix = ["ms", "us", "µs", "kb", "mb", "gb", "s", "%"]
                .iter()
                .find(|u| {
                    if let Some(after_u) = rest_lower.strip_prefix(*u) {
                        after_u.is_empty()
                            || !after_u
                                .chars()
                                .next()
                                .is_some_and(|c| c.is_ascii_alphabetic())
                    } else {
                        false
                    }
                });
            let after_is_delim =
                end == bytes.len() || !bytes[end].is_ascii_alphabetic() || unit_suffix.is_some();
            if !prev_is_alpha && after_is_delim {
                out.push_str("<n>");
                i = end;
                continue;
            }
            out.push_str(&stripped[i..end]);
            i = end;
            continue;
        }
        out.push(ch);
        i += ch.len_utf8();
    }

    let trimmed = out.trim();
    truncate_chars(trimmed, 180)
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

fn contains_word(lower: &str, word: &str) -> bool {
    let bytes = lower.as_bytes();
    let mut from = 0;
    while let Some(rel) = lower[from..].find(word) {
        let pos = from + rel;
        let end = pos + word.len();
        let before_ok = pos == 0 || !bytes[pos - 1].is_ascii_alphabetic();
        let after_ok = end == bytes.len() || !bytes[end].is_ascii_alphabetic();
        if before_ok && after_ok {
            return true;
        }
        from = end;
    }
    false
}

fn parse_number_and_unit_ms(s: &str, default_unit_ms: bool) -> Option<(f64, usize)> {
    let bytes = s.as_bytes();
    let mut end = 0;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    if end == 0 {
        return None;
    }
    if end + 1 < bytes.len() && bytes[end] == b'.' && bytes[end + 1].is_ascii_digit() {
        end += 1;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
    }
    let value = s[..end].parse::<f64>().ok()?;
    if !value.is_finite() || value <= 0.0 {
        return None;
    }
    let rest = &s[end..];
    let rest_low = rest.to_ascii_lowercase();
    let check_boundary = |suffix_len: usize| -> bool {
        let after = &rest[suffix_len..];
        after
            .chars()
            .next()
            .is_none_or(|c| !c.is_ascii_alphabetic())
    };
    if rest_low.starts_with("ms") && check_boundary(2) {
        Some((value, end + 2))
    } else if rest_low.starts_with("us") && check_boundary(2) {
        Some((value / 1000.0, end + 2))
    } else if let Some(stripped) = rest.strip_prefix("µs") {
        if stripped
            .chars()
            .next()
            .is_none_or(|c| !c.is_ascii_alphabetic())
        {
            Some((value / 1000.0, end + "µs".len()))
        } else {
            None
        }
    } else if rest_low.starts_with('s') && check_boundary(1) {
        Some((value * 1000.0, end + 1))
    } else if default_unit_ms
        && rest
            .chars()
            .next()
            .is_none_or(|c| !c.is_ascii_alphabetic() && c != '%')
    {
        Some((value, end))
    } else {
        None
    }
}

fn extract_duration_ms(line: &str) -> Option<f64> {
    let (_, body) = extract_timestamp(line);
    let lower = body.to_ascii_lowercase();
    let bytes = body.as_bytes();
    let mut best: Option<f64> = None;

    // Explicit key=value forms (`duration_ms=...`, `elapsed_ms=...`, `duration_us=...`, `elapsed=...`).
    for (key, scale_if_bare) in [
        ("duration_ms=", Some(1.0)),
        ("duration_ms:", Some(1.0)),
        ("elapsed_ms=", Some(1.0)),
        ("elapsed_ms:", Some(1.0)),
        ("duration_us=", Some(0.001)),
        ("elapsed_us=", Some(0.001)),
        ("elapsed=", Some(1.0)),
        ("elapsed:", Some(1.0)),
    ] {
        let mut from = 0;
        while let Some(rel) = lower[from..].find(key) {
            let start = from + rel + key.len();
            let val_slice = body[start..].trim_start();
            let skip_ws = body[start..].len() - val_slice.len();
            if let Some((ms, _)) = parse_number_and_unit_ms(val_slice, false) {
                best = Some(best.map_or(ms, |prev| prev.max(ms)));
            } else if let Some(scale) = scale_if_bare {
                if let Some((bare, _)) = parse_number_and_unit_ms(val_slice, true) {
                    let ms = bare * scale;
                    if ms.is_finite() && ms > 0.0 {
                        best = Some(best.map_or(ms, |prev| prev.max(ms)));
                    }
                }
            }
            from = (start + skip_ws).max(start + 1);
            if from >= lower.len() {
                break;
            }
        }
    }

    // Inline suffixed durations (`123.4ms`, `45ms`, `2.3s`, `1500us`, `1500µs`).
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let prev_is_word = i > 0
                && (bytes[i - 1].is_ascii_alphabetic() || matches!(bytes[i - 1], b'_' | b'.'));
            if !prev_is_word {
                if let Some((ms, consumed)) = parse_number_and_unit_ms(&body[i..], false) {
                    best = Some(best.map_or(ms, |prev| prev.max(ms)));
                    i += consumed;
                    continue;
                }
            }
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            continue;
        }
        let ch_len = body[i..].chars().next().map_or(1, char::len_utf8);
        i += ch_len;
    }

    best
}

fn level_priority(level: &str) -> u8 {
    match level {
        "PANIC" => 3,
        "ERROR" => 2,
        "WARN" => 1,
        _ => 0,
    }
}

/// Parses raw session logs to produce level counts, grouped redacted error/warning
/// signatures, slowest duration-bearing operations, and resource highlight lines.
pub fn analyze_log_diagnostics(raw_log: &str) -> LogDiagnostics {
    let mut total_lines = 0usize;
    let mut error_count = 0usize;
    let mut warn_count = 0usize;
    let mut info_count = 0usize;
    let mut panic_count = 0usize;

    let mut sig_map: BTreeMap<(String, String), LogSignature> = BTreeMap::new();
    let mut all_ops: Vec<SlowOpEntry> = Vec::new();
    let mut resource_highlights: Vec<String> = Vec::new();
    let mut seen_resources: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();

    for (idx, raw_line) in raw_log.lines().enumerate() {
        let line_number = idx + 1;
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        total_lines += 1;

        let (ts, body) = extract_timestamp(trimmed);
        let upper = trimmed.to_ascii_uppercase();
        let is_panic = upper.contains("PANIC");
        let is_error = has_level_token(&upper, "ERROR") || upper.contains("ERREUR");
        let is_warn = has_level_token(&upper, "WARN") || upper.contains("ATTENTION");
        let is_info = has_level_token(&upper, "INFO");

        let sig_level = if is_panic {
            panic_count += 1;
            if is_error {
                error_count += 1;
            }
            Some("PANIC")
        } else if is_error {
            error_count += 1;
            Some("ERROR")
        } else if is_warn {
            warn_count += 1;
            Some("WARN")
        } else {
            if is_info {
                info_count += 1;
            }
            None
        };

        if let Some(level) = sig_level {
            let normalized = normalize_log_signature(body);
            if !normalized.is_empty() {
                let key = (level.to_string(), normalized.clone());
                let entry = sig_map.entry(key).or_insert_with(|| LogSignature {
                    message: normalized,
                    level: level.to_string(),
                    count: 0,
                    first_seen: ts.clone(),
                    last_seen: ts.clone(),
                });
                entry.count += 1;
                if entry.first_seen.is_none() {
                    entry.first_seen = ts.clone();
                }
                if ts.is_some() {
                    entry.last_seen = ts.clone();
                }
            }
        }

        if let Some(duration_ms) = extract_duration_ms(trimmed) {
            let summary = truncate_chars(&redact_secrets(body), 220);
            all_ops.push(SlowOpEntry {
                duration_ms,
                summary,
                line_number,
            });
        }

        if resource_highlights.len() < 15 {
            let lower = body.to_ascii_lowercase();
            let has_resource_hint = ["rss", "ram", "vram", "cpu", "fps", "memory", "peak"]
                .iter()
                .any(|kw| contains_word(&lower, kw));
            if has_resource_hint {
                let redacted = truncate_chars(&redact_secrets(trimmed), 240);
                if seen_resources.insert(redacted.clone()) {
                    resource_highlights.push(redacted);
                }
            }
        }
    }

    let slow_op_count = all_ops
        .iter()
        .filter(|op| op.duration_ms >= SLOW_OP_THRESHOLD_MS)
        .count();

    all_ops.sort_by(|a, b| {
        b.duration_ms
            .total_cmp(&a.duration_ms)
            .then_with(|| a.line_number.cmp(&b.line_number))
    });
    all_ops.truncate(20);

    let mut top_signatures: Vec<LogSignature> = sig_map.into_values().collect();
    top_signatures.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| level_priority(&b.level).cmp(&level_priority(&a.level)))
            .then_with(|| a.message.cmp(&b.message))
    });
    top_signatures.truncate(25);

    LogDiagnostics {
        total_lines,
        error_count,
        warn_count,
        info_count,
        panic_count,
        slow_op_count,
        top_signatures,
        slowest_ops: all_ops,
        resource_highlights,
    }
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

fn subsystem_bar_color(category: &str, name: &str) -> String {
    let hash = name
        .bytes()
        .fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
    let jitter = |base: u8, span: u32| -> u8 { base.saturating_add((hash % span) as u8) };
    let (r, g, b) = match category {
        "ms_scene" => (jitter(215, 35), jitter(90, 35), jitter(60, 25)),
        "ms_films" => (jitter(220, 30), jitter(135, 35), jitter(45, 25)),
        "ms_2d" => (jitter(215, 30), jitter(175, 35), jitter(50, 25)),
        "ms_audio" => (jitter(70, 35), jitter(175, 35), jitter(135, 30)),
        "ms_physics" => (jitter(155, 35), jitter(110, 35), jitter(215, 30)),
        "ms_procedural_world" => (jitter(115, 35), jitter(185, 35), jitter(80, 25)),
        "ms_uv_atlas" => (jitter(65, 35), jitter(175, 35), jitter(200, 35)),
        "ms_mde_lang" => (jitter(210, 35), jitter(105, 35), jitter(165, 35)),
        "ms_app" => (jitter(90, 35), jitter(150, 35), jitter(220, 30)),
        "ms_api" => (jitter(110, 35), jitter(135, 35), jitter(225, 25)),
        "ms_db" => (jitter(120, 30), jitter(145, 30), jitter(195, 30)),
        "wgpu_gpu" => (jitter(220, 30), jitter(75, 30), jitter(95, 30)),
        "ui_egui" => (jitter(135, 30), jitter(145, 30), jitter(160, 30)),
        _ => (jitter(200, 35), jitter(145, 35), jitter(95, 30)),
    };
    format!("rgb({r},{g},{b})")
}

/// Renders a crisp, zero-dependency, `inferno`-style SVG flamegraph from folded-stack text.
/// Includes a header hotspot summary and rich native `<title>` tooltips for every bar.
pub fn render_flamegraph_svg(folded_raw: &str, title: &str) -> String {
    let (entries, total) = parse_and_aggregate_folded(folded_raw);
    let width = 1200.0f64;
    let margin = 16.0f64;
    let inner_w = width - margin * 2.0;
    let row_h = 20.0f64;
    let header_h = 62.0f64;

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

    let report = analyze_hotspots(folded_raw, FoldedScope::All);
    let top_fn_summary = report
        .top_by_self
        .first()
        .map(|h| format!("{} ({:.1}% self)", h.name, h.self_pct))
        .unwrap_or_else(|| "none".to_string());
    let top_sub_summary = report
        .subsystems
        .first()
        .map(|s| format!("{} ({:.1}%)", s.category, s.self_pct))
        .unwrap_or_else(|| "none".to_string());

    // Build merged prefix intervals sorted alphabetically per depth for classic flamegraph layout.
    #[derive(Default)]
    struct Node {
        name: String,
        stack: String,
        value: u64,
        self_value: u64,
        children: BTreeMap<String, Node>,
    }
    let mut root = Node {
        name: "all".to_string(),
        stack: "all".to_string(),
        value: total,
        self_value: 0,
        children: BTreeMap::new(),
    };
    for e in &entries {
        let mut cur = &mut root;
        let parts: Vec<&str> = e.stack.split(';').filter(|p| !p.is_empty()).collect();
        for (idx, part) in parts.iter().enumerate() {
            let full_stack = if cur.stack == "all" {
                (*part).to_string()
            } else {
                format!("{};{part}", cur.stack)
            };
            let child = cur
                .children
                .entry((*part).to_string())
                .or_insert_with(|| Node {
                    name: (*part).to_string(),
                    stack: full_stack,
                    value: 0,
                    self_value: 0,
                    children: BTreeMap::new(),
                });
            child.value += e.value;
            if idx + 1 == parts.len() {
                child.self_value += e.value;
            }
            cur = child;
        }
    }

    struct BarRect {
        depth: usize,
        x: f64,
        w: f64,
        name: String,
        stack: String,
        value: u64,
        self_value: u64,
    }

    let mut rects = Vec::new();
    let mut max_depth = 0usize;
    fn walk(
        node: &Node,
        depth: usize,
        x: f64,
        w: f64,
        rects: &mut Vec<BarRect>,
        max_depth: &mut usize,
    ) {
        if w < 1.5 {
            return;
        }
        if depth > *max_depth {
            *max_depth = depth;
        }
        rects.push(BarRect {
            depth,
            x,
            w,
            name: node.name.clone(),
            stack: node.stack.clone(),
            value: node.value,
            self_value: node.self_value,
        });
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

    let total_ms = total as f64 / 1000.0;
    let summary_line = format!(
        "Total: {total_ms:.1} ms | #1 Hotspot: {top_fn_summary} | Top subsystem: {top_sub_summary}"
    );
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
<text x=\"{margin}\" y=\"25\" fill=\"#f4f4f5\" font-family=\"ui-monospace, monospace\" font-size=\"14\" font-weight=\"600\">{} ({total_ms:.1} ms total)</text>\
<text x=\"{margin}\" y=\"45\" fill=\"#a1a1aa\" font-family=\"ui-monospace, monospace\" font-size=\"11.5\">{}</text>",
        escape_xml(title),
        escape_xml(&summary_line),
    );

    for bar in rects {
        let y = header_h + (max_depth.saturating_sub(bar.depth)) as f64 * row_h;
        let inc_pct = (bar.value as f64 / total as f64) * 100.0;
        let inc_ms = bar.value as f64 / 1000.0;
        let self_pct = (bar.self_value as f64 / total as f64) * 100.0;
        let self_ms = bar.self_value as f64 / 1000.0;
        let category = if bar.depth == 0 {
            "all"
        } else {
            classify_subsystem(&bar.name)
        };
        let color = if bar.depth == 0 {
            "#4f8dff".to_string()
        } else {
            subsystem_bar_color(category, &bar.name)
        };
        let escaped_name = escape_xml(&bar.name);
        let escaped_stack = escape_xml(&bar.stack);
        let label_limit = ((bar.w - 8.0) / 6.6).max(0.0) as usize;
        let label = if bar.w >= 38.0 && label_limit >= 3 {
            if bar.name.chars().count() > label_limit {
                let short: String = bar
                    .name
                    .chars()
                    .take(label_limit.saturating_sub(1))
                    .collect();
                format!("{}…", escape_xml(&short))
            } else {
                escaped_name.clone()
            }
        } else {
            String::new()
        };
        let _ = write!(
            svg,
            "<g class=\"fg-bar\"><title>{escaped_name} [{category}] — inclusive: {inc_ms:.2} ms ({inc_pct:.2}%), self: {self_ms:.2} ms ({self_pct:.2}%), depth: {}&#10;Stack: {escaped_stack}</title>\
<rect x=\"{:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"2\" fill=\"{color}\"/>",
            bar.depth,
            bar.x,
            bar.w,
            row_h - 1.5
        );
        if !label.is_empty() {
            let _ = write!(
                svg,
                "<text class=\"fg-label\" x=\"{:.1}\" y=\"{:.1}\">{label}</text>",
                bar.x + 4.0,
                y + row_h - 6.0
            );
        }
        svg.push_str("</g>");
    }
    svg.push_str("</svg>");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyze_hotspots_computes_self_inclusive_callers_subsystems_and_severity() {
        let folded = "\
ms_app::frame_ui;ms_scene::render_pass;wgpu::queue_submit 50000
ms_app::frame_ui;ms_scene::render_pass;ms_scene::shade 30000
ms_app::frame_ui;ms_audio::mix 12000
ms_app::frame_ui;ms_audio::mix;ms_audio::mix 3000
ms_app::frame_ui;ms_films::encode 5000
";
        let report = analyze_hotspots(folded, FoldedScope::All);
        assert_eq!(report.scope, "all");
        assert_eq!(report.total_us, 100_000);
        assert_eq!(report.unique_functions, 6);
        assert_eq!(report.bottleneck_count, 3); // queue_submit 50% (critical), shade 30% (critical), mix 15% (high)

        let top0 = &report.top_by_self[0];
        assert_eq!(top0.name, "wgpu::queue_submit");
        assert_eq!(top0.category, "wgpu_gpu");
        assert_eq!(top0.self_us, 50_000);
        assert!((top0.self_pct - 50.0).abs() < 1e-6);
        assert_eq!(top0.inclusive_us, 50_000);
        assert_eq!(top0.max_depth, 3);
        assert_eq!(top0.severity, "critical");
        assert_eq!(top0.top_callers, vec!["ms_scene::render_pass"]);

        let shade = report
            .top_by_self
            .iter()
            .find(|h| h.name == "ms_scene::shade")
            .unwrap();
        assert_eq!(shade.severity, "critical");
        assert_eq!(shade.category, "ms_scene");

        // Recursive self-call must not double-count inclusive_us
        let mix = report
            .top_by_self
            .iter()
            .find(|h| h.name == "ms_audio::mix")
            .unwrap();
        assert_eq!(mix.self_us, 15_000);
        assert_eq!(mix.inclusive_us, 15_000);
        assert_eq!(mix.severity, "high");
        assert_eq!(mix.stack_count, 2);

        let films = report
            .top_by_self
            .iter()
            .find(|h| h.name == "ms_films::encode")
            .unwrap();
        assert_eq!(films.severity, "moderate");

        let frame_ui = &report.top_by_inclusive[0];
        assert_eq!(frame_ui.name, "ms_app::frame_ui");
        assert_eq!(frame_ui.inclusive_us, 100_000);
        assert_eq!(frame_ui.self_us, 0);
        assert_eq!(frame_ui.severity, "low");

        assert_eq!(report.subsystems[0].category, "wgpu_gpu");
        assert_eq!(report.subsystems[0].self_us, 50_000);
        let sum_sub: u64 = report.subsystems.iter().map(|s| s.self_us).sum();
        assert_eq!(sum_sub, report.total_us);
    }

    #[test]
    fn analyze_log_diagnostics_groups_signatures_extracts_durations_and_redacts() {
        let log = "\
2027-01-02 10:00:01.000 [INFO] ms_app: started with ram_peak_mb=420 vram=256MB
2027-01-02 10:00:02.000 [WARN] ms_api: slow request id=123 elapsed=1500us
2027-01-02 10:00:03.000 [ERROR] ms_db: timeout after 123.4ms Authorization: Bearer topsecret99
2027-01-02 10:00:04.000 [ERROR] ms_db: timeout after 245.6ms Authorization: Bearer othersecret
2027-01-02 10:00:05.000 [INFO] ms_scene: frame render took 2.3s avg_fps=24
2027-01-02 10:00:06.000 [INFO] ms_app: program parameter ok
2027-01-02 10:00:07.000 [ERROR] panicked at src/worker.rs:12:3 token=abcd1234
2027-01-02 10:00:08.000 [INFO] ms_api: export duration_ms=45ms
2027-01-02 10:00:09.000 [INFO] ms_api: cache query duration_ms=88.5
2027-01-02 10:00:10.000 [WARN] ms_2d: utf8 café éàü id=550e8400-e29b-41d4-a716-446655440000
";
        let diag = analyze_log_diagnostics(log);
        assert_eq!(diag.total_lines, 10);
        assert_eq!(diag.panic_count, 1);
        assert_eq!(diag.error_count, 3);
        assert_eq!(diag.warn_count, 2);
        assert_eq!(diag.info_count, 5);
        // Ops >= 50ms: 123.4ms, 245.6ms, 2.3s (2300ms), 88.5ms
        assert_eq!(diag.slow_op_count, 4);

        // Top repeated signature is the redacted timeout error (count 2)
        let top_sig = &diag.top_signatures[0];
        assert_eq!(top_sig.level, "ERROR");
        assert_eq!(top_sig.count, 2);
        assert!(top_sig.message.contains("[REDACTED]"));
        assert!(!top_sig.message.contains("topsecret99"));
        assert!(!top_sig.message.contains("othersecret"));
        assert_eq!(
            top_sig.first_seen.as_deref(),
            Some("2027-01-02 10:00:03.000")
        );
        assert_eq!(
            top_sig.last_seen.as_deref(),
            Some("2027-01-02 10:00:04.000")
        );

        // UUID normalized in UTF-8 line without panicking
        assert!(diag
            .top_signatures
            .iter()
            .any(|s| s.message.contains("<uuid>") && s.message.contains("ms_2d")));

        // Slowest ops sorted desc: 2300ms, 245.6ms, 123.4ms, 88.5ms, 45ms, 1.5ms
        assert_eq!(diag.slowest_ops.len(), 6);
        assert!((diag.slowest_ops[0].duration_ms - 2300.0).abs() < 1e-6);
        assert_eq!(diag.slowest_ops[0].line_number, 5);
        assert!((diag.slowest_ops[1].duration_ms - 245.6).abs() < 1e-6);
        assert!((diag.slowest_ops[5].duration_ms - 1.5).abs() < 1e-6);

        // No secrets leak in slowest_ops summaries
        assert!(diag
            .slowest_ops
            .iter()
            .all(|o| !o.summary.contains("topsecret99") && !o.summary.contains("othersecret")));

        // Resource highlights match ram/vram/fps, NOT "program"/"parameter"
        assert_eq!(diag.resource_highlights.len(), 2);
        assert!(diag
            .resource_highlights
            .iter()
            .all(|h| !h.contains("program parameter")));
    }

    #[test]
    fn render_flamegraph_svg_includes_header_summary_and_rich_tooltips() {
        let folded = "ms_app::main;ms_scene::draw 75000\nms_app::main;ms_audio::mix 25000\n";
        let svg = render_flamegraph_svg(folded, "Test Session");
        assert!(svg.contains("Total: 100.0 ms"));
        assert!(svg.contains("#1 Hotspot: ms_scene::draw (75.0% self)"));
        assert!(svg.contains("Top subsystem: ms_scene (75.0%)"));
        assert!(svg.contains("[ms_scene]"));
        assert!(svg.contains("inclusive: 75.00 ms (75.00%)"));
        assert!(svg.contains("self: 75.00 ms (75.00%)"));
        assert!(svg.contains("depth: 2"));
        assert!(svg.contains("Stack: ms_app::main;ms_scene::draw"));
    }

    #[test]
    fn analyze_hotspots_and_diagnostics_handle_empty_inputs() {
        let empty_hs = analyze_hotspots("", FoldedScope::App);
        assert_eq!(empty_hs.total_us, 0);
        assert_eq!(empty_hs.unique_functions, 0);
        assert_eq!(empty_hs.bottleneck_count, 0);
        assert!(empty_hs.top_by_self.is_empty());

        let empty_diag = analyze_log_diagnostics("   \n\n");
        assert_eq!(empty_diag.total_lines, 0);
        assert!(empty_diag.top_signatures.is_empty());
        assert!(empty_diag.slowest_ops.is_empty());
        assert!(empty_diag.resource_highlights.is_empty());
    }
}
