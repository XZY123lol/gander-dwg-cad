use std::error::Error;

use acadrust::{CadDocument, DwgWriter, EntityType, Line};

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "tests/fixtures/files/native.dwg".to_owned());

    let mut document = CadDocument::new();
    document.add_entity(EntityType::Line(Line::from_coords(
        0.0, 0.0, 0.0, 30.0, 40.0, 0.0,
    )))?;
    DwgWriter::write_to_file(path, &document)?;
    Ok(())
}
