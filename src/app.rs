use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::Duration;

use eframe::egui;

use crate::decoder::TextDecoder;
use crate::watcher::FileWatcher;

/// Read-only text file viewer with live reload and selectable character decoding.
pub struct MetinGoruntuleyiciApp {
    current_path: Option<PathBuf>,
    raw_bytes: Vec<u8>,
    decoded_text: String,
    decoder: TextDecoder,
    watcher: Option<FileWatcher>,
    error_message: Option<String>,
    pending_reload: bool,
}

impl MetinGoruntuleyiciApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial_path: Option<PathBuf>) -> Self {
        let mut app = Self {
            current_path: None,
            raw_bytes: Vec::new(),
            decoded_text: String::new(),
            decoder: TextDecoder::default(),
            watcher: None,
            error_message: None,
            pending_reload: false,
        };

        if let Some(path) = initial_path {
            app.open_file(path, &cc.egui_ctx);
        }

        app
    }

    /// Opens a file from disk, decodes it, and starts watching its parent directory.
    fn open_file(&mut self, path: PathBuf, ctx: &egui::Context) {
        self.current_path = Some(path.clone());
        self.pending_reload = false;
        self.reload_current_file();

        match FileWatcher::new(&path, ctx.clone()) {
            Ok(watcher) => self.watcher = Some(watcher),
            Err(err) => {
                self.watcher = None;
                self.error_message = Some(format!("Dosya takibi başlatılamadı: {err}"));
            }
        }
    }

    /// Reads the current file bytes from disk and re-decodes with the active decoder.
    fn reload_current_file(&mut self) {
        let Some(path) = &self.current_path else {
            return;
        };

        match std::fs::read(path) {
            Ok(bytes) => {
                self.raw_bytes = bytes;
                self.redecode();
                self.error_message = None;
                self.pending_reload = false;
            }
            Err(err) if err.kind() == ErrorKind::NotFound => {
                // Atomic saves may briefly remove the file before renaming the new one into place.
                self.pending_reload = true;
                self.error_message = Some(format!(
                    "Dosya şu anda diskte bulunamıyor (yeniden oluşturulması bekleniyor): {}",
                    path.display()
                ));
            }
            Err(err) => {
                self.pending_reload = false;
                self.error_message = Some(format!("Dosya okunamadı: {err}"));
            }
        }
    }

    /// Re-decodes the in-memory raw bytes with the currently selected decoder.
    fn redecode(&mut self) {
        let (text, _had_errors) = self.decoder.decode(&self.raw_bytes);
        self.decoded_text = text;
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped_path = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .find_map(|file| file.path.clone())
        });

        if let Some(path) = dropped_path {
            self.open_file(path, ctx);
        }
    }

    fn poll_watcher(&mut self, ctx: &egui::Context) {
        let changed = self
            .watcher
            .as_ref()
            .is_some_and(FileWatcher::take_changed);

        if changed || self.pending_reload {
            self.reload_current_file();
            if self.pending_reload {
                ctx.request_repaint_after(Duration::from_millis(80));
            }
        }
    }
}

impl eframe::App for MetinGoruntuleyiciApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_dropped_files(ctx);
        self.poll_watcher(ctx);

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Dosya Aç").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_file() {
                        self.open_file(path, ctx);
                    }
                }

                ui.separator();

                let previous_decoder = self.decoder;
                egui::ComboBox::from_id_salt("decoder_select")
                    .selected_text(self.decoder.label())
                    .show_ui(ui, |ui| {
                        for &decoder in TextDecoder::ALL {
                            ui.selectable_value(&mut self.decoder, decoder, decoder.label());
                        }
                    });

                if self.decoder != previous_decoder && self.current_path.is_some() {
                    self.redecode();
                }

                ui.separator();

                if let Some(path) = &self.current_path {
                    let display_name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(str::to_owned)
                        .unwrap_or_else(|| path.display().to_string());

                    ui.label(egui::RichText::new(display_name).strong())
                        .on_hover_text(path.display().to_string());
                } else {
                    ui.label(egui::RichText::new("Dosya seçilmedi").weak());
                }
            });
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(err) = &self.error_message {
                ui.colored_label(egui::Color32::from_rgb(220, 80, 80), err);
                ui.separator();
            }

            if self.current_path.is_none() {
                ui.centered_and_justified(|ui| {
                    ui.label(
                        "Salt okunur metin görüntüleyici.\n\
                         Başlamak için 'Dosya Aç' butonuna tıklayın veya bir dosyayı pencereye sürükleyin.",
                    );
                });
                return;
            }

            egui::ScrollArea::both()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Passing an immutable &str slice to TextEdit::multiline keeps it
                    // strictly read-only while preserving text selection and copy.
                    let mut read_only_view: &str = &self.decoded_text;
                    ui.add_sized(
                        ui.available_size(),
                        egui::TextEdit::multiline(&mut read_only_view)
                            .font(egui::TextStyle::Monospace)
                            .desired_width(f32::INFINITY)
                            .frame(false),
                    );
                });
        });
    }
}
