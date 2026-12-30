//! Changes an entity as a row of the CSV review table says.
//!
//! The table has columns for a few properties only. Building the entity anew
//! from its row would lose all the others, such as the text style, the
//! justification or the linetype. So the entity stays, and only what the row
//! changed is set in it.

use std::f64::consts::TAU;

use document::entities::{LwVertex, Text};
use document::types::{Color, LineWeight};
use document::{Document, EntityType};

use super::pdf_csv::{
    build_entity, fmt_color, fmt_num, parse_color_rgb, CsvEntityKind, CsvError, CsvRow,
};
use super::pdf_import::font_shows_hangul;
use crate::entities::dispatch::{apply_color, apply_line_weight};
use crate::modules::annotate::txt2mtxt::{self, Txt2MtxtSettings};
use crate::scene::model::pdf_vector::{compose_hangul_nfc, is_hangul};

/// `old` with what `row` changed in it, and whether its text now has the style
/// for Hangul. `None` when the row asks for another kind of entity.
///
/// An empty cell changes nothing.
pub(super) fn edit(
    doc: &Document,
    old: &EntityType,
    row: &CsvRow,
) -> Result<Option<(EntityType, bool)>, CsvError> {
    let mut entity = old.clone();
    let mut korean = false;
    match (&mut entity, row.entity_type) {
        (EntityType::Line(l), Some(CsvEntityKind::Line)) => {
            set(&mut l.start.x, row.x1);
            set(&mut l.start.y, row.y1);
            set(&mut l.end.x, row.x2);
            set(&mut l.end.y, row.y2);
        }
        (EntityType::Circle(c), Some(CsvEntityKind::Circle)) => {
            set(&mut c.center.x, row.center_x);
            set(&mut c.center.y, row.center_y);
            set_size(&mut c.radius, row.radius, "radius", row)?;
        }
        (EntityType::Arc(a), Some(CsvEntityKind::Arc)) => {
            set(&mut a.center.x, row.center_x);
            set(&mut a.center.y, row.center_y);
            set_size(&mut a.radius, row.radius, "radius", row)?;
            set_angle(&mut a.start_angle, row.start_angle_deg);
            set_angle(&mut a.end_angle, row.end_angle_deg);
        }
        (EntityType::LwPolyline(p), Some(CsvEntityKind::LwPolyline)) => {
            if row.points.len() == p.vertices.len() {
                for (v, &[x, y, bulge]) in p.vertices.iter_mut().zip(&row.points) {
                    set(&mut v.location.x, Some(x));
                    set(&mut v.location.y, Some(y));
                    set(&mut v.bulge, Some(bulge));
                }
            } else if !row.points.is_empty() {
                let (EntityType::LwPolyline(new), _) = build_entity(row, "")? else {
                    return Ok(None);
                };
                let before = std::mem::replace(&mut p.vertices, new.vertices);
                // A vertex that is still there keeps its width. A new one goes on
                // with the width of the one before it.
                let mut width = before.first().map(|b| (b.start_width, b.end_width));
                for v in &mut p.vertices {
                    let same = before.iter().find(|b| {
                        changed(Some(v.location.x), b.location.x).is_none()
                            && changed(Some(v.location.y), b.location.y).is_none()
                    });
                    if let Some(b) = same {
                        *v = LwVertex {
                            bulge: v.bulge,
                            ..b.clone()
                        };
                        width = Some((b.start_width, b.end_width));
                    } else if let Some((start, end)) = width {
                        (v.start_width, v.end_width) = (start, end);
                    }
                }
            }
            p.is_closed = row.closed.unwrap_or(p.is_closed);
        }
        (EntityType::Spline(s), Some(CsvEntityKind::Spline)) => {
            let closed = row.closed.unwrap_or(s.flags.closed);
            let before = s.control_points.clone();
            let same_count = row.points.len() == before.len();
            if same_count {
                for (p, &[x, y, _]) in s.control_points.iter_mut().zip(&row.points) {
                    set(&mut p.x, Some(x));
                    set(&mut p.y, Some(y));
                }
            }
            // Fit points describe the curve as it was.
            let misfit = s.control_points != before && !s.fit_points.is_empty();
            if misfit || !same_count && !row.points.is_empty() {
                let (EntityType::Spline(mut new), _) = build_entity(row, "")? else {
                    return Ok(None);
                };
                new.common = s.common.clone();
                *s = new;
            }
            s.flags.closed = closed;
        }
        (EntityType::Solid(s), Some(CsvEntityKind::Solid)) => {
            if !row.points.is_empty() {
                match row.points.as_slice() {
                    &[[x0, y0, _], [x1, y1, _], [x2, y2, _]] => {
                        let z3 = s.third_corner.z;
                        set(&mut s.first_corner.x, Some(x0));
                        set(&mut s.first_corner.y, Some(y0));
                        set(&mut s.second_corner.x, Some(x1));
                        set(&mut s.second_corner.y, Some(y1));
                        set(&mut s.third_corner.x, Some(x2));
                        set(&mut s.third_corner.y, Some(y2));
                        s.fourth_corner.x = s.third_corner.x;
                        s.fourth_corner.y = s.third_corner.y;
                        s.fourth_corner.z = z3;
                    }
                    &[[x0, y0, _], [x1, y1, _], [x2, y2, _], [x3, y3, _]] => {
                        // CSV stores natural polygon order (p0-p1-p2-p3); DXF
                        // SOLID stores bowtie order (p0-p1-p3-p2).
                        set(&mut s.first_corner.x, Some(x0));
                        set(&mut s.first_corner.y, Some(y0));
                        set(&mut s.second_corner.x, Some(x1));
                        set(&mut s.second_corner.y, Some(y1));
                        set(&mut s.third_corner.x, Some(x3));
                        set(&mut s.third_corner.y, Some(y3));
                        set(&mut s.fourth_corner.x, Some(x2));
                        set(&mut s.fourth_corner.y, Some(y2));
                    }
                    _ => {
                        return Err(CsvError {
                            line_no: row.line_no,
                            message: "SOLID requires 3 or 4 points".to_string(),
                        });
                    }
                }
            }
        }
        (EntityType::Hatch(h), Some(CsvEntityKind::Hatch)) => {
            if !row.text.is_empty() {
                if row.text.eq_ignore_ascii_case("SOLID") {
                    if !h.is_solid {
                        h.is_solid = true;
                        h.pattern.name = "SOLID".to_string();
                    }
                } else if row.text != compose_hangul_nfc(&h.pattern.name) {
                    h.pattern.name = row.text.clone();
                }
            }
            if !row.points.is_empty() {
                let (exported_pts, _, _) = super::pdf_csv::hatch_export_boundary(h);
                let unchanged = row.points.len()
                    == exported_pts
                        .split(';')
                        .filter(|p| !p.is_empty())
                        .count()
                    && match h.paths.first().map(|p| p.edges.as_slice()) {
                        Some([document::entities::BoundaryEdge::Polyline(poly)]) => poly
                            .vertices
                            .iter()
                            .zip(&row.points)
                            .all(|(v, &[x, y, b])| {
                                changed(Some(x), v.x).is_none()
                                    && changed(Some(y), v.y).is_none()
                                    && changed(Some(b), v.z).is_none()
                            }),
                        _ => false,
                    };
                if !unchanged {
                    if row.points.len() < 3 {
                        return Err(CsvError {
                            line_no: row.line_no,
                            message: "HATCH requires at least 3 points".to_string(),
                        });
                    }
                    let closed = row.closed.unwrap_or(true);
                    let mut updated_first = false;
                    if let Some(first_path) = h.paths.first_mut() {
                        if let [document::entities::BoundaryEdge::Polyline(poly)] =
                            first_path.edges.as_mut_slice()
                        {
                            let mut next = document::entities::PolylineEdge::new(Vec::new(), closed);
                            for &[x, y, bulge] in &row.points {
                                next.add_vertex(document::types::Vector2::new(x, y), bulge);
                            }
                            *poly = next;
                            updated_first = true;
                        }
                    }
                    if !updated_first {
                        return Err(CsvError {
                            line_no: row.line_no,
                            message: "cannot update non-polyline HATCH boundary from CSV"
                                .to_string(),
                        });
                    }
                }
            }
        }
        (EntityType::MText(m), Some(CsvEntityKind::MText)) => {
            korean = set_text(doc, &mut m.value, &mut m.style, &row.text);
            set(&mut m.insertion_point.x, row.x1);
            set(&mut m.insertion_point.y, row.y1);
            set_size(&mut m.height, row.height, "height", row)?;
            let before = m.rotation;
            set_angle(&mut m.rotation, row.rotation_deg);
            if m.rotation != before {
                // It is the same angle once more, and wins in a DXF file.
                m.dwg_x_direction = None;
            }
        }
        // The table shows a single-line text as MTEXT too.
        (EntityType::Text(t), Some(CsvEntityKind::MText)) => {
            korean = set_text(doc, &mut t.value, &mut t.style, &row.text);
            let was = t.insertion_point;
            set(&mut t.insertion_point.x, row.x1);
            set(&mut t.insertion_point.y, row.y1);
            if let Some(p) = &mut t.alignment_point {
                p.x += t.insertion_point.x - was.x;
                p.y += t.insertion_point.y - was.y;
            }
            set_size(&mut t.height, row.height, "height", row)?;
            set_angle(&mut t.rotation, row.rotation_deg);
        }
        _ => return Ok(None),
    }
    if let Some(multiline) = with_line_breaks(doc, old, &entity) {
        entity = multiline;
    }
    set_common(&mut entity, row);
    Ok(Some((entity, korean)))
}

