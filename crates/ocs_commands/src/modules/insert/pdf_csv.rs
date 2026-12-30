//! CSV review & override table for PDF/raster-to-CAD conversion.
//!
//! Lets users export converted entities (`LINE`, `ARC`, `CIRCLE`, `LWPOLYLINE`,
//! `SPLINE`, `SOLID`, `HATCH`, `MTEXT`) into an Excel-compatible UTF-8 BOM CSV,
//! inspect or edit difficult items (such as unmapped Hangul text or imprecise
//! traced shapes), and re-import the CSV to atomically keep, update, delete,
//! or add entities.

use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;

use document::entities::{
    Arc, AttachmentPoint, BoundaryEdge, BoundaryPath, Circle, Hatch, Line, LwPolyline, LwVertex,
    MText, PolylineEdge, Solid, Spline,
};
use document::types::{Color, Handle, LineWeight, Vector2, Vector3};
use document::{Document, EntityType};

use super::csv_cell::{guard, unguard};
use super::csv_edit::edit;
use crate::scene::model::pdf_vector::{compose_hangul_nfc, is_hangul};

/// Column header written to exported review tables (UTF-8 BOM prepended).
pub const CSV_HEADER: [&str; 21] = [
    "handle",
    "action",
    "entity_type",
    "layer",
    "color_rgb",
    "lineweight",
    "text",
    "x1",
    "y1",
    "x2",
    "y2",
    "center_x",
    "center_y",
    "radius",
    "start_angle_deg",
    "end_angle_deg",
    "points",
    "closed",
    "rotation_deg",
    "height",
    "source_note",
];

/// The length of a cell that a spreadsheet cut. Excel holds 32,767 characters
/// in a cell and cuts a longer one of a CSV file at 32,759.
const CUT_CELL: std::ops::RangeInclusive<usize> = 32_759..=32_767;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CsvAction {
    #[default]
    Keep,
    Update,
    Delete,
    Add,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsvEntityKind {
    Line,
    Arc,
    Circle,
    LwPolyline,
    Spline,
    Solid,
    Hatch,
    MText,
}

#[derive(Clone, Debug, Default)]
pub struct CsvRow {
    pub line_no: usize,
    pub handle: Option<u64>,
    pub action: CsvAction,
    pub entity_type: Option<CsvEntityKind>,
    pub layer: Option<String>,
    pub color_rgb: Option<[u8; 3]>,
    pub lineweight: Option<i16>,
    pub text: String,
    pub x1: Option<f64>,
    pub y1: Option<f64>,
    pub x2: Option<f64>,
    pub y2: Option<f64>,
    pub center_x: Option<f64>,
    pub center_y: Option<f64>,
    pub radius: Option<f64>,
    pub start_angle_deg: Option<f64>,
    pub end_angle_deg: Option<f64>,
    /// `[x, y, bulge]` triples (`bulge == 0.0` for straight segments or splines).
    pub points: Vec<[f64; 3]>,
    pub closed: Option<bool>,
    pub rotation_deg: Option<f64>,
    pub height: Option<f64>,
    pub source_note: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvError {
    pub line_no: usize,
    pub message: String,
}

impl std::fmt::Display for CsvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line_no, self.message)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CsvApplyReport {
    pub kept: usize,
    pub updated: usize,
    pub deleted: usize,
    pub added: usize,
}

fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        let mut out = String::with_capacity(field.len() + 2);
        out.push('"');
        for ch in field.chars() {
            if ch == '"' {
                out.push('"');
            }
            out.push(ch);
        }
        out.push('"');
        out
    } else {
        field.to_string()
    }
}

pub(super) fn fmt_num(v: f64) -> String {
    let rounded = (v * 1_000_000.0).round() / 1_000_000.0;
    if rounded == 0.0 {
        "0".to_string()
    } else {
        format!("{rounded}")
    }
}

pub(super) fn fmt_color(color: Color) -> String {
    match color {
        Color::Rgb { r, g, b } => format!("{r},{g},{b}"),
        Color::Index(1) => "255,0,0".to_string(),
        Color::Index(2) => "255,255,0".to_string(),
        Color::Index(3) => "0,255,0".to_string(),
        Color::Index(4) => "0,255,255".to_string(),
        Color::Index(5) => "0,0,255".to_string(),
        Color::Index(6) => "255,0,255".to_string(),
        Color::Index(7) => "0,0,0".to_string(),
        _ => String::new(),
    }
}

fn fmt_lineweight(lw: LineWeight) -> String {
    match lw {
        LineWeight::Value(v) => v.to_string(),
        _ => String::new(),
    }
}

fn fmt_points(pts: impl Iterator<Item = [f64; 2]>) -> String {
    pts.map(|[x, y]| format!("{}:{}", fmt_num(x), fmt_num(y)))
        .collect::<Vec<_>>()
        .join(";")
}

fn fmt_poly_points(pts: impl Iterator<Item = (f64, f64, f64)>) -> String {
    pts.map(|(x, y, bulge)| {
        if bulge.abs() > 1e-9 {
            format!("{}:{}:{}", fmt_num(x), fmt_num(y), fmt_num(bulge))
        } else {
            format!("{}:{}", fmt_num(x), fmt_num(y))
        }
    })
    .collect::<Vec<_>>()
    .join(";")
}

pub(super) fn solid_is_triangle(s: &Solid) -> bool {
    (s.third_corner.x - s.fourth_corner.x).abs() <= 1e-9
        && (s.third_corner.y - s.fourth_corner.y).abs() <= 1e-9
        && (s.third_corner.z - s.fourth_corner.z).abs() <= 1e-9
}

pub(super) fn hatch_export_boundary(h: &Hatch) -> (String, String, &'static str) {
    let Some(path) = h.paths.first() else {
        return (String::new(), "false".to_string(), "complex_hatch");
    };
    let multi = h.paths.len() > 1;
    if let [BoundaryEdge::Polyline(poly)] = path.edges.as_slice() {
        let pts_str = fmt_poly_points(poly.vertices.iter().map(|v| (v.x, v.y, v.z)));
        let closed_str = if poly.is_closed { "true" } else { "false" }.to_string();
        let note = if multi {
            "complex_hatch"
        } else if h.is_solid {
            "solid_hatch"
        } else {
            "pattern_hatch"
        };
        return (pts_str, closed_str, note);
    }
    if !path.edges.is_empty() && path.edges.iter().all(|e| matches!(e, BoundaryEdge::Line(_))) {
        let pts = path.edges.iter().filter_map(|e| match e {
            BoundaryEdge::Line(l) => Some([l.start.x, l.start.y]),
            _ => None,
        });
        return (fmt_points(pts), "true".to_string(), "complex_hatch");
    }
    (String::new(), "false".to_string(), "complex_hatch")
}

