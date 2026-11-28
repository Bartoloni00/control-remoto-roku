pub mod parser;

use crate::roku::{Cmd, DEFAULT_IP};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::mpsc::Sender;
use std::thread;
use vosk::{Model, Recognizer};

const ROKU_IP: &str = DEFAULT_IP;

pub struct VoiceManager {
    cmd_tx: Sender<(String, Cmd)>,
}

impl VoiceManager {
    pub fn new(cmd_tx: Sender<(String, Cmd)>) -> Self {
        let manager = Self { cmd_tx };
        manager.start_audio_listener();
        manager
    }

    pub fn handle_spoken_text(&self, ip: &str, text: &str) -> bool {
        if let Some(cmd) = parser::parse_voice_command(text) {
            println!("[Voice] Comando interpretado con éxito: {text:?} -> {cmd:?}");
            let _ = self.cmd_tx.send((ip.to_string(), cmd));
            true
        } else {
            println!("[Voice] Texto no reconocido como comando: {text:?}");
            false
        }
    }

    fn start_audio_listener(&self) {
        let cmd_tx_clone = self.cmd_tx.clone();

        thread::spawn(move || {
            let host = cpal::default_host();
            let device = match host.default_input_device() {
                Some(d) => d,
                None => {
                    eprintln!("[Voice] ❌ No se encontró un micrófono de entrada por defecto.");
                    return;
                }
            };

            println!("[Voice] ✅ Micrófono listo para captura de voz.");

            let config = match device.default_input_config() {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("[Voice] Error al obtener la configuración del micrófono: {e}");
                    return;
                }
            };

            let sample_format = config.sample_format();
            let sample_rate = config.sample_rate() as f32;
            let channels = config.channels() as usize;
            let stream_config = config.config();

            println!(
                "[Voice] Dispositivo: {:?} | formato: {:?} | rate: {} | canales: {}",
                device.description(),
                sample_format,
                sample_rate,
                channels
            );

            let err_fn = |err| eprintln!("[Voice] Error en el stream de audio: {err}");

            let model_path = "assets/models/vosk-model-small-es";
            println!("[Voice] Cargando modelo de voz desde '{model_path}'...");

            let model = match Model::new(model_path) {
                Some(m) => m,
                None => {
                    eprintln!("[Voice] ❌ Error al cargar el modelo de Vosk en '{model_path}'.");
                    return;
                }
            };

            let mut recognizer = match Recognizer::new(&model, sample_rate) {
                Some(r) => r,
                None => {
                    eprintln!("[Voice] ❌ No se pudo inicializar el reconocedor de Vosk.");
                    return;
                }
            };

            println!("[Voice] 🎙️ ¡Motor de voz offline activo y escuchando!");

            let mut first_chunk = true;

            let stream = device.build_input_stream(
                stream_config,
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    if first_chunk {
                        println!("[Voice] 🎧 Recibiendo muestras de audio (len={}).", data.len());
                        first_chunk = false;
                    }

                    let buffer_i16 = Self::process_audio_buffer_f32(data, channels);

                    match recognizer.accept_waveform(&buffer_i16) {
                        Ok(state) => {
                            let state_debug = format!("{state:?}");
                            if state_debug.contains("Finalized") || state_debug == "true" {
                                if let Some(res) = recognizer.result().single() {
                                    let text_str = res.text.trim();
                                    if !text_str.is_empty() {
                                        println!("\n[STT FINAL] \"{text_str}\"");
                                        if let Some(cmd) = parser::parse_voice_command(text_str) {
                                            println!("[Voice -> Roku] Enviando comando: {cmd:?}");
                                            let _ = cmd_tx_clone.send((ROKU_IP.to_string(), cmd));
                                        }
                                    }
                                }
                            } else {
                                let partial = recognizer.partial_result().partial.trim().to_string();
                                if !partial.is_empty() {
                                    println!("[STT parcial] {partial}");
                                }
                            }
                        }
                        Err(e) => eprintln!("[Voice] Error en accept_waveform: {e}"),
                    }
                },
                err_fn,
                None,
            );

            match stream {
                Ok(s) => {
                    if let Err(e) = s.play() {
                        eprintln!("[Voice] ❌ Error al iniciar s.play(): {e}");
                        return;
                    }
                    println!("[Voice] ▶️ Stream de captura iniciado.");
                    loop {
                        thread::sleep(std::time::Duration::from_secs(1));
                    }
                }
                Err(e) => eprintln!("[Voice] ❌ Error al construir input stream: {e}"),
            }
        });
    }

    fn process_audio_buffer_f32(data: &[f32], channels: usize) -> Vec<i16> {
        let step = channels.max(1);
        data.iter()
            .step_by(step)
            .map(|&sample| (sample.clamp(-1.0, 1.0) * 32767.0) as i16)
            .collect()
    }
}