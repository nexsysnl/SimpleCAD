use super::*;
use std::{
    collections::{BTreeMap, HashMap},
    sync::LazyLock,
};
static TEXT: LazyLock<BTreeMap<String, String>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../locales/nl/palette.json")).unwrap());
pub fn text(key: &str) -> &'static str {
    &TEXT[key]
}
#[derive(Default)]
pub struct Palette {
    query: String,
    category: usize,
    thumbs: HashMap<usize, egui::Mesh>,
}
fn catalog() -> Vec<Object> {
    let mut shapes = vec![Shape::Box([24., 20., 8.]), Shape::Cylinder([10., 10., 14.])];
    for k in primitives::Kind::ALL {
        shapes.push(Shape::Primitive(
            k,
            if k == primitives::Kind::Torus {
                [20., 20., 6.]
            } else {
                [20.; 3]
            },
        ))
    }
    shapes.insert(
        2,
        Shape::Text(
            text("text_default").into(),
            [27., 8., 2.],
            Default::default(),
        ),
    );
    let holes = shapes.len();
    shapes.extend([shapes[0].clone(), shapes[1].clone()]);
    shapes
        .into_iter()
        .enumerate()
        .map(|(i, shape)| Object {
            basis: Default::default(),
            shape,
            pos: [0.; 3],
            hole: i >= holes,
        })
        .collect()
}
fn thumbnail(o: &Object) -> egui::Mesh {
    let mut mesh = egui::Mesh::default();
    let Ok(m) = o.mesh([0.; 3]) else { return mesh };
    let cam = view::Camera::default();
    let pts: Vec<_> =
        m.ps.iter()
            .map(|v| cam.project(v.to_array(), Pos2::ZERO))
            .collect();
    let mut bounds = Rect::NOTHING;
    for (p, _) in &pts {
        bounds.extend_with(*p);
    }
    let mut tris = Vec::new();
    for (j, f) in m.hs.chunks_exact(3).enumerate() {
        let t = [pts[f[0].tail], pts[f[1].tail], pts[f[2].tail]];
        let a = t[1].0 - t[0].0;
        let b = t[2].0 - t[0].0;
        if a.x * b.y - a.y * b.x >= 0. {
            continue;
        }
        let light = (0.72 + 0.22 * m.fns[j].z - 0.13 * m.fns[j].y) as f32;
        let [r, g, b] = (if o.hole {
            [170., 165., 190.]
        } else {
            appearance::material(&o.shape)
        })
        .map(|v| (v * light) as u8);
        tris.push((
            t.iter().map(|p| p.1).sum::<f32>(),
            t,
            Color32::from_rgb(r, g, b),
        ));
    }
    tris.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, t, c) in tris {
        let base = mesh.vertices.len() as u32;
        for (p, _) in t {
            mesh.colored_vertex(
                Pos2::ZERO + (p - bounds.center()) * (52. / bounds.size().max_elem()),
                c,
            );
        }
        mesh.add_triangle(base, base + 1, base + 2);
    }
    mesh
}
impl Palette {
    pub fn show(&mut self, ui: &mut Ui) -> Option<(Object, bool)> {
        icons::heading(ui, Icon::Cube, text("title"));
        ui.separator();
        ui.add_sized(
            [ui.available_width(), 32.],
            TextEdit::singleline(&mut self.query).hint_text(text("search")),
        );
        ui.separator();
        let mut chosen = None;
        let mut shown = 0;
        let q = self.query.trim().to_lowercase();
        ui.horizontal_top(|ui| {
            let wide = ui.available_width() > 250.;
            let rail = if wide { 86. } else { 65. };
            ui.vertical(|ui| {
                ui.set_width(rail);
                for (i, k) in ["all", "solid", "holes"].iter().enumerate() {
                    if ui
                        .add_sized(
                            [rail, 34.],
                            Button::new(text(k)).selected(self.category == i),
                        )
                        .clicked()
                    {
                        self.category = i;
                    }
                }
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.strong(text(["all", "solid", "holes"][self.category]));
                let card = ((ui.available_width() - 6.) / 2.).clamp(50., 95.);
                Grid::new("catalog")
                    .spacing(vec2(5., 7.))
                    .num_columns(2)
                    .show(ui, |ui| {
                        for (i, o) in catalog().into_iter().enumerate() {
                            let label = if o.hole {
                                text(if matches!(o.shape, Shape::Box(_)) {
                                    "box_hole"
                                } else {
                                    "cylinder_hole"
                                })
                            } else {
                                o.name()
                            };
                            if self.category == 1 && o.hole
                                || self.category == 2 && !o.hole
                                || !label.to_lowercase().contains(&q)
                            {
                                continue;
                            }
                            let response = ui.add_sized(
                                [card, 88.],
                                Button::new("")
                                    .corner_radius(7)
                                    .sense(Sense::click_and_drag()),
                            );
                            let rect = response.rect;
                            let mut icon = self
                                .thumbs
                                .entry(i)
                                .or_insert_with(|| thumbnail(&o))
                                .clone();
                            icon.translate(vec2(rect.center().x, rect.top() + 34.));
                            ui.painter().add(egui::Shape::mesh(icon));
                            ui.painter().text(
                                rect.center_bottom() - vec2(0., 6.),
                                Align2::CENTER_BOTTOM,
                                label,
                                FontId::proportional(12.),
                                ui.visuals().text_color(),
                            );
                            response.widget_info(|| {
                                WidgetInfo::labeled(WidgetType::Button, true, label)
                            });
                            if response.clicked()
                                || response.drag_started_by(PointerButton::Primary)
                            {
                                chosen = Some((o, response.drag_started()));
                            }
                            shown += 1;
                            if shown % 2 == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });
        });
        if shown == 0 {
            ui.label(text("empty"));
        }
        chosen
    }
}
