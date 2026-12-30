//! Headless PDF -> CAD Document conversion pipeline and DXF/DWG/CSV writers.

use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;
use std::path::{Path, PathBuf};

use document::entities::{
    Arc, BoundaryEdge, BoundaryPath, Circle, Hatch, Line, LwPolyline, LwVertex, PolylineEdge,
    RasterImage, Solid, Underlay,
};
use document::tables::{Layer, TextStyle};
use document::types::{Color, LineWeight, Transparency, Vector2, Vector3};
use document::{Document, DxfVersion, EntityType};
use ocs_commands::modules::insert::pdf_csv;
use ocs_commands::modules::insert::pdf_import::{
    self, ImageImport, ImportArea, LayerNaming, PdfImportSettings, RasterMode,
};
use ocs_commands::modules::insert::raster_ocr::{self, OcrPageResult};
use ocs_io::io::{parse_target_version, save_to_bytes};
use ocs_raster_trace::{
    classify_stroke_widths, trace_rgba, StrokeClass, TraceMode, TraceOptions, TracedPrimitive,
};
use ocs_render::scene::model::pdf_raster;
use ocs_render::scene::model::pdf_vector::{self, compose_hangul_nfc, is_hangul};
use serde::Serialize;

/// How raster images embedded in PDF pages are handled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterChoice {
    Centerline,
    Outline,
    Embed,
    Attach,
    Skip,
}

/// Configuration for a single `ocs-pdf2cad` conversion run.
#[derive(Clone, Debug)]
pub struct ConvertConfig {
    pub input_pdf: PathBuf,
    pub out_dir: PathBuf,
    pub pages_spec: String,
    pub scale: f64,
    pub version_str: String,
    pub raster: RasterChoice,
    pub split_widths: bool,
    pub ocr: bool,
    pub write_dxf: bool,
    pub write_dwg: bool,
    pub write_csv: bool,
    pub write_html: bool,
    pub write_combined: bool,
    pub title: Option<String>,
}

/// Per-page conversion result retained for HTML viewer and manifest generation.
pub struct ConvertedPage {
    pub page: usize,
    pub doc: Document,
    pub stats: PageStats,
}

/// Serializable per-page statistics emitted in `manifest.json` and `viewer.html`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct PageStats {
    pub page: usize,
    pub dxf_entities: usize,
    pub csv_rows: usize,
    pub mtext: usize,
    pub hangul_rows: usize,
    pub nfd_jamo: usize,
    pub replacement_chars: usize,
    pub lines: usize,
    pub lwpolylines: usize,
    pub splines: usize,
    pub solids: usize,
    pub hatches: usize,
    pub circles: usize,
    pub arcs: usize,
    pub ellipses: usize,
    pub bbox: [f64; 4],
}

/// Top-level JSON manifest written to `<out_dir>/manifest.json` (and stdout with `--json`).
#[derive(Clone, Debug, Serialize)]
pub struct ConversionManifest {
    pub input_file: String,
    pub stem: String,
    pub out_dir: String,
    pub scale: f64,
    pub version: String,
    pub raster_mode: String,
    pub split_widths: bool,
    pub ocr: bool,
    pub total_pages_in_pdf: usize,
    pub converted_pages: Vec<PageStats>,
    pub combined_dxf: Option<String>,
    pub combined_dwg: Option<String>,
    pub combined_csv: Option<String>,
    pub viewer_html: Option<String>,
    pub outputs: Vec<String>,
    pub warnings: Vec<String>,
}