/// A single-line text that got a line break, as a multiline text of the same
/// look. It cannot hold one itself.
fn with_line_breaks(doc: &Document, old: &EntityType, new: &EntityType) -> Option<EntityType> {
    let (EntityType::Text(old), EntityType::Text(text)) = (old, new) else {
        return None;
    };
    if text.value == old.value || !text.value.contains('\n') {
        return None;
    }
    let multiline = |value: &str| {
        let text = EntityType::Text(Text {
            value: value.to_string(),
            ..text.clone()
        });
        let settings = Txt2MtxtSettings {
            combine: false,
            ..Txt2MtxtSettings::default()
        };
        let plan = txt2mtxt::plan(&[(text.common().handle, &text)], doc, settings)?;
        match plan.add.into_iter().next()? {
            EntityType::MText(m) => Some(m),
            _ => None,
        }
    };
    // Its first line stands where the text stood, and is as high.
    let mut m = multiline(&old.value)?;
    let lines = multiline(&text.value)?.value;
    m.value = lines.replace("\r\n", "\n").replace('\n', "\\P");
    // A multiline text takes its width and slant from the style.
    let (width, slant) = doc
        .text_styles
        .get(&text.style)
        .map_or((1.0, 0.0), |s| (s.width_factor, s.oblique_angle));
    if (text.oblique_angle - slant).abs() > 1e-3 {
        let degrees = fmt_num(text.oblique_angle.to_degrees());
        m.value.insert_str(0, &format!("\\Q{degrees};"));
    }
    if (text.width_factor - width).abs() > 1e-2 {
        let width = fmt_num(text.width_factor);
        m.value.insert_str(0, &format!("\\W{width};"));
    }
    m.common = text.common.clone();
    // What it holds belongs to a single-line text.
    m.common.xdictionary_handle = None;
    Some(EntityType::MText(m))
}

