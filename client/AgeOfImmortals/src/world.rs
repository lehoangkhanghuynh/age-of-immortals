//! Cảnh thành tu tiên kiểu "tranh nền + vùng bấm" (thay cho phiên bản sprite theo ô lưới).
//!
//! - Nền: một ảnh lớn (`Assets/world/city_bg.png`, 3344x1882) hiển thị bằng sprite của Bevy.
//! - Camera kéo/zoom: do `ui.rs` xử lý bằng egui và ghi vào `WorldFrame` (cùng một phép chiếu được dùng
//!   cho cả sprite lẫn vùng bấm, nên hai thứ luôn khớp nhau).
//! - Mây trôi nhiều lớp, vầng sáng nhịp thở ở tháp/lò/trận pháp, hạt sáng bay: sprite của Bevy.
//! - Vùng bấm và vầng sáng đặt trong `Assets/city_hotspots.json` (toạ độ theo tỉ lệ 0..1 của ảnh).
//!
//! Chưa compile trên máy bạn; viết cho Bevy 0.17 (`Sprite::from_image`, `Query::single()` trả `Result`).

use std::sync::OnceLock;

use bevy::{prelude::*, window::PrimaryWindow};
use serde_json::Value;

use crate::ui::DashboardState;

pub const IMG_W: f32 = 3344.0;
pub const IMG_H: f32 = 1882.0;
const ZOOM_MAX: f32 = 3.0;

// ---------------------------------------------------------------------------------------------
// Khung nhìn dùng chung giữa ui.rs (egui) và Bevy
// ---------------------------------------------------------------------------------------------

/// Toạ độ egui (point, gốc ở góc trên trái, y hướng xuống).
#[derive(Clone, Copy)]
pub struct WorldFrame {
    pub visible: bool,
    pub rect_min: Vec2,
    pub rect_size: Vec2,
    /// Điểm của ảnh (u, v trong 0..1) đang nằm ở tâm vùng cảnh.
    pub center: Vec2,
    /// 1.0 = vừa khít (ảnh phủ kín vùng cảnh). Tối đa `ZOOM_MAX`.
    pub zoom: f32,
}

impl Default for WorldFrame {
    fn default() -> Self {
        Self {
            visible: false,
            rect_min: Vec2::ZERO,
            rect_size: Vec2::ZERO,
            center: Vec2::new(0.5, 0.5),
            zoom: 1.0,
        }
    }
}

impl WorldFrame {
    /// Số point trên màn hình ứng với 1 pixel của ảnh.
    pub fn scale(&self) -> f32 {
        let base = (self.rect_size.x / IMG_W).max(self.rect_size.y / IMG_H);
        base * self.zoom
    }

    pub fn rect_center(&self) -> Vec2 {
        self.rect_min + self.rect_size * 0.5
    }

    /// Điểm (u, v) của ảnh nằm ở đâu trên màn hình.
    pub fn uv_to_screen(&self, u: f32, v: f32) -> Vec2 {
        let s = self.scale();
        let c = self.rect_center();
        Vec2::new(
            c.x + (u - self.center.x) * IMG_W * s,
            c.y + (v - self.center.y) * IMG_H * s,
        )
    }

    /// Kéo ảnh theo con trỏ (dx, dy tính bằng point).
    pub fn pan_by_screen(&mut self, dx: f32, dy: f32) {
        let s = self.scale();
        if s <= 0.0 {
            return;
        }
        self.center.x -= dx / (IMG_W * s);
        self.center.y -= dy / (IMG_H * s);
    }

    /// Zoom nhân `factor`, giữ nguyên điểm ảnh đang nằm dưới con trỏ.
    pub fn zoom_at(&mut self, factor: f32, pointer: Vec2) {
        let s_old = self.scale();
        if s_old <= 0.0 {
            return;
        }
        let c = self.rect_center();
        let u = self.center.x + (pointer.x - c.x) / (IMG_W * s_old);
        let v = self.center.y + (pointer.y - c.y) / (IMG_H * s_old);
        self.zoom = (self.zoom * factor).clamp(1.0, ZOOM_MAX);
        let s_new = self.scale();
        self.center.x = u - (pointer.x - c.x) / (IMG_W * s_new);
        self.center.y = v - (pointer.y - c.y) / (IMG_H * s_new);
    }

    /// Không cho kéo ra ngoài mép ảnh.
    pub fn clamp(&mut self) {
        self.zoom = self.zoom.clamp(1.0, ZOOM_MAX);
        let s = self.scale();
        if s <= 0.0 {
            return;
        }
        let half_u = (self.rect_size.x * 0.5 / (IMG_W * s)).min(0.5);
        let half_v = (self.rect_size.y * 0.5 / (IMG_H * s)).min(0.5);
        self.center.x = self.center.x.clamp(half_u, 1.0 - half_u);
        self.center.y = self.center.y.clamp(half_v, 1.0 - half_v);
    }
}

