//! Classic drawing workspace. All toolbar buttons use registered application commands; the
//! original command entry, document renderer, palettes and keyboard routing remain unchanged.

use std::collections::{BTreeMap, BTreeSet};

use egui::{Color32, Ui};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    CadApp,
    icons::{self, Icon},
    menus,
    theme::Tokens,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Classic2014,
    #[default]
    Modern,
}

impl Mode {
    pub fn dock(self) -> crate::docking::Workspace {
        match self {
            Self::Classic2014 => crate::docking::classic_workspace(),
            Self::Modern => crate::docking::default_workspace(),
        }
    }

    pub(crate) fn canvas(self, mut canvas: crate::theme::Canvas) -> crate::theme::Canvas {
        if self == Self::Classic2014 && canvas.model.is_none() {
            canvas.model = Some(Color32::BLACK);
        }
        canvas
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Group {
    Standard,
    Layers,
    Properties,
    Styles,
    DrawOrder,
    Draw,
    Modify,
    Dimension,
    ObjectSnap,
    Inquiry,
    Blocks,
    Ucs,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Toolbars(BTreeSet<Group>);

impl Default for Toolbars {
    fn default() -> Self {
        Self([Group::Standard, Group::Layers, Group::Properties, Group::Styles, Group::DrawOrder, Group::Draw, Group::Modify].into())
    }
}

type Tool = (Icon, &'static str);
use Icon::*;
const STANDARD: &[Tool] = &[
    (New, "new"),
    (Open, "open"),
    (Save, "qsave"),
    (SaveAs, "saveas"),
    (Plot, "plot"),
    (Preview, "preview"),
    (Undo, "u"),
    (Redo, "redo"),
    (Pan, "pan"),
    (ZoomWindow, "zoom.window"),
    (ZoomExtents, "zoom.extents"),
];
const LAYERS: &[Tool] = &[
    (Layers, "ui.dialog.layers"),
    (MakeCurrent, "laymcur"),
    (LayerPrev, "layerp"),
    (LayerOff, "layoff"),
    (LayerIso, "layiso"),
    (LayerFreeze, "layfrz"),
    (LayerLock, "laylck"),
];
const PROPERTIES: &[Tool] =
    &[(Properties, "ui.panel.properties"), (MatchProp, "matchprop"), (Line, "linetype"), (Lineweight, "lweight"), (LayerProps, "color")];
const STYLES: &[Tool] = &[(TextStyle, "style"), (DimStyle, "dimstyle"), (Table, "tablestyle"), (MLeader, "mleaderstyle")];
const DRAW_ORDER: &[Tool] =
    &[(MoveTop, "draworder.front"), (MoveBottom, "draworder.back"), (MoveUp, "draworder.above"), (MoveDown, "draworder.under")];
const DRAW: &[Tool] = &[
    (Line, "line"),
    (XLine, "xline"),
    (Polyline, "pline"),
    (Polygon, "polygon"),
    (Rectangle, "rectang"),
    (Arc, "arc"),
    (Circle, "circle"),
    (RevCloud, "revcloud"),
    (Spline, "spline"),
    (Ellipse, "ellipse"),
    (Point, "point.multiple"),
    (Donut, "donut"),
    (Ray, "ray"),
    (Hatch, "hatch"),
    (Gradient, "gradient"),
    (Boundary, "boundary"),
    (Region, "region"),
    (Wipeout, "wipeout"),
    (Table, "table"),
    (MText, "mtext"),
];
const MODIFY: &[Tool] = &[
    (Erase, "erase"),
    (Copy, "copy"),
    (Mirror, "mirror"),
    (Offset, "offset"),
    (ArrayRect, "arrayrect"),
    (ArrayPolar, "arraypolar"),
    (Move, "move"),
    (Rotate, "rotate"),
    (Scale, "scale"),
    (Stretch, "stretch"),
    (Lengthen, "lengthen"),
    (Trim, "trim"),
    (Extend, "extend"),
    (Break, "break"),
    (Chamfer, "chamfer"),
    (Fillet, "fillet"),
    (Explode, "explode"),
    (Join, "join"),
    (MatchProp, "matchprop"),
];
const DIMENSION: &[Tool] = &[
    (DimLinear, "dimlinear"),
    (DimAligned, "dimaligned"),
    (DimAngular, "dimangular"),
    (DimArc, "dimarc"),
    (DimRadius, "dimradius"),
    (DimDiameter, "dimdiameter"),
    (DimOrdinate, "dimordinate"),
    (DimBaseline, "dimbaseline"),
    (DimContinue, "dimcontinue"),
    (QDim, "qdim"),
];
const OBJECT_SNAP: &[Tool] = &[(Osnap, "osnap"), (Gear, "ui.dialog.dsettings")];
const INQUIRY: &[Tool] = &[(Distance, "dist"), (Area, "area"), (List, "list")];
const BLOCKS: &[Tool] = &[(Insert, "insert"), (BlockCreate, "block"), (BlockEdit, "bedit"), (AttDef, "attdef")];
const UCS: &[Tool] = &[(Grid, "ucs.world"), (Point, "ucs.origin"), (SelectObjects, "ucs.3point")];

const GROUPS: &[(Group, &str, &[Tool])] = &[
    (Group::Standard, "Standard toolbar", STANDARD),
    (Group::Layers, "Layers toolbar", LAYERS),
    (Group::Properties, "Properties toolbar", PROPERTIES),
    (Group::Styles, "Styles toolbar", STYLES),
    (Group::DrawOrder, "Draw Order toolbar", DRAW_ORDER),
    (Group::Draw, "Draw toolbar", DRAW),
    (Group::Modify, "Modify toolbar", MODIFY),
    (Group::Dimension, "Dimension toolbar", DIMENSION),
    (Group::ObjectSnap, "Object Snap toolbar", OBJECT_SNAP),
    (Group::Inquiry, "Inquiry toolbar", INQUIRY),
    (Group::Blocks, "Blocks toolbar", BLOCKS),
    (Group::Ucs, "UCS toolbar", UCS),
];

fn current_layer(app: &mut CadApp, ui: &mut Ui) {
    let Ok(drawing) = app.session.doc() else { return };
    let shown = drawing.header.str("CLAYER", "0");
    let mut next = None;
    ui.menu_button(format!("{}: {shown}", crate::i18n::t("Layer")), |ui| {
        egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
            for layer in &drawing.layers {
                if ui.selectable_label(layer.name == shown, layer.name.as_str()).clicked() {
                    next = Some(layer.name.clone());
                    ui.close();
                }
            }
        });
    });
    if let Some(name) = next {
        let _ = app.run("layer.current", json!({"name":name}));
    }
}

fn current_property(app: &mut CadApp, ui: &mut Ui, id: &str) {
    let Ok(drawing) = app.session.doc() else { return };
    let header = &drawing.header;
    let mut change = None;
    if id == "color" {
        let current = gencad_color::Color::from_aci(header.i64("CECOLOR", 256) as i16).name();
        ui.menu_button(format!("{}: {}", crate::i18n::t("Color"), crate::i18n::t(&current)), |ui| {
            for (name, value) in
                [("ByLayer", 256), ("ByBlock", 0), ("Red", 1), ("Yellow", 2), ("Green", 3), ("Cyan", 4), ("Blue", 5), ("Magenta", 6), ("White", 7)]
            {
                if ui.button(crate::i18n::t(name)).clicked() {
                    change = Some(json!({"color":value}));
                    ui.close();
                }
            }
        });
    } else {
        let current = gencad_doc::Lineweight::from_dxf(header.i64("CELWEIGHT", -1) as i16).name();
        ui.menu_button(format!("{}: {}", crate::i18n::t("Lineweight"), crate::i18n::t(&current)), |ui| {
            egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                for (name, value) in ["ByLayer", "ByBlock", "Default"].into_iter().map(|name| (crate::i18n::t(name).to_owned(), json!(name))).chain(
                    gencad_doc::Lineweight::STANDARD.into_iter().map(|value| {
                        let mm = f64::from(value) / 100.0;
                        (format!("{mm:.2} mm"), json!(mm))
                    }),
                ) {
                    if ui.button(name).clicked() {
                        change = Some(json!({"lineweight":value}));
                        ui.close();
                    }
                }
            });
        });
    }
    if let Some(params) = change {
        let _ = app.run(id, params);
    }
}

