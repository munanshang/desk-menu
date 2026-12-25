use eframe::egui::{self, Color32, FontId, RichText, Stroke, Vec2};

// 暖居晨光配色：奶油底色、象牙白面板、深杏橙强调色，面向家庭日常使用。
pub const BG: Color32 = Color32::from_rgb(243, 239, 232);
pub const BG_TOP: Color32 = Color32::from_rgb(251, 248, 242);
pub const BG_BOTTOM: Color32 = Color32::from_rgb(238, 232, 223);
pub const PANEL: Color32 = Color32::from_rgb(253, 251, 247);
pub const PANEL_ALT: Color32 = Color32::from_rgb(250, 247, 241);
pub const CARD: Color32 = Color32::from_rgb(255, 253, 249);
pub const CARD_HOVER: Color32 = Color32::from_rgb(255, 255, 252);
pub const CARD_ACTIVE: Color32 = Color32::from_rgb(255, 246, 236);
pub const INPUT: Color32 = Color32::from_rgb(255, 254, 251);
pub const BORDER: Color32 = Color32::from_rgb(218, 207, 192);
pub const TEXT: Color32 = Color32::from_rgb(48, 48, 58);
pub const TEXT_DIM: Color32 = Color32::from_rgb(92, 89, 95);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(124, 116, 109);
pub const STAR: Color32 = Color32::from_rgb(221, 151, 45);
pub const DANGER: Color32 = Color32::from_rgb(192, 75, 78);
/// 深色强调底上的文字颜色，保证按钮与选中项在暖色主题下的对比度。
pub const ON_ACCENT: Color32 = Color32::from_rgb(255, 252, 247);
/// 滑轨与卡片投影共用的暖灰/暖棕。
pub const TRACK: Color32 = Color32::from_rgb(226, 218, 208);
pub const SHADOW: Color32 = Color32::from_rgb(104, 82, 63);

pub const ACCENTS: [(&str, Color32, Color32); 5] = [
    ("暖杏橙", Color32::from_rgb(178, 88, 54), Color32::from_rgb(224, 158, 103)),
    ("鼠尾草", Color32::from_rgb(64, 119, 98), Color32::from_rgb(154, 190, 170)),
    ("雾霭蓝", Color32::from_rgb(67, 105, 144), Color32::from_rgb(141, 175, 207)),
    ("豆沙红", Color32::from_rgb(154, 82, 94), Color32::from_rgb(219, 157, 154)),
    ("丁香紫", Color32::from_rgb(108, 86, 146), Color32::from_rgb(183, 165, 210)),
];

pub fn accent(idx: usize) -> Color32 {
    ACCENTS.get(idx).unwrap_or(&ACCENTS[0]).1
}

pub fn accent_secondary(idx: usize) -> Color32 {
    ACCENTS.get(idx).unwrap_or(&ACCENTS[0]).2
}

pub fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn mix(c1: Color32, c2: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (c1.r() as f32 * (1.0 - t) + c2.r() as f32 * t) as u8,
        (c1.g() as f32 * (1.0 - t) + c2.g() as f32 * t) as u8,
        (c1.b() as f32 * (1.0 - t) + c2.b() as f32 * t) as u8,
    )
}

/// 深色强调按钮悬停时略微压暗，保证白字对比度不下降。
pub fn accent_hover(color: Color32) -> Color32 {
    mix(color, Color32::from_rgb(42, 26, 18), 0.10)
}

