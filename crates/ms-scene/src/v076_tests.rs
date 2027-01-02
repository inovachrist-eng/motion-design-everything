//! v0.7.6 internal unit tests for ms-scene geometry, holes, bevels, WGSL aliases, and frame telemetry.

use crate::encodeur::calcule_metriques;
use crate::formes::{forme_avec_arrondi, polygone_avec_options};

#[test]
fn polygon_supports_xy_plane_and_holes_triangulation() {
    let outer = [[-2.0, -2.0], [2.0, -2.0], [2.0, 2.0], [-2.0, 2.0]];
    let hole = vec![[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]];

    let m_xz = polygone_avec_options(&outer, std::slice::from_ref(&hole), "xz");
    assert!(!m_xz.s.is_empty());
    assert!(!m_xz.i.is_empty());

    let m_xy = polygone_avec_options(&outer, &[hole], "xy");
    assert!(!m_xy.s.is_empty());
    assert!(!m_xy.i.is_empty());
    // XY plane should span [-2, 2] on X and Y (unlike XZ where Y is [0, 1]).
    let min_y = m_xy.s.iter().map(|v| v.p[1]).fold(f32::INFINITY, f32::min);
    assert!(
        min_y < -1.0,
        "XY polygon should extend to negative Y, got min_y={min_y}"
    );
}

#[test]
fn boite_accepts_custom_bevel_arrondi() {
    let default_box = forme_avec_arrondi("boite", Some(glam::vec3(2.0, 2.0, 2.0)), None).unwrap();
    let beveled_box =
        forme_avec_arrondi("boite", Some(glam::vec3(2.0, 2.0, 2.0)), Some(0.25)).unwrap();
    assert!(!default_box.i.is_empty());
    assert!(!beveled_box.i.is_empty());
}

#[test]
fn calcule_metriques_computes_percentiles_correctly() {
    let samples = [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0];
    let m = calcule_metriques(&samples);
    assert_eq!(m.images, 10);
    assert!((m.total_ms - 550.0).abs() < 1e-6);
    assert!((m.avg_ms - 55.0).abs() < 1e-6);
    assert!(m.p50_ms >= 50.0 && m.p50_ms <= 60.0);
    assert!(m.p95_ms >= 90.0 && m.p95_ms <= 100.0);
    assert!(m.p99_ms >= 90.0 && m.p99_ms <= 100.0);
    assert!((m.max_ms - 100.0).abs() < 1e-6);
}