fn button(app: &mut CadApp, ui: &mut Ui, (icon, id): Tool, size: f32) {
    if matches!(id, "color" | "lweight") {
        current_property(app, ui, id);
        return;
    }
    // All ids are tested against the actual registry. Preserve the same availability decisions
    // and interactive dispatcher as the menus, including dialogs and selection-aware commands.
    let entry = if let Some(spec) = gencad_engine::cmd::find_command(id) {
        (spec.label, crate::clipboard::offered(&app.session, spec))
    } else if let Some(&(_, label, _, _)) = menus::UI_COMMANDS.iter().find(|c| c.0 == id) {
        (label, app.session.doc().is_ok())
    } else {
        return;
    };
    if ui.add_enabled_ui(entry.1, |ui| icons::button(ui, icon, size, entry.0, false)).inner.clicked() {
        menus::activate(app, id);
    }
}

pub(crate) fn top(app: &mut CadApp, ui: &mut Ui) {
    egui::Panel::top("gencad_classic_top")
        .exact_size(39.0)
        .frame(egui::Frame::NONE.fill(Tokens::get().chrome).inner_margin(egui::Margin::symmetric(4, 2)))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.menu_button(crate::i18n::t("Classic Toolbars"), |ui| {
                    for &(group, label, _) in GROUPS {
                        let mut visible = app.ui.classic_toolbars.0.contains(&group);
                        if ui.checkbox(&mut visible, crate::i18n::t(label)).changed() {
                            if visible {
                                app.ui.classic_toolbars.0.insert(group);
                            } else {
                                app.ui.classic_toolbars.0.remove(&group);
                            }
                        }
                    }
                });
                egui::ScrollArea::horizontal().id_salt("gencad_classic_top_scroll").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for &(group, label, tools) in GROUPS {
                            if matches!(group, Group::Draw | Group::Modify) || !app.ui.classic_toolbars.0.contains(&group) {
                                continue;
                            }
                            ui.separator();
                            ui.label(crate::i18n::t(label));
                            if group == Group::Layers {
                                current_layer(app, ui);
                            }
                            for &tool in tools {
                                button(app, ui, tool, 26.0);
                            }
                        }
                    });
                });
            });
        });
}