/// Parse a page selection expression such as `"all"`, `"1"`, or `"1-3,5"`.
pub fn parse_page_spec(spec: &str, total: usize) -> Result<Vec<usize>, String> {
    if total == 0 {
        return Err("PDF contains no pages.".to_string());
    }
    let trimmed = spec.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("all") || trimmed == "*" {
        return Ok((1..=total).collect());
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for part in trimmed.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if let Some((start_s, end_s)) = part.split_once('-') {
            let start = start_s
                .trim()
                .parse::<usize>()
                .map_err(|_| format!("Invalid page number '{start_s}' in '{part}'"))?;
            let end = end_s
                .trim()
                .parse::<usize>()
                .map_err(|_| format!("Invalid page number '{end_s}' in '{part}'"))?;
            if start == 0 || end == 0 || start > end || end > total {
                return Err(format!(
                    "Page range '{part}' is out of bounds (valid: 1..={total})."
                ));
            }
            for p in start..=end {
                if seen.insert(p) {
                    out.push(p);
                }
            }
        } else {
            let p = part
                .parse::<usize>()
                .map_err(|_| format!("Invalid page number '{part}'"))?;
            if p == 0 || p > total {
                return Err(format!("Page {p} is out of bounds (valid: 1..={total})."));
            }
            if seen.insert(p) {
                out.push(p);
            }
        }
    }
    if out.is_empty() {
        return Err(format!("No pages selected from '{spec}'."));
    }
    Ok(out)
}

fn raster_mode_label(choice: RasterChoice) -> &'static str {
    match choice {
        RasterChoice::Centerline => "centerline",
        RasterChoice::Outline => "outline",
        RasterChoice::Embed => "embed",
        RasterChoice::Attach => "attach",
        RasterChoice::Skip => "skip",
    }
}

fn make_pdf_settings(cfg: &ConvertConfig) -> PdfImportSettings {
    let mut settings = PdfImportSettings::default();
    settings.vector = true;
    settings.text = true;
    settings.fills = true;
    settings.lineweights = true;
    settings.join = true;
    settings.split_width_layers = cfg.split_widths;
    settings.ocr_text = cfg.ocr;
    match cfg.raster {
        RasterChoice::Centerline => {
            settings.raster = true;
            settings.set_raster_mode(RasterMode::TraceCenterline);
        }
        RasterChoice::Outline => {
            settings.raster = true;
            settings.set_raster_mode(RasterMode::TraceOutline);
        }
        RasterChoice::Embed => {
            settings.raster = true;
            settings.set_raster_mode(RasterMode::EmbedSolids);
        }
        RasterChoice::Attach => {
            settings.raster = true;
            settings.set_raster_mode(RasterMode::Attach);
        }
        RasterChoice::Skip => {
            settings.raster = false;
            settings.set_raster_mode(RasterMode::Attach);
        }
    }
    settings
}

fn layer_prefix(page_index_zero_based: usize) -> String {
    if page_index_zero_based == 0 {
        "PDF_".to_string()
    } else {
        format!("PDF{}_", page_index_zero_based + 1)
    }
}

fn version_is_pre_2007(v: DxfVersion) -> bool {
    matches!(
        v,
        DxfVersion::AC1012 | DxfVersion::AC1014 | DxfVersion::AC1015 | DxfVersion::AC1018
    )
}

