//! OCR client for ai-tool.
//! MVP backend: the local desktop-vision sidecar (`/ocr?window=...`).
//! This keeps the command stable for the AI while a native Rust backend is added later.

use serde_json::Value;

#[derive(Debug, Clone)]
pub struct OcrItem {
    pub text: String,
    pub x: f64,
    pub y: f64,
}

pub fn read_window(endpoint: &str, window: &str, full: bool) -> Result<Vec<OcrItem>, String> {
    if window.trim().is_empty() {
        return Err("window must not be empty".into());
    }
    let base = endpoint.trim_end_matches('/');
    let url = format!(
        "{}/ocr?window={}&full={}",
        base,
        encode_component(window),
        if full { "true" } else { "false" }
    );
    let body = ureq::get(&url)
        .set("User-Agent", "ai-tool/0.1")
        .timeout(std::time::Duration::from_secs(30))
        .call()
        .map_err(|e| format!("ocr request failed: {e}"))?
        .into_string()
        .map_err(|e| format!("ocr read response: {e}"))?;
    parse_response(&body)
}

#[cfg(windows)]
pub fn read_image(path: &str) -> Result<Vec<OcrItem>, String> {
    use windows::core::HSTRING;
    use windows::Graphics::Imaging::BitmapDecoder;
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::{FileAccessMode, StorageFile};

    let op = StorageFile::GetFileFromPathAsync(&HSTRING::from(path))
        .map_err(|e| format!("open image: {e}"))?;
    let file = pollster::block_on(op).map_err(|e| format!("open image: {e}"))?;
    let op = file
        .OpenAsync(FileAccessMode::Read)
        .map_err(|e| format!("open stream: {e}"))?;
    let stream = pollster::block_on(op).map_err(|e| format!("open stream: {e}"))?;
    let op = BitmapDecoder::CreateAsync(&stream)
        .map_err(|e| format!("decode image: {e}"))?;
    let decoder = pollster::block_on(op).map_err(|e| format!("decode image: {e}"))?;
    let op = decoder
        .GetSoftwareBitmapAsync()
        .map_err(|e| format!("software bitmap: {e}"))?;
    let bitmap = pollster::block_on(op).map_err(|e| format!("software bitmap: {e}"))?;
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|e| format!("Windows OCR engine unavailable: {e}"))?;
    let op = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("OCR recognize: {e}"))?;
    let result = pollster::block_on(op).map_err(|e| format!("OCR recognize: {e}"))?;
    let lines = result.Lines().map_err(|e| format!("OCR lines: {e}"))?;
    let mut out = Vec::new();
    for i in 0..lines.Size().unwrap_or(0) {
        let line = match lines.GetAt(i) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let text = line.Text().unwrap_or_default().to_string();
        if text.trim().is_empty() {
            continue;
        }
        let (x, y) = if let Ok(words) = line.Words() {
            if words.Size().unwrap_or(0) > 0 {
                if let Ok(word) = words.GetAt(0) {
                    if let Ok(rect) = word.BoundingRect() {
                        (rect.x as f64, rect.y as f64)
                    } else {
                        (0.0, 0.0)
                    }
                } else {
                    (0.0, 0.0)
                }
            } else {
                (0.0, 0.0)
            }
        } else {
            (0.0, 0.0)
        };
        out.push(OcrItem {
            text: text.trim().to_string(),
            x,
            y,
        });
    }
    Ok(out)
}

#[cfg(not(windows))]
pub fn read_image(_path: &str) -> Result<Vec<OcrItem>, String> {
    Err("Windows OCR image backend unavailable on this platform".into())
}

fn parse_response(body: &str) -> Result<Vec<OcrItem>, String> {
    let value: Value = serde_json::from_str(body).map_err(|e| format!("ocr json: {e}"))?;
    if value.get("ok").and_then(Value::as_bool) != Some(true) {
        return Err(format!("ocr backend error: {body}"));
    }
    let texts = value
        .get("texts")
        .and_then(Value::as_array)
        .ok_or_else(|| "ocr response missing texts".to_string())?;
    let mut out = Vec::new();
    for item in texts {
        let text = item
            .get("text")
            .or_else(|| item.get("t"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_string();
        if text.is_empty() {
            continue;
        }
        let (x, y) = if let (Some(x), Some(y)) = (
            item.get("x").and_then(Value::as_f64),
            item.get("y").and_then(Value::as_f64),
        ) {
            (x, y)
        } else if let Some(b) = item.get("box").and_then(Value::as_array) {
            let x = b.get(0).and_then(Value::as_f64).unwrap_or(0.0);
            let y = b.get(1).and_then(Value::as_f64).unwrap_or(0.0);
            (x, y)
        } else {
            (0.0, 0.0)
        };
        out.push(OcrItem { text, x, y });
    }
    Ok(out)
}

fn encode_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_spaces() {
        assert_eq!(
            encode_component("FlClash 主窗口"),
            "FlClash%20%E4%B8%BB%E7%AA%97%E5%8F%A3"
        );
    }

    #[test]
    fn parses_compact_and_full_shapes() {
        let compact = r#"{"ok":true,"texts":[{"t":"代理","x":1,"y":2}]}"#;
        let items = parse_response(compact).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].text, "代理");
        let full = r#"{"ok":true,"texts":[{"text":"仪表盘","box":[10,20,30,40],"score":0.9}]}"#;
        let items = parse_response(full).unwrap();
        assert_eq!(items[0].text, "仪表盘");
        assert_eq!(items[0].x, 10.0);
        assert_eq!(items[0].y, 20.0);
    }
}
