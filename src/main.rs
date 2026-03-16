use eframe::{App, Frame, egui};
use egui::{CentralPanel, ScrollArea, Sense};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
struct FileEntry {
    name: String,
    path: PathBuf,
    is_dir: bool,
}

struct FileExplorer {
    style_dirty: bool,
    state_dirty: bool,
    current_dir: PathBuf,
    entries: Vec<FileEntry>,
    error: Option<String>,
}

impl FileExplorer {
    fn new(current_dir: impl Into<PathBuf>) -> Self {
        Self {
            style_dirty: true,
            state_dirty: true,
            current_dir: current_dir.into(),
            entries: Vec::new(),
            error: None,
        }
    }

    fn check_style_dirty(&mut self, ctx: &egui::Context) {
        if !self.style_dirty {
            return;
        }
        self.style_dirty = false;

        ctx.set_zoom_factor(1.5);
    }

    fn check_state_dirty(&mut self) {
        if !self.state_dirty {
            return;
        }
        self.state_dirty = false;

        self.entries.clear();
        self.error = None;

        match fs::read_dir(&self.current_dir) {
            Ok(read_dir) => {
                for entry in read_dir.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let path = entry.path();

                    let is_dir = entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false);

                    self.entries.push(FileEntry { name, path, is_dir });
                }

                self.entries.sort_by(|a, b| match (a.is_dir, b.is_dir) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                });
            }
            Err(err) => {
                self.error = Some(format!("Failed to read directory: {}", err));
            }
        }
    }
}

impl App for FileExplorer {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut Frame) {
        self.check_style_dirty(ctx);
        self.check_state_dirty();

        CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                let parent = self.current_dir.parent();
                let can_go_up = parent.is_some();
                let up_button = ui.add_enabled(can_go_up, egui::Button::new("⬆ Up"));
                if up_button.clicked() {
                    self.current_dir = parent.unwrap().to_path_buf();
                    self.state_dirty = true;
                }

                let path_display = self.current_dir.display().to_string();
                ui.label(&path_display);
            });

            ui.separator();

            if let Some(err) = &self.error {
                ui.colored_label(egui::Color32::RED, err);
                ui.separator();
            }

            ScrollArea::vertical().show(ui, |ui| {
                let mut next_path = None;
                for entry in &self.entries {
                    ui.horizontal(|ui| {
                        let icon = if entry.is_dir { "📁" } else { "📄" };
                        ui.label(icon);

                        let label = egui::Label::new(&entry.name).sense(Sense::click());
                        let response = ui.add(label);

                        if response.double_clicked() && entry.is_dir {
                            next_path = Some(&entry.path);
                        }
                    });
                }

                if let Some(navigate_into) = next_path {
                    self.current_dir = navigate_into.clone();
                    self.state_dirty = true;
                }
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    let current_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    let app = FileExplorer::new(current_dir);

    eframe::run_native(
        "Simple File Explorer",
        options,
        Box::new(move |_cc|  Ok(Box::new(app))),
    )
}
