use std::io::{self, Write, stdout};
use std::time::{Duration, Instant};
use arboard::Clipboard;
use crossterm::cursor::{Hide, Show};
use crossterm::event::{Event, KeyCode, KeyModifiers};
use crossterm::style::{Attribute, Print, ResetColor, SetAttribute, SetForegroundColor};
use crossterm::{execute, cursor, event, terminal};
use crossterm::terminal::{ClearType, enable_raw_mode, disable_raw_mode};
use harrys_password_manager_core::types::PasswordGeneratorOptions;

use crate::errors::define_unwrap_function;
use crate::menu::unwrap_io_error;

define_unwrap_function!(
    unwrap_arboard_error,
    arboard::Error,
    "An error occured when interacting with the clipboard"
);

// struct TerminalGuard;

// impl Drop for TerminalGuard {
//     fn drop(&mut self) {
//         let _ = disable_raw_mode();
//         let _ = io::stdout().flush();
//         let _ = execute!(io::stdout(), Show, crossterm::cursor::MoveToNextLine(1), Print('\n'));
//     }
// }

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = io::stdout().flush();
        let _ = execute!(io::stdout(), Show);
    }
}

fn print_regular(text: &str) {
    unwrap_io_error(execute!(
        stdout(),
        Print(text),
    ));
}

fn print_bold(text: &str) {
    unwrap_io_error(execute!(
        stdout(),
        SetAttribute(Attribute::Bold),
        Print(text),
        SetAttribute(Attribute::NormalIntensity),
    ));
}

fn print_pink(text: &str) {
    unwrap_io_error(execute!(
        stdout(),
        SetForegroundColor(crossterm::style::Color::Magenta),
        Print(text),
        ResetColor,
    ));
}

fn print_cyan(text: &str) {
    unwrap_io_error(execute!(
        stdout(),
        SetForegroundColor(crossterm::style::Color::Cyan),
        Print(text),
        ResetColor,
    ));
}

fn use_underline() {
    unwrap_io_error(execute!(
        stdout(),
        SetAttribute(Attribute::Underlined),
    ));
}

fn reset_underline() {
    unwrap_io_error(execute!(
        stdout(),
        SetAttribute(Attribute::NoUnderline),
    ));
}

// [v: view, c: copied!, q: quit]
fn print_interactive_bar(show_password: bool, copied: bool) {
    unwrap_io_error(execute!(
        stdout(),
        SetForegroundColor(crossterm::style::Color::Magenta),
    ));
    print_regular("[");
    if show_password {
        print_bold("h");
        print_regular(": hide, ");
    } else {
        print_bold("v");
        print_regular(": view, ");
    }
    print_bold("c");
    if copied {
        print_regular(": copied!, ");
    } else {
        print_regular(": copy, ");
    }
    print_bold("q");
    print_regular(": quit]");
    unwrap_io_error(execute!(
        stdout(),
        ResetColor,
    ));
}

const ASTERISKS: &str = "********";

pub(crate) fn display_password_interactive(password: &str) {
    let _guard = TerminalGuard;
    let mut show_password = false;
    let mut copied = false;
    let mut last_copied = Instant::now();

    // Print two lines for the password entry to go (second line is the current cursor line)
    println!();

    let mut stdout = io::stdout();

    unwrap_io_error(execute!(stdout, cursor::MoveUp(1)));

    // Enable raw mode and hide cursor
    unwrap_io_error(enable_raw_mode());
    unwrap_io_error(execute!(stdout, Hide));

    loop {
        // Save current cursor position
        unwrap_io_error(execute!(stdout, crossterm::cursor::SavePosition));

        // Clear two lines at the current position
        unwrap_io_error(execute!(
            stdout,
            terminal::Clear(ClearType::CurrentLine),
            Print(if show_password { password } else { ASTERISKS }),
            crossterm::cursor::MoveToNextLine(1),
            terminal::Clear(ClearType::CurrentLine),
        ));
        print_interactive_bar(show_password, copied);

        unwrap_io_error(stdout.flush());

        // Reset "copied" after 1.5s
        if copied && last_copied.elapsed() > Duration::from_secs_f32(1.5) {
            copied = false;
        }

        // Restore cursor position (so the next redraw happens in place)
        unwrap_io_error(execute!(stdout, crossterm::cursor::RestorePosition));

        // Handle key input
        if unwrap_io_error(event::poll(Duration::from_millis(150))) {
            if let Event::Key(key) = unwrap_io_error(event::read()) {
                match (key.code, key.modifiers) {
                    (KeyCode::Char('c'), KeyModifiers::CONTROL) => std::process::exit(0), // Ctrl+C
                    (KeyCode::Char('v'), _) => show_password = !show_password,
                    (KeyCode::Char('h'), _) if show_password => show_password = false,
                    (KeyCode::Char('c'), _) => {
                        let mut clipboard = unwrap_arboard_error(Clipboard::new());
                        unwrap_arboard_error(clipboard.set_text(password));
                        copied = true;
                        last_copied = Instant::now();
                    }
                    (KeyCode::Char('q'), _) => break,
                    _ => {}
                }
            }
        }
    }

    unwrap_io_error(execute!(
        stdout,
        cursor::MoveToNextLine(1),
    ));
}

