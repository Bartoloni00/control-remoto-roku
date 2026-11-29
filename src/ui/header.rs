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
        let (icon, fill, tooltip) = if voice_on {
            (
                egui::include_image!("../../assets/icons/mic-off.svg"),
                Color32::from_rgb(34, 139, 34),
                "Desactivar micrófono",
            )
        } else {
            (
                egui::include_image!("../../assets/icons/mic-on.svg"),
                Color32::from_rgb(139, 0, 0),
                "Activar micrófono",
            )
        };

        let btn_size = 36.0;
        let icon_size = 20.0;

        let (rect, resp) = ui.allocate_exact_size(
            egui::vec2(btn_size, btn_size),
            egui::Sense::click(),
        );

        let resp = resp
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(tooltip);

        let bg = if resp.hovered() {
            fill.linear_multiply(1.15)
        } else {
            fill
        };

        ui.painter().circle_filled(rect.center(), btn_size / 2.0, bg);

        let icon_rect = egui::Rect::from_center_size(
            rect.center(),
            egui::vec2(icon_size, icon_size),
        );
        egui::Image::new(icon).paint_at(ui, icon_rect);

        if resp.clicked() {
            voice.mic.toggle();
        }
    });

    ui.add_space(4.0);

    let color = if connected { ok_green } else { err_red };
    ui.label(RichText::new(status).color(color).size(13.0));
}