/// Convert a PDF page into a standalone `Document` (and collect warnings).
fn convert_single_page(
    pdf_path: &str,
    page: usize,
    scale: f64,
    insertion_y: f64,
    prefix: &str,
    cfg: &ConvertConfig,
    existing_styles: &mut Vec<(String, String)>,
) -> Result<(pdf_import::ImportResult, f64, Vec<String>), String> {
    let page_str = page.to_string();
    let settings = make_pdf_settings(cfg);
    let naming = LayerNaming {
        settings: settings.clone(),
        prefix: prefix.to_string(),
        current: "0".to_string(),
        styles: existing_styles.clone(),
    };

    let mut underlay = Underlay::pdf();
    underlay.insertion_point = Vector3::new(0.0, insertion_y, 0.0);
    let units = pdf_raster::page_units_per_inch(pdf_path, &page_str).unwrap_or(1.0);
    let eff_scale = scale * units;
    underlay.x_scale = eff_scale;
    underlay.y_scale = eff_scale;
    underlay.z_scale = eff_scale;
    underlay.rotation = 0.0;

    let page_height = pdf_raster::page_size_inches(pdf_path, &page_str)
        .map(|(_, h)| h * eff_scale)
        .unwrap_or(297.0);

    let hidden: Vec<String> = Vec::new();
    let content = pdf_vector::page_content_by_layer(pdf_path, &page_str, &hidden)
        .ok_or_else(|| format!("Failed to read page {page} from '{pdf_path}'."))?;

    let mut import = pdf_import::convert(&content, &underlay, &ImportArea::All, &naming);
    let mut warnings = Vec::new();

    if import.unmapped_glyphs > 0 {
        warnings.push(format!(
            "Page {page}: {} glyph(s) lacked a Unicode mapping (ToUnicode CMap); review via CSV.",
            import.unmapped_glyphs
        ));
    }

    match cfg.raster {
        RasterChoice::Skip => {
            import.images.clear();
        }
        RasterChoice::Embed => {
            let mut skipped = false;
            for img in import.images.drain(..) {
                match embedded_raster(&img) {
                    Ok(solids) => import.entities.extend(solids),
                    Err(e) => {
                        warnings.push(format!("Page {page}: embed skipped ({e})."));
                        skipped = true;
                    }
                }
            }
            if skipped {
                warnings.push(format!(
                    "Page {page}: one or more raster images could not be embedded as SOLID."
                ));
            }
        }
        RasterChoice::Attach => {
            let stem = cfg
                .input_pdf
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "PDF".to_string());
            let img_dir = cfg.out_dir.join("images");
            for (idx, img) in import.images.drain(..).enumerate() {
                if let Err(e) = std::fs::create_dir_all(&img_dir) {
                    warnings.push(format!("Page {page}: failed to create images dir: {e}"));
                    break;
                }
                let file = img_dir.join(format!("{stem}_p{page}_{idx}.png"));
                if let Err(e) = image::save_buffer(
                    &file,
                    &img.rgba,
                    img.width,
                    img.height,
                    image::ColorType::Rgba8,
                ) {
                    warnings.push(format!("Page {page}: failed to save image {idx}: {e}"));
                    continue;
                }
                let mut raster = RasterImage::with_size(
                    &file.to_string_lossy(),
                    img.insertion,
                    img.width as f64,
                    img.height as f64,
                    1.0,
                    1.0,
                );
                raster.u_vector = img.u;
                raster.v_vector = img.v;
                raster.common.layer = img.layer.clone();
                import.entities.push(EntityType::RasterImage(raster));
            }
        }
        RasterChoice::Centerline | RasterChoice::Outline => {
            let trace_mode = match cfg.raster {
                RasterChoice::Outline => TraceMode::Outline,
                _ => TraceMode::Centerline,
            };
            let placement_scale = underlay.x_scale.abs();
            for img in import.images.drain(..) {
                let ocr_res = if cfg.ocr {
                    match raster_ocr::run_ocr_rgba(&img.rgba, img.width, img.height, None) {
                        Ok(res) => Some(res),
                        Err(err) => {
                            warnings.push(format!("Page {page}: OCR skipped ({err})"));
                            None
                        }
                    }
                } else {
                    None
                };
                match trace_image_import(
                    &img,
                    trace_mode,
                    settings.lineweights,
                    placement_scale,
                    cfg.split_widths,
                    ocr_res.as_ref(),
                ) {
                    Ok((entities, layers, needs_ko, truncated, trace_warnings)) => {
                        for (name, color) in layers {
                            if !import.layers.iter().any(|(n, _)| n == &name) {
                                import.layers.push((name, color));
                            }
                        }
                        if needs_ko
                            && !import.text_styles.iter().any(|(n, _)| n == "PDF Korean")
                        {
                            import.text_styles.push((
                                "PDF Korean".to_string(),
                                pdf_import::font_file_for_hangul(),
                            ));
                        }
                        for w in trace_warnings {
                            warnings.push(format!("Page {page}: {w}"));
                        }
                        if truncated {
                            warnings.push(format!(
                                "Page {page}: raster tracing hit primitive limit and was truncated."
                            ));
                        }
                        import.entities.extend(entities);
                    }
                    Err(e) => warnings.push(format!("Page {page}: raster trace error ({e})")),
                }
            }
        }
    }

    for (name, font) in &import.text_styles {
        if !existing_styles.iter().any(|(n, _)| n == name) {
            existing_styles.push((name.clone(), font.clone()));
        }
    }

    Ok((import, page_height, warnings))
}

