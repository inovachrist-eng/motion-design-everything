//! Movement. Each one says something: where you are, what changed, what goes together.

use eframe::egui::{Context, Id};
use std::time::Duration;

/// An answer to the pointer.
pub const VITE: f32 = 0.14;
/// Something goes from one place to another.
pub const TRAJET: f32 = 0.30;

const CALME: &str = "mouvement-calme";

/// The person may have asked their computer for less movement: then all is in its place at once.
pub fn calme(ctx: &Context, oui: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(CALME), oui));
}

pub fn est_calme(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp(Id::unique(CALME))).unwrap_or(false)
}

/// Leaves fast and lands gently.
fn pose(t: f32) -> f32 {
    if t >= 1.0 {
        1.0
    } else {
        1.0 - 2f32.powf(-10.0 * t)
    }
}

#[derive(Clone, Copy)]
struct Trajet {
    de: f32,
    vers: f32,
    depart: f64,
}
impl Trajet {
    fn a(&self, maintenant: f64, dure: f32) -> f32 {
        self.de + (self.vers - self.de) * pose((maintenant - self.depart) as f32 / dure)
    }
}

/// A value on its way to `vers`. Changing one's mind on the way starts from where it is.
pub fn glisse(ctx: &Context, id: Id, vers: f32, dure: f32) -> f32 {
    let maintenant = ctx.input(|i| i.time);
    if est_calme(ctx) {
        return vers;
    }
    let mut t = ctx.data(|d| d.get_temp::<Trajet>(id)).unwrap_or(Trajet {
        de: vers,
        vers,
        depart: 0.0,
    });
    if t.vers != vers {
        t = Trajet {
            de: t.a(maintenant, dure),
            vers,
            depart: maintenant,
        };
    }
    ctx.data_mut(|d| d.insert_temp(id, t));
    if maintenant - t.depart < dure as f64 {
        ctx.request_repaint();
    }
    t.a(maintenant, dure)
}

/// From 0 to 1 while `oui` is true, back when it is not. It leaves faster than it comes.
pub fn eveil(ctx: &Context, id: Id, oui: bool) -> f32 {
    glisse(
        ctx,
        id,
        f32::from(u8::from(oui)),
        if oui { VITE * 1.6 } else { VITE },
    )
}

/// From 0 to 1 when something shows for the first time, after `retard` seconds.
pub fn arrivee(ctx: &Context, id: Id, retard: f32) -> f32 {
    if est_calme(ctx) {
        return 1.0;
    }
    let maintenant = ctx.input(|i| i.time);
    let ne: f64 = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(id, || maintenant));
    let part = pose((((maintenant - ne) as f32 - retard) / 0.42).max(0.0));
    if part < 1.0 {
        ctx.request_repaint();
    }
    part
}

/// A value pulled by a spring: it leaves with the speed it had, and goes a hair too far before it rests.
/// `periode`: seconds of its natural swing.
pub fn ressort(ctx: &Context, id: Id, vers: f32, periode: f32) -> f32 {
    if est_calme(ctx) {
        return vers;
    }
    let maintenant = ctx.input(|i| i.time);
    let (mut x, mut v, avant) = ctx
        .data(|d| d.get_temp::<(f32, f32, f64)>(id))
        .unwrap_or((vers, 0.0, maintenant));
    let w = std::f32::consts::TAU / periode;
    let pas = ((maintenant - avant) as f32).clamp(0.0, 0.1) / 8.0;
    for _ in 0..8 {
        v += (w * w * (vers - x) - 2.0 * 0.78 * w * v) * pas;
        x += v * pas;
    }
    if (vers - x).abs() < 0.0005 && v.abs() < 0.005 {
        (x, v) = (vers, 0.0);
    } else {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(id, (x, v, maintenant)));
    x
}

/// True when the pointer has stayed on one thing long enough to mean it.
pub fn insiste(ctx: &Context, id: Id, dessus: bool) -> bool {
    let maintenant = ctx.input(|i| i.time);
    let depuis = ctx.data(|d| d.get_temp::<Option<f64>>(id)).flatten();
    let depuis = if dessus {
        Some(depuis.unwrap_or(maintenant))
    } else {
        None
    };
    ctx.data_mut(|d| d.insert_temp(id, depuis));
    let Some(d) = depuis else { return false };
    if maintenant - d < 0.12 {
        ctx.request_repaint_after(Duration::from_millis(125));
        return false;
    }
    true
}

/// What Windows says of its own animations.
pub fn moins_de_mouvement() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION,
        };
        let mut oui: i32 = 1;
        // SAFETY: Windows writes one BOOL in `oui`, which outlives the call.
        let lu = unsafe {
            SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut oui).cast(), 0)
        };
        lu != 0 && oui == 0
    }
    #[cfg(not(windows))]
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_journey_starts_and_ends_in_its_place() {
        let t = Trajet {
            de: 10.0,
            vers: 20.0,
            depart: 1.0,
        };
        assert_eq!(t.a(1.0, 0.3), 10.0);
        assert_eq!(t.a(1.3, 0.3), 20.0);
        assert!((10.0..20.0).contains(&t.a(1.1, 0.3)));
    }

    #[test]
    fn a_spring_ends_where_it_is_pulled() {
        let ctx = Context::default();
        let id = Id::unique("r");
        ressort(&ctx, id, 0.0, 0.5);
        let mut plus_loin = 0.0f32;
        for i in 1..120 {
            let mut vu = ctx.run_ui(
                eframe::egui::RawInput {
                    time: Some(i as f64 / 60.0),
                    ..Default::default()
                },
                |ui| plus_loin = plus_loin.max(ressort(ui.ctx(), id, 1.0, 0.5)),
            );
            // No graphics card takes the textures here.
            vu.textures_delta.clear();
        }
        assert_eq!(ressort(&ctx, id, 1.0, 0.5), 1.0);
        assert!((1.0..1.1).contains(&plus_loin));
    }

    #[test]
    fn calm_puts_all_in_place_at_once() {
        let ctx = Context::default();
        calme(&ctx, true);
        assert_eq!(glisse(&ctx, Id::unique("x"), 5.0, 0.3), 5.0);
        assert_eq!(glisse(&ctx, Id::unique("x"), 9.0, 0.3), 9.0);
    }
}
