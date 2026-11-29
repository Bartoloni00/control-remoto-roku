use crate::roku;
use crate::voice::VoiceManager;
use eframe::egui::{self, Color32, CursorIcon, Key, RichText};

pub fn render(
    ui: &mut egui::Ui,
    ip: &mut String,
    connected: bool,
    status: &str,
    voice: &VoiceManager,
    ok_green: Color32,
    err_red: Color32,
    muted: Color32,
    on_connect: impl FnOnce(),
) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("IP:").strong());
        let resp = ui.add(
            egui::TextEdit::singleline(ip)
                .desired_width(140.0)
                .hint_text(roku::DEFAULT_IP),
        );

        ui.label(RichText::new(format!(":{}", roku::PORT)).color(muted));

        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let connect_btn = ui.button("Conectar").on_hover_cursor(CursorIcon::PointingHand);
        if connect_btn.clicked() || enter {
            on_connect();
        }

        ui.add_space(8.0);

        let voice_on = voice.mic.is_enabled();
        let label = if voice_on {
            "● Voz: ON"
        } else {
            "○ Voz: OFF"
        };

        let btn = egui::Button::new(label).fill(if voice_on {
            Color32::from_rgb(34, 139, 34)
        } else {
            Color32::from_rgb(65, 65, 75)
        });

        let voice_btn = ui.add(btn).on_hover_cursor(CursorIcon::PointingHand);
        if voice_btn.clicked() {
            voice.mic.toggle();
        }
    });

    ui.add_space(4.0);

    let color = if connected { ok_green } else { err_red };
    ui.label(RichText::new(status).color(color).size(13.0));
}