/// The number of a cell, when it no longer stands for `value`. The table holds
/// six decimals, and Excel rounds to ten digits.
fn changed(cell: Option<f64>, value: f64) -> Option<f64> {
    cell.filter(|v| (v - value).abs() > 1e-6 + value.abs() * 5e-10)
}

fn set(slot: &mut f64, cell: Option<f64>) {
    if let Some(v) = changed(cell, *slot) {
        *slot = v;
    }
}

/// Sets an angle in radians from a cell in degrees.
fn set_angle(slot: &mut f64, cell: Option<f64>) {
    if let Some(v) = changed(cell, slot.to_degrees()) {
        *slot = v.to_radians().rem_euclid(TAU);
    }
}

fn set_size(slot: &mut f64, cell: Option<f64>, name: &str, row: &CsvRow) -> Result<(), CsvError> {
    match changed(cell, *slot) {
        Some(v) if v <= 0.0 => {
            return Err(CsvError {
                line_no: row.line_no,
                message: format!("{name} must be > 0"),
            })
        }
        Some(v) => *slot = v,
        None => {}
    }
    Ok(())
}

/// Sets the text. Returns whether `style` became the one for Hangul, which
/// happens when the text had no Hangul before and its font has none.
fn set_text(doc: &Document, value: &mut String, style: &mut String, text: &str) -> bool {
    let old = compose_hangul_nfc(value);
    if text.is_empty() || text == old {
        return false;
    }
    *value = text.to_string();
    let has_hangul = |s: &str| s.chars().any(is_hangul);
    let font_has_hangul = doc.text_styles.get(style).is_some_and(|s| {
        // A big font is there for such characters.
        !s.big_font_file.is_empty()
            || font_shows_hangul(&s.font_file)
            || font_shows_hangul(&s.true_type_font)
    });
    let needed = has_hangul(text) && !has_hangul(&old) && !font_has_hangul;
    if needed {
        *style = "PDF Korean".to_string();
    }
    needed
}

