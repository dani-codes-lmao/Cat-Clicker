use crate::game::CatGame;
use eframe::egui;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UpgradeKind {
    ClickPower,
    AutoPetter,
    CritBoost,
    GoldenTreats,
}

impl UpgradeKind {
    pub fn all() -> &'static [UpgradeKind] {
        &[
            UpgradeKind::ClickPower,
            UpgradeKind::AutoPetter,
            UpgradeKind::CritBoost,
            UpgradeKind::GoldenTreats,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            UpgradeKind::ClickPower => "Click Power",
            UpgradeKind::AutoPetter => "Auto-Petter",
            UpgradeKind::CritBoost => "Crit Mastery",
            UpgradeKind::GoldenTreats => "Golden Treats",
        }
    }

    pub fn description(&self, level: u32) -> String {
        match self {
            UpgradeKind::ClickPower => format!("+1 base click (Current: +{})", level),
            UpgradeKind::AutoPetter => format!("+1 auto-click/sec (Current: {}/s)", level),
            UpgradeKind::CritBoost => format!("+2% crit chance (Current: +{}%)", level * 2),
            UpgradeKind::GoldenTreats => format!("+5 bonus points/sec (Current: +{}/s)", level * 5),
        }
    }

    pub fn cost(&self, level: u32) -> u64 {
        let base = match self {
            UpgradeKind::ClickPower => 15,
            UpgradeKind::AutoPetter => 50,
            UpgradeKind::CritBoost => 120,
            UpgradeKind::GoldenTreats => 300,
        };
        let mult = 1.35_f64.powi(level as i32);
        ((base as f64) * mult).round() as u64
    }
}

pub fn draw_upgrades(ctx: &egui::Context, game: &mut CatGame) {
    let slide_t = ctx.animate_bool(egui::Id::new("upgrades_drawer_anim"), game.upgrades_open);
    let panel_width = 300.0;
    let panel_x = -panel_width + (slide_t * panel_width);

    let screen_height = ctx.screen_rect().height();
    let panel_height = 430.0;
    let top_y = ((screen_height - panel_height) / 2.0).max(80.0);

    if slide_t > 0.005 {
        egui::Area::new(egui::Id::new("upgrades_panel_area"))
            .fixed_pos(egui::pos2(panel_x, top_y))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(egui::Color32::from_rgba_unmultiplied(34, 34, 38, 245))
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(65, 65, 72)))
                    .rounding(egui::Rounding {
                        nw: 0.0,
                        sw: 0.0,
                        ne: 14.0,
                        se: 14.0,
                    })
                    .inner_margin(egui::Margin::same(16.0))
                    .show(ui, |ui| {
                        ui.set_width(panel_width - 32.0);
                        ui.set_min_height(panel_height - 32.0);

                        ui.heading(
                            egui::RichText::new("Upgrades")
                                .size(22.0)
                                .color(egui::Color32::WHITE),
                        );
                        ui.label(
                            egui::RichText::new(format!("Available Points: {}", game.points))
                                .size(14.0)
                                .color(egui::Color32::from_rgb(76, 194, 255)),
                        );
                        ui.add_space(12.0);

                        egui::ScrollArea::vertical()
                            .max_height(panel_height - 95.0)
                            .show(ui, |ui| {
                                for &kind in UpgradeKind::all() {
                                    let level = game.upgrade_level(kind);
                                    let cost = kind.cost(level);
                                    let can_afford = game.points >= cost;

                                    egui::Frame::none()
                                        .fill(egui::Color32::from_rgb(44, 44, 50))
                                        .rounding(egui::Rounding::same(10.0))
                                        .inner_margin(egui::Margin::same(10.0))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.vertical(|ui| {
                                                    ui.set_max_width(165.0);
                                                    ui.horizontal(|ui| {
                                                        ui.strong(
                                                            egui::RichText::new(kind.name())
                                                                .color(egui::Color32::WHITE),
                                                        );
                                                        ui.label(
                                                            egui::RichText::new(format!("Lv.{}", level))
                                                                .size(12.0)
                                                                .color(egui::Color32::from_rgb(
                                                                    170, 170, 180,
                                                                )),
                                                        );
                                                    });
                                                    ui.label(
                                                        egui::RichText::new(kind.description(level))
                                                            .size(12.0)
                                                            .color(egui::Color32::from_rgb(
                                                                195, 195, 205,
                                                            )),
                                                    );
                                                });

                                                ui.with_layout(
                                                    egui::Layout::right_to_left(egui::Align::Center),

                                                    |ui| {
                                                        let btn = egui::Button::new(format!(
                                                            "{} pts",
                                                            cost
                                                        ))
                                                        .min_size(egui::vec2(72.0, 34.0));

                                                        if ui.add_enabled(can_afford, btn).clicked()
                                                        {
                                                            game.buy_upgrade(kind);
                                                        }
                                                    },
                                                );
                                            });
                                        });

                                    ui.add_space(8.0);
                                }
                            });
                    });
            });
    }

    let tab_x = (panel_x + panel_width).max(0.0);
    let tab_y = top_y + (panel_height / 2.0) - 34.0;

    egui::Area::new(egui::Id::new("upgrades_arrow_tab"))
        .fixed_pos(egui::pos2(tab_x, tab_y))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let desired_size = egui::vec2(34.0, 68.0);
            let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click());

            let hover_t = ctx.animate_bool(response.id, response.hovered());
            let fill = egui::Color32::from_rgb(
                egui::lerp(42.0..=64.0, hover_t) as u8,
                egui::lerp(42.0..=64.0, hover_t) as u8,
                egui::lerp(48.0..=74.0, hover_t) as u8,
            );

            ui.painter().rect_filled(
                rect,
                egui::Rounding {
                    nw: 0.0,
                    sw: 0.0,
                    ne: 12.0,
                    se: 12.0,
                },
                fill,
            );

            let arrow = if game.upgrades_open { "<" } else { ">" };
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                arrow,
                egui::FontId::proportional(22.0),
                egui::Color32::WHITE,
            );

            if response.clicked() {
                game.toggle_upgrades();
            }
        });
}
