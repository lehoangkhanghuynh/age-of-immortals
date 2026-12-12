use std::path::PathBuf;

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts,
    egui::{self, Color32},
};
use serde_json::Value;

use crate::{
    api::ApiChannels,
    config::DEFAULT_API_BASE_URL,
    models::{
        ApiAction, ApiCommand, ApiResponse, AuthTokenResponse, CredentialsRequest, HttpMethod,
    },
};

const GAME_SCREENS: [(GameScreen, &str, &str); 6] = [
    (GameScreen::City, "Thành trì", "/api/me"),
    (GameScreen::Map, "Bản đồ", "/api/map"),
    (GameScreen::Army, "Quân đội", "/api/armies"),
    (GameScreen::Expeditions, "Hành quân", "/api/expeditions"),
    (GameScreen::Market, "Chợ Linh Thú", "/api/market"),
    (GameScreen::Research, "Nghiên cứu", "/api/research"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum GameScreen {
    City,
    Map,
    Army,
    Expeditions,
    Market,
    Training,
    Research,
    Heroes,
    Inventory,
    SpiritBeasts,
    Hospital,
    Mailbox,
}

fn city_grid_layout(rect: egui::Rect) -> (f32, f32, egui::Pos2) {
    let tile_w = (rect.width() / 8.5).min(rect.height() / 5.3).max(30.0);
    let tile_h = tile_w * 0.48;
    let origin = egui::pos2(rect.center().x, rect.top() + rect.height() * 0.20);
    (tile_w, tile_h, origin)
}

fn city_scene_rect(rect: egui::Rect) -> egui::Rect {
    let aspect = crate::world::SCENE_MOCKUP_ASPECT_RATIO;
    let available_aspect = rect.width() / rect.height();
    let size = if available_aspect > aspect {
        egui::vec2(rect.height() * aspect, rect.height())
    } else {
        egui::vec2(rect.width(), rect.width() / aspect)
    };
    egui::Rect::from_center_size(rect.center(), size)
}

#[derive(Resource)]
pub struct DashboardState {
    pub base_url: String,
    pub username: String,
    pub password: String,
    pub token: Option<String>,
    pub status: String,
    pub response_text: String,
    pub pending_requests: usize,
    profile: Option<Value>,
    buildings: Option<Value>,
    armies: Option<Value>,
    map: Option<Value>,
    expeditions: Option<Value>,
    market: Option<Value>,
    training: Option<Value>,
    research: Option<Value>,
    heroes: Option<Value>,
    spirit_beasts: Option<Value>,
    inventory: Option<Value>,
    chat: Option<Value>,
    mailbox: Option<Value>,
    pub world: crate::world::WorldFrame,
    screen: GameScreen,
    selected_node: Option<i64>,
    dispatch_units: [i32; 3],
    selected_hero_id: Option<i64>,
    selected_spirit_beast_id: Option<i64>,
    recruit_hero_type: String,
    training_unit_type: String,
    training_building_id: Option<i64>,
    training_count: i32,
    research_type: String,
    chat_open: bool,
    chat_input: String,
    chat_poll_at: f64,
    mail_category: String,
    support_subject: String,
    support_message: String,
    market_resource_type: String,
    market_quantity: i64,
    market_price: i64,
    font_initialized: bool,
    logo_initialized: bool,
    logo: Option<egui::TextureHandle>,
}

impl Default for DashboardState {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_API_BASE_URL.into(),
            username: String::new(),
            password: String::new(),
            token: None,
            status: "Nhập tài khoản để vào game.".into(),
            response_text: String::new(),
            pending_requests: 0,
            profile: None,
            buildings: None,
            armies: None,
            map: None,
            expeditions: None,
            market: None,
            training: None,
            research: None,
            heroes: None,
            spirit_beasts: None,
            inventory: None,
            chat: None,
            mailbox: None,
            world: crate::world::WorldFrame::default(),
            screen: GameScreen::City,
            selected_node: None,
            dispatch_units: [1, 0, 0],
            selected_hero_id: None,
            selected_spirit_beast_id: None,
            recruit_hero_type: "SWORD_TU".into(),
            training_unit_type: "SWORD_TU".into(),
            training_building_id: None,
            training_count: 1,
            research_type: "GATHERING".into(),
            chat_open: false,
            chat_input: String::new(),
            chat_poll_at: 0.0,
            mail_category: "SYSTEM".into(),
            support_subject: String::new(),
            support_message: String::new(),
            market_resource_type: "QUANG_THIET".into(),
            market_quantity: 1,
            market_price: 1,
            font_initialized: false,
            logo_initialized: false,
            logo: None,
        }
    }
}

pub fn draw_dashboard(
    mut contexts: EguiContexts,
    mut state: ResMut<DashboardState>,
    api: Res<ApiChannels>,
) -> bevy::prelude::Result {
    let context = contexts.ctx_mut()?;
    if !state.font_initialized {
        state.font_initialized = true;
        if let Err(error) = load_windows_font(context) {
            state.status = error;
        }
    }
    if !state.logo_initialized {
        state.logo_initialized = true;
        match load_game_logo(context) {
            Ok(logo) => state.logo = Some(logo),
            Err(error) => state.status = error,
        }
    }

    egui::Window::new("Age of Immortals")
        .fixed_rect(context.content_rect())
        .title_bar(false)
        .resizable(false)
        .movable(false)
        .frame(
            egui::Frame::new()
                .fill(
                    if state.token.is_some() && state.screen == GameScreen::City {
                        Color32::TRANSPARENT
                    } else {
                        Color32::from_rgb(17, 24, 39)
                    },
                )
                .stroke(egui::Stroke::new(
                    1.0,
                    Color32::from_rgba_unmultiplied(222, 183, 104, 120),
                ))
                .inner_margin(egui::Margin::same(10)),
        )
        .show(context, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
            draw_header(ui, &mut state);

            if state.token.is_some() {
                draw_resource_bar(ui, &state.profile);
                ui.separator();
                draw_game_screen(ui, &mut state, &api);
                ui.add_space(6.0);
                draw_navigation(ui, &mut state, &api);
                draw_global_chat_overlay(context, &mut state, &api);
            } else {
                draw_login_screen(ui, &mut state, &api);
            }

            egui::Frame::new()
                .fill(Color32::from_rgb(21, 28, 43))
                .inner_margin(egui::Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if state.pending_requests > 0 {
                            ui.spinner();
                            ui.label(format!("{} yêu cầu đang xử lý", state.pending_requests));
                        }
                        ui.label(&state.status);
                    });
                });
        });
    Ok(())
}

fn load_windows_font(context: &egui::Context) -> Result<(), String> {
    let windows_dir = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .ok_or_else(|| "Không tìm thấy thư mục Windows để tải font tiếng Việt.".to_string())?;
    let candidates = [
        windows_dir.join("Fonts").join("segoeui.ttf"),
        windows_dir.join("Fonts").join("arial.ttf"),
    ];
    let mut last_error = None;
    for path in candidates {
        match std::fs::read(&path) {
            Ok(bytes) => {
                let mut definitions = egui::FontDefinitions::default();
                definitions.font_data.insert(
                    "windows_ui".into(),
                    egui::FontData::from_owned(bytes).into(),
                );
                if let Some(family) = definitions
                    .families
                    .get_mut(&egui::FontFamily::Proportional)
                {
                    family.insert(0, "windows_ui".into());
                }
                if let Some(family) = definitions.families.get_mut(&egui::FontFamily::Monospace) {
                    family.insert(0, "windows_ui".into());
                }
                context.set_fonts(definitions);
                return Ok(());
            }
            Err(error) => last_error = Some(format!("{}: {error}", path.display())),
        }
    }

    Err(format!(
        "Không tải được font tiếng Việt; giao diện dùng font mặc định. {}",
        last_error.unwrap_or_else(|| "Không có font hệ thống phù hợp.".into())
    ))
}

fn load_game_logo(context: &egui::Context) -> Result<egui::TextureHandle, String> {
    let bytes = include_bytes!("../../../dev-dashboard/assets/logo.png");
    let decoded = image::load_from_memory(bytes)
        .map_err(|error| format!("Không đọc được ảnh logo game: {error}"))?
        .to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    let image = egui::ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());
    Ok(context.load_texture("age-of-immortals-logo", image, egui::TextureOptions::LINEAR))
}

fn draw_header(ui: &mut egui::Ui, state: &mut DashboardState) {
    egui::Frame::new()
        .fill(Color32::from_rgb(24, 34, 52))
        .stroke(egui::Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(225, 190, 119, 105),
        ))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (badge_rect, _) =
                    ui.allocate_exact_size(egui::vec2(58.0, 58.0), egui::Sense::hover());
                let badge = ui.painter();
                if let Some(logo) = state.logo.as_ref() {
                    badge.image(
                        logo.id(),
                        badge_rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                    badge.rect_stroke(
                        badge_rect,
                        egui::CornerRadius::same(6),
                        egui::Stroke::new(1.0, Color32::from_rgb(236, 195, 115)),
                        egui::StrokeKind::Inside,
                    );
                }
                ui.vertical(|ui| {
                    ui.heading(
                        egui::RichText::new("AGE OF IMMORTALS")
                            .strong()
                            .color(Color32::from_rgb(244, 208, 126)),
                    );
                    ui.small("TIÊN MÔN · TU LUYỆN · CHINH PHỤC");
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if state.token.is_some() {
                        if ui
                            .add(egui::Button::new("Rời game").fill(Color32::from_rgb(74, 47, 55)))
                            .clicked()
                        {
                            state.token = None;
                            state.password.clear();
                            state.status = "Đã đăng xuất.".into();
                        }
                        ui.label(
                            egui::RichText::new(format!("Tu sĩ: {}", state.username))
                                .color(Color32::from_rgb(224, 219, 205)),
                        );
                    } else {
                        ui.label("Đăng nhập để trở về tiên môn");
                    }
                });
            });
        });
}

fn draw_login_screen(ui: &mut egui::Ui, state: &mut DashboardState, api: &ApiChannels) {
    ui.add_space(48.0);
    ui.vertical_centered(|ui| {
        ui.heading(
            egui::RichText::new("Khai mở tiên môn")
                .size(32.0)
                .color(Color32::from_rgb(244, 208, 126)),
        );
        ui.label("Đăng nhập để trở về thành trì của bạn");
        ui.add_space(24.0);

        egui::Frame::new()
            .fill(Color32::from_rgb(25, 39, 49))
            .corner_radius(egui::CornerRadius::same(12))
            .inner_margin(egui::Margin::same(18))
            .show(ui, |ui| {
                ui.set_max_width(380.0);
                ui.label("Địa chỉ máy chủ");
                ui.text_edit_singleline(&mut state.base_url);
                ui.add_space(8.0);
                ui.label("Tên đăng nhập");
                ui.text_edit_singleline(&mut state.username);
                ui.add_space(8.0);
                ui.label("Mật khẩu");
                ui.add(egui::TextEdit::singleline(&mut state.password).password(true));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let enabled = state.pending_requests == 0;
                    if ui
                        .add_enabled(enabled, egui::Button::new("Đăng nhập"))
                        .clicked()
                    {
                        submit_credentials(state, api, "/api/auth/login", ApiAction::Login);
                    }
                    if ui
                        .add_enabled(enabled, egui::Button::new("Tạo tài khoản"))
                        .clicked()
                    {
                        submit_credentials(state, api, "/api/auth/register", ApiAction::Register);
                    }
                });
            });
    });
}

fn submit_credentials(
    state: &mut DashboardState,
    api: &ApiChannels,
    path: &str,
    action: ApiAction,
) {
    match serde_json::to_string(&CredentialsRequest {
        username: &state.username,
        password: &state.password,
    }) {
        Ok(body) => enqueue(
            state,
            api,
            ApiCommand {
                base_url: state.base_url.clone(),
                path: path.into(),
                method: HttpMethod::Post,
                body: Some(body),
                token: None,
                action,
            },
        ),
        Err(error) => state.status = format!("Không tạo được yêu cầu xác thực: {error}"),
    }
}

