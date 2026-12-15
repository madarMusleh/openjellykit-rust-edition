use std::{io::Read, path::PathBuf, sync::mpsc};

use eframe::egui::{
    self, Align, Color32, FontId, Layout, Margin, RichText, ScrollArea, TextEdit, Vec2,
};
use rfd::FileDialog;

use crate::{
    catalog::{self, ToolId},
    processing,
};

#[derive(Clone, Copy, PartialEq)]
enum View {
    Tools,
    Settings,
    About,
}
enum JobResult {
    Loaded(PathBuf, Result<String, String>),
    Processed(Result<String, String>),
}

pub struct OpenJellyKitApp {
    view: View,
    selected: ToolId,
    category: String,
    search: String,
    input: String,
    output: String,
    error: Option<String>,
    notice: Option<String>,
    dark_theme: bool,
    decode_base64: bool,
    reverse_words: bool,
    reverse_whole_text: bool,
    selected_path: Option<PathBuf>,
    receiver: mpsc::Receiver<JobResult>,
    sender: mpsc::Sender<JobResult>,
    busy: bool,
}

impl OpenJellyKitApp {
    pub fn new(context: &eframe::CreationContext<'_>) -> Self {
        let (sender, receiver) = mpsc::channel();
        let dark_theme = load_dark_theme();
        let app = Self {
            view: View::Tools,
            selected: ToolId::JsonFormatter,
            category: "All tools".to_owned(),
            search: String::new(),
            input: String::new(),
            output: String::new(),
            error: None,
            notice: None,
            dark_theme,
            decode_base64: false,
            reverse_words: false,
            reverse_whole_text: false,
            selected_path: None,
            receiver,
            sender,
            busy: false,
        };
        app.set_theme(&context.egui_ctx);
        app
    }

