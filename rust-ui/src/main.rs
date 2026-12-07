use eframe::egui;
use serde::Deserialize;
use std::{
    collections::VecDeque,
    env, fs,
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, Sender},
};

#[derive(Clone, Debug, Deserialize)]
struct Sensor {
    id: String,
    name: String,
    label: String,
    current: Option<f64>,
}

struct ControllerApp {
    python: String,
    sensor_list_script: String,
    controller_script: String,
    ports: Vec<String>,
    selected_port: String,
    sensors: Vec<Sensor>,
    cpu_sensor: String,
    gpu_sensor: String,
    min_temp: f32,
    max_temp: f32,
    interval: f32,
    child: Option<Child>,
    log_tx: Sender<String>,
    log_rx: Receiver<String>,
    logs: VecDeque<String>,
    status: String,
}

impl ControllerApp {
    fn new() -> Self {
        let (log_tx, log_rx) = mpsc::channel();
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let appdir = env::var("PYTEMP_APPDIR").ok().map(PathBuf::from);

        let default_script = |name: &str| {
            appdir
                .as_ref()
                .map(|dir| dir.join("opt/app").join(name))
                .unwrap_or_else(|| root.join(name))
                .to_string_lossy()
                .into_owned()
        };

        let mut app = Self {
            python: env::var("PYTEMP_PYTHON").unwrap_or_else(|_| "python3".into()),
            sensor_list_script: env::var("PYTEMP_SENSOR_LIST")
                .unwrap_or_else(|_| default_script("SensorList.py")),
            controller_script: env::var("PYTEMP_CONTROLLER")
                .unwrap_or_else(|_| default_script(
                    "Pyton_Code_no_Display(Made_with_AI_Help).py",
                )),
            ports: Vec::new(),
            selected_port: String::new(),
            sensors: Vec::new(),
            cpu_sensor: String::new(),
            gpu_sensor: String::new(),
            min_temp: 40.0,
            max_temp: 80.0,
            interval: 2.0,
            child: None,
            log_tx,
            log_rx,
            logs: VecDeque::new(),
            status: "Parado".into(),
        };

        app.refresh_ports();
        app.refresh_sensors();
        app
    }

    fn refresh_ports(&mut self) {
        let result = fs::read_dir("/dev").map(|entries| {
            let mut ports: Vec<String> = entries
                .filter_map(Result::ok)
                .filter_map(|entry| {
                    let name = entry.file_name().to_string_lossy().into_owned();

                    (name.starts_with("ttyUSB") || name.starts_with("ttyACM"))
                        .then(|| format!("/dev/{name}"))
                })
                .collect();

            ports.sort();
            ports
        });

        match result {
            Ok(ports) => {
                self.ports = ports;
                if !self.ports.contains(&self.selected_port) {
                    self.selected_port =
                        self.ports.first().cloned().unwrap_or_default();
                }
            }
            Err(err) => {
                self.ports.clear();
                self.status =
                    format!("Não foi possível listar /dev: {err}");
            }
        }
    }