fn append_import_to_doc(doc: &mut Document, import: pdf_import::ImportResult) {
    for (name, color) in import.layers {
        if !doc.layers.contains(&name) {
            let mut layer = Layer::new(name.as_str());
            layer.handle = doc.allocate_handle();
            layer.color = color;
            let _ = doc.layers.add(layer);
        }
    }
    for (name, font_file) in import.text_styles {
        if !doc.text_styles.contains(&name) {
            let mut style = TextStyle::new(name.as_str());
            style.handle = doc.allocate_handle();
            style.font_file = font_file;
            let _ = doc.text_styles.add(style);
        }
    }
    for mut entity in import.entities {
        let layer_name = entity.common().layer.clone();
        if !layer_name.is_empty() && !doc.layers.contains(&layer_name) {
            let mut layer = Layer::new(layer_name.as_str());
            layer.handle = doc.allocate_handle();
            layer.color = Color::Index(7);
            let _ = doc.layers.add(layer);
        }
        entity.common_mut().handle = doc.allocate_handle();
        let _ = doc.add_entity(entity);
    }
}

fn remap_layer_name(name: &str, target_prefix: &str) -> String {
    if target_prefix == "PDF_" {
        return name.to_string();
    }
    if let Some(rest) = name.strip_prefix("PDF_") {
        format!("{target_prefix}{rest}")
    } else if let Some(rest) = name.strip_prefix("RASTER_") {
        format!("{target_prefix}{rest}")
    } else if name.is_empty() || name == "0" {
        name.to_string()
    } else {
        format!("{target_prefix}{name}")
    }
}

fn append_doc_shifted(dst: &mut Document, src: &Document, offset_y: f64, target_prefix: &str) {
    for style in src.text_styles.iter() {
        if !dst.text_styles.contains(&style.name) {
            let mut new_style = style.clone();
            new_style.handle = dst.allocate_handle();
            let _ = dst.text_styles.add(new_style);
        }
    }
    for layer in src.layers.iter() {
        let new_name = remap_layer_name(&layer.name, target_prefix);
        if !dst.layers.contains(&new_name) {
            let mut new_layer = layer.clone();
            new_layer.name = new_name;
            new_layer.handle = dst.allocate_handle();
            let _ = dst.layers.add(new_layer);
        }
    }
    let delta = Vector3::new(0.0, offset_y, 0.0);
    for entity in src.model_space_entities() {
        let mut cloned = entity.clone();
        if offset_y.abs() > 1e-12 {
            cloned.translate(delta);
        }
        let new_layer = remap_layer_name(&cloned.common().layer, target_prefix);
        if !new_layer.is_empty() && !dst.layers.contains(&new_layer) {
            let mut layer = Layer::new(new_layer.as_str());
            layer.handle = dst.allocate_handle();
            layer.color = Color::Index(7);
            let _ = dst.layers.add(layer);
        }
        cloned.common_mut().layer = new_layer;
        cloned.common_mut().handle = dst.allocate_handle();
        let _ = dst.add_entity(cloned);
    }
}

fn embedded_raster(image: &ImageImport) -> Result<Vec<EntityType>, &'static str> {
    use std::collections::BTreeMap;
    const MAX_REGIONS: usize = 32_768;
    let width = image.width as usize;
    let height = image.height as usize;
    if width == 0
        || height == 0
        || width.checked_mul(height).and_then(|n| n.checked_mul(4)) != Some(image.rgba.len())
    {
        return Err("Invalid PDF raster size");
    }
    let corner =
        |x: usize, y: usize| image.insertion + image.u * x as f64 + image.v * (height - y) as f64;
    let mut solids = Vec::new();
    let mut active = BTreeMap::new();
    for (y, row) in image
        .rgba
        .chunks_exact(width * 4)
        .chain(std::iter::once(&[][..]))
        .enumerate()
    {
        let mut next = BTreeMap::new();
        let mut pixels = row.chunks_exact(4).enumerate().peekable();
        while let Some((left, pixel)) = pixels.next() {
            let mut right = left + 1;
            while pixels.next_if(|(_, p)| *p == pixel).is_some() {
                right += 1;
            }
            if pixel[3] != 0 {
                let rgba: [u8; 4] = pixel.try_into().unwrap();
                let key = (left, right, rgba);
                let top = active.remove(&key).unwrap_or(y);
                next.insert(key, top);
                if solids.len() + active.len() + next.len() > MAX_REGIONS {
                    return Err("PDF image exceeds native 32,768 SOLID region limit");
                }
            }
        }
        for ((left, right, [r, g, b, alpha]), top) in active {
            let mut solid = Solid::new(
                corner(left, y),
                corner(right, y),
                corner(left, top),
                corner(right, top),
            );
            solid.common.layer = image.layer.clone();
            solid.common.color = Color::Rgb { r, g, b };
            solid.common.transparency = Transparency::Explicit(255 - alpha);
            solids.push(EntityType::Solid(solid));
        }
        active = next;
    }
    Ok(solids)
}

