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
    (GameScreen::Training, "Huấn luyện", "/api/training"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum GameScreen {
    City,
    Map,
    Army,
    Expeditions,
    Market,
    Training,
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
    screen: GameScreen,
    selected_node: Option<i64>,
    dispatch_units: [i32; 3],
    training_unit_type: String,
    training_count: i32,
    market_resource_type: String,
    market_quantity: i64,
    market_price: i64,
    font_initialized: bool,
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
            screen: GameScreen::City,
            selected_node: None,
            dispatch_units: [1, 0, 0],
            training_unit_type: "SWORD_TU".into(),
            training_count: 1,
            market_resource_type: "QUANG_THIET".into(),
            market_quantity: 1,
            market_price: 1,
            font_initialized: false,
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

    egui::Window::new("Age of Immortals")
        .fixed_rect(context.content_rect())
        .title_bar(false)
        .resizable(false)
        .movable(false)
        .frame(
            egui::Frame::new()
                .fill(Color32::from_rgb(17, 24, 39))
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
                    ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
                let badge = ui.painter();
                badge.circle_filled(badge_rect.center(), 19.0, Color32::from_rgb(79, 58, 97));
                badge.circle_stroke(
                    badge_rect.center(),
                    18.0,
                    egui::Stroke::new(2.0, Color32::from_rgb(236, 195, 115)),
                );
                paint_polygon(
                    badge,
                    vec![
                        egui::pos2(badge_rect.center().x, badge_rect.top() + 8.0),
                        egui::pos2(badge_rect.right() - 9.0, badge_rect.center().y),
                        egui::pos2(badge_rect.center().x, badge_rect.bottom() - 8.0),
                        egui::pos2(badge_rect.left() + 9.0, badge_rect.center().y),
                    ],
                    Color32::from_rgb(239, 211, 151),
                );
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
                        egui::vec2(ui.available_width() / 5.0, 36.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.label(egui::RichText::new("●").color(color));
                            ui.vertical(|ui| {
                                ui.small(label);
                                ui.label(egui::RichText::new(amount).strong().color(color));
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
    match state.screen {
        GameScreen::City => draw_city_screen(ui, state, api),
        GameScreen::Map => draw_map_screen(ui, state, api),
        GameScreen::Army => draw_army_screen(ui, state),
        GameScreen::Expeditions => draw_expeditions_screen(ui, state, api),
        GameScreen::Market => draw_market_screen(ui, state, api),
        GameScreen::Training => draw_training_screen(ui, state, api),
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
    draw_scene_with_sidebar(
        ui,
        |scene_ui, rect| {
            paint_city(scene_ui.painter_at(rect), rect);
        },
        |panel_ui| {
            panel_ui.heading("Tông môn");
            panel_ui.label("Các công trình trong thành");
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
            panel_ui.label("Chọn mục Bản đồ để xem tài nguyên và yêu thú lân cận.");
        },
    );
}

fn draw_map_screen(ui: &mut egui::Ui, state: &mut DashboardState, api: &ApiChannels) {
    ui.horizontal(|ui| {
        ui.heading("Bản đồ lân cận");
        if let Some(city) = state.map.as_ref().and_then(|map| map.get("city")) {
            ui.label(format!(
                "Thành của bạn: ({}, {})",
                city["x"].as_i64().unwrap_or_default(),
                city["y"].as_i64().unwrap_or_default()
            ));
        }
    });

    let map = state.map.clone();
    let selected_node = &mut state.selected_node;
    let dispatch_units = &mut state.dispatch_units;
    let selected_for_scene = *selected_node;
    let mut dispatch_request = None;
    draw_scene_with_sidebar(
        ui,
        |scene_ui, rect| {
            paint_map(
                scene_ui.painter_at(rect),
                rect,
                map.as_ref(),
                selected_for_scene,
            );
        },
        |panel_ui| {
            panel_ui.heading("Khám phá");
            panel_ui.label("Mỏ tài nguyên và yêu thú trong vùng");
            panel_ui.separator();
            if let Some(nodes) = map.as_ref().and_then(|value| value["nodes"].as_array()) {
                for node in nodes.iter().take(12) {
                    let id = node["id"].as_i64().unwrap_or_default();
                    let is_beast = node["node_type"].as_str() == Some("BEAST");
                    let name = if is_beast {
                        format!("Yêu thú cấp {}", node["level"].as_i64().unwrap_or_default())
                    } else {
                        match node["resource_type"].as_str().unwrap_or("") {
                            "QUANG_THIET" => "Mỏ quặng thiết".into(),
                            "LINH_THACH" => "Mỏ linh thạch".into(),
                            _ => "Mỏ tài nguyên".into(),
                        }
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
                        "Tọa độ ({}, {})",
                        node["x"].as_i64().unwrap_or_default(),
                        node["y"].as_i64().unwrap_or_default()
                    ));
                }
            } else {
                panel_ui.label("Đang tải dữ liệu bản đồ...");
            }
            panel_ui.separator();
            panel_ui.heading("Gửi quân");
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
    if let Some(body) = dispatch_request {
        post_json(
            state,
            api,
            "/api/expeditions",
            body,
            "Đã gửi quân đi hành quân.",
            &["/api/expeditions", "/api/armies", "/api/map"],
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
            &["/api/expeditions", "/api/armies", "/api/me"],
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
    ui.heading("Huấn luyện quân");
    ui.label("Chi phí và thời gian do máy chủ tính; giới hạn 100 quân mỗi đợt.");
    ui.add_space(8.0);

    let mut start_training = false;
    egui::Frame::new()
        .fill(Color32::from_rgb(25, 39, 49))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut state.training_unit_type, "SWORD_TU".into(), "Kiếm tu");
                ui.selectable_value(&mut state.training_unit_type, "SPELL_TU".into(), "Pháp tu");
                ui.selectable_value(&mut state.training_unit_type, "BODY_TU".into(), "Thể tu");
                ui.add(
                    egui::DragValue::new(&mut state.training_count)
                        .range(1..=100)
                        .prefix("Số lượng: "),
                );
                if ui.button("Bắt đầu huấn luyện").clicked() {
                    start_training = true;
                }
            });
        });

    let training_jobs = state
        .training
        .as_ref()
        .and_then(|value| value["training"].as_array())
        .cloned();
    let mut claim_id = None;
    if let Some(jobs) = training_jobs {
        for job in jobs {
            let Some(id) = job["id"].as_i64() else {
                continue;
            };
            let can_claim = job["can_claim"].as_bool() == Some(true);
            egui::Frame::new()
                .fill(Color32::from_rgb(25, 39, 49))
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(format!(
                            "{} × {}",
                            job["display_name"].as_str().unwrap_or("Tu sĩ"),
                            job["unit_count"].as_i64().unwrap_or_default()
                        ));
                        ui.label(format!(
                            "Hoàn tất: {}",
                            job["finish_at"].as_str().unwrap_or("—")
                        ));
                        if can_claim && ui.button("Nhận quân").clicked() {
                            claim_id = Some(id);
                        } else if !can_claim {
                            ui.label(job["status"].as_str().unwrap_or("Đang huấn luyện"));
                        }
                    });
                });
        }
    } else {
        ui.label("Đang tải hàng đợi huấn luyện...");
    }

    if start_training {
        post_json(
            state,
            api,
            "/api/training",
            serde_json::json!({
                "unit_type": state.training_unit_type,
                "unit_count": state.training_count
            }),
            "Đã bắt đầu huấn luyện.",
            &["/api/training", "/api/me"],
        );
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

fn draw_scene_with_sidebar(
    ui: &mut egui::Ui,
    draw_scene: impl FnOnce(&mut egui::Ui, egui::Rect),
    draw_sidebar: impl FnOnce(&mut egui::Ui),
) {
    let available = ui.available_size();
    let sidebar_width = 285.0_f32.min((available.x * 0.42).max(220.0));
    let scene_width = (available.x - sidebar_width - 10.0).max(320.0);
    let height = available.y.max(360.0);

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
            .show(ui, draw_sidebar);
    });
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

    let tile_w = (w / 8.5).min(h / 5.3).max(30.0);
    let tile_h = tile_w * 0.48;
    let origin = egui::pos2(rect.center().x, rect.top() + h * 0.20);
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
        (7, 4, "Tàng Bảo", 0.75, Color32::from_rgb(155, 110, 67)),
        (6, 6, "Thể Tu Đường", 0.84, Color32::from_rgb(151, 74, 65)),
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
                // A short second segment keeps the crop rows aligned to the isometric tile.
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
