//! Touch layout editor in the port menu: TH15/TH10-style top toolbar and blue-purple selection marker.

use super::overlay::{button, esc_button, label, menu_glyph, selected_color, white};
use super::touch::{
    BUTTON_MM, Control, Ctl, Screen, TouchConfig, TouchLayout, TouchSource,
};
use crate::i18n::{self, Lang};
use egui::{
    Align2, Color32, FontId, Id, Order, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, pos2, vec2,
};
use th08_render::gfx::SafeArea;

pub enum EditOut {
    Save(TouchLayout),
    Cancel,
}

pub struct TouchEdit {
    src: TouchSource,
    selected: Option<Ctl>,
}

enum Adjust {
    Smaller,
    Larger,
    Toggle,
    LessOpaque,
    MoreOpaque,
}

impl TouchEdit {
    pub fn new(cfg: TouchConfig) -> Self {
        let selected = cfg
            .layout
            .landscape
            .iter()
            .find(|c| c.visible)
            .or_else(|| cfg.layout.landscape.first())
            .map(|c| c.ctl);
        Self {
            src: TouchSource::new(cfg),
            selected,
        }
    }

    pub fn layout(&self) -> &TouchLayout {
        &self.src.cfg.layout
    }

    // Window size (px), winit scale factor and safe area: the same placement as the game's overlay.
    pub fn set_window(&mut self, (w, h): (u32, u32), scale_factor: f64, safe: SafeArea) {
        self.src.set_window(w, h, scale_factor, safe);
    }

    fn control(&self, ctl: Ctl) -> Option<Control> {
        let l = self.src.landscape();
        self.src
            .cfg
            .layout
            .controls(l)
            .iter()
            .copied()
            .find(|c| c.ctl == ctl)
    }

    // One pass; `ppp`: window px per egui point.
    pub fn ui(&mut self, ctx: &egui::Context, lang: Lang, ppp: f32) -> Option<EditOut> {
        let pt = |p: [f32; 2]| pos2(p[0] / ppp, p[1] / ppp);
        let land = self.src.landscape();
        // The Move zone first: buttons over it win the hit test.
        let mut list: Vec<Control> = self.src.cfg.layout.controls(land).to_vec();
        list.sort_by_key(|c| c.ctl != Ctl::Move);
        let screen = ctx.content_rect();
        egui::Area::new(Id::unique("touch edit area"))
            .order(Order::Background)
            .fixed_pos(Pos2::ZERO)
            .show(ctx, |ui| {
                ui.allocate_rect(screen, Sense::hover());
                ui.painter()
                    .rect_filled(screen, 0.0, Color32::from_black_alpha(102));
                for c in &list {
                    let p = self.src.place(c);
                    let rect = Rect::from_center_size(
                        pt(p.centre),
                        vec2(2.0 * p.half[0] / ppp, 2.0 * p.half[1] / ppp),
                    );
                    let r = ui.interact(
                        rect,
                        Id::unique(("touch edit", c.ctl.name())),
                        Sense::click_and_drag(),
                    );
                    if r.clicked() || r.drag_started() {
                        self.selected = Some(c.ctl);
                    }
                    if r.dragged() {
                        let d = r.drag_delta() * ppp;
                        self.src.edit_move(c.ctl, [d.x, d.y]);
                    }
                }
                if let Some(s) = self.selected {
                    let z = ui.input(egui::InputState::zoom_delta);
                    if z != 1.0 {
                        self.src.edit_scale(s, z);
                    }
                }
                self.draw(ui.painter(), lang, ppp);
            });
        self.panel(ctx, lang)
    }