#[derive(PartialEq)]
enum SelectedPasswordOption {
    Length,
    Upper,
    Lower,
    Numbers,
    Symbols
}

macro_rules! underline_if_selected {
    ($selected_option:expr, $variant:expr, $perform_underline:expr, $body:block) => {{
        if $selected_option == $variant && $perform_underline {
            use_underline();
        }
        $body
        if $selected_option == $variant && $perform_underline {
            reset_underline();
        }
    }};
}

fn get_option_length(option: &SelectedPasswordOption, include: &bool, min_val: &u32) -> usize {
    let text_length = match *option {
        SelectedPasswordOption::Upper => 12, // (uppercase: + , )
        SelectedPasswordOption::Lower => 12, // (lowercase: + , )
        SelectedPasswordOption::Numbers => 10, // (numbers: + , )
        SelectedPasswordOption::Symbols => 8, // (symbols:)
        _ => 0
    };
    let num_length = if *include { min_val.to_string().len() } else { 1 };
    // text_length + 1 space + 4 ([, ]) + 1 (y / n) + num_length
    return text_length + num_length + 6;
}

// Returns 1 if another line had to be added or 0 if no line had to be added
fn print_option_wrap(options_bar_length: &mut u16, option: &SelectedPasswordOption, selected_option: &SelectedPasswordOption, text: &str, include: &bool, min_val: &u32, perform_underline: bool) {
    let (width, _) = unwrap_io_error(terminal::size());
    let (column, _) = unwrap_io_error(cursor::position());

    let option_length = get_option_length(option, include, min_val) as u16;
    if option_length + column > width && column != 0 {
        *options_bar_length += 1;
        unwrap_io_error(execute!(
            stdout(),
            Print("\r\n"),
            cursor::MoveToColumn(0),
            terminal::Clear(ClearType::CurrentLine),
        ));
    }
    print_regular(&format!("{}: ", text));
    underline_if_selected!(*selected_option, *option, perform_underline, {
        if *include {
            print_pink(&format!("[y, {}]", min_val));
        } else {
            print_pink("[n, -]");
        }
    });
    if *option != SelectedPasswordOption::Symbols {
        print_regular(", ");
    }
}

// length: [-], uppercase: [y, -], lowercase: [y, -], numbers: [y, 1], symbols: [y, 2]
fn print_options_bar(
    length: &u32,
    include_upper: &bool,
    min_upper: &u32,
    include_lower: &bool,
    min_lower: &u32,
    include_numbers: &bool,
    min_numbers: &u32,
    include_symbols: &bool,
    min_symbols: &u32,
    selected_option: &SelectedPasswordOption,
    perform_underline: bool
) -> u16 {
    unwrap_io_error(execute!(
        stdout(),
        cursor::MoveToColumn(0),
        terminal::Clear(ClearType::CurrentLine),
    ));

    let mut options_bar_length = 1;
    print_regular("length: ");
    underline_if_selected!(*selected_option, SelectedPasswordOption::Length, perform_underline, {
        if *length == 0 {
            print_pink("[-]");
        } else {
            print_pink(&format!("[{}]", length));
        }
    });
    print_regular(", ");
    print_option_wrap(&mut options_bar_length, &SelectedPasswordOption::Upper, selected_option, "uppercase", include_upper, min_upper, perform_underline);
    print_option_wrap(&mut options_bar_length, &SelectedPasswordOption::Lower, selected_option, "lowercase", include_lower, min_lower, perform_underline);
    print_option_wrap(&mut options_bar_length, &SelectedPasswordOption::Numbers, selected_option, "numbers", include_numbers, min_numbers, perform_underline);
    print_option_wrap(&mut options_bar_length, &SelectedPasswordOption::Symbols, selected_option, "symbols", include_symbols, min_symbols, perform_underline);

    unwrap_io_error(execute!(
        stdout(),
        Print("\r\n"),
        terminal::Clear(ClearType::CurrentLine),
    ));

    options_bar_length
}

