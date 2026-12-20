mod content;
mod state;

use std::io::{self, Write};

use crossterm::cursor;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor};
use crossterm::terminal::{self, Clear, ClearType};
use crossterm::{execute, queue};

use no_core::Correction;

use content::{Line, Style};
use state::SelectorState;

/// Lets the user pick one correction. Returns the index, or `None` on abort.
pub fn choose(script: &str, corrections: &[Correction]) -> io::Result<Option<usize>> {
    if corrections.is_empty() {
        return Ok(None);
    }

    let _guard = RawModeGuard::enter()?;
    let mut state = SelectorState::new(corrections);
    let mut drawn = 0;

    loop {
        let list_height = terminal::size().map_or(20, |(_, height)| {
            usize::from(height).saturating_sub(4).max(1)
        });
        drawn = paint(&content::build_lines(&state, script, list_height), drawn)?;

        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }

        match action_for(key, state.is_filtering()) {
            Action::FilterAccept => state.stop_filter(),
            Action::FilterClear => state.clear_filter(),
            Action::FilterBackspace => state.pop_query(),
            Action::FilterPush(character) => state.push_query(character),
            Action::Select => return Ok(state.selected_index()),
            Action::Previous => state.previous(),
            Action::Next => state.next(),
            Action::PageUp => state.page_up(list_height),
            Action::PageDown => state.page_down(list_height),
            Action::StartFilter => state.start_filter(),
            Action::Abort => return Ok(None),
            Action::None => {}
        }
    }
}

struct RawModeGuard;

impl RawModeGuard {
    fn enter() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        if let Err(error) = execute!(io::stderr(), cursor::Hide) {
            let _ = terminal::disable_raw_mode();
            return Err(error);
        }
        Ok(Self)
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = execute!(io::stderr(), cursor::Show);
        let _ = terminal::disable_raw_mode();
    }
}

fn paint(lines: &[Line], drawn: usize) -> io::Result<usize> {
    let mut out = io::stderr();
    if drawn > 0 {
        queue!(
            out,
            cursor::MoveUp(u16::try_from(drawn).unwrap_or(u16::MAX))
        )?;
    }

    for line in lines {
        queue!(out, Clear(ClearType::CurrentLine))?;
        for span in &line.spans {
            queue!(out, SetAttribute(Attribute::Reset))?;
            if line.bold {
                queue!(out, SetAttribute(Attribute::Bold))?;
            }
            match span.style {
                Style::Plain => {}
                Style::Dim => queue!(out, SetAttribute(Attribute::Dim))?,
                Style::Accent => queue!(out, SetForegroundColor(Color::Green))?,
            }
            queue!(
                out,
                Print(&span.text),
                ResetColor,
                SetAttribute(Attribute::Reset)
            )?;
        }
        queue!(out, Print("\r\n"))?;
    }

    for _ in lines.len()..drawn {
        queue!(out, Clear(ClearType::CurrentLine), Print("\r\n"))?;
    }

    out.flush()?;
    Ok(lines.len())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Select,
    Abort,
    Previous,
    Next,
    PageUp,
    PageDown,
    StartFilter,
    FilterAccept,
    FilterClear,
    FilterBackspace,
    FilterPush(char),
    None,
}

const fn action_for(key: KeyEvent, filtering: bool) -> Action {
    if filtering {
        return match key.code {
            KeyCode::Enter => Action::FilterAccept,
            KeyCode::Esc => Action::FilterClear,
            KeyCode::Backspace => Action::FilterBackspace,
            KeyCode::Char(character) => Action::FilterPush(character),
            _ => Action::None,
        };
    }

    match key.code {
        KeyCode::Enter => Action::Select,
        KeyCode::Up | KeyCode::Char('k') => Action::Previous,
        KeyCode::Down | KeyCode::Char('j') => Action::Next,
        KeyCode::PageUp => Action::PageUp,
        KeyCode::PageDown => Action::PageDown,
        KeyCode::Char('/') => Action::StartFilter,
        KeyCode::Esc | KeyCode::Char('q') => Action::Abort,
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Abort,
        _ => Action::None,
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::{Action, action_for};

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn maps_navigation_keys() {
        assert_eq!(action_for(key(KeyCode::Enter), false), Action::Select);
        assert_eq!(action_for(key(KeyCode::Up), false), Action::Previous);
        assert_eq!(action_for(key(KeyCode::Char('k')), false), Action::Previous);
        assert_eq!(action_for(key(KeyCode::Down), false), Action::Next);
        assert_eq!(action_for(key(KeyCode::Char('j')), false), Action::Next);
        assert_eq!(action_for(key(KeyCode::PageUp), false), Action::PageUp);
        assert_eq!(action_for(key(KeyCode::PageDown), false), Action::PageDown);
        assert_eq!(
            action_for(key(KeyCode::Char('/')), false),
            Action::StartFilter
        );
        assert_eq!(action_for(key(KeyCode::Esc), false), Action::Abort);
        assert_eq!(action_for(key(KeyCode::Char('q')), false), Action::Abort);
        assert_eq!(action_for(key(KeyCode::Char('x')), false), Action::None);
    }

    #[test]
    fn ctrl_c_aborts() {
        assert_eq!(
            action_for(
                KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
                false
            ),
            Action::Abort
        );
        assert_eq!(
            action_for(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE), false),
            Action::None
        );
    }

    #[test]
    fn maps_filter_keys() {
        assert_eq!(action_for(key(KeyCode::Enter), true), Action::FilterAccept);
        assert_eq!(action_for(key(KeyCode::Esc), true), Action::FilterClear);
        assert_eq!(
            action_for(key(KeyCode::Backspace), true),
            Action::FilterBackspace
        );
        assert_eq!(
            action_for(key(KeyCode::Char('g')), true),
            Action::FilterPush('g')
        );
        assert_eq!(action_for(key(KeyCode::Down), true), Action::None);
    }
}
