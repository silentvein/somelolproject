use eframe::egui;
use egui::{Button, RichText};

#[derive(PartialEq)]
enum MenuItem {
    Home,
    Playlists,
    Artists,
    Settings,
}

struct MyApp {
    selected_menu: MenuItem,
    playlists: Vec<String>,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            selected_menu: MenuItem::Home,
            playlists: vec![
                "CODE80".to_string(),
                "Viper".to_string(),
                "MiamiVibes".to_string(),
            ]
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("side_panel")
            .min_width(250.0)
            .max_width(350.0)
            .show(ctx, |ui| {
                ui.heading("🎵 LolSomeMusic");
                ui.separator();
                
                // Основное меню
                if ui.add(Button::new(RichText::new("🏠 Главная")).min_size([250.0, 30.0].into())).clicked() {
                    self.selected_menu = MenuItem::Home;
                }
                if ui.add(Button::new(RichText::new("📋 Плейлисты")).min_size([250.0, 30.0].into())).clicked() {
                    self.selected_menu = MenuItem::Playlists;
                }
                if ui.add(Button::new(RichText::new("🎤 Артисты")).min_size([250.0, 30.0].into())).clicked() {
                    self.selected_menu = MenuItem::Artists;
                }
                
                ui.separator();
                
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.separator();
                    if ui.button("⚙ Настройки").clicked() {
                        self.selected_menu = MenuItem::Settings;
                    }
                });
            });
        
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.selected_menu {
                MenuItem::Home => {
                    ui.heading("Главная");
                    ui.separator();

                }
                MenuItem::Playlists => {
                    ui.heading("Плейлисты");
                    ui.separator();
                    
                    for (i, playlist) in self.playlists.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(format!("{}: {}", i + 1, playlist));
                            if ui.button("Удалить").clicked() {
                            }
                        });
                    }
                }
                MenuItem::Artists => {
                    ui.heading("Артисты");
                    ui.separator();
                }
                MenuItem::Settings => {
                    ui.heading("Настройки");
                    ui.separator();
                    
                    ui.horizontal(|ui| {
                        ui.label("Тема:");
                        if ui.button("Светлая").clicked() {
                            ctx.set_visuals(egui::Visuals::light());
                        }
                        if ui.button("Темная").clicked() {
                            ctx.set_visuals(egui::Visuals::dark());
                        }
                    });
                }
            }
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]),
        ..Default::default()
    };
    
    eframe::run_native(
        "SomeLolMusic",
        options,
        Box::new(|_cc| Ok( Box::<MyApp>::default())),
    )
}