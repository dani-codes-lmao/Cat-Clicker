use crate::game::CatGame;
use eframe::egui;

pub fn draw_arrow(ctx: &egui::Context, game: &CatGame) {
    let alpha_t = ctx.animate_bool(egui::Id::new("upgrades_arrow_hint"), !game.seen_upgrades);
    if alpha_t <= 0.01 {
        return;
    }

    ctx.request_repaint();

    let time = ctx.input(|i| i.time) as f32;
    let bob = (time * 5.0).sin() * 10.0;
    let alpha = (alpha_t * 255.0).round() as u8;

    let screen_height = ctx.screen_rect().height();
    let panel_height = 430.0;
    let top_y = ((screen_height - panel_height) / 2.0).max(80.0);
    let center_y = top_y + (panel_height / 2.0);

    let tip = egui::pos2(44.0 + bob, center_y);

    egui::Area::new(egui::Id::new("big_red_arrow_area"))
        .fixed_pos(egui::pos2(tip.x, tip.y - 38.0))
        .order(egui::Order::Foreground)
        .interactable(false)
        .show(ctx, |ui| {
            let painter = ui.painter();
            let fill = egui::Color32::from_rgba_unmultiplied(235, 45, 45, alpha);
            let outline = egui::Stroke::new(
                2.5_f32,
                egui::Color32::from_rgba_unmultiplied(120, 10, 10, alpha),
            );

            let points = vec![
                tip,
                egui::pos2(tip.x + 42.0, tip.y - 34.0),
                egui::pos2(tip.x + 42.0, tip.y - 16.0),
                egui::pos2(tip.x + 92.0, tip.y - 16.0),
                egui::pos2(tip.x + 92.0, tip.y + 16.0),
                egui::pos2(tip.x + 42.0, tip.y + 16.0),
                egui::pos2(tip.x + 42.0, tip.y + 34.0),
            ];

            painter.add(egui::Shape::convex_polygon(points, fill, outline));
        });
}
