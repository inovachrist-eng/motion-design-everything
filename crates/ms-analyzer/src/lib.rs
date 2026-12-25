//! External project scanner, fingerprinting, design token extraction, and component similarity scoring.

use ms_core::{
    now_utc_iso, ComponentSimilarityReport, CoreError, DiscoveredComponent, ExternalProjectScan,
    ExtractedBrandTokens, SimilarityBreakdown,
};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const IGNORED_DIRS: &[&str] = &["node_modules", ".git", "dist", "target", "build", ".vite"];

pub fn scan_project(root: &Path) -> Result<ExternalProjectScan, CoreError> {
    if !root.exists() || !root.is_dir() {
        return Err(CoreError::NotFound(format!(
            "project directory {}",
            root.display()
        )));
    }

    let (framework, dependencies) = detect_package_metadata(root);
    let mut files = Vec::new();
    collect_files(root, root, &mut files);
    files.sort();

    let mut hasher = Sha256::new();
    let mut colors = BTreeSet::new();
    let mut fonts = BTreeSet::new();
    let mut radii = BTreeSet::new();
    let mut css_vars = BTreeSet::new();
    let mut components = Vec::new();

    for rel_path in &files {
        let full_path = root.join(rel_path);
        if let Ok(meta) = fs::metadata(&full_path) {
            hasher.update(rel_path.to_string_lossy().as_bytes());
            hasher.update(meta.len().to_le_bytes());
        }

        let ext = full_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        if ext == "css" {
            if let Ok(content) = fs::read_to_string(&full_path) {
                extract_css_tokens(&content, &mut colors, &mut fonts, &mut radii, &mut css_vars);
            }
        } else if ext == "tsx" || ext == "jsx" {
            if let Ok(content) = fs::read_to_string(&full_path) {
                if let Some(comp) = extract_react_component(rel_path, &content) {
                    components.push(comp);
                }
            }
        }
    }

    let tree_fingerprint = hex::encode(hasher.finalize());
    let component_count = components.len();

    Ok(ExternalProjectScan {
        local_path: root.to_string_lossy().to_string(),
        framework,
        dependencies,
        component_count,
        components,
        brand_tokens: ExtractedBrandTokens {
            colors: colors.into_iter().take(32).collect(),
            fonts: fonts.into_iter().take(12).collect(),
            radii: radii.into_iter().take(12).collect(),
            css_vars: css_vars.into_iter().take(32).collect(),
        },
        tree_fingerprint,
        scanned_at: now_utc_iso(),
    })
}

pub fn score_components(
    a: &DiscoveredComponent,
    b: &DiscoveredComponent,
) -> ComponentSimilarityReport {
    let jsx_structure = (jaccard(&a.jsx_tags, &b.jsx_tags) * 25.0).round() as u8;
    let props_overlap = (jaccard(&a.props, &b.props) * 25.0).round() as u8;
    let category_match = if a.category == b.category && a.category != "generic" {
        20
    } else if a.category == b.category {
        10
    } else {
        0
    };
    let styling_match = if a.has_tailwind_classes == b.has_tailwind_classes {
        15
    } else {
        5
    };
    let imports_overlap = (jaccard(&a.imports, &b.imports) * 15.0).round() as u8;

    let score = jsx_structure
        .saturating_add(props_overlap)
        .saturating_add(category_match)
        .saturating_add(styling_match)
        .saturating_add(imports_overlap)
        .min(100);

    let decision = if score >= 80 {
        "abstract"
    } else if score >= 55 {
        "adapter"
    } else {
        "keep_separate"
    }
    .to_string();

    let set_b: BTreeSet<&str> = b.props.iter().map(String::as_str).collect();
    let shared_props: Vec<String> = a
        .props
        .iter()
        .filter(|p| set_b.contains(p.as_str()))
        .cloned()
        .collect();

    let suggested_name = format!("Shared{}", capitalize(&a.category));

    ComponentSimilarityReport {
        component_a: a.name.clone(),
        component_b: b.name.clone(),
        score,
        decision,
        breakdown: SimilarityBreakdown {
            jsx_structure,
            props_overlap,
            category_match,
            styling_match,
            imports_overlap,
        },
        shared_props,
        suggested_name,
    }
}