fn select_next(selected_option: &mut SelectedPasswordOption) {
    if *selected_option == SelectedPasswordOption::Length {
        *selected_option = SelectedPasswordOption::Upper;
    } else if *selected_option == SelectedPasswordOption::Upper {
        *selected_option = SelectedPasswordOption::Lower;
    } else if *selected_option == SelectedPasswordOption::Lower {
        *selected_option = SelectedPasswordOption::Numbers;
    } else if *selected_option == SelectedPasswordOption::Numbers {
        *selected_option = SelectedPasswordOption::Symbols;
    }
}

fn select_previous(selected_option: &mut SelectedPasswordOption) {
    if *selected_option == SelectedPasswordOption::Upper {
        *selected_option = SelectedPasswordOption::Length;
    } else if *selected_option == SelectedPasswordOption::Lower {
        *selected_option = SelectedPasswordOption::Upper;
    } else if *selected_option == SelectedPasswordOption::Numbers {
        *selected_option = SelectedPasswordOption::Lower;
    } else if *selected_option == SelectedPasswordOption::Symbols {
        *selected_option = SelectedPasswordOption::Numbers;
    }
}

fn enable_password_option(
    selected_option: &SelectedPasswordOption,
    include_upper: &mut bool,
    include_lower: &mut bool,
    include_numbers: &mut bool,
    include_symbols: &mut bool,
) {
    if *selected_option == SelectedPasswordOption::Upper {
        *include_upper = true;
    } else if *selected_option == SelectedPasswordOption::Lower {
        *include_lower = true;
    } else if *selected_option == SelectedPasswordOption::Numbers {
        *include_numbers = true;
    } else if *selected_option == SelectedPasswordOption::Symbols {
        *include_symbols = true;
    }
}

fn disable_password_option(
    selected_option: &SelectedPasswordOption,
    include_upper: &mut bool,
    include_lower: &mut bool,
    include_numbers: &mut bool,
    include_symbols: &mut bool,
) {
    if *selected_option == SelectedPasswordOption::Upper {
        *include_upper = false;
    } else if *selected_option == SelectedPasswordOption::Lower {
        *include_lower = false;
    } else if *selected_option == SelectedPasswordOption::Numbers {
        *include_numbers = false;
    } else if *selected_option == SelectedPasswordOption::Symbols {
        *include_symbols = false;
    }
}

fn add_digit(number: &mut u32, digit: &u32) {
    if let Some(new_value) = number
        .checked_mul(10)
        .and_then(|n| n.checked_add(*digit))
    {
        *number = new_value;
    }
}

fn add_digit_to_option(
    selected_option: &SelectedPasswordOption,
    digit: &mut u32,
    length: &mut u32,
    include_upper: &bool,
    min_upper: &mut u32,
    include_lower: &bool,
    min_lower: &mut u32,
    include_numbers: &bool,
    min_numbers: &mut u32,
    include_symbols: &bool,
    min_symbols: &mut u32
) {
    if *selected_option == SelectedPasswordOption::Length {
        add_digit(length, digit);
    } else if *selected_option == SelectedPasswordOption::Upper && *include_upper {
        add_digit(min_upper, digit);
    } else if *selected_option == SelectedPasswordOption::Lower && *include_lower {
        add_digit(min_lower, digit);
    } else if *selected_option == SelectedPasswordOption::Numbers && *include_numbers {
        add_digit(min_numbers, digit);
    } else if *selected_option == SelectedPasswordOption::Symbols && *include_symbols {
        add_digit(min_symbols, digit);
    }
}

fn remove_digit(number: &mut u32) {
    *number = *number / 10;
}

fn remove_digit_from_option(
    selected_option: &SelectedPasswordOption,
    length: &mut u32,
    include_upper: &bool,
    min_upper: &mut u32,
    include_lower: &bool,
    min_lower: &mut u32,
    include_numbers: &bool,
    min_numbers: &mut u32,
    include_symbols: &bool,
    min_symbols: &mut u32
) {
    if *selected_option == SelectedPasswordOption::Length {
        remove_digit(length);
    } else if *selected_option == SelectedPasswordOption::Upper && *include_upper {
        remove_digit(min_upper);
    } else if *selected_option == SelectedPasswordOption::Lower && *include_lower {
        remove_digit(min_lower);
    } else if *selected_option == SelectedPasswordOption::Numbers && *include_numbers {
        remove_digit(min_numbers);
    } else if *selected_option == SelectedPasswordOption::Symbols && *include_symbols {
        remove_digit(min_symbols);
    }
}