#[allow(clippy::type_complexity)]
fn trace_image_import(
    image: &ImageImport,
    mode: TraceMode,
    apply_lineweights: bool,
    placement_scale: f64,
    split_width_layers: bool,
    ocr: Option<&OcrPageResult>,
) -> Result<(Vec<EntityType>, Vec<(String, Color)>, bool, bool, Vec<String>), String> {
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

    let prefix = image.layer.strip_suffix("Images").unwrap_or("RASTER_");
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

    let to_world = |x: f64, y: f64| image.insertion + image.u * x + image.v * (height as f64 - y);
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
    let mut layers = Vec::new();
    let mut seen_layers = HashSet::new();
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
                EntityType::Line(l)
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
                EntityType::LwPolyline(pl)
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
                    EntityType::Circle(circle)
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
                    EntityType::LwPolyline(pl)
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
                    arc.start_angle = (rot_u - end_angle).rem_euclid(TAU);
                    arc.end_angle = (rot_u - start_angle).rem_euclid(TAU);
                    arc.common.line_weight = lineweight_for(width_px);
                    EntityType::Arc(arc)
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
                    EntityType::LwPolyline(pl)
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
                EntityType::Hatch(Box::new(hatch))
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

    let mut needs_ko = false;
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
                    "OCR ({}) flagged {low_conf} low-confidence item(s) (< {:.0}%); review via CSV.",
                    res.engine,
                    raster_ocr::LOW_CONFIDENCE_THRESHOLD
                ));
            }
            let (texts, ko) = raster_ocr::ocr_lines_to_mtext(&res.lines, image, &text_layer);
            if !texts.is_empty() {
                record_layer(&text_layer, Color::Index(7));
                needs_ko |= ko;
                out.extend(texts);
            }
        }
    }

    Ok((out, layers, needs_ko, traced.truncated, warnings))
}