/// Export drawing entities (or all supported model-space entities if `handles`
/// is empty) to an Excel-compatible UTF-8 BOM CSV string.
pub fn export_entities_csv(
    doc: &Document,
    handles: &[Handle],
    notes: &HashMap<Handle, String>,
) -> String {
    export_entities_csv_with_count(doc, handles, notes).0
}

/// Export drawing entities and also return the exact number of exported rows
/// (unaffected by multiline `MTEXT` newlines inside quoted fields).
pub fn export_entities_csv_with_count(
    doc: &Document,
    handles: &[Handle],
    notes: &HashMap<Handle, String>,
) -> (String, usize) {
    let mut out = String::new();
    let mut count = 0usize;
    // Prepend UTF-8 BOM so Microsoft Excel opens Hangul text cleanly.
    out.push('\u{FEFF}');
    out.push_str(&CSV_HEADER.join(","));
    out.push('\n');

    let mut write_entity = |out: &mut String, e: &EntityType| {
        let common = e.common();
        // A spreadsheet would read a bare 1E5 as a number.
        let h_str = format!("0x{:X}", common.handle.value());
        let layer = compose_hangul_nfc(&common.layer);
        let color = fmt_color(common.color);
        let lw = fmt_lineweight(common.line_weight);
        let custom_note = notes.get(&common.handle).cloned().unwrap_or_default();

        let (kind, text, x1, y1, x2, y2, cx, cy, r, sa, ea, pts, closed, rot, ht, auto_note) =
            match e {
                EntityType::Line(l) => {
                    let len = (l.end.x - l.start.x).hypot(l.end.y - l.start.y);
                    let note = if len < 0.05 { "short_segment" } else { "" };
                    (
                        "LINE",
                        String::new(),
                        fmt_num(l.start.x),
                        fmt_num(l.start.y),
                        fmt_num(l.end.x),
                        fmt_num(l.end.y),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        note,
                    )
                }
                EntityType::Arc(a) => (
                    "ARC",
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    fmt_num(a.center.x),
                    fmt_num(a.center.y),
                    fmt_num(a.radius),
                    fmt_num(a.start_angle.to_degrees()),
                    fmt_num(a.end_angle.to_degrees()),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    "",
                ),
                EntityType::Circle(c) => (
                    "CIRCLE",
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    fmt_num(c.center.x),
                    fmt_num(c.center.y),
                    fmt_num(c.radius),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    "",
                ),
                EntityType::LwPolyline(pl) => (
                    "LWPOLYLINE",
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    fmt_poly_points(
                        pl.vertices
                            .iter()
                            .map(|v| (v.location.x, v.location.y, v.bulge)),
                    ),
                    if pl.is_closed { "true" } else { "false" }.to_string(),
                    String::new(),
                    String::new(),
                    if pl.vertices.len() > 24 {
                        "dense_polyline"
                    } else {
                        ""
                    },
                ),
                EntityType::Spline(sp) => (
                    "SPLINE",
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    fmt_points(sp.control_points.iter().map(|p| [p.x, p.y])),
                    if sp.flags.closed { "true" } else { "false" }.to_string(),
                    String::new(),
                    String::new(),
                    "complex_spline",
                ),
                EntityType::Solid(s) => {
                    // DXF SOLID stores corners in 1-2-4-3 bowtie order; export
                    // in natural polygon order (3 corners for triangles).
                    let is_tri = solid_is_triangle(s);
                    let pts_str = if is_tri {
                        fmt_points(
                            [s.first_corner, s.second_corner, s.third_corner]
                                .into_iter()
                                .map(|p| [p.x, p.y]),
                        )
                    } else {
                        fmt_points(
                            [
                                s.first_corner,
                                s.second_corner,
                                s.fourth_corner,
                                s.third_corner,
                            ]
                            .into_iter()
                            .map(|p| [p.x, p.y]),
                        )
                    };
                    (
                        "SOLID",
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        pts_str,
                        "true".to_string(),
                        String::new(),
                        String::new(),
                        "solid_fill",
                    )
                }
                EntityType::Hatch(h) => {
                    let pattern = if h.is_solid {
                        "SOLID".to_string()
                    } else {
                        compose_hangul_nfc(&h.pattern.name)
                    };
                    let (pts_str, closed_str, note) = hatch_export_boundary(h);
                    (
                        "HATCH",
                        pattern,
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        pts_str,
                        closed_str,
                        String::new(),
                        String::new(),
                        note,
                    )
                }
                EntityType::MText(m) => {
                    let val = compose_hangul_nfc(&m.value);
                    let note = if val.chars().any(is_hangul) {
                        "hangul_text"
                    } else {
                        ""
                    };
                    (
                        "MTEXT",
                        val,
                        fmt_num(m.insertion_point.x),
                        fmt_num(m.insertion_point.y),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        fmt_num(m.rotation.to_degrees()),
                        fmt_num(m.height),
                        note,
                    )
                }
                EntityType::Text(t) => {
                    let val = compose_hangul_nfc(&t.value);
                    let note = if val.chars().any(is_hangul) {
                        "hangul_text"
                    } else {
                        ""
                    };
                    (
                        "MTEXT",
                        val,
                        fmt_num(t.insertion_point.x),
                        fmt_num(t.insertion_point.y),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        fmt_num(t.rotation.to_degrees()),
                        fmt_num(t.height),
                        note,
                    )
                }
                _ => return,
            };

        let note = if custom_note.is_empty() {
            auto_note.to_string()
        } else {
            custom_note
        };
        let row = [
            h_str,
            "KEEP".to_string(),
            kind.to_string(),
            guard(&layer),
            color,
            lw,
            guard(&text),
            x1,
            y1,
            x2,
            y2,
            cx,
            cy,
            r,
            sa,
            ea,
            pts,
            closed,
            rot,
            ht,
            note,
        ];
        out.push_str(
            &row.iter()
                .map(|s| csv_escape(s))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');
        count += 1;
    };

    if handles.is_empty() {
        for e in doc.model_space_entities() {
            write_entity(&mut out, e);
        }
    } else {
        for h in handles {
            if let Some(e) = doc.get_entity(*h) {
                write_entity(&mut out, e);
            }
        }
    }

    (out, count)
}

/// RFC 4180 parser returning `(1-based start line, fields)` for each non-empty record.
fn split_csv_records(raw: &str) -> Result<Vec<(usize, Vec<String>)>, CsvError> {
    let text = raw.strip_prefix('\u{FEFF}').unwrap_or(raw);
    let mut records = Vec::new();
    let mut chars = text.chars().peekable();
    let mut line_no = 1usize;

    loop {
        if chars.peek().is_none() {
            break;
        }
        let rec_line = line_no;
        let mut fields = Vec::new();
        loop {
            let mut field = String::new();
            if chars.peek() == Some(&'"') {
                chars.next();
                let mut closed = false;
                while let Some(ch) = chars.next() {
                    if ch == '"' {
                        if chars.peek() == Some(&'"') {
                            chars.next();
                            field.push('"');
                        } else {
                            closed = true;
                            break;
                        }
                    } else {
                        if ch == '\n' {
                            line_no += 1;
                        }
                        field.push(ch);
                    }
                }
                if !closed {
                    return Err(CsvError {
                        line_no: rec_line,
                        message: "unterminated quoted field".to_string(),
                    });
                }
                // Consume delimiter or line end after closing quote.
                match chars.peek().copied() {
                    Some(',') => {
                        chars.next();
                        fields.push(field);
                    }
                    Some('\r') => {
                        chars.next();
                        if chars.peek() == Some(&'\n') {
                            chars.next();
                        }
                        line_no += 1;
                        fields.push(field);
                        break;
                    }
                    Some('\n') => {
                        chars.next();
                        line_no += 1;
                        fields.push(field);
                        break;
                    }
                    None => {
                        fields.push(field);
                        break;
                    }
                    Some(other) => {
                        return Err(CsvError {
                            line_no: rec_line,
                            message: format!("unexpected character '{other}' after closing quote"),
                        });
                    }
                }
            } else {
                let mut ended_record = false;
                while let Some(ch) = chars.next() {
                    match ch {
                        ',' => break,
                        '\r' => {
                            if chars.peek() == Some(&'\n') {
                                chars.next();
                            }
                            line_no += 1;
                            ended_record = true;
                            break;
                        }
                        '\n' => {
                            line_no += 1;
                            ended_record = true;
                            break;
                        }
                        _ => field.push(ch),
                    }
                }
                fields.push(field);
                if ended_record || chars.peek().is_none() {
                    break;
                }
            }
        }

        if fields.iter().any(|f| !f.trim().is_empty()) {
            records.push((rec_line, fields));
        }
    }

    Ok(records)
}

fn parse_handle(raw: &str) -> Result<Option<u64>, String> {
    let s = raw.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("NEW") {
        return Ok(None);
    }
    let hex = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);
    u64::from_str_radix(hex, 16).map(Some).map_err(|_| {
        format!("invalid hex handle '{s}' (export the table again if a spreadsheet changed it)")
    })
}

