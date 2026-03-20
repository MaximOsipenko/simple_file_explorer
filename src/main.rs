use anyhow::Context as _;
use eframe::egui;
use std::ffi::OsString;
use std::path::PathBuf;

mod file_opener;
mod history;

use history::PathBufWithHistory;

type DateTime = chrono::DateTime<chrono::Local>;

#[derive(Clone)]
struct DirEntry {
    display_name: String,
    name: OsString,

    is_symlink: bool,
    size_bytes: u64,
    is_readonly: bool,
    mtime: Option<DateTime>,
    atime: Option<DateTime>,
    ctime: Option<DateTime>,
}

struct FileExplorer {
    style_dirty: bool,
    state_dirty: bool,

    current_path: PathBufWithHistory,
    current_path_edit: Option<String>,
    current_error: Option<String>,

    err_entry: Vec<String>,
    directories: Vec<DirEntry>,
    files: Vec<DirEntry>,
}

impl FileExplorer {
    fn new(current_path: impl Into<PathBuf>) -> Self {
        Self {
            style_dirty: true,
            state_dirty: true,
            current_path: PathBufWithHistory::new(current_path.into()),
            current_path_edit: None,
            current_error: None,
            err_entry: Vec::new(),
            directories: Vec::new(),
            files: Vec::new(),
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
        self.current_error = None;

        let read_dir = match std::fs::read_dir(&self.current_path) {
            Ok(v) => v,
            Err(err) => {
                let err = anyhow::Error::from(err).context("Failed to read directory");
                self.current_error = Some(err.to_string());
                return;
            }
        };

        for entry in read_dir.flatten() {
            let name = entry.file_name();
            let display_name = name.to_string_lossy().into_owned();

            let Ok(metadata) = entry.metadata() else {
                self.err_entry.push(display_name);
                continue;
            };

            let file_type = metadata.file_type();
            let file_size = metadata.len();
            let permissions = metadata.permissions();
            let mtime = metadata.modified().ok();
            let atime = metadata.accessed().ok();
            let ctime = metadata.created().ok();

            let entry = DirEntry {
                display_name,
                name,
                is_symlink: file_type.is_symlink(),
                size_bytes: file_size,
                is_readonly: permissions.readonly(),
                mtime: mtime.map(Into::into),
                atime: atime.map(Into::into),
                ctime: ctime.map(Into::into),
            };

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

    fn show_title_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("code").clicked() {
                let err = file_opener::exec_detached(
                    "code",
                    ["."],
                    &self.current_path,
                ).err();
                if let Some(err) = err {
                    let err = anyhow::Error::from(err).context("Failed to launch 'code' in the current directory");
                    self.current_error = Some(err.to_string());
                }
            }

            if ui.button("↺").clicked() {
                self.state_dirty = true;
            }

            if ui
                .add_enabled(self.current_path.has_prev(), egui::Button::new("⬅"))
                .clicked()
            {
                self.current_path.set_prev();
                self.state_dirty = true;
            }

            if ui
                .add_enabled(self.current_path.has_next(), egui::Button::new("➡"))
                .clicked()
            {
                self.current_path.set_next();
                self.state_dirty = true;
            }

            let parent = self.current_path.parent();
            if ui
                .add_enabled(parent.is_some(), egui::Button::new("⬆"))
                .clicked()
            {
                self.current_path.set_new(parent.unwrap().to_path_buf());
                self.state_dirty = true;
            }

            self.show_current_path(ui);
        });

        ui.separator();
    }

    fn show_current_path(&mut self, ui: &mut egui::Ui) {
        if let Some(mut current_path_edit) = self.current_path_edit.take() {
            let edit_response = ui.add_sized(
                ui.available_size_before_wrap(),
                egui::TextEdit::singleline(&mut current_path_edit),
            );
            let current_path_edit = current_path_edit; // unmut

            let lost_focus = edit_response.lost_focus();
            let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
            let esc_pressed = ui.input(|i| i.key_pressed(egui::Key::Escape));

            if !lost_focus {
                edit_response.request_focus();
            }

            if lost_focus && enter_pressed {
                // try apply
                match PathBuf::from(&current_path_edit).canonicalize() {
                    Ok(new_cur_path) => {
                        if new_cur_path != *self.current_path {
                            self.current_path.set_new(new_cur_path);
                        }
                        self.state_dirty = true;
                    }
                    Err(err) => {
                        self.current_error = Some(format!(
                            "Cannot canonicalize entered path '{}': {}",
                            current_path_edit, err
                        ));
                    }
                }
            } else if lost_focus || esc_pressed {
                // cancel
                debug_assert!(self.current_path_edit.is_none(), "should've been done by Option::take")
            } else {
                // continue
                self.current_path_edit = Some(current_path_edit);
            }
        } else {
            let full_path_rect = ui.available_rect_before_wrap();
            ui.add_space(ui.spacing().item_spacing.x);

            let mut clicked_component = None;
            for (i, comp) in self.current_path.components().enumerate() {
                let comp_str = comp.as_os_str().to_string_lossy();
                if ui
                    .add(egui::Label::new(comp_str).sense(egui::Sense::click()))
                    .clicked()
                {
                    clicked_component = Some(i);
                }
                if !matches!(&comp, std::path::Component::RootDir) {
                    ui.label(std::path::MAIN_SEPARATOR_STR);
                }
            }
            if let Some(clicked_component) = clicked_component {
                let new_path = self
                    .current_path
                    .components()
                    .take(clicked_component + 1)
                    .collect::<PathBuf>();
                if new_path != *self.current_path {
                    self.current_path.set_new(new_path);
                }
                self.state_dirty = true;
            }

            // edit enter zone
            let resp = ui.allocate_response(
                ui.available_size_before_wrap(),
                egui::Sense::click() | egui::Sense::hover(),
            );
            if resp.hovered() {
                let visuals = ui.style().visuals.widgets.hovered;
                ui.painter().rect(
                    full_path_rect,
                    visuals.corner_radius,
                    egui::Color32::TRANSPARENT,
                    visuals.bg_stroke,
                    egui::StrokeKind::Outside,
                );
            }
            if resp.clicked() {
                self.current_path_edit = Some(self.current_path.to_string_lossy().into_owned());
            }
        }
    }

