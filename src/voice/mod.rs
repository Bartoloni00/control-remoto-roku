pub mod filter;
pub mod listener;
pub mod parser;
mod toggle;

use crate::roku::{Cmd, DEFAULT_IP};
use filter::VoiceFilter;
use std::sync::mpsc::{self, Sender};
use std::thread;
pub use toggle::MicToggle;

const ROKU_IP: &str = DEFAULT_IP;
const MODEL_PATH: &str = "assets/models/vosk-model-small-es";

pub struct VoiceManager {
    cmd_tx: Sender<(String, Cmd)>,
    pub mic: MicToggle,
}

impl VoiceManager {
    pub fn new(cmd_tx: Sender<(String, Cmd)>) -> Self {
        let mic = MicToggle::new(true);
        let manager = Self {
            cmd_tx: cmd_tx.clone(),
            mic: mic.clone(),
        };
        Self::start_pipeline(cmd_tx, mic);
        manager
    }

    pub fn handle_spoken_text(&self, ip: &str, text: &str) -> bool {
        if let Some(cmd) = parser::parse_voice_command(text) {
            // println!("[Voice] Comando interpretado con éxito: {text:?} -> {cmd:?}");
            let _ = self.cmd_tx.send((ip.to_string(), cmd));
            true
        } else {
            // println!("[Voice] Texto no reconocido como comando: {text:?}");
            false
        }
    }

    fn start_pipeline(cmd_tx: Sender<(String, Cmd)>, mic: MicToggle) {
        let (transcript_tx, transcript_rx) = mpsc::channel::<String>();
        listener::spawn_listener(transcript_tx, MODEL_PATH);

        thread::spawn(move || {
            let mut voice_filter = VoiceFilter::new(2, 800);

            while let Ok(raw_text) = transcript_rx.recv() {
                if !mic.is_enabled() {
                    continue;
                }

                //println!("[STT] \"{raw_text}\"");

                let Some(clean_text) = voice_filter.should_parse(&raw_text) else {
                    continue;
                };

                if let Some(cmd) = parser::parse_voice_command(&clean_text) {
                    // println!("[Voice -> Roku] Enviando comando: {cmd:?}");
                    let _ = cmd_tx.send((ROKU_IP.to_string(), cmd));
                } else {
                    // println!("[Voice] Ignorado/sin comando: \"{clean_text}\"");
                }
            }
        });
    }
}