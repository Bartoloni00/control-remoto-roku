use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::mpsc::Sender;
use std::thread;
use vosk::{Model, Recognizer};

pub fn spawn_listener(transcript_tx: Sender<String>, model_path: &'static str) {
    thread::spawn(move || {
        let host = cpal::default_host();
        let Some(device) = host.default_input_device() else {
            eprintln!("[Voice] ❌ No se encontró un micrófono de entrada por defecto.");
            return;
        };

        let config = match device.default_input_config() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("[Voice] Error al obtener la configuración del micrófono: {e}");
                return;
            }
        };

        let sample_rate = config.sample_rate() as f32;
        let channels = config.channels() as usize;
        let stream_config = config.config();

        /*println!(
            "[Voice] Dispositivo: {:?} | formato: {:?} | rate: {} | canales: {}",
            device.description(),
            config.sample_format(),
            sample_rate,
            channels
        );*/

        let Some(model) = Model::new(model_path) else {
            eprintln!("[Voice] ❌ Error al cargar el modelo de Vosk en '{model_path}'.");
            return;
        };

        let Some(mut recognizer) = Recognizer::new(&model, sample_rate) else {
            eprintln!("[Voice] ❌ No se pudo inicializar el reconocedor de Vosk.");
            return;
        };

        // println!("[Voice] 🎙️ ¡Motor de voz offline activo y escuchando!");

        let err_fn = |err| eprintln!("[Voice] Error en el stream de audio: {err}");

        let stream = device.build_input_stream(
            stream_config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let buffer_i16 = f32_to_mono_i16(data, channels);

                if let Ok(state) = recognizer.accept_waveform(&buffer_i16) {
                    let state_debug = format!("{state:?}");
                    if state_debug.contains("Finalized") || state_debug == "true" {
                        if let Some(res) = recognizer.result().single() {
                            let text_str = res.text.trim();
                            if !text_str.is_empty() {
                                let _ = transcript_tx.send(text_str.to_string());
                            }
                        }
                    }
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
                loop {
                    thread::sleep(std::time::Duration::from_secs(1));
                }
            }
            Err(e) => eprintln!("[Voice] ❌ Error al construir input stream: {e}"),
        }
    });
}

fn f32_to_mono_i16(data: &[f32], channels: usize) -> Vec<i16> {
    let step = channels.max(1);
    data.iter()
        .step_by(step)
        .map(|&sample| (sample.clamp(-1.0, 1.0) * 32767.0) as i16)
        .collect()
}