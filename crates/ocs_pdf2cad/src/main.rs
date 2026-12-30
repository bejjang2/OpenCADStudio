//! `ocs-pdf2cad` — standalone headless CLI converting PDF drawings into
//! DXF, DWG, Excel-safe UTF-8 BOM CSV, and an offline interactive HTML viewer.

mod convert;
mod viewer;

use std::path::PathBuf;

use clap::{Parser, ValueEnum};
use convert::{run_conversion, ConvertConfig, RasterChoice};

#[derive(Clone, Copy, Debug, ValueEnum)]
enum RasterArg {
    /// Trace scanned 2D CAD drawings into single centerlines (default).
    Centerline,
    /// Trace logos and filled shapes into closed outline polylines.
    Outline,
    /// Embed flat-color images directly as SOLID entities (max 32,768/image).
    Embed,
    /// Save extracted PNG images under `<out_dir>/images/` and reference them.
    Attach,
    /// Skip raster images inside the PDF.
    Skip,
}

impl From<RasterArg> for RasterChoice {
    fn from(arg: RasterArg) -> Self {
        match arg {
            RasterArg::Centerline => RasterChoice::Centerline,
            RasterArg::Outline => RasterChoice::Outline,
            RasterArg::Embed => RasterChoice::Embed,
            RasterArg::Attach => RasterChoice::Attach,
            RasterArg::Skip => RasterChoice::Skip,
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "ocs-pdf2cad",
    version,
    about = "Convert PDF drawings (vector or scanned) into DXF, DWG, CSV, and an offline interactive HTML viewer."
)]
struct Args {
    /// Path to the input PDF file.
    input_pdf: PathBuf,

    /// Output directory (default: `<pdf_stem>_cad` next to the input PDF).
    #[arg(short, long)]
    out_dir: Option<PathBuf>,

    /// Pages to convert: `all` or ranges/list like `1`, `1-3,5`.
    #[arg(long, default_value = "all")]
    pages: String,

    /// Drawing scale factor from PDF inches (default: 25.4 for millimetres).
    #[arg(long, default_value_t = 25.4)]
    scale: f64,

    /// Target DXF/DWG format version (e.g. 2018, 2013, 2010, 2007, 2004, 2000).
    #[arg(long, default_value = "2018")]
    dwg_version: String,

    /// How embedded raster images are processed.
    #[arg(long, value_enum, default_value_t = RasterArg::Centerline)]
    raster: RasterArg,

    /// Split traced raster geometry into `*_Thick` and `*_Thin` layers.
    #[arg(long, default_value_t = false)]
    split_widths: bool,

    /// Run optional out-of-process Korean/English OCR before tracing rasters.
    #[arg(long, default_value_t = false)]
    ocr: bool,

    /// Comma-separated output formats to write (default: `dxf,dwg,csv,html`).
    #[arg(long, default_value = "dxf,dwg,csv,html")]
    formats: String,

    /// Do not write combined multi-page DXF/DWG/CSV files.
    #[arg(long, default_value_t = false)]
    no_combined: bool,

    /// Custom title shown in the interactive HTML viewer.
    #[arg(long)]
    title: Option<String>,

    /// Print the JSON manifest to stdout instead of human-readable summary lines.
    #[arg(long, default_value_t = false)]
    json: bool,
}

fn parse_formats(raw: &str) -> Result<(bool, bool, bool, bool), String> {
    let mut dxf = false;
    let mut dwg = false;
    let mut csv = false;
    let mut html = false;
    for token in raw.split(',').map(|s| s.trim().to_ascii_lowercase()) {
        match token.as_str() {
            "" => {}
            "dxf" => dxf = true,
            "dwg" => dwg = true,
            "csv" => csv = true,
            "html" | "viewer" => html = true,
            other => {
                return Err(format!(
                    "Unknown format '{other}'. Use any combination of: dxf, dwg, csv, html."
                ));
            }
        }
    }
    if !(dxf || dwg || csv || html) {
        return Err("At least one format must be selected in --formats.".to_string());
    }
    Ok((dxf, dwg, csv, html))
}

fn default_out_dir(input: &PathBuf) -> PathBuf {
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "pdf_output".to_string());
    match input.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(format!("{stem}_cad")),
        _ => PathBuf::from(format!("{stem}_cad")),
    }
}

fn main() {
    let _ = env_logger::try_init();
    let args = Args::parse();

    let (write_dxf, write_dwg, write_csv, write_html) = match parse_formats(&args.formats) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(2);
        }
    };

    let out_dir = args
        .out_dir
        .unwrap_or_else(|| default_out_dir(&args.input_pdf));

    let cfg = ConvertConfig {
        input_pdf: args.input_pdf,
        out_dir,
        pages_spec: args.pages,
        scale: args.scale,
        version_str: args.dwg_version,
        raster: args.raster.into(),
        split_widths: args.split_widths,
        ocr: args.ocr,
        write_dxf,
        write_dwg,
        write_csv,
        write_html,
        write_combined: !args.no_combined,
        title: args.title,
    };

    let manifest = match run_conversion(&cfg) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("ocs-pdf2cad failed: {e}");
            std::process::exit(1);
        }
    };

    if args.json {
        println!("{}", serde_json::to_string_pretty(&manifest).unwrap());
    } else {
        println!(
            "Converted '{}' ({} / {} page(s)) -> {}",
            manifest.input_file,
            manifest.converted_pages.len(),
            manifest.total_pages_in_pdf,
            manifest.out_dir
        );
        for p in &manifest.converted_pages {
            println!(
                "  p{}: DXF={} CSV={} MTEXT={} Hangul={} SOLID={} HATCH={} NFD={} Garbled={}",
                p.page,
                p.dxf_entities,
                p.csv_rows,
                p.mtext,
                p.hangul_rows,
                p.solids,
                p.hatches,
                p.nfd_jamo,
                p.replacement_chars
            );
        }
        if let Some(html) = &manifest.viewer_html {
            println!("Viewer: {}/{}", manifest.out_dir, html);
        }
        println!("Outputs: {}", manifest.outputs.join(", "));
        for w in &manifest.warnings {
            eprintln!("warning: {w}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use convert::parse_page_spec;

    #[test]
    fn parses_page_specs_and_formats() {
        assert_eq!(parse_page_spec("all", 5).unwrap(), vec![1, 2, 3, 4, 5]);
        assert_eq!(parse_page_spec("1,3-5,3", 5).unwrap(), vec![1, 3, 4, 5]);
        assert!(parse_page_spec("0", 5).is_err());
        assert!(parse_page_spec("6", 5).is_err());
        assert!(parse_page_spec("4-2", 5).is_err());

        assert_eq!(
            parse_formats("dxf,dwg,csv,html").unwrap(),
            (true, true, true, true)
        );
        assert_eq!(parse_formats("viewer,csv").unwrap(), (false, false, true, true));
        assert!(parse_formats("unknown").is_err());
        assert!(parse_formats("").is_err());
    }
}
