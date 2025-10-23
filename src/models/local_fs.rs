use anyhow::{Context, Result};
use chrono::{DateTime, TimeZone, Utc};
use ratatui::widgets::ListState;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::{env, fs, usize};

use super::item::{Item, ItemType};

#[derive(Debug)]
pub struct LocalFs {
    pub active: bool,
    pub state: ListState,
    pub path: String,
    pub file_vec: Vec<Item>,
    pub last_selected: Option<usize>,
    pub lock_selected: bool,
}

impl LocalFs {
    pub fn default(active: bool) -> Self {
        let path = env::current_dir()
            .ok()
            .and_then(|p| p.to_str().map(|s| s.to_string()))
            .unwrap_or_else(|| "/".to_string());

        let mut lfs = Self {
            active,
            state: ListState::default(),
            path: path.clone(),
            file_vec: vec![],
            last_selected: None,
            lock_selected: false,
        };
        lfs.chdir(&path).unwrap();
        lfs
    }

    // pub fn verbose_match(&mut self, k: char) {
    //     let file_list: Vec<&str> = self.file_vec.iter().map(|x| x.name.as_str()).collect();
    //     let index = file_list.iter().position(|&x| x.starts_with(k));
    //     self.state.select(index);
    // }

    pub fn switch_active(&mut self) {
        match self.active {
            true => self.active = false,
            false => self.active = true,
        }
    }

    pub fn verbose_match(&mut self, k: char) {
        let position = self.state.selected().unwrap_or(0);
        if position > 0 {
            let file_list: Vec<(usize, &str)> = self
                .file_vec
                .iter()
                .map(|x| x.name.as_str())
                .enumerate()
                .collect();
            let mut new_vec = Vec::new();
            new_vec.extend_from_slice(&file_list[position + 1..]);
            new_vec.extend_from_slice(&file_list[..=position]);
            if let Some((idx, _)) = new_vec.iter().find(|&&(_, second)| second.starts_with(k)) {
                self.state.select(Some(*idx));
            }
        } else {
            let file_list: Vec<&str> = self.file_vec.iter().map(|x| x.name.as_str()).collect();
            let index = file_list.iter().position(|&x| x.starts_with(k));
            self.state.select(index);
        }
    }

    pub fn next(&mut self) {
        if !self.lock_selected {
            let i = match self.state.selected() {
                Some(i) => {
                    if i >= self.file_vec.len() - 1 {
                        0
                    } else {
                        i + 1
                    }
                }
                None => self.last_selected.unwrap_or(0),
            };
            self.state.select(Some(i));
        }
    }

    pub fn previous(&mut self) {
        if !self.lock_selected {
            let i = match self.state.selected() {
                Some(i) => {
                    if i == 0 {
                        self.file_vec.len() - 1
                    } else {
                        i - 1
                    }
                }
                None => self.last_selected.unwrap_or(0),
            };
            self.state.select(Some(i));
        }
    }

    pub fn unselect(&mut self) {
        let offset = self.state.offset();
        self.last_selected = self.state.selected();
        self.state.select(None);
        *self.state.offset_mut() = offset;
    }

    pub fn lock(&mut self) {
        self.unselect();
        self.lock_selected = true;
    }

    fn get_item_type(&self, path: &str) -> ItemType {
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_dir() => ItemType::Dir,
            Ok(metadata) if metadata.is_symlink() => ItemType::Symlink,
            Ok(metadata) if metadata.is_file() => ItemType::File,
            _ => ItemType::Unit,
        }
    }

    fn get_last_md(&self, path: &str) -> String {
        match fs::metadata(path) {
            Ok(metadata) => {
                if let Ok(time) = metadata.modified() {
                    let custom_format = "%d-%b-%y %H:%M";
                    let datetime: DateTime<Utc> = time.into();
                    datetime.format(custom_format).to_string()
                } else {
                    String::default()
                }
            }
            Err(_) => String::default(),
        }
    }

    // fn size_amount(&self, value: u64) -> f64 {
    //     value as f64 / 1024.0
    // }

    fn size_amount(&self, value: f64, counter: usize) -> (f64, String) {
        let dimentions = ["B ", "KB", "MB", "GB", "TB"];
        let res = value / 1024.0;
        if res < 1.0 {
            (value, dimentions.get(counter).unwrap_or(&"TB").to_string())
        } else {
            self.size_amount(res, counter + 1)
        }
    }

    fn get_item_size(&self, path: &str) -> String {
        match fs::metadata(path) {
            Ok(metadata) => {
                let size = metadata.size() as f64;
                let (value, dimention) = self.size_amount(size, 0);
                format!("{:.2} {}", value, dimention)
            }
            _ => String::default(),
        }
    }

    fn chdir(&mut self, new_path: &str) -> Result<()> {
        let entries = fs::read_dir(new_path)?;
        let mut items: Vec<Item> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.file_name())
            .filter_map(|name| name.into_string().ok())
            .map(|name| {
                let path = format!("{}/{}", new_path, name);
                Item::new(
                    name,
                    self.get_item_type(&path),
                    self.get_item_size(&path),
                    self.get_last_md(&path),
                )
            })
            .collect();
        if new_path != "/" {
            items.push(Item::new(
                "..".to_string(),
                ItemType::Unit,
                String::default(),
                String::default(),
            ));
        }
        items.sort();
        self.path = new_path.to_string();
        self.file_vec = items;
        Ok(())
    }

    pub fn create_dir(&mut self, name: String) -> Result<()> {
        fs::create_dir(format!("{}/{}", self.path, name))
            .with_context(|| format!("can't create dir {}", name))?;
        self.file_vec.push(Item::new(
            name.to_string(),
            ItemType::Dir,
            String::default(),
            String::default(),
        ));
        self.file_vec.sort();
        Ok(())
    }

    pub fn remove_file(mut self, name: &str) -> Result<()> {
        fs::remove_file(format!("{}/{}", self.path, name))
            .with_context(|| format!("can't remove {}", name))?;
        self.file_vec = self
            .file_vec
            .into_iter()
            .filter(|i| i.name != name)
            .collect::<Vec<Item>>();
        self.file_vec.sort();
        Ok(())
    }

    pub fn cd(&mut self, idx_path: usize) -> Result<()> {
        if let Some(new_path) = self.file_vec.get(idx_path) {
            if new_path.name == ".." {
                let current_path_str = self.path.clone();
                let current_path = Path::new(&current_path_str);
                let parent_path = current_path.parent().unwrap_or_else(|| Path::new("/"));
                self.chdir(parent_path.to_str().unwrap_or("/"))?;
            } else if new_path.item_type == ItemType::Dir {
                let concat_path = if self.path == "/" {
                    format!("/{}", new_path.name)
                } else {
                    format!("{}/{}", self.path, new_path.name)
                };
                self.chdir(&concat_path)?;
            };
        }
        Ok(())
    }
}
