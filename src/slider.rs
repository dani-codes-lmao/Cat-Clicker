use eframe::egui;

pub fn volume_slider(ui: &mut egui::Ui, value: &mut f32) -> bool {
    let desired_size = egui::vec2(210.0, 26.0);
    let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click_and_drag());

    let mut changed = false;
    let pad = 11.0;
    let track_left = rect.left() + pad;
    let track_right = rect.right() - pad;
    let track_width = (track_right - track_left).max(1.0);

    if let Some(pos) = response.interact_pointer_pos() {
        let new_val = ((pos.x - track_left) / track_width).clamp(0.0, 1.0);
        if (new_val - *value).abs() > f32::EPSILON {
            *value = new_val;
            changed = true;
        }
    }

    let center_y = rect.center().y;
    let thumb_x = track_left + (*value * track_width);
    let track_height = 4.0;

    let accent_blue = egui::Color32::from_rgb(76, 194, 255);
    let inactive_gray = egui::Color32::from_rgb(150, 150, 150);
    let ring_dark = egui::Color32::from_rgb(56, 56, 56);

    let right_rect = egui::Rect::from_min_max(
        egui::pos2(thumb_x, center_y - track_height / 2.0),
        egui::pos2(track_right, center_y + track_height / 2.0),
    );
    ui.painter()
        .rect_filled(right_rect, egui::Rounding::same(2.0), inactive_gray);

    let left_rect = egui::Rect::from_min_max(
        egui::pos2(track_left, center_y - track_height / 2.0),
        egui::pos2(thumb_x, center_y + track_height / 2.0),
    );
    ui.painter()
        .rect_filled(left_rect, egui::Rounding::same(2.0), accent_blue);

    let hover_t = ui
        .ctx()
        .animate_bool(response.id, response.hovered() || response.dragged());
    let inner_radius = 5.5 + (hover_t * 1.5);

    ui.painter()
        .circle_filled(egui::pos2(thumb_x, center_y), 10.0, ring_dark);
    ui.painter()
        .circle_filled(egui::pos2(thumb_x, center_y), inner_radius, accent_blue);

    changed
}
