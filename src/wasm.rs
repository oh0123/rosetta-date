//! WASM bindings – exposes core functionality to JavaScript via `wasm-bindgen`.
//!
//! Gated behind the `wasm` feature flag.

#[cfg(feature = "wasm")]
pub mod inner {
    use wasm_bindgen::prelude::*;

    /// Parse a date string and return an ISO 8601 representation.
    #[wasm_bindgen(js_name = "parseDate")]
    pub fn parse_date(input: &str) -> Result<String, JsValue> {
        let dt = crate::parser::parse(input).map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(format!("{}", dt))
    }

    /// Parse a date string and return a Unix timestamp (seconds).
    #[wasm_bindgen(js_name = "parseDateTimestamp")]
    pub fn parse_date_timestamp(input: &str) -> Result<f64, JsValue> {
        let dt = crate::parser::parse(input).map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(dt.timestamp() as f64)
    }

    /// Format a Unix timestamp with the given strftime format string.
    #[wasm_bindgen(js_name = "formatTimestamp")]
    pub fn format_timestamp(timestamp: f64, format: &str) -> Result<String, JsValue> {
        let dt = crate::datetime::RosettaDateTime::from_components(
            1970,
            1,
            1,
            0,
            0,
            0,
            crate::timezone::TzOffset::UTC,
        )
        .map_err(|e| JsValue::from_str(&e.to_string()))?
        .add_seconds(timestamp as i64);

        Ok(crate::formatter::format_datetime(&dt, format, None))
    }

    /// Return a relative time string (e.g. "5 minutes ago") for the given
    /// ISO date string compared to the current time.
    #[wasm_bindgen(js_name = "timeAgo")]
    pub fn time_ago(input: &str) -> Result<String, JsValue> {
        let dt = crate::parser::parse(input).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let now = crate::datetime::RosettaDateTime::now_utc();
        Ok(crate::formatter::time_ago(&dt, &now, None))
    }
}