    fn refresh_sensors(&mut self) {
        match Command::new(&self.python)
            .arg(&self.sensor_list_script)
            .arg("--json")
            .output()
        {
            Ok(output) if output.status.success() => {
                match serde_json::from_slice::<Vec<Sensor>>(&output.stdout) {
                    Ok(sensors) => {
                        self.sensors = sensors;

                        if !self
                            .sensors
                            .iter()
                            .any(|sensor| sensor.id == self.cpu_sensor)
                        {
                            self.cpu_sensor = self
                                .sensors
                                .first()
                                .map(|sensor| sensor.id.clone())
                                .unwrap_or_default();
                        }

                        if !self
                            .sensors
                            .iter()
                            .any(|sensor| sensor.id == self.gpu_sensor)
                        {
                            self.gpu_sensor = self
                                .sensors
                                .get(1)
                                .or_else(|| self.sensors.first())
                                .map(|sensor| sensor.id.clone())
                                .unwrap_or_default();
                        }

                        self.status =
                            format!("{} sensor(es) encontrado(s)",
                                self.sensors.len());
                    }
                    Err(err) => {
                        self.status =
                            format!("Resposta JSON inválida: {err}");
                    }
                }
            }
            Ok(output) => {
                self.status = format!(
                    "Falha ao buscar sensores: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                );
            }
            Err(err) => {
                self.status =
                    format!("Não foi possível executar Python: {err}");
            }
        }
    }

    fn start(&mut self) {
        if self.child.is_some() {
            return;
        }

        if self.selected_port.is_empty() {
            self.status =
                "Conecte o Arduino e selecione a porta serial.".into();
            return;
        }

        if self.cpu_sensor.is_empty() || self.gpu_sensor.is_empty() {
            self.status = "Selecione os sensores de CPU e GPU.".into();
            return;
        }

        if self.min_temp >= self.max_temp {
            self.status =
                "A temperatura mínima precisa ser menor que a máxima."
                    .into();
            return;
        }

        if !(0.1..=3600.0).contains(&self.interval) {
            self.status =
                "O intervalo deve ficar entre 0,1 e 3600 segundos."
                    .into();
            return;
        }

        let result = Command::new(&self.python)
            .arg(&self.controller_script)
            .arg("--port")
            .arg(&self.selected_port)
            .arg("--cpu-sensor")
            .arg(&self.cpu_sensor)
            .arg("--gpu-sensor")
            .arg(&self.gpu_sensor)
            .arg("--temp-min")
            .arg(self.min_temp.to_string())
            .arg("--temp-max")
            .arg(self.max_temp.to_string())
            .arg("--interval")
            .arg(self.interval.to_string())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();

        match result {
            Ok(mut child) => {
                if let Some(stdout) = child.stdout.take() {
                    forward_lines(
                        stdout,
                        self.log_tx.clone(),
                        "[Python] ",
                    );
                }

                if let Some(stderr) = child.stderr.take() {
                    forward_lines(
                        stderr,
                        self.log_tx.clone(),
                        "[erro] ",
                    );
                }

                self.child = Some(child);
                self.status =
                    format!("Executando em {}", self.selected_port);
                self.add_log(
                    "Iniciado. Fechar esta janela encerra o Python.",
                );
            }
            Err(err) => {
                self.status =
                    format!("Falha ao iniciar o script: {err}");
            }
        }
    }

    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
            self.status = "Parado".into();
            self.add_log("Script Python encerrado.");
        }
    }

    fn add_log(&mut self, line: impl Into<String>) {
        self.logs.push_back(line.into());
        while self.logs.len() > 300 {
            self.logs.pop_front();
        }
    }

    fn sensor_label(&self, id: &str) -> String {
        self.sensors
            .iter()
            .find(|sensor| sensor.id == id)
            .map(|sensor| {
                let reading = sensor
                    .current
                    .map(|value| format!(" — {value:.1} °C"))
                    .unwrap_or_default();

                format!(
                    "{} / {}{}",
                    sensor.name,
                    if sensor.label.is_empty() {
                        "sensor"
                    } else {
                        &sensor.label
                    },
                    reading
                )
            })
            .unwrap_or_else(|| "Selecione um sensor".into())
    }

    fn check_child(&mut self) {
        if let Some(child) = self.child.as_mut() {
            match child.try_wait() {
                Ok(Some(status)) => {
                    self.status =
                        format!("Script terminou ({status})");
                    self.child = None;
                }
                Err(err) => {
                    self.status =
                        format!("Erro verificando processo: {err}");
                    self.child = None;
                }
                Ok(None) => {}
            }
        }

        while let Ok(line) = self.log_rx.try_recv() {
            self.add_log(line);
        }
    }
}