    fn show_errors(&mut self, ui: &mut egui::Ui) {
        if let Some(err) = &self.current_error {
            ui.colored_label(egui::Color32::RED, err);
            ui.separator();
        }
    }

    fn show_content_table(&mut self, ui: &mut egui::Ui) {
        let scroll_area = egui::ScrollArea::vertical().auto_shrink([false, true]);
        let row_height = ui.style().spacing.interact_size.y;
        let total_rows = self.err_entry.len() + self.directories.len() + self.files.len();
        scroll_area.show_rows(ui, row_height, total_rows, |ui, rows| {
            let grid = egui::Grid::new("main_grid")
                .min_col_width(0.0)
                .min_row_height(row_height)
                .striped(true)
                .start_row(rows.start)
                .num_columns(6);

            grid.show(ui, |ui| {
                let mut row_tracker = VisibleRowTracker::new(rows);

                for entry in row_tracker.iter(&self.err_entry) {
                    ui.colored_label(egui::Color32::RED, "Error: ");
                    ui.label(entry);
                    ui.end_row();
                }

                let mut enter_dir = None;
                for entry in row_tracker.iter(&self.directories) {
                    ui.label("📁");

                    if ui
                        .add(egui::Label::new(&entry.display_name).sense(egui::Sense::click()))
                        .double_clicked()
                    {
                        enter_dir = Some(&entry.name);
                    }

                    ui.label("");
                    for tt in [&entry.mtime, &entry.atime, &entry.ctime] {
                        match tt {
                            Some(tt) => {
                                ui.label(tt.format("%Y-%m-%d %H:%M:%S").to_string());
                            }
                            None => {
                                ui.add_enabled(false, egui::Label::new("<no-data>"));
                            }
                        }
                    }

                    ui.end_row();
                }
                if let Some(enter_dir) = enter_dir {
                    let mut new_cur_path = self.current_path.get().to_path_buf();
                    new_cur_path.push(enter_dir);
                    self.current_path.set_new(new_cur_path);
                    self.state_dirty = true;
                }

                for entry in row_tracker.iter(&self.files) {
                    ui.label("📄");

                    if ui
                        .add(egui::Label::new(&entry.display_name).sense(egui::Sense::click()))
                        .double_clicked()
                    {
                        let _ = file_opener::open(self.current_path.join(&entry.name));
                    }

                    ui.label(format!("{} bytes", entry.size_bytes));
                    for tt in [&entry.mtime, &entry.atime, &entry.ctime] {
                        match tt {
                            Some(tt) => {
                                ui.label(tt.format("%Y-%m-%d %H:%M:%S").to_string());
                            }
                            None => {
                                ui.add_enabled(false, egui::Label::new("<no-data>"));
                            }
                        }
                    }

                    ui.end_row();
                }
            });
        });
    }

    fn show(&mut self, ui: &mut egui::Ui) {
        self.show_title_bar(ui);
        self.show_errors(ui);
        self.show_content_table(ui);
    }

    fn main_ui(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            self.show(ui);
        });
    }
}

impl eframe::App for FileExplorer {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.check_style_dirty(ctx);
        self.check_state_dirty();
        self.main_ui(ctx);
    }
}

struct VisibleRowTracker {
    current: usize,
    visible: std::ops::Range<usize>,
}

impl VisibleRowTracker {
    fn new(visible: std::ops::Range<usize>) -> Self {
        let current = 0;
        Self { current, visible }
    }

    fn next_seq(&mut self, len: usize) -> std::ops::Range<usize> {
        let virtual_start = self.current;
        let virtual_end = virtual_start + len;
        self.current += len;

        let real_start = virtual_start.max(self.visible.start);
        let real_end = virtual_end.min(self.visible.end);
        if real_start < real_end {
            let local_start = real_start - virtual_start;
            let local_end = real_end - virtual_start;
            local_start..local_end
        } else {
            0..0
        }
    }

    fn iter<'items, T>(&mut self, items: &'items [T]) -> &'items [T] {
        let slice = self.next_seq(items.len());
        &items[slice]
    }

    fn iter_mut<'items, T>(&mut self, items: &'items mut [T]) -> &'items mut [T] {
        let slice = self.next_seq(items.len());
        &mut items[slice]
    }
}

/// Minimalist file explorer
#[derive(Debug, clap::Parser)]
#[command(version, long_about = None)]
struct Cli {
    /// Path to start in (uses cwd if not provided).
    #[arg()]
    path: Option<PathBuf>,
}

fn main() -> anyhow::Result<()> {
    let cli = <Cli as clap::Parser>::parse();

    let current_path = cli
        .path
        .as_ref()
        .map(|cli_path| {
            // use cli provided path
            cli_path.canonicalize().with_context(|| {
                format!("Cannot canonicalize path argument '{}'", cli_path.display())
            })
        })
        .unwrap_or_else(|| {
            // use default path
            std::env::current_dir().context("Current working directory in invalid")
        })?;

    let app = FileExplorer::new(current_path);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 700.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Simple File Explorer",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    )
    .map_err(|e| anyhow::anyhow!("eframe run failed: {}", e))
}
