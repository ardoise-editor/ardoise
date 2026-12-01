// i18n is loaded by rust-i18n from src/i18n/*.json
// The t!() macro is available globally after the #[rust_i18n::i18n] attribute in main.rs

/// `value` with `places` decimals, written as the interface language does.
pub fn decimal(value: f64, places: usize) -> String {
    format!("{value:.places$}").replace('.', &t!("number.decimal_separator"))
}
