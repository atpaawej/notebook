use anyhow::Result;
use eframe::egui::{self, Color32, FontId, RichText};
use notebook::{Block, Note, Store};
use std::time::Duration;

pub fn run(db: Store) -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([520.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Notebook",
        options,
        Box::new(move |cc| {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = Color32::from_rgb(23, 23, 25);
            visuals.window_fill = Color32::from_rgb(30, 30, 32);
            visuals.extreme_bg_color = Color32::from_rgb(35, 35, 38);
            visuals.selection.bg_fill = Color32::from_rgb(72, 72, 77);
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::new(App {
                db,
                notes: Vec::new(),
                selected: None,
                search: String::new(),
                folder_filter: None,
                show_folders: false,
                error: None,
                confirm_delete: false,
                focus_title: false,
            }))
        }),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}

struct App {
    db: Store,
    notes: Vec<Note>,
    selected: Option<Note>,
    search: String,
    folder_filter: Option<String>,
    show_folders: bool,
    error: Option<String>,
    confirm_delete: bool,
    focus_title: bool,
}

impl App {
    fn refresh(&mut self) {
        match self.db.list(&self.search) {
            Ok(notes) => self.notes = notes,
            Err(e) => self.error = Some(e.to_string()),
        }
    }
    fn create(&mut self) {
        if self.error.is_some() {
            return;
        }
        match self.db.create("", "") {
            Ok(note) => {
                self.selected = Some(note);
                self.focus_title = true;
                self.error = None;
                self.refresh();
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(500));
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) {
            self.create();
        }
        self.refresh();

        // Keep the draft on a failed save; never silently replace it with external changes.
        if self.error.is_none() {
            if let Some(current) = &self.selected {
                if let Ok(Some(latest)) = self.db.get(&current.id) {
                    if latest.revision != current.revision {
                        self.selected = Some(latest);
                    }
                }
            }
        }

        if self.show_folders {
            egui::SidePanel::left("folders")
                .resizable(true)
                .default_width(150.0)
                .show(ctx, |ui| {
                    ui.add_space(14.0);
                    ui.heading("Notebook");
                    ui.add_space(20.0);
                    if ui
                        .selectable_label(self.folder_filter.is_none(), "All notes")
                        .clicked()
                    {
                        self.folder_filter = None;
                    }
                    let mut folders: Vec<String> = self
                        .db
                        .list("")
                        .unwrap_or_default()
                        .into_iter()
                        .map(|n| n.folder)
                        .filter(|f| !f.is_empty())
                        .collect();
                    folders.sort();
                    folders.dedup();
                    for folder in folders {
                        if ui
                            .selectable_label(self.folder_filter.as_ref() == Some(&folder), &folder)
                            .clicked()
                        {
                            self.folder_filter = Some(folder);
                        }
                    }
                    ui.add_space(16.0);
                    ui.small("Set a folder in a note to organize it.");
                });
        }
        egui::SidePanel::left("notes")
            .resizable(true)
            .default_width(260.0)
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .button("☰")
                        .on_hover_text("Show or hide folders")
                        .clicked()
                    {
                        self.show_folders = !self.show_folders;
                    }
                    ui.heading("Notes");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button("+ New")
                            .on_hover_text("New note (Ctrl/⌘ N)")
                            .clicked()
                        {
                            self.create();
                        }
                    });
                });
                ui.add_space(10.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .hint_text("Search notes")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(14.0);
                ui.label(
                    RichText::new(format!("{} notes", self.notes.len()))
                        .small()
                        .color(Color32::GRAY),
                );
                ui.add_space(6.0);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for note in &self.notes {
                        if self
                            .folder_filter
                            .as_ref()
                            .is_some_and(|f| f != &note.folder)
                        {
                            continue;
                        }
                        let title = if note.title.trim().is_empty() {
                            "Untitled"
                        } else {
                            &note.title
                        };
                        let preview = note
                            .blocks
                            .first()
                            .map(|b| b.text.lines().next().unwrap_or(""))
                            .unwrap_or("");
                        let selected = self.selected.as_ref().is_some_and(|n| n.id == note.id);
                        if ui
                            .selectable_label(selected, format!("{title}\n{preview}"))
                            .clicked()
                        {
                            if self.error.is_none() {
                                self.selected = Some(note.clone());
                            }
                        }
                        ui.add_space(3.0);
                    }
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(note) = &mut self.selected {
                let mut changed = false;
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Local note").small().color(Color32::GRAY));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Delete").clicked() {
                            self.confirm_delete = true;
                        }
                    });
                });
                ui.add_space(20.0);
                let title = ui.add(
                    egui::TextEdit::singleline(&mut note.title)
                        .hint_text("Untitled")
                        .font(FontId::proportional(30.0))
                        .frame(false)
                        .desired_width(f32::INFINITY),
                );
                if self.focus_title {
                    title.request_focus();
                    self.focus_title = false;
                }
                changed |= title.changed();
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Folder").small().color(Color32::GRAY));
                    changed |= ui
                        .add(
                            egui::TextEdit::singleline(&mut note.folder)
                                .hint_text("None")
                                .desired_width(150.0),
                        )
                        .changed();
                });
                ui.add_space(16.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Add").small().color(Color32::GRAY));
                    for (label, kind) in [
                        ("Text", "paragraph"),
                        ("Heading", "heading"),
                        ("Bullet", "bullet"),
                        ("Checklist", "checklist"),
                    ] {
                        if ui.button(label).clicked() {
                            note.blocks.push(Block {
                                kind: kind.into(),
                                text: String::new(),
                                checked: false,
                            });
                            changed = true;
                        }
                    }
                });
                ui.add_space(12.0);
                let mut remove = None;
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (index, block) in note.blocks.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            match block.kind.as_str() {
                                "checklist" => {
                                    changed |= ui.checkbox(&mut block.checked, "").changed();
                                }
                                "bullet" => {
                                    ui.label("•");
                                }
                                _ => {}
                            }
                            let font = if block.kind == "heading" { 22.0 } else { 16.0 };
                            let width = (ui.available_width() - 32.0).max(100.0);
                            changed |= ui
                                .add(
                                    egui::TextEdit::multiline(&mut block.text)
                                        .font(FontId::proportional(font))
                                        .frame(false)
                                        .desired_width(width)
                                        .desired_rows(1)
                                        .hint_text("Write something…"),
                                )
                                .changed();
                            if ui.small_button("×").on_hover_text("Remove block").clicked() {
                                remove = Some(index);
                            }
                        });
                        ui.add_space(8.0);
                    }
                });
                if let Some(index) = remove {
                    note.blocks.remove(index);
                    changed = true;
                }
                if changed && self.error.is_none() {
                    match self.db.save(note) {
                        Ok(saved) => *note = saved,
                        Err(e) => self.error = Some(e.to_string()),
                    }
                }
            } else {
                ui.vertical_centered(|ui| {
                    ui.add_space(180.0);
                    ui.heading("A place for your thoughts");
                    ui.add_space(8.0);
                    ui.label("Create a note to get started.");
                    ui.add_space(12.0);
                    if ui.button("Create note").clicked() {
                        self.create();
                    }
                });
            }
        });
        if let Some(error) = self.error.clone() {
            egui::Window::new("Unable to save")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label(&error);
                    ui.label("Your current draft is still open. Copy it before reloading.");
                    if ui.button("Reload note and discard draft").clicked() {
                        if let Some(note) = &self.selected {
                            self.selected = self.db.get(&note.id).ok().flatten();
                        }
                        self.error = None;
                    }
                });
        }
        if self.confirm_delete {
            egui::Window::new("Delete note?")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label("This permanently deletes the note.");
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            self.confirm_delete = false;
                        }
                        if ui.button("Delete note").clicked() {
                            if let Some(note) = &self.selected {
                                match self.db.delete(&note.id, note.revision) {
                                    Ok(()) => self.selected = None,
                                    Err(e) => self.error = Some(e.to_string()),
                                }
                            }
                            self.confirm_delete = false;
                        }
                    });
                });
        }
    }
}