    fn draw(&self, p: &egui::Painter, lang: Lang, ppp: f32) {
        let pt = |v: [f32; 2]| pos2(v[0] / ppp, v[1] / ppp);
        let mut list: Vec<Control> = self.src.cfg.layout.controls(self.src.landscape()).to_vec();
        list.sort_by_key(|c| c.ctl != Ctl::Move);
        let dp = self.src.dp();
        for c in &list {
            let pl = self.src.place(c);
            let centre = pt(pl.centre);
            let half = vec2(pl.half[0] / ppp, pl.half[1] / ppp);
            let base = (self.src.cfg.opacity * c.opacity).clamp(0.0, 1.0);
            // TH15/TH10 editor: visible controls are raised to 55 %, hidden ones are dim ghosts (28 %).
            let a = if c.visible {
                base.max(0.55)
            } else {
                (base * 0.42).max(0.28)
            };
            let sel = self.selected == Some(c.ctl);
            if c.ctl == Ctl::Move {
                let r = Rect::from_center_size(centre, half * 2.0);
                p.rect(
                    r,
                    6.0,
                    white(a * 0.1),
                    Stroke::new(2.0, white(a * 0.6)),
                    StrokeKind::Inside,
                );
                p.text(
                    centre,
                    Align2::CENTER_CENTER,
                    label(lang, c.ctl, Screen::Play),
                    FontId::proportional(18.0),
                    white(a.max(0.3) * 1.6),
                );
                if sel {
                    p.rect_stroke(
                        r,
                        6.0,
                        Stroke::new(3.0 * dp, selected_color()),
                        StrokeKind::Inside,
                    );
                }
            } else {
                match c.ctl {
                    Ctl::Pause => esc_button(p, centre, half.x, a, dp, false),
                    Ctl::Menu => menu_glyph(p, centre, half.x, a, dp, false),
                    _ => button(
                        p,
                        centre,
                        half.x,
                        label(lang, c.ctl, Screen::Play),
                        a,
                        false,
                        dp,
                    ),
                }
                if sel {
                    p.circle_stroke(
                        centre,
                        half.x + 3.0,
                        Stroke::new(3.0 * dp, selected_color()),
                    );
                }
            }
        }
    }

    fn status(&self, lang: Lang) -> String {
        let Some(c) = self.selected.and_then(|s| self.control(s)) else {
            return i18n::ui(lang, "touch_hint").to_string();
        };
        let size = if c.ctl == Ctl::Move {
            format!("{:.0}%", c.w * 100.0)
        } else {
            format!("{:.0} dp", c.w * 160.0 / 25.4)
        };
        let opacity = format!("{:.0}", c.opacity * 100.0);
        let state = i18n::ui(lang, if c.visible { "touch_shown" } else { "touch_hidden" });
        i18n::ui_fmt(
            lang,
            "touch_selected",
            &[
                ("name", label(lang, c.ctl, Screen::Play)),
                ("size", &size),
                ("opacity", &opacity),
                ("state", state),
            ],
        )
    }

    fn adjust(&mut self, op: Adjust) {
        let Some(ctl) = self.selected else {
            return;
        };
        match op {
            Adjust::Smaller | Adjust::Larger => {
                let k = if matches!(op, Adjust::Smaller) { 0.9 } else { 1.1 };
                if ctl == Ctl::Move {
                    self.src.edit_scale(ctl, k);
                } else {
                    let step = 8.0 * 25.4 / 160.0;
                    self.src.edit(ctl, |c| {
                        c.w = (c.w + if k < 1.0 { -step } else { step })
                            .clamp(BUTTON_MM[0], BUTTON_MM[1]);
                        c.h = c.w;
                    });
                }
            }
            Adjust::Toggle => self.src.edit(ctl, |c| c.visible = !c.visible),
            Adjust::LessOpaque | Adjust::MoreOpaque => {
                let step = if matches!(op, Adjust::LessOpaque) { -0.1 } else { 0.1 };
                self.src.edit(ctl, |c| c.opacity = (c.opacity + step).clamp(0.2, 1.0));
            }
        }
    }

    // TH15/TH10's floating top editor bar: status, help and six editing buttons. No modal window.
    fn panel(&mut self, ctx: &egui::Context, lang: Lang) -> Option<EditOut> {
        let mut out = None;
        let screen = ctx.content_rect();
        egui::Area::new(Id::unique("touch edit panel"))
            .order(Order::Foreground)
            .fixed_pos(pos2(screen.center().x, screen.top() + 8.0))
            .pivot(Align2::CENTER_TOP)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgb(27, 27, 27))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(60, 60, 60)))
                    .corner_radius(6.0)
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_max_width(340.0);
                        let text = Color32::from_rgb(140, 140, 140);
                        ui.label(RichText::new(self.status(lang)).size(13.0).color(text));
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(i18n::ui(lang, "touch_hint"))
                                .size(13.0)
                                .color(text),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().button_padding = vec2(8.0, 2.0);
                            ui.spacing_mut().interact_size.y = 20.0;
                            let mut button = |ui: &mut egui::Ui, id: &str, op: Adjust| {
                                if ui.button(i18n::ui(lang, id)).clicked() {
                                    self.adjust(op);
                                }
                            };
                            button(ui, "touch_smaller", Adjust::Smaller);
                            button(ui, "touch_larger", Adjust::Larger);
                            button(ui, "touch_toggle", Adjust::Toggle);
                            button(ui, "touch_less_opaque", Adjust::LessOpaque);
                            button(ui, "touch_more_opaque", Adjust::MoreOpaque);
                            if ui.button(i18n::ui(lang, "touch_done")).clicked() {
                                out = Some(EditOut::Save(self.src.cfg.layout.clone()));
                            }
                        });
                    });
            });
        out
    }
}
