pub mod theme;

use crate::debugger::{self, DebugStepStatus};
use crate::models::{
    AppTab, ConnectionMedium, HashMode, ManifestOffer, TransferAction, TransferStatus,
    TCP_TRANSFER_PORT, UDP_DISCOVERY_PORT,
};
use crate::net::{discovery, http_server, is_valid_ipv4, receiver, sender};
use crate::settings_backup;
use crate::state::SharedState;
use crate::verify;
use chrono::Local;
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Rounding, Stroke, Vec2};
use qrcode::{Color as QrColor, QrCode};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::Duration;

pub struct TShareApp {
    state: SharedState,
    active_tab: AppTab,
    manual_path_input: String,
    port_input: String,
    status_toast: Option<(String, Color32)>,
}

impl TShareApp {
    pub fn new(state: SharedState) -> Self {
        Self {
            state,
            active_tab: AppTab::Share,
            manual_path_input: String::new(),
            port_input: TCP_TRANSFER_PORT.to_string(),
            status_toast: None,
        }
    }

    fn set_toast(&mut self, msg: impl Into<String>, color: Color32) {
        self.status_toast = Some((msg.into(), color));
    }
}

impl eframe::App for TShareApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        theme::apply_netvision_theme(ctx);
        ctx.request_repaint_after(Duration::from_millis(120));

        // 1. TOPBAR (NetVision V3 style)
        egui::TopBottomPanel::top("topbar")
            .exact_height(46.0)
            .frame(
                egui::Frame::none()
                    .fill(theme::BG_PANEL)
                    .stroke(Stroke::new(1.0_f32, theme::BORDER))
                    .inner_margin(egui::Margin::symmetric(14.0, 6.0)),
            )
            .show(ctx, |ui| {
                self.render_topbar(ui);
            });

        // 1b. MID-RUN / CRASH RECOVERY BANNER (if previous session stopped mid-run)
        let show_recovery = self.state.lock().unwrap().session_recovered_dirty;
        if show_recovery {
            egui::TopBottomPanel::top("recovery_banner")
                .exact_height(34.0)
                .frame(
                    egui::Frame::none()
                        .fill(Color32::from_rgb(36, 24, 6))
                        .stroke(Stroke::new(1.0_f32, theme::AMBER))
                        .inner_margin(egui::Margin::symmetric(14.0, 4.0)),
                )
                .show(ctx, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.label(
                            RichText::new(
                                "PREVIOUS SESSION STOPPED MID-RUN — SETTINGS BACKUP READY FOR RESTORE",
                            )
                            .monospace()
                            .strong()
                            .size(11.0)
                            .color(theme::AMBER),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .button(
                                    RichText::new("DISMISS")
                                        .monospace()
                                        .size(10.5)
                                        .color(theme::TEXT_DIM),
                                )
                                .clicked()
                            {
                                self.state.lock().unwrap().session_recovered_dirty = false;
                                settings_backup::clear_session_dirty();
                            }
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("↺ RESTORE BACKUP")
                                            .monospace()
                                            .strong()
                                            .size(10.5)
                                            .color(theme::GREEN),
                                    )
                                    .fill(theme::BG_CARD_SELECTED)
                                    .stroke(Stroke::new(1.0_f32, theme::GREEN)),
                                )
                                .clicked()
                            {
                                match debugger::restore_from_backup(&self.state) {
                                    Ok(ts) => {
                                        self.port_input =
                                            self.state.lock().unwrap().target_port.to_string();
                                        self.set_toast(
                                            format!("Restored settings from backup ({})", ts),
                                            theme::GREEN,
                                        );
                                    }
                                    Err(e) => self.set_toast(e, theme::RED),
                                }
                            }
                        });
                    });
                });
        }

        // 2. FOOTER BAR (NetVision V3 style)
        egui::TopBottomPanel::bottom("footer")
            .exact_height(28.0)
            .frame(
                egui::Frame::none()
                    .fill(theme::BG_PANEL)
                    .stroke(Stroke::new(1.0_f32, theme::BORDER))
                    .inner_margin(egui::Margin::symmetric(14.0, 4.0)),
            )
            .show(ctx, |ui| {
                self.render_footer(ui);
            });

        // 3. MAIN CONTENT
        match self.active_tab {
            AppTab::Share => self.render_share_tab(ctx),
            AppTab::Server => self.render_server_tab(ctx),
            AppTab::Verify => self.render_verify_tab(ctx),
            AppTab::Debug => self.render_debug_tab(ctx),
            AppTab::Settings => self.render_settings_tab(ctx),
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        debugger::stop_auto_debug(&self.state);
        receiver::stop_receiver_server(&self.state);
        http_server::stop_http_server(&self.state);
        discovery::stop_discovery(&self.state);
        if let Ok(s) = self.state.lock() {
            s.cancel_flag.store(true, Ordering::Relaxed);
        }
    }
}

impl TShareApp {
    fn render_topbar(&mut self, ui: &mut egui::Ui) {
        let (local_ip, status, server_running, receiver_running) = {
            let s = self.state.lock().unwrap();
            (
                s.local_ip.clone(),
                s.status,
                s.server_running,
                s.receiver_running,
            )
        };

        ui.horizontal_centered(|ui| {
            // Brand + Live Indicator
            let dot_color = if status.is_active() || server_running || receiver_running {
                theme::GREEN
            } else {
                theme::AMBER
            };
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
            ui.painter().circle_filled(rect.center(), 4.5, dot_color);

            ui.label(
                RichText::new("TSHARE")
                    .monospace()
                    .strong()
                    .size(16.0)
                    .color(theme::GREEN),
            );
            ui.label(
                RichText::new("v2.0")
                    .monospace()
                    .size(10.5)
                    .color(theme::TEXT_DIM),
            );

            ui.add_space(16.0);

            // Simple 5-tab navigation
            let tabs = [
                (AppTab::Share, "P2P SHARE"),
                (AppTab::Server, "LAN SERVER"),
                (AppTab::Verify, "VERIFY"),
                (AppTab::Debug, "AUTO DEBUG"),
                (AppTab::Settings, "SETTINGS"),
            ];

            for (tab, label) in tabs {
                let selected = self.active_tab == tab;
                let btn = egui::Button::new(
                    RichText::new(label)
                        .monospace()
                        .strong()
                        .size(11.5)
                        .color(if selected {
                            theme::GREEN
                        } else {
                            theme::TEXT_DIM
                        }),
                )
                .fill(if selected {
                    theme::BG_CARD_SELECTED
                } else {
                    theme::BG_CARD
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if selected {
                        theme::GREEN
                    } else {
                        theme::BORDER
                    },
                ));

                if ui.add(btn).clicked() {
                    self.active_tab = tab;
                    self.status_toast = None;
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let now = Local::now().format("%H:%M:%S").to_string();
                ui.label(
                    RichText::new(now)
                        .monospace()
                        .size(12.0)
                        .color(theme::TEXT_DIM),
                );
                ui.separator();
                theme::badge(ui, &format!("IP {}", local_ip), theme::CYAN);
                theme::badge(
                    ui,
                    status.label(),
                    match status {
                        TransferStatus::Streaming | TransferStatus::Completed => theme::GREEN,
                        TransferStatus::Listening => theme::CYAN,
                        TransferStatus::Error => theme::RED,
                        _ => theme::AMBER,
                    },
                );
            });
        });
    }

