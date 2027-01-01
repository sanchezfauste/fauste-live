//! The Nocturne theme, the same as that of Fauste Player.

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, Theme};
use fl_model::Colour;

pub const BG: Color32 = Color32::from_rgb(0x16, 0x18, 0x26);
pub const PANEL: Color32 = Color32::from_rgb(0x1b, 0x1d, 0x2b);
pub const SURFACE: Color32 = Color32::from_rgb(0x23, 0x25, 0x32);
pub const TEXT: Color32 = Color32::from_rgb(0xe9, 0xe9, 0xed);
pub const ACCENT: Color32 = Color32::from_rgb(0x91, 0x84, 0xd9);
pub const ACCENT_300: Color32 = Color32::from_rgb(0xc9, 0xc1, 0xff);
pub const ACCENT_400: Color32 = Color32::from_rgb(0xb5, 0xab, 0xfc);
/// The titles of the scenes.
pub const ACCENT_900: Color32 = Color32::from_rgb(0x2c, 0x28, 0x4a);

pub const NEUTRAL_100: Color32 = Color32::from_rgb(0xf3, 0xf5, 0xfe);
pub const NEUTRAL_200: Color32 = Color32::from_rgb(0xe4, 0xe7, 0xf5);
pub const NEUTRAL_300: Color32 = Color32::from_rgb(0xcf, 0xd3, 0xe5);
pub const NEUTRAL_400: Color32 = Color32::from_rgb(0xb2, 0xb6, 0xca);
pub const NEUTRAL_500: Color32 = Color32::from_rgb(0x93, 0x97, 0xab);
pub const NEUTRAL_600: Color32 = Color32::from_rgb(0x75, 0x79, 0x8c);
pub const NEUTRAL_700: Color32 = Color32::from_rgb(0x59, 0x5d, 0x6c);
pub const NEUTRAL_800: Color32 = Color32::from_rgb(0x3f, 0x42, 0x4d);
pub const NEUTRAL_900: Color32 = Color32::from_rgb(0x29, 0x2b, 0x31);

/// Red is sounding.
pub const ON_AIR: Color32 = Color32::from_rgb(0xb0, 0x2a, 0x2d);
pub const ON_AIR_HOVER: Color32 = Color32::from_rgb(0xc8, 0x36, 0x39);
pub const ON_AIR_TEXT: Color32 = Color32::from_rgb(0xff, 0x64, 0x5f);
/// Green is on standby.
pub const STANDBY: Color32 = Color32::from_rgb(0x14, 0x6d, 0x34);
pub const STANDBY_HOVER: Color32 = Color32::from_rgb(0x1b, 0x84, 0x41);
pub const STANDBY_TEXT: Color32 = Color32::from_rgb(0x3e, 0xab, 0x5e);
pub const STANDBY_LIGHT: Color32 = Color32::from_rgb(0x93, 0xe4, 0xa4);
/// GO when it would do nothing.
pub const STANDBY_OFF: Color32 = Color32::from_rgb(0x1a, 0x2f, 0x23);
/// Amber warns.
pub const AMBER: Color32 = Color32::from_rgb(0xf0, 0xb1, 0x35);
pub const AMBER_BG: Color32 = Color32::from_rgb(0x43, 0x2f, 0x07);
pub const AMBER_HOVER: Color32 = Color32::from_rgb(0x5a, 0x40, 0x0c);
pub const AMBER_TEXT: Color32 = Color32::from_rgb(0xfc, 0xd1, 0x76);

pub const METER_NORMAL: Color32 = Color32::from_rgb(0x7f, 0xb0, 0x8a);
pub const METER_WARNING: Color32 = Color32::from_rgb(0xd9, 0xb4, 0x5a);
pub const METER_DANGER: Color32 = Color32::from_rgb(0xd8, 0x64, 0x6a);

/// A veil of the colour of the text, over any other.
pub const fn wash(alpha: u8) -> Color32 {
    Color32::from_rgba_premultiplied(alpha, alpha, alpha, alpha)
}

const MEDIUM: &str = "inter-500";
const SEMIBOLD: &str = "inter-600";

pub fn colour(colour: Colour) -> Color32 {
    match colour {
        Colour::Red => Color32::from_rgb(0xd8, 0x64, 0x6a),
        Colour::Orange => Color32::from_rgb(0xe8, 0x92, 0x5a),
        Colour::Yellow => Color32::from_rgb(0xd9, 0xb4, 0x5a),
        Colour::Green => Color32::from_rgb(0x7f, 0xb0, 0x8a),
        Colour::Teal => Color32::from_rgb(0x4f, 0xb3, 0xa9),
        Colour::Blue => Color32::from_rgb(0x5b, 0x9f, 0xe0),
        Colour::Violet => Color32::from_rgb(0x91, 0x84, 0xd9),
        Colour::Pink => Color32::from_rgb(0xd2, 0x7f, 0xb4),
        Colour::Grey => Color32::from_rgb(0x93, 0x97, 0xab),
    }
}

