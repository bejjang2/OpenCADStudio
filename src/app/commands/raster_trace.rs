//! Standalone `RASTERTRACE` and `RASTERCALIBRATE` (`CALIBRATESCALE`) commands,
//! plus the shared raster-to-CAD tracing helper used by both `PDFIMPORT` and
//! `RASTERTRACE` (including OCR text-region masking and stroke-width layer
//! separation).

use std::collections::HashSet;

use super::*;
use crate::modules::insert::pdf_import::{self, ImageImport};
use crate::modules::insert::raster_ocr::{self, OcrPageResult};

/// Output of tracing a single raster image into CAD entities.
pub(crate) struct RasterTraceOutput {
    pub entities: Vec<document::EntityType>,
    pub layers: Vec<(String, document::types::Color)>,
    pub needs_korean_style: bool,
    pub truncated: bool,
    pub ocr_lines: usize,
    pub warnings: Vec<String>,
}

/// Trace one `ImageImport` into editable CAD geometry, optionally:
/// - masking OCR-detected text boxes before tracing and emitting editable NFC
///   Hangul/English `MTEXT` entities on `<prefix>Text`, and
/// - separating thick structural lines vs. thin dimension/hatch lines into
///   `<base>_Thick` / `<base>_Thin` layers via stroke-width histogram Otsu split.
pub(crate) fn trace_image_import(
    image: &ImageImport,
    mode: ocs_raster_trace::TraceMode,
    apply_lineweights: bool,
    placement_scale: f64,
    split_width_layers: bool,
    ocr: Option<&OcrPageResult>,
) -> Result<RasterTraceOutput, String> {
    use document::entities::{
        Arc, BoundaryEdge, BoundaryPath, Circle, Hatch, Line, LwPolyline, LwVertex, PolylineEdge,
    };
    use document::types::{Color, LineWeight, Vector2, Vector3};
    use ocs_raster_trace::{
        classify_stroke_widths, trace_rgba, StrokeClass, TraceOptions, TracedPrimitive,
    };
    use std::f64::consts::TAU;

    let width = image.width as usize;
    let height = image.height as usize;

    let mask_rects = ocr
        .map(|res| raster_ocr::ocr_mask_rects(&res.lines, width, height, 2))
        .unwrap_or_default();

    let opts = TraceOptions {
        mode,
        mask_rects,
        ..TraceOptions::default()
    };
    let traced = trace_rgba(&image.rgba, width, height, &opts).map_err(|e| e.to_string())?;

    let prefix = image
        .layer
        .strip_suffix("Images")
        .unwrap_or("RASTER_");
    let base_layer = if image.layer.ends_with("Images") {
        format!("{prefix}Geometry")
    } else if image.layer.is_empty() || image.layer == "0" {
        "RASTER_Geometry".to_string()
    } else {
        format!("{}_Traced", image.layer)
    };
    let text_layer = if image.layer.ends_with("Images") {
        format!("{prefix}Text")
    } else {
        "RASTER_Text".to_string()
    };

    let classes = if split_width_layers {
        classify_stroke_widths(&traced.primitives)
    } else {
        vec![StrokeClass::Standard; traced.primitives.len()]
    };

    let to_world =
        |x: f64, y: f64| image.insertion + image.u * x + image.v * (height as f64 - y);
    let px_scale_u = image.u.length();
    let px_scale_v = image.v.length();
    let page_in_per_px = if placement_scale > 1e-9 {
        px_scale_u / placement_scale
    } else {
        px_scale_u
    };
    let rot_u = image.u.y.atan2(image.u.x);
    let ortho_uniform = px_scale_u > 1e-12
        && (px_scale_u - px_scale_v).abs() <= px_scale_u * 1e-3
        && image.u.dot(&image.v).abs() <= px_scale_u * px_scale_v * 1e-3;
    let cross_z = image.u.x * image.v.y - image.u.y * image.v.x;
    let lineweight_for = |width_px: f64| -> LineWeight {
        if !apply_lineweights {
            return LineWeight::ByLayer;
        }
        const STANDARD: [i16; 24] = [
            0, 5, 9, 13, 15, 18, 20, 25, 30, 35, 40, 50, 53, 60, 70, 80, 90, 100, 106, 120, 140,
            158, 200, 211,
        ];
        let hundredths = width_px * page_in_per_px * 25.4 * 100.0;
        let best = STANDARD
            .iter()
            .copied()
            .min_by(|a, b| {
                (*a as f64 - hundredths)
                    .abs()
                    .total_cmp(&(*b as f64 - hundredths).abs())
            })
            .unwrap_or(0);
        LineWeight::Value(best)
    };

    let mut out = Vec::with_capacity(traced.primitives.len());
    let mut layers: Vec<(String, Color)> = Vec::new();
    let mut seen_layers: HashSet<String> = HashSet::new();
    let mut record_layer = |name: &str, color: Color| {
        if seen_layers.insert(name.to_string()) {
            layers.push((name.to_string(), color));
        }
    };

    for (prim, class) in traced.primitives.into_iter().zip(classes.into_iter()) {
        let mut entity = match prim {
            TracedPrimitive::Line { a, b, width_px } => {
                let mut l = Line::new();
                l.start = to_world(a[0], a[1]);
                l.end = to_world(b[0], b[1]);
                l.common.line_weight = lineweight_for(width_px);
                document::EntityType::Line(l)
            }
            TracedPrimitive::Polyline {
                points,
                closed,
                width_px,
            } => {
                let mut pl = LwPolyline::new();
                pl.is_closed = closed;
                pl.elevation = image.insertion.z;
                for p in points {
                    let w = to_world(p[0], p[1]);
                    pl.add_vertex(LwVertex::new(Vector2::new(w.x, w.y)));
                }
                pl.common.line_weight = lineweight_for(width_px);
                document::EntityType::LwPolyline(pl)
            }
            TracedPrimitive::Circle {
                center,
                radius,
                width_px,
            } => {
                if ortho_uniform {
                    let c = to_world(center[0], center[1]);
                    let mut circle = Circle::new();
                    circle.center = Vector3::new(c.x, c.y, c.z);
                    circle.radius = radius * px_scale_u;
                    circle.common.line_weight = lineweight_for(width_px);
                    document::EntityType::Circle(circle)
                } else {
                    let mut pl = LwPolyline::new();
                    pl.is_closed = true;
                    pl.elevation = image.insertion.z;
                    for k in 0..48 {
                        let a = TAU * k as f64 / 48.0;
                        let w = to_world(
                            center[0] + radius * a.cos(),
                            center[1] + radius * a.sin(),
                        );
                        pl.add_vertex(LwVertex::new(Vector2::new(w.x, w.y)));
                    }
                    pl.common.line_weight = lineweight_for(width_px);
                    document::EntityType::LwPolyline(pl)
                }
            }
            TracedPrimitive::Arc {
                center,
                radius,
                start_angle,
                end_angle,
                width_px,
            } => {
                if ortho_uniform && cross_z >= 0.0 {
                    let c = to_world(center[0], center[1]);
                    let mut arc = Arc::new();
                    arc.center = Vector3::new(c.x, c.y, c.z);
                    arc.radius = radius * px_scale_u;
                    // Pixel space sweeps +theta (CW in y-down); mapping to
                    // world y-up reverses direction, so swap & negate to keep
                    // CAD's CCW start_angle -> end_angle convention exact.
                    arc.start_angle = (rot_u - end_angle).rem_euclid(TAU);
                    arc.end_angle = (rot_u - start_angle).rem_euclid(TAU);
                    arc.common.line_weight = lineweight_for(width_px);
                    document::EntityType::Arc(arc)
                } else {
                    let mut pl = LwPolyline::new();
                    pl.elevation = image.insertion.z;
                    let sweep = (end_angle - start_angle).rem_euclid(TAU);
                    let steps = 24;
                    for k in 0..=steps {
                        let a = start_angle + sweep * k as f64 / steps as f64;
                        let w = to_world(
                            center[0] + radius * a.cos(),
                            center[1] + radius * a.sin(),
                        );
                        pl.add_vertex(LwVertex::new(Vector2::new(w.x, w.y)));
                    }
                    pl.common.line_weight = lineweight_for(width_px);
                    document::EntityType::LwPolyline(pl)
                }
            }
            TracedPrimitive::Solid { points } => {
                let mut edge = PolylineEdge::new(Vec::new(), true);
                for p in points {
                    let w = to_world(p[0], p[1]);
                    edge.add_vertex(Vector2::new(w.x, w.y), 0.0);
                }
                let mut boundary = BoundaryPath::external();
                boundary.flags.set_polyline(true);
                boundary.edges.push(BoundaryEdge::Polyline(edge));
                let mut hatch = Hatch::solid();
                hatch.elevation = image.insertion.z;
                hatch.add_path(boundary);
                document::EntityType::Hatch(Box::new(hatch))
            }
        };

        let (layer_name, layer_color) = match class {
            StrokeClass::Thick => (format!("{base_layer}_Thick"), Color::Index(7)),
            StrokeClass::Thin => (format!("{base_layer}_Thin"), Color::Index(8)),
            StrokeClass::Standard => (base_layer.clone(), Color::Index(7)),
        };
        record_layer(&layer_name, layer_color);
        entity.common_mut().layer = layer_name;
        out.push(entity);
    }

    let mut needs_korean_style = false;
    let mut ocr_lines = 0usize;
    let mut warnings = Vec::new();
    if let Some(res) = ocr {
        if let Some(w) = &res.warning {
            warnings.push(w.clone());
        }
        if !res.lines.is_empty() {
            let low_conf = res
                .lines
                .iter()
                .filter(|l| l.confidence < raster_ocr::LOW_CONFIDENCE_THRESHOLD)
                .count();
            if low_conf > 0 && !warnings.iter().any(|w| w.contains("PDFCSVEXPORT")) {
                warnings.push(format!(
                    "OCR ({}) flagged {low_conf} low-confidence text item(s) (< {:.0}%); run PDFCSVEXPORT to review and edit them.",
                    res.engine,
                    raster_ocr::LOW_CONFIDENCE_THRESHOLD
                ));
            }
            let (texts, ko) = raster_ocr::ocr_lines_to_mtext(&res.lines, image, &text_layer);
            if !texts.is_empty() {
                record_layer(&text_layer, Color::Index(7));
                ocr_lines = texts.len();
                needs_korean_style |= ko;
                out.extend(texts);
            }
        }
    }

    Ok(RasterTraceOutput {
        entities: out,
        layers,
        needs_korean_style,
        truncated: traced.truncated,
        ocr_lines,
        warnings,
    })
}