pub(crate) fn sides(app: &mut CadApp, ui: &mut Ui) {
    for (group, tools) in [(Group::Draw, DRAW), (Group::Modify, MODIFY)] {
        if !app.ui.classic_toolbars.0.contains(&group) {
            continue;
        }
        let panel = if group == Group::Draw { egui::Panel::left("gencad_classic_draw") } else { egui::Panel::right("gencad_classic_modify") };
        panel.exact_size(38.0).frame(egui::Frame::NONE.fill(Tokens::get().chrome).inner_margin(egui::Margin::same(3))).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt(group as u8).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    for &tool in tools {
                        button(app, ui, tool, 27.0);
                    }
                });
            });
        });
    }
}

/// Classic organization for a registered command that already exposes a menu.
pub(crate) fn path(path: &[&'static str]) -> Vec<&'static str> {
    if path.starts_with(&["Tools", "Parametric"]) {
        std::iter::once("Parametric").chain(path.iter().copied().skip(2)).collect()
    } else if path.first() == Some(&"Window") && path.get(1) == Some(&"Parameters Manager") {
        vec!["Parametric", "Parameters Manager"]
    } else {
        path.to_vec()
    }
}

/// Data-only entries with required arguments must not be presented as one-click actions.
fn command_path(spec: &gencad_engine::cmd::CommandSpec) -> (Vec<&'static str>, bool) {
    if spec.menu.len() >= 2 {
        return (path(spec.menu), true);
    }
    let source = if spec.interactive.is_some() { "Interactive Commands" } else { "Command Line / API" };
    let family = spec.id.split_once('.').map_or("Other Commands", |(family, _)| family);
    (vec!["Help", "Extended Commands", source, family, spec.label], spec.interactive.is_some())
}

pub(crate) fn extra_interactive(spec: &gencad_engine::cmd::CommandSpec) -> Option<Vec<&'static str>> {
    (spec.menu.len() < 2 && spec.interactive.is_some()).then(|| command_path(spec).0)
}

pub(crate) fn is_command(id: &str) -> bool {
    matches!(id, "ui.workspace.classic" | "ui.workspace.modern" | "ui.workspace.reset" | "ui.workspace.inventory")
}

pub(crate) fn route(app: &mut CadApp, id: &str) -> Option<Result<Value, String>> {
    match id {
        "ui.workspace.classic" => app.set_workspace_mode(Mode::Classic2014),
        "ui.workspace.modern" => app.set_workspace_mode(Mode::Modern),
        "ui.workspace.reset" => {
            if app.ui.workspace_mode == Mode::Classic2014 {
                app.ui.classic_toolbars = Toolbars::default();
            }
            return Some(crate::docking::command(app, true, &Value::Null));
        }
        "ui.workspace.inventory" => return Some(Ok(inventory())),
        _ => return None,
    }
    Some(Ok(json!({"workspaceMode":app.ui.workspace_mode})))
}

/// Queryable, complete command/category inventory for acceptance and migration. Alias conflicts
/// are surfaced without silently remapping the upstream or user keyboard/command aliases.
pub fn inventory() -> Value {
    let specs = gencad_engine::command_specs();
    let mut ids = BTreeMap::<&str, usize>::new();
    let mut owners = BTreeMap::<String, BTreeSet<&str>>::new();
    let mut rows = Vec::new();
    for spec in specs {
        *ids.entry(spec.id).or_default() += 1;
        for alias in std::iter::once(spec.id).chain(spec.aliases.iter().copied()) {
            owners.entry(alias.to_ascii_lowercase()).or_default().insert(spec.id);
        }
        let (menu, clickable) = command_path(spec);
        rows.push(json!({"id":spec.id,"label":spec.label,"aliases":spec.aliases,"params":spec.params,"menu":menu,"clickable":clickable}));
    }
    let duplicate_ids: Vec<_> = ids.into_iter().filter(|(_, count)| *count > 1).map(|(id, _)| id).collect();
    let alias_collisions: BTreeMap<_, _> = owners.into_iter().filter(|(_, ids)| ids.len() > 1).collect();
    let toolbars: BTreeMap<_, _> = GROUPS.iter().map(|(_, label, tools)| (*label, tools.iter().map(|(_, id)| *id).collect::<Vec<_>>())).collect();
    json!({"commands":rows,"toolbars":toolbars,"duplicateIds":duplicate_ids,"aliasCollisions":alias_collisions})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_toolbar_buttons_resolve_and_all_engine_commands_are_categorized() {
        let map = inventory();
        assert_eq!(map["commands"].as_array().unwrap().len(), gencad_engine::command_specs().len());
        assert_eq!(map["duplicateIds"], json!([]));
        assert!(map["commands"].as_array().unwrap().iter().all(|row| row["menu"].as_array().unwrap().len() >= 2));
        for &(_, _, tools) in GROUPS {
            let ids: BTreeSet<_> = tools.iter().map(|(_, id)| *id).collect();
            assert_eq!(ids.len(), tools.len());
            assert!(ids.iter().all(|id| gencad_engine::cmd::find_command(id).is_some() || menus::is_ui_command(id)));
        }
    }

    #[test]
    fn click_the_visible_classic_line_button_on_a_narrow_window() {
        let mut app = CadApp::new(gencad_engine::Session::default(), crate::Services::default());
        let ctx = egui::Context::default();
        app.set_workspace_mode(Mode::Classic2014);
        let frame = |app: &mut CadApp, events: Vec<egui::Event>| {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(390.0, 740.0))),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(raw, |ui| {
                app.logic(ui.ctx());
                app.ui(ui);
            });
            // The input harness has no renderer to consume texture updates.
            output.textures_delta.clear();
        };
        frame(&mut app, Vec::new());
        frame(&mut app, Vec::new());
        let find = |app: &mut CadApp, label| {
            let (request, _response) = crate::control::ControlRequest::new("ui.elements", json!({"label":label}));
            let crate::control::Outcome::Done(result) = crate::control::handle(app, &ctx, &request) else {
                panic!("ui.elements returned an unexpected result");
            };
            let item = result["result"].as_array().unwrap().iter().find(|widget| widget["visible"] == true && widget["enabled"] == true).unwrap();
            let rect: [f32; 4] = serde_json::from_value(item["rect"].clone()).unwrap();
            egui::pos2(rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0)
        };
        let draw = find(&mut app, "Line");
        let modify = find(&mut app, "Erase");
        assert!(draw.x < 195.0 && modify.x > 195.0);
        let pointer =
            |pressed| egui::Event::PointerButton { pos: draw, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        frame(&mut app, vec![egui::Event::PointerMoved(draw), pointer(true)]);
        frame(&mut app, vec![pointer(false)]);
        assert_eq!(app.session.running.as_ref().map(|command| command.id.as_str()), Some("line"));
    }

    #[test]
    fn switching_modes_preserves_panel_layouts_and_the_running_cad_command() {
        use crate::Services;
        use crate::docking::Panel;
        let mut app = CadApp::new(gencad_engine::Session::default(), Services::default());
        let modern = app.ui.docking.clone();
        app.run("ui.workspace.classic", Value::Null).unwrap();
        assert_eq!(app.ui.workspace_mode, Mode::Classic2014);
        assert!(!app.ui.show_toolsets && !app.ui.show_palettes);
        app.run("ui.panel.layers", Value::Null).unwrap();
        let classic = app.ui.docking.clone();
        assert!(classic.layout().contains(&Panel::Layers));
        menus::activate(&mut app, DRAW[0].1);
        assert_eq!(app.session.running.as_ref().map(|command| command.id.as_str()), Some("line"));
        app.cmd.buffer = "10,20".to_owned();
        menus::activate(&mut app, "ui.workspace.modern");
        assert_eq!(app.cmd.buffer, "10,20");
        assert_eq!(app.ui.docking, modern);
        assert_eq!(app.session.running.as_ref().map(|command| command.id.as_str()), Some("line"));
        app.set_workspace_mode(Mode::Classic2014);
        assert_eq!(app.ui.docking, classic);
        assert_eq!(app.session.running.as_ref().map(|command| command.id.as_str()), Some("line"));
    }

    #[test]
    fn classic_colors_only_change_the_default_model_background() {
        let custom = crate::theme::Canvas { model: Some(Color32::RED), paper: Some(Color32::BLUE), ..Default::default() };
        assert_eq!(Mode::Classic2014.canvas(custom), custom);
        assert_eq!(Mode::Modern.canvas(Default::default()), Default::default());
        let classic = Mode::Classic2014.canvas(Default::default());
        assert_eq!(classic.model, Some(Color32::BLACK));
        assert_eq!(classic.paper, None);
    }
}
