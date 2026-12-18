use std::io::{Cursor, Error, ErrorKind, Write};

use acadrust::io::dwg::dwg_reader::DwgReadOptions;
use acadrust::{DwgReader, DxfWriter};
use wasm_bindgen::prelude::*;

const MAX_INPUT_BYTES: usize = 64 * 1024 * 1024;
const MAX_DECOMPRESSED_BYTES: usize = 256 * 1024 * 1024;
const MAX_OUTPUT_BYTES: usize = 128 * 1024 * 1024;

struct BoundedWriter {
    bytes: Vec<u8>,
    limit: usize,
    exceeded: bool,
}

impl BoundedWriter {
    fn new(limit: usize) -> Self {
        Self {
            bytes: Vec::new(),
            limit,
            exceeded: false,
        }
    }
}

impl Write for BoundedWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let Some(new_len) = self.bytes.len().checked_add(bytes.len()) else {
            self.exceeded = true;
            return Err(Error::new(
                ErrorKind::InvalidData,
                "DXF output limit exceeded",
            ));
        };
        if new_len > self.limit {
            self.exceeded = true;
            return Err(Error::new(
                ErrorKind::InvalidData,
                "DXF output limit exceeded",
            ));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn convert(bytes: &[u8]) -> Result<String, String> {
    if bytes.is_empty() {
        return Err("The DWG file is empty.".to_owned());
    }
    if bytes.len() > MAX_INPUT_BYTES {
        return Err("This DWG file is larger than Gander's 64 MiB safety limit.".to_owned());
    }

    let options = DwgReadOptions {
        max_decompressed_bytes: Some(MAX_DECOMPRESSED_BYTES),
        // Gander only displays the document; retaining original DWG record bytes for a later
        // byte-exact DWG save would waste memory and is not needed for DXF export.
        skip_roundtrip_data: true,
        ..DwgReadOptions::default()
    };
    let mut reader = DwgReader::from_stream_with_options(Cursor::new(bytes), options);
    let document = reader
        .read()
        .map_err(|error| format!("The DWG file could not be read: {error}"))?;

    let mut output = BoundedWriter::new(MAX_OUTPUT_BYTES);
    let result = DxfWriter::new(&document).write_to_writer(&mut output);
    if output.exceeded {
        return Err(
            "The expanded drawing is larger than Gander's 128 MiB safety limit.".to_owned(),
        );
    }
    result.map_err(|error| format!("The drawing could not be prepared for display: {error}"))?;

    String::from_utf8(output.bytes)
        .map_err(|_| "The DWG reader produced text that Gander cannot display.".to_owned())
}

#[wasm_bindgen]
pub fn dwg_to_dxf(bytes: &[u8]) -> Result<String, JsValue> {
    convert(bytes).map_err(|message| JsValue::from_str(&message))
}

#[cfg(test)]
mod tests {
    use super::*;
    use acadrust::{CadDocument, DwgWriter, EntityType, Line};

    #[test]
    fn reads_native_dwg_bytes_without_a_file_path() {
        let mut document = CadDocument::new();
        document
            .add_entity(EntityType::Line(Line::from_coords(
                1.0, 2.0, 0.0, 30.0, 40.0, 0.0,
            )))
            .unwrap();

        let bytes = DwgWriter::write_to_vec(&document).unwrap();
        let dxf = convert(&bytes).unwrap();

        assert!(dxf.contains("SECTION"));
        assert!(dxf.contains("LINE"));
        assert!(dxf.contains("30"));
    }

    #[test]
    fn bounded_writer_stops_before_exceeding_its_limit() {
        let mut writer = BoundedWriter::new(3);
        assert_eq!(writer.write(b"abc").unwrap(), 3);
        assert!(writer.write(b"d").is_err());
        assert!(writer.exceeded);
        assert_eq!(writer.bytes, b"abc");
    }

    #[test]
    fn rejects_empty_and_oversized_input_before_parsing() {
        assert!(convert(&[]).unwrap_err().contains("empty"));
        let oversized = vec![0; MAX_INPUT_BYTES + 1];
        assert!(convert(&oversized).unwrap_err().contains("64 MiB"));
    }
}
