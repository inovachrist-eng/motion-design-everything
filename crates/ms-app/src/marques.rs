//! The mark of each brand beside its name. A brand whose mark is not free to use keeps its first letter.

use crate::style::{dessin, ecris_au_centre, texte, Teintes};
use eframe::egui::{Painter, Pos2, Stroke};
use ms_agents::ias::Ia;

/// Marks of simple-icons (CC0), put in the font by `scripts/icones-svg.mjs`.
fn marque(ia: &Ia) -> Option<&'static str> {
    Some(match ia.nom {
        "Antigravity" => "\u{f151}",
        "Gemini" | "API Gemini" => "\u{f142}",
        "Copilot" => "\u{f143}",
        "Cursor" => "\u{f144}",
        "Kimi" | "API Kimi" => "\u{f145}",
        "Mistral Vibe" | "API Mistral" => "\u{f146}",
        "Qwen Code" | "API Qwen" => "\u{f147}",
        "Ollama" => "\u{f148}",
        "LM Studio" => "\u{f149}",
        "API Claude" => "\u{f141}",
        "DeepSeek" => "\u{f14a}",
        "MiniMax" => "\u{f14b}",
        "OpenRouter" => "\u{f14c}",
        "Hugging Face" => "\u{f14d}",
        "Nemotron" => "\u{f14e}",
        "Llama" => "\u{f152}",
        _ => return None,
    })
}
pub fn pose(p: &Painter, centre: Pos2, ia: &Ia, taille: f32, force: f32, t: &Teintes) {
    let encre = t.doux.lerp_to_gamma(t.encre, force);
    if let Some(m) = marque(ia) {
        dessin(p, centre, m, taille, encre);
        return;
    }
    let nom = ia.nom.strip_prefix("API ").unwrap_or(ia.nom);
    let lettre: String = nom.chars().take(1).flat_map(char::to_uppercase).collect();
    p.circle_stroke(centre, taille * 0.52, Stroke::new(1.2, encre));
    ecris_au_centre(p, centre, texte(lettre, taille * 0.62, 680.0, encre));
}
