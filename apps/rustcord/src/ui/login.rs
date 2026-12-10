//! Login screen: Discord's own login page (`login_view`) fills the window
//! under the title bar, with a notice bar above it when there is something to say.

use crate::app::RustCord;
use eframe::egui::{self, vec2, Align2, Button, CentralPanel, Color32, Frame, Rect, RichText, Sense, Stroke, UiBuilder};

/// Discord's notice bar: 36 px, 14 px medium text, centred.
const NOTICE: f32 = 36.0;

impl RustCord {
    pub fn login_ui(&mut self, ctx: &egui::Context) {
        let t = self.theme.clone();
        CentralPanel::default().frame(Frame::none().fill(t.bg_tertiary)).show(ctx, |ui| {
            let mut area = ui.max_rect();
            // Adding an account: a bar that says so, whose × goes back to the running one.
            let adding = self.adding_account && self.login.notice.is_none();
            let notice = self.login.notice.clone().or_else(|| adding.then(|| crate::i18n::tr("Log in to add an account").to_string()));
            if let Some(text) = notice {
                // (A long notice wraps, and the bar grows to fit it.)
                let galley = ui.painter().layout(text, crate::style::medium(14.0), Color32::WHITE, (area.width() - 2.0 * NOTICE).max(100.0));
                let bar = Rect::from_min_size(area.min, vec2(area.width(), NOTICE.max(galley.size().y + 18.0)));
                area.min.y = bar.bottom();
                ui.painter().rect_filled(bar, 0.0, if adding { t.accent } else { t.danger });
                let text_rect = Align2::CENTER_CENTER.anchor_size(bar.center(), galley.size());
                ui.painter().galley(text_rect.min, galley, Color32::WHITE);
                let close = Rect::from_center_size(egui::pos2(bar.right() - NOTICE / 2.0, bar.center().y), vec2(24.0, 24.0));
                let b = ui.interact(close, egui::Id::new("login_notice_close"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                let c = if b.hovered() { Color32::WHITE } else { crate::style::rgba(255, 255, 255, 200) };
                let (m, h) = (ui.painter().round_pos_to_pixels(close.center()), 4.5);
                ui.painter().line_segment([m + vec2(-h, -h), m + vec2(h, h)], Stroke::new(1.5_f32, c));
                ui.painter().line_segment([m + vec2(-h, h), m + vec2(h, -h)], Stroke::new(1.5_f32, c));
                if b.clicked() {
                    if self.adding_account {
                        self.cancel_add_account();
                    } else {
                        self.login.notice = None;
                    }
                }
            }
            match self.login.open_error.clone() {
                // WebView2 couldn't start (or Android where embedded web login
                // isn't available): offer token sign-in (and retry on desktop).
                Some(err) => {
                    self.login.webview_rect = None;
                    let w = (area.width() - 32.0).clamp(240.0, 440.0);
                    let rect = Rect::from_center_size(area.center(), vec2(w, 220.0));
                    ui.allocate_new_ui(UiBuilder::new().max_rect(rect), |ui| {
                        ui.vertical_centered(|ui| {
                            let heading = if cfg!(target_os = "android") {
                                "Sign in to RustCord"
                            } else {
                                crate::i18n::tr("Couldn't open the login page")
                            };
                            ui.label(crate::style::bold(heading).size(20.0).color(t.header_primary));
                            ui.add_space(8.0);
                            let sub = if cfg!(target_os = "android") {
                                "Enter your Discord token to sign in."
                            } else {
                                err.as_str()
                            };
                            ui.label(RichText::new(sub).size(14.0).color(t.header_secondary));
                            ui.add_space(16.0);
                            let input = egui::TextEdit::singleline(&mut self.login.token_input)
                                .password(true)
                                .hint_text("Discord token")
                                .desired_width(w - 16.0)
                                .margin(egui::Margin::symmetric(12.0, 10.0));
                            let resp = ui.add(input);
                            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            ui.add_space(12.0);
                            let trimmed = self.login.token_input.trim().trim_matches('"').to_string();
                            let can_submit = !trimmed.is_empty();
                            let sign_in = Button::new(RichText::new("Sign In").font(crate::style::medium(14.0)).color(Color32::WHITE))
                                .fill(if can_submit { t.accent } else { t.bg_secondary })
                                .min_size(vec2(140.0, 38.0));
                            if (ui.add_enabled(can_submit, sign_in).clicked() || enter) && can_submit {
                                self.login.token_input.clear();
                                self.login_with_token(trimmed);
                            }
                            if !cfg!(target_os = "android") {
                                ui.add_space(10.0);
                                let retry = Button::new(RichText::new(crate::i18n::tr("Try Again")).font(crate::style::medium(14.0)).color(t.text_normal))
                                    .fill(t.bg_secondary)
                                    .min_size(vec2(120.0, 34.0));
                                if ui.add(retry).clicked() {
                                    self.login.open_error = None;
                                }
                            }
                        });
                    });
                }
                None => self.login.webview_rect = Some(area),
            }
        });
    }
}
