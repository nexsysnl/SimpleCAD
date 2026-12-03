use boolmesh::prelude::Manifold;
use std::io::{self, Cursor, Write};
use zip::{ZipWriter, write::SimpleFileOptions};

pub fn stl(m: &Manifold) -> Vec<u8> {
    let mut out = vec![0; 80];
    out.extend((m.nf as u32).to_le_bytes());
    for (i, f) in m.hs.chunks_exact(3).enumerate() {
        for v in [m.fns[i], m.ps[f[0].tail], m.ps[f[1].tail], m.ps[f[2].tail]] {
            for n in v.to_array() {
                out.extend((n as f32).to_le_bytes())
            }
        }
        out.extend([0; 2]);
    }
    out
}
pub fn three_mf(m: &Manifold) -> io::Result<Vec<u8>> {
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    let opt = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    z.start_file("[Content_Types].xml", opt)?;
    write!(
        z,
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/></Types>"#
    )?;
    z.start_file("_rels/.rels", opt)?;
    write!(
        z,
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Target="/3D/3dmodel.model" Id="model" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/></Relationships>"#
    )?;
    z.start_file("3D/3dmodel.model", opt)?;
    write!(
        z,
        r#"<model unit="millimeter" xml:lang="nl-NL" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02"><resources><object id="1" type="model"><mesh><vertices>"#
    )?;
    for p in &m.ps {
        write!(z, r#"<vertex x="{}" y="{}" z="{}"/>"#, p.x, p.y, p.z)?;
    }
    write!(z, "</vertices><triangles>")?;
    for f in m.hs.chunks_exact(3) {
        write!(
            z,
            r#"<triangle v1="{}" v2="{}" v3="{}"/>"#,
            f[0].tail, f[1].tail, f[2].tail
        )?;
    }
    write!(
        z,
        r#"</triangles></mesh></object></resources><build><item objectid="1"/></build></model>"#
    )?;
    Ok(z.finish()?.into_inner())
}