pub fn compute_page_stats(page: usize, doc: &Document, csv_rows: usize) -> PageStats {
    let mut st = PageStats {
        page,
        csv_rows,
        ..PageStats::default()
    };
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut add = |x: f64, y: f64| {
        if x.is_finite() && y.is_finite() {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    };

    for e in doc.model_space_entities() {
        st.dxf_entities += 1;
        match e {
            EntityType::Line(l) => {
                st.lines += 1;
                add(l.start.x, l.start.y);
                add(l.end.x, l.end.y);
            }
            EntityType::LwPolyline(p) => {
                st.lwpolylines += 1;
                for v in &p.vertices {
                    add(v.location.x, v.location.y);
                }
            }
            EntityType::Spline(sp) => {
                st.splines += 1;
                for p in &sp.control_points {
                    add(p.x, p.y);
                }
            }
            EntityType::Solid(s) => {
                st.solids += 1;
                for p in [
                    s.first_corner,
                    s.second_corner,
                    s.third_corner,
                    s.fourth_corner,
                ] {
                    add(p.x, p.y);
                }
            }
            EntityType::Hatch(h) => {
                st.hatches += 1;
                for path in &h.paths {
                    for edge in &path.edges {
                        match edge {
                            BoundaryEdge::Polyline(p) => {
                                for v in &p.vertices {
                                    add(v.x, v.y);
                                }
                            }
                            BoundaryEdge::Line(l) => {
                                add(l.start.x, l.start.y);
                                add(l.end.x, l.end.y);
                            }
                            BoundaryEdge::CircularArc(a) => add(a.center.x, a.center.y),
                            BoundaryEdge::EllipticArc(el) => add(el.center.x, el.center.y),
                            BoundaryEdge::Spline(sp) => {
                                for p in &sp.control_points {
                                    add(p.x, p.y);
                                }
                            }
                        }
                    }
                }
            }
            EntityType::Circle(c) => {
                st.circles += 1;
                add(c.center.x - c.radius, c.center.y - c.radius);
                add(c.center.x + c.radius, c.center.y + c.radius);
            }
            EntityType::Arc(a) => {
                st.arcs += 1;
                add(a.center.x - a.radius, a.center.y - a.radius);
                add(a.center.x + a.radius, a.center.y + a.radius);
            }
            EntityType::Ellipse(el) => {
                st.ellipses += 1;
                let r = el.major_axis.x.hypot(el.major_axis.y);
                add(el.center.x - r, el.center.y - r);
                add(el.center.x + r, el.center.y + r);
            }
            EntityType::MText(m) => {
                st.mtext += 1;
                let val = compose_hangul_nfc(&m.value);
                if val.chars().any(is_hangul) {
                    st.hangul_rows += 1;
                }
                if val.chars().any(|c| ('\u{1100}'..='\u{11FF}').contains(&c)) {
                    st.nfd_jamo += 1;
                }
                if val.contains('\u{FFFD}') {
                    st.replacement_chars += 1;
                }
                add(m.insertion_point.x, m.insertion_point.y);
            }
            EntityType::Text(t) => {
                st.mtext += 1;
                let val = compose_hangul_nfc(&t.value);
                if val.chars().any(is_hangul) {
                    st.hangul_rows += 1;
                }
                if val.chars().any(|c| ('\u{1100}'..='\u{11FF}').contains(&c)) {
                    st.nfd_jamo += 1;
                }
                if val.contains('\u{FFFD}') {
                    st.replacement_chars += 1;
                }
                add(t.insertion_point.x, t.insertion_point.y);
            }
            _ => {}
        }
    }

    st.bbox = if min_x.is_finite() {
        [min_x, min_y, max_x, max_y]
    } else {
        [0.0, 0.0, 420.0, 297.0]
    };
    st
}

fn doc_has_hangul(doc: &Document) -> bool {
    doc.model_space_entities().any(|e| match e {
        EntityType::MText(m) => m.value.chars().any(is_hangul),
        EntityType::Text(t) => t.value.chars().any(is_hangul),
        _ => false,
    }) || doc.layers.iter().any(|l| l.name.chars().any(is_hangul))
}

fn write_cad(doc: &Document, path: &Path, ext: &str, version: DxfVersion) -> Result<(), String> {
    let bytes = save_to_bytes(doc, ext, version)?;
    std::fs::write(path, bytes).map_err(|e| format!("Failed to write '{}': {e}", path.display()))
}

/// Execute the full standalone PDF -> DXF / DWG / CSV / HTML conversion pipeline.
pub fn run_conversion(cfg: &ConvertConfig) -> Result<ConversionManifest, String> {
    if !cfg.input_pdf.is_file() {
        return Err(format!("Input PDF not found: {}", cfg.input_pdf.display()));
    }
    if !(cfg.scale.is_finite() && cfg.scale > 0.0) {
        return Err(format!("Scale must be finite and > 0, got {}", cfg.scale));
    }
    let version = parse_target_version(&cfg.version_str)?;
    let pdf_str = cfg.input_pdf.to_string_lossy().into_owned();
    let total_pages = pdf_raster::page_count(&pdf_str)
        .ok_or_else(|| format!("Could not read page count from '{pdf_str}'."))?;
    let selected_pages = parse_page_spec(&cfg.pages_spec, total_pages)?;

    std::fs::create_dir_all(&cfg.out_dir)
        .map_err(|e| format!("Failed to create output dir '{}': {e}", cfg.out_dir.display()))?;

    let stem = cfg
        .input_pdf
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "drawing".to_string());
    let title = cfg.title.clone().unwrap_or_else(|| stem.clone());

    let mut warnings = Vec::new();
    let mut outputs = Vec::new();
    let mut converted_pages = Vec::new();

    // First pass: convert each selected page cleanly at origin (0, 0).
    let mut page_heights = Vec::new();
    for &p in &selected_pages {
        let mut page_styles = Vec::new();
        let (import, page_h, page_warnings) =
            convert_single_page(&pdf_str, p, cfg.scale, 0.0, "PDF_", cfg, &mut page_styles)?;
        warnings.extend(page_warnings.clone());

        let mut doc = Document::new();
        append_import_to_doc(&mut doc, import);

        if version_is_pre_2007(version) && doc_has_hangul(&doc) && (cfg.write_dxf || cfg.write_dwg)
        {
            warnings.push(format!(
                "Page {p}: saving Hangul text to pre-2007 version '{}' may garble characters; prefer 2018.",
                cfg.version_str
            ));
        }

        let suffix = if selected_pages.len() == 1 {
            String::new()
        } else {
            format!("_p{p}")
        };

        if cfg.write_dxf {
            let path = cfg.out_dir.join(format!("{stem}{suffix}.dxf"));
            write_cad(&doc, &path, "dxf", version)?;
            outputs.push(path.file_name().unwrap().to_string_lossy().into_owned());
        }
        if cfg.write_dwg {
            let path = cfg.out_dir.join(format!("{stem}{suffix}.dwg"));
            write_cad(&doc, &path, "dwg", version)?;
            outputs.push(path.file_name().unwrap().to_string_lossy().into_owned());
        }
        let (csv_text, csv_rows) = pdf_csv::export_entities_csv_with_count(&doc, &[], &HashMap::new());
        if cfg.write_csv {
            let path = cfg.out_dir.join(format!("{stem}{suffix}.csv"));
            std::fs::write(&path, csv_text.as_bytes())
                .map_err(|e| format!("Failed to write '{}': {e}", path.display()))?;
            outputs.push(path.file_name().unwrap().to_string_lossy().into_owned());
        }

        let stats = compute_page_stats(p, &doc, csv_rows);
        converted_pages.push(ConvertedPage {
            page: p,
            doc,
            stats,
        });
        page_heights.push(page_h);
    }

    // Optional combined multi-page DXF / DWG / CSV stacked top-to-bottom.
    // Reuses the already-converted page Documents so raster tracing and OCR never run twice.
    let mut combined_dxf = None;
    let mut combined_dwg = None;
    let mut combined_csv = None;
    if cfg.write_combined && selected_pages.len() > 1 {
        let mut combined_doc = Document::new();
        let mut y_cursor = 0.0_f64;
        // Compute total vertical stack so page 1 sits at the top.
        let mut offsets = vec![0.0_f64; page_heights.len()];
        for idx in (0..page_heights.len()).rev() {
            offsets[idx] = y_cursor;
            let gap = (page_heights[idx] * 0.08).max(20.0);
            y_cursor += page_heights[idx] + gap;
        }
        for (idx, cp) in converted_pages.iter().enumerate() {
            let prefix = layer_prefix(idx);
            append_doc_shifted(&mut combined_doc, &cp.doc, offsets[idx], &prefix);
        }
        if cfg.write_dxf {
            let path = cfg.out_dir.join(format!("{stem}.dxf"));
            write_cad(&combined_doc, &path, "dxf", version)?;
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            outputs.push(name.clone());
            combined_dxf = Some(name);
        }
        if cfg.write_dwg {
            let path = cfg.out_dir.join(format!("{stem}.dwg"));
            write_cad(&combined_doc, &path, "dwg", version)?;
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            outputs.push(name.clone());
            combined_dwg = Some(name);
        }
        if cfg.write_csv {
            let (csv_text, _) =
                pdf_csv::export_entities_csv_with_count(&combined_doc, &[], &HashMap::new());
            let path = cfg.out_dir.join(format!("{stem}.csv"));
            std::fs::write(&path, csv_text.as_bytes())
                .map_err(|e| format!("Failed to write '{}': {e}", path.display()))?;
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            outputs.push(name.clone());
            combined_csv = Some(name);
        }
    }

    // Deduplicate identical warnings while keeping order.
    let mut seen_w = HashSet::new();
    warnings.retain(|w| seen_w.insert(w.clone()));

    let mut viewer_html = None;
    if cfg.write_html {
        let html_path = cfg.out_dir.join(format!("{stem}_viewer.html"));
        let name = html_path.file_name().unwrap().to_string_lossy().into_owned();
        outputs.push(name.clone());
        let html = crate::viewer::build_viewer_html(
            &title,
            &cfg.input_pdf
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| pdf_str.clone()),
            &stem,
            cfg.scale,
            &cfg.version_str,
            raster_mode_label(cfg.raster),
            &converted_pages,
            &outputs,
            &warnings,
        )?;
        std::fs::write(&html_path, html.as_bytes())
            .map_err(|e| format!("Failed to write '{}': {e}", html_path.display()))?;
        viewer_html = Some(name);
    }

    let manifest = ConversionManifest {
        input_file: cfg
            .input_pdf
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or(pdf_str),
        stem,
        out_dir: cfg.out_dir.to_string_lossy().into_owned(),
        scale: cfg.scale,
        version: cfg.version_str.clone(),
        raster_mode: raster_mode_label(cfg.raster).to_string(),
        split_widths: cfg.split_widths,
        ocr: cfg.ocr,
        total_pages_in_pdf: total_pages,
        converted_pages: converted_pages.into_iter().map(|p| p.stats).collect(),
        combined_dxf,
        combined_dwg,
        combined_csv,
        viewer_html,
        outputs,
        warnings,
    };

    let manifest_path = cfg.out_dir.join("manifest.json");
    let manifest_json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Failed to serialize manifest.json: {e}"))?;
    std::fs::write(&manifest_path, manifest_json)
        .map_err(|e| format!("Failed to write '{}': {e}", manifest_path.display()))?;

    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use document::entities::MText;

    #[test]
    fn stacks_pages_with_remapped_layers_and_writes_dxf_dwg() {
        let mut page = Document::new();
        let mut style = TextStyle::new("PDF Korean");
        style.handle = page.allocate_handle();
        style.font_file = pdf_import::font_file_for_hangul();
        let _ = page.text_styles.add(style);

        let mut layer = Layer::new("PDF_Text");
        layer.handle = page.allocate_handle();
        layer.color = Color::Index(3);
        let _ = page.layers.add(layer);

        let mut mt = MText::new();
        mt.value = "신우역 테스트".to_string();
        mt.insertion_point = Vector3::new(10.0, 20.0, 0.0);
        mt.height = 3.5;
        mt.common.layer = "PDF_Text".to_string();
        mt.common.handle = page.allocate_handle();
        let _ = page.add_entity(EntityType::MText(Box::new(mt)));

        let mut combined = Document::new();
        append_doc_shifted(&mut combined, &page, 100.0, "PDF_");
        append_doc_shifted(&mut combined, &page, 0.0, "PDF2_");

        assert!(combined.layers.contains("PDF_Text"));
        assert!(combined.layers.contains("PDF2_Text"));
        let mut ys: Vec<(String, f64)> = combined
            .model_space_entities()
            .filter_map(|e| match e {
                EntityType::MText(m) => Some((m.common.layer.clone(), m.insertion_point.y)),
                _ => None,
            })
            .collect();
        ys.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            ys,
            vec![
                ("PDF2_Text".to_string(), 20.0),
                ("PDF_Text".to_string(), 120.0),
            ]
        );

        let tmp = tempfile::tempdir().unwrap();
        let dxf = tmp.path().join("hangul.dxf");
        let dwg = tmp.path().join("hangul.dwg");
        write_cad(&combined, &dxf, "dxf", DxfVersion::AC1032).unwrap();
        write_cad(&combined, &dwg, "dwg", DxfVersion::AC1032).unwrap();
        let dxf_text = std::fs::read_to_string(&dxf).unwrap();
        assert!(dxf_text.contains("신우역 테스트"));
        assert!(std::fs::metadata(&dwg).unwrap().len() > 100);
        assert!(doc_has_hangul(&combined));
    }
}

