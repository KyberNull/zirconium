use iced::border::{self, Radius};
use iced::widget::{button, container, scrollable, text_editor, text_input};
use iced::{Color, Shadow, Theme, color};

// Exact palette tokens read from the user's running Obsidian dark theme.
pub const BG_PRIMARY: Color = color!(0x1c1c1c); // --background-primary (editor, view header, ribbon, active tab)
pub const BG_PRIMARY_ALT: Color = color!(0x232323); // --background-primary-alt
pub const BG_SECONDARY: Color = color!(0x282828); // --background-secondary (sidebars, tab bar, status bar)
pub const BG_FORM_FIELD: Color = color!(0x2e2e2e); // --background-modifier-form-field

pub const BG_HOVER: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 0.067,
}; // color-mix(in oklch, white 6.7%, transparent)
pub const BG_ACTIVE: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 0.10,
};

pub const BORDER: Color = color!(0x333333); // --divider-color / --background-modifier-border
pub const BORDER_HOVER: Color = color!(0x3f3f3f); // --tab-divider-color / --background-modifier-border-hover
pub const BORDER_FOCUS: Color = color!(0x555555); // --background-modifier-border-focus

pub const TEXT_NORMAL: Color = color!(0xdadada); // --text-normal
pub const TEXT_MUTED: Color = color!(0xb3b3b3); // --text-muted
pub const TEXT_FAINT: Color = color!(0x666666); // --text-faint

// hsl(258, 88%, 66%) ≈ #8a5cf5
pub const ACCENT: Color = color!(0x8a5cf5); // --interactive-accent
pub const ACCENT_TEXT: Color = color!(0xa68af9); // --text-accent
pub const ACCENT_TINT: Color = Color {
    r: 0.541,
    g: 0.361,
    b: 0.961,
    a: 0.14,
}; // tag pill background
pub const ACCENT_SELECTION: Color = Color {
    r: 0.541,
    g: 0.361,
    b: 0.961,
    a: 0.33,
}; // --text-selection

pub const DANGER: Color = color!(0xfb464c); // --background-modifier-error
pub const DANGER_HOVER: Color = color!(0xff6166);

pub const MODAL_BACKDROP: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.58,
};

pub fn app_theme() -> Theme {
    Theme::custom(
        "Obsidian Dark".to_string(),
        iced::theme::Palette {
            background: BG_PRIMARY,
            text: TEXT_NORMAL,
            primary: ACCENT,
            success: color!(0x44cf6e),
            warning: color!(0xe9973f),
            danger: DANGER,
        },
    )
}

pub fn ribbon_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_PRIMARY.into()),
        ..Default::default()
    }
}

pub fn sidebar_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_SECONDARY.into()),
        ..Default::default()
    }
}

pub fn tab_bar_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_SECONDARY.into()),
        ..Default::default()
    }
}

pub fn active_tab_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_PRIMARY.into()),
        border: border::Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius {
                top_left: 10.0,
                top_right: 10.0,
                bottom_right: 0.0,
                bottom_left: 0.0,
            },
        },
        ..Default::default()
    }
}

pub fn view_header_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_PRIMARY.into()),
        ..Default::default()
    }
}

pub fn editor_backdrop(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_PRIMARY.into()),
        ..Default::default()
    }
}

pub fn tag_pill_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(ACCENT_TINT.into()),
        border: border::rounded(999),
        ..Default::default()
    }
}

pub fn code_block_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_PRIMARY_ALT.into()),
        border: border::Border {
            color: BORDER,
            width: 1.0,
            radius: 6.0.into(),
        },
        ..Default::default()
    }
}

pub fn quote_bar(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(ACCENT.into()),
        ..Default::default()
    }
}

pub fn status_pill_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_SECONDARY.into()),
        border: border::Border {
            color: BORDER,
            width: 1.0,
            radius: Radius {
                top_left: 8.0,
                top_right: 0.0,
                bottom_right: 0.0,
                bottom_left: 0.0,
            },
        },
        shadow: Shadow::default(),
        snap: true,
        ..Default::default()
    }
}

pub fn modal_backdrop(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(MODAL_BACKDROP.into()),
        ..Default::default()
    }
}

pub fn modal_card(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_SECONDARY.into()),
        border: border::Border {
            color: BORDER_HOVER,
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: Shadow {
            color: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.45,
            },
            offset: iced::Vector::new(0.0, 12.0),
            blur_radius: 32.0,
        },
        ..Default::default()
    }
}

pub fn divider(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(BORDER.into()),
        ..Default::default()
    }
}

pub fn tab_divider(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(BORDER_HOVER.into()),
        ..Default::default()
    }
}

pub fn nav_item(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = match (active, status) {
            (true, _) | (false, button::Status::Hovered) => Some(BG_HOVER.into()),
            (false, button::Status::Pressed) => Some(BG_ACTIVE.into()),
            _ => None,
        };

        let text_color = match (active, status) {
            (true, _) | (false, button::Status::Hovered | button::Status::Pressed) => TEXT_NORMAL,
            _ => TEXT_MUTED,
        };

        button::Style {
            background,
            text_color,
            border: border::rounded(8),
            ..Default::default()
        }
    }
}