pub(super) fn parse_color_rgb(raw: &str) -> Result<Option<[u8; 3]>, String> {
    let s = raw.trim();
    if s.is_empty() {
        return Ok(None);
    }
    let parts: Vec<&str> = s.split([',', ';', ' ']).filter(|p| !p.is_empty()).collect();
    if parts.len() != 3 {
        return Err(format!("color_rgb must be 'r,g,b', got '{s}'"));
    }
    let r = parts[0].parse::<u8>().map_err(|_| format!("invalid red in '{s}'"))?;
    let g = parts[1].parse::<u8>().map_err(|_| format!("invalid green in '{s}'"))?;
    let b = parts[2].parse::<u8>().map_err(|_| format!("invalid blue in '{s}'"))?;
    Ok(Some([r, g, b]))
}

fn parse_points(raw: &str) -> Result<Vec<[f64; 3]>, String> {
    let s = raw.trim();
    if s.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for pair in s.split(';').filter(|p| !p.trim().is_empty()) {
        let mut it = pair.split(':');
        let (Some(xs), Some(ys), bs, None) = (it.next(), it.next(), it.next(), it.next()) else {
            return Err(format!("point must be 'x:y' or 'x:y:bulge', got '{pair}'"));
        };
        let x = xs
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or_else(|| format!("invalid x in point '{pair}'"))?;
        let y = ys
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or_else(|| format!("invalid y in point '{pair}'"))?;
        let bulge = match bs {
            Some(b_str) if !b_str.trim().is_empty() => b_str
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| format!("invalid bulge in point '{pair}'"))?,
            _ => 0.0,
        };
        out.push([x, y, bulge]);
    }
    Ok(out)
}

fn parse_opt_f64(raw: &str, col: &str) -> Result<Option<f64>, String> {
    let s = raw.trim();
    if s.is_empty() {
        return Ok(None);
    }
    s.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .map(Some)
        .ok_or_else(|| format!("invalid number for {col}: '{s}'"))
}

