//! `ms-2d` — pure-Rust 2D vector, mask, and typography renderer (zero Chromium).
pub mod fonts;
pub mod render;
pub mod spec;

pub use render::{render_frame, Renderer2D};
pub use spec::{parse_hex_color, Layer2D, Scene2D};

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
                    fill: Some("#ff5500".into()),
                    stroke: Some("#ffffff".into()),
                    stroke_width: 2.0,
                    opacity: 1.0,
                    from: None,
                    to: None,
                    rotate: 0.0,
                    scale: 1.0,
                    points: vec![],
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
                    fill: Some("#00ff00".into()),
                    stroke: None,
                    stroke_width: 0.0,
                    opacity: 1.0,
                    from: None,
                    to: None,
                    rotate: 0.0,
                    scale: 1.0,
                    points: vec![],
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
                fill: Some("#ff0000".into()),
                stroke: None,
                stroke_width: 0.0,
                opacity: 1.0,
                from: Some(2.0),
                to: Some(5.0),
                rotate: 0.0,
                scale: 1.0,
                points: vec![],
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
}