fn draw_resource_bar(ui: &mut egui::Ui, profile: &Option<Value>) {
    let resources = profile
        .as_ref()
        .and_then(|value| value.get("resources"))
        .and_then(Value::as_array);

    egui::Frame::new()
        .fill(Color32::from_rgb(22, 32, 45))
        .stroke(egui::Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(215, 177, 101, 100),
        ))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let card_width = (ui.available_width() - 32.0) / 5.0;
                for (resource_type, label, color) in [
                    ("LINH_COC", "Linh cốc", Color32::from_rgb(151, 206, 117)),
                    ("LINH_MOC", "Linh mộc", Color32::from_rgb(116, 187, 131)),
                    (
                        "QUANG_THIET",
                        "Quặng thiết",
                        Color32::from_rgb(184, 190, 198),
                    ),
                    ("LINH_THACH", "Linh thạch", Color32::from_rgb(112, 204, 230)),
                    ("TINH_THE", "Tinh thể", Color32::from_rgb(202, 151, 236)),
                ] {
                    let amount = resources
                        .and_then(|items| {
                            items
                                .iter()
                                .find(|item| item["type"].as_str() == Some(resource_type))
                        })
                        .and_then(|item| item["amount"].as_f64())
                        .map(format_amount)
                        .unwrap_or_else(|| "—".into());
                    ui.allocate_ui_with_layout(
                        egui::vec2(card_width, 42.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.label(egui::RichText::new("●").size(17.0).color(color));
                            ui.vertical(|ui| {
                                ui.small(label);
                                ui.label(
                                    egui::RichText::new(amount).strong().size(15.0).color(color),
                                );
                            });
                        },
                    );
                }
            });
        });
}

fn draw_navigation(ui: &mut egui::Ui, state: &mut DashboardState, api: &ApiChannels) {
    egui::Frame::new()
        .fill(Color32::from_rgb(23, 31, 47))
        .stroke(egui::Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(214, 174, 96, 130),
        ))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for (screen, label, _) in GAME_SCREENS {
                    let selected = state.screen == screen;
                    let button = egui::Button::new(egui::RichText::new(label).color(if selected {
                        Color32::from_rgb(43, 35, 38)
                    } else {
                        Color32::from_rgb(220, 217, 207)
                    }))
                    .fill(if selected {
                        Color32::from_rgb(226, 190, 116)
                    } else {
                        Color32::from_rgb(43, 55, 73)
                    });
                    if ui.add(button).clicked() {
                        state.screen = screen;
                    }
                }
                if ui
                    .add(egui::Button::new("Làm mới").fill(Color32::from_rgb(57, 85, 88)))
                    .clicked()
                {
                    request_game_data(state, api);
                }
            });
        });
}

fn draw_game_screen(ui: &mut egui::Ui, state: &mut DashboardState, api: &ApiChannels) {
    if state.screen != GameScreen::City {
        state.world.visible = false;
    }
    match state.screen {
        GameScreen::City => draw_city_screen(ui, state, api),
        GameScreen::Map => draw_map_screen(ui, state, api),
        GameScreen::Army => draw_army_screen(ui, state),
        GameScreen::Expeditions => draw_expeditions_screen(ui, state, api),
        GameScreen::Market => draw_market_screen(ui, state, api),
        GameScreen::Training => draw_training_screen(ui, state, api),
        GameScreen::Research => draw_research_screen(ui, state, api),
        GameScreen::Heroes => draw_heroes_screen(ui, state, api),
        GameScreen::Inventory => draw_inventory_screen(ui, state),
        GameScreen::SpiritBeasts => draw_spirit_beasts_screen(ui, state),
        GameScreen::Hospital => draw_hospital_screen(ui, state, api),
        GameScreen::Mailbox => draw_mailbox_screen(ui, state, api),
    }
}

fn activate_game_screen(state: &mut DashboardState, api: &ApiChannels, screen: GameScreen) {
    state.screen = screen;
    let path = match screen {
        GameScreen::Heroes => Some("/api/heroes"),
        GameScreen::Inventory => Some("/api/inventory"),
        GameScreen::SpiritBeasts => Some("/api/spirit-beasts"),
        GameScreen::Hospital => Some("/api/armies"),
        GameScreen::Mailbox => Some("/api/mail"),
        _ => None,
    };
    if let Some(path) = path {
        enqueue_get(state, api, path);
    }
}

fn draw_bottom_game_controls(ui: &mut egui::Ui, rect: egui::Rect) -> (Option<GameScreen>, bool) {
    let mut open_screen = None;
    let mut toggle_chat = false;
    for (index, (icon, label, screen)) in [
        ("🌟", "Tướng", GameScreen::Heroes),
        ("🎒", "Túi trữ vật", GameScreen::Inventory),
        ("🐉", "Linh thú", GameScreen::SpiritBeasts),
        ("💬", "Chat toàn server", GameScreen::City),
    ]
    .into_iter()
    .enumerate()
    {
        let button_rect = egui::Rect::from_min_size(
            egui::pos2(
                rect.left() + 14.0 + index as f32 * 56.0,
                rect.bottom() - 68.0,
            ),
            egui::vec2(48.0, 48.0),
        );
        if ui
            .put(
                button_rect,
                egui::Button::new(egui::RichText::new(icon).size(23.0))
                    .fill(Color32::from_rgb(35, 44, 60))
                    .stroke(egui::Stroke::new(1.5, Color32::from_rgb(226, 190, 116)))
                    .corner_radius(egui::CornerRadius::same(24)),
            )
            .on_hover_text(label)
            .clicked()
        {
            if label == "Chat toàn server" {
                toggle_chat = true;
            } else {
                open_screen = Some(screen);
            }
        }
    }
    (open_screen, toggle_chat)
}

fn draw_mailbox_button(ui: &mut egui::Ui, rect: egui::Rect) -> bool {
    let button_rect = egui::Rect::from_min_size(
        egui::pos2(rect.right() - 70.0, rect.bottom() - 132.0),
        egui::vec2(48.0, 48.0),
    );
    ui.put(
        button_rect,
        egui::Button::new(egui::RichText::new("✉").size(23.0))
            .fill(Color32::from_rgb(35, 44, 60))
            .stroke(egui::Stroke::new(1.5, Color32::from_rgb(226, 190, 116)))
            .corner_radius(egui::CornerRadius::same(24)),
    )
    .on_hover_text("Mở hộp thư")
    .clicked()
}

fn draw_companion_selectors(
    ui: &mut egui::Ui,
    selected_hero_id: &mut Option<i64>,
    selected_spirit_beast_id: &mut Option<i64>,
    heroes: Option<&Value>,
    spirit_beasts: Option<&Value>,
) {
    let available_heroes = heroes
        .and_then(|value| value["heroes"].as_array())
        .map(|items| {
            items
                .iter()
                .filter(|hero| hero["is_available"].as_bool() == Some(true))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    egui::ComboBox::from_id_salt("expedition-hero")
        .selected_text(
            available_heroes
                .iter()
                .find(|hero| hero["id"].as_i64() == *selected_hero_id)
                .and_then(|hero| hero["display_name"].as_str())
                .unwrap_or("Không mang tướng"),
        )
        .show_ui(ui, |ui| {
            ui.selectable_value(selected_hero_id, None, "Không mang tướng");
            for hero in available_heroes {
                if let (Some(id), Some(name)) = (hero["id"].as_i64(), hero["display_name"].as_str())
                {
                    ui.selectable_value(selected_hero_id, Some(id), name);
                }
            }
        });

    let available_beasts = spirit_beasts
        .and_then(|value| value["spirit_beasts"].as_array())
        .map(|items| {
            items
                .iter()
                .filter(|beast| beast["is_available"].as_bool() == Some(true))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    egui::ComboBox::from_id_salt("expedition-spirit-beast")
        .selected_text(
            available_beasts
                .iter()
                .find(|beast| beast["id"].as_i64() == *selected_spirit_beast_id)
                .and_then(|beast| beast["display_name"].as_str())
                .unwrap_or("Không mang linh thú"),
        )
        .show_ui(ui, |ui| {
            ui.selectable_value(selected_spirit_beast_id, None, "Không mang linh thú");
            for beast in available_beasts {
                if let (Some(id), Some(name)) =
                    (beast["id"].as_i64(), beast["display_name"].as_str())
                {
                    ui.selectable_value(selected_spirit_beast_id, Some(id), name);
                }
            }
        });
}

fn draw_heroes_screen(ui: &mut egui::Ui, state: &mut DashboardState, api: &ApiChannels) {
    ui.heading("Tướng");
    ui.label("Chiêu mộ tướng tại Tòa Chiêu Mộ. Mỗi tướng tăng 10% sức mạnh hành quân.");
    ui.add_space(8.0);
    egui::Frame::new()
        .fill(Color32::from_rgb(25, 39, 49))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Linh hệ:");
                egui::ComboBox::from_id_salt("recruit-hero-type")
                    .selected_text(match state.recruit_hero_type.as_str() {
                        "SPELL_TU" => "Pháp Tướng",
                        "BODY_TU" => "Thể Tướng",
                        _ => "Kiếm Tướng",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut state.recruit_hero_type,
                            "SWORD_TU".into(),
                            "Kiếm Tướng",
                        );
                        ui.selectable_value(
                            &mut state.recruit_hero_type,
                            "SPELL_TU".into(),
                            "Pháp Tướng",
                        );
                        ui.selectable_value(
                            &mut state.recruit_hero_type,
                            "BODY_TU".into(),
                            "Thể Tướng",
                        );
                    });
                if ui.button("Chiêu mộ · 100 Linh thạch").clicked() {
                    let body = serde_json::json!({ "hero_type": state.recruit_hero_type });
                    post_json(
                        state,
                        api,
                        "/api/heroes/recruit",
                        body,
                        "Đã chiêu mộ tướng.",
                        &["/api/heroes", "/api/inventory", "/api/me"],
                    );
                }
            });
        });

    ui.add_space(8.0);
    ui.heading("Tướng trong thành");
    if let Some(heroes) = state
        .heroes
        .as_ref()
        .and_then(|value| value["heroes"].as_array())
    {
        egui::ScrollArea::vertical().show(ui, |ui| {
            for hero in heroes {
                let name = hero["display_name"].as_str().unwrap_or("Tướng");
                let level = hero["level"].as_i64().unwrap_or_default();
                let status = if hero["is_available"].as_bool() == Some(true) {
                    "Sẵn sàng"
                } else {
                    "Đang theo hành quân"
                };
                egui::Frame::new()
                    .fill(Color32::from_rgb(25, 39, 49))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("✦").color(Color32::from_rgb(240, 198, 112)),
                            );
                            ui.strong(name);
                            ui.label(format!("Cấp {level}"));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(status);
                                },
                            );
                        });
                    });
            }
        });
    } else {
        ui.label("Đang tải danh sách tướng...");
    }
}

fn draw_spirit_beasts_screen(ui: &mut egui::Ui, state: &DashboardState) {
    ui.heading("Linh thú");
    ui.label(
        "Linh thú được thu phục khi săn yêu thú thành công; mỗi cấp tăng 2% sức chứa hành quân.",
    );
    ui.add_space(8.0);
    if let Some(beasts) = state
        .spirit_beasts
        .as_ref()
        .and_then(|value| value["spirit_beasts"].as_array())
    {
        egui::ScrollArea::vertical().show(ui, |ui| {
            for beast in beasts {
                let name = beast["display_name"].as_str().unwrap_or("Linh thú");
                let level = beast["level"].as_i64().unwrap_or_default();
                let status = if beast["is_available"].as_bool() == Some(true) {
                    "Sẵn sàng"
                } else {
                    "Đang theo hành quân"
                };
                egui::Frame::new()
                    .fill(Color32::from_rgb(25, 39, 49))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("🐉").size(22.0));
                            ui.strong(name);
                            ui.label(format!("Cấp {level}"));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(status);
                                },
                            );
                        });
                    });
            }
        });
    } else {
        ui.label("Chưa có linh thú. Hãy săn yêu thú ngoài bản đồ.");
    }
}

fn draw_inventory_screen(ui: &mut egui::Ui, state: &DashboardState) {
    ui.heading("Túi trữ vật");
    ui.label("Tài nguyên, vật phẩm và các nhân vật thuộc thành.");
    ui.add_space(8.0);
    let Some(inventory) = state.inventory.as_ref() else {
        ui.label("Đang tải túi trữ vật...");
        return;
    };

    ui.heading("Tài nguyên");
    if let Some(resources) = inventory["resources"].as_array() {
        for resource in resources {
            ui.label(format!(
                "{} · {}",
                resource_label(resource["type"].as_str().unwrap_or("")),
                format_amount(resource["amount"].as_f64().unwrap_or_default())
            ));
        }
    }
    ui.add_space(8.0);
    ui.heading("Vật phẩm");
    if let Some(items) = inventory["items"].as_array() {
        if items.is_empty() {
            ui.label("Chưa có vật phẩm.");
        }
        for item in items {
            ui.label(format!(
                "{} · {}",
                item["display_name"].as_str().unwrap_or("Vật phẩm"),
                item["quantity"].as_i64().unwrap_or_default()
            ));
        }
    }
    ui.add_space(8.0);
    ui.heading("Tướng và linh thú");
    ui.label(format!(
        "Tướng: {} · Linh thú: {}",
        inventory["heroes"].as_array().map_or(0, Vec::len),
        inventory["spirit_beasts"].as_array().map_or(0, Vec::len)
    ));
}

