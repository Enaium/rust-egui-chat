#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use chrono::Local;
use eframe::egui::{self, Button, TextEdit};
use egui_flex::{Flex, item};
use std::net::{SocketAddr, UdpSocket};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, mpsc};
use std::thread;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([640.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native("Rust!", options, Box::new(|_| Ok(Box::<State>::default())))
}

struct Message {
    from: SocketAddr,
    text: String,
}

struct State {
    histories: Vec<String>,
    input: String,
    rx: Receiver<Message>,
    send_socket: UdpSocket,
}

impl Default for State {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();

        thread::spawn(move || {
            let socket = UdpSocket::bind("0.0.0.0:8888".to_string()).expect("bind failed");
            socket.set_broadcast(true).expect("set_broadcast failed");

            let mut buf = [0u8; 1500];

            loop {
                match socket.recv_from(&mut buf) {
                    Ok((len, src)) => {
                        let msg = String::from_utf8_lossy(&buf[..len]).to_string();
                        let _ = tx.send(Message {
                            from: src,
                            text: msg,
                        });
                    }
                    Err(e) => {
                        eprintln!("udp recv error: {}", e);
                    }
                }
            }
        });

        let send_socket =
            UdpSocket::bind(format!("127.0.0.1:{}", rand::random_range(10000..=65535)))
                .expect("bind failed");
        send_socket
            .set_broadcast(true)
            .expect("set_broadcast failed");
        Self {
            histories: vec![],
            input: "".to_owned(),
            rx,
            send_socket,
        }
    }
}

impl eframe::App for State {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        load_global_font(&ctx);

        while let Ok(msg) = self.rx.try_recv() {
            let local_ip = UdpSocket::bind("0.0.0.0:0")
                .and_then(|s| s.connect("255.255.255.255:8888").map(|_| s))
                .map(|s| s.local_addr().unwrap().ip().to_string())
                .unwrap_or_else(|_| "Unknown".to_string());
            if msg.from.ip().to_string() != local_ip {
                self.histories.push(format!(
                    "[{}] [{}]:{}",
                    msg.from.ip(),
                    Local::now().format("%Y-%m-%d %H:%M:%S"),
                    msg.text
                ));
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                    self.histories.iter().for_each(|history| {
                        ui.label(history);
                    });
                });
            });
            egui::TopBottomPanel::bottom("input_area").show(ctx, |ui| {
                Flex::horizontal().w_full().show(ui, |ui| {
                    ui.add(item().grow(1.0), TextEdit::singleline(&mut self.input));
                    if ui.add(item(), Button::new("Send")).clicked() {
                        self.send_message()
                    }
                })
            })
        });
    }
}

impl State {
    fn send_message(&mut self) {
        let _ = self.send_socket.send_to(self.input.as_bytes(), "255.255.255.255:8888");
        self.input.clear();
    }
}

pub fn load_global_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "msyh".to_owned(),
        Arc::from(egui::FontData::from_static(include_bytes!(
            "C:\\Windows\\Fonts\\msyh.ttc"
        ))),
    );

    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "msyh".to_owned());

    fonts
        .families
        .get_mut(&eframe::egui::FontFamily::Monospace)
        .unwrap()
        .push("msyh".to_owned());
    ctx.set_fonts(fonts);
}