/// Extract an `ImageImport` + placement scale from an attached `RasterImage`
/// or PDF `Underlay` entity already living in the document.
fn image_import_from_entity(
    doc: &document::CadDocument,
    entity: &document::EntityType,
) -> Result<(ImageImport, f64), String> {
    use document::entities::UnderlayType;
    use document::objects::ObjectType;
    use document::types::Vector3;

    match entity {
        document::EntityType::RasterImage(img) => {
            let mut path = img.file_path.clone();
            if path.is_empty() {
                if let Some(def_h) = img.definition_handle {
                    if let Some(ObjectType::ImageDefinition(def)) = doc.objects.get(&def_h) {
                        path = def.file_name.clone();
                    }
                }
            }
            if path.is_empty() {
                return Err("Selected IMAGE entity has no file reference.".to_string());
            }
            let decoded = ocs_model::media::image_source::live_decode(&path)
                .ok_or_else(|| format!("Could not decode image '{path}'."))?;
            if decoded.width == 0 || decoded.height == 0 {
                return Err(format!("Image '{path}' has empty dimensions."));
            }
            // Account for display-cap downsampling so world footprint stays exact.
            let sx = if img.size.x.is_finite() && img.size.x > 0.0 {
                img.size.x / decoded.width as f64
            } else {
                1.0
            };
            let sy = if img.size.y.is_finite() && img.size.y > 0.0 {
                img.size.y / decoded.height as f64
            } else {
                1.0
            };
            let u = Vector3::new(img.u_vector.x * sx, img.u_vector.y * sx, img.u_vector.z * sx);
            let v = Vector3::new(img.v_vector.x * sy, img.v_vector.y * sy, img.v_vector.z * sy);
            Ok((
                ImageImport {
                    rgba: decoded.pixels.as_ref().clone(),
                    width: decoded.width,
                    height: decoded.height,
                    insertion: img.insertion_point,
                    u,
                    v,
                    layer: "RASTER_Images".to_string(),
                },
                1.0,
            ))
        }
        document::EntityType::Underlay(u) if u.underlay_type == UnderlayType::Pdf => {
            let Some(ObjectType::UnderlayDefinition(def)) =
                doc.objects.get(&u.definition_handle)
            else {
                return Err("Selected PDF underlay has no definition.".to_string());
            };
            let page = if def.page_name.is_empty() {
                "1"
            } else {
                def.page_name.as_str()
            };
            let raster = crate::scene::model::pdf_raster::rasterize_page_at_dpi(
                &def.file_path,
                page,
                150.0,
            )
            .ok_or_else(|| format!("Could not rasterize PDF '{}' page {page}.", def.file_path))?;
            let (w_in, h_in) =
                crate::scene::model::pdf_raster::page_size_inches(&def.file_path, page)
                    .unwrap_or((raster.width as f64 / 150.0, raster.height as f64 / 150.0));
            let world_w = w_in * u.x_scale;
            let world_h = h_in * u.y_scale;
            let (sin_r, cos_r) = u.rotation.sin_cos();
            let px_u = world_w / raster.width.max(1) as f64;
            let px_v = world_h / raster.height.max(1) as f64;
            let vec_u = Vector3::new(cos_r * px_u, sin_r * px_u, 0.0);
            let vec_v = Vector3::new(-sin_r * px_v, cos_r * px_v, 0.0);
            Ok((
                ImageImport {
                    rgba: raster.pixels.as_ref().clone(),
                    width: raster.width,
                    height: raster.height,
                    insertion: u.insertion_point,
                    u: vec_u,
                    v: vec_v,
                    layer: "PDF_Images".to_string(),
                },
                u.x_scale.abs().max(1e-9),
            ))
        }
        _ => Err("Entity is not an IMAGE or PDF underlay.".to_string()),
    }
}