fn toggle_global_chat(state: &mut DashboardState) {
    state.chat_open = !state.chat_open;
    if state.chat_open {
        state.chat_poll_at = 0.0;
    }
}

fn draw_global_chat_overlay(
    context: &egui::Context,
    state: &mut DashboardState,
    api: &ApiChannels,
) {
    if !state.chat_open {
        return;
    }

    let now = context.input(|input| input.time);
    if now >= state.chat_poll_at {
        enqueue_get(state, api, "/api/chat");
        state.chat_poll_at = now + 5.0;
    }

    let content_rect = context.content_rect();
    let mut close_chat = false;
    let mut send_message = false;
    egui::Area::new(egui::Id::new("global-chat-overlay"))
        .fixed_pos(egui::pos2(
            content_rect.left() + 16.0,
            (content_rect.bottom() - 300.0).max(content_rect.top() + 16.0),
        ))
        .order(egui::Order::Foreground)
        .show(context, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(19, 28, 43))
                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(226, 190, 116)))
                .corner_radius(egui::CornerRadius::same(10))
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(320.0);
                    ui.horizontal(|ui| {
                        ui.heading("Chat toàn server");
                        if ui.small_button("×").clicked() {
                            close_chat = true;
                        }
                    });
                    egui::ScrollArea::vertical()
                        .max_height(190.0)
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if let Some(messages) = state
                                .chat
                                .as_ref()
                                .and_then(|value| value["messages"].as_array())
                            {
                                for message in messages {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.strong(message["username"].as_str().unwrap_or("Tu sĩ"));
                                        ui.label(message["message"].as_str().unwrap_or(""));
                                    });
                                }
                            } else {
                                ui.label("Đang tải tin nhắn...");
                            }
                        });
                    ui.horizontal(|ui| {
                        let input = ui.add(
                            egui::TextEdit::singleline(&mut state.chat_input)
                                .hint_text("Nhập tin nhắn...")
                                .desired_width(230.0),
                        );
                        send_message = ui.button("Gửi").clicked()
                            || (input.lost_focus()
                                && ui.input(|input| input.key_pressed(egui::Key::Enter)));
                    });
                });
        });
    if close_chat {
        state.chat_open = false;
    } else if send_message {
        let message = state.chat_input.trim().to_string();
        if !message.is_empty() {
            state.chat_input.clear();
            post_json(
                state,
                api,
                "/api/chat",
                serde_json::json!({ "message": message }),
                "Đã gửi tin nhắn.",
                &["/api/chat"],
            );
        }
    }
}

fn draw_hospital_screen(ui: &mut egui::Ui, state: &mut DashboardState, api: &ApiChannels) {
    let hospital_level = state
        .armies
        .as_ref()
        .and_then(|value| value["hospital"]["level"].as_i64())
        .unwrap_or(1);
    ui.heading(format!("Bệnh Viện · Cấp {hospital_level}"));
    ui.label("Quân bị thương tự hồi phục; nâng cấp Bệnh Viện giúp rút ngắn thời gian.");
    ui.horizontal(|ui| {
        if ui.button("Làm mới tình trạng").clicked() {
            enqueue_get(state, api, "/api/armies");
        }
        ui.label("Cấp 1: 10 phút · mỗi cấp giảm 5% thời gian hồi.");
    });
    ui.separator();

    if let Some(wounded) = state
        .armies
        .as_ref()
        .and_then(|value| value["wounded_units"].as_array())
    {
        if wounded.is_empty() {
            ui.label("Không có quân bị thương.");
        } else {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for unit in wounded {
                    ui.horizontal(|ui| {
                        ui.strong(unit["display_name"].as_str().unwrap_or("Tu sĩ"));
                        ui.label(format!(
                            "{} đang hồi phục",
                            unit["wounded_count"].as_i64().unwrap_or_default()
                        ));
                        ui.label(format!(
                            "Dự kiến khỏe lại: {}",
                            unit["recover_at"].as_str().unwrap_or("—")
                        ));
                    });
                }
            });
        }
    } else {
        ui.label("Đang tải tình trạng quân...");
    }
}

fn draw_mailbox_screen(ui: &mut egui::Ui, state: &mut DashboardState, api: &ApiChannels) {
    ui.heading("Hộp Thư");
    ui.label("Thư hệ thống, chiến tích, thông báo và yêu cầu hỗ trợ CSKH.");
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        for (category, label) in [
            ("SYSTEM", "Hệ Thống"),
            ("BATTLE", "Chiến Tích"),
            ("NOTIFICATION", "Thông Báo"),
            ("SUPPORT", "Hỗ trợ CSKH"),
        ] {
            ui.selectable_value(&mut state.mail_category, category.into(), label);
        }
    });
    ui.separator();

    if state.mail_category == "SUPPORT" {
        ui.heading("Gửi yêu cầu hỗ trợ");
        ui.label("Yêu cầu được lưu thành ticket; bộ phận CSKH có thể phản hồi sau.");
        ui.add(
            egui::TextEdit::singleline(&mut state.support_subject)
                .hint_text("Tiêu đề")
                .desired_width(420.0),
        );
        ui.add(
            egui::TextEdit::multiline(&mut state.support_message)
                .hint_text("Mô tả vấn đề (tối đa 2.000 ký tự)")
                .desired_rows(3)
                .desired_width(520.0),
        );
        let mut submit_ticket = false;
        if ui.button("Gửi yêu cầu").clicked() {
            submit_ticket = true;
        }
        ui.separator();
        ui.heading("Yêu cầu đã gửi");
        if let Some(tickets) = state
            .mailbox
            .as_ref()
            .and_then(|value| value["support_tickets"].as_array())
        {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if tickets.is_empty() {
                    ui.label("Chưa có yêu cầu nào.");
                }
                for ticket in tickets {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(25, 39, 49))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.strong(ticket["subject"].as_str().unwrap_or("Yêu cầu"));
                                ui.label(match ticket["status"].as_str().unwrap_or("OPEN") {
                                    "ANSWERED" => "Đã phản hồi",
                                    "CLOSED" => "Đã đóng",
                                    _ => "Đang chờ CSKH",
                                });
                            });
                            ui.label(ticket["message"].as_str().unwrap_or(""));
                            if let Some(reply) = ticket["staff_reply"].as_str() {
                                ui.label(format!("Phản hồi CSKH: {reply}"));
                            }
                        });
                }
            });
        } else {
            ui.label("Đang tải yêu cầu hỗ trợ...");
        }
        if submit_ticket {
            let body = serde_json::json!({
                "subject": &state.support_subject,
                "message": &state.support_message
            });
            post_json(
                state,
                api,
                "/api/mail/support",
                body,
                "Đã gửi yêu cầu hỗ trợ.",
                &["/api/mail"],
            );
            state.support_subject.clear();
            state.support_message.clear();
        }
        return;
    }

    let mailbox = state.mailbox.clone();
    let mut mark_read = None;
    if let Some(messages) = mailbox
        .as_ref()
        .and_then(|value| value["messages"].as_array())
    {
        egui::ScrollArea::vertical().show(ui, |ui| {
            let messages: Vec<_> = messages
                .iter()
                .filter(|message| {
                    message["category"].as_str() == Some(state.mail_category.as_str())
                })
                .collect();
            if messages.is_empty() {
                ui.label("Danh mục này chưa có thư.");
            }
            for message in messages {
                let id = message["id"].as_i64();
                let is_read = message["read_at"].as_str().is_some();
                egui::Frame::new()
                    .fill(Color32::from_rgb(25, 39, 49))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if !is_read {
                                ui.label(
                                    egui::RichText::new("●")
                                        .color(Color32::from_rgb(243, 197, 108)),
                                );
                            }
                            ui.strong(message["subject"].as_str().unwrap_or("Thư"));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if !is_read && ui.button("Đánh dấu đã đọc").clicked() {
                                        mark_read = id;
                                    }
                                },
                            );
                        });
                        ui.label(message["body"].as_str().unwrap_or(""));
                        ui.small(message["created_at"].as_str().unwrap_or(""));
                    });
                ui.add_space(5.0);
            }
        });
    } else {
        ui.label("Đang tải thư...");
    }

    if let Some(mail_id) = mark_read {
        post_empty(
            state,
            api,
            &format!("/api/mail/{mail_id}/read"),
            "Đã đánh dấu thư đã đọc.",
            &["/api/mail"],
        );
    }
}