/// Parse and validate CSV rows. Supports UTF-8 with or without BOM and
/// arbitrary column ordering based on header names.
pub fn parse_csv_rows(raw: &str) -> Result<Vec<CsvRow>, Vec<CsvError>> {
    let records = match split_csv_records(raw) {
        Ok(r) => r,
        Err(e) => return Err(vec![e]),
    };
    let Some((_, header)) = records.first() else {
        return Ok(Vec::new());
    };
    let col_idx: HashMap<String, usize> = header
        .iter()
        .enumerate()
        .map(|(i, h)| (h.trim().to_ascii_lowercase(), i))
        .collect();
    if !col_idx.contains_key("action") || !col_idx.contains_key("entity_type") {
        return Err(vec![CsvError {
            line_no: 1,
            message: "CSV header must include 'action' and 'entity_type' columns".to_string(),
        }]);
    }

    let get = |fields: &[String], name: &str| -> String {
        col_idx
            .get(name)
            .and_then(|&i| fields.get(i))
            .cloned()
            .unwrap_or_default()
    };

    let mut rows = Vec::new();
    let mut errors = Vec::new();
    for (line_no, fields) in records.iter().skip(1) {
        let err = |msg: String| CsvError {
            line_no: *line_no,
            message: msg,
        };
        let action_s = get(fields, "action").trim().to_ascii_uppercase();
        let action = match action_s.as_str() {
            "UPDATE" | "EDIT" | "REPLACE" => CsvAction::Update,
            "DELETE" | "REMOVE" => CsvAction::Delete,
            "ADD" | "NEW" => CsvAction::Add,
            // The rest of a row whose points a spreadsheet cut. It stands on a
            // line of its own and begins with points.
            _ if get(fields, "handle").contains(':') => continue,
            "" | "KEEP" => CsvAction::Keep,
            other => {
                errors.push(err(format!("unknown action '{other}' (use KEEP/UPDATE/DELETE/ADD)")));
                continue;
            }
        };
        let handle = match parse_handle(&get(fields, "handle")) {
            Ok(h) => h,
            Err(_) if action == CsvAction::Keep => None,
            Err(m) => {
                errors.push(err(m));
                continue;
            }
        };
        let text = compose_hangul_nfc(unguard(&get(fields, "text")));
        // Nothing of a kept row is used, and only the handle of a deleted one.
        // What a spreadsheet made of their other cells does not matter.
        if action == CsvAction::Keep || (action == CsvAction::Delete && handle.is_some()) {
            rows.push(CsvRow {
                line_no: *line_no,
                handle,
                action,
                text,
                ..CsvRow::default()
            });
            continue;
        }
        if CUT_CELL.contains(&get(fields, "points").len()) {
            errors.push(err(
                "the points were cut, a spreadsheet cell holds 32,767 characters".to_string(),
            ));
            continue;
        }
        let kind_s = get(fields, "entity_type").trim().to_ascii_uppercase();
        let entity_type = match kind_s.as_str() {
            "" => None,
            "LINE" => Some(CsvEntityKind::Line),
            "ARC" => Some(CsvEntityKind::Arc),
            "CIRCLE" => Some(CsvEntityKind::Circle),
            "LWPOLYLINE" | "POLYLINE" => Some(CsvEntityKind::LwPolyline),
            "SPLINE" => Some(CsvEntityKind::Spline),
            "SOLID" => Some(CsvEntityKind::Solid),
            "HATCH" => Some(CsvEntityKind::Hatch),
            "MTEXT" | "TEXT" => Some(CsvEntityKind::MText),
            other => {
                errors.push(err(format!("unsupported entity_type '{other}'")));
                continue;
            }
        };

        let layer = {
            let l = compose_hangul_nfc(unguard(get(fields, "layer").trim()));
            (!l.is_empty()).then_some(l)
        };
        let color_rgb = match parse_color_rgb(&get(fields, "color_rgb")) {
            Ok(c) => c,
            Err(m) => {
                errors.push(err(m));
                continue;
            }
        };
        let lw_s = get(fields, "lineweight").trim().to_string();
        let lineweight = if lw_s.is_empty() {
            None
        } else {
            match lw_s.parse::<i16>() {
                Ok(v) => Some(v),
                Err(_) => {
                    errors.push(err(format!("invalid lineweight '{lw_s}'")));
                    continue;
                }
            }
        };
        let points = match parse_points(&get(fields, "points")) {
            Ok(p) => p,
            Err(m) => {
                errors.push(err(m));
                continue;
            }
        };
        let closed_s = get(fields, "closed").trim().to_ascii_lowercase();
        let closed =
            (!closed_s.is_empty()).then(|| matches!(closed_s.as_str(), "true" | "1" | "yes" | "y"));

        let mut num_err = false;
        let mut pnum = |col: &str| -> Option<f64> {
            match parse_opt_f64(&get(fields, col), col) {
                Ok(v) => v,
                Err(m) => {
                    errors.push(err(m));
                    num_err = true;
                    None
                }
            }
        };
        let x1 = pnum("x1");
        let y1 = pnum("y1");
        let x2 = pnum("x2");
        let y2 = pnum("y2");
        let center_x = pnum("center_x");
        let center_y = pnum("center_y");
        let radius = pnum("radius");
        let start_angle_deg = pnum("start_angle_deg");
        let end_angle_deg = pnum("end_angle_deg");
        let rotation_deg = pnum("rotation_deg");
        let height = pnum("height");
        if num_err {
            continue;
        }

        if matches!(action, CsvAction::Update | CsvAction::Delete) && handle.is_none() {
            errors.push(err(format!("{action_s} requires an existing handle")));
            continue;
        }
        if matches!(action, CsvAction::Update | CsvAction::Add) && entity_type.is_none() {
            errors.push(err(format!("{action_s} requires entity_type")));
            continue;
        }

        rows.push(CsvRow {
            line_no: *line_no,
            handle,
            action,
            entity_type,
            layer,
            color_rgb,
            lineweight,
            text,
            x1,
            y1,
            x2,
            y2,
            center_x,
            center_y,
            radius,
            start_angle_deg,
            end_angle_deg,
            points,
            closed,
            rotation_deg,
            height,
            source_note: compose_hangul_nfc(get(fields, "source_note").trim()),
        });
    }

    if errors.is_empty() {
        Ok(rows)
    } else {
        Err(errors)
    }
}

pub(super) fn build_entity(
    row: &CsvRow,
    default_layer: &str,
) -> Result<(EntityType, bool), CsvError> {
    let err = |msg: &str| CsvError {
        line_no: row.line_no,
        message: msg.to_string(),
    };
    let req = |v: Option<f64>, name: &str| v.ok_or_else(|| err(&format!("missing {name}")));
    let kind = row
        .entity_type
        .ok_or_else(|| err("missing entity_type"))?;
    let mut needs_hangul_style = false;

    let mut entity = match kind {
        CsvEntityKind::Line => {
            let mut l = Line::new();
            l.start = Vector3::new(req(row.x1, "x1")?, req(row.y1, "y1")?, 0.0);
            l.end = Vector3::new(req(row.x2, "x2")?, req(row.y2, "y2")?, 0.0);
            EntityType::Line(l)
        }
        CsvEntityKind::Circle => {
            let mut c = Circle::new();
            c.center = Vector3::new(req(row.center_x, "center_x")?, req(row.center_y, "center_y")?, 0.0);
            let r = req(row.radius, "radius")?;
            if r <= 0.0 {
                return Err(err("radius must be > 0"));
            }
            c.radius = r;
            EntityType::Circle(c)
        }
        CsvEntityKind::Arc => {
            let mut a = Arc::new();
            a.center = Vector3::new(req(row.center_x, "center_x")?, req(row.center_y, "center_y")?, 0.0);
            let r = req(row.radius, "radius")?;
            if r <= 0.0 {
                return Err(err("radius must be > 0"));
            }
            a.radius = r;
            a.start_angle = req(row.start_angle_deg, "start_angle_deg")?
                .to_radians()
                .rem_euclid(TAU);
            a.end_angle = req(row.end_angle_deg, "end_angle_deg")?
                .to_radians()
                .rem_euclid(TAU);
            EntityType::Arc(a)
        }
        CsvEntityKind::LwPolyline => {
            if row.points.len() < 2 {
                return Err(err("LWPOLYLINE requires at least 2 points"));
            }
            let mut pl = LwPolyline::new();
            pl.is_closed = row.closed.unwrap_or(false);
            for &[x, y, bulge] in &row.points {
                let mut v = LwVertex::new(Vector2::new(x, y));
                v.bulge = bulge;
                pl.add_vertex(v);
            }
            EntityType::LwPolyline(pl)
        }
        CsvEntityKind::Spline => {
            if row.points.len() < 2 {
                return Err(err("SPLINE requires at least 2 control points"));
            }
            let mut sp = Spline::new();
            let n = row.points.len();
            let degree = (n - 1).min(3);
            sp.degree = degree as i32;
            sp.control_points = row
                .points
                .iter()
                .map(|&[x, y, _]| Vector3::new(x, y, 0.0))
                .collect();
            // Build a standard clamped uniform knot vector of length n + degree + 1
            // so both the renderer and DXF/DWG writers accept the spline cleanly.
            let internal_spans = n - degree;
            let mut knots = Vec::with_capacity(n + degree + 1);
            for _ in 0..=degree {
                knots.push(0.0);
            }
            for k in 1..internal_spans {
                knots.push(k as f64 / internal_spans as f64);
            }
            for _ in 0..=degree {
                knots.push(1.0);
            }
            sp.knots = knots;
            sp.weights = Vec::new();
            sp.flags.planar = true;
            sp.flags.closed = row.closed.unwrap_or(false);
            EntityType::Spline(sp)
        }
        CsvEntityKind::Solid => match row.points.as_slice() {
            &[[x0, y0, _], [x1, y1, _], [x2, y2, _]] => EntityType::Solid(Solid::triangle(
                Vector3::new(x0, y0, 0.0),
                Vector3::new(x1, y1, 0.0),
                Vector3::new(x2, y2, 0.0),
            )),
            &[[x0, y0, _], [x1, y1, _], [x2, y2, _], [x3, y3, _]] => EntityType::Solid(Solid::new(
                Vector3::new(x0, y0, 0.0),
                Vector3::new(x1, y1, 0.0),
                Vector3::new(x3, y3, 0.0),
                Vector3::new(x2, y2, 0.0),
            )),
            _ => return Err(err("SOLID requires 3 or 4 points")),
        },
        CsvEntityKind::Hatch => {
            if row.points.len() < 3 {
                return Err(err("HATCH requires at least 3 points"));
            }
            let closed = row.closed.unwrap_or(true);
            let mut edge = PolylineEdge::new(Vec::new(), closed);
            for &[x, y, bulge] in &row.points {
                edge.add_vertex(Vector2::new(x, y), bulge);
            }
            let mut boundary = BoundaryPath::external();
            boundary.flags.set_polyline(true);
            boundary.edges.push(BoundaryEdge::Polyline(edge));
            let mut h = Hatch::solid();
            if !row.text.is_empty() && !row.text.eq_ignore_ascii_case("SOLID") {
                h.pattern.name = compose_hangul_nfc(&row.text);
            }
            h.add_path(boundary);
            EntityType::Hatch(Box::new(h))
        }
        CsvEntityKind::MText => {
            let mut m = MText::new();
            m.value = compose_hangul_nfc(&row.text);
            needs_hangul_style = m.value.chars().any(is_hangul);
            m.insertion_point = Vector3::new(req(row.x1, "x1")?, req(row.y1, "y1")?, 0.0);
            if let Some(h) = row.height {
                if h <= 0.0 {
                    return Err(err("height must be > 0"));
                }
                m.height = h;
            } else {
                m.height = 2.5;
            }
            m.rotation = row.rotation_deg.unwrap_or(0.0).to_radians();
            m.attachment_point = AttachmentPoint::MiddleLeft;
            if needs_hangul_style {
                m.style = "PDF Korean".to_string();
            }
            EntityType::MText(Box::new(m))
        }
    };

    let common = entity.common_mut();
    common.layer = row
        .layer
        .clone()
        .unwrap_or_else(|| default_layer.to_string());
    if let Some([r, g, b]) = row.color_rgb {
        common.color = Color::Rgb { r, g, b };
    }
    if let Some(lw) = row.lineweight {
        common.line_weight = LineWeight::Value(lw);
    }

    Ok((entity, needs_hangul_style))
}

