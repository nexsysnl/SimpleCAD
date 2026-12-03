//! Small original line icons in a 16-unit coordinate system; no font glyphs.
use eframe::egui::*;
#[derive(Clone, Copy)]
pub enum Icon {
    New,
    Open,
    Save,
    Cube,
    Sliders,
    Layers,
    Undo,
    Redo,
    Home,
    Plus,
    Minus,
}
pub fn draw(p: &Painter, c: Pos2, icon: Icon, color: Color32) {
    let pt = |x, y| c + vec2(x - 8., y - 8.);
    let line = |a: &[(f32, f32)]| {
        p.add(Shape::line(
            a.iter().map(|&(x, y)| pt(x, y)).collect(),
            Stroke::new(1.45, color),
        ));
    };
    match icon {
        Icon::New | Icon::Plus => {
            line(&[(2., 8.), (14., 8.)]);
            line(&[(8., 2.), (8., 14.)]);
        }
        Icon::Minus => line(&[(2., 8.), (14., 8.)]),
        Icon::Open => {
            line(&[
                (1., 13.),
                (1., 3.),
                (6., 3.),
                (8., 5.),
                (14., 5.),
                (14., 7.),
            ]);
            line(&[(1., 13.), (4., 7.), (15., 7.), (13., 13.), (1., 13.)]);
        }
        Icon::Save => {
            line(&[
                (2., 1.),
                (12., 1.),
                (15., 4.),
                (15., 15.),
                (2., 15.),
                (2., 1.),
            ]);
            line(&[(5., 1.), (5., 6.), (11., 6.), (11., 1.)]);
            line(&[(5., 15.), (5., 10.), (12., 10.), (12., 15.)]);
        }
        Icon::Cube => {
            line(&[
                (8., 1.),
                (15., 5.),
                (15., 12.),
                (8., 16.),
                (1., 12.),
                (1., 5.),
                (8., 1.),
            ]);
            line(&[(1., 5.), (8., 9.), (15., 5.)]);
            line(&[(8., 9.), (8., 16.)]);
        }
        Icon::Sliders => {
            for (y, x) in [(4., 6.), (12., 10.)] {
                line(&[(1., y), (x - 2., y)]);
                line(&[(x + 2., y), (15., y)]);
                p.circle_stroke(pt(x, y), 2., Stroke::new(1.5, color));
            }
        }
        Icon::Layers => {
            line(&[(1., 5.), (8., 1.), (15., 5.), (8., 9.), (1., 5.)]);
            line(&[(1., 9.), (8., 13.), (15., 9.)]);
            line(&[(1., 12.), (8., 16.), (15., 12.)]);
        }
        Icon::Home => {
            line(&[(1., 8.), (8., 2.), (15., 8.)]);
            line(&[
                (3., 7.),
                (3., 15.),
                (7., 15.),
                (7., 10.),
                (10., 10.),
                (10., 15.),
                (13., 15.),
                (13., 7.),
            ]);
        }
        Icon::Undo | Icon::Redo => {
            let f = |x| {
                if matches!(icon, Icon::Undo) {
                    x
                } else {
                    16. - x
                }
            };
            line(&[(f(5.), 2.), (f(1.), 6.), (f(5.), 10.)]);
            line(&[
                (f(1.), 6.),
                (f(10.), 6.),
                (f(13.), 7.),
                (f(15.), 10.),
                (f(14.), 13.),
                (f(11.), 14.),
            ]);
        }
    }
}
pub fn command(ui: &mut Ui, id: Icon, label: &str, enabled: bool, primary: bool) -> Response {
    let g = ui.painter().layout_no_wrap(
        label.into(),
        FontId::proportional(13.),
        ui.visuals().text_color(),
    );
    let mut b = Button::new("")
        .min_size(vec2(g.size().x + 36., 34.))
        .corner_radius(5);
    if primary {
        b = b.fill(Color32::from_rgb(16, 111, 202));
    }
    let r = ui.add_enabled(enabled, b);
    let color = if !enabled {
        ui.visuals().weak_text_color()
    } else if primary {
        Color32::WHITE
    } else {
        ui.visuals().text_color()
    };
    draw(
        ui.painter(),
        pos2(r.rect.left() + 14., r.rect.center().y),
        id,
        color,
    );
    ui.painter().text(
        pos2(r.rect.left() + 27., r.rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.),
        color,
    );
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
    r
}
pub fn heading(ui: &mut Ui, icon: Icon, title: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(19., 31.), Sense::hover());
        draw(ui.painter(), r.center(), icon, ui.visuals().text_color());
        ui.strong(title);
    });
}
