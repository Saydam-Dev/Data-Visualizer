//! The look of the app: soft gradient page, frosted "glass" cards.
//! The window itself is fully opaque; only the cards are translucent.

use dv_config::ThemeMode;
use iced::gradient::Linear;
use iced::theme::{Mode, Palette};
use iced::widget::container;
use iced::{Background, Border, Color, Gradient, Shadow, Theme, Vector};

/// Picks light or dark colors. `System` follows the operating system.
pub fn resolve(mode: ThemeMode, system: Mode) -> Theme {
    let dark = match mode {
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
        ThemeMode::System => system == Mode::Dark,
    };
    if dark {
        Theme::custom(
            "Glass Dark",
            palette(Color::from_rgb8(0x1B, 0x1D, 0x33), true),
        )
    } else {
        Theme::custom(
            "Glass Light",
            palette(Color::from_rgb8(0xEE, 0xF1, 0xFB), false),
        )
    }
}

fn palette(background: Color, dark: bool) -> Palette {
    Palette {
        background,
        text: if dark {
            Color::from_rgb8(0xE8, 0xEA, 0xF6)
        } else {
            Color::from_rgb8(0x1F, 0x24, 0x3D)
        },
        primary: if dark {
            Color::from_rgb8(0x8E, 0x97, 0xFF)
        } else {
            Color::from_rgb8(0x5B, 0x6B, 0xF5)
        },
        success: Color::from_rgb8(0x3C, 0xB4, 0x8A),
        warning: Color::from_rgb8(0xE0, 0xA1, 0x3C),
        danger: Color::from_rgb8(0xE0, 0x5D, 0x6F),
    }
}

/// The page behind everything: a soft diagonal gradient.
pub fn page(theme: &Theme) -> container::Style {
    let (from, to) = if theme.extended_palette().is_dark {
        (
            Color::from_rgb8(0x16, 0x18, 0x2E),
            Color::from_rgb8(0x2A, 0x22, 0x4A),
        )
    } else {
        (
            Color::from_rgb8(0xE8, 0xEE, 0xFF),
            Color::from_rgb8(0xE4, 0xF5, 0xEF),
        )
    };
    let gradient = Linear::new(std::f32::consts::FRAC_PI_4)
        .add_stop(0.0, from)
        .add_stop(1.0, to);
    container::Style {
        background: Some(Background::Gradient(Gradient::Linear(gradient))),
        ..container::Style::default()
    }
}

/// A frosted-glass card: translucent fill, thin bright edge, soft shadow.
pub fn glass_card(theme: &Theme) -> container::Style {
    let dark = theme.extended_palette().is_dark;
    let (fill, edge, shadow) = if dark {
        (
            Color::WHITE.scale_alpha(0.07),
            Color::WHITE.scale_alpha(0.16),
            0.35,
        )
    } else {
        (
            Color::WHITE.scale_alpha(0.55),
            Color::WHITE.scale_alpha(0.85),
            0.08,
        )
    };
    container::Style {
        background: Some(Background::Color(fill)),
        border: Border {
            color: edge,
            width: 1.0,
            radius: 20.0.into(),
        },
        shadow: Shadow {
            color: Color::BLACK.scale_alpha(shadow),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        },
        ..container::Style::default()
    }
}