pub fn apply_theme(ctx: &egui::Context, accent_idx: usize) {
    let mut style = (*ctx.style()).clone();
    let mut v = egui::Visuals::light();
    let a = accent(accent_idx);

    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = INPUT;
    v.faint_bg_color = PANEL_ALT;
    v.override_text_color = Some(TEXT);
    v.hyperlink_color = a;
    v.selection.bg_fill = with_alpha(a, 46);
    v.selection.stroke = Stroke::new(1.0_f32, a);
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.weak_bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_DIM);
    v.widgets.noninteractive.corner_radius = egui::CornerRadius::same(8);
    v.widgets.inactive.bg_fill = TRACK;
    v.widgets.inactive.weak_bg_fill = INPUT;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(8);
    v.widgets.hovered.bg_fill = mix(CARD_HOVER, a, 0.10);
    v.widgets.hovered.weak_bg_fill = mix(CARD_HOVER, a, 0.06);
    v.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, a);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(8);
    v.widgets.active.bg_fill = mix(CARD_HOVER, a, 0.18);
    v.widgets.active.weak_bg_fill = mix(CARD_HOVER, a, 0.16);
    v.widgets.active.bg_stroke = Stroke::new(1.5_f32, a);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.active.corner_radius = egui::CornerRadius::same(8);
    v.widgets.open.bg_fill = mix(CARD_HOVER, a, 0.16);
    v.widgets.open.weak_bg_fill = mix(CARD_HOVER, a, 0.16);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.open.corner_radius = egui::CornerRadius::same(8);
    v.window_stroke = Stroke::new(1.0_f32, BORDER);

    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.window_margin = egui::Margin::same(12);
    ctx.set_style(style);
}

pub fn round_rect(p: &egui::Painter, rect: egui::Rect, radius: f32, fill: Color32, stroke: Stroke) {
    p.rect(rect, radius, fill, stroke, egui::StrokeKind::Inside);
}

/// 分段渐变矩形（横向）
pub fn gradient_h(p: &egui::Painter, rect: egui::Rect, c1: Color32, c2: Color32, radius: f32) {
    let steps = 24;
    let w = rect.width() / steps as f32;
    for i in 0..steps {
        let x0 = rect.min.x + w * i as f32;
        let x1 = if i + 1 == steps { rect.max.x } else { x0 + w + 0.6 };
        let c = mix(c1, c2, i as f32 / (steps - 1) as f32);
        p.rect_filled(
            egui::Rect::from_min_max(egui::pos2(x0, rect.min.y), egui::pos2(x1, rect.max.y)),
            if i == 0 || i + 1 == steps { radius } else { 0.0 },
            c,
        );
    }
}

/// 柔和光晕（分层半透明圆角矩形）
pub fn glow_rect(p: &egui::Painter, rect: egui::Rect, radius: f32, color: Color32, layers: u8) {
    for i in (1..=layers).rev() {
        let grow = i as f32 * 2.5;
        let alpha = (26.0 / i as f32) as u8;
        p.rect_filled(rect.expand(grow), radius + grow * 0.4, with_alpha(color, alpha));
    }
}

/// 统一矢量图标按钮
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: crate::icons::Icon,
    tooltip: &str,
    active: bool,
    a: Color32,
    danger: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), egui::Sense::click());
    let hovered = resp.hovered();
    let fill = if hovered && danger {
        DANGER
    } else if active {
        with_alpha(a, 24)
    } else if hovered {
        with_alpha(a, 16)
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if hovered && danger {
        Stroke::new(1.0_f32, DANGER)
    } else if active {
        Stroke::new(1.0_f32, with_alpha(a, 145))
    } else if hovered {
        Stroke::new(1.0_f32, with_alpha(a, 70))
    } else {
        Stroke::NONE
    };
    round_rect(ui.painter(), rect, 7.0, fill, stroke);
    let color = if hovered && danger {
        ON_ACCENT
    } else if active {
        a
    } else if hovered {
        a
    } else {
        TEXT_MUTED
    };
    crate::icons::draw(ui.painter(), icon, rect.shrink(8.0), color, 1.5);
    resp.on_hover_text(tooltip)
}

pub fn badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(44.0, 20.0), egui::Sense::hover());
    round_rect(
        ui.painter(),
        rect,
        10.0,
        with_alpha(color, 30),
        Stroke::new(1.0_f32, with_alpha(color, 110)),
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        FontId::proportional(10.8),
        color,
    );
}

pub fn primary_button(ui: &mut egui::Ui, text: &str, a: Color32) -> egui::Response {
    action_button(ui, text, 132.0, a, true)
}

pub fn subtle_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(TEXT_DIM))
            .fill(PANEL_ALT)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(8.0),
    )
}

