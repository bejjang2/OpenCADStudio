//! Self-contained offline HTML viewer generator with geometry deduplication
//! and gzip compression (`DecompressionStream('gzip')` in browsers).

use std::collections::BTreeMap;
use std::io::Write;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use document::entities::BoundaryEdge;
use document::EntityType;
use flate2::write::GzEncoder;
use flate2::Compression;
use ocs_render::scene::model::pdf_vector::{compose_hangul_nfc, is_hangul};
use serde::Serialize;

use crate::convert::{ConvertedPage, PageStats};

const TEMPLATE: &str = include_str!("viewer_template.html");

#[derive(Serialize)]
struct ViewerMeta<'a> {
    input_file: &'a str,
    stem: &'a str,
    scale: f64,
    version: &'a str,
    raster_mode: &'a str,
    pages: Vec<&'a PageStats>,
    outputs: &'a [String],
    warnings: &'a [String],
}

#[derive(Default, Serialize)]
struct PageGeom {
    /// Pool indices for LWPOLYLINE / SPLINE curves
    p: Vec<usize>,
    /// Pool indices for SOLID fills
    s: Vec<usize>,
    /// Pool indices for HATCH boundaries
    h: Vec<usize>,
    /// Raw LINE segments `[x1, y1, x2, y2]`
    l: Vec<[f64; 4]>,
    /// Raw CIRCLEs `[cx, cy, r]`
    c: Vec<[f64; 3]>,
    /// Raw ARCs `[cx, cy, r, start_deg, end_deg]`
    a: Vec<[f64; 5]>,
    /// Raw ELLIPSEs `[cx, cy, mx, my, ratio, start_param, end_param]`
    e: Vec<[f64; 7]>,
}