pub fn font(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MEDIUM.into()))
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

/// Inter in three weights, each one with the Phosphor icons.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let inter: [(&str, &'static [u8]); 3] = [
        (
            "inter-400",
            include_bytes!("../../assets/fonts/Inter-400.ttf"),
        ),
        (MEDIUM, include_bytes!("../../assets/fonts/Inter-500.ttf")),
        (SEMIBOLD, include_bytes!("../../assets/fonts/Inter-600.ttf")),
    ];
    for (name, bytes) in inter {
        let data = FontData::from_static(bytes).into();
        fonts.font_data.insert(name.to_owned(), data);
    }
    let usual = fonts.families.entry(FontFamily::Proportional).or_default();
    let others = usual.clone();
    usual.insert(0, "inter-400".to_owned());
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    for weight in [MEDIUM, SEMIBOLD] {
        let mut names = vec![weight.to_owned(), "phosphor".to_owned()];
        names.extend(others.iter().cloned());
        let family = FontFamily::Name(weight.into());
        fonts.families.insert(family, names);
    }
    fonts
}

/// The fonts, the colours and the square corners.
pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(Theme::Dark);
    ctx.style_mut_of(Theme::Dark, |style| {
        let v = &mut style.visuals;
        v.dark_mode = true;
        v.panel_fill = BG;
        v.window_fill = SURFACE;
        v.extreme_bg_color = BG;
        v.faint_bg_color = SURFACE;
        v.override_text_color = Some(TEXT);
        v.hyperlink_color = ACCENT_400;
        v.selection.bg_fill = ACCENT.gamma_multiply(0.45);
        v.selection.stroke = Stroke::new(1.0, ACCENT_400);
        v.window_corner_radius = CornerRadius::ZERO;
        v.menu_corner_radius = CornerRadius::ZERO;
        v.window_stroke = Stroke::new(1.0, NEUTRAL_800);
        let widgets = &mut v.widgets;
        for w in [
            &mut widgets.noninteractive,
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
            &mut widgets.open,
        ] {
            w.corner_radius = CornerRadius::ZERO;
        }
        widgets.noninteractive.bg_fill = SURFACE;
        widgets.noninteractive.bg_stroke = Stroke::new(1.0, NEUTRAL_800);
        widgets.noninteractive.fg_stroke = Stroke::new(1.0, NEUTRAL_400);
        widgets.inactive.bg_fill = NEUTRAL_800;
        widgets.inactive.weak_bg_fill = NEUTRAL_900;
        widgets.inactive.bg_stroke = Stroke::new(1.0, NEUTRAL_700);
        widgets.inactive.fg_stroke = Stroke::new(1.0, NEUTRAL_200);
        widgets.hovered.bg_fill = NEUTRAL_700;
        widgets.hovered.weak_bg_fill = NEUTRAL_800;
        widgets.hovered.bg_stroke = Stroke::new(1.0, NEUTRAL_500);
        widgets.hovered.fg_stroke = Stroke::new(1.0, NEUTRAL_100);
        widgets.active.bg_fill = NEUTRAL_700;
        widgets.active.weak_bg_fill = NEUTRAL_700;
        widgets.active.fg_stroke = Stroke::new(1.0, NEUTRAL_100);
        // A list that bounces moves its rows away from where they are touched.
        style.spacing.scroll.kinetic.rubber_band = false;
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(12.0, 5.0);
        style.spacing.interact_size.y = 26.0;
        // Nothing moves slowly: what is drawn is what there is.
        style.animation_time = 0.0;
    });
}

/// Larger controls, for a screen that is touched. After [`apply`].
pub fn for_fingers(ctx: &egui::Context) {
    ctx.style_mut_of(Theme::Dark, |style| {
        style.spacing.interact_size.y = 40.0;
        style.spacing.button_padding = egui::vec2(12.0, 9.0);
        style.spacing.slider_rail_height = 10.0;
        style.spacing.icon_width = 22.0;
        style.interaction.interact_radius = 8.0;
    });
    ctx.data_mut(|data| data.insert_temp(egui::Id::unique(FINGERS), true));
}

const FINGERS: &str = "for-fingers";

/// Whether [`for_fingers`] was applied.
pub fn is_for_fingers(ctx: &egui::Context) -> bool {
    let id = egui::Id::unique(FINGERS);
    ctx.data(|data| data.get_temp(id)).unwrap_or(false)
}
