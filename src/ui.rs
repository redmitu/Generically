use crate::device::{self, Device, DeviceCheck};
use eframe::egui::{self, Color32, RichText, Stroke};
use std::{path::PathBuf, sync::mpsc};

const BG: Color32 = Color32::from_rgb(15, 17, 24);
const SURFACE: Color32 = Color32::from_rgb(29, 31, 40);
const SURFACE_HIGH: Color32 = Color32::from_rgb(39, 42, 52);
const PRIMARY: Color32 = Color32::from_rgb(194, 198, 255);
const ON_PRIMARY: Color32 = Color32::from_rgb(31, 34, 74);
const TEXT: Color32 = Color32::from_rgb(230, 226, 236);
const MUTED: Color32 = Color32::from_rgb(179, 177, 190);
const GREEN: Color32 = Color32::from_rgb(139, 213, 165);
const RED: Color32 = Color32::from_rgb(255, 180, 171);

pub fn apply_material_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = SURFACE;
    visuals.extreme_bg_color = BG;
    visuals.faint_bg_color = SURFACE_HIGH;
    visuals.widgets.noninteractive.bg_fill = SURFACE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.inactive.bg_fill = SURFACE_HIGH;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(57, 60, 72);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.active.bg_fill = PRIMARY;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, ON_PRIMARY);
    visuals.selection.bg_fill = PRIMARY;
    visuals.selection.stroke = Stroke::new(1.0_f32, ON_PRIMARY);
    visuals.window_rounding = egui::Rounding::same(22.0);
    visuals.widgets.noninteractive.rounding = egui::Rounding::same(16.0);
    visuals.widgets.inactive.rounding = egui::Rounding::same(18.0);
    visuals.widgets.hovered.rounding = egui::Rounding::same(18.0);
    visuals.widgets.active.rounding = egui::Rounding::same(18.0);
    ctx.set_visuals(visuals);
    ctx.style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(12.0, 12.0);
        style.spacing.button_padding = egui::vec2(18.0, 11.0);
        style.visuals.override_text_color = Some(TEXT);
    });
}

enum Event {
    Devices(Result<Vec<Device>, String>),
    Check(Result<DeviceCheck, String>),
    Flash(Result<String, String>),
    Heimdall(Result<String, String>),
}

#[derive(Default)]
pub struct GenericallyApp {
    devices: Vec<Device>,
    selected: Option<usize>,
    image: Option<PathBuf>,
    check: Option<DeviceCheck>,
    status: String,
    log: Vec<String>,
    busy: bool,
    confirm_data_loss: bool,
    sender: Option<mpsc::Sender<Event>>,
    receiver: Option<mpsc::Receiver<Event>>,
}

impl GenericallyApp {
    fn start(&mut self) -> Option<mpsc::Sender<Event>> {
        if self.busy {
            return None;
        }
        let (sender, receiver) = mpsc::channel();
        self.sender = Some(sender.clone());
        self.receiver = Some(receiver);
        self.busy = true;
        Some(sender)
    }

    fn poll(&mut self) {
        let mut received = Vec::new();
        if let Some(receiver) = &self.receiver {
            while let Ok(event) = receiver.try_recv() {
                received.push(event);
            }
        }
        for event in received {
            self.busy = false;
            match event {
                Event::Devices(result) => match result {
                    Ok(devices) => {
                        self.status = if devices.is_empty() {
                            "No fastboot device found. Connect a device in fastboot or fastbootd mode.".into()
                        } else {
                            format!("Found {} fastboot device(s).", devices.len())
                        };
                        self.devices = devices;
                        self.selected = (!self.devices.is_empty()).then_some(0);
                        self.check = None;
                        self.confirm_data_loss = false;
                    }
                    Err(error) => self.status = error,
                },
                Event::Check(result) => match result {
                    Ok(check) => {
                        self.status = check.details.clone();
                        self.log.push(check.details.clone());
                        self.check = Some(check);
                    }
                    Err(error) => {
                        self.status = error.clone();
                        self.log.push(error);
                        self.check = None;
                    }
                },
                Event::Flash(result) => match result {
                    Ok(output) => {
                        self.status = "Flash command completed. Review device output before rebooting.".into();
                        self.log.push(output);
                    }
                    Err(error) => {
                        self.status = error.clone();
                        self.log.push(error);
                    }
                },
                Event::Heimdall(result) => {
                    self.status = result.unwrap_or_else(|error| error);
                    self.log.push(self.status.clone());
                }
            }
        }
    }