fn draw_city_screen(ui: &mut egui::Ui, state: &mut DashboardState, api: &ApiChannels) {
    ui.horizontal(|ui| {
        ui.heading("Thành trì");
        if let Some(city) = state
            .profile
            .as_ref()
            .and_then(|profile| profile.get("city"))
        {
            ui.label(format!(
                "Tọa độ ({}, {})",
                city["x"].as_i64().unwrap_or_default(),
                city["y"].as_i64().unwrap_or_default()
            ));
        }
    });

    let buildings = state.buildings.clone();
    let mut open_training = None;
    let mut open_world_map = false;
    let mut open_research = false;
    let mut open_screen = None;
    let mut open_mailbox = false;
    let mut toggle_chat = false;
    let mut scene_frame = None;
    let show_vector_fallback = !state.world.visible;
    draw_scene_with_sidebar(
        ui,
        |scene_ui, rect| {
            let scene_rect = city_scene_rect(rect);
            scene_frame = Some(crate::world::WorldFrame {
                visible: true,
                rect_min: Vec2::new(scene_rect.left(), scene_rect.top()),
                rect_size: Vec2::new(scene_rect.width(), scene_rect.height()),
            });
            if show_vector_fallback {
                paint_city(scene_ui.painter_at(rect), rect);
            }
            let hotspot_size = egui::vec2(scene_rect.width() * 0.14, scene_rect.height() * 0.14);
            let scene_point = |x: f32, y: f32| {
                egui::pos2(
                    scene_rect.left() + scene_rect.width() * x,
                    scene_rect.top() + scene_rect.height() * y,
                )
            };
            for (x, y, name, building_type, unit_type) in [
                (0.52, 0.67, "Kiếm Các", "SWORD_HALL", "SWORD_TU"),
                (0.36, 0.57, "Pháp Các", "SPELL_HALL", "SPELL_TU"),
                (0.75, 0.61, "Thể Tu Đường", "BODY_HALL", "BODY_TU"),
            ] {
                let hotspot = egui::Rect::from_center_size(scene_point(x, y), hotspot_size);
                let response = scene_ui.interact(
                    hotspot,
                    egui::Id::new(("training-hall", unit_type)),
                    egui::Sense::click(),
                );
                let clicked = response.clicked();
                if response.hovered() {
                    let painter = scene_ui.painter();
                    painter.rect_filled(
                        hotspot,
                        egui::CornerRadius::same(8),
                        Color32::from_rgba_unmultiplied(255, 219, 154, 28),
                    );
                    painter.rect_stroke(
                        hotspot,
                        egui::CornerRadius::same(8),
                        egui::Stroke::new(2.0, Color32::from_rgb(255, 221, 160)),
                        egui::StrokeKind::Inside,
                    );
                }
                response.on_hover_text(format!("Mở {name} để huấn luyện"));
                if clicked {
                    let building_id = buildings
                        .as_ref()
                        .and_then(|value| value["buildings"].as_array())
                        .and_then(|items| {
                            items
                                .iter()
                                .find(|building| building["type"].as_str() == Some(building_type))
                        })
                        .and_then(|building| building["id"].as_i64());
                    open_training = Some((unit_type.to_string(), building_id));
                }
            }

            let globe_rect = egui::Rect::from_min_size(
                egui::pos2(rect.right() - 76.0, rect.bottom() - 76.0),
                egui::vec2(60.0, 60.0),
            );
            if scene_ui
                .put(
                    globe_rect,
                    egui::Button::new(egui::RichText::new("🌐").size(28.0))
                        .fill(Color32::from_rgb(236, 194, 119))
                        .stroke(egui::Stroke::new(2.0, Color32::from_rgb(92, 63, 42)))
                        .corner_radius(egui::CornerRadius::same(30)),
                )
                .on_hover_text("Mở bản đồ thế giới")
                .clicked()
            {
                open_world_map = true;
            }
            if draw_mailbox_button(scene_ui, rect) {
                open_mailbox = true;
            }
            (open_screen, toggle_chat) = draw_bottom_game_controls(scene_ui, rect);

            let research_hotspot =
                egui::Rect::from_center_size(scene_point(0.25, 0.27), hotspot_size);
            let research_response = scene_ui.interact(
                research_hotspot,
                egui::Id::new("research-hall"),
                egui::Sense::click(),
            );
            let clicked = research_response.clicked();
            if research_response.hovered() {
                let painter = scene_ui.painter();
                painter.rect_filled(
                    research_hotspot,
                    egui::CornerRadius::same(8),
                    Color32::from_rgba_unmultiplied(174, 151, 240, 32),
                );
                painter.rect_stroke(
                    research_hotspot,
                    egui::CornerRadius::same(8),
                    egui::Stroke::new(2.0, Color32::from_rgb(213, 190, 255)),
                    egui::StrokeKind::Inside,
                );
            }
            research_response.on_hover_text("Mở Tàng Kinh Các để nghiên cứu");
            if clicked {
                open_research = true;
            }

            let recruitment_hotspot =
                egui::Rect::from_center_size(scene_point(0.90, 0.39), hotspot_size);
            let recruitment_response = scene_ui.interact(
                recruitment_hotspot,
                egui::Id::new("recruitment-tower"),
                egui::Sense::click(),
            );
            let clicked = recruitment_response.clicked();
            if recruitment_response.hovered() {
                let painter = scene_ui.painter();
                painter.rect_filled(
                    recruitment_hotspot,
                    egui::CornerRadius::same(8),
                    Color32::from_rgba_unmultiplied(255, 213, 135, 32),
                );
                painter.rect_stroke(
                    recruitment_hotspot,
                    egui::CornerRadius::same(8),
                    egui::Stroke::new(2.0, Color32::from_rgb(255, 213, 135)),
                    egui::StrokeKind::Inside,
                );
            }
            recruitment_response.on_hover_text("Mở Tòa Chiêu Mộ để chiêu mộ tướng");
            if clicked {
                open_screen = Some(GameScreen::Heroes);
            }

            let hospital_hotspot =
                egui::Rect::from_center_size(scene_point(0.83, 0.77), hotspot_size);
            let hospital_response = scene_ui.interact(
                hospital_hotspot,
                egui::Id::new("hospital"),
                egui::Sense::click(),
            );
            let clicked = hospital_response.clicked();
            if hospital_response.hovered() {
                let painter = scene_ui.painter();
                painter.rect_filled(
                    hospital_hotspot,
                    egui::CornerRadius::same(8),
                    Color32::from_rgba_unmultiplied(205, 235, 220, 32),
                );
                painter.rect_stroke(
                    hospital_hotspot,
                    egui::CornerRadius::same(8),
                    egui::Stroke::new(2.0, Color32::from_rgb(205, 235, 220)),
                    egui::StrokeKind::Inside,
                );
            }
            hospital_response.on_hover_text("Mở Bệnh Viện xem quân thương tích");
            if clicked {
                open_screen = Some(GameScreen::Hospital);
            }
        },
        |panel_ui| {
            panel_ui.heading("Tông môn");
            panel_ui.separator();
            let mut building_to_upgrade = None;
            if let Some(buildings) = buildings
                .as_ref()
                .and_then(|value| value["buildings"].as_array())
            {
                egui::ScrollArea::vertical().show(panel_ui, |ui| {
                    for building in buildings {
                        let label = building_label(building["type"].as_str().unwrap_or(""));
                        let level = building["level"].as_i64().unwrap_or_default();
                        let building_id = building["id"].as_i64();
                        let is_upgrading = building["is_upgrading"].as_bool() == Some(true);
                        egui::Frame::new()
                            .fill(Color32::from_rgb(25, 39, 49))
                            .corner_radius(egui::CornerRadius::same(8))
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("◆")
                                            .color(Color32::from_rgb(237, 197, 118)),
                                    );
                                    ui.label(label);
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(format!("Cấp {level}"));
                                        },
                                    );
                                });
                                if is_upgrading {
                                    ui.label("Đang nâng cấp");
                                } else if let Some(building_id) = building_id
                                    && ui.button("Nâng cấp").clicked()
                                {
                                    building_to_upgrade = Some(building_id);
                                }
                            });
                    }
                });
            } else {
                panel_ui.label("Đang tải công trình...");
            }
            if let Some(building_id) = building_to_upgrade {
                post_empty(
                    state,
                    api,
                    &format!("/api/buildings/{building_id}/upgrade"),
                    "Đã bắt đầu nâng cấp công trình.",
                    &["/api/buildings", "/api/me"],
                );
            }
            panel_ui.add_space(12.0);
            panel_ui.label("Nhấn Kiếm Các, Pháp Các hoặc Thể Tu Đường trên cảnh thành để mở đúng loại huấn luyện.");
            panel_ui.label("Nhấn Tàng Kinh Các để mở bảng nghiên cứu.");
            panel_ui.label("Nhấn Tòa Chiêu Mộ để chiêu mộ tướng.");
            panel_ui.label("Nhấn Bệnh Viện để xem quân bị thương.");
            panel_ui.label("Nút quả địa cầu mở bản đồ thế giới.");
        },
    );
    state.world = scene_frame.unwrap_or_default();
    match open_training {
        Some((unit_type, Some(building_id))) => {
            state.training_unit_type = unit_type;
            state.training_building_id = Some(building_id);
            state.screen = GameScreen::Training;
        }
        Some((_, None)) => {
            state.status = "Không tìm thấy nhà huấn luyện của thành. Hãy làm mới dữ liệu.".into();
        }
        None => {}
    }
    if open_world_map {
        state.screen = GameScreen::Map;
    }
    if open_research {
        state.screen = GameScreen::Research;
    }
    if let Some(screen) = open_screen {
        activate_game_screen(state, api, screen);
    }
    if open_mailbox {
        activate_game_screen(state, api, GameScreen::Mailbox);
    }
    if toggle_chat {
        toggle_global_chat(state);
    }
}

fn draw_map_screen(ui: &mut egui::Ui, state: &mut DashboardState, api: &ApiChannels) {
    ui.horizontal(|ui| {
        ui.heading("Thế giới bên ngoài");
        if let Some(city) = state.map.as_ref().and_then(|map| map.get("city")) {
            ui.label(format!(
                "Thành của bạn: ({}, {})",
                city["x"].as_i64().unwrap_or_default(),
                city["y"].as_i64().unwrap_or_default()
            ));
        }
    });
    ui.label("Mỏ tài nguyên và yêu thú trong vùng xung quanh thành.");

    let map = state.map.clone();
    let selected_node = &mut state.selected_node;
    let dispatch_units = &mut state.dispatch_units;
    let selected_hero_id = &mut state.selected_hero_id;
    let selected_spirit_beast_id = &mut state.selected_spirit_beast_id;
    let selected_for_scene = *selected_node;
    let mut dispatch_request = None;
    let mut return_to_city = false;
    let mut open_screen = None;
    let mut open_mailbox = false;
    let mut toggle_chat = false;
    draw_scene_with_sidebar(
        ui,
        |scene_ui, rect| {
            paint_map(
                scene_ui.painter_at(rect),
                rect,
                map.as_ref(),
                selected_for_scene,
            );
            let city_button_rect = egui::Rect::from_min_size(
                egui::pos2(rect.right() - 76.0, rect.bottom() - 76.0),
                egui::vec2(60.0, 60.0),
            );
            if scene_ui
                .put(
                    city_button_rect,
                    egui::Button::new(egui::RichText::new("🏯").size(28.0))
                        .fill(Color32::from_rgb(236, 194, 119))
                        .stroke(egui::Stroke::new(2.0, Color32::from_rgb(92, 63, 42)))
                        .corner_radius(egui::CornerRadius::same(30)),
                )
                .on_hover_text("Trở về thành")
                .clicked()
            {
                return_to_city = true;
            }
            if draw_mailbox_button(scene_ui, rect) {
                open_mailbox = true;
            }
            (open_screen, toggle_chat) = draw_bottom_game_controls(scene_ui, rect);
        },
        |panel_ui| {
            panel_ui.heading("Khám phá");
            panel_ui.label("Mỏ tài nguyên và yêu thú trong vùng");
            panel_ui.separator();
            if let Some(nodes) = map.as_ref().and_then(|value| value["nodes"].as_array()) {
                for node in nodes.iter().take(12) {
                    let id = node["id"].as_i64().unwrap_or_default();
                    let is_beast = node["node_type"].as_str() == Some("BEAST");
                    let level = node["level"].as_i64().unwrap_or_default();
                    let name = if is_beast {
                        format!("Yêu thú cấp {level}")
                    } else {
                        let resource_name = match node["resource_type"].as_str().unwrap_or("") {
                            "QUANG_THIET" => "Mỏ quặng thiết",
                            "LINH_THACH" => "Mỏ linh thạch",
                            _ => "Mỏ tài nguyên",
                        };
                        format!("{resource_name} · cấp {level}")
                    };
                    let available = node["is_available"].as_bool() == Some(true);
                    let color = if is_beast {
                        Color32::from_rgb(229, 117, 96)
                    } else {
                        Color32::from_rgb(113, 194, 142)
                    };
                    let response = panel_ui.selectable_label(
                        *selected_node == Some(id),
                        egui::RichText::new(format!(
                            "{} · {}",
                            if available { "●" } else { "○" },
                            name
                        ))
                        .color(color),
                    );
                    if response.clicked() {
                        *selected_node = Some(id);
                    }
                    panel_ui.small(format!(
                        "Tọa độ ({}, {}) · Trữ lượng {:.0}",
                        node["x"].as_i64().unwrap_or_default(),
                        node["y"].as_i64().unwrap_or_default(),
                        node["available_amount"].as_f64().unwrap_or_default()
                    ));
                }
            } else {
                panel_ui.label("Đang tải dữ liệu bản đồ...");
            }
            panel_ui.separator();
            panel_ui.heading("Gửi quân");
            let heroes = state.heroes.clone();
            let spirit_beasts = state.spirit_beasts.clone();
            draw_companion_selectors(
                panel_ui,
                selected_hero_id,
                selected_spirit_beast_id,
                heroes.as_ref(),
                spirit_beasts.as_ref(),
            );
            let selected_available_node = map
                .as_ref()
                .and_then(|value| value["nodes"].as_array())
                .and_then(|nodes| {
                    nodes.iter().find(|node| {
                        node["id"].as_i64() == *selected_node
                            && node["is_available"].as_bool() == Some(true)
                    })
                });
            if let Some(node) = selected_available_node {
                panel_ui.label(format!(
                    "Mục tiêu: ({}, {})",
                    node["x"].as_i64().unwrap_or_default(),
                    node["y"].as_i64().unwrap_or_default()
                ));
                if node["node_type"].as_str() == Some("MINE") {
                    panel_ui.label(format!(
                        "Mỏ cấp {} · trữ lượng còn {:.0} · tự thu tối đa theo sức chứa đội quân",
                        node["level"].as_i64().unwrap_or_default(),
                        node["available_amount"].as_f64().unwrap_or_default()
                    ));
                }
                for (index, label) in ["Kiếm tu", "Pháp tu", "Thể tu"].into_iter().enumerate()
                {
                    panel_ui.add(
                        egui::DragValue::new(&mut dispatch_units[index])
                            .range(0..=1000)
                            .prefix(format!("{label}: ")),
                    );
                }
                if panel_ui.button("Xuất phát").clicked() {
                    if dispatch_units.iter().all(|count| *count == 0) {
                        state.status = "Chọn ít nhất một đơn vị quân.".into();
                    } else if let Some(node_id) = selected_node {
                        dispatch_request = Some(serde_json::json!({
                            "node_id": node_id,
                            "hero_id": selected_hero_id,
                            "spirit_beast_id": selected_spirit_beast_id,
                            "units": {
                                "SWORD_TU": dispatch_units[0],
                                "SPELL_TU": dispatch_units[1],
                                "BODY_TU": dispatch_units[2]
                            }
                        }));
                    }
                }
            } else {
                panel_ui.label("Chọn một mục tiêu sẵn sàng ở danh sách phía trên.");
            }
        },
    );
    if return_to_city {
        state.screen = GameScreen::City;
    }
    if let Some(screen) = open_screen {
        activate_game_screen(state, api, screen);
    }
    if open_mailbox {
        activate_game_screen(state, api, GameScreen::Mailbox);
    }
    if toggle_chat {
        toggle_global_chat(state);
    }
    if let Some(body) = dispatch_request {
        post_json(
            state,
            api,
            "/api/expeditions",
            body,
            "Đã gửi quân đi hành quân.",
            &[
                "/api/expeditions",
                "/api/armies",
                "/api/map",
                "/api/heroes",
                "/api/spirit-beasts",
            ],
        );
    }
}