pub(crate) fn display_password_options() -> PasswordGeneratorOptions {
    let _guard = TerminalGuard;
    // Used to reset the terminal state when a user presses Esc
    let mut soft_exit = false;
    let mut length: u32 = 16;
    let mut include_upper: bool = true;
    let mut min_upper: u32 = 1;
    let mut include_lower: bool = true;
    let mut min_lower: u32 = 1;
    let mut include_numbers: bool = true;
    let mut min_numbers: u32 = 1;
    let mut include_symbols: bool = true;
    let mut min_symbols: u32 = 1;
    let mut selected_option: SelectedPasswordOption = SelectedPasswordOption::Length;

    print_pink("? ");
    println!("Select password generation options:");
    // Password generation options is on current line, next line is keyboard instructions
    println!();

    let mut stdout = io::stdout();

    unwrap_io_error(execute!(stdout, cursor::MoveUp(1)));

    // Enable raw mode and hide cursor
    unwrap_io_error(enable_raw_mode());
    unwrap_io_error(execute!(stdout, Hide));

    loop {
        // Print options bar and instructions
        let options_bar_length = print_options_bar(
            &length,
            &include_upper,
            &min_upper,
            &include_lower,
            &min_lower,
            &include_numbers,
            &min_numbers,
            &include_symbols,
            &min_symbols,
            &selected_option,
            true,
        );
        print_cyan("[←→ to move, y/n to select, type to set min, enter to submit]");

        unwrap_io_error(stdout.flush());

        // Restore cursor position (so the next redraw happens in place)
        unwrap_io_error(execute!(stdout, cursor::MoveUp(options_bar_length)));

        // Handle key input
        if unwrap_io_error(event::poll(Duration::from_millis(150))) {
            if let Event::Key(key) = unwrap_io_error(event::read()) {
                match (key.code, key.modifiers) {
                    (KeyCode::Char('c'), KeyModifiers::CONTROL) => std::process::exit(0), // Ctrl+C
                    (KeyCode::Right, _) => {
                        select_next(&mut selected_option);
                    }
                    (KeyCode::Left, _) => {
                        select_previous(&mut selected_option);
                    }
                    (KeyCode::Char('y'), _) => {
                        enable_password_option(&selected_option, &mut include_upper, &mut include_lower, &mut include_numbers, &mut include_symbols);
                    },
                    (KeyCode::Char('n'), _) => {
                        disable_password_option(&selected_option, &mut include_upper, &mut include_lower, &mut include_numbers, &mut include_symbols);
                    },
                    (KeyCode::Char(c), _) if c.is_ascii_digit() => {
                        add_digit_to_option(&selected_option, &mut c.to_digit(10).unwrap(), &mut length, &include_upper, &mut min_upper, &include_lower, &mut min_lower, &include_numbers, &mut min_numbers, &include_symbols, &mut min_symbols);
                    }
                    (KeyCode::Backspace, _) => {
                        remove_digit_from_option(&selected_option, &mut length, &include_upper, &mut min_upper, &include_lower, &mut min_lower, &include_numbers, &mut min_numbers, &include_symbols, &mut min_symbols);
                    }
                    (KeyCode::Enter, _) => break,
                    (KeyCode::Esc, _) => {
                        soft_exit = true;
                        break;
                    }
                    _ => {}
                }
            }
        }
    }

    unwrap_io_error(execute!(
        stdout,
        cursor::MoveToColumn(0),
        cursor::MoveUp(1),
        terminal::Clear(ClearType::CurrentLine)
    ));
    print_pink("> ");
    println!("Select password generation options:");
    print_options_bar(
        &length,
        &include_upper,
        &min_upper,
        &include_lower,
        &min_lower,
        &include_numbers,
        &min_numbers,
        &include_symbols,
        &min_symbols,
        &selected_option,
        false,
    );
    if soft_exit {
        std::process::exit(0);
    }

    PasswordGeneratorOptions {
        length: Some(length.try_into().unwrap()),
        include_numbers: Some(include_numbers),
        include_uppercase: Some(include_upper),
        include_lowercase: Some(include_lower),
        include_symbols: Some(include_symbols),
        min_numbers: Some(min_numbers.try_into().unwrap()),
        min_uppercase: Some(min_upper.try_into().unwrap()),
        min_lowercase: Some(min_lower.try_into().unwrap()),
        min_symbols: Some(min_symbols.try_into().unwrap())
    }
}
