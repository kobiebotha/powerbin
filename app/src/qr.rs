use base64::{Engine, engine::general_purpose::STANDARD};
use qrcode::{EcLevel, QrCode, render::svg};

/// A self-contained image: no pairing address is sent to a QR service.
pub fn data_url(value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    let Ok(code) = QrCode::with_error_correction_level(value.as_bytes(), EcLevel::M) else {
        return String::new();
    };
    // Keep the standard four-module quiet zone on a solid white background.
    // Integer module dimensions and crispEdges preserve the square grid.
    let image = code
        .render::<svg::Color>()
        .quiet_zone(true)
        .module_dimensions(6, 6)
        .build();
    format!("data:image/svg+xml;base64,{}", STANDARD.encode(image))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(value: &str) -> String {
        let encoded = data_url(value);
        let data = encoded.strip_prefix("data:image/svg+xml;base64,").unwrap();
        String::from_utf8(STANDARD.decode(data).unwrap()).unwrap()
    }

    #[test]
    fn pairing_qr_is_a_self_contained_crisp_black_and_white_svg() {
        let url = "https://my-relay.example.test/powerbin/";
        let svg = image(url);
        let code = QrCode::new(url).unwrap();
        let dimension = (code.width() + 8) * 6;
        assert!(svg.contains("xmlns=\"http://www.w3.org/2000/svg\""));
        assert!(svg.contains("shape-rendering=\"crispEdges\""));
        assert!(svg.contains(&format!("viewBox=\"0 0 {dimension} {dimension}\"")));
        assert!(svg.contains("fill=\"#fff\""));
        assert!(svg.contains("fill=\"#000\""));
        assert!(svg.contains("M24 24"));
        assert_ne!(svg, image("https://another-relay.example.test/"));
    }

    #[test]
    fn absent_or_oversized_addresses_leave_the_text_url_as_a_fallback() {
        assert!(data_url("").is_empty());
        assert!(data_url(&"https://example.test/".repeat(1000)).is_empty());
    }
}
