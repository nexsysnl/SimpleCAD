use eframe::egui::{Color32 as C, Context, Theme, Visuals};
use std::{env, fs, path::PathBuf};

pub struct CanvasColors {
    pub background: C,
    pub plane: C,
    pub grid: C,
    pub border: C,
    pub text: C,
}
pub fn colors(dark: bool) -> CanvasColors {
    if dark {
        CanvasColors {
            background: C::from_rgb(38, 44, 55),
            plane: C::from_rgb(48, 58, 71),
            grid: C::from_rgb(83, 104, 122),
            border: C::from_rgb(111, 168, 200),
            text: C::from_rgb(225, 235, 244),
        }
    } else {
        CanvasColors {
            background: C::from_rgb(244, 247, 252),
            plane: C::from_rgb(234, 240, 250),
            grid: C::from_rgb(192, 208, 231),
            border: C::from_rgb(105, 155, 217),
            text: C::from_rgb(36, 60, 86),
        }
    }
}
fn preference() -> Option<PathBuf> {
    let dir = if cfg!(target_os = "windows") {
        env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|p| PathBuf::from(p).join("Library/Application Support"))
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
    }?;
    Some(dir.join("SimpleCAD").join("theme.txt"))
}
pub fn material(s: &crate::Shape) -> [f32; 3] {
    use crate::{Shape, primitives::Kind};
    match s {
        Shape::Detailed(crate::primitives::detail::Profile::RoundedBox, _, _) | Shape::Box(_) => {
            [38., 191., 219.]
        }
        Shape::Cylinder(_) => [174., 132., 214.],
        Shape::Primitive(Kind::Sphere, _) => [65., 153., 234.],
        Shape::Primitive(Kind::Roof | Kind::Pyramid, _) => [237., 113., 134.],
        Shape::Primitive(Kind::Cone | Kind::Wedge, _) => [242., 172., 84.],
        Shape::Detailed(..) | Shape::Primitive(_, _) => [92., 191., 166.],
        _ => [169., 182., 201.],
    }
}
pub fn setup(ctx: &Context) {
    for theme in [Theme::Dark, Theme::Light] {
        let dark = theme == Theme::Dark;
        let mut v = if dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        v.panel_fill = if dark {
            C::from_rgb(31, 35, 42)
        } else {
            C::from_rgb(249, 251, 254)
        };
        v.selection.bg_fill = if dark {
            C::from_rgb(22, 81, 134)
        } else {
            C::from_rgb(170, 214, 255)
        };
        let edge = if dark {
            C::from_rgb(64, 71, 82)
        } else {
            C::from_rgb(202, 211, 224)
        };
        v.widgets.inactive.bg_fill = if dark {
            C::from_rgb(42, 47, 56)
        } else {
            C::from_rgb(250, 252, 255)
        };
        v.widgets.inactive.weak_bg_fill = v.widgets.inactive.bg_fill;
        v.widgets.inactive.bg_stroke = eframe::egui::Stroke::new(1., edge);
        v.widgets.noninteractive.bg_stroke = eframe::egui::Stroke::new(1., edge);
        v.widgets.inactive.corner_radius = 5.into();
        v.override_text_color = Some(if dark {
            C::from_rgb(231, 235, 241)
        } else {
            C::from_rgb(25, 41, 60)
        });
        ctx.set_visuals_of(theme, v);
    }
    ctx.all_styles_mut(|s| {
        s.spacing.button_padding = eframe::egui::vec2(7., 5.);
        s.spacing.item_spacing = eframe::egui::vec2(5., 6.);
        s.spacing.interact_size.y = 27.;
    });
    if let Some(value) = preference().and_then(|p| fs::read_to_string(p).ok()) {
        match value.trim() {
            "light" => ctx.set_theme(Theme::Light),
            "dark" => ctx.set_theme(Theme::Dark),
            _ => (),
        }
    }
}
pub fn choose(ctx: &Context, theme: Theme) -> std::io::Result<()> {
    ctx.set_theme(theme);
    let path = preference().ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))?;
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(
        path,
        if theme == Theme::Dark {
            "dark"
        } else {
            "light"
        },
    )
}