impl OpenCADStudio {
    fn run_raster_trace(&mut self, i: usize, args: &str) -> Task<Message> {
        let settings = pdf_import::import_settings();
        let mut mode = match settings.effective_raster_mode() {
            pdf_import::RasterMode::TraceOutline => ocs_raster_trace::TraceMode::Outline,
            _ => ocs_raster_trace::TraceMode::Centerline,
        };
        let mut split_layers = settings.split_width_layers;
        let mut run_ocr = settings.ocr_text;

        for token in args.split_whitespace() {
            match token.to_ascii_uppercase().as_str() {
                "CENTERLINE" | "C" => mode = ocs_raster_trace::TraceMode::Centerline,
                "OUTLINE" | "O" => mode = ocs_raster_trace::TraceMode::Outline,
                "SPLIT" | "LAYERS" => split_layers = true,
                "NOSPLIT" => split_layers = false,
                "OCR" => run_ocr = true,
                "NOOCR" => run_ocr = false,
                other => {
                    self.command_line.push_error(&format!(
                        "RASTERTRACE: unknown option '{other}'. Use [CENTERLINE|OUTLINE] [SPLIT|NOSPLIT] [OCR|NOOCR]."
                    ));
                    return Task::none();
                }
            }
        }

        let is_traceable = |e: &document::EntityType| {
            matches!(
                e,
                document::EntityType::RasterImage(_)
                    | document::EntityType::Underlay(document::entities::Underlay {
                        underlay_type: document::entities::UnderlayType::Pdf,
                        ..
                    })
            )
        };

        let mut targets: Vec<document::Handle> = self.tabs[i]
            .scene
            .selected_handles_in_order()
            .into_iter()
            .filter(|h| {
                self.tabs[i]
                    .scene
                    .session
                    .document
                    .get_entity(*h)
                    .is_some_and(is_traceable)
            })
            .collect();

        // Convenience: if nothing is selected and the drawing has exactly one
        // IMAGE or PDF underlay in model space, trace it directly.
        if targets.is_empty() {
            let candidates: Vec<document::Handle> = self.tabs[i]
                .scene
                .session
                .document
                .model_space_entities()
                .filter(|e| is_traceable(e))
                .map(|e| e.common().handle)
                .collect();
            if candidates.len() == 1 {
                targets = candidates;
            } else {
                self.command_line.push_info(
                    "RASTERTRACE: select one or more IMAGE or PDF underlay objects first (options: CENTERLINE/OUTLINE, SPLIT, OCR).",
                );
                return Task::none();
            }
        }

        let mut outputs = Vec::new();
        for handle in &targets {
            let Some(entity) = self.tabs[i].scene.session.document.get_entity(*handle) else {
                continue;
            };
            let (image, scale) =
                match image_import_from_entity(&self.tabs[i].scene.session.document, entity) {
                    Ok(v) => v,
                    Err(e) => {
                        self.command_line.push_error(&format!("RASTERTRACE: {e}"));
                        continue;
                    }
                };
            let ocr_res = if run_ocr {
                match raster_ocr::run_ocr_rgba(&image.rgba, image.width, image.height, None) {
                    Ok(res) => Some(res),
                    Err(err) => {
                        self.command_line
                            .push_info(&format!("RASTERTRACE OCR skipped: {err}"));
                        None
                    }
                }
            } else {
                None
            };
            match trace_image_import(
                &image,
                mode,
                settings.lineweights,
                scale,
                split_layers,
                ocr_res.as_ref(),
            ) {
                Ok(out) => outputs.push(out),
                Err(e) => self.command_line.push_error(&format!("RASTERTRACE: {e}")),
            }
        }

        let total_entities: usize = outputs.iter().map(|o| o.entities.len()).sum();
        if total_entities == 0 {
            self.command_line
                .push_info("RASTERTRACE: no traceable vector geometry found.");
            return Task::none();
        }

        self.push_undo_snapshot(i, "RASTERTRACE");
        let scene = &mut self.tabs[i].scene;
        let mut total_ocr = 0usize;
        let mut any_truncated = false;
        let mut warnings = Vec::new();

        for out in outputs {
            for (name, color) in out.layers {
                if !scene.session.document.layers.contains(&name) {
                    let mut layer = document::tables::Layer::new(name.as_str());
                    layer.handle = scene.session.document.allocate_handle();
                    layer.color = color;
                    let _ = scene.session.document.layers.add(layer);
                }
            }
            if out.needs_korean_style && !scene.session.document.text_styles.contains("PDF Korean") {
                let mut style = document::tables::TextStyle::new("PDF Korean");
                style.handle = scene.session.document.allocate_handle();
                style.font_file = pdf_import::font_file_for_hangul();
                let _ = scene.session.document.text_styles.add(style);
            }
            total_ocr += out.ocr_lines;
            any_truncated |= out.truncated;
            warnings.extend(out.warnings);
            for entity in out.entities {
                scene.add_entity(entity);
            }
        }

        self.tabs[i].dirty = true;
        self.refresh_properties();

        for w in warnings {
            self.command_line.push_info(&format!("RASTERTRACE: {w}"));
        }
        if any_truncated {
            self.command_line.push_info(
                "RASTERTRACE: primitive count reached safety limit; output was truncated.",
            );
        }
        let mode_label = match mode {
            ocs_raster_trace::TraceMode::Centerline => "Centerline",
            ocs_raster_trace::TraceMode::Outline => "Outline",
        };
        self.command_line.push_output(&format!(
            "RASTERTRACE ({mode_label}): created {total_entities} entit(ies) ({total_ocr} OCR text line(s))."
        ));
        Task::none()
    }
}

