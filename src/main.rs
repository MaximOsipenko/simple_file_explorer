use eframe::{App, Frame, egui};
use std::ffi::OsString;
use std::path::PathBuf;

const INITIAL_CAPACITY: usize = 128;

#[derive(Clone)]
struct FileEntry {
    display_name: String,
    name: OsString,
}

struct FileExplorer {
    style_dirty: bool,
    state_dirty: bool,
    current_dir: PathBuf,
    err_entry: Vec<String>,
    directories: Vec<FileEntry>,
    files: Vec<FileEntry>,
    error: Option<String>,
}

impl FileExplorer {
    fn new(current_dir: impl Into<PathBuf>) -> Self {
        Self {
            style_dirty: true,
            state_dirty: true,
            current_dir: current_dir.into(),
            err_entry: Vec::new(),
            directories: Vec::with_capacity(INITIAL_CAPACITY),
            files: Vec::with_capacity(INITIAL_CAPACITY),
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

        self.directories.clear();
        self.files.clear();
        self.error = None;

        let read_dir = match std::fs::read_dir(&self.current_dir) {
            Ok(v) => v,
            Err(err) => {
                self.error = Some(format!("Failed to read directory: {}", err));
                return;
            }
        };

        for entry in read_dir.flatten() {
            let name = entry.file_name();
            let display_name = name.to_string_lossy().into_owned();

            let Ok(file_type) = entry.file_type() else {
                self.err_entry.push(display_name);
                continue;
            };

            let entry = FileEntry { display_name, name };
            if file_type.is_dir() {
                self.directories.push(entry);
            } else {
                self.files.push(entry);
            }
        }

        self.err_entry
            .sort_unstable_by_key(|v| v.to_ascii_lowercase());
        self.directories
            .sort_unstable_by_key(|v| v.name.to_ascii_lowercase());
        self.files
            .sort_unstable_by_key(|v| v.name.to_ascii_lowercase());
    }
}

impl App for FileExplorer {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut Frame) {
        self.check_style_dirty(ctx);
        self.check_state_dirty();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("↺").clicked() {
                    self.state_dirty = true;
                }

                let parent = self.current_dir.parent();
                let can_go_up = parent.is_some();
                let up_button = ui.add_enabled(can_go_up, egui::Button::new("⬆"));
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

            egui::ScrollArea::vertical().show(ui, |ui| {
                const DIR_ICON: &str = "📁";
                const FILE_ICON: &str = "📄";

                for entry in &self.err_entry {
                    ui.horizontal(|ui| {
                        ui.label("Error: ");
                        ui.label(entry);
                    });
                }

                let mut enter_dir = None;
                for entry in &self.directories {
                    ui.horizontal(|ui| {
                        ui.label(DIR_ICON);

                        let label =
                            egui::Label::new(&entry.display_name).sense(egui::Sense::click());
                        let response = ui.add(label);

                        if response.double_clicked() {
                            enter_dir = Some(&entry.name);
                        }
                    });
                }
                if let Some(enter_dir) = enter_dir {
                    self.current_dir.push(enter_dir);
                    self.state_dirty = true;
                }

                for entry in &self.files {
                    ui.horizontal(|ui| {
                        ui.label(FILE_ICON);
                        ui.label(&entry.display_name);
                    });
                }
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    // TODO: command line arg
    let current_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    let app = FileExplorer::new(current_dir);

    eframe::run_native(
        "Simple File Explorer",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    )
}
