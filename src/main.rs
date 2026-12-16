use eframe::egui;
use std::process::{Child, Command};
use std::sync::{Arc, Mutex};

struct ChatSyncGui {
    server_process: Arc<Mutex<Option<Child>>>,
    server_port: u16,
    status_msg: String,
}

impl Default for ChatSyncGui {
    fn default() -> Self {
        let port = 6975;
        let mut status = "Server berjalan di port 6975".to_string();
        let child = match Command::new("/root/obs-chat-merge-rs/target/release/chatsync")
            .current_dir("/root/obs-chat-merge-rs")
            .spawn()
        {
            Ok(c) => Some(c),
            Err(e) => {
                status = format!("Gagal start server: {}", e);
                None
            }
        };

        Self {
            server_process: Arc::new(Mutex::new(child)),
            server_port: port,
            status_msg: status,
        }
    }
}

impl eframe::App for ChatSyncGui {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("ChatSync Control Panel");
            ui.separator();

            ui.label(format!("Status: {}", self.status_msg));
            ui.add_space(10.0);

            if ui.button("🌐 Buka Overlay OBS di Browser").clicked() {
                let _ = opener::open(format!("http://127.0.0.1:{}", self.server_port));
            }

            if ui.button("⚙️ Buka Pengaturan (Settings)").clicked() {
                let _ = opener::open(format!("http://127.0.0.1:{}/settings", self.server_port));
            }

            if ui.button("💬 Buka Popout Chat Window").clicked() {
                let _ = opener::open(format!("http://127.0.0.1:{}/popout", self.server_port));
            }

            ui.add_space(20.0);
            ui.horizontal(|ui| {
                if ui.button("🔄 Restart Server").clicked() {
                    if let Ok(mut guard) = self.server_process.lock() {
                        if let Some(mut child) = guard.take() {
                            let _ = child.kill();
                        }
                    }
                    match Command::new("/root/obs-chat-merge-rs/target/release/chatsync")
                        .current_dir("/root/obs-chat-merge-rs")
                        .spawn()
                    {
                        Ok(c) => {
                            if let Ok(mut guard) = self.server_process.lock() {
                                *guard = Some(c);
                            }
                            self.status_msg = "Server direstart.".into();
                        }
                        Err(e) => {
                            self.status_msg = format!("Gagal restart: {}", e);
                        }
                    }
                }

                if ui.button("📁 Buka Folder Repo").clicked() {
                    let _ = opener::open("/root/obs-chat-merge-rs");
                }
            });

            ui.add_space(30.0);
            ui.colored_label(egui::Color32::GRAY, "ChatSync v0.1.0 - TikTok & YouTube OBS Chat Merger");
        });
    }
}

impl Drop for ChatSyncGui {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.server_process.lock() {
            if let Some(mut child) = guard.take() {
                let _ = child.kill();
            }
        }
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 320.0])
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "ChatSync Control Panel",
        options,
        Box::new(|_| Ok(Box::new(ChatSyncGui::default()))),
    )
}