fn matches_raster_trace_with_args(cmd: &str) -> bool {
    let trimmed = cmd.trim();
    let Some((verb, rest)) = trimmed.split_once(char::is_whitespace) else {
        return false;
    };
    !rest.trim().is_empty() && verb.eq_ignore_ascii_case("RASTERTRACE")
}

fn start_raster_trace(
    app: &mut OpenCADStudio,
    command_text: &str,
    i: usize,
) -> Option<Task<Message>> {
    let trimmed = command_text.trim();
    let (cmd, rest) = match trimmed.split_once(char::is_whitespace) {
        Some((c, r)) => (c, r.trim()),
        None => (trimmed, ""),
    };
    if !cmd.eq_ignore_ascii_case("RASTERTRACE") {
        return None;
    }
    let task = app.run_raster_trace(i, rest);
    let finish = app.finish_dispatch(command_text);
    Some(Task::batch([task, finish]))
}

fn start_raster_calibrate(
    app: &mut OpenCADStudio,
    command_text: &str,
    i: usize,
) -> Option<Task<Message>> {
    let handles: Vec<_> = app.tabs[i]
        .scene
        .selected_entities()
        .into_iter()
        .map(|(h, _)| h)
        .collect();
    if handles.is_empty() {
        use crate::modules::draw::select::SelectObjectsCommand;
        let cmd = SelectObjectsCommand::new("RASTERCALIBRATE");
        app.command_line.push_info(&cmd.prompt());
        app.tabs[i].active_cmd = Some(Box::new(cmd));
    } else {
        use crate::modules::insert::raster_calibrate::RasterCalibrateCommand;
        let wires = app.tabs[i].scene.wire_models_for(&handles);
        let new_cmd = RasterCalibrateCommand::new(handles, wires);
        app.command_line.push_info(&new_cmd.prompt());
        app.tabs[i].active_cmd = Some(Box::new(new_cmd));
    }
    Some(app.finish_dispatch(command_text))
}