pub fn compare_scans(
    a: &ExternalProjectScan,
    b: &ExternalProjectScan,
) -> Vec<ComponentSimilarityReport> {
    let mut reports = Vec::new();
    for ca in &a.components {
        for cb in &b.components {
            reports.push(score_components(ca, cb));
        }
    }
    reports.sort_by_key(|x| std::cmp::Reverse(x.score));
    reports
}

fn collect_files(root: &Path, current: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(current) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if path.is_dir() {
            if !IGNORED_DIRS.contains(&name_str.as_ref()) {
                collect_files(root, &path, out);
            }
        } else if let Ok(rel) = path.strip_prefix(root) {
            out.push(rel.to_path_buf());
        }
    }
}

fn detect_package_metadata(root: &Path) -> (String, Vec<String>) {
    let pkg_path = root.join("package.json");
    let Ok(raw) = fs::read_to_string(pkg_path) else {
        return ("unknown".into(), Vec::new());
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return ("unknown".into(), Vec::new());
    };

    let mut deps = BTreeSet::new();
    for key in ["dependencies", "devDependencies"] {
        if let Some(obj) = val.get(key).and_then(|v| v.as_object()) {
            for dep in obj.keys() {
                deps.insert(dep.clone());
            }
        }
    }

    let framework = if deps.contains("next") {
        "nextjs"
    } else if deps.contains("react") && deps.contains("vite") {
        "react-vite"
    } else if deps.contains("react") {
        "react"
    } else if deps.contains("vue") {
        "vue"
    } else {
        "unknown"
    };

    (framework.into(), deps.into_iter().collect())
}

fn extract_css_tokens(
    content: &str,
    colors: &mut BTreeSet<String>,
    fonts: &mut BTreeSet<String>,
    radii: &mut BTreeSet<String>,
    css_vars: &mut BTreeSet<String>,
) {
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(var_part) = trimmed.strip_prefix("--") {
            if let Some(name) = var_part.split(':').next() {
                css_vars.insert(format!("--{}", name.trim()));
            }
        }
        if trimmed.contains("font-family:") {
            if let Some(val) = trimmed.split("font-family:").nth(1) {
                fonts.insert(val.trim_end_matches(';').trim().to_string());
            }
        }
        if trimmed.contains("border-radius:") {
            if let Some(val) = trimmed.split("border-radius:").nth(1) {
                radii.insert(val.trim_end_matches(';').trim().to_string());
            }
        }
        // Extract #RRGGBB hex colors
        let bytes = trimmed.as_bytes();
        for i in 0..bytes.len() {
            if bytes[i] == b'#' && i + 7 <= bytes.len() {
                let candidate = &trimmed[i..i + 7];
                if candidate[1..].chars().all(|c| c.is_ascii_hexdigit()) {
                    colors.insert(candidate.to_ascii_uppercase());
                }
            }
        }
    }
}

