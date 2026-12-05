mod config;
mod domain;
mod session;
mod theme;
mod ui;

use std::{env, io, path::PathBuf};

use anyhow::{Context, Result, bail};
use crossterm::{
    cursor::Show,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::session::{Command, Session};

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let path = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| "examples/set.yaml".into());
    if args.next().is_some() {
        bail!("usage: battlestations [set.yaml]");
    }
    let set = config::load_set(&path)?;
    run(Session::new(set)).context("running the terminal interface")
}

fn run(mut session: Session) -> Result<()> {
    enable_raw_mode().context("enabling raw terminal mode")?;
    if let Err(error) = execute!(io::stdout(), EnterAlternateScreen) {
        disable_raw_mode().context("restoring terminal after alternate-screen failure")?;
        return Err(error).context("entering alternate screen");
    }
    let result = (|| -> Result<()> {
        let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
        loop {
            terminal.draw(|frame| ui::draw(frame, &mut session))?;
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Release {
                    continue;
                }
                let command = match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
                    KeyCode::Char('j') | KeyCode::Down => Some(Command::NextSong),
                    KeyCode::Char('k') | KeyCode::Up => Some(Command::PreviousSong),
                    KeyCode::Char('h') | KeyCode::Left => Some(Command::PreviousPage),
                    KeyCode::Char('l') | KeyCode::Right => Some(Command::NextPage),
                    KeyCode::Enter if key.kind == KeyEventKind::Press => Some(Command::ToggleCard),
                    KeyCode::PageUp => Some(Command::ScrollUp),
                    KeyCode::PageDown => Some(Command::ScrollDown),
                    _ => None,
                };
                if let Some(command) = command {
                    session.apply(command);
                }
            }
        }
        Ok(())
    })();
    let raw_result = disable_raw_mode();
    let screen_result = execute!(io::stdout(), LeaveAlternateScreen, Show);
    raw_result.context("disabling raw terminal mode")?;
    screen_result.context("leaving alternate screen")?;
    result
}