inventory::submit!(crate::app::commands::AppCommandStart::new(
    &["RASTERTRACE"],
    start_raster_trace
));
inventory::submit!(crate::app::commands::AppCommandMatch {
    matches: matches_raster_trace_with_args,
    start: start_raster_trace,
});
inventory::submit!(crate::app::commands::AppCommandStart::new(
    &["RASTERCALIBRATE", "CALIBRATESCALE"],
    start_raster_calibrate
));

#[cfg(test)]
mod tests {
    use super::*;
    use document::types::Vector3;
    use document::EntityType;
    use std::sync::Arc;

    fn encode_png(rgba: &[u8], w: u32, h: u32) -> Vec<u8> {
        let mut cursor = std::io::Cursor::new(Vec::new());
        let img: image::RgbaImage = image::ImageBuffer::from_raw(w, h, rgba.to_vec()).unwrap();
        img.write_to(&mut cursor, image::ImageFormat::Png).unwrap();
        cursor.into_inner()
    }

    #[test]
    fn rastertrace_splits_thick_and_thin_layers_and_undoes_in_one_step() {
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let i = app.active_tab;

        let (w, h) = (180usize, 120usize);
        let mut rgba = vec![255u8; w * h * 4];
        // Thick wall (7 px) at y = 25, x = 20..=160
        for y in 22..=28 {
            for x in 20..=160 {
                let off = (y * w + x) * 4;
                rgba[off..off + 4].copy_from_slice(&[0, 0, 0, 255]);
            }
        }
        // Thin dimension line (2 px) at y = 85, x = 20..=160
        for y in 84..=85 {
            for x in 20..=160 {
                let off = (y * w + x) * 4;
                rgba[off..off + 4].copy_from_slice(&[0, 0, 0, 255]);
            }
        }

        let key = "test_rastertrace_split_layers.png";
        let png = encode_png(&rgba, w as u32, h as u32);
        ocs_model::media::image_source::register_source(key, Arc::new(png));

        let mut img = document::entities::RasterImage::with_size(
            key,
            Vector3::new(0.0, 0.0, 0.0),
            w as f64,
            h as f64,
            w as f64,
            h as f64,
        );
        img.u_vector = Vector3::new(1.0, 0.0, 0.0);
        img.v_vector = Vector3::new(0.0, 1.0, 0.0);
        let img_h = app.tabs[i].scene.add_entity(EntityType::RasterImage(img));

        let _ = app.dispatch_command("RASTERTRACE CENTERLINE SPLIT");

        let doc = &app.tabs[i].scene.session.document;
        assert!(
            doc.layers.contains("RASTER_Geometry_Thick"),
            "expected thick wall layer"
        );
        assert!(
            doc.layers.contains("RASTER_Geometry_Thin"),
            "expected thin dimension layer"
        );
        let has_thick = doc
            .model_space_entities()
            .any(|e| e.common().layer == "RASTER_Geometry_Thick");
        let has_thin = doc
            .model_space_entities()
            .any(|e| e.common().layer == "RASTER_Geometry_Thin");
        assert!(has_thick && has_thin, "expected geometry on both thick and thin layers");

        // One single Undo removes every traced entity while keeping the image.
        let _ = app.dispatch_command("U");
        let doc = &app.tabs[i].scene.session.document;
        assert!(doc.get_entity(img_h).is_some());
        assert_eq!(doc.model_space_entities().count(), 1);
    }