fn forward_lines<R: std::io::Read + Send + 'static>(
    reader: R,
    tx: Sender<String>,
    prefix: &'static str,
) {
    std::thread::spawn(move || {
        for line in BufReader::new(reader).lines() {
            match line {
                Ok(line) => {
                    let _ =
                        tx.send(format!("{prefix}{line}"));
                }
                Err(err) => {
                    let _ = tx.send(
                        format!("[erro de leitura] {err}")
                    );
                    break;
                }
            }
        }
    });
}

impl eframe::App for ControllerApp {
    fn update(
        &mut self,
        ctx: &egui::Context,
        _frame: &mut eframe::Frame,
    ) {
        self.check_child();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("pyTempArduino — controlador");
            ui.label(
                "A interface Rust executa os scripts Python empacotados.",
            );
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Porta Arduino:");

                egui::ComboBox::from_id_salt("serial_port")
                    .selected_text(if self.selected_port.is_empty() {
                        "Selecione a porta"
                    } else {
                        &self.selected_port
                    })
                    .show_ui(ui, |ui| {
                        for port in &self.ports {
                            ui.selectable_value(
                                &mut self.selected_port,
                                port.clone(),
                                port,
                            );
                        }
                    });

                if ui.button("Atualizar portas").clicked() {
                    self.refresh_ports();
                }
            });

            ui.horizontal(|ui| {
                ui.label("Sensor CPU:");

                egui::ComboBox::from_id_salt("cpu_sensor")
                    .selected_text(
                        self.sensor_label(&self.cpu_sensor),
                    )
                    .show_ui(ui, |ui| {
                        for sensor in &self.sensors {
                            ui.selectable_value(
                                &mut self.cpu_sensor,
                                sensor.id.clone(),
                                format!(
                                    "{} / {}",
                                    sensor.name,
                                    sensor.label
                                ),
                            );
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label("Sensor GPU:");

                egui::ComboBox::from_id_salt("gpu_sensor")
                    .selected_text(
                        self.sensor_label(&self.gpu_sensor),
                    )
                    .show_ui(ui, |ui| {
                        for sensor in &self.sensors {
                            ui.selectable_value(
                                &mut self.gpu_sensor,
                                sensor.id.clone(),
                                format!(
                                    "{} / {}",
                                    sensor.name,
                                    sensor.label
                                ),
                            );
                        }
                    });

                if ui.button("Atualizar sensores").clicked() {
                    self.refresh_sensors();
                }
            });

            ui.horizontal(|ui| {
                ui.label("Faixa (°C):");

                ui.label("Mínimo");
                ui.add(
                    egui::DragValue::new(&mut self.min_temp)
                        .range(-40.0..=200.0)
                        .speed(0.5),
                );

                ui.label("Máximo");
                ui.add(
                    egui::DragValue::new(&mut self.max_temp)
                        .range(-40.0..=200.0)
                        .speed(0.5),
                );

                ui.label("Intervalo (s)");
                ui.add(
                    egui::DragValue::new(&mut self.interval)
                        .range(0.1..=3600.0)
                        .speed(0.1),
                );
            });

            ui.label(
                "A faixa mapeia temperaturas para PWM. \
                 Verifique os limites de segurança no firmware Arduino.",
            );

            ui.horizontal(|ui| {
                if self.child.is_none() {
                    if ui.button("Iniciar").clicked() {
                        self.start();
                    }
                } else if ui.button("Parar").clicked() {
                    self.stop();
                }

                ui.label(format!(
                    "Estado: {}",
                    self.status
                ));
            });

            ui.separator();
            ui.label("Saída do script");

            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .max_height(220.0)
                .show(ui, |ui| {
                    for line in &self.logs {
                        ui.monospace(line);
                    }
                });
        });

        ctx.request_repaint_after(
            std::time::Duration::from_millis(250),
        );
    }
}

impl Drop for ControllerApp {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 650.0]),
        ..Default::default()
    };

    eframe::run_native(
        "pyTempArduino — controlador",
        options,
        Box::new(|_cc| {
            Ok(Box::new(ControllerApp::new()))
        }),
    )
}
