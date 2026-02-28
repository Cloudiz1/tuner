// use ratatui::{
//     buffer::Buffer, layout::{Alignment, Constraint, Layout, Rect},
//     style::{Color, Stylize}, 
//     widgets::{Block, BorderType, List, ListState, Paragraph, StatefulWidget, Widget}
// };
//
// use crate::app::App;
//
// fn import() -> impl Widget {
//     let block = Block::bordered();
//     let paragraph = Paragraph::new("Import playlists")
//         .block(block)
//         .centered();
//
//     return paragraph;
// }
//
// fn playlists() -> impl StatefulWidget {
//     let block = Block::bordered() 
//         .title("Playlists");
//     let items = vec!["foo", "bar", "baz"];
//     let list = List::new(items)
//         .block(block)
//         .highlight_symbol(">");
//
//     return list;
// }
//
// fn main_view() -> impl Widget {
//     let block = Block::bordered();
//     return block;
// }
//
// impl Widget for &App {
//     fn render(self, area: Rect, buf: &mut Buffer) {
//         let [left, right] = Layout::horizontal(Constraint::from_percentages([15, 85])).areas(area);
//         let [top_left, bottom_left] = Layout::vertical(Constraint::from_percentages([15, 85])).areas(left);
//
//         let mut current = ListState::default();
//         import().render(top_left, buf);
//         // playlists().render(bottom_left, buf);
//         playlists().render(bottom_left, buf, &mut current);
//         main_view().render(right, buf);
//     }
// }