fn draw_army_screen(ui: &mut egui::Ui, state: &DashboardState) {
    ui.heading("Quân đội");
    ui.label("Quân sẵn sàng tại thành");
    ui.add_space(12.0);
    if let Some(units) = state
        .armies
        .as_ref()
        .and_then(|value| value["units"].as_array())
    {
        ui.horizontal(|ui| {
            for unit in units {
                let label = unit["display_name"].as_str().unwrap_or("Tu sĩ");
                let count = unit["available_count"].as_i64().unwrap_or_default();
                egui::Frame::new()
                    .fill(Color32::from_rgb(25, 39, 49))
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::same(18))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new("⚔")
                                    .size(34.0)
                                    .color(Color32::from_rgb(233, 190, 111)),
                            );
                            ui.heading(label);
                            ui.label(format!("{count} sẵn sàng"));
                        });
                    });
            }
        });
    } else {
        ui.label("Đang tải quân đội...");
    }
    if let Some(wounded) = state
        .armies
        .as_ref()
        .and_then(|value| value["wounded_units"].as_array())
    {
        let wounded_count: i64 = wounded
            .iter()
            .filter_map(|unit| unit["wounded_count"].as_i64())
            .sum();
        ui.label(format!("Quân đang bị thương: {wounded_count}"));
    }
}

fn draw_expeditions_screen(ui: &mut egui::Ui, state: &mut DashboardState, api: &ApiChannels) {
    ui.heading("Hành quân");
    ui.label("Đội quân đang làm nhiệm vụ và kết quả có thể nhận");
    ui.add_space(8.0);

    let expeditions = state.expeditions.clone();
    let mut claim_id = None;
    if let Some(items) = expeditions
        .as_ref()
        .and_then(|value| value["expeditions"].as_array())
    {
        egui::ScrollArea::vertical().show(ui, |ui| {
            for expedition in items {
                let id = expedition["id"].as_i64();
                let mission = if expedition["mission_type"].as_str() == Some("HUNT") {
                    "Săn yêu thú"
                } else {
                    "Thu thập tài nguyên"
                };
                let status = expedition["status"].as_str().unwrap_or("UNKNOWN");
                let can_claim = expedition["can_claim"].as_bool() == Some(true);
                egui::Frame::new()
                    .fill(Color32::from_rgb(25, 39, 49))
                    .corner_radius(egui::CornerRadius::same(10))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.heading(mission);
                                ui.label(format!(
                                    "Mục tiêu: ({}, {})",
                                    expedition["target"]["x"].as_i64().unwrap_or_default(),
                                    expedition["target"]["y"].as_i64().unwrap_or_default()
                                ));
                                ui.label(format!("Trạng thái: {status}"));
                                if mission == "Thu thập tài nguyên" {
                                    ui.label(format!(
                                        "Thời gian đào: {} giây",
                                        expedition["activity_duration_seconds"]
                                            .as_i64()
                                            .unwrap_or_default()
                                    ));
                                }
                                if let Some(resource_type) = expedition["resource_type"].as_str() {
                                    ui.label(format!(
                                        "Phần thưởng: {} {}",
                                        expedition["resource_amount"].as_f64().unwrap_or_default(),
                                        resource_label(resource_type)
                                    ));
                                }
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if can_claim && ui.button("Nhận kết quả").clicked() {
                                        claim_id = id;
                                    } else if can_claim {
                                        ui.label("Đã trở về");
                                    } else {
                                        ui.label(format!(
                                            "Dự kiến về: {}",
                                            expedition["return_at"].as_str().unwrap_or("—")
                                        ));
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(6.0);
            }
        });
    } else {
        ui.label("Đang tải hành quân...");
    }

    if let Some(expedition_id) = claim_id {
        post_empty(
            state,
            api,
            &format!("/api/expeditions/{expedition_id}/claim"),
            "Đã nhận kết quả hành quân.",
            &[
                "/api/expeditions",
                "/api/armies",
                "/api/me",
                "/api/heroes",
                "/api/spirit-beasts",
                "/api/inventory",
                "/api/mail",
            ],
        );
    }
}

fn draw_market_screen(ui: &mut egui::Ui, state: &mut DashboardState, api: &ApiChannels) {
    ui.heading("Chợ Linh Thú");
    ui.label("Giao dịch thật trên máy chủ — chỉ QUANG_THIET và TINH_THE");
    ui.add_space(8.0);

    let mut create_listing = false;
    egui::Frame::new()
        .fill(Color32::from_rgb(25, 39, 49))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut state.market_resource_type,
                    "QUANG_THIET".into(),
                    "Quặng thiết",
                );
                ui.selectable_value(
                    &mut state.market_resource_type,
                    "TINH_THE".into(),
                    "Tinh thể",
                );
                ui.add(
                    egui::DragValue::new(&mut state.market_quantity)
                        .range(1..=1_000_000)
                        .prefix("Số lượng: "),
                );
                ui.add(
                    egui::DragValue::new(&mut state.market_price)
                        .range(1..=1_000_000)
                        .prefix("Linh thạch/đơn vị: "),
                );
                if ui.button("Đăng bán").clicked() {
                    create_listing = true;
                }
            });
        });

    let listings = state
        .market
        .as_ref()
        .and_then(|value| value["listings"].as_array())
        .cloned();
    let mut listing_action = None;
    if let Some(listings) = listings {
        egui::ScrollArea::vertical().show(ui, |ui| {
            for listing in listings {
                let Some(id) = listing["id"].as_i64() else {
                    continue;
                };
                let resource_type = listing["resource_type"].as_str().unwrap_or("");
                let is_mine = listing["is_mine"].as_bool() == Some(true);
                egui::Frame::new()
                    .fill(Color32::from_rgb(25, 39, 49))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(resource_label(resource_type)).strong(),
                                );
                                ui.label(format!(
                                    "{} món · {} Linh thạch/món · tổng {}",
                                    listing["quantity"].as_i64().unwrap_or_default(),
                                    listing["price_per_unit"].as_i64().unwrap_or_default(),
                                    listing["total_price"].as_i64().unwrap_or_default()
                                ));
                                ui.small(format!(
                                    "Người bán: {}",
                                    listing["seller_username"].as_str().unwrap_or("Ẩn danh")
                                ));
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let label = if is_mine { "Hủy tin" } else { "Mua" };
                                    if ui.button(label).clicked() {
                                        listing_action = Some((id, is_mine));
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(5.0);
            }
        });
    } else {
        ui.label("Đang tải tin đăng...");
    }

    if create_listing {
        post_json(
            state,
            api,
            "/api/market/listings",
            serde_json::json!({
                "resource_type": state.market_resource_type,
                "quantity": state.market_quantity,
                "price_per_unit": state.market_price
            }),
            "Đã đăng tin bán.",
            &["/api/market", "/api/me"],
        );
    } else if let Some((listing_id, is_mine)) = listing_action {
        let action = if is_mine { "cancel" } else { "buy" };
        let message = if is_mine {
            "Đã hủy tin và hoàn hàng."
        } else {
            "Đã mua tin đăng."
        };
        post_empty(
            state,
            api,
            &format!("/api/market/listings/{listing_id}/{action}"),
            message,
            &["/api/market", "/api/me"],
        );
    }
}

fn draw_training_screen(ui: &mut egui::Ui, state: &mut DashboardState, api: &ApiChannels) {
    let (hall_name, unit_name, symbol) = match state.training_unit_type.as_str() {
        "SPELL_TU" => ("Pháp Các", "Pháp tu", "✦"),
        "BODY_TU" => ("Thể Tu Đường", "Thể tu", "◈"),
        _ => ("Kiếm Các", "Kiếm tu", "⚔"),
    };
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.heading(
                egui::RichText::new(format!("{hall_name} · Thao trường"))
                    .color(Color32::from_rgb(244, 208, 126)),
            );
            ui.label(format!("Khu vực này chỉ huấn luyện {unit_name}."));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("← Trở về thành").clicked() {
                state.training_building_id = None;
                state.screen = GameScreen::City;
            }
        });
    });
    ui.add_space(8.0);

    let mut start_training = false;
    egui::Frame::new()
        .fill(Color32::from_rgb(23, 34, 48))
        .stroke(egui::Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(224, 181, 101, 135),
        ))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("KHU VỰC HUẤN LUYỆN")
                            .strong()
                            .size(14.0),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(symbol)
                                .size(32.0)
                                .color(Color32::from_rgb(245, 201, 121)),
                        );
                        ui.vertical(|ui| {
                            ui.label(hall_name);
                            ui.heading(unit_name);
                        });
                    });
                });
                ui.separator();
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("SỐ LƯỢNG").strong().size(14.0));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button("−").clicked() {
                            state.training_count = (state.training_count - 1).max(1);
                        }
                        ui.add(
                            egui::DragValue::new(&mut state.training_count)
                                .range(1..=100)
                                .speed(1.0),
                        );
                        if ui.button("+").clicked() {
                            state.training_count = (state.training_count + 1).min(100);
                        }
                    });
                    ui.small("Mỗi đợt: 1–100 quân");
                    ui.add_space(4.0);
                    if ui
                        .add_enabled(
                            state.pending_requests == 0,
                            egui::Button::new("Bắt đầu huấn luyện")
                                .fill(Color32::from_rgb(228, 185, 108)),
                        )
                        .clicked()
                    {
                        start_training = true;
                    }
                });
            });
        });

    let training_jobs = state
        .training
        .as_ref()
        .and_then(|value| value["training"].as_array())
        .cloned();
    let mut claim_id = None;
    egui::Frame::new()
        .fill(Color32::from_rgb(20, 30, 43))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Hàng đợi thao trường");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.small("Kết quả và trạng thái lấy từ máy chủ");
                });
            });
            ui.separator();
            if let Some(jobs) = training_jobs {
                if jobs.is_empty() {
                    ui.label("Chưa có đợt huấn luyện nào.");
                } else {
                    egui::ScrollArea::vertical()
                        .max_height(ui.available_height().max(120.0))
                        .show(ui, |ui| {
                            for job in jobs {
                                let Some(id) = job["id"].as_i64() else {
                                    continue;
                                };
                                let can_claim = job["can_claim"].as_bool() == Some(true);
                                egui::Frame::new()
                                    .fill(Color32::from_rgb(31, 44, 58))
                                    .corner_radius(egui::CornerRadius::same(8))
                                    .inner_margin(egui::Margin::same(10))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                egui::RichText::new("⚔")
                                                    .size(22.0)
                                                    .color(Color32::from_rgb(236, 194, 119)),
                                            );
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{} × {}",
                                                        job["display_name"]
                                                            .as_str()
                                                            .unwrap_or("Tu sĩ"),
                                                        job["unit_count"]
                                                            .as_i64()
                                                            .unwrap_or_default()
                                                    ))
                                                    .strong(),
                                                );
                                                ui.small(format!(
                                                    "Hoàn tất: {}",
                                                    job["finish_at"].as_str().unwrap_or("—")
                                                ));
                                            });
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if can_claim {
                                                        if ui.button("Nhận quân").clicked() {
                                                            claim_id = Some(id);
                                                        }
                                                    } else {
                                                        ui.label(
                                                            job["status"]
                                                                .as_str()
                                                                .unwrap_or("Đang huấn luyện"),
                                                        );
                                                    }
                                                },
                                            );
                                        });
                                    });
                            }
                        });
                }
            } else {
                ui.label("Đang tải hàng đợi huấn luyện...");
            }
        });

    if start_training {
        if let Some(building_id) = state.training_building_id {
            post_json(
                state,
                api,
                "/api/training",
                serde_json::json!({
                    "building_id": building_id,
                    "unit_type": state.training_unit_type,
                    "unit_count": state.training_count
                }),
                "Đã bắt đầu huấn luyện.",
                &["/api/training", "/api/me"],
            );
        } else {
            state.status = "Chưa chọn nhà huấn luyện. Hãy mở lại từ thành trì.".into();
        }
    } else if let Some(training_id) = claim_id {
        post_empty(
            state,
            api,
            &format!("/api/training/{training_id}/claim"),
            "Đã nhận quân huấn luyện.",
            &["/api/training", "/api/armies"],
        );
    }
}

