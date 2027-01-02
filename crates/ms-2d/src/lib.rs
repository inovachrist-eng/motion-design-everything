//! `ms-2d` — pure-Rust 2D vector, mask, and typography renderer (zero Chromium).
pub mod fonts;
pub mod overlays;
pub mod render;
pub mod spec;

pub use overlays::{
    compile_overlay, compile_overlays, overlay_icon_path, KaraokeWord, OverlayStep,
    TextOverlayKind, OVERLAY_ICONS,
};
pub use render::{render_frame, Renderer2D};
pub use spec::{
    ease_value, parse_hex_color, AnimTrack, EvaluatedTransform, Layer2D, LayerAnim, Scene2D,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_text_shape_and_mask_to_non_empty_rgba() {
        let scene = Scene2D {
            width: 320,
            height: 180,
            background: Some("#101820".into()),
            layers: vec![
                Layer2D::Shape {
                    shape: "rect".into(),
                    x: 20.0,
                    y: 20.0,
                    width: 120.0,
                    height: 80.0,
                    radius: 8.0,
                    corner_radius: 0.0,
                    d: None,
                    fill: Some("#ff5500".into()),
                    stroke: Some("#ffffff".into()),
                    stroke_width: 2.0,
                    opacity: 1.0,
                    from: None,
                    to: None,
                    rotate: 0.0,
                    scale: 1.0,
                    points: vec![],
                    anim: None,
                },
                Layer2D::Mask {
                    shape: "rect".into(),
                    x: 0.0,
                    y: 0.0,
                    width: 320.0,
                    height: 180.0,
                    radius: 0.0,
                    from: None,
                    to: None,
                    children: vec![Layer2D::Text {
                        content: "Hello Vello".into(),
                        x: 40.0,
                        y: 60.0,
                        size: 32.0,
                        color: "#ffffff".into(),
                        weight: 600,
                        font: None,
                        align: Some("left".into()),
                        opacity: 1.0,
                        from: None,
                        to: None,
                        scale: 1.0,
                        rotate: 0.0,
                        max_width: None,
                        split: None,
                        stagger_sec: 0.0,
                        anim: None,
                    }],
                },
            ],
        };
        let mut r = Renderer2D::new(320, 180);
        let rgba = r.render_scene(&scene, 0.5);
        assert_eq!(rgba.len(), 320 * 180 * 4);
        assert!(rgba
            .as_chunks::<4>()
            .0
            .iter()
            .any(|px| px[0] > 200 && px[1] < 120));
        assert!(rgba
            .as_chunks::<4>()
            .0
            .iter()
            .any(|px| px[0] > 220 && px[1] > 220 && px[2] > 220));
    }

    #[test]
    fn mask_clips_child_outside_bounds() {
        let scene = Scene2D {
            width: 100,
            height: 100,
            background: None,
            layers: vec![Layer2D::Mask {
                shape: "rect".into(),
                x: 10.0,
                y: 10.0,
                width: 30.0,
                height: 30.0,
                radius: 0.0,
                from: None,
                to: None,
                children: vec![Layer2D::Shape {
                    shape: "rect".into(),
                    x: 0.0,
                    y: 0.0,
                    width: 100.0,
                    height: 100.0,
                    radius: 0.0,
                    corner_radius: 0.0,
                    d: None,
                    fill: Some("#00ff00".into()),
                    stroke: None,
                    stroke_width: 0.0,
                    opacity: 1.0,
                    from: None,
                    to: None,
                    rotate: 0.0,
                    scale: 1.0,
                    points: vec![],
                    anim: None,
                }],
            }],
        };
        let mut r = Renderer2D::new(100, 100);
        let rgba = r.render_scene(&scene, 0.0);
        let inside = ((25 * 100 + 25) * 4) as usize;
        let outside = ((75 * 100 + 75) * 4) as usize;
        assert!(rgba[inside + 1] > 200 && rgba[inside + 3] == 255);
        assert_eq!(&rgba[outside..outside + 4], &[0, 0, 0, 0]);
    }

    #[test]
    fn empty_scene_and_inactive_time_window_do_not_panic() {
        let empty = Scene2D {
            width: 64,
            height: 64,
            background: None,
            layers: vec![Layer2D::Shape {
                shape: "circle".into(),
                x: 32.0,
                y: 32.0,
                width: 20.0,
                height: 20.0,
                radius: 10.0,
                corner_radius: 0.0,
                d: None,
                fill: Some("#ff0000".into()),
                stroke: None,
                stroke_width: 0.0,
                opacity: 1.0,
                from: Some(2.0),
                to: Some(5.0),
                rotate: 0.0,
                scale: 1.0,
                points: vec![],
                anim: None,
            }],
        };
        let rgba = render_frame(&empty.layers, 64, 64, 0.5);
        assert_eq!(rgba.len(), 64 * 64 * 4);
        assert!(rgba.iter().all(|&b| b == 0));
    }

    #[test]
    fn image_layer_renders_png_and_respects_mask() {
        let tmp = std::env::temp_dir().join("ms_2d_test_img.png");
        let img = image::RgbaImage::from_pixel(4, 4, image::Rgba([0, 100, 255, 255]));
        img.save(&tmp).unwrap();
        let scene = Scene2D {
            width: 80,
            height: 80,
            background: None,
            layers: vec![Layer2D::Mask {
                shape: "rect".into(),
                x: 10.0,
                y: 10.0,
                width: 30.0,
                height: 30.0,
                radius: 0.0,
                from: None,
                to: None,
                children: vec![Layer2D::Image {
                    path: tmp.to_string_lossy().into_owned(),
                    x: 0.0,
                    y: 0.0,
                    width: 80.0,
                    height: 80.0,
                    opacity: 1.0,
                    rotate: 0.0,
                    scale: 1.0,
                    flip_x: false,
                    from: None,
                    to: None,
                    anim: None,
                }],
            }],
        };
        let mut r = Renderer2D::new(80, 80);
        let rgba = r.render_scene(&scene, 0.0);
        let _ = std::fs::remove_file(&tmp);
        let inside = ((20 * 80 + 20) * 4) as usize;
        let outside = ((70 * 80 + 70) * 4) as usize;
        assert!(rgba[inside + 2] > 200 && rgba[inside + 3] == 255);
        assert_eq!(&rgba[outside..outside + 4], &[0, 0, 0, 0]);
    }

    #[test]
    fn easing_curves_math_including_spring_and_cubic_bezier() {
        assert!((ease_value(0.5, "linear") - 0.5).abs() < 1e-5);
        assert!(ease_value(0.5, "ease-in") < 0.2);
        assert!(ease_value(0.5, "ease-out") > 0.8);
        assert!((ease_value(0.5, "ease-in-out") - 0.5).abs() < 1e-5);
        assert!(ease_value(0.25, "ease-in-out") < 0.25);
        assert!(ease_value(0.75, "ease-in-out") > 0.75);

        // Spring starts at 0, overshoots above 1 mid-flight, settles at 1.
        assert!((ease_value(0.0, "spring") - 0.0).abs() < 1e-5);
        assert!(ease_value(0.25, "spring") > 1.0);
        assert!((ease_value(1.0, "spring") - 1.0).abs() < 1e-5);

        // Cubic-bezier endpoints and linear diagonal identity.
        assert!((ease_value(0.0, "cubic-bezier(0.25, 0.1, 0.25, 1.0)") - 0.0).abs() < 1e-5);
        assert!((ease_value(1.0, "cubic-bezier(0.25, 0.1, 0.25, 1.0)") - 1.0).abs() < 1e-5);
        assert!((ease_value(0.42, "cubic-bezier(0,0,1,1)") - 0.42).abs() < 1e-3);
        let ease_cb = ease_value(0.5, "cubic-bezier(0.25, 0.1, 0.25, 1.0)");
        assert!(ease_cb > 0.7 && ease_cb < 0.9);
    }

    #[test]
    fn backwards_compatible_json_parsing_omits_new_fields() {
        let legacy = r##"{
            "width": 128,
            "height": 128,
            "layers": [
                {
                    "kind": "shape",
                    "shape": "rect",
                    "x": 10,
                    "y": 10,
                    "width": 40,
                    "height": 30,
                    "fill": "#ff0000"
                },
                {
                    "kind": "text",
                    "content": "Legacy",
                    "x": 10,
                    "y": 60
                }
            ]
        }"##;
        let scene: Scene2D = serde_json::from_str(legacy).expect("legacy JSON must deserialize");
        assert_eq!(scene.layers.len(), 2);
        match &scene.layers[0] {
            Layer2D::Shape {
                corner_radius,
                d,
                anim,
                ..
            } => {
                assert_eq!(*corner_radius, 0.0);
                assert!(d.is_none());
                assert!(anim.is_none());
            }
            _ => panic!("expected Shape"),
        }
        match &scene.layers[1] {
            Layer2D::Text {
                split,
                stagger_sec,
                anim,
                ..
            } => {
                assert!(split.is_none());
                assert_eq!(*stagger_sec, 0.0);
                assert!(anim.is_none());
            }
            _ => panic!("expected Text"),
        }
    }

    #[test]
    fn group_composes_transform_opacity_and_stagger() {
        let scene = Scene2D {
            width: 120,
            height: 80,
            background: None,
            layers: vec![Layer2D::Group {
                x: 20.0,
                y: 10.0,
                scale: 1.0,
                rotate: 0.0,
                opacity: 0.5,
                from: None,
                to: None,
                stagger_sec: 0.5,
                anim: Some(LayerAnim {
                    x: Some(AnimTrack {
                        from: 0.0,
                        to: 20.0,
                        start_sec: 0.0,
                        duration_sec: 1.0,
                        easing: "linear".into(),
                    }),
                    ..Default::default()
                }),
                children: vec![
                    Layer2D::Shape {
                        shape: "rect".into(),
                        x: 0.0,
                        y: 0.0,
                        width: 20.0,
                        height: 20.0,
                        radius: 0.0,
                        corner_radius: 0.0,
                        d: None,
                        fill: Some("#ff0000".into()),
                        stroke: None,
                        stroke_width: 0.0,
                        opacity: 1.0,
                        from: Some(0.0),
                        to: None,
                        rotate: 0.0,
                        scale: 1.0,
                        points: vec![],
                        anim: None,
                    },
                    Layer2D::Shape {
                        shape: "rect".into(),
                        x: 30.0,
                        y: 0.0,
                        width: 20.0,
                        height: 20.0,
                        radius: 0.0,
                        corner_radius: 0.0,
                        d: None,
                        fill: Some("#0000ff".into()),
                        stroke: None,
                        stroke_width: 0.0,
                        opacity: 1.0,
                        from: Some(0.0),
                        to: None,
                        rotate: 0.0,
                        scale: 1.0,
                        points: vec![],
                        anim: None,
                    },
                ],
            }],
        };
        let mut r = Renderer2D::new(120, 80);

        // At t = 0.0: group x = 20. Child 0 visible at [20..40, 10..30] with ~50% alpha.
        // Child 1 receives local t = -0.5 < from(0.0), so hidden.
        let frame0 = r.render_scene(&scene, 0.0);
        let c0_px = ((20 * 120 + 30) * 4) as usize;
        let c1_px = ((20 * 120 + 60) * 4) as usize;
        assert!(frame0[c0_px] > 200 && frame0[c0_px + 3] > 100 && frame0[c0_px + 3] < 160);
        assert_eq!(frame0[c1_px + 3], 0);

        // At t = 1.0: group x = 40. Child 1 receives local t = 0.5 >= 0.0, now visible at [70..90, 10..30].
        let frame1 = r.render_scene(&scene, 1.0);
        let c1_moved = ((20 * 120 + 80) * 4) as usize;
        assert!(frame1[c1_moved + 2] > 200 && frame1[c1_moved + 3] > 100);
    }

    #[test]
    fn split_text_word_and_char_render_with_stagger() {
        let mut r = Renderer2D::new(240, 80);
        let word_scene = Scene2D {
            width: 240,
            height: 80,
            background: None,
            layers: vec![Layer2D::Text {
                content: "Hi Rust".into(),
                x: 10.0,
                y: 10.0,
                size: 32.0,
                color: "#ffffff".into(),
                weight: 600,
                font: None,
                align: None,
                opacity: 1.0,
                from: None,
                to: None,
                scale: 1.0,
                rotate: 0.0,
                max_width: None,
                split: Some("word".into()),
                stagger_sec: 0.2,
                anim: None,
            }],
        };
        let early = r.render_scene(&word_scene, 0.15);
        let late = r.render_scene(&word_scene, 1.0);
        let early_lit = early
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] > 20)
            .count();
        let late_lit = late.as_chunks::<4>().0.iter().filter(|p| p[3] > 20).count();
        assert!(early_lit > 0, "first word should be visible");
        assert!(
            late_lit > early_lit,
            "second word should appear after stagger (early={early_lit}, late={late_lit})"
        );

        let char_scene = Scene2D {
            width: 240,
            height: 80,
            background: None,
            layers: vec![Layer2D::Text {
                content: "ABC".into(),
                x: 10.0,
                y: 10.0,
                size: 32.0,
                color: "#ffffff".into(),
                weight: 600,
                font: None,
                align: None,
                opacity: 1.0,
                from: None,
                to: None,
                scale: 1.0,
                rotate: 0.0,
                max_width: None,
                split: Some("char".into()),
                stagger_sec: 0.0,
                anim: None,
            }],
        };
        let chars_rgba = r.render_scene(&char_scene, 0.0);
        assert!(chars_rgba.as_chunks::<4>().0.iter().any(|p| p[3] > 200));
    }

    #[test]
    fn corner_radius_and_svg_path_render_correctly() {
        let mut r = Renderer2D::new(160, 100);
        let scene = Scene2D {
            width: 160,
            height: 100,
            background: None,
            layers: vec![
                Layer2D::Shape {
                    shape: "rect".into(),
                    x: 10.0,
                    y: 10.0,
                    width: 60.0,
                    height: 60.0,
                    radius: 0.0,
                    corner_radius: 18.0,
                    d: None,
                    fill: Some("#00ff88".into()),
                    stroke: None,
                    stroke_width: 0.0,
                    opacity: 1.0,
                    from: None,
                    to: None,
                    rotate: 0.0,
                    scale: 1.0,
                    points: vec![],
                    anim: None,
                },
                Layer2D::Shape {
                    shape: "path".into(),
                    x: 90.0,
                    y: 10.0,
                    width: 0.0,
                    height: 0.0,
                    radius: 0.0,
                    corner_radius: 0.0,
                    d: Some("M 0 0 L 50 0 L 25 50 Z".into()),
                    fill: Some("#ff00aa".into()),
                    stroke: None,
                    stroke_width: 0.0,
                    opacity: 1.0,
                    from: None,
                    to: None,
                    rotate: 0.0,
                    scale: 1.0,
                    points: vec![],
                    anim: None,
                },
            ],
        };
        let rgba = r.render_scene(&scene, 0.0);

        // Top-left exact corner (10, 10) should be clipped away by corner_radius=18.
        let corner = ((10 * 160 + 10) * 4) as usize;
        assert_eq!(rgba[corner + 3], 0);
        // Center of rounded rect (40, 40) should be filled.
        let center = ((40 * 160 + 40) * 4) as usize;
        assert!(rgba[center + 1] > 200 && rgba[center + 3] == 255);
        // Interior of SVG triangle (90 + 25, 10 + 15) = (115, 25) should be magenta.
        let tri = ((25 * 160 + 115) * 4) as usize;
        assert!(rgba[tri] > 200 && rgba[tri + 2] > 120 && rgba[tri + 3] == 255);
    }
}
