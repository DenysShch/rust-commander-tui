use std::cmp::Ordering;

use color_eyre::owo_colors::Style;
use ratatui::{
    text::{Line, Span},
    widgets::ListItem,
};

const FILE_SIZE_WIDTH: u16 = 9;
const DATE_TIME_WIDTH: u16 = 16;

#[derive(Debug, PartialEq, Eq, Clone, Default)]
pub enum ItemType {
    File,
    Dir,
    Symlink,
    #[default]
    Unit,
}

#[derive(Debug, PartialEq, Eq, Default)]
pub struct Item {
    pub name: String,
    pub item_type: ItemType,
    pub ext: String,
    pub size: String,
    pub last_modify_time: String,
}

impl Ord for ItemType {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self, other) {
            (ItemType::Unit, ItemType::Unit) => Ordering::Equal,
            (ItemType::Unit, _) => Ordering::Less,
            (_, ItemType::Unit) => Ordering::Greater,
            (ItemType::Dir, ItemType::Dir) => Ordering::Equal,
            (ItemType::Dir, _) => Ordering::Less,
            (_, ItemType::Dir) => Ordering::Greater,
            (ItemType::File, ItemType::File) => Ordering::Equal,
            (ItemType::File, _) => Ordering::Less,
            (_, ItemType::File) => Ordering::Greater,
            (ItemType::Symlink, ItemType::Symlink) => Ordering::Equal,
        }
    }
}

impl PartialOrd for ItemType {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Item {
    fn set_ext(mut self) -> Self {
        self.ext = self.name.split('.').last().unwrap_or("").to_string();
        self
    }

    pub fn new(name: String, item_type: ItemType, size: String, last_modify_time: String) -> Item {
        let item = Item {
            name,
            item_type,
            size,
            last_modify_time,
            ..Default::default()
        };
        item.set_ext()
    }

    pub fn to_list_item(&self, width: u16) -> ListItem {
        //125
        let width_name = width - (FILE_SIZE_WIDTH + DATE_TIME_WIDTH + 5);

        let line = match self.item_type {
            ItemType::File => Line::raw(format!(
                " \u{ea7b} {:<w_n$} {:>w_s$} {:>w_d$}",
                self.name,
                self.size,
                self.last_modify_time,
                w_n = width_name.into(),
                w_s = FILE_SIZE_WIDTH.into(),
                w_d = DATE_TIME_WIDTH.into(),
            )),
            ItemType::Dir => Line::raw(format!(
                " \u{f413} {:<w_n$} {:>w_s$} {:>w_d$}",
                self.name,
                self.size,
                self.last_modify_time,
                w_n = width_name.into(),
                w_s = FILE_SIZE_WIDTH.into(),
                w_d = DATE_TIME_WIDTH.into(),
            )),
            ItemType::Symlink => Line::raw(format!(
                " \u{f481} {:<w_n$}",
                self.name,
                w_n = width_name.into()
            )),
            _ => Line::raw(format!(" {:<w_n$}", self.name, w_n = width_name.into())),
            // Status::Todo => Line::styled(format!(" ☐ {}", self.todo), TEXT_COLOR),
            // Status::Completed => Line::styled(
            //     format!(" ✓ {}", self.todo),
            //     (COMPLETED_TEXT_COLOR, bg_color),
            // ),
        };

        ListItem::new(line)
    }
}

impl Ord for Item {
    fn cmp(&self, other: &Self) -> Ordering {
        self.item_type
            .cmp(&other.item_type)
            .then_with(|| self.name.cmp(&other.name))
    }
}

impl PartialOrd for Item {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