fn draw_research_screen(ui: &mut egui::Ui, state: &mut DashboardState, api: &ApiChannels) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.heading(
                egui::RichText::new("Tàng Kinh Các").color(Color32::from_rgb(224, 197, 255)),
            );
            ui.label("Nghiên cứu Khai Thác và Cường Binh; hiệu ứng do máy chủ áp dụng.");
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("← Trở về thành").clicked() {
                state.screen = GameScreen::City;
            }
        });
    });
    ui.add_space(8.0);

    let researches = state
        .research
        .as_ref()
        .and_then(|value| value["research"].as_array())
        .cloned();
    let queue = state
        .research
        .as_ref()
        .and_then(|value| value["queue"].as_array())
        .cloned();
    let has_active_research = queue
        .as_ref()
        .map(|items| {
            items
                .iter()
                .any(|item| item["status"].as_str() == Some("IN_PROGRESS"))
        })
        .unwrap_or(true);
    let selected_research = researches.as_ref().and_then(|items| {
        items
            .iter()
            .find(|item| item["research_type"].as_str() == Some(&state.research_type))
            .cloned()
    });
    let mut start_research = false;
    let mut claim_id = None;

    ui.horizontal(|ui| {
        egui::Frame::new()
            .fill(Color32::from_rgb(22, 32, 46))
            .stroke(egui::Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(204, 174, 241, 130),
            ))
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width() * 0.58);
                ui.heading("Chọn lĩnh vực");
                ui.add_space(8.0);
                if let Some(researches) = researches.as_ref() {
                    ui.horizontal_wrapped(|ui| {
                        for item in researches {
                            let Some(code) = item["research_type"].as_str() else {
                                continue;
                            };
                            let name = item["display_name"].as_str().unwrap_or("Nghiên cứu");
                            let selected = state.research_type == code;
                            let button = egui::Button::new(
                                egui::RichText::new(format!(
                                    "{name}\nCấp {} · +{}%",
                                    item["level"].as_i64().unwrap_or_default(),
                                    item["bonus_percent"].as_i64().unwrap_or_default()
                                ))
                                .strong()
                                .color(if selected {
                                    Color32::from_rgb(255, 227, 181)
                                } else {
                                    Color32::from_rgb(224, 222, 232)
                                }),
                            )
                            .fill(if selected {
                                Color32::from_rgb(91, 67, 109)
                            } else {
                                Color32::from_rgb(35, 48, 65)
                            });
                            if ui.add_sized(egui::vec2(176.0, 68.0), button).clicked() {
                                state.research_type = code.to_string();
                            }
                        }
                    });
                } else {
                    ui.label("Đang tải dữ liệu nghiên cứu...");
                }

                ui.separator();
                if let Some(item) = selected_research.as_ref() {
                    let code = item["research_type"].as_str().unwrap_or("");
                    let effect = match code {
                        "GATHERING" => "Tăng sức chứa thu thập tài nguyên",
                        "MILITARY" => "Tăng sức mạnh của cả ba loại quân",
                        _ => "Hiệu ứng nghiên cứu",
                    };
                    ui.label(egui::RichText::new(effect).strong());
                    let level = item["level"].as_i64().unwrap_or_default();
                    let max_level = item["max_level"].as_i64().unwrap_or_default();
                    ui.label(format!(
                        "Cấp hiện tại: {level}/{max_level} · Hiệu quả hiện tại: +{}%",
                        item["bonus_percent"].as_i64().unwrap_or_default()
                    ));

                    if let Some(next_level) = item["next_level"].as_i64() {
                        ui.add_space(4.0);
                        ui.label(format!("Nâng lên cấp {next_level} cần:"));
                        if let Some(costs) = item["next_cost"].as_array() {
                            ui.horizontal_wrapped(|ui| {
                                for cost in costs {
                                    if let Some(resource_type) = cost["type"].as_str() {
                                        ui.label(format!(
                                            "{} {}",
                                            format_amount(
                                                cost["amount"].as_f64().unwrap_or_default()
                                            ),
                                            resource_label(resource_type)
                                        ));
                                    }
                                }
                            });
                        }
                        ui.label(format!(
                            "Thời gian: {} giây",
                            item["next_duration_seconds"].as_i64().unwrap_or_default()
                        ));
                        if ui
                            .add_enabled(
                                !has_active_research && state.pending_requests == 0,
                                egui::Button::new("Bắt đầu nghiên cứu")
                                    .fill(Color32::from_rgb(187, 145, 210)),
                            )
                            .clicked()
                        {
                            start_research = true;
                        }
                    } else {
                        ui.label("Đã đạt cấp nghiên cứu tối đa.");
                    }
                }
            });

        egui::Frame::new()
            .fill(Color32::from_rgb(20, 30, 43))
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.heading("Hàng đợi nghiên cứu");
                ui.add_space(8.0);
                if let Some(queue) = queue.as_ref() {
                    if queue.is_empty() {
                        ui.label("Chưa có nghiên cứu nào.");
                    } else {
                        for job in queue {
                            let Some(id) = job["id"].as_i64() else {
                                continue;
                            };
                            egui::Frame::new()
                                .fill(Color32::from_rgb(32, 44, 58))
                                .corner_radius(egui::CornerRadius::same(8))
                                .inner_margin(egui::Margin::same(10))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} · Cấp {}",
                                            job["display_name"].as_str().unwrap_or("Nghiên cứu"),
                                            job["target_level"].as_i64().unwrap_or_default()
                                        ))
                                        .strong(),
                                    );
                                    ui.small(format!(
                                        "Hoàn tất: {}",
                                        job["finish_at"].as_str().unwrap_or("—")
                                    ));
                                    if job["can_claim"].as_bool() == Some(true) {
                                        if ui.button("Nhận nghiên cứu").clicked() {
                                            claim_id = Some(id);
                                        }
                                    } else {
                                        ui.label(
                                            job["status"].as_str().unwrap_or("Đang nghiên cứu"),
                                        );
                                    }
                                });
                        }
                    }
                } else {
                    ui.label("Đang tải hàng đợi...");
                }
            });
    });

    if start_research {
        post_json(
            state,
            api,
            "/api/research",
            serde_json::json!({ "research_type": state.research_type }),
            "Đã bắt đầu nghiên cứu.",
            &["/api/research", "/api/me"],
        );
    } else if let Some(research_id) = claim_id {
        post_empty(
            state,
            api,
            &format!("/api/research/{research_id}/claim"),
            "Đã hoàn tất nghiên cứu.",
            &["/api/research"],
        );
    }
}

fn draw_scene_with_sidebar(
    ui: &mut egui::Ui,
    draw_scene: impl FnOnce(&mut egui::Ui, egui::Rect),
    draw_sidebar: impl FnOnce(&mut egui::Ui),
) {
    let available = ui.available_size();
    let sidebar_width = 285.0_f32.min((available.x * 0.42).max(220.0));
    let height = available.y.max(360.0);

    if available.x < 720.0 {
        let scene_height = available.y.clamp(240.0, 360.0);
        let sidebar_height = (available.y - scene_height - 8.0).max(160.0);
        ui.vertical(|ui| {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(available.x.max(1.0), scene_height),
                egui::Sense::hover(),
            );
            draw_scene(ui, rect);
            ui.add_space(8.0);
            egui::ScrollArea::vertical()
                .max_height(sidebar_height)
                .show(ui, |ui| {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(20, 33, 42))
                        .corner_radius(egui::CornerRadius::same(10))
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |panel_ui| {
                            panel_ui.with_layout(
                                egui::Layout::top_down(egui::Align::Min),
                                draw_sidebar,
                            );
                        });
                });
        });
    } else {
        let scene_width = (available.x - sidebar_width - 10.0).max(320.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(scene_width, height),
                egui::Layout::top_down(egui::Align::Min),
                |scene_ui| {
                    let (rect, _) = scene_ui
                        .allocate_exact_size(egui::vec2(scene_width, height), egui::Sense::hover());
                    draw_scene(scene_ui, rect);
                },
            );
            egui::Frame::new()
                .fill(Color32::from_rgb(20, 33, 42))
                .corner_radius(egui::CornerRadius::same(10))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |panel_ui| {
                    panel_ui.set_min_height(height);
                    panel_ui.with_layout(egui::Layout::top_down(egui::Align::Min), draw_sidebar);
                });
        });
    }
}

fn paint_city(painter: egui::Painter, rect: egui::Rect) {
    let w = rect.width();
    let h = rect.height();
    for band in 0..16 {
        let t = band as f32 / 15.0;
        let color = mix_color(
            Color32::from_rgb(43, 48, 77),
            Color32::from_rgb(238, 157, 121),
            t,
        );
        let band_rect = egui::Rect::from_min_max(
            egui::pos2(rect.left(), rect.top() + h * t),
            egui::pos2(rect.right(), rect.top() + h * (t + 1.0 / 15.0)),
        );
        painter.rect_filled(band_rect, egui::CornerRadius::ZERO, color);
    }

    let sun = egui::pos2(rect.left() + w * 0.79, rect.top() + h * 0.18);
    painter.circle_filled(
        sun,
        h * 0.12,
        Color32::from_rgba_unmultiplied(255, 215, 151, 34),
    );
    painter.circle_filled(sun, h * 0.075, Color32::from_rgb(255, 215, 157));
    paint_cloud(
        &painter,
        egui::pos2(rect.left() + w * 0.23, rect.top() + h * 0.19),
        h * 0.034,
    );
    paint_cloud(
        &painter,
        egui::pos2(rect.left() + w * 0.59, rect.top() + h * 0.30),
        h * 0.025,
    );

    paint_polygon(
        &painter,
        vec![
            egui::pos2(rect.left(), rect.top() + h * 0.47),
            egui::pos2(rect.left() + w * 0.11, rect.top() + h * 0.21),
            egui::pos2(rect.left() + w * 0.23, rect.top() + h * 0.38),
            egui::pos2(rect.left() + w * 0.38, rect.top() + h * 0.14),
            egui::pos2(rect.left() + w * 0.56, rect.top() + h * 0.45),
            egui::pos2(rect.right(), rect.top() + h * 0.27),
            egui::pos2(rect.right(), rect.top() + h * 0.57),
            egui::pos2(rect.left(), rect.top() + h * 0.57),
        ],
        Color32::from_rgb(120, 106, 126),
    );
    paint_polygon(
        &painter,
        vec![
            egui::pos2(rect.left(), rect.top() + h * 0.49),
            egui::pos2(rect.left() + w * 0.20, rect.top() + h * 0.34),
            egui::pos2(rect.left() + w * 0.36, rect.top() + h * 0.49),
            egui::pos2(rect.left() + w * 0.57, rect.top() + h * 0.29),
            egui::pos2(rect.left() + w * 0.72, rect.top() + h * 0.48),
            egui::pos2(rect.right(), rect.top() + h * 0.34),
            egui::pos2(rect.right(), rect.top() + h * 0.62),
            egui::pos2(rect.left(), rect.top() + h * 0.62),
        ],
        Color32::from_rgb(83, 91, 103),
    );
    paint_polygon(
        &painter,
        vec![
            egui::pos2(rect.left(), rect.top() + h * 0.56),
            egui::pos2(rect.left() + w * 0.16, rect.top() + h * 0.43),
            egui::pos2(rect.left() + w * 0.33, rect.top() + h * 0.59),
            egui::pos2(rect.left() + w * 0.52, rect.top() + h * 0.43),
            egui::pos2(rect.left() + w * 0.69, rect.top() + h * 0.58),
            egui::pos2(rect.right(), rect.top() + h * 0.45),
            egui::pos2(rect.right(), rect.bottom()),
            egui::pos2(rect.left(), rect.bottom()),
        ],
        Color32::from_rgb(46, 75, 79),
    );

    let horizon = egui::Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() + h * 0.52),
        rect.right_bottom(),
    );
    painter.rect_filled(
        horizon,
        egui::CornerRadius::ZERO,
        Color32::from_rgb(50, 93, 78),
    );
    paint_waterfall(
        &painter,
        egui::pos2(rect.left() + w * 0.23, rect.top() + h * 0.38),
        h * 0.30,
    );
    paint_waterfall(
        &painter,
        egui::pos2(rect.left() + w * 0.70, rect.top() + h * 0.39),
        h * 0.24,
    );

    let (tile_w, tile_h, origin) = city_grid_layout(rect);
    for y in 0..9 {
        for x in 0..9 {
            let center = iso_center(origin, tile_w, tile_h, x, y);
            let path = x == 4 || y == 4;
            let farm = (6..=8).contains(&x) && (0..=2).contains(&y);
            let base_color = if path {
                Color32::from_rgb(157, 137, 111)
            } else if farm {
                Color32::from_rgb(105, 145, 81)
            } else if (x + y) % 3 == 0 {
                Color32::from_rgb(87, 139, 83)
            } else {
                Color32::from_rgb(77, 128, 77)
            };
            paint_iso_tile(&painter, center, tile_w, tile_h, base_color);
            if farm {
                paint_farm_rows(&painter, center, tile_w, tile_h);
            }
        }
    }

    paint_pond(
        &painter,
        iso_center(origin, tile_w, tile_h, 1, 1),
        tile_w * 0.44,
        tile_h * 0.42,
    );
    for (x, y, scale) in [
        (0, 3, 0.72),
        (1, 7, 0.78),
        (8, 4, 0.85),
        (8, 8, 0.68),
        (1, 2, 0.66),
        (7, 7, 0.72),
        (2, 8, 0.65),
    ] {
        paint_tree(
            &painter,
            iso_center(origin, tile_w, tile_h, x, y),
            tile_w * scale,
        );
    }

    for (x, y, label, scale, roof) in [
        (2, 2, "Linh Điền", 0.78, Color32::from_rgb(157, 84, 66)),
        (6, 2, "Kiếm Các", 0.82, Color32::from_rgb(66, 104, 119)),
        (1, 4, "Mộc Viên", 0.70, Color32::from_rgb(77, 112, 88)),
        (4, 4, "Tông Môn", 1.40, Color32::from_rgb(92, 82, 139)),
        (2, 6, "Pháp Các", 0.80, Color32::from_rgb(103, 82, 141)),
        (3, 1, "Chiêu Mộ", 0.76, Color32::from_rgb(171, 119, 62)),
        (7, 1, "Tàng Kinh Các", 0.77, Color32::from_rgb(123, 94, 151)),
        (7, 4, "Tàng Bảo", 0.75, Color32::from_rgb(155, 110, 67)),
        (6, 6, "Thể Tu Đường", 0.84, Color32::from_rgb(151, 74, 65)),
        (5, 7, "Bệnh Viện", 0.78, Color32::from_rgb(104, 139, 121)),
    ] {
        paint_pagoda(
            &painter,
            iso_center(origin, tile_w, tile_h, x, y),
            tile_w * scale,
            label,
            roof,
            x == 4 && y == 4,
        );
    }

    paint_crystal(
        &painter,
        egui::pos2(rect.left() + w * 0.13, rect.top() + h * 0.60),
        h * 0.045,
    );
    painter.rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(rect.left() + 14.0, rect.top() + 14.0),
            egui::vec2(220.0, 30.0),
        ),
        egui::CornerRadius::same(8),
        Color32::from_rgba_unmultiplied(20, 27, 44, 190),
    );
    painter.text(
        egui::pos2(rect.left() + 26.0, rect.top() + 29.0),
        egui::Align2::LEFT_CENTER,
        "TIÊN MÔN · LINH KHÍ DỒI DÀO",
        egui::FontId::proportional(13.0),
        Color32::from_rgb(250, 226, 179),
    );
}

