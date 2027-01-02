#![forbid(unsafe_code)]

mod atlas_pack;
mod chart_merge;
mod mesh_data;
mod seam_layout;
mod segmentation;
mod uv_unwrap;
mod visibility_score;

pub use mesh_data::UvMeshInput;

use serde::{Deserialize, Serialize};
use std::time::Instant;

/// High-level optimization preset for automatic UV atlas generation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UvPreset {
    #[default]
    Balanced,
    FewerIslands,
    LowStretch,
    Compact,
}

impl UvPreset {
    /// Parse a preset name from CLI flags or JSON strings.
    pub fn from_name(name: &str) -> Result<Self, String> {
        match name.trim().to_ascii_lowercase().as_str() {
            "balanced" => Ok(Self::Balanced),
            "fewer-islands" | "fewer_islands" => Ok(Self::FewerIslands),
            "low-stretch" | "low_stretch" => Ok(Self::LowStretch),
            "compact" => Ok(Self::Compact),
            other => Err(format!(
                "Unknown UV preset '{other}'; expected balanced, fewer-islands, low-stretch, or compact"
            )),
        }
    }
}

/// Configuration for `generate_uv_atlas`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UvAtlasConfig {
    pub preset: UvPreset,
    pub margin_px: u32,
    pub resolution: u32,
    pub front_axis: Option<String>,
    pub weld_positions: bool,
    pub compact_output: bool,
}

impl Default for UvAtlasConfig {
    fn default() -> Self {
        Self {
            preset: UvPreset::Balanced,
            margin_px: 4,
            resolution: 1024,
            front_axis: None,
            weld_positions: true,
            compact_output: false,
        }
    }
}

/// Per-chart metadata reported in `UvAtlasOutput`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UvChartInfo {
    pub id: usize,
    pub face_count: usize,
    pub uv_bounds: [f64; 4],
    pub area_fraction: f64,
    pub max_stretch: f64,
}

/// Aggregate quality and timing statistics for a generated UV atlas.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UvAtlasStats {
    pub chart_count: usize,
    pub fill_rate: f64,
    pub max_stretch: f64,
    pub flipped_triangles: usize,
    pub seam_length: f64,
    pub runtime_ms: f64,
    pub warnings: Vec<String>,
}

/// Generated UV atlas coordinates, face index mapping, chart metadata, and stats.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UvAtlasOutput {
    pub uvs: Vec<[f64; 2]>,
    pub face_uvs: Vec<[u32; 3]>,
    pub atlas_charts: Vec<UvChartInfo>,
    pub atlas_stats: UvAtlasStats,
}

/// Generate a crease-aware, low-stretch, packed UV atlas inside `[0, 1]^2`.
pub fn generate_uv_atlas(
    input: &UvMeshInput,
    config: &UvAtlasConfig,
) -> Result<UvAtlasOutput, String> {
    let start = Instant::now();
    mesh_data::validate_input(input)?;

    let internal_raw = mesh_data::InternalMesh {
        positions: input.positions.clone(),
        faces: input.faces(),
        forced_seams: input
            .forced_seams
            .iter()
            .map(|s| [s[0] as usize, s[1] as usize])
            .collect(),
        face_groups: input.face_groups.clone(),
    };

    let internal = if config.weld_positions {
        mesh_data::normalize_to_unit_size(&mesh_data::weld_coincident_positions(&internal_raw))
    } else {
        mesh_data::normalize_to_unit_size(&internal_raw)
    };

    let prepared = mesh_data::PreparedUvMesh::from_internal(&internal);
    let mut warnings = Vec::new();
    let degenerate_count = prepared.face_areas.iter().filter(|&&a| a <= 1e-12).count();
    if degenerate_count > 0 {
        warnings.push(format!(
            "{degenerate_count} degenerate triangle(s) detected"
        ));
    }

    let ray_count = match config.preset {
        UvPreset::Compact => 16,
        _ => 24,
    };
    let cut_costs =
        seam_layout::estimate_cut_costs(&prepared, ray_count, config.front_axis.as_deref());

    let initial_disks = segmentation::build_disk_charts(&prepared, &cut_costs);
    let sd_limit = match config.preset {
        UvPreset::LowStretch => 2.25,
        _ => 4.2,
    };
    let mut charts =
        uv_unwrap::parameterize_charts(&prepared, initial_disks, &cut_costs, sd_limit, 4);

    match config.preset {
        UvPreset::FewerIslands => {
            charts = chart_merge::merge_small_charts(
                &prepared,
                charts,
                &cut_costs,
                chart_merge::SMALL_CHART_FACES,
                false,
            );
        }
        UvPreset::Balanced
            if charts.len() > 1 && charts.iter().any(|c| c.disk.global_faces.len() <= 4) =>
        {
            charts = chart_merge::merge_small_charts(&prepared, charts, &cut_costs, 4, true);
        }
        _ => {}
    }

    let max_stretch = charts.iter().map(|c| c.max_stretch).fold(1.0_f64, f64::max);

    let do_balance = config.preset != UvPreset::LowStretch;
    let compact_strategy = config.preset == UvPreset::Compact;
    let packed = atlas_pack::pack_charts(
        internal_raw.faces.len(),
        charts,
        config.margin_px,
        config.resolution.max(1),
        do_balance,
        compact_strategy,
    );

    if packed.flipped_triangles > 0 {
        warnings.push(format!(
            "{} flipped triangle(s) in final UV layout",
            packed.flipped_triangles
        ));
    }

    let seam_length = seam_layout::compute_seam_length(&prepared, &packed.face_uvs);
    let runtime_ms = start.elapsed().as_secs_f64() * 1000.0;

    let atlas_stats = UvAtlasStats {
        chart_count: packed.charts.len(),
        fill_rate: packed.fill_rate,
        max_stretch,
        flipped_triangles: packed.flipped_triangles,
        seam_length,
        runtime_ms,
        warnings,
    };

    Ok(UvAtlasOutput {
        uvs: packed.uvs,
        face_uvs: packed.face_uvs,
        atlas_charts: packed.charts,
        atlas_stats,
    })
}
