//! 统一线性矢量图标集 + 程序化生成的窗口图标
use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Home,
    Phone,
    Grid,
    Gamepad,
    App,
    Tool,
    Media,
    Star,
    StarFilled,
    Clock,
    Settings,
    Search,
    Minimize,
    Maximize,
    Restore,
    Close,
    Pin,
    Refresh,
    Play,
    Plus,
    Folder,
    Download,
}

impl Icon {
    /// 侧边栏分类图标
    pub fn for_tab(tab: crate::model::Tab) -> Self {
        match tab {
            crate::model::Tab::All => Self::Grid,
            crate::model::Tab::Game => Self::Gamepad,
            crate::model::Tab::App => Self::App,
            crate::model::Tab::Tool => Self::Tool,
            crate::model::Tab::Media => Self::Media,
            crate::model::Tab::Yyb => Self::Phone,
            crate::model::Tab::Favorite => Self::Star,
            crate::model::Tab::Recent => Self::Clock,
            crate::model::Tab::Settings => Self::Settings,
        }
    }
}

/// 在 rect 内绘制归一化矢量图标，坐标范围 [0,1]
pub fn draw(p: &egui::Painter, icon: Icon, rect: Rect, color: Color32, width: f32) {
    let s = rect.width().min(rect.height());
    let o = rect.center() - Vec2::splat(s * 0.5);
    let pt = |x: f32, y: f32| -> Pos2 { o + Vec2::new(x * s, y * s) };
    let stroke = Stroke::new(width, color);
    let line = |p: &egui::Painter, pts: &[(f32, f32)]| {
        p.add(Shape::line(
            pts.iter().map(|&(x, y)| pt(x, y)).collect(),
            stroke,
        ));
    };
    let dot = |p: &egui::Painter, x: f32, y: f32, r: f32| {
        p.circle_filled(pt(x, y), r * s, color);
    };
    let ring = |p: &egui::Painter, x: f32, y: f32, r: f32| {
        p.add(Shape::circle_stroke(pt(x, y), r * s, stroke));
    };
    let box_ = |p: &egui::Painter, x0: f32, y0: f32, x1: f32, y1: f32, r: f32| {
        p.rect(
            Rect::from_min_max(pt(x0, y0), pt(x1, y1)),
            r * s,
            Color32::TRANSPARENT,
            stroke,
            egui::StrokeKind::Outside,
        );
    };

    match icon {
        Icon::Home => {
            // 屋顶
            line(p, &[(0.13, 0.49), (0.50, 0.17), (0.87, 0.49)]);
            // 墙体与门
            line(
                p,
                &[
                    (0.23, 0.44),
                    (0.23, 0.84),
                    (0.77, 0.84),
                    (0.77, 0.44),
                ],
            );
            line(
                p,
                &[
                    (0.41, 0.84),
                    (0.41, 0.61),
                    (0.59, 0.61),
                    (0.59, 0.84),
                ],
            );
        }
        Icon::Grid => {
            box_(p, 0.12, 0.12, 0.45, 0.45, 0.09);
            box_(p, 0.55, 0.12, 0.88, 0.45, 0.09);
            box_(p, 0.12, 0.55, 0.45, 0.88, 0.09);
            box_(p, 0.55, 0.55, 0.88, 0.88, 0.09);
        }
        Icon::Phone => {
            box_(p, 0.29, 0.07, 0.71, 0.93, 0.11);
            line(p, &[(0.43, 0.80), (0.57, 0.80)]);
        }
        Icon::Gamepad => {
            // 手柄主体轮廓
            line(
                p,
                &[
                    (0.30, 0.30),
                    (0.70, 0.30),
                    (0.83, 0.37),
                    (0.90, 0.62),
                    (0.83, 0.76),
                    (0.70, 0.72),
                    (0.30, 0.72),
                    (0.17, 0.76),
                    (0.10, 0.62),
                    (0.17, 0.37),
                    (0.30, 0.30),
                ],
            );
            // 十字方向键
            line(p, &[(0.27, 0.44), (0.27, 0.60)]);
            line(p, &[(0.19, 0.52), (0.35, 0.52)]);
            // 右侧按钮
            dot(p, 0.68, 0.47, 0.036);
            dot(p, 0.76, 0.56, 0.036);
        }
        Icon::App => {
            box_(p, 0.16, 0.16, 0.84, 0.84, 0.16);
            box_(p, 0.33, 0.33, 0.67, 0.67, 0.07);
            dot(p, 0.50, 0.50, 0.045);
        }
        Icon::Tool => {
            // 扳手
            ring(p, 0.33, 0.33, 0.14);
            line(p, &[(0.43, 0.43), (0.82, 0.82)]);
            line(p, &[(0.72, 0.72), (0.86, 0.58)]);
            line(p, &[(0.78, 0.78), (0.92, 0.64)]);
        }
        Icon::Media => {
            // 双音符
            line(p, &[(0.38, 0.72), (0.38, 0.24), (0.78, 0.16), (0.78, 0.62)]);
            line(p, &[(0.38, 0.36), (0.78, 0.28)]);
            dot(p, 0.30, 0.74, 0.085);
            dot(p, 0.70, 0.64, 0.085);
        }
        Icon::Star | Icon::StarFilled => {
            let pts: [(f32, f32); 10] = [
                (0.50, 0.10),
                (0.61, 0.37),
                (0.90, 0.39),
                (0.68, 0.57),
                (0.75, 0.86),
                (0.50, 0.70),
                (0.25, 0.86),
                (0.32, 0.57),
                (0.10, 0.39),
                (0.39, 0.37),
            ];
            if icon == Icon::StarFilled {
                p.add(Shape::convex_polygon(
                    pts.iter().map(|&(x, y)| pt(x, y)).collect(),
                    color,
                    Stroke::NONE,
                ));
            } else {
                let mut closed = pts.to_vec();
                closed.push(pts[0]);
                line(p, &closed);
            }
        }
        Icon::Clock => {
            ring(p, 0.50, 0.50, 0.36);
            line(p, &[(0.50, 0.28), (0.50, 0.50), (0.67, 0.60)]);
        }
        Icon::Settings => {
            ring(p, 0.50, 0.50, 0.18);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let (sa, ca) = a.sin_cos();
                line(p, &[(0.50 + ca * 0.28, 0.50 + sa * 0.28), (0.50 + ca * 0.42, 0.50 + sa * 0.42)]);
            }
        }
        Icon::Search => {
            ring(p, 0.42, 0.42, 0.26);
            line(p, &[(0.61, 0.61), (0.88, 0.88)]);
        }
        Icon::Minimize => line(p, &[(0.18, 0.50), (0.82, 0.50)]),
        Icon::Maximize => box_(p, 0.18, 0.18, 0.82, 0.82, 0.08),
        Icon::Restore => {
            box_(p, 0.28, 0.16, 0.84, 0.72, 0.07);
            line(p, &[(0.16, 0.28), (0.16, 0.84), (0.72, 0.84)]);
        }
        Icon::Close => {
            line(p, &[(0.22, 0.22), (0.78, 0.78)]);
            line(p, &[(0.78, 0.22), (0.22, 0.78)]);
        }
        Icon::Pin => {
            line(p, &[(0.24, 0.14), (0.76, 0.14)]);
            line(p, &[(0.34, 0.14), (0.38, 0.44), (0.24, 0.58), (0.50, 0.58), (0.62, 0.44), (0.66, 0.14)]);
            line(p, &[(0.50, 0.58), (0.50, 0.90)]);
        }
        Icon::Refresh => {
            // 圆弧 + 箭头
            let mut arc = Vec::new();
            for i in 0..=14 {
                let a = -0.45 + (i as f32 / 14.0) * 4.9;
                arc.push((0.50 + a.cos() * 0.32, 0.50 + a.sin() * 0.32));
            }
            line(p, &arc);
            line(p, &[(0.70, 0.27), (0.80, 0.36), (0.69, 0.46)]);
        }
        Icon::Play => {
            p.add(Shape::convex_polygon(
                vec![pt(0.26, 0.18), pt(0.84, 0.50), pt(0.26, 0.82)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Folder => {
            line(
                p,
                &[
                    (0.10, 0.82),
                    (0.10, 0.27),
                    (0.38, 0.27),
                    (0.48, 0.39),
                    (0.90, 0.39),
                    (0.90, 0.82),
                    (0.10, 0.82),
                ],
            );
        }
        Icon::Download => {
            line(p, &[(0.50, 0.12), (0.50, 0.66)]);
            line(p, &[(0.29, 0.45), (0.50, 0.67), (0.71, 0.45)]);
            line(p, &[(0.17, 0.84), (0.83, 0.84)]);
        }
        Icon::Plus => {
            line(p, &[(0.50, 0.18), (0.50, 0.82)]);
            line(p, &[(0.18, 0.50), (0.82, 0.50)]);
        }
    }
}

fn distance_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let vx = bx - ax;
    let vy = by - ay;
    let wx = px - ax;
    let wy = py - ay;
    let len2 = vx * vx + vy * vy;
    let t = if len2 > 0.0 {
        ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dx = px - (ax + t * vx);
    let dy = py - (ay + t * vy);
    (dx * dx + dy * dy).sqrt()
}

/// 程序化生成 64x64 的暖杏色小屋徽标，用作窗口与任务栏图标。
pub fn app_icon_data() -> egui::IconData {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    let f = size as f32;

    for y in 0..size {
        for x in 0..size {
            let px = (x as f32 + 0.5) / f;
            let py = (y as f32 + 0.5) / f;
            let cx = px - 0.5;
            let cy = py - 0.5;

            // 圆角方形底板 SDF
            let qx = cx.abs() - 0.31;
            let qy = cy.abs() - 0.31;
            let outside = qx.max(0.0).hypot(qy.max(0.0));
            let inside = qx.max(qy).min(0.0);
            let rounded = outside + inside - 0.13;
            let board_alpha = (0.5 - rounded * f * 0.9).clamp(0.0, 1.0);

            // 底板：深杏橙到蜂蜜色的暖渐变
            let t = (px * 0.55 + py * 0.45).clamp(0.0, 1.0);
            let mut r = 194.0 + (229.0 - 194.0) * t;
            let mut g = 100.0 + (157.0 - 100.0) * t;
            let mut b = 66.0 + (106.0 - 66.0) * t;
            let mut a = board_alpha;

            // 暖白色小屋线稿：屋顶 + 墙体 + 门
            let segments = [
                (0.16, 0.50, 0.50, 0.19),
                (0.50, 0.19, 0.84, 0.50),
                (0.24, 0.45, 0.24, 0.81),
                (0.24, 0.81, 0.76, 0.81),
                (0.76, 0.81, 0.76, 0.45),
                (0.42, 0.81, 0.42, 0.60),
                (0.42, 0.60, 0.58, 0.60),
                (0.58, 0.60, 0.58, 0.81),
            ];
            let mut dist = f32::MAX;
            for (ax, ay, bx, by) in segments {
                dist = dist.min(distance_to_segment(px, py, ax, ay, bx, by));
            }
            let half_width = 0.029;
            let glyph = ((half_width - dist) * f + 0.55).clamp(0.0, 1.0);
            let ink = glyph * board_alpha;
            r = r * (1.0 - ink) + 255.0 * ink;
            g = g * (1.0 - ink) + 249.0 * ink;
            b = b * (1.0 - ink) + 238.0 * ink;
            a = a.max(ink);

            let i = (y * size + x) * 4;
            rgba[i] = r.clamp(0.0, 255.0) as u8;
            rgba[i + 1] = g.clamp(0.0, 255.0) as u8;
            rgba[i + 2] = b.clamp(0.0, 255.0) as u8;
            rgba[i + 3] = (a * 255.0).clamp(0.0, 255.0) as u8;
        }
    }

    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}
