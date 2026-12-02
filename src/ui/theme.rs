use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::BorderType;

const INK: Color = Color::Rgb(0, 0, 0);
const PAPER: Color = Color::Rgb(255, 255, 255);
const MUTED: Color = Color::Rgb(180, 180, 180);
const MUTED_DARK: Color = Color::Rgb(60, 60, 60);
const SURFACE: Color = Color::Rgb(40, 44, 54);
const STATUS_BG: Color = Color::Rgb(44, 48, 58);
const STATUS_FG: Color = Color::Rgb(200, 204, 214);
const STATUS_DIM_FG: Color = Color::Rgb(160, 165, 180);
const STATUS_DIM_BG: Color = Color::Rgb(56, 60, 72);
const PRIMARY: Color = Color::Rgb(50, 110, 210);
const PRIMARY_HOVER: Color = Color::Rgb(120, 170, 245);
const DANGER: Color = Color::Rgb(200, 60, 60);
const CHECKER_A: Color = Color::Rgb(120, 120, 120);
const CHECKER_B: Color = Color::Rgb(130, 130, 130);

#[derive(Debug, Clone, Copy)]
pub struct ButtonColors {
    pub idle: Style,
    pub hovered: Style,
    pub active: Style,
}

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub image_message_style: Style,

    pub status_style: Style,
    pub status_dim_style: Style,
    pub status_accent_style: Style,

    pub default_button: ButtonColors,
    pub primary_button: ButtonColors,
    pub button_border: BorderType,

    pub input_style: Style,
    pub input_border: BorderType,

    pub overlay_style: Style,
    pub overlay_border: BorderType,

    pub toast_info_fg: Color,
    pub toast_info_bg: Color,
    pub toast_info_modifier: Modifier,
    pub toast_error_fg: Color,
    pub toast_error_bg: Color,
    pub toast_error_modifier: Modifier,

    pub checker_a: Color,
    pub checker_b: Color,
}

impl Theme {
    pub const fn new() -> Self {
        Self {
            image_message_style: Style::new().fg(INK).bold(),

            status_style: Style::new()
                .fg(STATUS_FG)
                .bg(STATUS_BG)
                .add_modifier(Modifier::BOLD),
            status_dim_style: Style::new().fg(STATUS_DIM_FG).bg(STATUS_DIM_BG),
            status_accent_style: Style::new().fg(INK).bg(PRIMARY_HOVER).bold(),

            default_button: ButtonColors {
                idle: Style::new().fg(INK).bg(MUTED).bold(),
                hovered: Style::new().fg(INK).bg(PAPER).bold(),
                active: Style::new().fg(PAPER).bg(MUTED_DARK).bold(),
            },
            primary_button: ButtonColors {
                idle: Style::new().fg(INK).bg(PRIMARY).bold(),
                hovered: Style::new().fg(INK).bg(PRIMARY_HOVER).bold(),
                active: Style::new().fg(PAPER).bg(MUTED_DARK).bold(),
            },
            button_border: BorderType::QuadrantInside,

            input_style: Style::new().fg(INK).bg(MUTED),
            input_border: BorderType::QuadrantInside,

            overlay_style: Style::new().fg(PAPER).bg(SURFACE),
            overlay_border: BorderType::Rounded,

            toast_info_fg: INK,
            toast_info_bg: PAPER,
            toast_info_modifier: Modifier::BOLD,
            toast_error_fg: INK,
            toast_error_bg: DANGER,
            toast_error_modifier: Modifier::BOLD,

            checker_a: CHECKER_A,
            checker_b: CHECKER_B,
        }
    }
}
