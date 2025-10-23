use super::{
    local_fs::LocalFs,
    status_line::StatefulList,
    todo::{self, Status},
};

use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    prelude::*,
    style::palette::tailwind,
    symbols::border,
    widgets::{block::title, *},
};
use tui_textarea::{Input, Key, TextArea};

const SELECTED_STYLE_LEFT_FG: Color = tailwind::ORANGE.c300;
const SELECTED_STYLE_RIGHT_FG: Color = tailwind::GREEN.c300;
const TEXT_COLOR: Color = tailwind::SLATE.c200;

pub struct App {
    pub left_items: LocalFs,
    pub righ_item: LocalFs,
    pub error_msg: String,
    pub error_popup: bool,
    pub input_popup: bool,
    pub input_text: TextArea<'static>,
}

impl App {
    pub fn new() -> App {
        App {
            left_items: LocalFs::default(false),
            righ_item: LocalFs::default(true),
            error_msg: String::default(),
            error_popup: false,
            input_popup: false,
            input_text: TextArea::default(),
        }
    }

    fn side(&mut self) -> &mut LocalFs {
        if self.left_items.active {
            &mut self.left_items
        } else {
            &mut self.righ_item
        }
    }

    fn enter(&mut self) {
        if self.input_popup {
            self.input_popup = false;
            self.disable();
            let name = self.input_text.clone().lines().concat();
            self.left_items.create_dir(name);


        }

        if let Some(i) = self.side().state.selected() {
            match self.side().cd(i) {
                Err(e) => {
                    self.error_msg = e.to_string();
                    self.error_popup = true;
                    self.left_items.lock();
                    self.righ_item.lock();
                }
                _ => {}
            };
        }
    }

    fn swap(&mut self) {
        match self.left_items.active {
            true => {
                self.left_items.active = false;
                self.righ_item.active = true;
                self.righ_item.state.select(self.righ_item.state.selected());
            }
            false => {
                self.righ_item.active = false;
                self.left_items.active = true;
                self.left_items
                    .state
                    .select(self.left_items.state.selected());
            }
        }
    }

    fn disable(&mut self) {
        self.error_popup = false;
        self.input_popup = false;
        self.error_msg = String::default();
        self.left_items.lock_selected = false;
        self.righ_item.lock_selected = false;
    }

    fn new_dir(&mut self) {
        self.input_popup = true;
        self.left_items.lock();
        self.righ_item.lock();


    }
}

impl App {
    pub fn run(&mut self, mut terminal: Terminal<impl Backend>) -> io::Result<()> {
        loop {
            self.draw(&mut terminal)?;

            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    use KeyCode::*;
                    match key.code {
                        Char('q') => return Ok(()),
                        Esc => self.disable(),
                        Down => self.side().next(),
                        Up => self.side().previous(),
                        Tab | Left | Right => self.swap(),
                        Enter => self.enter(),
                        Char(f) if !self.input_popup => self.side().verbose_match(f),
                        Char(f) if self.input_popup => {
                            self.input_text.input(Event::Key(key));
                        },
                        F(3) => self.new_dir(),
                        _ => {}
                    }
                }
            }
        }
    }

    fn draw(&mut self, terminal: &mut Terminal<impl Backend>) -> io::Result<()> {
        terminal.draw(|f| f.render_widget(self, f.size()))?;
        Ok(())
    }
}

impl Widget for &mut App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let vertical = Layout::vertical([Constraint::Min(0), Constraint::Length(2)]);
        let [rest_area, footer_area] = vertical.areas(area);
        let vertical = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]);
        let [left_item_list_area, right_item_list_area] = vertical.areas(rest_area);
        self.render_left(left_item_list_area, buf);
        self.render_right(right_item_list_area, buf);
        self.render_footer(footer_area, buf);

        if self.error_popup {
            self.render_popup_error(area, buf);
        }

        if self.input_popup {
            self.render_popup_input(area, buf)
        }
    }
}

impl App {
    fn render_left(&mut self, area: Rect, buf: &mut Buffer) {
        let outer_block = Block::bordered()
            .border_set(border::ROUNDED)
            .title(self.left_items.path.to_string())
            .title_alignment(Alignment::Center);

        let inner_block = Block::default().borders(Borders::NONE);
        let outer_area = area;
        let inner_area = outer_block.inner(outer_area);
        outer_block.render(outer_area, buf);

        let left_items: Vec<ListItem> = self
            .left_items
            .file_vec
            .iter()
            .map(|item| item.to_list_item(inner_area.width))
            .collect();

        let mut left_items = List::new(left_items).block(inner_block);

        if self.left_items.active {
            left_items = left_items
                .highlight_style(
                    Style::default()
                        .add_modifier(Modifier::BOLD)
                        .add_modifier(Modifier::REVERSED)
                        .fg(SELECTED_STYLE_LEFT_FG),
                )
                // .highlight_symbol("")
                .highlight_spacing(HighlightSpacing::Always);
        }

        StatefulWidget::render(left_items, inner_area, buf, &mut self.left_items.state);
    }