    fn set_theme(&self, context: &egui::Context) {
        let mut visuals = if self.dark_theme {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        if self.dark_theme {
            visuals.panel_fill = Color32::from_rgb(17, 25, 39);
            visuals.window_fill = Color32::from_rgb(24, 34, 51);
            visuals.extreme_bg_color = Color32::from_rgb(10, 16, 27);
            visuals.faint_bg_color = Color32::from_rgb(25, 37, 54);
            visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(21, 31, 47);
            visuals.widgets.inactive.bg_fill = Color32::from_rgb(31, 45, 64);
            visuals.widgets.hovered.bg_fill = Color32::from_rgb(43, 62, 86);
            visuals.widgets.active.bg_fill = Color32::from_rgb(49, 91, 143);
            visuals.selection.bg_fill = Color32::from_rgb(40, 92, 152);
        } else {
            visuals.panel_fill = Color32::from_rgb(247, 249, 252);
            visuals.window_fill = Color32::WHITE;
            visuals.extreme_bg_color = Color32::WHITE;
            visuals.widgets.inactive.bg_fill = Color32::from_rgb(234, 240, 247);
            visuals.widgets.hovered.bg_fill = Color32::from_rgb(220, 232, 246);
            visuals.widgets.active.bg_fill = Color32::from_rgb(195, 218, 244);
            visuals.selection.bg_fill = Color32::from_rgb(184, 216, 250);
        }
        context.set_visuals(visuals);

        let mut style = (*context.style()).clone();
        style.spacing.item_spacing = Vec2::new(10.0, 10.0);
        style.spacing.button_padding = Vec2::new(12.0, 8.0);
        style.spacing.interact_size = Vec2::new(40.0, 32.0);
        style.spacing.window_margin = Margin::same(18);
        style
            .text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(15.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(14.0));
        style
            .text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(12.0));
        style
            .text_styles
            .insert(egui::TextStyle::Heading, FontId::proportional(25.0));
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, FontId::monospace(14.0));
        context.set_style(style);
    }

    fn save_theme(&self) -> Result<(), String> {
        let path =
            settings_path().ok_or_else(|| "The app settings folder is unavailable.".to_owned())?;
        let parent = path
            .parent()
            .ok_or_else(|| "The app settings folder is unavailable.".to_owned())?;
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create settings folder: {error}"))?;
        let theme = if self.dark_theme { "dark" } else { "light" };
        std::fs::write(path, format!("theme = \"{theme}\"\n"))
            .map_err(|error| format!("Could not save the theme setting: {error}"))
    }

    fn choose_file(&mut self) {
        if let Some(path) = FileDialog::new().set_title("Open a local file").pick_file() {
            self.select_file(path);
        }
    }

    fn select_file(&mut self, path: PathBuf) {
        if self.selected == ToolId::Sha256 {
            self.input.clear();
            self.output.clear();
            self.error = None;
            self.notice = Some(
                "File selected locally. It will be read in chunks when you process it.".to_owned(),
            );
            self.selected_path = Some(path);
        } else {
            self.load_file(path);
        }
    }

    fn load_file(&mut self, path: PathBuf) {
        self.busy = true;
        self.error = None;
        self.notice = None;
        self.selected_path = Some(path.clone());
        let sender = self.sender.clone();
        std::thread::spawn(move || {
            let read = std::fs::File::open(&path)
                .map_err(|error| format!("Could not read the selected file: {error}"))
                .and_then(|file| {
                    let mut bytes = Vec::with_capacity(4 * 1024 * 1024);
                    file.take(4 * 1024 * 1024 + 1)
                        .read_to_end(&mut bytes)
                        .map_err(|error| format!("Could not read the selected file: {error}"))?;
                    if bytes.len() > 4 * 1024 * 1024 {
                        return Err("Text input is limited to 4 MiB in this version.".to_owned());
                    }
                    String::from_utf8(bytes).map_err(|_| "This file is not UTF-8 text.".to_owned())
                });
            let _ = sender.send(JobResult::Loaded(path, read));
        });
    }

    fn process(&mut self) {
        if self.selected != ToolId::Sha256 && self.input.len() > 4 * 1024 * 1024 {
            self.error = Some("Text input is limited to 4 MiB in this version.".to_owned());
            return;
        }
        self.busy = true;
        self.error = None;
        self.output.clear();
        let id = self.selected;
        let input = self.input.clone();
        let path = self.selected_path.clone();
        let decode = self.decode_base64;
        let reverse_words = self.reverse_words;
        let reverse_whole_text = self.reverse_whole_text;
        let sender = self.sender.clone();
        std::thread::spawn(move || {
            let result = match id {
                ToolId::JsonFormatter => processing::format_json(&input),
                ToolId::Base64Codec if decode => processing::decode_base64(&input),
                ToolId::Base64Codec => Ok(processing::encode_base64(&input)),
                ToolId::ReverseText => Ok(processing::reverse_text(
                    &input,
                    reverse_words,
                    reverse_whole_text,
                )),
                ToolId::TextAnalyzer => {
                    let stats = processing::analyze_text(&input);
                    Ok(format!(
                        "Characters: {}\nCharacters without whitespace: {}\nWords: {}\nLines: {}\nUTF-8 bytes: {}",
                        stats.characters,
                        stats.characters_without_spaces,
                        stats.words,
                        stats.lines,
                        stats.bytes
                    ))
                }
                ToolId::Sha256 => {
                    if let Some(path) = path {
                        processing::sha256_file(&path)
                    } else {
                        Ok(processing::sha256_hex(input.as_bytes()))
                    }
                }
            };
            let _ = sender.send(JobResult::Processed(result));
        });
    }

    fn save_output(&mut self) {
        if self.output.is_empty() {
            return;
        }
        if let Some(path) = FileDialog::new()
            .set_title("Save result")
            .set_file_name("openjellykit-result.txt")
            .save_file()
        {
            match std::fs::write(path, self.output.as_bytes()) {
                Ok(()) => self.notice = Some("Result saved.".to_owned()),
                Err(error) => self.error = Some(format!("Could not save the result: {error}")),
            }
        }
    }

    fn choose_tool(&mut self, id: ToolId) {
        self.selected = id;
        self.view = View::Tools;
        self.input.clear();
        self.output.clear();
        self.error = None;
        self.notice = None;
        self.selected_path = None;
        self.decode_base64 = false;
        self.reverse_words = false;
        self.reverse_whole_text = false;
    }

    fn sidebar(&mut self, context: &egui::Context) {
        egui::SidePanel::left("navigation")
            .resizable(true)
            .default_width(280.0)
            .min_width(230.0)
            .show(context, |ui| {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("◈")
                            .size(25.0)
                            .color(Color32::from_rgb(117, 171, 255)),
                    );
                    ui.label(RichText::new("OpenJellyKit").size(19.0).strong());
                });
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.view, View::Tools, "Tools");
                    ui.selectable_value(&mut self.view, View::Settings, "Settings");
                    ui.selectable_value(&mut self.view, View::About, "About");
                });
                ui.separator();
                if !matches!(self.view, View::Tools) {
                    return;
                }
                ui.add(
                    TextEdit::singleline(&mut self.search)
                        .hint_text("Search tools…")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(8.0);
                ScrollArea::vertical().show(ui, |ui| {
                    ui.selectable_value(&mut self.category, "All tools".to_owned(), "All tools");
                    for category in catalog::categories() {
                        ui.selectable_value(&mut self.category, category.to_owned(), category);
                    }
                    ui.add_space(10.0);
                    ui.separator();
                    for tool in catalog::TOOLS {
                        let matches_category =
                            self.category == "All tools" || self.category == tool.category;
                        let needle = self.search.trim().to_lowercase();
                        let matches_search = needle.is_empty()
                            || tool.name.to_lowercase().contains(&needle)
                            || tool.description.to_lowercase().contains(&needle);
                        if matches_category
                            && matches_search
                            && ui
                                .selectable_label(self.selected == tool.id, tool.name)
                                .clicked()
                        {
                            self.choose_tool(tool.id);
                        }
                    }
                });
            });
    }

    fn tools_view(&mut self, context: &egui::Context) {
        let Some(tool) = catalog::TOOLS
            .iter()
            .find(|tool| tool.id == self.selected)
            .copied()
        else {
            return;
        };
        egui::CentralPanel::default().show(context, |ui| {
            ui.add_space(8.0);
            ui.label(
                RichText::new(tool.category.to_uppercase())
                    .small()
                    .color(Color32::from_rgb(130, 160, 190)),
            );
            ui.horizontal(|ui| {
                ui.heading(tool.name);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Open file…").clicked() {
                        self.choose_file();
                    }
                });
            });
            ui.label(tool.description);
            ui.label(
                RichText::new("Files stay on this device. Processing runs offline.")
                    .small()
                    .color(Color32::from_rgb(115, 185, 145)),
            );
            ui.add_space(8.0);
            if let Some(path) = self
                .selected_path
                .as_ref()
                .map(|path| path.display().to_string())
            {
                ui.horizontal(|ui| {
                    ui.label(format!("Selected: {path}"));
                    if ui.small_button("Clear").clicked() {
                        self.selected_path = None;
                        self.input.clear();
                    }
                });
            }
            if self.selected == ToolId::Base64Codec {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.decode_base64, false, "Encode");
                    ui.selectable_value(&mut self.decode_base64, true, "Decode");
                });
            }
            if self.selected == ToolId::ReverseText {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.reverse_words, false, "Characters");
                    ui.selectable_value(&mut self.reverse_words, true, "Word order");
                    ui.separator();
                    ui.selectable_value(&mut self.reverse_whole_text, false, "Each line");
                    ui.selectable_value(&mut self.reverse_whole_text, true, "Whole text");
                });
            }
            ui.add_space(4.0);
            ui.label("Input");
            let edit = ui.add(
                TextEdit::multiline(&mut self.input)
                    .desired_width(f32::INFINITY)
                    .desired_rows(12)
                    .font(egui::TextStyle::Monospace)
                    .hint_text("Paste text here, or choose a local text file…"),
            );
            if edit.changed() {
                self.selected_path = None;
            }
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(if self.busy { "Working…" } else { "Process" }),
                    )
                    .clicked()
                {
                    self.process();
                }
                if self.busy {
                    ui.spinner();
                }
                if ui.button("Clear").clicked() {
                    self.input.clear();
                    self.output.clear();
                    self.error = None;
                    self.notice = None;
                    self.selected_path = None;
                }
                if matches!(self.selected, ToolId::Sha256) {
                    ui.label(RichText::new("File hashes are read in a background thread.").small());
                }
            });
            if let Some(error) = &self.error {
                ui.colored_label(Color32::from_rgb(255, 120, 120), error);
            }
            if let Some(notice) = &self.notice {
                ui.colored_label(Color32::from_rgb(120, 205, 150), notice);
            }
            if !self.output.is_empty() {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("Result");
                    if ui.button("Copy").clicked() {
                        ui.ctx().copy_text(self.output.clone());
                        self.notice = Some("Copied to clipboard.".to_owned());
                    }
                    if ui.button("Save as…").clicked() {
                        self.save_output();
                    }
                });
                ui.add(
                    TextEdit::multiline(&mut self.output)
                        .desired_width(f32::INFINITY)
                        .desired_rows(10)
                        .font(egui::TextStyle::Monospace),
                );
            }
            ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                ui.separator();
                ui.label(
                    RichText::new(format!(
                        "Native edition • {} local tools • Original route: {}",
                        catalog::TOOLS.len(),
                        tool.original_route
                    ))
                    .small()
                    .color(Color32::GRAY),
                );
            });
        });
    }

    fn settings_view(&mut self, context: &egui::Context) {
        egui::CentralPanel::default().show(context, |ui| {
            ui.heading("Settings");
            ui.label("Personalize the desktop app.");
            ui.add_space(16.0);
            let mut changed = false;
            changed |= ui.checkbox(&mut self.dark_theme, "Use dark theme").changed();
            if changed {
                self.set_theme(context);
                self.notice = self.save_theme().err();
            }
            ui.separator();
            ui.label("Privacy");
            ui.label("Tools process your input locally. This version does not send telemetry or upload files.");
            ui.label("The theme preference is stored locally. Recent files and file contents are not saved.");
            if let Some(error) = &self.notice {
                ui.colored_label(Color32::from_rgb(230, 145, 120), error);
            }
        });
    }

    fn about_view(&self, context: &egui::Context) {
        egui::CentralPanel::default().show(context, |ui| {
            ui.heading("About OpenJellyKit");
            ui.add_space(8.0);
            ui.label("A local-first collection of practical desktop tools.");
            ui.label("Native edition version 0.1.0");
            ui.label("Open source under the MIT License. See LICENSE in the project root.");
            ui.add_space(8.0);
            ui.label("Reverse Text matches its original behavior. JSON formatting, Base64 text conversion, basic text counts, and SHA-256 hashing are partial ports. More original browser tools remain to be migrated.");
            ui.add_space(12.0);
            ui.label("No account, network connection, or remote processing service is needed for these tools.");
        });
    }
}