/// 定宽圆角按钮：filled 用于主操作（深色强调底 + 暖白文字），其余为次级操作。
pub fn action_button(
    ui: &mut egui::Ui,
    text: &str,
    width: f32,
    accent: Color32,
    filled: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 32.0), egui::Sense::click());
    let hovered = resp.hovered();
    let fill = if filled {
        if hovered {
            accent_hover(accent)
        } else {
            accent
        }
    } else if hovered {
        mix(CARD_HOVER, accent, 0.07)
    } else {
        CARD
    };
    let stroke = if filled {
        Stroke::new(1.0_f32, with_alpha(accent, 225))
    } else if hovered {
        Stroke::new(1.0_f32, with_alpha(accent, 150))
    } else {
        Stroke::new(1.0_f32, with_alpha(BORDER, 235))
    };
    round_rect(ui.painter(), rect, 8.0, fill, stroke);
    let text_color = if filled {
        ON_ACCENT
    } else if hovered {
        TEXT
    } else {
        TEXT_DIM
    };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        FontId::proportional(12.0),
        text_color,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// 卡片右键菜单里的单行操作项：矢量图标 + 文案，悬停时使用主题色浅底。
pub fn menu_item(
    ui: &mut egui::Ui,
    icon: crate::icons::Icon,
    text: &str,
    accent: Color32,
) -> egui::Response {
    const MENU_ITEM_W: f32 = 184.0;
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(MENU_ITEM_W, 34.0), egui::Sense::click());
    let hovered = resp.hovered();
    theme_round_menu(ui.painter(), rect, hovered, accent);
    let icon_rect = egui::Rect::from_center_size(
        egui::Pos2::new(rect.min.x + 21.0, rect.center().y),
        Vec2::splat(16.0),
    );
    crate::icons::draw(
        ui.painter(),
        icon,
        icon_rect,
        if hovered { accent } else { TEXT_MUTED },
        1.55,
    );
    ui.painter().text(
        egui::Pos2::new(rect.min.x + 40.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        FontId::proportional(12.8),
        if hovered { TEXT } else { TEXT_DIM },
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn theme_round_menu(p: &egui::Painter, rect: egui::Rect, hovered: bool, accent: Color32) {
    round_rect(
        p,
        rect,
        8.0,
        if hovered {
            with_alpha(accent, 18)
        } else {
            Color32::TRANSPARENT
        },
        if hovered {
            Stroke::new(1.0_f32, with_alpha(accent, 60))
        } else {
            Stroke::NONE
        },
    );
}

/// 与搜索框统一风格的单行输入框。
pub fn text_input(
    ui: &mut egui::Ui,
    id: egui::Id,
    value: &mut String,
    hint: &str,
    width: f32,
    accent: Color32,
) -> egui::Response {
    let focused = ui.memory(|m| m.has_focus(id));
    let stroke = if focused {
        Stroke::new(1.3_f32, with_alpha(accent, 220))
    } else {
        Stroke::new(1.0_f32, with_alpha(BORDER, 215))
    };
    let inner_w = (width - 22.0).max(24.0);
    egui::Frame::default()
        .fill(INPUT)
        .stroke(stroke)
        .corner_radius(8.0)
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.add_sized(
                [inner_w, 18.0],
                egui::TextEdit::singleline(value)
                    .id(id)
                    .frame(false)
                    .hint_text(RichText::new(hint).color(TEXT_MUTED))
                    .font(FontId::proportional(12.5)),
            )
        })
        .inner
}

/// 多行文本框：铺满可用宽度并保持稳定的最小高度。
pub fn multiline_input(
    ui: &mut egui::Ui,
    id: egui::Id,
    value: &mut String,
    hint: &str,
    width: f32,
    accent: Color32,
) -> egui::Response {
    let focused = ui.memory(|m| m.has_focus(id));
    let stroke = if focused {
        Stroke::new(1.3_f32, with_alpha(accent, 220))
    } else {
        Stroke::new(1.0_f32, with_alpha(BORDER, 215))
    };
    let inner_w = (width - 24.0).max(80.0);
    egui::Frame::default()
        .fill(INPUT)
        .stroke(stroke)
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            ui.add(
                egui::TextEdit::multiline(value)
                    .id(id)
                    .frame(false)
                    .hint_text(RichText::new(hint).color(TEXT_MUTED))
                    .font(FontId::proportional(12.5))
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            )
        })
        .inner
}