fn set_common(entity: &mut EntityType, row: &CsvRow) {
    let common = entity.common_mut();
    if let Some(layer) = &row.layer {
        if *layer != compose_hangul_nfc(common.layer.trim()) {
            common.layer = layer.clone();
            common.layer_handle = None;
        }
    }
    // An index color comes back as the RGB value it was written with.
    let written = parse_color_rgb(&fmt_color(common.color)).ok().flatten();
    if let Some([r, g, b]) = row.color_rgb.filter(|c| Some(*c) != written) {
        apply_color(entity, Color::Rgb { r, g, b });
    }
    if let Some(lw) = row.lineweight {
        apply_line_weight(entity, LineWeight::Value(lw));
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use document::entities::{
        Arc, AttachmentPoint, Circle, Line, LwPolyline, LwVertex, MText, Spline, Text,
        TextHorizontalAlignment,
    };
    use document::tables::TextStyle;
    use document::types::{Color, Handle, LineWeight, Vector2, Vector3};

    use super::super::pdf_csv::{
        apply_csv_rows, export_entities_csv, parse_csv_rows, CsvApplyReport,
    };
    use super::*;

    fn add(doc: &mut Document, mut entity: EntityType) -> Handle {
        let handle = doc.allocate_handle();
        let common = entity.common_mut();
        common.handle = handle;
        common.linetype = "DASHED".to_string();
        common.linetype_scale = 2.5;
        doc.add_entity(entity).expect("added");
        handle
    }

    fn style(doc: &mut Document, name: &str, font: &str) {
        let mut style = TextStyle::new(name);
        style.handle = doc.allocate_handle();
        style.font_file = font.to_string();
        doc.text_styles.add(style).expect("added");
    }

    /// A centered text as a converted PDF has it.
    fn text(value: &str, style: &str) -> Text {
        let mut t = Text::new();
        t.value = value.to_string();
        t.style = style.to_string();
        t.insertion_point = Vector3::new(17.611_328_123_4, 250.401_275_432_1, 0.5);
        t.alignment_point = Some(Vector3::new(20.123_456_789, 250.401_275_432_1, 0.5));
        t.horizontal_alignment = TextHorizontalAlignment::Center;
        t.height = 2.487_349_123_4;
        t.rotation = 0.1;
        t.width_factor = 1.002;
        t.oblique_angle = 0.2;
        t.common.color = Color::Index(7);
        t
    }

    /// One of each, with properties that have no column in the table and
    /// numbers with more digits than a cell.
    fn drawing() -> (Document, Vec<Handle>) {
        let mut doc = Document::new();
        style(&mut doc, "GulimChe", "gulim.ttc");
        let down = Vector3::new(0.0, 0.0, -1.0);
        let mut handles = vec![add(&mut doc, EntityType::Text(text("명 칭", "GulimChe")))];

        let mut m = MText::new();
        m.value = "{\\fGulim|b1;진로}방향".to_string();
        m.insertion_point = Vector3::new(1.0 / 3.0, 2.0 / 3.0, 0.0);
        m.attachment_point = AttachmentPoint::TopCenter;
        m.rectangle_width = 12.5;
        m.height = 3.0;
        m.style = "GulimChe".to_string();
        // As a file gives it, beside the rotation.
        m.dwg_x_direction = Some(Vector3::new(1.0, 0.0, 0.0));
        // This color has no RGB value in the table.
        m.common.color = Color::Index(30);
        handles.push(add(&mut doc, EntityType::MText(Box::new(m))));

        let mut l = Line::new();
        l.start = Vector3::new(200_000.123_456_789, 1.0, 5.0);
        l.end = Vector3::new(0.1 + 0.2, 1e-7, 6.0);
        l.thickness = 0.25;
        l.common.line_weight = LineWeight::Value(35);
        handles.push(add(&mut doc, EntityType::Line(l)));

        let mut a = Arc::new();
        a.center = Vector3::new(1.0, 2.0, 3.0);
        a.radius = 1.0 / 7.0;
        // Seen from behind, and with an angle below zero.
        a.normal = down;
        a.start_angle = -0.5;
        a.end_angle = 1.0 / 9.0;
        handles.push(add(&mut doc, EntityType::Arc(a)));

        let mut c = Circle::new();
        c.radius = 2.0 / 7.0;
        c.normal = down;
        c.common.color = Color::Rgb { r: 1, g: 2, b: 3 };
        handles.push(add(&mut doc, EntityType::Circle(c)));

        let mut p = LwPolyline::new();
        for (x, width) in [(0.0, 0.5), (1.0 / 3.0, 0.75), (2.0 / 3.0, 0.0)] {
            let mut v = LwVertex::new(Vector2::new(x, x * x));
            v.bulge = x / 7.0;
            v.start_width = width;
            p.add_vertex(v);
        }
        p.is_closed = true;
        p.elevation = 4.0;
        handles.push(add(&mut doc, EntityType::LwPolyline(p)));

        let mut s = Spline::new();
        s.degree = 2;
        s.control_points = (0..4)
            .map(|i| Vector3::new(f64::from(i) / 3.0, 1.0, 9.0))
            .collect();
        s.knots = vec![0.0, 0.0, 0.0, 0.3, 1.0, 1.0, 1.0];
        s.weights = vec![1.0, 0.5, 0.5, 1.0];
        handles.push(add(&mut doc, EntityType::Spline(s)));
        (doc, handles)
    }

    fn entity(doc: &Document, handle: Handle) -> EntityType {
        doc.get_entity(handle)
            .expect("the entity keeps its handle")
            .clone()
    }

    fn import(doc: &mut Document, csv: &str) -> CsvApplyReport {
        let rows = parse_csv_rows(csv).expect("parses");
        apply_csv_rows(doc, &rows, "0").expect("applies")
    }

    /// The table of `doc` after a person set the row of `handle` to UPDATE and
    /// put `to` in place of `from` in it.
    fn corrected(doc: &Document, handle: Handle, from: &str, to: &str) -> String {
        let csv = export_entities_csv(doc, &[], &HashMap::new());
        let start = format!("0x{:X},KEEP,", handle.value());
        let row = csv
            .lines()
            .find(|line| line.starts_with(&start))
            .expect("a row");
        assert_eq!(row.matches(from).count(), 1, "{from} in {row}");
        let new = row.replacen("KEEP", "UPDATE", 1).replacen(from, to, 1);
        csv.replacen(row, &new, 1)
    }

    #[test]
    fn a_row_that_changes_nothing_leaves_the_entity_as_it_is() {
        let (mut doc, handles) = drawing();
        let before: Vec<_> = handles.iter().map(|&h| entity(&doc, h)).collect();
        let csv = export_entities_csv(&doc, &[], &HashMap::new()).replace(",KEEP,", ",UPDATE,");
        // Excel rounds a number to ten digits.
        assert_eq!(csv.matches("200000.123457").count(), 1);
        let report = import(&mut doc, &csv.replace("200000.123457", "200000.1235"));
        for (&handle, before) in handles.iter().zip(before) {
            assert_eq!(entity(&doc, handle), before);
        }
        assert_eq!((report.kept, report.updated), (handles.len(), 0));
    }

    #[test]
    fn a_corrected_text_keeps_its_look_and_place() {
        let (mut doc, handles) = drawing();
        let EntityType::Text(mut single) = entity(&doc, handles[0]) else {
            panic!("a text");
        };
        let csv = corrected(&doc, handles[0], "명 칭", "명칭");
        assert_eq!(import(&mut doc, &csv).updated, 1);
        single.value = "명칭".to_string();
        assert_eq!(entity(&doc, handles[0]), EntityType::Text(single));

        let EntityType::MText(mut multi) = entity(&doc, handles[1]) else {
            panic!("a multiline text");
        };
        let csv = corrected(&doc, handles[1], "진로}방향", "진로}구분");
        assert_eq!(import(&mut doc, &csv).updated, 1);
        multi.value = "{\\fGulim|b1;진로}구분".to_string();
        assert_eq!(entity(&doc, handles[1]), EntityType::MText(multi));
    }

    #[test]
    fn a_moved_text_moves_as_a_whole() {
        let (mut doc, handles) = drawing();
        let csv = corrected(&doc, handles[0], ",17.611328,", ",27.611328,");
        import(&mut doc, &csv);
        let EntityType::Text(t) = entity(&doc, handles[0]) else {
            panic!("a text");
        };
        assert_eq!(t.insertion_point.x, 27.611_328);
        // A centered text stands at its second point.
        let center = t.alignment_point.expect("the second point");
        assert!((center.x - 30.123_456_789).abs() < 1e-6, "{center:?}");
        assert_eq!((center.y, center.z), (250.401_275_432_1, 0.5));
        assert_eq!(t.value, "명 칭");
    }

    #[test]
    fn a_turned_multiline_text_points_its_new_way() {
        let (mut doc, handles) = drawing();
        let csv = corrected(&doc, handles[1], ",0,3,", ",90,3,");
        import(&mut doc, &csv);
        let EntityType::MText(m) = entity(&doc, handles[1]) else {
            panic!("a multiline text");
        };
        assert!((m.rotation.to_degrees() - 90.0).abs() < 1e-9);
        // A DXF file is written with this direction rather than the rotation.
        assert_eq!(m.dwg_x_direction, None);
    }

    #[test]
    fn a_point_that_moves_or_comes_leaves_the_others_as_they_are() {
        let (mut doc, handles) = drawing();
        let EntityType::Spline(mut want) = entity(&doc, handles[6]) else {
            panic!("a spline");
        };
        let csv = corrected(&doc, handles[6], "0.666667:1;", "0.7:2;");
        import(&mut doc, &csv);
        (want.control_points[2].x, want.control_points[2].y) = (0.7, 2.0);
        assert_eq!(entity(&doc, handles[6]), EntityType::Spline(want));

        let csv = corrected(&doc, handles[5], ";0.666667:", ";0.5:0.3;0.666667:");
        import(&mut doc, &csv);
        let EntityType::LwPolyline(p) = entity(&doc, handles[5]) else {
            panic!("a polyline");
        };
        let widths: Vec<_> = p.vertices.iter().map(|v| v.start_width).collect();
        assert_eq!(
            widths,
            [0.5, 0.75, 0.75, 0.0],
            "a new one goes on as before"
        );
        assert!(p.is_closed);
    }

    #[test]
    fn only_what_the_row_changed_is_changed() {
        let (mut doc, handles) = drawing();

        // A vertex moves, and keeps its width.
        let csv = corrected(&doc, handles[5], "0.333333:0.111111:", "0.5:0.111111:");
        let EntityType::LwPolyline(mut want) = entity(&doc, handles[5]) else {
            panic!("a polyline");
        };
        import(&mut doc, &csv);
        want.vertices[1].location.x = 0.5;
        assert_eq!(entity(&doc, handles[5]), EntityType::LwPolyline(want));

        // A new layer, color and weight.
        let csv = corrected(&doc, handles[1], ",0,,,", ",벽체,\"255,0,0\",50,");
        import(&mut doc, &csv);
        let common = entity(&doc, handles[1]).common().clone();
        assert_eq!(common.layer, "벽체");
        assert!(doc.layers.contains("벽체"));
        assert_eq!(common.color, Color::Rgb { r: 255, g: 0, b: 0 });
        assert_eq!(common.line_weight, LineWeight::Value(50));
        assert_eq!(common.linetype, "DASHED");

        // A spline through other points is another curve of the same look.
        let csv = corrected(&doc, handles[6], "0.666667:1;1:1", "0.7:2;2:2;3:3");
        import(&mut doc, &csv);
        let EntityType::Spline(s) = entity(&doc, handles[6]) else {
            panic!("a spline");
        };
        assert_eq!(s.control_points.len(), 5);
        assert_eq!(s.knots.len(), 5 + s.degree as usize + 1);
        assert_eq!(s.common.linetype, "DASHED");
    }

    #[test]
    fn an_empty_cell_leaves_the_property_alone() {
        let (mut doc, handles) = drawing();
        let before: Vec<_> = handles.iter().map(|&h| entity(&doc, h)).collect();
        let mut csv = "handle,action,entity_type,text\n".to_string();
        for (h, kind) in handles.iter().zip([
            "MTEXT",
            "MTEXT",
            "LINE",
            "ARC",
            "CIRCLE",
            "LWPOLYLINE",
            "SPLINE",
        ]) {
            csv += &format!("{:X},UPDATE,{kind},\n", h.value());
        }
        import(&mut doc, &csv);
        for (handle, before) in handles.into_iter().zip(before) {
            assert_eq!(entity(&doc, handle), before);
        }
    }

    #[test]
    fn a_text_gets_another_font_only_when_its_own_cannot_show_hangul() {
        let mut doc = Document::new();
        style(&mut doc, "Latin", "arial.ttf");
        style(&mut doc, "GulimChe", "gulim.ttc");
        let mut font_after = |value: &str, style: &str| {
            let h = add(&mut doc, EntityType::Text(text(value, style)));
            let csv = corrected(&doc, h, value, "신호기");
            import(&mut doc, &csv);
            let EntityType::Text(t) = entity(&doc, h) else {
                panic!("a text");
            };
            assert_eq!(t.value, "신호기");
            t.style
        };
        assert_eq!(font_after("A-1x", "Latin"), "PDF Korean");
        // Its font shows Hangul.
        assert_eq!(font_after("B-1x", "GulimChe"), "GulimChe");
        // Hangul was there before, so the drawing has its way to show it.
        assert_eq!(font_after("신오기", "Latin"), "Latin");
        assert!(doc.text_styles.contains("PDF Korean"));
    }

    #[test]
    fn a_line_break_makes_a_multiline_text_of_the_same_look() {
        // A single-line text cannot hold one.
        let (mut doc, handles) = drawing();
        let csv = corrected(&doc, handles[0], "명 칭", "\"명{1}\r\n칭\"");
        assert_eq!(import(&mut doc, &csv).updated, 1);
        let EntityType::MText(m) = entity(&doc, handles[0]) else {
            panic!("a multiline text");
        };
        // Braces mean something else in a multiline text, and a slant of its
        // own needs a code there.
        assert_eq!(m.value, "\\Q11.459156;명\\{1\\}\\P칭");
        assert_eq!(m.style, "GulimChe");
        assert!((m.height - 2.487_349).abs() < 1e-6);
        assert_eq!(m.attachment_point, AttachmentPoint::TopCenter);
        assert_eq!(m.rectangle_width, 0.0, "nothing else breaks its lines");
        assert_eq!(m.common.color, Color::Index(7));
        assert_eq!(m.common.linetype, "DASHED");
    }

    #[test]
    fn a_line_break_does_not_move_or_shrink_the_first_line() {
        // Between two points, a longer text gets smaller to fit.
        let mut t = text("명칭", "Standard");
        t.horizontal_alignment = TextHorizontalAlignment::Aligned;
        t.width_factor = 0.8;
        t.oblique_angle = 0.0;
        let mut doc = Document::new();
        let h = add(&mut doc, EntityType::Text(t));
        let before = entity(&doc, h);
        let alone = Txt2MtxtSettings {
            combine: false,
            ..Txt2MtxtSettings::default()
        };
        let plan = txt2mtxt::plan(&[(h, &before)], &doc, alone).expect("a text");
        let Some(EntityType::MText(want)) = plan.add.first() else {
            panic!("a multiline text");
        };

        let csv = corrected(&doc, h, ",명칭,", ",\"명칭\n추가된 줄\",");
        import(&mut doc, &csv);
        let EntityType::MText(m) = entity(&doc, h) else {
            panic!("a multiline text");
        };
        assert_eq!(m.value, "\\W0.8;명칭\\P추가된 줄");
        assert_eq!(m.height, want.height);
        assert_eq!(m.insertion_point, want.insertion_point);
        assert_eq!(m.attachment_point, want.attachment_point);
    }

    #[test]
    fn a_size_that_cannot_be_is_refused_only_when_it_is_new() {
        let mut doc = Document::new();
        let mut flat = text("A", "Standard");
        flat.height = 0.0;
        let h = add(&mut doc, EntityType::Text(flat));
        // A text without a height is odd but it was there.
        let csv = corrected(&doc, h, ",A,", ",B,");
        assert_eq!(import(&mut doc, &csv).updated, 1);

        let (mut doc, handles) = drawing();
        for (handle, from, to) in [
            (handles[0], ",2.487349,", ",-1,"),
            (handles[4], ",0.285714,", ",0,"),
        ] {
            let rows = parse_csv_rows(&corrected(&doc, handle, from, to)).expect("parses");
            let errs = apply_csv_rows(&mut doc, &rows, "0").expect_err("refused");
            assert_eq!(errs.len(), 1);
            assert!(errs[0].message.contains("must be > 0"), "{}", errs[0]);
        }
    }
}
