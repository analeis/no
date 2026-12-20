mod content;
mod state;

use std::io::{self, Write};

use crossterm::cursor;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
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

        if state.is_filtering() {
            match key.code {
                KeyCode::Enter => state.stop_filter(),
                KeyCode::Esc => state.clear_filter(),
                KeyCode::Backspace => state.pop_query(),
                KeyCode::Char(character) => state.push_query(character),
                _ => {}
            }
            continue;
        }

        match key.code {
            KeyCode::Enter => return Ok(state.selected_index()),
            KeyCode::Up | KeyCode::Char('k') => state.previous(),
            KeyCode::Down | KeyCode::Char('j') => state.next(),
            KeyCode::PageUp => state.page_up(list_height),
            KeyCode::PageDown => state.page_down(list_height),
            KeyCode::Char('/') => state.start_filter(),
            KeyCode::Esc | KeyCode::Char('q') => return Ok(None),
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return Ok(None);
            }
            _ => {}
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