    fn scan(&mut self) {
        if let Some(sender) = self.start() {
            self.status = "Looking for devices".into();
            std::thread::spawn(move || {
                let _ = sender.send(Event::Devices(device::find_fastboot_devices()));
            });
        }
    }

    fn check_unlock(&mut self) {
        let Some(device) = self.selected.and_then(|index| self.devices.get(index)).cloned() else { return };
        if let Some(sender) = self.start() {
            self.status = "Checking bootloader state".into();
            std::thread::spawn(move || {
                let _ = sender.send(Event::Check(device::check_fastboot_device(&device)));
            });
        }
    }

    fn flash(&mut self) {
        let (Some(index), Some(image)) = (self.selected, self.image.clone()) else { return };
        let Some(device) = self.devices.get(index).cloned() else { return };
        if let Some(sender) = self.start() {
            self.status = "Flashing system image keep the USB cable connected.".into();
            std::thread::spawn(move || {
                let _ = sender.send(Event::Flash(device::flash_gsi(&device, &image)));
            });
        }
    }

    fn card<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
        egui::Frame::default()
            .fill(SURFACE)
            .stroke(Stroke::new(1.0, Color32::from_rgb(50, 52, 63)))
            .rounding(egui::Rounding::same(22.0))
            .inner_margin(egui::Margin::same(22.0))
            .show(ui, add_contents)
            .inner
    }

    fn primary_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
        ui.add_enabled(
            enabled,
            egui::Button::new(RichText::new(label).color(ON_PRIMARY).strong())
                .fill(PRIMARY)
                .min_size(egui::vec2(120.0, 44.0)),
        )
    }
}

