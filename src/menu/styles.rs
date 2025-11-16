use std::io::stdout;

use crossterm::{cursor, execute, style::{Print, ResetColor, SetForegroundColor}, terminal};
use inquire::ui::{Color, RenderConfig, StyleSheet, Styled};

use crate::menu::unwrap_io_error;

pub(crate) fn set_inquire_theme() {
    let custom_pink_style = StyleSheet::new().with_fg(Color::LightMagenta);
    let custom_prompt_prefix = Styled::new("?").with_style_sheet(custom_pink_style);
    let custom_answered_prompt_prefix = Styled::new(">").with_style_sheet(custom_pink_style);
    let custom_highlighted_option_prefix = Styled::new(">").with_style_sheet(custom_pink_style);

    let custom_config = RenderConfig::default_colored()
    .with_prompt_prefix(custom_prompt_prefix)
    .with_answered_prompt_prefix(custom_answered_prompt_prefix)
    .with_highlighted_option_prefix(custom_highlighted_option_prefix)
    .with_selected_option(Some(custom_pink_style))
    .with_answer(custom_pink_style);

    inquire::set_global_render_config(custom_config);
}

fn print_pink(text: &str) {
    unwrap_io_error(execute!(
        stdout(),
        SetForegroundColor(crossterm::style::Color::Magenta),
        Print(text),
        ResetColor,
    ));
}

fn clear_previous_line() {
    unwrap_io_error(execute!(
        stdout(),
        cursor::MoveUp(1),
        terminal::Clear(terminal::ClearType::CurrentLine)
    ));
}

pub(crate) fn prompt_password(prompt: &str) -> String {
    print_pink("? ");
    let password = unwrap_io_error(rpassword::prompt_password(prompt));
    clear_previous_line();
    print_pink("> ");
    print!("{}", prompt);
    print_pink("********\n");

    password
}