    fn render_right(&mut self, area: Rect, buf: &mut Buffer) {
        let outer_block = Block::bordered()
            .border_set(border::ROUNDED)
            .title(self.righ_item.path.to_string())
            .title_alignment(Alignment::Center);

        let inner_block = Block::default().borders(Borders::NONE);
        let outer_area = area;
        let inner_area = outer_block.inner(outer_area);
        outer_block.render(outer_area, buf);

        let left_items: Vec<ListItem> = self
            .righ_item
            .file_vec
            .iter()
            .map(|item| item.to_list_item(inner_area.width))
            .collect();

        let mut left_items = List::new(left_items).block(inner_block);

        if self.righ_item.active {
            left_items = left_items
                .highlight_style(
                    Style::default()
                        .add_modifier(Modifier::BOLD)
                        .add_modifier(Modifier::REVERSED)
                        .fg(SELECTED_STYLE_RIGHT_FG),
                )
                // .highlight_symbol("")
                .highlight_spacing(HighlightSpacing::Always);
        }

        StatefulWidget::render(left_items, inner_area, buf, &mut self.righ_item.state);
    }

    // fn render_info(&self, area: Rect, buf: &mut Buffer) {
    //     // We get the info depending on the item's state.
    //     let info = if let Some(i) = self.left_items.state.selected() {
    //         match self.left_items.left_items[i].status {
    //             Status::Completed => "✓ DONE: ".to_string() + self.left_items.left_items[i].info,
    //             Status::Todo => "TODO: ".to_string() + self.left_items.left_items[i].info,
    //         }
    //     } else {
    //         "Nothing to see here...".to_string()
    //     };

    //     // We show the list item's info under the list in this paragraph
    //     let outer_info_block = Block::bordered()
    //         .border_set(border::ROUNDED)
    //         // .fg(TEXT_COLOR)
    //         // .bg(TODO_HEADER_BG)
    //         .title("TODO Info")
    //         .title_alignment(Alignment::Center);

    //     let inner_info_block = Block::default()
    //         .borders(Borders::NONE)
    //         // .bg(NORMAL_ROW_COLOR)
    //         .padding(Padding::horizontal(1));

    //     // This is a similar process to what we did for list. outer_info_area will be used for
    //     // header inner_info_area will be used for the list info.
    //     let outer_info_area = area;
    //     let inner_info_area = outer_info_block.inner(outer_info_area);

    //     // We can render the header. Inner info will be rendered later
    //     outer_info_block.render(outer_info_area, buf);

    //     let info_paragraph = Paragraph::new(info)
    //         .block(inner_info_block)
    //         .fg(TEXT_COLOR)
    //         .wrap(Wrap { trim: false });

    //     // We can now render the item info
    //     info_paragraph.render(inner_info_area, buf);
    // }

    fn render_footer(&self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(
            "\nUse ↓↑ to move, ← to unselect, → to change status, g/G to go top/bottom.",
        )
        .centered()
        .render(area, buf);
    }

    fn render_popup_error(&mut self, area: Rect, buf: &mut Buffer) {
        let popup_layout = Layout::vertical([
            Constraint::Percentage(45),
            Constraint::Percentage(10),
            Constraint::Percentage(45),
        ])
        .split(area);

        let layout = Layout::horizontal([
            Constraint::Percentage(35),
            Constraint::Percentage(30),
            Constraint::Percentage(35),
        ])
        .split(popup_layout[1])[1];

        // let block = Block::default().title("Popup").borders(Borders::ALL);
        let block = Block::bordered()
            .border_set(border::ROUNDED)
            .title("ERROR")
            .title_alignment(Alignment::Center);

        // let paragraph = Paragraph::new("The text")
        //     .centered()
        //     .wrap(Wrap { trim: true });

        let err_msg = format!("\n{}", self.error_msg);

        let lines = vec![
            Line::raw("\n"),
            Line::raw(err_msg),
            Line::default(),
            Line::from_iter([
                "Press".into(),
                Span::styled(" <ESC> ", Color::Red),
                "to exit".into(),
            ]),
        ];

        Clear.render(layout, buf);
        block.render(layout, buf);
        Paragraph::new(lines).centered().render(layout, buf);
    }

    fn render_popup_input(&mut self, area: Rect, buf: &mut Buffer) {
        let rect_width = 40;
        let rect_height = 3;
        let x = (area.width - rect_width) / 2;
        let y = (area.height - rect_height) / 2;

        let centered_area = Rect {
            x,
            y,
            width: rect_width,
            height: rect_height,
        };


        self.input_text.set_block(
            Block::default()
                .borders(Borders::ALL)
                .border_set(border::ROUNDED)
                .border_style(Style::default().fg(Color::LightBlue))
                .title("Crossterm Popup Example"),
        );

        // textarea.set_style(Style::default().fg(Color::Yellow));
        // textarea.set_placeholder_style(Style::default());
        // textarea.set_placeholder_text("prompt message");

        Clear.render(centered_area, buf);
        self.input_text.render(centered_area, buf);
    }
}

// #[derive(Debug, Default)]
// struct Popup {
//     border_style: Style,
//     title_style: Style,
//     style: Style,
// }

// impl Widget for Popup {
//     fn render(self, area: Rect, buf: &mut Buffer) {
//         // ensure that all cells under the popup are cleared to avoid leaking content
//         Clear.render(area, buf);
//         let block = Block::new()
//             .title("Error")
//             .title_style(self.title_style)
//             .borders(Borders::ALL)
//             .border_style(self.border_style);
//         Paragraph::new("")
//             .wrap(Wrap { trim: true })
//             .style(self.style)
//             .block(block)
//             .render(area, buf);
//     }
// }
