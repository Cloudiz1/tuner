use crate::event::{AppEvent, Event, EventHandler, Focus};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    layout::{
        Direction,
        Layout, 
        Alignment,
        Constraint
    },
    widgets::{
        Block,
        Paragraph,
        List
    },
    style::{
        Style,
        Color
    },
    DefaultTerminal,
    Frame
};


/// Application.
#[derive(Debug)]
pub struct App {
    pub running: bool,
    pub focus: Focus,
    pub events: EventHandler,
}

impl Default for App {
    fn default() -> Self {
        Self {
            running: true,
            focus: Focus::default(),
            events: EventHandler::new(),
        }
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Run the application's main loop.
    pub async fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            // terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
            terminal.draw(|frame| self.draw(frame))?;
            match self.events.next().await? {
                Event::Tick => self.tick(),
                Event::Crossterm(event) => match event {
                    crossterm::event::Event::Key(key_event)
                        if key_event.kind == crossterm::event::KeyEventKind::Press => {
                            self.handle_key_events(key_event)?
                        }
                    _ => {}
                },
                Event::App(app_event) => match app_event {
                    AppEvent::Quit => self.quit(),
                },
            }
        }
        Ok(())
    }

    fn get_focused(&self, focus: Focus) -> Style {
        if std::mem::discriminant(&self.focus) == std::mem::discriminant(&focus) {
            return Style::default().fg(Color::LightBlue);
        } else {
            return Style::default().fg(Color::White);
        }
    }

    fn draw(&self, frame: &mut Frame<'_>) {
        let [left, right] = Layout::horizontal(Constraint::from_percentages([15, 85])).areas(frame.area());
        let [top_left, top_right] = Layout::vertical(Constraint::from_percentages([15, 85])).areas(left);

        let main = Block::bordered()
            .style(self.get_focused(Focus::Main));

        let playlists_block = Block::bordered()
            .title("playlists")
            .style(self.get_focused(Focus::Playlists));

        let import_block = Block::bordered()
            .style(self.get_focused(Focus::Import));

        let import = Paragraph::new("Import playlists")
            .block(import_block);

        let playlists = List::new(vec!["foo", "bar", "baz"])
            .block(playlists_block);

        frame.render_widget(main, right);
        frame.render_widget(import, top_left);
        frame.render_widget(playlists, top_right);
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_events(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match (key_event.code, &self.focus) {
            (KeyCode::Char('w') | KeyCode::Up, Focus::Playlists) => {
                self.focus = Focus::Import;
            }
            (KeyCode::Char('s') | KeyCode::Down, Focus::Import | Focus::Main) => {
                self.focus = Focus::Playlists;
            }
            (KeyCode::Char('a') | KeyCode::Left, Focus::Main) => {
                self.focus = Focus::Import;
            }
            (KeyCode::Char('d') | KeyCode::Right, _) => {
                self.focus = Focus::Main;
            }
            _ => {}
        }

        match key_event.code {
            // KeyCode::Esc | KeyCode::Char('q') => self.events.send(AppEvent::Quit),
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                self.events.send(AppEvent::Quit)
            }

            // Other handlers you could add here.
            _ => {}
        }
        Ok(())
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application with any logic that
    /// needs to be updated at a fixed frame rate. E.g. polling a server, updating an animation.
    pub fn tick(&self) {}

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }
}