#[derive(Serialize)]
struct GeomBundle {
    pool: Vec<Vec<f64>>,
    pages: BTreeMap<String, PageGeom>,
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn safe_json<T: Serialize>(value: &T) -> Result<String, String> {
    let raw = serde_json::to_string(value).map_err(|e| format!("JSON serialization error: {e}"))?;
    Ok(raw.replace("</", "<\\/"))
}

fn intern_poly(
    pts: Vec<f64>,
    pool_map: &mut BTreeMap<Vec<i64>, usize>,
    pool: &mut Vec<Vec<f64>>,
) -> usize {
    let key: Vec<i64> = pts.iter().map(|v| (v * 10.0).round() as i64).collect();
    if let Some(&idx) = pool_map.get(&key) {
        return idx;
    }
    let idx = pool.len();
    pool_map.insert(key, idx);
    pool.push(pts);
    idx
}

#[allow(clippy::too_many_arguments)]
pub fn build_viewer_html(
    title: &str,
    input_file: &str,
    stem: &str,
    scale: f64,
    version: &str,
    raster_mode: &str,
    pages: &[ConvertedPage],
    outputs: &[String],
    warnings: &[String],
) -> Result<String, String> {
    let mut pool_map: BTreeMap<Vec<i64>, usize> = BTreeMap::new();
    let mut pool: Vec<Vec<f64>> = Vec::new();
    let mut page_geoms: BTreeMap<String, PageGeom> = BTreeMap::new();
    let mut mtext_rows: Vec<serde_json::Value> = Vec::new();

    for cp in pages {
        let mut pg = PageGeom::default();
        for e in cp.doc.model_space_entities() {
            match e {
                EntityType::LwPolyline(pl) if pl.vertices.len() >= 2 => {
                    let mut coords = Vec::with_capacity(pl.vertices.len() * 2 + 2);
                    for v in &pl.vertices {
                        coords.push(round1(v.location.x));
                        coords.push(round1(v.location.y));
                    }
                    if pl.is_closed {
                        coords.push(round1(pl.vertices[0].location.x));
                        coords.push(round1(pl.vertices[0].location.y));
                    }
                    pg.p.push(intern_poly(coords, &mut pool_map, &mut pool));
                }
                EntityType::Spline(sp) if sp.control_points.len() >= 2 => {
                    let mut coords = Vec::with_capacity(sp.control_points.len() * 2 + 2);
                    for pt in &sp.control_points {
                        coords.push(round1(pt.x));
                        coords.push(round1(pt.y));
                    }
                    if sp.flags.closed {
                        coords.push(round1(sp.control_points[0].x));
                        coords.push(round1(sp.control_points[0].y));
                    }
                    pg.p.push(intern_poly(coords, &mut pool_map, &mut pool));
                }
                EntityType::Solid(s) => {
                    let tri = (s.third_corner.x - s.fourth_corner.x).abs() <= 1e-9
                        && (s.third_corner.y - s.fourth_corner.y).abs() <= 1e-9;
                    let coords = if tri {
                        vec![
                            round1(s.first_corner.x),
                            round1(s.first_corner.y),
                            round1(s.second_corner.x),
                            round1(s.second_corner.y),
                            round1(s.third_corner.x),
                            round1(s.third_corner.y),
                        ]
                    } else {
                        vec![
                            round1(s.first_corner.x),
                            round1(s.first_corner.y),
                            round1(s.second_corner.x),
                            round1(s.second_corner.y),
                            round1(s.fourth_corner.x),
                            round1(s.fourth_corner.y),
                            round1(s.third_corner.x),
                            round1(s.third_corner.y),
                        ]
                    };
                    pg.s.push(intern_poly(coords, &mut pool_map, &mut pool));
                }
                EntityType::Hatch(h) => {
                    for path in &h.paths {
                        for edge in &path.edges {
                            if let BoundaryEdge::Polyline(poly) = edge {
                                if poly.vertices.len() >= 3 {
                                    let mut coords = Vec::with_capacity(poly.vertices.len() * 2);
                                    for v in &poly.vertices {
                                        coords.push(round1(v.x));
                                        coords.push(round1(v.y));
                                    }
                                    pg.h.push(intern_poly(coords, &mut pool_map, &mut pool));
                                }
                            }
                        }
                    }
                }
                EntityType::Line(l) => {
                    pg.l.push([
                        round2(l.start.x),
                        round2(l.start.y),
                        round2(l.end.x),
                        round2(l.end.y),
                    ]);
                }
                EntityType::Circle(c) => {
                    pg.c.push([round1(c.center.x), round1(c.center.y), round1(c.radius)]);
                }
                EntityType::Arc(a) => {
                    pg.a.push([
                        round1(a.center.x),
                        round1(a.center.y),
                        round1(a.radius),
                        round1(a.start_angle.to_degrees()),
                        round1(a.end_angle.to_degrees()),
                    ]);
                }
                EntityType::Ellipse(el) => {
                    pg.e.push([
                        round1(el.center.x),
                        round1(el.center.y),
                        round2(el.major_axis.x),
                        round2(el.major_axis.y),
                        round3(el.minor_axis_ratio),
                        round3(el.start_parameter),
                        round3(el.end_parameter),
                    ]);
                }
                EntityType::MText(m) => {
                    let val = compose_hangul_nfc(&m.value);
                    let note = if val.chars().any(is_hangul) {
                        "hangul_text"
                    } else {
                        ""
                    };
                    mtext_rows.push(serde_json::json!([
                        cp.page,
                        format!("0x{:X}", m.common.handle.value()),
                        compose_hangul_nfc(&m.common.layer),
                        val,
                        round2(m.insertion_point.x),
                        round2(m.insertion_point.y),
                        round2(m.height),
                        round1(m.rotation.to_degrees()),
                        note
                    ]));
                }
                EntityType::Text(t) => {
                    let val = compose_hangul_nfc(&t.value);
                    let note = if val.chars().any(is_hangul) {
                        "hangul_text"
                    } else {
                        ""
                    };
                    mtext_rows.push(serde_json::json!([
                        cp.page,
                        format!("0x{:X}", t.common.handle.value()),
                        compose_hangul_nfc(&t.common.layer),
                        val,
                        round2(t.insertion_point.x),
                        round2(t.insertion_point.y),
                        round2(t.height),
                        round1(t.rotation.to_degrees()),
                        note
                    ]));
                }
                _ => {}
            }
        }
        page_geoms.insert(cp.page.to_string(), pg);
    }

    let meta = ViewerMeta {
        input_file,
        stem,
        scale,
        version,
        raster_mode,
        pages: pages.iter().map(|cp| &cp.stats).collect(),
        outputs,
        warnings,
    };

    let bundle = GeomBundle {
        pool,
        pages: page_geoms,
    };
    let raw_geom =
        serde_json::to_vec(&bundle).map_err(|e| format!("Geometry JSON serialization failed: {e}"))?;
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder
        .write_all(&raw_geom)
        .map_err(|e| format!("Gzip compression failed: {e}"))?;
    let gz_bytes = encoder
        .finish()
        .map_err(|e| format!("Gzip finish failed: {e}"))?;
    let gz_b64 = BASE64.encode(gz_bytes);

    let html = TEMPLATE
        .replace("__TITLE__", &escape_html(title))
        .replace("__META_JSON__", &safe_json(&meta)?)
        .replace("__MTEXT_JSON__", &safe_json(&mtext_rows)?)
        .replace("__GEOM_GZ_B64__", &gz_b64);

    Ok(html)
}

#[cfg(test)]
mod tests {
    use super::*;
    use document::entities::{Line, MText};
    use document::types::Vector3;
    use document::Document;
    use flate2::read::GzDecoder;
    use std::io::Read;