fn settings_path() -> Option<PathBuf> {
    if let Some(app_data) = std::env::var_os("APPDATA") {
        return Some(
            PathBuf::from(app_data)
                .join("OpenJellyKit")
                .join("settings.toml"),
        );
    }
    if let Some(config) = std::env::var_os("XDG_CONFIG_HOME") {
        return Some(
            PathBuf::from(config)
                .join("openjellykit")
                .join("settings.toml"),
        );
    }
    std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join(".config/openjellykit/settings.toml"))
}

fn load_dark_theme() -> bool {
    settings_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .is_none_or(|value| value.trim() != "theme = \"light\"")
}

impl eframe::App for OpenJellyKitApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(result) = self.receiver.try_recv() {
            self.busy = false;
            match result {
                JobResult::Loaded(path, Ok(text)) => {
                    self.input = text;
                    self.selected_path = Some(path);
                    self.notice = Some("File loaded locally.".to_owned());
                }
                JobResult::Loaded(_, Err(error)) => self.error = Some(error),
                JobResult::Processed(Ok(output)) => {
                    self.output = output;
                    self.notice = Some("Done. Your original input was not changed.".to_owned());
                }
                JobResult::Processed(Err(error)) => self.error = Some(error),
            }
        }
        if !context.input(|input| input.raw.dropped_files.is_empty()) {
            let files = context.input(|input| input.raw.dropped_files.clone());
            if let Some(path) = files.first().and_then(|file| file.path.clone()) {
                self.select_file(path);
            }
        }
        self.sidebar(context);
        match self.view {
            View::Tools => self.tools_view(context),
            View::Settings => self.settings_view(context),
            View::About => self.about_view(context),
        }
        if self.busy {
            context.request_repaint_after(std::time::Duration::from_millis(120));
        }
    }
}