    fn render_footer(&self, ui: &mut egui::Ui) {
        let (status, speed, done, total, recv_on, srv_on, log_len) = {
            let s = self.state.lock().unwrap();
            (
                s.status,
                s.speed_mbps,
                s.transferred_bytes,
                s.total_bytes,
                s.receiver_running,
                s.server_running,
                s.logs.len(),
            )
        };

        ui.horizontal_centered(|ui| {
            ui.label(
                RichText::new(format!("STATE: {}", status.label()))
                    .monospace()
                    .size(10.5)
                    .color(theme::GREEN),
            );
            ui.separator();
            ui.label(
                RichText::new(format!("SPEED: {:.1} MB/s", speed))
                    .monospace()
                    .size(10.5)
                    .color(theme::CYAN),
            );
            ui.separator();
            ui.label(
                RichText::new(format!(
                    "DATA: {} / {}",
                    theme::format_bytes(done),
                    theme::format_bytes(total)
                ))
                .monospace()
                .size(10.5)
                .color(theme::TEXT),
            );
            ui.separator();
            ui.label(
                RichText::new(format!(
                    "RECEIVER: {}",
                    if recv_on { "ON" } else { "OFF" }
                ))
                .monospace()
                .size(10.5)
                .color(if recv_on {
                    theme::GREEN
                } else {
                    theme::TEXT_DIM
                }),
            );
            ui.separator();
            ui.label(
                RichText::new(format!(
                    "HTTP PORTAL: {}",
                    if srv_on { "ON" } else { "OFF" }
                ))
                .monospace()
                .size(10.5)
                .color(if srv_on {
                    theme::GREEN
                } else {
                    theme::TEXT_DIM
                }),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("LOGS: {}", log_len))
                        .monospace()
                        .size(10.5)
                        .color(theme::TEXT_DIM),
                );
            });
        });
    }

    // =========================================================================
    // TAB 1: P2P SHARE (NetVision Sidebar + Main Table & Terminal Log)
    // =========================================================================
    fn render_share_tab(&mut self, ctx: &egui::Context) {
        // Left Sidebar
        egui::SidePanel::left("share_sidebar")
            .exact_width(275.0)
            .frame(
                egui::Frame::none()
                    .fill(theme::BG_PANEL)
                    .stroke(Stroke::new(1.0_f32, theme::BORDER))
                    .inner_margin(egui::Margin::same(12.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.render_share_sidebar(ui);
                });
            });

        // Main Center Panel
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::same(14.0)),
            )
            .show(ctx, |ui| {
                self.render_share_main(ui);
            });
    }

    fn render_share_sidebar(&mut self, ui: &mut egui::Ui) {
        // 1. ACTION (SEND / RECEIVE)
        ui.label(
            RichText::new("MODE // ACTION")
                .monospace()
                .strong()
                .size(11.0)
                .color(theme::TEXT_DIM),
        );
        ui.add_space(4.0);
        let current_action = self.state.lock().unwrap().action;
        ui.horizontal(|ui| {
            for act in [TransferAction::Send, TransferAction::Receive] {
                let sel = current_action == act;
                let btn = egui::Button::new(
                    RichText::new(act.as_str())
                        .monospace()
                        .strong()
                        .size(11.5)
                        .color(if sel { theme::GREEN } else { theme::TEXT_DIM }),
                )
                .min_size(Vec2::new(118.0, 28.0))
                .fill(if sel {
                    theme::BG_CARD_SELECTED
                } else {
                    theme::BG_CARD
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if sel { theme::GREEN } else { theme::BORDER },
                ));
                if ui.add(btn).clicked() {
                    let mut s = self.state.lock().unwrap();
                    s.action = act;
                }
            }
        });

        ui.add_space(12.0);

        // 2. CONNECTION MEDIUM (WIFI / ETHERNET / BLE)
        ui.label(
            RichText::new("MEDIUM // LINK")
                .monospace()
                .strong()
                .size(11.0)
                .color(theme::TEXT_DIM),
        );
        ui.add_space(4.0);
        let current_med = self.state.lock().unwrap().medium;
        ui.horizontal(|ui| {
            for med in [
                ConnectionMedium::Wifi,
                ConnectionMedium::Ethernet,
                ConnectionMedium::Ble,
            ] {
                let sel = current_med == med;
                let btn = egui::Button::new(
                    RichText::new(med.as_str())
                        .monospace()
                        .strong()
                        .size(10.5)
                        .color(if sel { theme::CYAN } else { theme::TEXT_DIM }),
                )
                .min_size(Vec2::new(76.0, 26.0))
                .fill(if sel {
                    theme::BG_CARD_SELECTED
                } else {
                    theme::BG_CARD
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if sel { theme::CYAN } else { theme::BORDER },
                ));
                if ui.add(btn).clicked() {
                    self.state.lock().unwrap().medium = med;
                }
            }
        });

        ui.add_space(12.0);

        // 3. INTEGRITY MODE
        ui.label(
            RichText::new("INTEGRITY // HASH")
                .monospace()
                .strong()
                .size(11.0)
                .color(theme::TEXT_DIM),
        );
        ui.add_space(4.0);
        let current_hash = self.state.lock().unwrap().hash_mode;
        ui.horizontal(|ui| {
            for hm in [HashMode::Crc32, HashMode::Sha256, HashMode::Turbo] {
                let sel = current_hash == hm;
                let short = match hm {
                    HashMode::Crc32 => "CRC32",
                    HashMode::Sha256 => "SHA256",
                    HashMode::Turbo => "TURBO",
                };
                let btn = egui::Button::new(
                    RichText::new(short)
                        .monospace()
                        .strong()
                        .size(10.5)
                        .color(if sel { theme::GREEN } else { theme::TEXT_DIM }),
                )
                .min_size(Vec2::new(76.0, 26.0))
                .fill(if sel {
                    theme::BG_CARD_SELECTED
                } else {
                    theme::BG_CARD
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if sel { theme::GREEN } else { theme::BORDER },
                ));
                if ui.add(btn).clicked() {
                    self.state.lock().unwrap().hash_mode = hm;
                }
            }
        });

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        // 4. TARGET PEER IP & PORT
        ui.label(
            RichText::new("TARGET // MANUAL CONNECT")
                .monospace()
                .strong()
                .size(11.0)
                .color(theme::TEXT_DIM),
        );
        ui.add_space(4.0);

        let mut ip_val = self.state.lock().unwrap().target_ip.clone();
        ui.horizontal(|ui| {
            ui.label(RichText::new("IP:").monospace().size(11.0).color(theme::TEXT_DIM));
            if ui
                .add(
                    egui::TextEdit::singleline(&mut ip_val)
                        .hint_text("192.168.1.x or 127.0.0.1")
                        .font(egui::TextStyle::Monospace)
                        .desired_width(145.0),
                )
                .changed()
            {
                self.state.lock().unwrap().target_ip = ip_val.clone();
            }
            if ui
                .add(
                    egui::TextEdit::singleline(&mut self.port_input)
                        .font(egui::TextStyle::Monospace)
                        .desired_width(50.0),
                )
                .changed()
            {
                if let Ok(p) = self.port_input.trim().parse::<u16>() {
                    self.state.lock().unwrap().target_port = p;
                }
            }
        });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui
                .button(RichText::new("127.0.0.1 LOOPBACK").monospace().size(10.5))
                .clicked()
            {
                self.state.lock().unwrap().target_ip = "127.0.0.1".to_string();
            }
            if ui
                .button(RichText::new("CLEAR").monospace().size(10.5).color(theme::TEXT_DIM))
                .clicked()
            {
                self.state.lock().unwrap().target_ip.clear();
            }
        });

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        // 5. LAN PEER DISCOVERY
        let (disc_running, peers) = {
            let s = self.state.lock().unwrap();
            (s.discovery_running, s.peers.clone())
        };

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("LAN PEERS ({})", peers.len()))
                    .monospace()
                    .strong()
                    .size(11.0)
                    .color(theme::TEXT_DIM),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let lbl = if disc_running { "STOP" } else { "SCAN" };
                if ui
                    .button(
                        RichText::new(lbl)
                            .monospace()
                            .strong()
                            .size(10.5)
                            .color(if disc_running {
                                theme::AMBER
                            } else {
                                theme::GREEN
                            }),
                    )
                    .clicked()
                {
                    if disc_running {
                        discovery::stop_discovery(&self.state);
                    } else {
                        discovery::start_discovery(self.state.clone());
                    }
                }
            });
        });

        ui.add_space(6.0);
        if peers.is_empty() {
            theme::card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(if disc_running {
                        "Scanning LAN UDP:50002..."
                    } else {
                        "No peers discovered.\nClick SCAN or enter IP above."
                    })
                    .monospace()
                    .size(10.5)
                    .color(theme::TEXT_DIM),
                );
            });
        } else {
            for peer in peers {
                let is_sel = self.state.lock().unwrap().target_ip == peer.ip;
                egui::Frame::none()
                    .fill(if is_sel {
                        theme::BG_CARD_SELECTED
                    } else {
                        theme::BG_CARD
                    })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if is_sel { theme::GREEN } else { theme::BORDER },
                    ))
                    .rounding(Rounding::same(2.0))
                    .inner_margin(egui::Margin::same(8.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(&peer.name)
                                        .monospace()
                                        .strong()
                                        .size(11.5)
                                        .color(theme::GREEN),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{}:{} [{}]",
                                        peer.ip, peer.port, peer.medium
                                    ))
                                    .monospace()
                                    .size(10.0)
                                    .color(theme::TEXT_DIM),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button(RichText::new("USE").monospace().size(10.0)).clicked()
                                    {
                                        let mut s = self.state.lock().unwrap();
                                        s.target_ip = peer.ip.clone();
                                        s.target_port = peer.port;
                                        self.port_input = peer.port.to_string();
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(4.0);
            }
        }
    }

    fn render_share_main(&mut self, ui: &mut egui::Ui) {
        // Optional toast banner
        if let Some((msg, color)) = &self.status_toast {
            let msg_clone = msg.clone();
            let col = *color;
            egui::Frame::none()
                .fill(theme::BG_CARD)
                .stroke(Stroke::new(1.0_f32, col))
                .rounding(Rounding::same(2.0))
                .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(msg_clone).monospace().size(11.5).color(col));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("X").clicked() {
                                self.status_toast = None;
                            }
                        });
                    });
                });
            ui.add_space(8.0);
        }

        // Incoming Offer Banner (if pending)
        let offer_info = {
            let s = self.state.lock().unwrap();
            s.pending_offer.as_ref().map(|o| {
                (
                    o.peer_name.clone(),
                    o.peer_ip.clone(),
                    o.total_files,
                    o.total_bytes,
                    o.hash_mode.clone(),
                )
            })
        };

        if let Some((pname, pip, tfiles, tbytes, hmode)) = offer_info {
            egui::Frame::none()
                .fill(theme::BG_CARD_SELECTED)
                .stroke(Stroke::new(1.5_f32, theme::GREEN))
                .rounding(Rounding::same(3.0))
                .inner_margin(egui::Margin::same(12.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "INCOMING TRANSFER OFFER FROM {} ({})",
                                    pname, pip
                                ))
                                .monospace()
                                .strong()
                                .size(12.5)
                                .color(theme::GREEN),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{} file(s) • {} • Hash: {}",
                                    tfiles,
                                    theme::format_bytes(tbytes),
                                    hmode.to_uppercase()
                                ))
                                .monospace()
                                .size(11.0)
                                .color(theme::TEXT),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .button(
                                    RichText::new("ACCEPT")
                                        .monospace()
                                        .strong()
                                        .color(theme::GREEN),
                                )
                                .clicked()
                            {
                                let mut s = self.state.lock().unwrap();
                                if let Some(mut offer) = s.pending_offer.take() {
                                    offer.respond(true);
                                }
                            }
                            if ui
                                .button(
                                    RichText::new("DECLINE")
                                        .monospace()
                                        .strong()
                                        .color(theme::RED),
                                )
                                .clicked()
                            {
                                let mut s = self.state.lock().unwrap();
                                if let Some(mut offer) = s.pending_offer.take() {
                                    offer.respond(false);
                                }
                            }
                        });
                    });
                });
            ui.add_space(10.0);
        }

        // Top Telemetry & Action Strip
        let (action, status, progress, speed, done, total, eta, cur_idx, tot_files, cur_file) = {
            let s = self.state.lock().unwrap();
            (
                s.action,
                s.status,
                s.progress_fraction(),
                s.speed_mbps,
                s.transferred_bytes,
                s.total_bytes,
                s.eta_seconds,
                s.current_file_index,
                s.total_files,
                s.current_file_name.clone(),
            )
        };

        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "TRANSFER TELEMETRY // {} [{}]",
                            action.as_str(),
                            status.label()
                        ))
                        .monospace()
                        .strong()
                        .size(12.0)
                        .color(theme::GREEN),
                    );
                    let sub = if tot_files > 0 {
                        format!(
                            "File {}/{}: {}  |  {:.1} MB/s  |  {} / {}  |  ETA {}s",
                            cur_idx,
                            tot_files,
                            cur_file,
                            speed,
                            theme::format_bytes(done),
                            theme::format_bytes(total),
                            eta
                        )
                    } else {
                        "Ready. Stage files & set Target IP to send, or start Receiver to listen."
                            .to_string()
                    };
                    ui.label(RichText::new(sub).monospace().size(11.0).color(theme::TEXT_DIM));
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if status.is_active() {
                        if ui
                            .button(
                                RichText::new("CANCEL TRANSFER")
                                    .monospace()
                                    .strong()
                                    .color(theme::RED),
                            )
                            .clicked()
                        {
                            let s = self.state.lock().unwrap();
                            s.cancel_flag.store(true, Ordering::Relaxed);
                        }
                    } else if action == TransferAction::Send {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("▶ START TRANSFER")
                                        .monospace()
                                        .strong()
                                        .size(12.0)
                                        .color(theme::GREEN),
                                )
                                .fill(theme::BG_CARD_SELECTED)
                                .stroke(Stroke::new(1.0_f32, theme::GREEN)),
                            )
                            .clicked()
                        {
                            let (ip, has_files) = {
                                let s = self.state.lock().unwrap();
                                (s.target_ip.trim().to_string(), !s.staged_files.is_empty())
                            };
                            if !has_files {
                                self.set_toast(
                                    "Stage at least one file (or click + SAMPLE) before sending.",
                                    theme::AMBER,
                                );
                            } else if !is_valid_ipv4(&ip) {
                                self.set_toast(
                                    format!(
                                        "Invalid IPv4 address: '{}'. Use e.g. 192.168.1.100 or 127.0.0.1",
                                        ip
                                    ),
                                    theme::RED,
                                );
                            } else {
                                self.status_toast = None;
                                let _ = debugger::backup_current_settings(
                                    &self.state,
                                    "before_send_transfer",
                                );
                                sender::spawn_send_transfer(self.state.clone());
                            }
                        }
                    } else {
                        let recv_on = self.state.lock().unwrap().receiver_running;
                        let lbl = if recv_on {
                            "■ STOP RECEIVER"
                        } else {
                            "▶ START RECEIVER"
                        };
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(lbl)
                                        .monospace()
                                        .strong()
                                        .size(12.0)
                                        .color(if recv_on {
                                            theme::RED
                                        } else {
                                            theme::GREEN
                                        }),
                                )
                                .fill(theme::BG_CARD_SELECTED)
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if recv_on { theme::RED } else { theme::GREEN },
                                )),
                            )
                            .clicked()
                        {
                            if recv_on {
                                receiver::stop_receiver_server(&self.state);
                            } else {
                                let _ = debugger::backup_current_settings(
                                    &self.state,
                                    "before_start_receiver",
                                );
                                let port = self.state.lock().unwrap().target_port;
                                receiver::start_receiver_server(self.state.clone(), port);
                            }
                        }
                    }
                });
            });

            ui.add_space(8.0);
            let bar = egui::ProgressBar::new(progress)
                .desired_height(10.0)
                .fill(theme::GREEN_DIM);
            ui.add(bar);
        });

        ui.add_space(10.0);

        // Middle Section: Staged Files (SEND) or Receiver Control (RECEIVE)
        if action == TransferAction::Send {
            theme::card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let count = self.state.lock().unwrap().staged_files.len();
                    ui.label(
                        RichText::new(format!("STAGED FILES ({})", count))
                            .monospace()
                            .strong()
                            .size(11.5)
                            .color(theme::TEXT_DIM),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(RichText::new("CLEAR").monospace().size(10.5).color(theme::RED))
                            .clicked()
                        {
                            self.state.lock().unwrap().staged_files.clear();
                        }
                        if ui
                            .button(
                                RichText::new("+ SAMPLE")
                                    .monospace()
                                    .strong()
                                    .size(10.5)
                                    .color(theme::CYAN),
                            )
                            .clicked()
                        {
                            self.state.lock().unwrap().add_sample_file();
                        }
                        if ui
                            .button(RichText::new("+ FOLDER").monospace().size(10.5))
                            .clicked()
                        {
                            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                self.state.lock().unwrap().add_path(dir);
                            }
                        }
                        if ui
                            .button(RichText::new("+ FILES").monospace().size(10.5))
                            .clicked()
                        {
                            if let Some(files) = rfd::FileDialog::new().pick_files() {
                                let mut s = self.state.lock().unwrap();
                                for f in files {
                                    s.add_path(f);
                                }
                            }
                        }
                    });
                });

                ui.add_space(6.0);

                // Direct Manual Path Input
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.manual_path_input)
                            .hint_text("Direct path (e.g. /home/user/file.zip or C:\\file.bin)")
                            .font(egui::TextStyle::Monospace)
                            .desired_width(ui.available_width() - 80.0),
                    );
                    if ui
                        .button(RichText::new("ADD PATH").monospace().size(10.5))
                        .clicked()
                    {
                        let p = PathBuf::from(self.manual_path_input.trim());
                        if self.state.lock().unwrap().add_path(p) {
                            self.manual_path_input.clear();
                            self.status_toast = None;
                        } else {
                            self.set_toast("Path does not exist on disk.", theme::RED);
                        }
                    }
                });

                ui.add_space(6.0);

                let files = self.state.lock().unwrap().staged_files.clone();
                let mut remove_idx = None;
                egui::ScrollArea::vertical()
                    .id_salt("staged_files_scroll")
                    .max_height(155.0)
                    .show(ui, |ui| {
                        if files.is_empty() {
                            ui.label(
                                RichText::new(
                                    "No files staged. Click + FILES, + FOLDER, or + SAMPLE.",
                                )
                                .monospace()
                                .size(11.0)
                                .color(theme::TEXT_DIM),
                            );
                        } else {
                            for (idx, item) in files.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    let tag = if item.is_dir { "[DIR]" } else { "[FILE]" };
                                    ui.label(
                                        RichText::new(tag)
                                            .monospace()
                                            .size(10.5)
                                            .color(theme::CYAN),
                                    );
                                    ui.label(
                                        RichText::new(&item.name)
                                            .monospace()
                                            .size(11.5)
                                            .color(theme::TEXT),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .small_button(
                                                    RichText::new("X")
                                                        .monospace()
                                                        .color(theme::RED),
                                                )
                                                .clicked()
                                            {
                                                remove_idx = Some(idx);
                                            }
                                            ui.label(
                                                RichText::new(theme::format_bytes(item.size))
                                                    .monospace()
                                                    .size(10.5)
                                                    .color(theme::TEXT_DIM),
                                            );
                                        },
                                    );
                                });
                            }
                        }
                    });
                if let Some(i) = remove_idx {
                    self.state.lock().unwrap().staged_files.remove(i);
                }
            });
        } else {
            // RECEIVE PANEL
            let (recv_on, dl_dir, port) = {
                let s = self.state.lock().unwrap();
                (
                    s.receiver_running,
                    s.download_dir.display().to_string(),
                    s.target_port,
                )
            };
            theme::card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("RECEIVER NODE STATUS")
                            .monospace()
                            .strong()
                            .size(11.5)
                            .color(theme::TEXT_DIM),
                    );
                    theme::badge(
                        ui,
                        if recv_on { "LISTENING" } else { "STOPPED" },
                        if recv_on { theme::GREEN } else { theme::AMBER },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(
                                RichText::new("SIMULATE OFFER")
                                    .monospace()
                                    .size(10.5)
                                    .color(theme::CYAN),
                            )
                            .clicked()
                        {
                            let (tx, _rx) = mpsc::channel::<bool>();
                            let mut s = self.state.lock().unwrap();
                            s.pending_offer = Some(ManifestOffer {
                                peer_name: "Test-Peer (Loopback)".into(),
                                peer_ip: "127.0.0.1".into(),
                                hash_mode: "crc32".into(),
                                total_files: 2,
                                total_bytes: 25 * 1_048_576,
                                decision_tx: Some(tx),
                            });
                            s.log("Simulated incoming transfer offer for testing.");
                        }
                    });
                });
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("TCP LISTEN PORT : {}", port))
                        .monospace()
                        .size(11.5)
                        .color(theme::TEXT),
                );
                ui.label(
                    RichText::new(format!("SAVE DIRECTORY  : {}", dl_dir))
                        .monospace()
                        .size(11.5)
                        .color(theme::CYAN),
                );
            });
        }

        ui.add_space(10.0);

        // Bottom Section: Rolling Terminal Log
        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("PROTOCOL TERMINAL LOG")
                        .monospace()
                        .strong()
                        .size(11.0)
                        .color(theme::TEXT_DIM),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(RichText::new("CLEAR LOGS").monospace().size(10.0))
                        .clicked()
                    {
                        self.state.lock().unwrap().logs.clear();
                    }
                });
            });
            ui.add_space(4.0);
            let logs: Vec<String> = self.state.lock().unwrap().logs.iter().cloned().collect();
            egui::ScrollArea::vertical()
                .id_salt("terminal_logs_scroll")
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for line in logs {
                        let color = if line.contains("error") || line.contains("Failed") {
                            theme::RED
                        } else if line.contains("complete") || line.contains("Saved") {
                            theme::GREEN
                        } else {
                            theme::TEXT
                        };
                        ui.label(RichText::new(line).monospace().size(11.0).color(color));
                    }
                });
        });
    }

    // =========================================================================
    // TAB 2: LAN HTTP SERVER + PURE-RUST QR CODE
    // =========================================================================
    fn render_server_tab(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                let (running, url, shared_dir, mut allow_uploads, files) = {
                    let s = self.state.lock().unwrap();
                    (
                        s.server_running,
                        s.portal_url(),
                        s.shared_dir.display().to_string(),
                        s.allow_uploads,
                        s.hosted_files.clone(),
                    )
                };

                // Top Server Control Card
                theme::card_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("EMBEDDED LAN HTTP FILE SERVER")
                                        .monospace()
                                        .strong()
                                        .size(13.0)
                                        .color(theme::GREEN),
                                );
                                theme::badge(
                                    ui,
                                    if running { "RUNNING" } else { "STOPPED" },
                                    if running { theme::GREEN } else { theme::AMBER },
                                );
                            });
                            ui.label(
                                RichText::new(format!("PORTAL URL: {}", url))
                                    .monospace()
                                    .size(11.5)
                                    .color(theme::CYAN),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let lbl = if running {
                                "■ STOP SERVER"
                            } else {
                                "▶ START SERVER"
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(lbl)
                                            .monospace()
                                            .strong()
                                            .size(12.0)
                                            .color(if running {
                                                theme::RED
                                            } else {
                                                theme::GREEN
                                            }),
                                    )
                                    .fill(theme::BG_CARD_SELECTED)
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        if running { theme::RED } else { theme::GREEN },
                                    )),
                                )
                                .clicked()
                            {
                                if running {
                                    http_server::stop_http_server(&self.state);
                                } else {
                                    let _ = debugger::backup_current_settings(
                                        &self.state,
                                        "before_start_http_server",
                                    );
                                    http_server::start_http_server(self.state.clone());
                                }
                            }
                        });
                    });
                });

                ui.add_space(12.0);

                ui.columns(2, |cols| {
                    // Left: QR Code
                    theme::card_frame().show(&mut cols[0], |ui| {
                        ui.label(
                            RichText::new("MOBILE QR ACCESS")
                                .monospace()
                                .strong()
                                .size(11.5)
                                .color(theme::TEXT_DIM),
                        );
                        ui.add_space(10.0);
                        ui.vertical_centered(|ui| {
                            paint_qr_code(ui, &url, 190.0);
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(&url)
                                    .monospace()
                                    .strong()
                                    .size(12.0)
                                    .color(theme::GREEN),
                            );
                            ui.label(
                                RichText::new("Scan with phone camera to download or upload files")
                                    .monospace()
                                    .size(10.5)
                                    .color(theme::TEXT_DIM),
                            );
                        });
                    });

                    // Right: Shared Folder + Hosted Files
                    theme::card_frame().show(&mut cols[1], |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("SHARED FOLDER")
                                    .monospace()
                                    .strong()
                                    .size(11.5)
                                    .color(theme::TEXT_DIM),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .button(RichText::new("CHANGE FOLDER").monospace().size(10.5))
                                        .clicked()
                                    {
                                        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                            let mut s = self.state.lock().unwrap();
                                            s.shared_dir = dir;
                                            s.refresh_hosted_files();
                                        }
                                    }
                                    if ui
                                        .button(RichText::new("REFRESH").monospace().size(10.5))
                                        .clicked()
                                    {
                                        self.state.lock().unwrap().refresh_hosted_files();
                                    }
                                },
                            );
                        });
                        ui.label(
                            RichText::new(shared_dir)
                                .monospace()
                                .size(11.0)
                                .color(theme::CYAN),
                        );
                        ui.add_space(6.0);
                        if ui
                            .checkbox(
                                &mut allow_uploads,
                                RichText::new("Allow mobile browser uploads")
                                    .monospace()
                                    .size(11.5),
                            )
                            .changed()
                        {
                            self.state.lock().unwrap().allow_uploads = allow_uploads;
                        }
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!("HOSTED FILES ({})", files.len()))
                                .monospace()
                                .strong()
                                .size(11.0)
                                .color(theme::TEXT_DIM),
                        );
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical()
                            .id_salt("hosted_files_scroll")
                            .max_height(260.0)
                            .show(ui, |ui| {
                                if files.is_empty() {
                                    ui.label(
                                        RichText::new("No files in shared folder.")
                                            .monospace()
                                            .size(11.0)
                                            .color(theme::TEXT_DIM),
                                    );
                                } else {
                                    for f in files {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(&f.name)
                                                    .monospace()
                                                    .size(11.5)
                                                    .color(theme::TEXT),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        RichText::new(theme::format_bytes(f.size))
                                                            .monospace()
                                                            .size(10.5)
                                                            .color(theme::TEXT_DIM),
                                                    );
                                                },
                                            );
                                        });
                                    }
                                }
                            });
                    });
                });
            });
    }

    // =========================================================================
    // TAB 3: PAIRWISE SHA-256 VERIFIER
    // =========================================================================
    fn render_verify_tab(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                let (mut orig, mut recv, running, progress, result) = {
                    let s = self.state.lock().unwrap();
                    (
                        s.verify_original.clone(),
                        s.verify_received.clone(),
                        s.verify_running,
                        s.verify_progress,
                        s.verify_result.clone(),
                    )
                };

                theme::card_frame().show(ui, |ui| {
                    ui.label(
                        RichText::new("PAIRWISE SHA-256 CRYPTOGRAPHIC AUDIT")
                            .monospace()
                            .strong()
                            .size(13.0)
                            .color(theme::GREEN),
                    );
                    ui.label(
                        RichText::new(
                            "Compare two files chunk-by-chunk to verify 100% bit-for-bit integrity.",
                        )
                        .monospace()
                        .size(11.0)
                        .color(theme::TEXT_DIM),
                    );
                    ui.add_space(12.0);

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("ORIGINAL:")
                                .monospace()
                                .size(11.5)
                                .color(theme::TEXT_DIM),
                        );
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut orig)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_width(ui.available_width() - 100.0),
                            )
                            .changed()
                        {
                            self.state.lock().unwrap().verify_original = orig.clone();
                        }
                        if ui.button(RichText::new("BROWSE").monospace().size(11.0)).clicked() {
                            if let Some(p) = rfd::FileDialog::new().pick_file() {
                                self.state.lock().unwrap().verify_original =
                                    p.display().to_string();
                            }
                        }
                    });

                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("RECEIVED:")
                                .monospace()
                                .size(11.5)
                                .color(theme::TEXT_DIM),
                        );
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut recv)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_width(ui.available_width() - 100.0),
                            )
                            .changed()
                        {
                            self.state.lock().unwrap().verify_received = recv.clone();
                        }
                        if ui.button(RichText::new("BROWSE").monospace().size(11.0)).clicked() {
                            if let Some(p) = rfd::FileDialog::new().pick_file() {
                                self.state.lock().unwrap().verify_received =
                                    p.display().to_string();
                            }
                        }
                    });

                    ui.add_space(12.0);

                    ui.horizontal(|ui| {
                        let enabled = !running && !orig.trim().is_empty() && !recv.trim().is_empty();
                        if ui
                            .add_enabled(
                                enabled,
                                egui::Button::new(
                                    RichText::new(if running {
                                        "HASHING..."
                                    } else {
                                        "▶ RUN SHA-256 AUDIT"
                                    })
                                    .monospace()
                                    .strong()
                                    .color(theme::GREEN),
                                )
                                .fill(theme::BG_CARD_SELECTED)
                                .stroke(Stroke::new(1.0_f32, theme::GREEN)),
                            )
                            .clicked()
                        {
                            verify::spawn_verify(self.state.clone(), orig.clone(), recv.clone());
                        }
                        if ui.button(RichText::new("RESET").monospace().size(11.0)).clicked() {
                            let mut s = self.state.lock().unwrap();
                            s.verify_original.clear();
                            s.verify_received.clear();
                            s.verify_result = None;
                            s.verify_progress = 0.0;
                        }
                    });

                    if running || progress > 0.0 {
                        ui.add_space(8.0);
                        ui.add(
                            egui::ProgressBar::new(progress)
                                .desired_height(8.0)
                                .fill(theme::CYAN),
                        );
                    }
                });

                if let Some(res) = result {
                    ui.add_space(12.0);
                    let border_col = if !res.success || !res.matched {
                        theme::RED
                    } else {
                        theme::GREEN
                    };
                    egui::Frame::none()
                        .fill(theme::BG_CARD)
                        .stroke(Stroke::new(1.5_f32, border_col))
                        .rounding(Rounding::same(3.0))
                        .inner_margin(egui::Margin::same(14.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("AUDIT VERDICT: {}", res.status))
                                        .monospace()
                                        .strong()
                                        .size(14.0)
                                        .color(border_col),
                                );
                                if res.success {
                                    ui.label(
                                        RichText::new(format!("({:.3}s)", res.duration_sec))
                                            .monospace()
                                            .size(11.0)
                                            .color(theme::TEXT_DIM),
                                    );
                                }
                            });
                            ui.add_space(8.0);
                            if let Some(err) = res.error {
                                ui.label(RichText::new(err).monospace().color(theme::RED));
                            } else {
                                ui.label(
                                    RichText::new(format!(
                                        "ORIGINAL ({} — {}):\n  {}",
                                        res.original_name,
                                        theme::format_bytes(res.original_size),
                                        res.original_hash
                                    ))
                                    .monospace()
                                    .size(11.5)
                                    .color(theme::TEXT),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(format!(
                                        "RECEIVED ({} — {}):\n  {}",
                                        res.received_name,
                                        theme::format_bytes(res.received_size),
                                        res.received_hash
                                    ))
                                    .monospace()
                                    .size(11.5)
                                    .color(if res.matched {
                                        theme::GREEN
                                    } else {
                                        theme::RED
                                    }),
                                );
                            }
                        });
                }
            });
    }

    // =========================================================================
    // TAB 4: SETTINGS & DIAGNOSTICS
    // =========================================================================
    fn render_settings_tab(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                let (dl_dir, mut auto_accept, hash_mode, hostname, local_ip, port, http_port) = {
                    let s = self.state.lock().unwrap();
                    (
                        s.download_dir.display().to_string(),
                        s.auto_accept,
                        s.hash_mode,
                        s.hostname.clone(),
                        s.local_ip.clone(),
                        s.target_port,
                        s.server_port,
                    )
                };

                theme::card_frame().show(ui, |ui| {
                    ui.label(
                        RichText::new("STORAGE & TRANSFER SETTINGS")
                            .monospace()
                            .strong()
                            .size(13.0)
                            .color(theme::GREEN),
                    );
                    ui.add_space(10.0);

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("DOWNLOAD DIR:")
                                .monospace()
                                .size(11.5)
                                .color(theme::TEXT_DIM),
                        );
                        ui.label(
                            RichText::new(&dl_dir)
                                .monospace()
                                .size(11.5)
                                .color(theme::CYAN),
                        );
                        if ui.button(RichText::new("BROWSE").monospace().size(11.0)).clicked() {
                            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                self.state.lock().unwrap().download_dir = dir;
                            }
                        }
                    });

                    ui.add_space(8.0);
                    if ui
                        .checkbox(
                            &mut auto_accept,
                            RichText::new("Auto-accept incoming P2P transfers without prompt")
                                .monospace()
                                .size(11.5),
                        )
                        .changed()
                    {
                        self.state.lock().unwrap().auto_accept = auto_accept;
                    }

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("DEFAULT INTEGRITY:")
                                .monospace()
                                .size(11.5)
                                .color(theme::TEXT_DIM),
                        );
                        for hm in [HashMode::Crc32, HashMode::Sha256, HashMode::Turbo] {
                            let sel = hash_mode == hm;
                            if ui
                                .selectable_label(
                                    sel,
                                    RichText::new(hm.label()).monospace().size(11.5),
                                )
                                .clicked()
                            {
                                self.state.lock().unwrap().hash_mode = hm;
                            }
                        }
                    });
                });

                ui.add_space(12.0);

                theme::card_frame().show(ui, |ui| {
                    ui.label(
                        RichText::new("SYSTEM DIAGNOSTICS")
                            .monospace()
                            .strong()
                            .size(13.0)
                            .color(theme::GREEN),
                    );
                    ui.add_space(8.0);
                    let rows = [
                        ("ENGINE", "Pure Native Rust + egui (Zero WebView / Zero Flutter)"),
                        ("OS / ARCH", &format!("{} / {}", std::env::consts::OS, std::env::consts::ARCH)),
                        ("HOSTNAME", &hostname),
                        ("PRIMARY IPv4", &local_ip),
                        ("P2P TCP PORT", &port.to_string()),
                        ("UDP DISCOVERY", &UDP_DISCOVERY_PORT.to_string()),
                        ("LAN HTTP PORT", &http_port.to_string()),
                    ];
                    for (k, v) in rows {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{:<16}", k))
                                    .monospace()
                                    .size(11.5)
                                    .color(theme::TEXT_DIM),
                            );
                            ui.label(
                                RichText::new(v)
                                    .monospace()
                                    .size(11.5)
                                    .color(theme::TEXT),
                            );
                        });
                    }
                });

                ui.add_space(12.0);

                // Settings Backup & Restore Card
                let (has_backup, last_bk) = {
                    let s = self.state.lock().unwrap();
                    (s.has_backup, s.last_backup_time.clone())
                };
                theme::card_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("SETTINGS BACKUP & CRASH-SAFE RESTORE")
                                    .monospace()
                                    .strong()
                                    .size(13.0)
                                    .color(theme::GREEN),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "BACKUP FILE: {}",
                                    settings_backup::backup_file_path().display()
                                ))
                                .monospace()
                                .size(10.5)
                                .color(theme::CYAN),
                            );
                            ui.label(
                                RichText::new(match &last_bk {
                                    Some(ts) => format!("LAST BACKUP: {}", ts),
                                    None => "LAST BACKUP: None yet (created automatically before every run)".into(),
                                })
                                .monospace()
                                .size(10.5)
                                .color(theme::TEXT_DIM),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    has_backup,
                                    egui::Button::new(
                                        RichText::new("↺ RESTORE BACKUP")
                                            .monospace()
                                            .strong()
                                            .size(11.5)
                                            .color(theme::AMBER),
                                    )
                                    .fill(theme::BG_CARD_SELECTED)
                                    .stroke(Stroke::new(1.0_f32, theme::AMBER)),
                                )
                                .clicked()
                            {
                                match debugger::restore_from_backup(&self.state) {
                                    Ok(ts) => {
                                        self.port_input =
                                            self.state.lock().unwrap().target_port.to_string();
                                        self.set_toast(
                                            format!("Settings restored from backup ({})", ts),
                                            theme::GREEN,
                                        );
                                    }
                                    Err(e) => self.set_toast(e, theme::RED),
                                }
                            }
                            if ui
                                .button(
                                    RichText::new("BACKUP NOW")
                                        .monospace()
                                        .strong()
                                        .size(11.5)
                                        .color(theme::GREEN),
                                )
                                .clicked()
                            {
                                match debugger::backup_current_settings(&self.state, "manual") {
                                    Ok(ts) => self.set_toast(
                                        format!("Manual backup saved ({})", ts),
                                        theme::GREEN,
                                    ),
                                    Err(e) => self.set_toast(e, theme::RED),
                                }
                            }
                        });
                    });
                });
            });
    }

    // =========================================================================
    // TAB 5: AUTO DEBUG ALL SETTINGS + STOP + CRASH-SAFE RESTORE
    // =========================================================================
    fn render_debug_tab(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                // Toast feedback
                if let Some((msg, color)) = &self.status_toast {
                    let msg_clone = msg.clone();
                    let col = *color;
                    egui::Frame::none()
                        .fill(theme::BG_CARD)
                        .stroke(Stroke::new(1.0_f32, col))
                        .rounding(Rounding::same(2.0))
                        .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(msg_clone).monospace().size(11.5).color(col));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("X").clicked() {
                                            self.status_toast = None;
                                        }
                                    },
                                );
                            });
                        });
                    ui.add_space(8.0);
                }

                let (debug_running, has_backup, last_bk, steps) = {
                    let s = self.state.lock().unwrap();
                    (
                        s.debug_running,
                        s.has_backup,
                        s.last_backup_time.clone(),
                        s.debug_steps.clone(),
                    )
                };

                // Top Control Strip: AUTO DEBUG ALL | STOP | RESTORE BACKUP
                theme::card_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("AUTOMATIC SETTINGS DEBUGGER & RECOVERY")
                                        .monospace()
                                        .strong()
                                        .size(13.0)
                                        .color(theme::GREEN),
                                );
                                theme::badge(
                                    ui,
                                    if debug_running { "RUNNING" } else { "READY" },
                                    if debug_running {
                                        theme::CYAN
                                    } else {
                                        theme::GREEN
                                    },
                                );
                            });
                            ui.label(
                                RichText::new(
                                    "Automatically backs up all settings BEFORE running. Safe to STOP mid-run and RESTORE anytime.",
                                )
                                .monospace()
                                .size(11.0)
                                .color(theme::TEXT_DIM),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "BACKUP: {} ({})",
                                    last_bk.as_deref().unwrap_or("Will auto-create on start"),
                                    settings_backup::backup_file_path().display()
                                ))
                                .monospace()
                                .size(10.5)
                                .color(theme::CYAN),
                            );
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // RESTORE BUTTON (always available when backup exists, even if stopped mid-run)
                            if ui
                                .add_enabled(
                                    has_backup,
                                    egui::Button::new(
                                        RichText::new("↺ RESTORE")
                                            .monospace()
                                            .strong()
                                            .size(12.0)
                                            .color(theme::AMBER),
                                    )
                                    .fill(theme::BG_CARD_SELECTED)
                                    .stroke(Stroke::new(1.0_f32, theme::AMBER)),
                                )
                                .clicked()
                            {
                                match debugger::restore_from_backup(&self.state) {
                                    Ok(ts) => {
                                        self.port_input =
                                            self.state.lock().unwrap().target_port.to_string();
                                        self.set_toast(
                                            format!("Settings restored from backup ({})", ts),
                                            theme::GREEN,
                                        );
                                    }
                                    Err(e) => self.set_toast(e, theme::RED),
                                }
                            }

                            // STOP BUTTON (halts mid-run cleanly)
                            if ui
                                .add_enabled(
                                    debug_running,
                                    egui::Button::new(
                                        RichText::new("■ STOP")
                                            .monospace()
                                            .strong()
                                            .size(12.0)
                                            .color(theme::RED),
                                    )
                                    .fill(theme::BG_CARD_SELECTED)
                                    .stroke(Stroke::new(1.0_f32, theme::RED)),
                                )
                                .clicked()
                            {
                                debugger::stop_auto_debug(&self.state);
                                self.set_toast(
                                    "Stopping auto-debug... Backup is safe — click RESTORE anytime.",
                                    theme::AMBER,
                                );
                            }

                            // AUTO DEBUG ALL BUTTON
                            if ui
                                .add_enabled(
                                    !debug_running,
                                    egui::Button::new(
                                        RichText::new("▶ AUTO DEBUG ALL")
                                            .monospace()
                                            .strong()
                                            .size(12.0)
                                            .color(theme::GREEN),
                                    )
                                    .fill(theme::BG_CARD_SELECTED)
                                    .stroke(Stroke::new(1.0_f32, theme::GREEN)),
                                )
                                .clicked()
                            {
                                self.status_toast = None;
                                debugger::start_auto_debug(self.state.clone());
                            }
                        });
                    });
                });

                ui.add_space(12.0);

                // Diagnostic Steps Table
                theme::card_frame().show(ui, |ui| {
                    ui.label(
                        RichText::new("DIAGNOSTIC CHECKLIST")
                            .monospace()
                            .strong()
                            .size(11.5)
                            .color(theme::TEXT_DIM),
                    );
                    ui.add_space(8.0);
                    for step in steps {
                        let col = match step.status {
                            DebugStepStatus::Pass => theme::GREEN,
                            DebugStepStatus::Fixed => theme::CYAN,
                            DebugStepStatus::Running => theme::CYAN,
                            DebugStepStatus::Warn => theme::AMBER,
                            DebugStepStatus::Fail => theme::RED,
                            DebugStepStatus::Stopped => theme::AMBER,
                            DebugStepStatus::Pending => theme::TEXT_DIM,
                        };
                        ui.horizontal(|ui| {
                            theme::badge(ui, step.status.label(), col);
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(format!("{:<38}", step.name))
                                    .monospace()
                                    .strong()
                                    .size(11.5)
                                    .color(theme::TEXT),
                            );
                            ui.label(
                                RichText::new(&step.detail)
                                    .monospace()
                                    .size(11.0)
                                    .color(col),
                            );
                        });
                        ui.add_space(4.0);
                    }
                });

                ui.add_space(12.0);

                // Rolling Debug Terminal Log
                theme::card_frame().show(ui, |ui| {
                    ui.label(
                        RichText::new("LIVE DIAGNOSTIC LOG")
                            .monospace()
                            .strong()
                            .size(11.0)
                            .color(theme::TEXT_DIM),
                    );
                    ui.add_space(4.0);
                    let logs: Vec<String> = self.state.lock().unwrap().logs.iter().cloned().collect();
                    egui::ScrollArea::vertical()
                        .id_salt("debug_logs_scroll")
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            for line in logs {
                                let col = if line.contains("FAIL") || line.contains("error") {
                                    theme::RED
                                } else if line.contains("RESTORED") || line.contains("COMPLETE") {
                                    theme::GREEN
                                } else if line.contains("stopped") || line.contains("NOTICE") {
                                    theme::AMBER
                                } else {
                                    theme::TEXT
                                };
                                ui.label(RichText::new(line).monospace().size(11.0).color(col));
                            }
                        });
                });
            });
    }
}

fn paint_qr_code(ui: &mut egui::Ui, data: &str, size: f32) {
    let code = match QrCode::new(data.as_bytes()) {
        Ok(c) => c,
        Err(_) => {
            ui.label(RichText::new("QR generation failed").monospace().color(theme::RED));
            return;
        }
    };

    let width = code.width();
    let quiet = 2usize;
    let total_modules = width + quiet * 2;
    let cell = size / total_modules as f32;

    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(4.0), Color32::WHITE);

    for y in 0..width {
        for x in 0..width {
            if code[(x, y)] == QrColor::Dark {
                let min = Pos2::new(
                    rect.min.x + (x + quiet) as f32 * cell,
                    rect.min.y + (y + quiet) as f32 * cell,
                );
                let max = Pos2::new(min.x + cell + 0.3, min.y + cell + 0.3);
                painter.rect_filled(Rect::from_min_max(min, max), 0.0, Color32::BLACK);
            }
        }
    }
}