impl eframe::App for GenericallyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
        ctx.request_repaint_after(std::time::Duration::from_millis(200));

        egui::TopBottomPanel::top("topbar")
            .frame(egui::Frame::default().fill(BG).inner_margin(egui::Margin::symmetric(28.0, 18.0)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("G").size(26.0).color(PRIMARY));
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Generically").size(22.0).strong());
                        ui.label(RichText::new("Generic System Image installer").size(12.0).color(MUTED));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("ANDROID    GSI").size(11.0).color(MUTED));
                    });
                });
            });

        egui::CentralPanel::default().frame(egui::Frame::default().fill(BG)).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Flash a GSI").size(32.0).strong());
                        ui.label(RichText::new("Prepare, verify, and install a system image.").size(15.0).color(MUTED));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let label = if self.busy { "Working" } else { "  Scan devices" };
                        if Self::primary_button(ui, label, !self.busy).clicked() { self.scan(); }
                    });
                });
                ui.add_space(20.0);

                ui.columns(2, |columns| {
                    Self::card(&mut columns[0], |ui| {
                        ui.label(RichText::new("01  DEVICE").size(11.0).color(PRIMARY).strong());
                        ui.add_space(8.0);
                        if self.devices.is_empty() {
                            ui.label(RichText::new("No device selected").size(18.0).strong());
                            ui.label(RichText::new("Connect the phone in bootloader fastboot or fastbootd, then scan.").color(MUTED));
                        } else {
                            let mut selected = self.selected.unwrap_or(0);
                            egui::ComboBox::from_id_salt("device-select")
                                .selected_text(self.devices.get(selected).map(|d| d.serial.as_str()).unwrap_or("Select device"))
                                .show_ui(ui, |ui| {
                                    for (index, device) in self.devices.iter().enumerate() {
                                        ui.selectable_value(&mut selected, index, &device.serial);
                                    }
                                });
                            if self.selected != Some(selected) {
                                self.selected = Some(selected);
                                self.check = None;
                                self.confirm_data_loss = false;
                            }
                            if let Some(device) = self.devices.get(selected) {
                                ui.label(RichText::new(device.product.as_deref().unwrap_or("Android device")).color(MUTED));
                            }
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let check = Self::primary_button(ui, "Check unlock", !self.busy && !self.devices.is_empty());
                            if check.clicked() { self.check_unlock(); }
                            if self.check.as_ref().is_some_and(|check| check.unlocked) {
                                ui.label(RichText::new("  UNLOCKED").color(GREEN).strong());
                            }
                        });
                    });

                    Self::card(&mut columns[1], |ui| {
                        ui.label(RichText::new("02  SYSTEM IMAGE").size(11.0).color(PRIMARY).strong());
                        ui.add_space(8.0);
                        ui.label(RichText::new("Choose a compatible GSI image").size(18.0).strong());
                        ui.label(RichText::new("Select a system.img built for your device's architecture and Treble configuration.").color(MUTED));
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let label = self.image.as_ref().and_then(|p| p.file_name()).and_then(|n| n.to_str()).unwrap_or("No image selected");
                            ui.label(RichText::new(label).color(if self.image.is_some() { TEXT } else { MUTED }));
                            if ui.button("Browse").clicked() {
                                if let Some(path) = rfd::FileDialog::new().add_filter("Android system image", &["img"]).pick_file() {
                                    self.image = Some(path);
                                }
                            }
                        });
                    });
                });

                ui.add_space(14.0);
                Self::card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("03  READY CHECK").size(11.0).color(PRIMARY).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let ready = !self.busy && self.check.as_ref().is_some_and(|check| check.unlocked && check.userspace_fastboot == Some(true)) && self.image.is_some() && self.confirm_data_loss;
                            if Self::primary_button(ui, "Flash system", ready).clicked() { self.flash(); }
                        });
                    });
                    ui.add_space(8.0);
                    let image_ready = self.image.is_some();
                    ui.horizontal_wrapped(|ui| {
                        check_item(ui, "Image selected", image_ready);
                        check_item(ui, "Bootloader verified unlocked", self.check.as_ref().is_some_and(|check| check.unlocked));
                        check_item(ui, "fastbootd active", self.check.as_ref().is_some_and(|check| check.userspace_fastboot == Some(true)));
                    });
                    ui.add_space(5.0);
                    ui.checkbox(&mut self.confirm_data_loss, "I have backed up my data and understand that flashing can erase data or make the phone unbootable.");
                    if let Some(image) = &self.image {
                        ui.label(RichText::new(image.display().to_string()).size(11.0).color(MUTED));
                    }
                });

                ui.add_space(14.0);
                ui.columns(2, |columns| {
                    Self::card(&mut columns[0], |ui| {
                        ui.label(RichText::new("Samsung devices").size(17.0).strong());
                        ui.label(RichText::new("Samsung Download Mode uses a different protocol from fastboot. Generically detects fastboot devices; Download Mode flashing is not enabled because GSI installation depends on the model's partition layout and recovery support.").color(MUTED));
                        ui.add_space(6.0);
                        if ui.button("Check Heimdall availability").clicked() {
                            if let Some(sender) = self.start() {
                                self.status = "Checking Heimdall".into();
                                std::thread::spawn(move || { let _ = sender.send(Event::Heimdall(device::find_heimdall())); });
                            }
                        }
                    });
                    Self::card(&mut columns[1], |ui| {
                        ui.label(RichText::new("Activity").size(17.0).strong());
                        ui.label(RichText::new(&self.status).color(if self.check.as_ref().is_some_and(|check| !check.unlocked) { RED } else { MUTED }));
                        if self.log.is_empty() {
                            ui.label(RichText::new("No operations yet.").size(12.0).color(MUTED));
                        } else {
                            for line in self.log.iter().rev().take(3) {
                                ui.label(RichText::new(line).size(11.0).color(MUTED));
                            }
                        }
                    });
                });
                ui.add_space(18.0);
                ui.label(RichText::new("Use an image made for your exact device family. Keep the USB cable connected while flashing.").size(12.0).color(MUTED));
            });
        });
    }
}

fn check_item(ui: &mut egui::Ui, label: &str, ready: bool) {
    let color = if ready { GREEN } else { MUTED };
    let mark = if ready { "" } else { "" };
    ui.label(RichText::new(format!("{mark}  {label}")).size(12.0).color(color));
}