    #[test]
    fn builds_offline_html_with_gzip_and_escaped_script() {
        let mut doc = Document::new();
        let mut line = Line::new();
        line.start = Vector3::new(0.0, 0.0, 0.0);
        line.end = Vector3::new(100.0, 50.0, 0.0);
        line.common.handle = doc.allocate_handle();
        let _ = doc.add_entity(EntityType::Line(line));

        let mut mt = MText::new();
        // NFD Hangul "가" + potential script breakout tag
        mt.value = "\u{1100}\u{1161}</SCRIPT><test>".to_string();
        mt.insertion_point = Vector3::new(10.0, 20.0, 0.0);
        mt.height = 3.0;
        mt.common.layer = "PDF_Text".to_string();
        mt.common.handle = doc.allocate_handle();
        let _ = doc.add_entity(EntityType::MText(Box::new(mt)));

        let stats = crate::convert::compute_page_stats(1, &doc, 2);
        let cp = ConvertedPage {
            page: 1,
            doc,
            stats,
        };

        let html = build_viewer_html(
            "테스트 <도면>",
            "test.pdf",
            "test",
            25.4,
            "2018",
            "centerline",
            &[cp],
            &["test.dxf".to_string(), "test.dwg".to_string()],
            &[],
        )
        .unwrap();

        assert!(html.contains("테스트 &lt;도면&gt;"));
        assert!(!html.contains("</SCRIPT>"));
        assert!(html.contains("<\\/SCRIPT>"));
        assert!(html.contains("\u{AC00}")); // composed NFC 가
        assert!(!html.contains("http://") && !html.contains("https://"));

        // Extract and verify gzip geometry payload decompresses cleanly.
        let marker = "<script id=\"geom-gz-b64\" type=\"text/plain\">";
        let start = html.find(marker).unwrap() + marker.len();
        let end = html[start..].find("</script>").unwrap() + start;
        let gz_bytes = BASE64.decode(html[start..end].trim()).unwrap();
        let mut dec = GzDecoder::new(&gz_bytes[..]);
        let mut json_str = String::new();
        dec.read_to_string(&mut json_str).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(parsed["pages"]["1"]["l"][0][2], 100.0);
    }
}