// ---------------------------------------------------------------------------------------------
// Cấu hình vùng bấm / vầng sáng (assets/city_hotspots.json, nhúng vào file chạy)
// ---------------------------------------------------------------------------------------------

pub struct Hotspot {
    pub id: String,
    pub label: String,
    pub u: f32,
    pub v: f32,
    pub w: f32,
    pub h: f32,
    pub action: String,
}

pub struct Glow {
    pub u: f32,
    pub v: f32,
    pub r: f32,
    pub color: [f32; 3],
    pub speed: f32,
}

pub struct CityConfig {
    pub hotspots: Vec<Hotspot>,
    pub glows: Vec<Glow>,
}

fn num(v: &Value, key: &str) -> f32 {
    v[key].as_f64().unwrap_or(0.0) as f32
}

fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().to_string()
}

pub fn city_config() -> &'static CityConfig {
    static CONFIG: OnceLock<CityConfig> = OnceLock::new();
    CONFIG.get_or_init(|| {
        // File nhúng sẵn lúc build; sai định dạng thì báo ngay lúc khởi động.
        let root: Value = serde_json::from_str(include_str!("../Assets/city_hotspots.json"))
            .expect("Assets/city_hotspots.json không phải JSON hợp lệ");
        let hotspots = root["hotspots"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .map(|h| Hotspot {
                        id: text(h, "id"),
                        label: text(h, "label"),
                        u: num(h, "u"),
                        v: num(h, "v"),
                        w: num(h, "w"),
                        h: num(h, "h"),
                        action: text(h, "action"),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let glows = root["glows"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .map(|g| {
                        let c = &g["color"];
                        Glow {
                            u: num(g, "u"),
                            v: num(g, "v"),
                            r: num(g, "r"),
                            color: [
                                c[0].as_f64().unwrap_or(255.0) as f32 / 255.0,
                                c[1].as_f64().unwrap_or(255.0) as f32 / 255.0,
                                c[2].as_f64().unwrap_or(255.0) as f32 / 255.0,
                            ],
                            speed: num(g, "speed"),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        CityConfig { hotspots, glows }
    })
}

// ---------------------------------------------------------------------------------------------
// Bevy: các lớp sprite
// ---------------------------------------------------------------------------------------------

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(
            17.0 / 255.0,
            24.0 / 255.0,
            39.0 / 255.0,
        )))
        .add_systems(Startup, spawn_world)
        .add_systems(Update, layout_world);
    }
}

#[derive(Component, Clone, Copy)]
enum Layer {
    Background,
    /// Mây. `speed != 0`: trôi ngang rồi quay vòng; `speed == 0`: đứng yên và đung đưa nhẹ (`sway`).
    /// `u`, `v`, `width` theo tỉ lệ của ảnh nền; `aspect` = cao / rộng của ảnh mây.
    Cloud {
        u: f32,
        v: f32,
        width: f32,
        aspect: f32,
        speed: f32,
        parallax: f32,
        sway: f32,
        opacity: f32,
        z: f32,
    },
    /// Vầng sáng nhịp thở, lấy vị trí và màu từ `city_hotspots.json`.
    Glow {
        index: usize,
    },
    /// Hạt sáng bay lên.
    Spark {
        u0: f32,
        v0: f32,
        speed: f32,
        phase: f32,
        size: f32,
    },
}

const SPARK_COUNT: usize = 60;

fn hash01(i: f32) -> f32 {
    let x = (i * 12.9898).sin() * 43758.5453;
    x - x.floor()
}

fn spawn_world(mut commands: Commands, assets: Res<AssetServer>) {
    let mut add = |name: &str, layer: Layer| {
        commands.spawn((
            Sprite::from_image(assets.load(format!("world/{name}.png"))),
            Transform::default(),
            Visibility::Hidden, // bật lại trong layout_world khi đang ở màn hình Thành trì
            layer,
        ));
    };

    add("city_bg", Layer::Background);

    // (tên, u, v, rộng, cao/rộng, tốc độ, parallax, đung đưa, độ đục, z)
    for (name, u, v, width, aspect, speed, parallax, sway, opacity, z) in [
        (
            "cloud_01", 0.10, 0.06, 0.28, 0.300, 0.006, 1.05, 0.0, 0.55, -9.0,
        ),
        (
            "cloud_02", 0.80, 0.12, 0.12, 0.399, -0.004, 1.05, 0.0, 0.60, -9.0,
        ),
        (
            "cloud_03", 0.55, 0.30, 0.22, 0.206, 0.005, 1.10, 0.0, 0.45, -9.0,
        ),
        (
            "cloud_mid",
            0.50,
            0.52,
            1.00,
            0.199,
            0.0,
            1.15,
            0.020,
            0.30,
            -7.0,
        ),
        (
            "cloud_bank",
            0.50,
            0.94,
            1.25,
            0.179,
            0.0,
            1.25,
            0.025,
            0.90,
            -5.0,
        ),
    ] {
        add(
            name,
            Layer::Cloud {
                u,
                v,
                width,
                aspect,
                speed,
                parallax,
                sway,
                opacity,
                z,
            },
        );
    }

    for index in 0..city_config().glows.len() {
        add("glow", Layer::Glow { index });
    }

    for i in 0..SPARK_COUNT {
        let f = i as f32;
        add(
            "spark",
            Layer::Spark {
                u0: hash01(f + 1.0),
                v0: hash01(f + 101.0),
                speed: 0.02 + 0.03 * hash01(f + 201.0),
                phase: hash01(f + 301.0),
                size: 0.004 + 0.005 * hash01(f + 401.0),
            },
        );
    }
}

fn layout_world(
    state: Res<DashboardState>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut sprites: Query<(&Layer, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let frame = state.world;
    let (win_w, win_h) = (window.width(), window.height());
    let t = time.elapsed_secs();
    let s = frame.scale();
    let glows = &city_config().glows;

    // Toạ độ egui (gốc ở góc trên trái, y hướng xuống) -> toạ độ Bevy (gốc ở giữa, y hướng lên).
    let to_world = |p: Vec2| Vec2::new(p.x - win_w * 0.5, win_h * 0.5 - p.y);

    for (layer, mut transform, mut sprite, mut visibility) in &mut sprites {
        if !frame.visible || s <= 0.0 {
            *visibility = Visibility::Hidden;
            continue;
        }
        *visibility = Visibility::Visible;

        // (tâm theo toạ độ egui, kích thước, z, màu)
        let (center, size, z, color) = match *layer {
            Layer::Background => (
                frame.uv_to_screen(0.5, 0.5),
                Vec2::new(IMG_W * s, IMG_H * s),
                -10.0,
                Color::WHITE,
            ),
            Layer::Cloud {
                u,
                v,
                width,
                aspect,
                speed,
                parallax,
                sway,
                opacity,
                z,
            } => {
                let (cu, cv) = if speed != 0.0 {
                    // Trôi ngang, ra khỏi mép thì quay vòng sang phía đối diện.
                    let span = 1.0 + 2.0 * width;
                    ((u + t * speed).rem_euclid(span) - width, v)
                } else {
                    (u + (t * 0.12).sin() * sway, v + (t * 0.5).sin() * 0.006)
                };
                let rc = frame.rect_center();
                let p = frame.uv_to_screen(cu, cv);
                let p = rc + (p - rc) * parallax; // lớp gần di chuyển nhanh hơn nền
                let w = width * IMG_W * s * parallax;
                (
                    p,
                    Vec2::new(w, w * aspect),
                    z,
                    Color::srgba(1.0, 1.0, 1.0, opacity),
                )
            }
            Layer::Glow { index } => {
                let Some(g) = glows.get(index) else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                let pulse = 0.5 + 0.5 * (t * g.speed).sin();
                let alpha = 0.28 + 0.32 * pulse;
                let d = 2.0 * g.r * IMG_W * s * (0.92 + 0.12 * pulse);
                (
                    frame.uv_to_screen(g.u, g.v),
                    Vec2::splat(d),
                    -8.0,
                    Color::srgba(g.color[0], g.color[1], g.color[2], alpha),
                )
            }
            Layer::Spark {
                u0,
                v0,
                speed,
                phase,
                size,
            } => {
                let cycle = (t * speed + phase).rem_euclid(1.0);
                let u = u0 + (t * 0.3 + phase * 6.28).sin() * 0.008;
                let v = 0.12 + 0.82 * (1.0 - cycle) + (v0 - 0.5) * 0.04;
                let alpha = (cycle * std::f32::consts::PI).sin().max(0.0) * 0.6;
                (
                    frame.uv_to_screen(u, v),
                    Vec2::splat(size * IMG_W * s),
                    -6.0,
                    Color::srgba(1.0, 0.95, 0.78, alpha),
                )
            }
        };

        sprite.custom_size = Some(size);
        sprite.color = color;
        let w = to_world(center);
        transform.translation = Vec3::new(w.x, w.y, z);
    }
}