fn paint_iso_tile(
    painter: &egui::Painter,
    center: egui::Pos2,
    width: f32,
    height: f32,
    color: Color32,
) {
    let points = vec![
        egui::pos2(center.x, center.y - height * 0.5),
        egui::pos2(center.x + width * 0.5, center.y),
        egui::pos2(center.x, center.y + height * 0.5),
        egui::pos2(center.x - width * 0.5, center.y),
    ];
    painter.add(egui::Shape::convex_polygon(
        points,
        color,
        egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(220, 207, 151, 75)),
    ));
}

fn iso_center(origin: egui::Pos2, tile_w: f32, tile_h: f32, x: i32, y: i32) -> egui::Pos2 {
    egui::pos2(
        origin.x + (x - y) as f32 * tile_w * 0.5,
        origin.y + (x + y) as f32 * tile_h * 0.5,
    )
}

fn paint_farm_rows(painter: &egui::Painter, center: egui::Pos2, tile_w: f32, tile_h: f32) {
    for row in -2..=2 {
        let y = center.y + row as f32 * tile_h * 0.10;
        painter.line_segment(
            [
                egui::pos2(center.x - tile_w * 0.19, y + tile_h * 0.12),
                egui::pos2(center.x, y - tile_h * 0.12),
            ],
            egui::Stroke::new(2.0, Color32::from_rgb(205, 190, 111)),
        );
        painter.circle_filled(
            egui::pos2(center.x + tile_w * 0.06, y - tile_h * 0.01),
            2.0,
            Color32::from_rgb(180, 218, 112),
        );
    }
}

fn paint_pond(painter: &egui::Painter, center: egui::Pos2, width: f32, height: f32) {
    paint_polygon(
        painter,
        vec![
            egui::pos2(center.x, center.y - height),
            egui::pos2(center.x + width, center.y),
            egui::pos2(center.x, center.y + height),
            egui::pos2(center.x - width, center.y),
        ],
        Color32::from_rgb(58, 145, 166),
    );
    painter.line_segment(
        [
            egui::pos2(center.x - width * 0.45, center.y),
            egui::pos2(center.x + width * 0.35, center.y - height * 0.1),
        ],
        egui::Stroke::new(2.0, Color32::from_rgb(174, 231, 215)),
    );
}

fn paint_pagoda(
    painter: &egui::Painter,
    base: egui::Pos2,
    scale: f32,
    label: &str,
    roof_color: Color32,
    grand: bool,
) {
    painter.circle_filled(
        egui::pos2(base.x + scale * 0.12, base.y + scale * 0.15),
        scale * 0.56,
        Color32::from_rgba_unmultiplied(18, 30, 34, 105),
    );
    paint_polygon(
        painter,
        vec![
            egui::pos2(base.x, base.y + scale * 0.12),
            egui::pos2(base.x + scale * 0.62, base.y + scale * 0.42),
            egui::pos2(base.x, base.y + scale * 0.68),
            egui::pos2(base.x - scale * 0.62, base.y + scale * 0.42),
        ],
        Color32::from_rgb(194, 166, 119),
    );

    let body_top = base.y - scale * 0.48;
    let body_width = scale * 0.58;
    let body_height = scale * 0.54;
    painter.rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(base.x - body_width * 0.5, body_top),
            egui::vec2(body_width, body_height),
        ),
        egui::CornerRadius::same(2),
        if grand {
            Color32::from_rgb(220, 197, 149)
        } else {
            Color32::from_rgb(204, 181, 145)
        },
    );
    paint_polygon(
        painter,
        vec![
            egui::pos2(base.x + body_width * 0.5, body_top),
            egui::pos2(base.x + body_width * 0.76, body_top + scale * 0.15),
            egui::pos2(base.x + body_width * 0.76, base.y + scale * 0.06),
            egui::pos2(base.x + body_width * 0.5, base.y + scale * 0.06),
        ],
        Color32::from_rgb(126, 116, 113),
    );

    painter.rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(base.x - scale * 0.075, base.y - scale * 0.21),
            egui::vec2(scale * 0.15, scale * 0.27),
        ),
        egui::CornerRadius::same(2),
        Color32::from_rgb(80, 57, 57),
    );
    for offset in [-0.19, 0.19] {
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(base.x + scale * offset - 2.0, body_top + scale * 0.13),
                egui::vec2(4.0, scale * 0.23),
            ),
            egui::CornerRadius::same(1),
            Color32::from_rgb(123, 61, 58),
        );
    }

    paint_roof(
        painter,
        egui::pos2(base.x, body_top + scale * 0.08),
        scale * if grand { 0.94 } else { 0.82 },
        scale * 0.33,
        roof_color,
    );
    if grand {
        paint_roof(
            painter,
            egui::pos2(base.x, body_top - scale * 0.38),
            scale * 0.67,
            scale * 0.27,
            mix_color(roof_color, Color32::WHITE, 0.12),
        );
    }
    painter.line_segment(
        [
            egui::pos2(base.x, body_top - scale * if grand { 0.65 } else { 0.34 }),
            egui::pos2(base.x, body_top - scale * if grand { 0.84 } else { 0.46 }),
        ],
        egui::Stroke::new(2.0, Color32::from_rgb(245, 209, 137)),
    );
    painter.text(
        egui::pos2(base.x, base.y + scale * 0.61),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(if grand { 13.0 } else { 10.0 }),
        Color32::from_rgb(255, 245, 223),
    );
}

fn paint_roof(
    painter: &egui::Painter,
    center: egui::Pos2,
    width: f32,
    height: f32,
    color: Color32,
) {
    paint_polygon(
        painter,
        vec![
            egui::pos2(center.x - width * 0.5, center.y),
            egui::pos2(center.x, center.y - height),
            egui::pos2(center.x + width * 0.5, center.y),
            egui::pos2(center.x, center.y + height * 0.22),
        ],
        color,
    );
    painter.line_segment(
        [
            egui::pos2(center.x - width * 0.57, center.y + height * 0.02),
            egui::pos2(center.x, center.y + height * 0.29),
        ],
        egui::Stroke::new(2.0, Color32::from_rgb(245, 207, 133)),
    );
    painter.line_segment(
        [
            egui::pos2(center.x, center.y + height * 0.29),
            egui::pos2(center.x + width * 0.57, center.y + height * 0.02),
        ],
        egui::Stroke::new(2.0, Color32::from_rgb(245, 207, 133)),
    );
}

fn paint_tree(painter: &egui::Painter, center: egui::Pos2, scale: f32) {
    painter.circle_filled(
        egui::pos2(center.x + scale * 0.05, center.y + scale * 0.24),
        scale * 0.13,
        Color32::from_rgb(93, 63, 48),
    );
    painter.circle_filled(
        egui::pos2(center.x, center.y - scale * 0.08),
        scale * 0.30,
        Color32::from_rgb(31, 83, 71),
    );
    painter.circle_filled(
        egui::pos2(center.x - scale * 0.17, center.y - scale * 0.02),
        scale * 0.19,
        Color32::from_rgb(50, 119, 83),
    );
    painter.circle_filled(
        egui::pos2(center.x + scale * 0.16, center.y - scale * 0.15),
        scale * 0.18,
        Color32::from_rgb(81, 148, 97),
    );
    painter.circle_filled(
        egui::pos2(center.x + scale * 0.07, center.y - scale * 0.22),
        scale * 0.075,
        Color32::from_rgb(157, 191, 111),
    );
}

fn paint_cloud(painter: &egui::Painter, center: egui::Pos2, radius: f32) {
    let cloud = Color32::from_rgba_unmultiplied(255, 226, 205, 58);
    painter.circle_filled(center, radius, cloud);
    painter.circle_filled(
        egui::pos2(center.x - radius * 0.8, center.y + radius * 0.15),
        radius * 0.72,
        cloud,
    );
    painter.circle_filled(
        egui::pos2(center.x + radius * 0.85, center.y + radius * 0.18),
        radius * 0.78,
        cloud,
    );
}

fn paint_waterfall(painter: &egui::Painter, origin: egui::Pos2, height: f32) {
    painter.line_segment(
        [origin, egui::pos2(origin.x + 5.0, origin.y + height)],
        egui::Stroke::new(7.0, Color32::from_rgba_unmultiplied(125, 214, 224, 170)),
    );
    painter.line_segment(
        [
            egui::pos2(origin.x + 9.0, origin.y + 4.0),
            egui::pos2(origin.x + 13.0, origin.y + height * 0.9),
        ],
        egui::Stroke::new(2.0, Color32::from_rgba_unmultiplied(217, 240, 223, 180)),
    );
}

fn paint_crystal(painter: &egui::Painter, center: egui::Pos2, size: f32) {
    paint_polygon(
        painter,
        vec![
            egui::pos2(center.x, center.y - size),
            egui::pos2(center.x + size * 0.42, center.y - size * 0.18),
            egui::pos2(center.x + size * 0.30, center.y + size * 0.72),
            egui::pos2(center.x - size * 0.32, center.y + size * 0.72),
            egui::pos2(center.x - size * 0.44, center.y - size * 0.18),
        ],
        Color32::from_rgb(117, 207, 226),
    );
    painter.line_segment(
        [
            egui::pos2(center.x, center.y - size * 0.75),
            egui::pos2(center.x, center.y + size * 0.58),
        ],
        egui::Stroke::new(2.0, Color32::from_rgb(216, 250, 241)),
    );
}

fn mix_color(from: Color32, to: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        egui::lerp(from.r() as f32..=to.r() as f32, t) as u8,
        egui::lerp(from.g() as f32..=to.g() as f32, t) as u8,
        egui::lerp(from.b() as f32..=to.b() as f32, t) as u8,
    )
}

