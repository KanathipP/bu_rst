use std::io::stdout;

use anyhow::Result;

use ratatui::{
    Terminal,
    crossterm::{
        event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
        execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    },
    prelude::CrosstermBackend,
    widgets::{Block, Borders},
};
use tui_textarea::TextArea;

struct App<'a> {
    textarea: TextArea<'a>,
    should_quit: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;

    let mut textarea = TextArea::default();
    textarea.set_placeholder_text("Enter URL here...");
    textarea.set_block(
        Block::default()
            .borders(Borders::ALL)
            .title(" bU:RST Input"),
    );

    let mut app = App {
        textarea,
        should_quit: false,
    };

    loop {
        terminal.draw(|f| f.render_widget(&app.textarea, f.size()))?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match key.code {
                KeyCode::Esc => {
                    app.should_quit = true;
                }
                KeyCode::Char('c') if key.modifiers == KeyModifiers::CONTROL => {
                    app.should_quit = true;
                }
                _ => {
                    app.textarea.input(key);
                }
            }
        }

        if app.should_quit {
            break;
        }
    }

    disable_raw_mode()?;
    execute!(std::io::stdout(), LeaveAlternateScreen)?;

    Ok(())
}
