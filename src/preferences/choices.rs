//! The settings that are a choice among a few values, or a switch, and that
//! need nothing but the setting itself: one table says each one's group,
//! label, values, and how it is read from and written to the settings.

use iced::Element;

use super::groups::{Group, Setting};
use super::{setting_row, switch, PreferencesMessage};
use crate::app::Message;
use crate::config::Config;
use crate::theme;

/// What a setting can be.
pub enum Kind {
    Switch {
        get: fn(&Config) -> bool,
        set: fn(&mut Config, bool),
    },
    /// A value and what it is called.
    Pick {
        values: fn() -> Vec<(&'static str, String)>,
        get: fn(&Config) -> String,
        set: fn(&mut Config, &str),
    },
}

pub struct Choice {
    pub key: &'static str,
    pub group: Group,
    pub label: fn() -> String,
    pub kind: Kind,
}

fn words(list: &[&'static str]) -> Vec<(&'static str, String)> {
    list.iter().map(|v| (*v, (*v).to_string())).collect()
}

fn number<T: std::str::FromStr>(value: &str, then: impl FnOnce(T)) {
    if let Ok(parsed) = value.trim_end_matches(['%', 's', ' ']).trim().parse::<T>() {
        then(parsed);
    }
}

pub const CHOICES: &[Choice] = &[
    Choice {
        key: "ui_scale",
        group: Group::Display,
        label: || t!("prefs.ui_scale").to_string(),
        kind: Kind::Pick {
            values: || words(&["80%", "90%", "100%", "110%", "125%", "150%", "175%", "200%"]),
            get: |c| format!("{:.0}%", c.ui_scale * 100.0),
            set: |c, v| number::<f32>(v, |p| c.ui_scale = (p / 100.0).clamp(0.5, 3.0)),
        },
    },
    Choice {
        key: "line_height",
        group: Group::Display,
        label: || t!("prefs.line_height").to_string(),
        kind: Kind::Pick {
            values: || words(&["1.3", "1.4", "1.5", "1.6", "1.7", "1.8", "2.0", "2.2"]),
            get: |c| format!("{:.1}", c.line_height),
            set: |c, v| number::<f32>(v, |p| c.line_height = p.clamp(1.0, 3.0)),
        },
    },
    Choice {
        key: "ligatures",
        group: Group::Display,
        label: || t!("prefs.ligatures").to_string(),
        kind: Kind::Switch {
            get: |c| c.ligatures,
            set: |c, on| c.ligatures = on,
        },
    },
    Choice {
        key: "cursor_shape",
        group: Group::Display,
        label: || t!("prefs.cursor_shape").to_string(),
        kind: Kind::Pick {
            values: || {
                vec![
                    ("bar", t!("prefs.cursor_bar").to_string()),
                    ("block", t!("prefs.cursor_block").to_string()),
                    ("underline", t!("prefs.cursor_underline").to_string()),
                ]
            },
            get: |c| c.cursor_shape.clone(),
            set: |c, v| c.cursor_shape = v.to_string(),
        },
    },
    Choice {
        key: "cursor_blink",
        group: Group::Display,
        label: || t!("prefs.cursor_blink").to_string(),
        kind: Kind::Switch {
            get: |c| c.cursor_blink,
            set: |c, on| c.cursor_blink = on,
        },
    },
    Choice {
        key: "auto_save_delay",
        group: Group::Files,
        label: || t!("prefs.auto_save_delay").to_string(),
        kind: Kind::Pick {
            values: || words(&["0.5 s", "0.7 s", "1 s", "2 s", "3 s", "5 s", "10 s", "30 s"]),
            get: |c| {
                let s = c.auto_save_delay_ms as f32 / 1000.0;
                if s.fract() == 0.0 {
                    format!("{s:.0} s")
                } else {
                    format!("{s:.1} s")
                }
            },
            set: |c, v| number::<f32>(v, |p| c.auto_save_delay_ms = (p * 1000.0).round() as u32),
        },
    },
    Choice {
        key: "external_changes",
        group: Group::Files,
        label: || t!("prefs.external_changes").to_string(),
        kind: Kind::Pick {
            values: || {
                vec![
                    ("reload", t!("prefs.external_reload").to_string()),
                    ("warn", t!("prefs.external_warn").to_string()),
                    ("ignore", t!("prefs.external_ignore").to_string()),
                ]
            },
            get: |c| c.external_changes.clone(),
            set: |c, v| c.external_changes = v.to_string(),
        },
    },
    Choice {
        key: "max_open_mb",
        group: Group::Files,
        label: || t!("prefs.max_open_mb").to_string(),
        kind: Kind::Pick {
            values: || words(&["16 MB", "32 MB", "64 MB", "128 MB", "256 MB", "512 MB"]),
            get: |c| format!("{} MB", c.max_open_mb),
            set: |c, v| {
                if let Some(n) = v.split_whitespace().next().and_then(|n| n.parse().ok()) {
                    c.max_open_mb = n;
                }
            },
        },
    },
    Choice {
        key: "recent_files_max",
        group: Group::Files,
        label: || t!("prefs.recent_files_max").to_string(),
        kind: Kind::Pick {
            values: || words(&["5", "10", "15", "20", "30", "50"]),
            get: |c| c.recent_files_max.to_string(),
            set: |c, v| number::<usize>(v, |p| c.recent_files_max = p.clamp(1, 100)),
        },
    },
    Choice {
        key: "confirm_quit",
        group: Group::Files,
        label: || t!("prefs.confirm_quit").to_string(),
        kind: Kind::Switch {
            get: |c| c.confirm_quit,
            set: |c, on| c.confirm_quit = on,
        },
    },
    Choice {
        key: "format_selection_only",
        group: Group::Files,
        label: || t!("prefs.format_selection_only").to_string(),
        kind: Kind::Switch {
            get: |c| c.format_selection_only,
            set: |c, on| c.format_selection_only = on,
        },
    },
];

/// Puts a value in the setting named `key`.
pub fn set(config: &mut Config, key: &str, value: &str) {
    let Some(choice) = CHOICES.iter().find(|c| c.key == key) else {
        return;
    };
    match &choice.kind {
        Kind::Switch { set, .. } => set(config, value == "true"),
        Kind::Pick { set, .. } => set(config, value),
    }
}

/// The rows of these settings, for the page.
pub fn settings<'a>(config: &Config, dark: bool) -> Vec<Setting<'a>> {
    CHOICES
        .iter()
        .map(|choice| {
            let label = (choice.label)();
            let control: Element<'a, Message> = match &choice.kind {
                Kind::Switch { get, .. } => {
                    let on = get(config);
                    switch(
                        dark,
                        on,
                        Message::Preferences(PreferencesMessage::Set(
                            choice.key,
                            (!on).to_string(),
                        )),
                    )
                }
                Kind::Pick { values, get, .. } => {
                    let shown = values();
                    let current = get(config);
                    let key = choice.key;
                    let options: Vec<Named> = shown
                        .iter()
                        .map(|(v, l)| Named {
                            value: v,
                            label: l.clone(),
                        })
                        .collect();
                    let selected = options.iter().find(|o| o.value == current).cloned().or(
                        // A value written by hand stays shown.
                        Some(Named {
                            value: "",
                            label: current.clone(),
                        }),
                    );
                    iced::widget::pick_list(options, selected, move |picked: Named| {
                        Message::Preferences(PreferencesMessage::Set(key, picked.value.to_string()))
                    })
                    .padding([6, 12])
                    .width(150)
                    .text_size(13)
                    .style(theme::Select { dark }.style())
                    .menu_style(theme::Select { dark }.menu_style())
                    .into()
                }
            };
            Setting {
                group: choice.group,
                label: label.clone(),
                element: setting_row(label, control),
            }
        })
        .collect()
}

/// A value of a list, with what it is called.
#[derive(Debug, Clone, PartialEq)]
struct Named {
    value: &'static str,
    label: String,
}

impl std::fmt::Display for Named {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_value_of_each_choice_is_written_and_read_back() {
        for choice in CHOICES {
            let mut config = Config::default();
            match &choice.kind {
                Kind::Switch { get, .. } => {
                    set(&mut config, choice.key, "true");
                    assert!(get(&config), "{}", choice.key);
                    set(&mut config, choice.key, "false");
                    assert!(!get(&config), "{}", choice.key);
                }
                Kind::Pick { values, get, .. } => {
                    for (value, _) in values() {
                        set(&mut config, choice.key, value);
                        assert_eq!(get(&config), value, "{}", choice.key);
                    }
                }
            }
        }
    }

    #[test]
    fn the_defaults_are_among_the_values_and_change_nothing() {
        let config = Config::default();
        for choice in CHOICES {
            if let Kind::Pick { values, get, .. } = &choice.kind {
                let now = get(&config);
                assert!(
                    values().iter().any(|(v, _)| *v == now),
                    "{} {now}",
                    choice.key
                );
            }
        }
        assert_eq!(config.auto_save_delay_ms, 700);
    }

    #[test]
    fn a_value_out_of_range_is_kept_within_reason() {
        let mut config = Config::default();
        set(&mut config, "ui_scale", "900%");
        assert_eq!(config.ui_scale, 3.0);
        set(&mut config, "recent_files_max", "0");
        assert_eq!(config.recent_files_max, 1);
        set(&mut config, "nothing", "x");
    }
}