/// A validated CSV operation ready to apply against a `Document` or `Scene`.
pub enum PlannedCsvOp {
    Keep,
    Delete(Handle),
    /// `(edited_entity, needs_hangul_style)`, under the handle it has.
    Edit(EntityType, bool),
    /// `(old_handle, replacement_entity, needs_hangul_style)`
    Replace(Handle, EntityType, bool),
    /// `(new_entity, needs_hangul_style)`
    Add(EntityType, bool),
}

/// Validate every CSV row against `doc` without mutating it.
pub fn plan_csv_ops(
    doc: &Document,
    rows: &[CsvRow],
    default_layer: &str,
) -> Result<Vec<PlannedCsvOp>, Vec<CsvError>> {
    let mut ops = Vec::with_capacity(rows.len());
    let mut seen_mutated = HashSet::new();
    let mut errors = Vec::new();
    for row in rows {
        match row.action {
            CsvAction::Keep => ops.push(PlannedCsvOp::Keep),
            CsvAction::Delete => {
                let h = Handle::new(row.handle.unwrap_or(0));
                if !seen_mutated.insert(h) {
                    errors.push(CsvError {
                        line_no: row.line_no,
                        message: format!("duplicate UPDATE/DELETE for handle {:X}", h.value()),
                    });
                } else if doc.get_entity(h).is_none() {
                    errors.push(CsvError {
                        line_no: row.line_no,
                        message: format!("handle {:X} not found in drawing", h.value()),
                    });
                } else {
                    ops.push(PlannedCsvOp::Delete(h));
                }
            }
            CsvAction::Update => {
                let h = Handle::new(row.handle.unwrap_or(0));
                if !seen_mutated.insert(h) {
                    errors.push(CsvError {
                        line_no: row.line_no,
                        message: format!("duplicate UPDATE/DELETE for handle {:X}", h.value()),
                    });
                    continue;
                }
                let Some(old) = doc.get_entity(h) else {
                    errors.push(CsvError {
                        line_no: row.line_no,
                        message: format!("handle {:X} not found in drawing", h.value()),
                    });
                    continue;
                };
                let op = match edit(doc, old, row) {
                    Ok(Some((entity, _))) if entity == *old => Ok(PlannedCsvOp::Keep),
                    Ok(Some((entity, hangul))) => Ok(PlannedCsvOp::Edit(entity, hangul)),
                    Ok(None) => build_entity(row, default_layer)
                        .map(|(entity, hangul)| PlannedCsvOp::Replace(h, entity, hangul)),
                    Err(e) => Err(e),
                };
                match op {
                    Ok(op) => ops.push(op),
                    Err(e) => errors.push(e),
                }
            }
            CsvAction::Add => match build_entity(row, default_layer) {
                Ok((entity, hangul)) => ops.push(PlannedCsvOp::Add(entity, hangul)),
                Err(e) => errors.push(e),
            },
        }
    }
    if errors.is_empty() {
        Ok(ops)
    } else {
        Err(errors)
    }
}

/// Adds the text style of Hangul text whose own font cannot show it.
pub fn ensure_korean_style(doc: &mut Document) {
    if !doc.text_styles.contains("PDF Korean") {
        let mut style = document::tables::TextStyle::new("PDF Korean");
        style.handle = doc.allocate_handle();
        style.font_file = crate::modules::insert::pdf_import::font_file_for_hangul();
        let _ = doc.text_styles.add(style);
    }
}