    #[test]
    fn a_filled_dot_becomes_a_solid_hatch() {
        let (w, h) = (120usize, 80usize);
        let mut rgba = vec![255u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                if (x as f64 - 40.0).hypot(y as f64 - 20.0) <= 10.0 {
                    rgba[(y * w + x) * 4..][..3].fill(0);
                }
            }
        }
        let image = ImageImport {
            rgba,
            width: w as u32,
            height: h as u32,
            insertion: Vector3::new(100.0, 200.0, 0.0),
            u: Vector3::new(0.5, 0.0, 0.0),
            v: Vector3::new(0.0, 0.5, 0.0),
            layer: "PDF_Images".to_string(),
        };
        let centerline = ocs_raster_trace::TraceMode::Centerline;
        let out =
            trace_image_import(&image, centerline, true, 1.0, true, None).expect("trace succeeds");

        let [EntityType::Hatch(hatch)] = out.entities.as_slice() else {
            panic!("expected 1 hatch, got {:?}", out.entities);
        };
        assert!(hatch.is_solid);
        assert_eq!(hatch.common.layer, "PDF_Geometry");
        let [document::entities::BoundaryEdge::Polyline(edge)] = hatch.paths[0].edges.as_slice()
        else {
            panic!("expected 1 outline, got {:?}", hatch.paths);
        };
        let bounds = |of: fn(&Vector3) -> f64| {
            let all = || edge.vertices.iter().map(of);
            (
                all().fold(f64::INFINITY, f64::min),
                all().fold(f64::NEG_INFINITY, f64::max),
            )
        };
        // A pixel is half a unit, and the image is 80 pixels high.
        for ((low, high), middle) in [(bounds(|v| v.x), 120.25), (bounds(|v| v.y), 229.75)] {
            assert!(
                (low - (middle - 5.0)).abs() < 0.6 && (high - (middle + 5.0)).abs() < 0.6,
                "{low}..{high}"
            );
        }
    }

    #[test]
    fn ocr_masking_suppresses_hangul_strokes_and_emits_nfc_mtext_roundtrip() {
        let (w, h) = (180usize, 140usize);
        let mut rgba = vec![255u8; w * h * 4];
        // Outer room rectangle (5 px).
        for y in 20..=120 {
            for d in -2..=2_isize {
                for x in [20_isize + d, 160_isize + d] {
                    let off = (y * w + x as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&[0, 0, 0, 255]);
                }
            }
        }
        for x in 20..=160 {
            for d in -2..=2_isize {
                for y in [20_isize + d, 120_isize + d] {
                    let off = (y as usize * w + x) * 4;
                    rgba[off..off + 4].copy_from_slice(&[0, 0, 0, 255]);
                }
            }
        }
        // Fake Hangul ink strokes inside x: 65..115, y: 58..82.
        for y in 60..=80 {
            for x in [75, 76, 100, 101] {
                let off = (y * w + x) * 4;
                rgba[off..off + 4].copy_from_slice(&[0, 0, 0, 255]);
            }
        }
        for x in 70..=105 {
            for y in [70, 71] {
                let off = (y * w + x) * 4;
                rgba[off..off + 4].copy_from_slice(&[0, 0, 0, 255]);
            }
        }

        let image = ImageImport {
            rgba,
            width: w as u32,
            height: h as u32,
            insertion: Vector3::ZERO,
            u: Vector3::new(1.0, 0.0, 0.0),
            v: Vector3::new(0.0, 1.0, 0.0),
            layer: "PDF_Images".to_string(),
        };
        let ocr = OcrPageResult {
            lines: vec![raster_ocr::OcrLine {
                // Decomposed NFD Hangul -> must become NFC "1층 평면도"
                text: "1\u{110E}\u{1173}\u{11BC} 평면도".to_string(),
                x: 64,
                y: 56,
                width: 52,
                height: 28,
                confidence: 96.0,
            }],
            engine: "test-ocr".to_string(),
            warning: None,
        };

        let out = trace_image_import(
            &image,
            ocs_raster_trace::TraceMode::Centerline,
            true,
            1.0,
            false,
            Some(&ocr),
        )
        .expect("trace with OCR succeeds");

        assert!(out.needs_korean_style);
        assert_eq!(out.ocr_lines, 1);
        // Exactly 1 outer wall polyline + 1 Hangul MTEXT (zero noisy text strokes!).
        assert_eq!(
            out.entities.len(),
            2,
            "expected 1 wall + 1 MTEXT, got {:?}",
            out.entities
        );
        let mt = out.entities.iter().find_map(|e| match e {
            EntityType::MText(m) => Some(m),
            _ => None,
        });
        let mt = mt.expect("MText emitted");
        assert_eq!(mt.value, "1층 평면도");
        assert_eq!(mt.style, "PDF Korean");
        assert_eq!(mt.common.layer, "PDF_Text");
    }

    #[test]
    fn rastercalibrate_scales_selected_image_and_line_in_one_undo_step() {
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let i = app.active_tab;

        let mut line = document::entities::Line::new();
        line.start = Vector3::new(0.0, 0.0, 0.0);
        line.end = Vector3::new(25.0, 0.0, 0.0);
        let lh = app.tabs[i].scene.add_entity(EntityType::Line(line));

        let mut img = document::entities::RasterImage::with_size(
            "cal_test.png",
            Vector3::new(0.0, 0.0, 0.0),
            100.0,
            100.0,
            100.0,
            100.0,
        );
        img.u_vector = Vector3::new(1.0, 0.0, 0.0);
        img.v_vector = Vector3::new(0.0, 1.0, 0.0);
        let ih = app.tabs[i].scene.add_entity(EntityType::RasterImage(img));

        app.tabs[i].scene.select_entity(lh, false);
        app.tabs[i].scene.select_entity(ih, false);

        let _ = app.dispatch_command("RASTERCALIBRATE");
        let _ = app.feed_command(crate::command::StepInput::Point(glam::DVec3::ZERO));
        let _ = app.feed_command(crate::command::StepInput::Point(glam::DVec3::new(
            25.0, 0.0, 0.0,
        )));
        let _ = app.feed_command(crate::command::StepInput::Text("3600".to_string()));

        let doc = &app.tabs[i].scene.session.document;
        let Some(EntityType::Line(scaled_line)) = doc.get_entity(lh) else {
            panic!("line missing");
        };
        assert!((scaled_line.end.x - 3600.0).abs() < 1e-4);

        let Some(EntityType::RasterImage(scaled_img)) = doc.get_entity(ih) else {
            panic!("image missing");
        };
        assert!((scaled_img.u_vector.x - 144.0).abs() < 1e-4);

        // Single Undo restores original 25.0 line and 1.0 image pixel step.
        let _ = app.dispatch_command("U");
        let doc = &app.tabs[i].scene.session.document;
        let Some(EntityType::Line(orig_line)) = doc.get_entity(lh) else {
            panic!("line missing after undo");
        };
        assert!((orig_line.end.x - 25.0).abs() < 1e-6);
        let Some(EntityType::RasterImage(orig_img)) = doc.get_entity(ih) else {
            panic!("image missing after undo");
        };
        assert!((orig_img.u_vector.x - 1.0).abs() < 1e-6);
    }

    #[test]
    fn low_confidence_ocr_emits_pdfcsvexport_review_notice() {
        let image = ImageImport {
            rgba: vec![255; 80 * 40 * 4],
            width: 80,
            height: 40,
            insertion: Vector3::ZERO,
            u: Vector3::new(1.0, 0.0, 0.0),
            v: Vector3::new(0.0, 1.0, 0.0),
            layer: "PDF_Images".to_string(),
        };
        let ocr = OcrPageResult {
            lines: vec![
                raster_ocr::OcrLine {
                    text: "주방".to_string(),
                    x: 10,
                    y: 10,
                    width: 24,
                    height: 14,
                    confidence: 62.0,
                },
                raster_ocr::OcrLine {
                    text: "거실".to_string(),
                    x: 40,
                    y: 10,
                    width: 24,
                    height: 14,
                    confidence: 95.0,
                },
            ],
            engine: "rapidocr (korean)".to_string(),
            warning: None,
        };
        let out = trace_image_import(
            &image,
            ocs_raster_trace::TraceMode::Centerline,
            false,
            1.0,
            false,
            Some(&ocr),
        )
        .expect("trace succeeds");
        assert!(
            out.warnings
                .iter()
                .any(|w| w.contains("1 low-confidence") && w.contains("PDFCSVEXPORT")),
            "expected PDFCSVEXPORT notice, got {:?}",
            out.warnings
        );
    }
}
