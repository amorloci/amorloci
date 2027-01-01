use crate::{Result, ring::Mesh};
use std::io::{Cursor, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
</Types>
"#;

const RELATIONSHIPS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Target="/3D/3dmodel.model" Id="model" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>
"#;

pub fn encode(mesh: &Mesh) -> Result<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("[Content_Types].xml", options)?;
    zip.write_all(TYPES.as_bytes())?;
    zip.start_file("_rels/.rels", options)?;
    zip.write_all(RELATIONSHIPS.as_bytes())?;

    zip.start_file("3D/3dmodel.model", options)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<model unit="millimeter" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <metadata name="Title">Amor Loci Ridge</metadata>
  <metadata name="Description">Terrain by Mapterhorn. Sources and licenses at https://mapterhorn.com/attribution/</metadata>
  <resources><object id="1" type="model"><mesh><vertices>
"#,
    )?;
    let (min_x, min_y) = mesh.vertices.iter().fold(
        (f64::INFINITY, f64::INFINITY),
        |(min_x, min_y), &[x, y, _]| (min_x.min(x), min_y.min(y)),
    );
    for &[x, y, z] in &mesh.vertices {
        writeln!(
            zip,
            r#"    <vertex x="{:.5}" y="{:.5}" z="{z:.5}"/>"#,
            x - min_x,
            y - min_y,
        )?;
    }
    zip.write_all(b"  </vertices><triangles>\n")?;
    for &[a, b, c] in &mesh.triangles {
        writeln!(zip, r#"    <triangle v1="{a}" v2="{b}" v3="{c}"/>"#)?;
    }
    zip.write_all(
        b"  </triangles></mesh></object></resources>\n  <build><item objectid=\"1\"/></build>\n</model>\n",
    )?;
    Ok(zip.finish()?.into_inner())
}