fn paint_map(
    painter: egui::Painter,
    rect: egui::Rect,
    map: Option<&Value>,
    selected_node: Option<i64>,
) {
    for band in 0..12 {
        let t = band as f32 / 11.0;
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(rect.left(), rect.top() + rect.height() * t),
                egui::pos2(rect.right(), rect.top() + rect.height() * (t + 1.0 / 11.0)),
            ),
            egui::CornerRadius::ZERO,
            mix_color(
                Color32::from_rgb(46, 47, 74),
                Color32::from_rgb(62, 111, 92),
                t,
            ),
        );
    }
    paint_polygon(
        &painter,
        vec![
            egui::pos2(rect.left(), rect.top() + rect.height() * 0.41),
            egui::pos2(
                rect.left() + rect.width() * 0.19,
                rect.top() + rect.height() * 0.10,
            ),
            egui::pos2(
                rect.left() + rect.width() * 0.36,
                rect.top() + rect.height() * 0.42,
            ),
            egui::pos2(
                rect.left() + rect.width() * 0.61,
                rect.top() + rect.height() * 0.16,
            ),
            egui::pos2(rect.right(), rect.top() + rect.height() * 0.40),
            rect.right_bottom(),
            rect.left_bottom(),
        ],
        Color32::from_rgba_unmultiplied(37, 62, 69, 190),
    );

    let Some(map) = map else {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "Đang tải bản đồ...",
            egui::FontId::proportional(20.0),
            Color32::WHITE,
        );
        return;
    };
    let Some(nodes) = map["nodes"].as_array() else {
        return;
    };
    let city = &map["city"];
    let city_x = city["x"].as_f64().unwrap_or(100.0);
    let city_y = city["y"].as_f64().unwrap_or(100.0);
    let mut min_x = city_x;
    let mut max_x = city_x;
    let mut min_y = city_y;
    let mut max_y = city_y;
    for node in nodes {
        if let (Some(x), Some(y)) = (node["x"].as_f64(), node["y"].as_f64()) {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }
    let pad_x = ((max_x - min_x) * 0.08).max(2.0);
    let pad_y = ((max_y - min_y) * 0.08).max(2.0);
    min_x -= pad_x;
    max_x += pad_x;
    min_y -= pad_y;
    max_y += pad_y;
    let map_pos = |x: f64, y: f64| {
        let nx = ((x - min_x) / (max_x - min_x)) as f32;
        let ny = ((y - min_y) / (max_y - min_y)) as f32;
        egui::pos2(
            rect.center().x + (nx - ny) * rect.width() * 0.39,
            rect.top() + rect.height() * 0.30 + (nx + ny) * rect.height() * 0.31,
        )
    };

    let tile_w = rect.width() / 10.0;
    for grid_y in 0..9 {
        for grid_x in 0..9 {
            let x = min_x + (max_x - min_x) * f64::from(grid_x) / 8.0;
            let y = min_y + (max_y - min_y) * f64::from(grid_y) / 8.0;
            let shade = if (grid_x + grid_y) % 2 == 0 {
                Color32::from_rgba_unmultiplied(102, 153, 101, 100)
            } else {
                Color32::from_rgba_unmultiplied(73, 132, 91, 100)
            };
            paint_iso_tile(&painter, map_pos(x, y), tile_w, tile_w * 0.46, shade);
        }
    }

    let city_pos = map_pos(city_x, city_y);
    for node in nodes {
        let Some(id) = node["id"].as_i64() else {
            continue;
        };
        let (Some(x), Some(y)) = (node["x"].as_f64(), node["y"].as_f64()) else {
            continue;
        };
        let pos = map_pos(x, y);
        let is_beast = node["node_type"].as_str() == Some("BEAST");
        let color = if is_beast {
            Color32::from_rgb(232, 115, 92)
        } else if node["resource_type"].as_str() == Some("LINH_THACH") {
            Color32::from_rgb(104, 199, 224)
        } else {
            Color32::from_rgb(220, 184, 110)
        };
        painter.circle_filled(
            pos,
            if selected_node == Some(id) {
                19.0
            } else {
                15.0
            },
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 64),
        );
        if is_beast {
            paint_polygon(
                &painter,
                vec![
                    egui::pos2(pos.x, pos.y - 9.0),
                    egui::pos2(pos.x + 8.0, pos.y),
                    egui::pos2(pos.x, pos.y + 9.0),
                    egui::pos2(pos.x - 8.0, pos.y),
                ],
                color,
            );
        } else {
            paint_crystal(&painter, pos, 8.0);
        }
        if selected_node == Some(id) {
            painter.circle_stroke(pos, 21.0, egui::Stroke::new(2.0, Color32::WHITE));
        }
    }
    paint_pagoda(
        &painter,
        city_pos,
        rect.width() * 0.06,
        "Tiên môn",
        Color32::from_rgb(93, 82, 142),
        true,
    );
    painter.text(
        egui::pos2(rect.left() + 16.0, rect.top() + 18.0),
        egui::Align2::LEFT_TOP,
        "TIÊN MÔN · VÙNG LINH KHÍ",
        egui::FontId::proportional(13.0),
        Color32::WHITE,
    );
}

fn paint_polygon(painter: &egui::Painter, points: Vec<egui::Pos2>, color: Color32) {
    painter.add(egui::Shape::convex_polygon(
        points,
        color,
        egui::Stroke::NONE,
    ));
}

fn building_label(building_type: &str) -> &str {
    match building_type {
        "TOWN_HALL" => "Tông Môn Đại Điện",
        "FARM" => "Linh Điền",
        "LUMBER_YARD" => "Linh Mộc Viên",
        "IRON_MINE" => "Thiết Quặng Trường",
        "SWORD_HALL" => "Kiếm Các",
        "SPELL_HALL" => "Pháp Các",
        "BODY_HALL" => "Thể Tu Đường",
        "RESEARCH_HALL" => "Tàng Kinh Các",
        "RECRUITMENT_TOWER" => "Tòa Chiêu Mộ",
        "HOSPITAL" => "Bệnh Viện",
        "WAREHOUSE" => "Tàng Bảo Các",
        "MARKET" => "Giao Dịch Phường",
        _ => building_type,
    }
}

fn resource_label(resource_type: &str) -> &str {
    match resource_type {
        "LINH_COC" => "Linh cốc",
        "LINH_MOC" => "Linh mộc",
        "QUANG_THIET" => "Quặng thiết",
        "LINH_THACH" => "Linh thạch",
        "TINH_THE" => "Tinh thể",
        _ => resource_type,
    }
}

fn format_amount(amount: f64) -> String {
    if amount >= 1_000_000.0 {
        format!("{:.1}M", amount / 1_000_000.0)
    } else if amount >= 1_000.0 {
        format!("{:.1}K", amount / 1_000.0)
    } else {
        format!("{amount:.0}")
    }
}

fn enqueue(state: &mut DashboardState, api: &ApiChannels, command: ApiCommand) {
    match api.send(command) {
        Ok(()) => {
            state.pending_requests += 1;
            state.status = "Đang kết nối máy chủ...".into();
        }
        Err(error) => state.status = error,
    }
}

fn request_game_data(state: &mut DashboardState, api: &ApiChannels) {
    for path in [
        "/api/me",
        "/api/buildings",
        "/api/armies",
        "/api/map",
        "/api/expeditions",
        "/api/market",
        "/api/training",
        "/api/research",
        "/api/heroes",
        "/api/spirit-beasts",
        "/api/inventory",
        "/api/mail",
    ] {
        enqueue_get(state, api, path);
    }
}

fn post_json(
    state: &mut DashboardState,
    api: &ApiChannels,
    path: &str,
    body: Value,
    success_message: &str,
    refresh_paths: &[&str],
) {
    match serde_json::to_string(&body) {
        Ok(body) => enqueue(
            state,
            api,
            ApiCommand {
                base_url: state.base_url.clone(),
                path: path.into(),
                method: HttpMethod::Post,
                body: Some(body),
                token: state.token.clone(),
                action: ApiAction::Mutation {
                    success_message: success_message.into(),
                    refresh_paths: refresh_paths.iter().map(|path| (*path).into()).collect(),
                },
            },
        ),
        Err(error) => state.status = format!("Không tạo được yêu cầu {path}: {error}"),
    }
}

fn post_empty(
    state: &mut DashboardState,
    api: &ApiChannels,
    path: &str,
    success_message: &str,
    refresh_paths: &[&str],
) {
    enqueue(
        state,
        api,
        ApiCommand {
            base_url: state.base_url.clone(),
            path: path.into(),
            method: HttpMethod::Post,
            body: None,
            token: state.token.clone(),
            action: ApiAction::Mutation {
                success_message: success_message.into(),
                refresh_paths: refresh_paths.iter().map(|path| (*path).into()).collect(),
            },
        },
    );
}

fn enqueue_get(state: &mut DashboardState, api: &ApiChannels, path: &str) {
    enqueue(
        state,
        api,
        ApiCommand {
            base_url: state.base_url.clone(),
            path: path.into(),
            method: HttpMethod::Get,
            body: None,
            token: state.token.clone(),
            action: ApiAction::Get(path.into()),
        },
    );
}

pub fn receive_api_responses(api: Res<ApiChannels>, mut state: ResMut<DashboardState>) {
    let responses = match api.try_receive() {
        Ok(responses) => responses,
        Err(error) => {
            state.status = error;
            return;
        }
    };

    for response in responses {
        state.pending_requests = state.pending_requests.saturating_sub(1);
        handle_response(response, &mut state, &api);
    }
}

fn handle_response(response: ApiResponse, state: &mut DashboardState, api: &ApiChannels) {
    match response.result {
        Ok(body) => match response.action {
            ApiAction::Register => {
                state.password.clear();
                state.status = "Tạo tài khoản thành công. Hãy đăng nhập.".into();
                state.response_text = format_json(&body);
            }
            ApiAction::Login => match serde_json::from_str::<AuthTokenResponse>(&body) {
                Ok(auth) if !auth.token.is_empty() => {
                    state.token = Some(auth.token);
                    state.password.clear();
                    state.status = "Đăng nhập thành công. Đang tải thành trì...".into();
                    request_game_data(state, api);
                }
                Ok(_) => state.status = "Server trả về token đăng nhập trống.".into(),
                Err(error) => {
                    state.status = format!("Phản hồi đăng nhập không hợp lệ: {error}");
                    state.response_text = body;
                }
            },
            ApiAction::Get(path) => {
                state.status = format!("Đã cập nhật {path}");
                match serde_json::from_str::<Value>(&body) {
                    Ok(value) => {
                        match path.as_str() {
                            "/api/me" => state.profile = Some(value.clone()),
                            "/api/buildings" => state.buildings = Some(value.clone()),
                            "/api/armies" => state.armies = Some(value.clone()),
                            "/api/map" => state.map = Some(value.clone()),
                            "/api/expeditions" => state.expeditions = Some(value.clone()),
                            "/api/market" => state.market = Some(value.clone()),
                            "/api/training" => state.training = Some(value.clone()),
                            "/api/research" => state.research = Some(value.clone()),
                            "/api/heroes" => state.heroes = Some(value.clone()),
                            "/api/spirit-beasts" => state.spirit_beasts = Some(value.clone()),
                            "/api/inventory" => state.inventory = Some(value.clone()),
                            "/api/chat" => state.chat = Some(value.clone()),
                            "/api/mail" => state.mailbox = Some(value.clone()),
                            _ => {}
                        }
                        state.response_text = format_json_value(&value);
                    }
                    Err(error) => {
                        state.status = format!("Phản hồi {path} không phải JSON hợp lệ: {error}");
                        state.response_text = body;
                    }
                }
            }
            ApiAction::Mutation {
                success_message,
                refresh_paths,
            } => {
                state.status = success_message;
                state.response_text = format_json(&body);
                for path in refresh_paths {
                    enqueue_get(state, api, &path);
                }
            }
        },
        Err(error) => state.status = error,
    }
}

fn format_json(body: &str) -> String {
    match serde_json::from_str::<Value>(body) {
        Ok(value) => format_json_value(&value),
        Err(error) => format!("Phản hồi không phải JSON hợp lệ: {error}\n\n{body}"),
    }
}

fn format_json_value(value: &Value) -> String {
    match serde_json::to_string_pretty(value) {
        Ok(formatted) => formatted,
        Err(error) => format!("Không định dạng được JSON: {error}\n\n{value}"),
    }
}