fn extract_react_component(rel_path: &Path, content: &str) -> Option<DiscoveredComponent> {
    let mut comp_name = None;
    let mut props = BTreeSet::new();
    let mut imports = BTreeSet::new();

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("import ") {
            if let Some(from_part) = trimmed.split(" from ").nth(1) {
                let pkg = from_part
                    .trim()
                    .trim_end_matches(';')
                    .trim_matches(&['\'', '"'][..]);
                if !pkg.starts_with('.') {
                    imports.insert(pkg.to_string());
                }
            }
        }

        if comp_name.is_none() {
            for prefix in [
                "export default function ",
                "export function ",
                "export const ",
            ] {
                if let Some(rest) = trimmed.strip_prefix(prefix) {
                    let name: String = rest
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    if name.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                        comp_name = Some(name);
                        // Extract destructured props like `({ label, onClick, variant }`
                        if let Some(open) = rest.find('{') {
                            if let Some(close) = rest[open..].find('}') {
                                let inner = &rest[open + 1..open + close];
                                for part in inner.split(',') {
                                    let prop = part
                                        .split(':')
                                        .next()
                                        .unwrap_or("")
                                        .split('=')
                                        .next()
                                        .unwrap_or("")
                                        .trim();
                                    if !prop.is_empty()
                                        && prop
                                            .chars()
                                            .all(|c| c.is_ascii_alphanumeric() || c == '_')
                                    {
                                        props.insert(prop.to_string());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let name = comp_name?;
    let mut jsx_tags = BTreeSet::new();
    for tag in [
        "button", "section", "header", "nav", "article", "form", "input", "h1", "h2", "p", "img",
        "svg", "ul", "li", "dialog",
    ] {
        if content.contains(&format!("<{tag}")) {
            jsx_tags.insert(tag.to_string());
        }
    }

    let lower = name.to_ascii_lowercase();
    let category = if lower.contains("button") || lower.contains("btn") {
        "button"
    } else if lower.contains("hero") || lower.contains("header") {
        "hero"
    } else if lower.contains("card") {
        "card"
    } else if lower.contains("modal") || lower.contains("dialog") {
        "modal"
    } else if lower.contains("nav") || lower.contains("sidebar") {
        "nav"
    } else if lower.contains("metric") || lower.contains("stat") || lower.contains("kpi") {
        "metric"
    } else {
        "generic"
    }
    .to_string();

    Some(DiscoveredComponent {
        name,
        file_path: rel_path.to_string_lossy().replace('\\', "/"),
        category,
        props: props.into_iter().collect(),
        jsx_tags: jsx_tags.into_iter().collect(),
        imports: imports.into_iter().collect(),
        has_tailwind_classes: content.contains("className="),
        line_count: content.lines().count(),
    })
}

fn jaccard(a: &[String], b: &[String]) -> f64 {
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let set_a: BTreeSet<&str> = a.iter().map(String::as_str).collect();
    let set_b: BTreeSet<&str> = b.iter().map(String::as_str).collect();
    let intersection = set_a.intersection(&set_b).count() as f64;
    let union = set_a.union(&set_b).count() as f64;
    if union == 0.0 {
        0.0
    } else {
        intersection / union
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ms_core::new_id;

    #[test]
    fn scans_two_heterogeneous_projects_and_scores_component_convergence() {
        let base = std::env::temp_dir().join(format!("ms_analyzer_{}", new_id()));
        let proj_a = base.join("saas-dark");
        let proj_b = base.join("ecom-light");
        fs::create_dir_all(proj_a.join("src")).unwrap();
        fs::create_dir_all(proj_b.join("src")).unwrap();

        fs::write(
            proj_a.join("package.json"),
            r#"{"dependencies":{"react":"19.0.0","lucide-react":"1.0.0"},"devDependencies":{"vite":"8.0.0"}}"#,
        )
        .unwrap();
        fs::write(
            proj_a.join("src/index.css"),
            ":root { --accent: #3B82F6; --bg: #090A0D; }\n",
        )
        .unwrap();
        fs::write(
            proj_a.join("src/BrandButton.tsx"),
            "import { Plus } from 'lucide-react';\nexport function BrandButton({ label, onClick, variant }) { return <button className=\"px-3\" onClick={onClick}><Plus />{label}</button>; }\n",
        )
        .unwrap();

        fs::write(
            proj_b.join("package.json"),
            r#"{"dependencies":{"react":"19.0.0","lucide-react":"1.0.0"},"devDependencies":{"vite":"8.0.0"}}"#,
        )
        .unwrap();
        fs::write(
            proj_b.join("src/index.css"),
            ":root { --accent: #10B981; --bg: #FFFFFF; }\n",
        )
        .unwrap();
        fs::write(
            proj_b.join("src/CustomButton.tsx"),
            "import { Plus } from 'lucide-react';\nexport function CustomButton({ label, onClick, variant }) { return <button className=\"px-4\" onClick={onClick}><Plus />{label}</button>; }\n",
        )
        .unwrap();

        let scan_a = scan_project(&proj_a).unwrap();
        let scan_b = scan_project(&proj_b).unwrap();

        assert_eq!(scan_a.framework, "react-vite");
        assert!(scan_a.brand_tokens.colors.contains(&"#3B82F6".to_string()));
        assert!(scan_b.brand_tokens.colors.contains(&"#10B981".to_string()));

        let reports = compare_scans(&scan_a, &scan_b);
        assert_eq!(reports.len(), 1);
        assert!(reports[0].score >= 80);
        assert_eq!(reports[0].decision, "abstract");
        assert_eq!(reports[0].suggested_name, "SharedButton");

        let _ = fs::remove_dir_all(&base);
    }
}