/// Atomically validate and apply parsed CSV override rows to `doc`.
/// On any validation error, `doc` is left completely untouched.
pub fn apply_csv_rows(
    doc: &mut Document,
    rows: &[CsvRow],
    default_layer: &str,
) -> Result<CsvApplyReport, Vec<CsvError>> {
    let ops = plan_csv_ops(doc, rows, default_layer)?;

    let ensure_layer = |doc: &mut Document, name: &str| {
        if !doc.layers.contains(name) {
            let mut layer = document::tables::Layer::new(name);
            layer.handle = doc.allocate_handle();
            layer.color = Color::Index(7);
            let _ = doc.layers.add(layer);
        }
    };

    let mut report = CsvApplyReport::default();
    for op in ops {
        match op {
            PlannedCsvOp::Keep => report.kept += 1,
            PlannedCsvOp::Delete(h) => {
                doc.remove_entity(h);
                report.deleted += 1;
            }
            PlannedCsvOp::Edit(entity, hangul) => {
                ensure_layer(doc, &entity.common().layer.clone());
                if hangul {
                    ensure_korean_style(doc);
                }
                if let Some(slot) = doc.get_entity_mut(entity.common().handle) {
                    *slot = entity;
                }
                report.updated += 1;
            }
            PlannedCsvOp::Replace(old_h, mut entity, hangul) => {
                ensure_layer(doc, &entity.common().layer.clone());
                if hangul {
                    ensure_korean_style(doc);
                }
                doc.remove_entity(old_h);
                entity.common_mut().handle = doc.allocate_handle();
                let _ = doc.add_entity(entity);
                report.updated += 1;
            }
            PlannedCsvOp::Add(mut entity, hangul) => {
                ensure_layer(doc, &entity.common().layer.clone());
                if hangul {
                    ensure_korean_style(doc);
                }
                entity.common_mut().handle = doc.allocate_handle();
                let _ = doc.add_entity(entity);
                report.added += 1;
            }
        }
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_utf8_bom_csv_and_round_trips_korean_and_geometry() {
        let mut doc = Document::new();
        let mut line = Line::new();
        line.start = Vector3::new(0.0, 0.0, 0.0);
        line.end = Vector3::new(10.0, 0.0, 0.0);
        line.common.handle = doc.allocate_handle();
        line.common.layer = "PDF_평면벽체".to_string();
        let lh = line.common.handle;
        let _ = doc.add_entity(EntityType::Line(line));

        let mut mt = MText::new();
        mt.common.handle = doc.allocate_handle();
        mt.common.layer = "PDF_Text".to_string();
        mt.value = "\u{1112}\u{1161}\u{11AB}\u{1100}\u{1173}\u{11AF}\n도면 \"A-1\"".to_string();
        mt.insertion_point = Vector3::new(2.0, 3.0, 0.0);
        mt.height = 3.5;
        let _ = doc.add_entity(EntityType::MText(Box::new(mt)));

        let csv = export_entities_csv(&doc, &[], &HashMap::new());
        assert!(csv.starts_with('\u{FEFF}'), "must emit UTF-8 BOM for Excel");
        assert!(csv.contains("한글\n도면 \"\"A-1\"\""));
        assert!(csv.contains("PDF_평면벽체"));

        let parsed = parse_csv_rows(&csv).expect("exported CSV parses cleanly");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].handle, Some(lh.value()));
        assert_eq!(parsed[1].text, "한글\n도면 \"A-1\"");
    }

    #[test]
    fn applies_update_delete_and_add_atomically() {
        let mut doc = Document::new();
        let mut pl = LwPolyline::new();
        pl.common.handle = doc.allocate_handle();
        pl.add_vertex(LwVertex::new(Vector2::new(0.0, 0.0)));
        pl.add_vertex(LwVertex::new(Vector2::new(5.0, 0.0)));
        let h_update = pl.common.handle;
        let _ = doc.add_entity(EntityType::LwPolyline(pl));

        let mut noise = Line::new();
        noise.start = Vector3::new(9.0, 9.0, 0.0);
        noise.end = Vector3::new(9.1, 9.0, 0.0);
        noise.common.handle = doc.allocate_handle();
        let h_del = noise.common.handle;
        let _ = doc.add_entity(EntityType::Line(noise));

        let csv = format!(
            "\u{FEFF}handle,action,entity_type,layer,color_rgb,lineweight,text,x1,y1,x2,y2,center_x,center_y,radius,start_angle_deg,end_angle_deg,points,closed,rotation_deg,height,source_note\n\
             {:X},UPDATE,CIRCLE,PDF_기둥,\"255,0,0\",35,,,,,,10,20,5,,,,,,,manual_fix\n\
             {:X},DELETE,LINE,,,,,,,,,,,,,,,,,,\n\
             NEW,ADD,MTEXT,PDF_Text,,,\"1\u{110E}\u{1173}\u{11BC} 평면도\",15,25,,,,,,,,,,,4.0,missing_glyph_restored\n",
            h_update.value(),
            h_del.value()
        );
        let rows = parse_csv_rows(&csv).expect("valid CSV");
        let report = apply_csv_rows(&mut doc, &rows, "0").expect("apply succeeds");
        assert_eq!(report, CsvApplyReport { kept: 0, updated: 1, deleted: 1, added: 1 });
        assert!(doc.get_entity(h_update).is_none());
        assert!(doc.get_entity(h_del).is_none());
        assert!(doc.layers.contains("PDF_기둥"));
        assert!(doc.text_styles.contains("PDF Korean"));
        let has_circle = doc.entities().any(|e| matches!(e, EntityType::Circle(c) if (c.radius - 5.0).abs() < 1e-6));
        let has_mtext = doc.entities().any(|e| matches!(e, EntityType::MText(m) if m.value == "1층 평면도"));
        assert!(has_circle);
        assert!(has_mtext);
    }

    #[test]
    fn invalid_row_reports_line_and_leaves_document_unchanged() {
        let mut doc = Document::new();
        let mut line = Line::new();
        line.start = Vector3::new(0.0, 0.0, 0.0);
        line.end = Vector3::new(1.0, 0.0, 0.0);
        line.common.handle = doc.allocate_handle();
        let lh = line.common.handle;
        let _ = doc.add_entity(EntityType::Line(line));

        let csv = format!(
            "handle,action,entity_type,center_x,center_y,radius\n\
             {:X},DELETE,LINE,,,\n\
             NEW,ADD,CIRCLE,0,0,-3\n",
            lh.value()
        );
        let rows = parse_csv_rows(&csv).expect("syntax valid");
        let errs = apply_csv_rows(&mut doc, &rows, "0").expect_err("negative radius fails");
        assert_eq!(errs[0].line_no, 3);
        assert!(doc.get_entity(lh).is_some(), "document must stay untouched on error");
    }

    #[test]
    fn lwpolyline_bulge_and_spline_knots_round_trip_cleanly() {
        let mut doc = Document::new();
        let mut pl = LwPolyline::new();
        pl.common.handle = doc.allocate_handle();
        let mut v0 = LwVertex::new(Vector2::new(0.0, 0.0));
        v0.bulge = 0.5;
        pl.add_vertex(v0);
        pl.add_vertex(LwVertex::new(Vector2::new(10.0, 0.0)));
        let _ = doc.add_entity(EntityType::LwPolyline(pl));

        let csv = export_entities_csv(&doc, &[], &HashMap::new());
        assert!(csv.contains("0:0:0.5;10:0"), "bulge must be exported: {csv}");

        let extra = format!(
            "{csv}NEW,ADD,LWPOLYLINE,0,,,,,,,,,,,,,0:0:1;10:0,false,,,arc_poly\n\
             NEW,ADD,SPLINE,0,,,,,,,,,,,,,0:0;3:6;7:6;10:0,false,,,smooth_curve\n"
        );
        let rows = parse_csv_rows(&extra).expect("parses bulge and spline");
        let report = apply_csv_rows(&mut doc, &rows, "0").expect("apply succeeds");
        assert_eq!(report.added, 2);

        let arc_poly = doc.entities().find_map(|e| match e {
            EntityType::LwPolyline(p)
                if p.vertices.len() == 2 && (p.vertices[0].bulge - 1.0).abs() < 1e-6 =>
            {
                Some(p)
            }
            _ => None,
        });
        assert!(arc_poly.is_some(), "added bulge polyline must keep bulge=1.0");

        let spline = doc.entities().find_map(|e| match e {
            EntityType::Spline(s) => Some(s),
            _ => None,
        });
        let sp = spline.expect("spline created");
        assert_eq!(sp.degree, 3);
        assert_eq!(sp.control_points.len(), 4);
        assert_eq!(sp.knots, vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
        assert!(sp.flags.planar);
    }

    #[test]
    fn duplicate_handle_and_multiline_export_count_are_validated() {
        let mut doc = Document::new();
        let mut mt = MText::new();
        mt.common.handle = doc.allocate_handle();
        mt.value = "첫째줄\n둘째줄\n셋째줄".to_string();
        mt.insertion_point = Vector3::new(0.0, 0.0, 0.0);
        mt.height = 2.5;
        let mh = mt.common.handle;
        let _ = doc.add_entity(EntityType::MText(Box::new(mt)));

        let (csv, count) = export_entities_csv_with_count(&doc, &[], &HashMap::new());
        assert_eq!(count, 1, "multiline MTEXT must count as 1 exported row");
        assert!(csv.lines().count() > 2);

        let dup_csv = format!(
            "handle,action,entity_type,x1,y1,x2,y2\n\
             {:X},UPDATE,LINE,0,0,5,5\n\
             {:X},DELETE,LINE,,,,\n",
            mh.value(),
            mh.value()
        );
        let rows = parse_csv_rows(&dup_csv).expect("parses syntactically");
        let errs = apply_csv_rows(&mut doc, &rows, "0").expect_err("duplicate handle must fail");
        assert_eq!(errs[0].line_no, 3);
        assert!(errs[0].message.contains("duplicate"));
        assert!(doc.get_entity(mh).is_some(), "doc must stay untouched");

        let arc_csv =
            "handle,action,entity_type,center_x,center_y,radius,start_angle_deg,end_angle_deg\n\
             NEW,ADD,ARC,0,0,10,-90,90\n";
        let arc_rows = parse_csv_rows(arc_csv).expect("arc parses");
        let report = apply_csv_rows(&mut doc, &arc_rows, "0").expect("arc applies");
        assert_eq!(report.added, 1);
        let arc = doc.entities().find_map(|e| match e {
            EntityType::Arc(a) => Some(a),
            _ => None,
        });
        let arc = arc.expect("arc created");
        assert!((arc.start_angle - 1.5 * std::f64::consts::PI).abs() < 1e-6);
        assert!((arc.end_angle - 0.5 * std::f64::consts::PI).abs() < 1e-6);
    }

    /// A drawing with a text of handle 1E5 on layer 01.
    fn doc_with_text(value: &str) -> Document {
        let mut doc = Document::new();
        let mut mt = MText::new();
        mt.common.handle = Handle::new(0x1E5);
        mt.common.layer = "01".to_string();
        mt.value = value.to_string();
        mt.height = 2.5;
        let _ = doc.add_entity(EntityType::MText(Box::new(mt)));
        doc
    }

    #[test]
    fn a_spreadsheet_has_nothing_to_rewrite_in_the_table() {
        let mut doc = doc_with_text("3-1");
        let csv = export_entities_csv(&doc, &[], &HashMap::new());
        // Excel makes 1.00E+05 of 1E5, 1 of 01 and a date of 3-1.
        assert!(csv.contains("\n0x1E5,KEEP,MTEXT,'01,,,'3-1,"), "{csv}");

        let rows = parse_csv_rows(&csv.replace(",KEEP,", ",UPDATE,")).expect("parses");
        apply_csv_rows(&mut doc, &rows, "0").expect("applies");
        let mut texts = doc.entities().filter_map(|e| match e {
            EntityType::MText(m) => Some((m.value.as_str(), m.common.layer.as_str())),
            _ => None,
        });
        assert_eq!(texts.next(), Some(("3-1", "01")));
        assert_eq!(texts.next(), None);
    }

    #[test]
    fn what_a_spreadsheet_rewrote_in_a_row_that_is_not_used_does_not_matter() {
        // An older table that Excel saved: the handle 1E0 became a number.
        let mut doc = doc_with_text("21");
        let table = |first: &str| {
            format!(
                "handle,action,entity_type,text,x1,y1,height\n\
                 1.00E+00,{first},LINE,,#NAME?,0,\n\
                 1E5,UPDATE,MTEXT,22,1,2,2.5\n"
            )
        };
        let rows = parse_csv_rows(&table("KEEP")).expect("a kept row is not checked");
        let report = apply_csv_rows(&mut doc, &rows, "0").expect("applies");
        assert_eq!(
            report,
            CsvApplyReport {
                kept: 1,
                updated: 1,
                deleted: 0,
                added: 0
            }
        );

        let errs = parse_csv_rows(&table("DELETE")).expect_err("a deleted row needs its handle");
        assert_eq!((errs.len(), errs[0].line_no), (1, 2));
        assert!(errs[0].message.contains("1.00E+00"), "{}", errs[0].message);

        // Only the handle of a deleted row counts.
        let rows = parse_csv_rows(
            "handle,action,entity_type,x1,points\n1E5,DELETE,LWPOLYLINE,#NAME?,1:2;3\n",
        )
        .expect("a deleted row is not checked");
        assert_eq!(
            (rows[0].action, rows[0].handle),
            (CsvAction::Delete, Some(0x1E5))
        );
    }

    #[test]
    fn points_that_a_spreadsheet_cut_are_not_taken_for_the_whole() {
        // Excel cuts a cell of a CSV file at 32,759 characters and puts the
        // rest of the row on the next line.
        let points = vec!["10:20.5"; 5000].join(";");
        let (cut, rest) = points.split_at(32_759);
        let table = |rows: &[&str]| {
            format!(
                "handle,action,entity_type,layer,points,closed,source_note\n{}\n",
                rows.join("\n")
            )
        };
        let row = |action: &str| format!("0x1E5,{action},LWPOLYLINE,0,{cut},,");
        let rest = format!("{rest},TRUE,dense_polyline,,,,");
        let other = "0x1E6,KEEP,LINE,0,,,";

        for action in ["KEEP", "DELETE"] {
            let rows = parse_csv_rows(&table(&[&row(action), &rest, other]))
                .expect("the points are not used");
            assert_eq!(rows.len(), 2, "the rest of the cut row is no row");
        }
        // The table may have been sorted, or the odd line deleted.
        let update = row("UPDATE");
        for rows in [
            vec![update.as_str(), &rest, other],
            vec![&update, other, &rest],
            vec![&update, other],
        ] {
            let errs = parse_csv_rows(&table(&rows)).expect_err("half a polyline is refused");
            assert_eq!((errs.len(), errs[0].line_no), (1, 2));
            assert!(errs[0].message.contains("32,767"), "{}", errs[0].message);
        }
        // Points that were not cut may be as long as they like.
        let whole = format!("0x1E5,UPDATE,LWPOLYLINE,0,{points},true,");
        let rows = parse_csv_rows(&table(&[&whole])).expect("whole points");
        assert_eq!(rows[0].points.len(), 5000);
        // A handle that is no handle is not mistaken for such a rest.
        assert!(parse_csv_rows(&table(&["0x1E5:,UPDATE,LINE,0,,,"])).is_err());
    }

    #[test]
    fn solid_and_hatch_round_trip_and_update_in_place() {
        let mut doc = Document::new();
        // Quad SOLID stored in DXF bowtie order (1-2-4-3).
        let mut quad = Solid::new(
            Vector3::new(0.0, 0.0, 2.0),
            Vector3::new(10.0, 0.0, 2.0),
            Vector3::new(0.0, 5.0, 2.0),
            Vector3::new(10.0, 5.0, 2.0),
        );
        quad.common.handle = doc.allocate_handle();
        quad.common.layer = "PDF_Solid Fills".to_string();
        let quad_h = quad.common.handle;
        let _ = doc.add_entity(EntityType::Solid(quad));

        let mut tri = Solid::triangle(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(4.0, 0.0, 0.0),
            Vector3::new(2.0, 3.0, 0.0),
        );
        tri.common.handle = doc.allocate_handle();
        let tri_h = tri.common.handle;
        let _ = doc.add_entity(EntityType::Solid(tri));

        let mut outer = PolylineEdge::new(Vec::new(), true);
        outer.add_vertex(Vector2::new(0.0, 0.0), 0.5);
        outer.add_vertex(Vector2::new(10.0, 0.0), 0.0);
        outer.add_vertex(Vector2::new(10.0, 10.0), 0.0);
        outer.add_vertex(Vector2::new(0.0, 10.0), 0.0);
        let mut p0 = BoundaryPath::external();
        p0.flags.set_polyline(true);
        p0.edges.push(BoundaryEdge::Polyline(outer));

        let mut hole = PolylineEdge::new(Vec::new(), true);
        hole.add_vertex(Vector2::new(2.0, 2.0), 0.0);
        hole.add_vertex(Vector2::new(8.0, 2.0), 0.0);
        hole.add_vertex(Vector2::new(8.0, 8.0), 0.0);
        let mut p1 = BoundaryPath::new();
        p1.flags.set_polyline(true);
        p1.edges.push(BoundaryEdge::Polyline(hole));

        let mut hatch = Hatch::solid();
        hatch.common.handle = doc.allocate_handle();
        hatch.common.layer = "PDF_Geometry".to_string();
        hatch.add_path(p0);
        hatch.add_path(p1);
        let hatch_h = hatch.common.handle;
        let _ = doc.add_entity(EntityType::Hatch(Box::new(hatch)));

        let (csv, count) = export_entities_csv_with_count(&doc, &[], &HashMap::new());
        assert_eq!(count, 3);
        // Quad exported in clean polygon order: (0,0) -> (10,0) -> (10,5) -> (0,5).
        assert!(csv.contains("0:0;10:0;10:5;0:5"), "{csv}");
        assert!(csv.contains("0:0;4:0;2:3"), "{csv}");
        assert!(csv.contains("solid_fill"), "{csv}");
        assert!(csv.contains("0:0:0.5;10:0;10:10;0:10"), "{csv}");
        assert!(csv.contains("complex_hatch"), "{csv}");

        // Update quad in place, update hatch outer boundary (hole must stay!), add a new SOLID.
        let edited = format!(
            "handle,action,entity_type,layer,text,points,closed\n\
             0x{:X},UPDATE,SOLID,PDF_Solid Fills,,0:0;12:0;12:6;0:6,true\n\
             0x{:X},UPDATE,HATCH,PDF_Geometry,SOLID,0:0:0.25;20:0;20:20;0:20,true\n\
             NEW,ADD,SOLID,PDF_Solid Fills,,1:1;3:1;2:4,true\n",
            quad_h.value(),
            hatch_h.value()
        );
        let rows = parse_csv_rows(&edited).expect("valid csv");
        let report = apply_csv_rows(&mut doc, &rows, "0").expect("applies");
        assert_eq!(
            report,
            CsvApplyReport {
                kept: 0,
                updated: 2,
                deleted: 0,
                added: 1
            }
        );

        let Some(EntityType::Solid(updated_quad)) = doc.get_entity(quad_h) else {
            panic!("quad missing");
        };
        assert_eq!(updated_quad.second_corner, Vector3::new(12.0, 0.0, 2.0));
        assert_eq!(updated_quad.fourth_corner, Vector3::new(12.0, 6.0, 2.0));
        assert_eq!(updated_quad.third_corner, Vector3::new(0.0, 6.0, 2.0));
        assert!(doc.get_entity(tri_h).is_some());

        let Some(EntityType::Hatch(updated_hatch)) = doc.get_entity(hatch_h) else {
            panic!("hatch missing");
        };
        assert_eq!(updated_hatch.paths.len(), 2, "hole path must be preserved");
        assert!(updated_hatch.is_solid);
        let BoundaryEdge::Polyline(first_edge) = &updated_hatch.paths[0].edges[0] else {
            panic!("expected polyline edge");
        };
        assert_eq!(first_edge.vertices.len(), 4);
        assert!((first_edge.vertices[0].z - 0.25).abs() < 1e-6);

        // Reject invalid vertex counts atomically.
        let bad = "handle,action,entity_type,points\nNEW,ADD,SOLID,0:0;1:1\nNEW,ADD,HATCH,0:0;1:1\n";
        let bad_rows = parse_csv_rows(bad).expect("parses");
        let errs = apply_csv_rows(&mut doc, &bad_rows, "0").expect_err("must reject");
        assert_eq!(errs.len(), 2);
        assert!(errs[0].message.contains("SOLID requires 3 or 4 points"));
        assert!(errs[1].message.contains("HATCH requires at least 3 points"));
    }
}
