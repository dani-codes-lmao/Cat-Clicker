use crate::game::{CatGame, CatSkin};
use eframe::egui;

pub fn skin_image<'a>(skin: CatSkin) -> egui::Image<'a> {
    match skin {
        CatSkin::Default => egui::Image::new(egui::include_image!("../assets/cat.png")),
        CatSkin::BlackCat => egui::Image::new(egui::include_image!("../assets/blackcat.png")),
        CatSkin::WhiteCat => egui::Image::new(egui::include_image!("../assets/whitecat.png")),
        CatSkin::RedCat => egui::Image::new(egui::include_image!("../assets/redcat.png")),
        CatSkin::GreenCat => egui::Image::new(egui::include_image!("../assets/greencat.png")),
        CatSkin::BlueCat => egui::Image::new(egui::include_image!("../assets/bluecat.png")),
        CatSkin::PurpleCat => egui::Image::new(egui::include_image!("../assets/purplecat.png")),
    }
}

pub fn draw_shop(ctx: &egui::Context, game: &mut CatGame) {
    let open_t = ctx.animate_bool(egui::Id::new("shop_panel_anim"), game.shop_open);
    if open_t <= 0.01 {
        return;
    }

    let offset_y = (1.0 - open_t) * 20.0;

    egui::Area::new(egui::Id::new("skins_shop_panel"))
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, offset_y))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::window(ui.style())
                .rounding(egui::Rounding::same(14.0))
                .inner_margin(egui::Margin::same(18.0))
                .show(ui, |ui| {
                    ui.set_min_width(360.0);
                    ui.horizontal(|ui| {
                        ui.heading("Cat Skins");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("X").clicked() {
                                game.toggle_shop();
                            }
                        });
                    });
                    ui.label("Unlock skins by clicking the cat!");
                    ui.add_space(12.0);

                    egui::ScrollArea::vertical()
                        .max_height(420.0)
                        .show(ui, |ui| {
                            for &skin in CatSkin::all() {
                                let unlocked = game.is_unlocked(skin);
                                let equipped = game.current_skin == skin;

                                ui.horizontal(|ui| {
                                    let img = skin_image(skin).max_size(egui::vec2(56.0, 56.0));
                                    ui.add(img);

                                    ui.vertical(|ui| {
                                        ui.strong(skin.name());
                                        ui.label(
                                            egui::RichText::new(skin.ability())
                                                .size(12.0)
                                                .color(egui::Color32::from_rgb(76, 194, 255)),
                                        );
                                        if unlocked {
                                            ui.label("Unlocked!");
                                        } else {
                                            ui.label(format!(
                                                "Unlock at {} clicks ({}/{})",
                                                skin.required_clicks(),
                                                game.clicks,
                                                skin.required_clicks()
                                            ));
                                        }
                                    });

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),

                                        |ui| {
                                            if equipped {
                                                ui.add_enabled(false, egui::Button::new("Equipped"));
                                            } else if unlocked {
                                                if ui.button("Equip").clicked() {
                                                    game.equip_skin(skin);
                                                }
                                            } else {
                                                ui.add_enabled(false, egui::Button::new("Locked"));
                                            }
                                        },
                                    );
                                });

                                ui.add_space(10.0);
                            }
                        });
                });
        });
}