pub fn outline_item(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Hovered => (Some(BG_HOVER.into()), TEXT_NORMAL),
        button::Status::Pressed => (Some(BG_ACTIVE.into()), TEXT_NORMAL),
        _ => (None, TEXT_MUTED),
    };

    button::Style {
        background,
        text_color,
        border: border::rounded(8),
        ..Default::default()
    }
}

pub fn inactive_tab_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Hovered => (Some(BG_HOVER.into()), TEXT_MUTED),
        button::Status::Pressed => (Some(BG_ACTIVE.into()), TEXT_NORMAL),
        _ => (None, TEXT_FAINT),
    };

    button::Style {
        background,
        text_color,
        border: border::rounded(4),
        ..Default::default()
    }
}

pub fn sidebar_tab_btn(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (background, text_color) = match (active, status) {
            (true, _) => (Some(BG_ACTIVE.into()), TEXT_NORMAL),
            (false, button::Status::Hovered) => (Some(BG_HOVER.into()), TEXT_NORMAL),
            (false, button::Status::Pressed) => (Some(BG_ACTIVE.into()), TEXT_NORMAL),
            _ => (None, TEXT_MUTED),
        };

        button::Style {
            background,
            text_color,
            border: border::rounded(6),
            ..Default::default()
        }
    }
}

pub fn icon_btn(danger_hover: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let text_color = match (danger_hover, status) {
            (true, button::Status::Hovered | button::Status::Pressed) => DANGER,
            (_, button::Status::Hovered | button::Status::Pressed) => TEXT_NORMAL,
            _ => TEXT_MUTED,
        };
        let background = match status {
            button::Status::Hovered | button::Status::Pressed => Some(BG_HOVER.into()),
            _ => None,
        };

        button::Style {
            background,
            text_color,
            border: border::rounded(4),
            ..Default::default()
        }
    }
}

pub fn toggle_btn(enabled: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = match (enabled, status) {
            (true, button::Status::Hovered) => ACCENT_TEXT,
            (true, _) => ACCENT,
            (false, button::Status::Hovered) => BORDER_HOVER,
            (false, _) => BG_FORM_FIELD,
        };

        button::Style {
            background: Some(background.into()),
            text_color: if enabled { Color::WHITE } else { TEXT_MUTED },
            border: border::Border {
                color: if enabled { ACCENT } else { BORDER_HOVER },
                width: 1.0,
                radius: 999.into(),
            },
            ..Default::default()
        }
    }
}

pub fn ribbon_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Hovered => (Some(BG_HOVER.into()), TEXT_NORMAL),
        button::Status::Pressed => (Some(BG_ACTIVE.into()), TEXT_NORMAL),
        _ => (None, TEXT_MUTED),
    };

    button::Style {
        background,
        text_color,
        border: border::rounded(4),
        ..Default::default()
    }
}

pub fn quiet_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Hovered => (Some(BG_HOVER.into()), TEXT_NORMAL),
        button::Status::Pressed => (Some(BG_ACTIVE.into()), ACCENT),
        _ => (None, TEXT_MUTED),
    };

    button::Style {
        background,
        text_color,
        border: border::rounded(4),
        ..Default::default()
    }
}

pub fn chip_remove_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let text_color = match status {
        button::Status::Hovered | button::Status::Pressed => Color::WHITE,
        _ => ACCENT_TEXT,
    };

    button::Style {
        background: None,
        text_color,
        border: border::rounded(999),
        ..Default::default()
    }
}

pub fn danger_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => DANGER_HOVER,
        _ => DANGER,
    };

    button::Style {
        background: Some(background.into()),
        text_color: Color::WHITE,
        border: border::rounded(4),
        ..Default::default()
    }
}

pub fn obsidian_input(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused { .. } => BORDER_FOCUS,
        text_input::Status::Hovered => BORDER_HOVER,
        _ => BORDER,
    };

    text_input::Style {
        background: BG_FORM_FIELD.into(),
        border: border::Border {
            color: border_color,
            width: 1.0,
            radius: 6.0.into(),
        },
        icon: TEXT_MUTED,
        placeholder: TEXT_FAINT,
        value: TEXT_NORMAL,
        selection: ACCENT_SELECTION,
    }
}

pub fn flat_editor(_theme: &Theme, _status: text_editor::Status) -> text_editor::Style {
    text_editor::Style {
        background: BG_PRIMARY.into(),
        border: border::Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 0.0.into(),
        },
        placeholder: TEXT_FAINT,
        value: TEXT_NORMAL,
        selection: ACCENT_SELECTION,
    }
}

pub fn obsidian_scrollable(_theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let scroller_color = match status {
        scrollable::Status::Dragged { .. } => Color {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.24,
        },
        scrollable::Status::Hovered { .. } => Color {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.16,
        },
        _ => Color {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.09,
        },
    };

    let rail = scrollable::Rail {
        background: None,
        border: border::Border::default(),
        scroller: scrollable::Scroller {
            background: scroller_color.into(),
            border: border::rounded(4),
        },
    };

    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: BG_PRIMARY_ALT.into(),
            border: border::Border::default(),
            shadow: Shadow::default(),
            icon: TEXT_MUTED,
        },
    }
}