/// 胶囊形开关：把布尔设置从默认复选框升级为整块可点击的控件。
pub fn toggle_chip(
    ui: &mut egui::Ui,
    checked: bool,
    label: &str,
    accent: Color32,
) -> egui::Response {
    let font = FontId::proportional(12.5);
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), TEXT)
        .size()
        .x;
    let width = 12.0 + 30.0 + 8.0 + text_w + 12.0;
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(width.ceil(), 32.0), egui::Sense::click());
    let hovered = resp.hovered();
    let fill = if checked {
        with_alpha(accent, 20)
    } else if hovered {
        mix(CARD_HOVER, accent, 0.06)
    } else {
        CARD
    };
    let stroke = if checked {
        Stroke::new(1.0_f32, with_alpha(accent, if hovered { 170 } else { 120 }))
    } else if hovered {
        Stroke::new(1.0_f32, with_alpha(accent, 100))
    } else {
        Stroke::new(1.0_f32, BORDER)
    };
    let p = ui.painter();
    round_rect(p, rect, 9.0, fill, stroke);

    let track = egui::Rect::from_min_size(
        egui::Pos2::new(rect.min.x + 11.0, rect.center().y - 8.0),
        Vec2::new(30.0, 16.0),
    );
    p.rect_filled(
        track,
        8.0,
        if checked {
            accent
        } else {
            mix(BORDER, TEXT_MUTED, 0.30)
        },
    );
    let knob_x = if checked {
        track.max.x - 8.0
    } else {
        track.min.x + 8.0
    };
    p.circle_filled(
        egui::Pos2::new(knob_x, track.center().y),
        5.5,
        if checked { ON_ACCENT } else { CARD_HOVER },
    );
    p.text(
        egui::Pos2::new(track.max.x + 8.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        if checked { TEXT } else { TEXT_DIM },
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// 柔和的奶油色渐变与暖色雾光背景，替代原先的霓虹网格与斜线纹理。
pub fn paint_backdrop(ui: &mut egui::Ui, a: Color32, a2: Color32) {
    let rect = ui.max_rect();
    let painter = ui.painter();
    let _ = a;

    // 从晨光米白到浅燕麦色的纵向渐变。
    let steps = 36;
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let y0 = rect.min.y + rect.height() * i as f32 / steps as f32;
        let y1 = rect.min.y + rect.height() * (i + 1) as f32 / steps as f32 + 1.0;
        painter.rect_filled(
            egui::Rect::from_min_max(egui::pos2(rect.min.x, y0), egui::pos2(rect.max.x, y1)),
            0.0,
            mix(BG_TOP, BG_BOTTOM, t),
        );
    }

    // 右上角的主题色柔雾：由大到小叠加，得到接近模糊光斑的过渡。
    let orb_center = egui::pos2(
        rect.max.x - rect.width() * 0.10,
        rect.min.y + rect.height() * 0.05,
    );
    let base_r = (rect.width().min(rect.height()) * 0.48).clamp(190.0, 430.0);
    let layers = 14;
    let mist = mix(a2, Color32::WHITE, 0.18);
    for i in (1..=layers).rev() {
        let t = 1.0 - i as f32 / layers as f32;
        let alpha = (t.powf(1.35) * 13.0) as u8;
        if alpha > 0 {
            painter.circle_filled(
                orb_center,
                base_r * i as f32 / layers as f32,
                with_alpha(mist, alpha),
            );
        }
    }

    // 左下角一抹固定的暖杏色，让留白有温度而不过分抢眼。
    let warm_center = egui::pos2(rect.min.x + 36.0, rect.max.y - 22.0);
    let warm_r = (rect.width().min(rect.height()) * 0.42).clamp(170.0, 360.0);
    let warm = Color32::from_rgb(239, 190, 151);
    for i in (1..=12).rev() {
        let t = 1.0 - i as f32 / 12.0;
        let alpha = (t.powf(1.5) * 10.0) as u8;
        if alpha > 0 {
            painter.circle_filled(
                warm_center,
                warm_r * i as f32 / 12.0,
                with_alpha(warm, alpha),
            );
        }
    }
}
