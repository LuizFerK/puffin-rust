use gpui::*;
use gpui_component::{
    ActiveTheme, IconName,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex,
    input::InputState,
    *,
};

use crate::{
    components::settings::section::{section_card, settings_input_row, static_row},
    db::{self, Db},
    models::AppSettings,
};

pub enum SettingsEvent {
    SettingsChanged(AppSettings),
}

impl EventEmitter<SettingsEvent> for SettingsPage {}

pub struct SettingsPage {
    pub db: Db,
    pub settings: AppSettings,
    count_input: Entity<InputState>,
    days_input: Entity<InputState>,
}

impl SettingsPage {
    pub fn new(db: Db, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = db::load_settings(&db).unwrap_or_default();
        let count_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.history_max_count.to_string())
                .placeholder("500")
        });
        let days_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.history_retention_days.to_string())
                .placeholder("30")
        });
        Self { db, settings, count_input, days_input }
    }

    pub fn update_settings(&mut self, settings: AppSettings, window: &mut Window, cx: &mut Context<Self>) {
        self.settings = settings.clone();
        let count_str = settings.history_max_count.to_string();
        let days_str = settings.history_retention_days.to_string();
        self.count_input.update(cx, |s, cx| s.set_value(count_str, window, cx));
        self.days_input.update(cx, |s, cx| s.set_value(days_str, window, cx));
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let max_count = self
            .count_input
            .read(cx)
            .value()
            .to_string()
            .parse::<i64>()
            .unwrap_or(500)
            .max(1);
        let ret_days = self
            .days_input
            .read(cx)
            .value()
            .to_string()
            .parse::<i64>()
            .unwrap_or(30)
            .max(0);
        let new_settings = AppSettings {
            history_max_count: max_count,
            history_retention_days: ret_days,
        };
        self.settings = new_settings.clone();
        cx.emit(SettingsEvent::SettingsChanged(new_settings.clone()));
        let db = self.db.clone();
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .spawn(async move { db::save_settings(&db, &new_settings) })
                .await
                .ok();
        })
        .detach();
        cx.notify();
    }

    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let defaults = AppSettings::default();
        self.settings = defaults.clone();
        cx.emit(SettingsEvent::SettingsChanged(defaults.clone()));
        let db = self.db.clone();
        let count_str = defaults.history_max_count.to_string();
        let days_str = defaults.history_retention_days.to_string();
        self.count_input.update(cx, |s, cx| s.set_value(count_str, window, cx));
        self.days_input.update(cx, |s, cx| s.set_value(days_str, window, cx));
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .spawn(async move { db::save_settings(&db, &defaults) })
                .await
                .ok();
        })
        .detach();
        cx.notify();
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count_input = self.count_input.clone();
        let days_input = self.days_input.clone();

        div()
            .id("settings-scroll")
            .size_full()
            .overflow_y_scroll()
            .child(
                v_flex()
                    .w(relative(0.5))
                    .min_w(px(320.))
                    .mx_auto()
                    .mt_8()
                    .pb_12()
                    .gap_8()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_xl()
                                    .font_semibold()
                                    .text_color(cx.theme().foreground)
                                    .child("Settings"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("Configure Puffin"),
                            ),
                    )
                    .child(
                        section_card(
                            "HISTORY",
                            cx,
                            v_flex()
                                .child(settings_input_row(
                                    "Max query count",
                                    "Number of history entries to keep",
                                    &count_input,
                                    cx,
                                    false,
                                ))
                                .child(settings_input_row(
                                    "Retention (days)",
                                    "Days to retain history (0 = forever)",
                                    &days_input,
                                    cx,
                                    true,
                                )),
                        ),
                    )
                    .child(
                        section_card(
                            "ABOUT",
                            cx,
                            v_flex()
                                .child(static_row("Version", "0.1.0", cx, false))
                                .child(static_row("Built with", "GPUI Component", cx, true)),
                        ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .justify_end()
                            .child(
                                Button::new("settings-reset")
                                    .ghost()
                                    .small()
                                    .icon(IconName::Undo)
                                    .label("Reset Defaults")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.reset(window, cx)
                                    })),
                            )
                            .child(
                                Button::new("settings-save")
                                    .primary()
                                    .small()
                                    .icon(IconName::Check)
                                    .label("Save")
                                    .on_click(cx.listener(|this, _, _, cx| this.save(cx))),
                            ),
                    ),
            )
    }
}

