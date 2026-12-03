#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod appearance;
mod icons;
#[cfg(any(windows, test))]
mod updates;
use icons::Icon;
mod export;
#[cfg(test)]
mod export_tests;
mod handles;
mod history;
use history::{History, Snapshot};
mod model;
mod palette;
mod primitives;
mod project_file;
mod shortcuts;
mod surface;
mod text_shape;
mod view;
use boolmesh::prelude::Manifold;
use eframe::egui::{self, *};
use model::{Object, Shape, combine};
use std::collections::BTreeSet;
type Scene = Vec<Object>;
enum Intent {
    New,
    Open(std::path::PathBuf),
    Close,
}
#[derive(Default)]
struct Editor {
    #[cfg(windows)]
    updates: updates::Updates,
    nodes: Scene,
    pending: Option<Intent>,
    closing: bool,
    rotation_step: Option<f64>,
    project_path: Option<std::path::PathBuf>,
    saved: Scene,
    show_shortcuts: bool,
    show_about: bool,
    palette: palette::Palette,
    objects_tab: bool,
    placing: Option<(Object, bool)>,
    selected: BTreeSet<usize>,
    history: History,
    inspector_drag: Option<Snapshot>,
    inspector_cancelled: bool,
    message: String,
    camera: view::Camera,
    surface: surface::Surface,
    dimensions: Option<handles::Dimensions>,
    cache: Vec<view::hole_preview::MeshEntry>,
    preview: view::hole_preview::HolePreview,
    marquee: Option<(Pos2, BTreeSet<usize>, BTreeSet<usize>)>,
    drag: Option<(Snapshot, Vec2)>,
    grip_drag: Option<handles::Drag>,
    rotation_drag: Option<handles::rotation::RotationDrag>,
}
impl Editor {
    fn ungroup(&mut self) {
        let Some(&i) = self.selected.first() else {
            return;
        };
        if self.selected.len() != 1 {
            return;
        }
        let parent = &self.nodes[i];
        let (Shape::Group(children) | Shape::Bundle(children)) = &parent.shape else {
            return;
        };
        let mut new = self.nodes.clone();
        let count = children.len();
        new.splice(
            i..=i,
            children.iter().cloned().map(|mut o| {
                for k in 0..3 {
                    o.pos[k] += parent.pos[k];
                }
                o
            }),
        );
        self.replace(new);
        self.selected = (i..i + count).collect();
    }
    fn replace(&mut self, new: Scene) {
        let old = std::mem::replace(&mut self.nodes, new);
        self.checkpoint(old);
        self.selected.clear();
    }
    fn add(&mut self, shape: Shape) {
        self.checkpoint(self.nodes.clone());
        self.selected = BTreeSet::from([self.nodes.len()]);
        self.nodes.push(Object {
            basis: Default::default(),
            shape,
            pos: [0.; 3],
            hole: false,
        });
    }
    fn group(&mut self, boolean: bool) -> Result<(), String> {
        let children: Scene = self
            .selected
            .iter()
            .map(|&i| self.nodes[i].clone())
            .collect();
        if boolean {
            combine(&children, [0.; 3])?;
        }
        let mut new: Scene = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.selected.contains(i))
            .map(|(_, o)| o.clone())
            .collect();
        new.push(Object {
            basis: Default::default(),
            shape: if boolean {
                Shape::Group(children)
            } else {
                Shape::Bundle(children)
            },
            pos: [0.; 3],
            hole: false,
        });
        self.replace(new);
        self.selected.insert(self.nodes.len() - 1);
        Ok(())
    }
    fn request(&mut self, action: Intent) {
        self.pending = Some(action);
    }
    fn pending_dialog(&mut self, ctx: &Context) {
        let Some(action) = self.pending.take() else {
            return;
        };
        if self.nodes != self.saved {
            let dialog = Modal::new(Id::new("save-changes")).show(ctx, |ui| {
                ui.heading(palette::text("save_question"));
                ui.horizontal(|ui| {
                    for (n, key) in ["save", "discard", "cancel"].iter().enumerate() {
                        if ui.button(palette::text(key)).clicked() {
                            return Some(n);
                        }
                    }
                    None
                })
                .inner
            });
            match dialog.inner {
                Some(0) => {
                    if let Err(e) = self.files("Opslaan") {
                        self.message = e;
                    }
                    if self.nodes != self.saved {
                        return;
                    }
                }
                Some(1) => {}
                Some(_) => return,
                None => {
                    if !dialog.should_close() {
                        self.pending = Some(action);
                    }
                    return;
                }
            }
        }
        match action {
            Intent::New => self.clear_design(),
            Intent::Open(p) => {
                if let Err(e) = self.open_project(&p) {
                    self.message = e;
                }
            }
            Intent::Close => {
                self.closing = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }
    fn new_design(&mut self) {
        self.request(Intent::New);
    }
    fn clear_design(&mut self) {
        {
            self.nodes.clear();
            self.selected.clear();
            self.saved.clear();
            self.project_path = None;
            self.history = Default::default();
            self.placing = None;
            self.dimensions = None;
            self.message.clear();
            self.camera = Default::default();
        }
    }
    fn open_project(&mut self, path: &std::path::Path) -> Result<(), String> {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let nodes = project_file::decode(path, &bytes)?;
        for o in &nodes {
            o.meshes()?;
        }
        self.saved = nodes.clone();
        self.nodes = nodes;
        self.project_path = Some(path.into());
        self.history = Default::default();
        self.selected.clear();
        self.placing = None;
        self.dimensions = None;
        Ok(())
    }
    fn files(&mut self, op: &str) -> Result<(), String> {
        let project = matches!(op, "Openen" | "Opslaan" | "Opslaan als");
        let ext = if project { project_file::EXT } else { op };
        let dlg = rfd::FileDialog::new();
        let dlg = if op == "Openen" {
            dlg.add_filter("SimpleCAD", &project_file::OPEN_EXTENSIONS)
        } else {
            dlg.add_filter(if project { "SimpleCAD" } else { ext }, &[ext])
        };
        if op == "Openen" {
            if let Some(path) = dlg.pick_file() {
                self.request(Intent::Open(path));
            }
            return Ok(());
        }
        let data = match op {
            "Opslaan" | "Opslaan als" => {
                serde_json::to_vec_pretty(&self.nodes).map_err(|e| e.to_string())?
            }
            _ => {
                let mut parts = Vec::new();
                for o in &self.nodes {
                    o.parts([0.; 3], &mut parts)
                }
                if parts.iter().any(|o| o.hole) {
                    return Err(palette::text("merge_holes_first").into());
                }
                let mesh = combine(&self.nodes, [0.; 3])?;
                if op == "stl" {
                    export::stl(&mesh)
                } else {
                    export::three_mf(&mesh).map_err(|e| e.to_string())?
                }
            }
        };
        let existing = if op == "Opslaan" {
            self.project_path.clone()
        } else {
            None
        };
        let path = if existing.is_some() {
            existing
        } else {
            let name = if project {
                project_file::suggested(self.project_path.as_deref())
            } else {
                format!("Ontwerp.{ext}")
            };
            match dlg.set_file_name(name).save_file() {
                Some(p) if project => Some(project_file::new_path(p)?),
                other => other,
            }
        };
        if let Some(path) = path {
            if project {
                project_file::write(&path, &data)?;
            } else {
                shortcuts::write_file(&path, &data).map_err(|e| e.to_string())?;
            }
            if project {
                self.project_path = Some(path);
                self.saved = self.nodes.clone();
            }
            self.message = "Bestand opgeslagen".into();
        }
        Ok(())
    }
    fn library(&mut self, ui: &mut Ui) {
        if let Some(choice) = self.palette.show(ui) {
            self.dimensions = None;
            self.placing = Some(choice);
        }
    }
    fn scene_list(&mut self, ui: &mut Ui) {
        icons::heading(ui, Icon::Layers, palette::text("objects"));
        ui.separator();
        for (i, o) in self.nodes.iter().enumerate() {
            let on = self.selected.contains(&i);
            let label = format!(
                "{} {}{}",
                o.name(),
                i + 1,
                if o.hole { " · gat" } else { "" }
            );
            let row = ui
                .add_sized([ui.available_width(), 30.], Button::new(label).selected(on))
                .on_hover_text("Klik om deze vorm aan de selectie toe te voegen of eruit te halen");
            icons::draw(
                ui.painter(),
                pos2(row.rect.left() + 16., row.rect.center().y),
                Icon::Cube,
                ui.visuals().text_color(),
            );
            if row.clicked() {
                if on {
                    self.selected.remove(&i);
                } else {
                    self.selected.insert(i);
                }
            }
        }
    }
    fn inspector(&mut self, ui: &mut Ui) {
        icons::heading(ui, Icon::Sliders, "Eigenschappen");
        ui.separator();
        if self.selected.len() == 1 {
            let i = *self.selected.first().unwrap();
            let before = self.nodes.clone();
            let center = self.selection_center();
            let bounds = self.selection_bounds();
            let o = &mut self.nodes[i];
            ui.separator();
            ui.strong(o.name());
            if !matches!(o.shape, Shape::Bundle(_)) {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut o.hole, false, "Massief");
                    ui.selectable_value(&mut o.hole, true, "Gat");
                });
            }
            if let Shape::Text(content, d, font) = &mut o.shape {
                let mut chosen = *font;
                ComboBox::from_label(palette::text("font"))
                    .selected_text(font.name())
                    .show_ui(ui, |ui| {
                        let mut section = "";
                        for face in text_shape::Typeface::ALL {
                            if section != face.section() {
                                section = face.section();
                                ui.separator();
                                ui.strong(palette::text(section));
                            }
                            ui.selectable_value(&mut chosen, face, face.name());
                        }
                    });
                if chosen != *font {
                    match text_shape::mesh(content, *d, [0.; 3], chosen) {
                        Ok(_) => *font = chosen,
                        Err(e) => self.message = e,
                    }
                }
                let id = ui.id().with(("text-draft", i, content.as_str()));
                let mut draft = ui
                    .data_mut(|m| m.get_temp::<String>(id))
                    .unwrap_or_else(|| content.clone());
                let input = ui.add(
                    TextEdit::singleline(&mut draft)
                        .char_limit(48)
                        .hint_text(palette::text("text_shape")),
                );
                if input.changed() {
                    ui.data_mut(|m| m.insert_temp(id, draft.clone()));
                }
                if ui
                    .add_enabled(draft != *content, Button::new(palette::text("text_apply")))
                    .clicked()
                    || input.lost_focus()
                        && ui.input(|i| i.key_pressed(Key::Enter))
                        && draft != *content
                {
                    let change = (|| {
                        let old = text_shape::extents(content, *font)?;
                        let new = text_shape::extents(&draft, *font)?;
                        let size = [d[0] * new[0] / old[0], d[1] * new[1] / old[1], d[2]];
                        text_shape::mesh(&draft, size, [0.; 3], *font)?;
                        Ok::<_, String>(size)
                    })();
                    match change {
                        Ok(size) => {
                            ui.data_mut(|m| m.remove::<String>(id));
                            *content = draft;
                            *d = size;
                        }
                        Err(e) => self.message = e,
                    }
                }
            }
            fn fields(
                ui: &mut Ui,
                title: &str,
                labels: [&str; 3],
                v: &mut [f64; 3],
                min: f64,
                max: f64,
                unit: &str,
            ) {
                ui.separator();
                ui.strong(title);
                ui.columns(3, |cols| {
                    for (k, (col, n)) in cols.iter_mut().zip(v).enumerate() {
                        col.small(labels[k]);
                        col.add_sized(
                            [col.available_width(), 26.],
                            DragValue::new(n)
                                .range(min..=max)
                                .clamp_existing_to_range(false)
                                .speed(0.25)
                                .suffix(unit),
                        );
                    }
                });
            }
            handles::edit_world_position(o, bounds, |p| {
                fields(
                    ui,
                    palette::text("position"),
                    ["X", "Y", "Z"],
                    p,
                    -1000.,
                    1000.,
                    " mm",
                )
            });
            match &mut o.shape {
                Shape::Detailed(_, d, _)
                | Shape::Text(_, d, _)
                | Shape::Box(d)
                | Shape::Cylinder(d)
                | Shape::Primitive(_, d) => fields(
                    ui,
                    "Afmetingen",
                    ["Breedte", "Diepte", "Hoogte"],
                    d,
                    0.1,
                    1000.,
                    " mm",
                ),
                Shape::Group(_) | Shape::Bundle(_) => {
                    if let Some(b) = bounds {
                        let dims = std::array::from_fn(|k| b.size(k));
                        let mut target = dims;
                        fields(
                            ui,
                            palette::text("group_dims"),
                            ["width", "depth", "height"].map(palette::text),
                            &mut target,
                            0.1,
                            1000.,
                            " mm",
                        );
                        if target != dims {
                            match handles::resize_group(o, b, target) {
                                Ok(new) => *o = new,
                                Err(e) => self.message = e,
                            }
                        }
                    }
                }
            }
            primitives::detail::inspector(ui, &mut o.shape);
            if let Some(center) = center {
                let old = o.basis.angles();
                let mut angles = old;
                fields(
                    ui,
                    palette::text("orientation"),
                    ["X", "Y", "Z"],
                    &mut angles,
                    -360.,
                    360.,
                    "°",
                );
                if angles != old && angles.iter().all(|v| v.is_finite()) {
                    o.set_angles(old, angles, center);
                }
            }
            let down = ui.input(|i| i.pointer.primary_down());
            if self.inspector_cancelled {
                self.nodes = before;
                if !down {
                    self.inspector_cancelled = false;
                }
            } else {
                if self.nodes != before {
                    if down {
                        self.inspector_drag.get_or_insert_with(|| Snapshot {
                            nodes: before,
                            selected: self.selected.clone(),
                        });
                    } else if self.inspector_drag.is_none() {
                        self.checkpoint(before);
                    }
                }
                if !down
                    && let Some(s) = self.inspector_drag.take()
                    && self.nodes != s.nodes
                {
                    self.record(s);
                }
            }
        } else {
            ui.label(palette::text("inspect_hint"));
        }
        if self.selected.len() > 1 {
            ui.separator();
            ui.strong(palette::text("rotate"));
            let step = self.rotation_step.get_or_insert(15.);
            ui.horizontal(|ui| {
                ui.label(palette::text("angle_step"));
                ui.add(
                    DragValue::new(step)
                        .speed(1.)
                        .range(-360.0..=360.)
                        .suffix("°"),
                );
            });
            let step = *step;
            ui.horizontal(|ui| {
                for (k, label) in ["X", "Y", "Z"].iter().enumerate() {
                    if ui
                        .button(*label)
                        .on_hover_text(palette::text("rotate_hint"))
                        .clicked()
                    {
                        self.rotate_selection(k, step);
                    }
                }
            });
        }
    }
    fn edit_commands(&mut self, ui: &mut Ui) {
        for (label, boolean, hint) in [
            (
                "Groeperen",
                false,
                "Bij elkaar houden zonder vormen te versmelten",
            ),
            (palette::text("merge"), true, palette::text("merge_hint")),
        ] {
            let bundle = self.selected.len() == 1
                && self
                    .selected
                    .first()
                    .is_some_and(|&i| matches!(self.nodes[i].shape, Shape::Bundle(_)));
            if ui
                .add_enabled(
                    self.selected.len() > 1 || boolean && bundle,
                    Button::new(label),
                )
                .on_hover_text(hint)
                .clicked()
            {
                self.message = match self.group(boolean) {
                    Ok(()) => hint.into(),
                    Err(e) => e,
                };
            }
        }
        if let Some(&i) = self.selected.first()
            && self.selected.len() == 1
            && matches!(self.nodes[i].shape, Shape::Group(_) | Shape::Bundle(_))
            && ui.button("Groep opheffen").clicked()
        {
            self.ungroup();
        }
        if ui
            .add_enabled(!self.selected.is_empty(), Button::new("Verwijderen"))
            .clicked()
        {
            self.delete_selected();
        }
    }
}
#[cfg(test)]
mod selection_tests {
    use super::*;
    #[test]
    fn grouping_does_not_cut_until_boolean() {
        let mut e = Editor::default();
        e.add(Shape::Box([20.; 3]));
        e.add(Shape::Cylinder([5., 5., 25.]));
        e.nodes[1].hole = true;
        e.selected.insert(0);
        e.group(false).unwrap();
        let group = &e.nodes[0];
        let pieces = group.meshes().unwrap();
        assert_eq!(pieces.len(), 2);
        assert!(pieces[1].0);
        let saved = serde_json::to_vec(group).unwrap();
        assert_eq!(&serde_json::from_slice::<Object>(&saved).unwrap(), group);
        e.group(true).unwrap();
        let pieces = e.nodes[0].meshes().unwrap();
        assert_eq!(pieces.len(), 1);
        assert!(!pieces[0].0);
        assert!(pieces[0].1.is_manifold());
    }
}
impl eframe::App for Editor {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        if ui.input(|i| i.viewport().close_requested()) && !self.closing && self.nodes != self.saved
        {
            ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
            self.request(Intent::Close);
        }
        if self.pending.is_none() {
            self.history_keys(ui.ctx());
        }
        self.shortcuts_help(ui.ctx());
        #[cfg(windows)]
        self.updates.tick(ui.ctx());
        let width = ui.available_width();
        let compact = width < 780.;
        egui::Panel::top("commands").show(ui, |ui| {
            ui.add_space(4.);
            ui.horizontal_wrapped(|ui| {
                if icons::command(ui, Icon::New, "Nieuw", true, true).clicked() {
                    self.new_design();
                }
                ui.separator();
                for (op, label, icon) in [
                    ("Openen", "Openen", Icon::Open),
                    ("Opslaan", "Opslaan", Icon::Save),
                    ("stl", "Export STL", Icon::Cube),
                    ("3mf", "Export 3MF", Icon::Cube),
                ] {
                    if icons::command(ui, icon, label, true, false).clicked()
                        && let Err(e) = self.files(op)
                    {
                        self.message = e;
                    }
                }
                ui.separator();
                self.history_buttons(ui);
                ui.separator();
                self.edit_commands(ui);
                ui.separator();
                ui.menu_button(format!("⚙  {}", palette::text("settings")), |ui| {
                    if ui.button(palette::text("help")).clicked() {
                        self.show_shortcuts = true;
                        ui.close();
                    }
                    if ui.button(palette::text("about")).clicked() {
                        self.show_about = true;
                        ui.close();
                    }
                    ui.separator();
                    let mut on = !self.preview.disabled;
                    if ui
                        .checkbox(&mut on, palette::text("hole_preview"))
                        .changed()
                    {
                        self.preview.disabled = !on;
                    }
                    ui.separator();
                    #[cfg(windows)]
                    self.updates.settings(ui, &mut self.message);
                    let theme = ui.ctx().theme();
                    for (t, key) in [(Theme::Light, "light"), (Theme::Dark, "dark")] {
                        if ui
                            .selectable_label(t == theme, palette::text(key))
                            .clicked()
                            && let Err(e) = appearance::choose(ui.ctx(), t)
                        {
                            self.message = format!("{}: {e}", palette::text("theme_save"));
                        }
                    }
                });
            });
        });
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                #[cfg(windows)]
                self.updates.status(ui, &mut self.message);
                ui.strong(format!("{} geselecteerd", self.selected.len()));
                ui.separator();
                ui.label(palette::text("mouse_hint"));
                ui.separator();
                ui.label(format!("1 mm   ·   {:.0}%", self.camera.zoom / 4.2 * 100.));
            });
            if let Some(err) = &self.preview.error {
                ui.label(format!("{}: {err}", palette::text("preview_error")));
            }
            if !self.message.is_empty() {
                ui.label(&self.message);
            }
        });
        if !compact {
            egui::Panel::left("shapes")
                .default_size((width * 0.21).clamp(228., 345.))
                .min_size(218.)
                .max_size(390.)
                .show(ui, |ui| {
                    ScrollArea::vertical().show(ui, |ui| self.library(ui));
                });
        }
        egui::Panel::right("inspector")
            .default_size((width * 0.20).clamp(218., 340.))
            .min_size(218.)
            .max_size(310.)
            .show(ui, |ui| {
                if compact {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.objects_tab, false, palette::text("title"));
                        ui.selectable_value(&mut self.objects_tab, true, palette::text("objects"));
                    });
                }
                ScrollArea::vertical().show(ui, |ui| {
                    if compact && !self.objects_tab {
                        self.library(ui);
                    } else {
                        let h = ui.available_height();
                        Frame::group(ui.style()).show(ui, |ui| {
                            ui.set_min_width((ui.available_width() - 1.).max(1.));
                            ui.set_min_height((h * 0.49).clamp(155., 335.));
                            self.inspector(ui);
                        });
                        ui.add_space(3.);
                        Frame::group(ui.style()).show(ui, |ui| {
                            ui.set_min_width((ui.available_width() - 1.).max(1.));
                            ui.set_min_height((h * 0.39).clamp(95., 300.));
                            self.scene_list(ui);
                        });
                    }
                });
            });
        CentralPanel::default().show(ui, |ui| {
            self.canvas(ui);
        });
        self.pending_dialog(ui.ctx());
    }
}
fn main() -> eframe::Result {
    eframe::run_native(
        "SimpleCAD",
        eframe::NativeOptions {
            viewport: ViewportBuilder::default()
                .with_icon(
                    eframe::icon_data::from_png_bytes(include_bytes!("../assets/app-icon.png"))
                        .expect("bundled SimpleCAD icon"),
                )
                .with_inner_size([1280., 780.]),
            ..Default::default()
        },
        Box::new(|cc| {
            appearance::setup(&cc.egui_ctx);
            let mut editor = Editor::default();
            if let Some(path) = std::env::args_os().nth(1)
                && let Err(e) = editor.open_project(std::path::Path::new(&path))
            {
                editor.message = e;
            }
            Ok(Box::new(editor))
        }),
    )
}
