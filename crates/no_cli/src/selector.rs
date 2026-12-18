use std::io::{self, Write};

use crossterm::cursor;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor};
use crossterm::terminal::{self, Clear, ClearType};
use crossterm::{execute, queue};

use no_core::Correction;

/// Lets the user pick one correction. Returns the index, or `None` on abort.
pub fn choose(corrections: &[Correction]) -> io::Result<Option<usize>> {
    let _guard = RawModeGuard::enter()?;
    let mut selected = 0;
    render(corrections, selected, false)?;

    loop {
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }

        match key.code {
            KeyCode::Enter => return Ok(Some(selected)),
            KeyCode::Up | KeyCode::Char('k') => {
                selected = selected
                    .checked_sub(1)
                    .unwrap_or(corrections.len().saturating_sub(1));
            }
            KeyCode::Down | KeyCode::Char('j') => {
                selected = (selected + 1) % corrections.len();
            }
            KeyCode::Esc | KeyCode::Char('q') => return Ok(None),
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return Ok(None);
            }
            _ => continue,
        }

        render(corrections, selected, true)?;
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

fn render(corrections: &[Correction], selected: usize, redraw: bool) -> io::Result<()> {
    let mut stderr = io::stderr();
    if redraw {
        queue!(
            stderr,
            cursor::MoveUp(u16::try_from(corrections.len()).unwrap_or(u16::MAX))
        )?;
    }

    for (index, correction) in corrections.iter().enumerate() {
        queue!(stderr, Clear(ClearType::CurrentLine))?;
        if index == selected {
            queue!(
                stderr,
                SetAttribute(Attribute::Bold),
                SetForegroundColor(Color::Green),
                Print(format!("> {}", correction.script)),
                ResetColor
            )?;
        } else {
            queue!(stderr, Print(format!("  {}", correction.script)))?;
        }
        queue!(stderr, Print("\r\n"))?;
    }

    stderr.flush()
}
