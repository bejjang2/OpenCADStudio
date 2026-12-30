//! `PDFCSVEXPORT` and `PDFCSVIMPORT` — export PDF/CAD entities into an
//! Excel-compatible UTF-8 BOM CSV review table so difficult items can be
//! inspected, corrected, deleted, or added manually, then re-imported in one
//! undo step.

use std::collections::HashMap;

use super::*;
use crate::modules::insert::pdf_csv;

fn unquote_arg(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        trimmed[1..trimmed.len() - 1].to_string()
    } else {
        trimmed.to_string()
    }
}

/// Decode CSV bytes as UTF-8 (stripping optional BOM), falling back to
/// CP949 / EUC-KR when edited and saved as ANSI CSV in Korean Excel.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) fn decode_csv_bytes(bytes: &[u8]) -> (String, bool) {
    if let Ok(s) = std::str::from_utf8(bytes) {
        return (s.to_string(), false);
    }
    let (decoded, _, had_errors) = encoding_rs::EUC_KR.decode(bytes);
    if !had_errors {
        return (decoded.into_owned(), true);
    }
    (String::from_utf8_lossy(bytes).into_owned(), false)
}

impl OpenCADStudio {
    fn run_pdf_csv_export(&mut self, i: usize, arg: &str) -> Task<Message> {
        let path = unquote_arg(arg);
        if path.is_empty() {
            #[cfg(not(target_arch = "wasm32"))]
            {
                return Task::perform(
                    async {
                        let handle = crate::sys::FileDialog::new()
                            .set_title("Export PDF/CAD Review CSV")
                            .set_file_name("drawing_review.csv")
                            .add_filter("CSV (*.csv)", &["csv"])
                            .save_file()
                            .await?;
                        Some(crate::sys::handle_path(&handle))
                    },
                    |picked| match picked {
                        Some(path) => Message::Command(format!(
                            "PDFCSVEXPORT \"{}\"",
                            path.display()
                        )),
                        None => Message::Noop,
                    },
                );
            }
            #[cfg(target_arch = "wasm32")]
            {
                self.command_line.push_output(
                    "Usage: PDFCSVEXPORT <output.csv> (local file export is available in the desktop app)",
                );
                return Task::none();
            }
        }
        let handles: Vec<document::Handle> = self.tabs[i].scene.selected_handles_in_order();
        let (csv, rows) = pdf_csv::export_entities_csv_with_count(
            &self.tabs[i].scene.session.document,
            &handles,
            &HashMap::new(),
        );
        #[cfg(not(target_arch = "wasm32"))]
        match std::fs::write(&path, csv.as_bytes()) {
            Ok(()) => {
                self.command_line.push_output(&format!(
                    "PDFCSVEXPORT: wrote {rows} row(s) (UTF-8 BOM) to {path}"
                ));
            }
            Err(e) => {
                self.command_line
                    .push_error(&format!("PDFCSVEXPORT: failed to write {path}: {e}"));
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (csv, rows);
            self.command_line
                .push_error("PDFCSVEXPORT: writing local paths is unavailable on web.");
        }
        Task::none()
    }

    fn run_pdf_csv_import(&mut self, i: usize, arg: &str) -> Task<Message> {
        let path = unquote_arg(arg);
        if path.is_empty() {
            #[cfg(not(target_arch = "wasm32"))]
            {
                return Task::perform(
                    async {
                        let handle = crate::sys::FileDialog::new()
                            .set_title("Import PDF/CAD Review CSV")
                            .add_filter("CSV (*.csv)", &["csv"])
                            .pick_file()
                            .await?;
                        Some(crate::sys::handle_path(&handle))
                    },
                    |picked| match picked {
                        Some(path) => Message::Command(format!(
                            "PDFCSVIMPORT \"{}\"",
                            path.display()
                        )),
                        None => Message::Noop,
                    },
                );
            }
            #[cfg(target_arch = "wasm32")]
            {
                self.command_line.push_output(
                    "Usage: PDFCSVIMPORT <overrides.csv> (local file import is available in the desktop app)",
                );
                return Task::none();
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (i, path);
            self.command_line
                .push_error("PDFCSVIMPORT: reading local paths is unavailable on web.");
            return Task::none();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let bytes = match std::fs::read(&path) {
                Ok(b) => b,
                Err(e) => {
                    self.command_line
                        .push_error(&format!("PDFCSVIMPORT: failed to read {path}: {e}"));
                    return Task::none();
                }
            };
            self.apply_pdf_csv_bytes(i, &bytes);
            Task::none()
        }
    }

    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn apply_pdf_csv_bytes(&mut self, i: usize, bytes: &[u8]) {
        let (text, used_cp949) = decode_csv_bytes(bytes);
        let rows = match pdf_csv::parse_csv_rows(&text) {
            Ok(r) => r,
            Err(errors) => {
                for err in errors.iter().take(10) {
                    self.command_line
                        .push_error(&format!("PDFCSVIMPORT: {err}"));
                }
                if errors.len() > 10 {
                    self.command_line.push_error(&format!(
                        "PDFCSVIMPORT: ... and {} more error(s). No changes applied.",
                        errors.len() - 10
                    ));
                }
                return;
            }
        };
        if rows.is_empty() {
            self.command_line
                .push_info("PDFCSVIMPORT: CSV contains no data rows.");
            return;
        }

        let current_layer = {
            let header = &self.tabs[i].scene.session.document.header;
            if header.current_layer_name.is_empty() {
                self.tabs[i].active_layer.clone()
            } else {
                header.current_layer_name.clone()
            }
        };
        let mut ops = match pdf_csv::plan_csv_ops(
            &self.tabs[i].scene.session.document,
            &rows,
            &current_layer,
        ) {
            Ok(ops) => ops,
            Err(errors) => {
                for err in errors.iter().take(10) {
                    self.command_line
                        .push_error(&format!("PDFCSVIMPORT: {err}"));
                }
                if errors.len() > 10 {
                    self.command_line.push_error(&format!(
                        "PDFCSVIMPORT: ... and {} more error(s). No changes applied.",
                        errors.len() - 10
                    ));
                }
                return;
            }
        };

        // What is on a locked layer or read-only stays as it is.
        let scene = &self.tabs[i].scene;
        let fixed = |h: document::Handle| {
            scene.is_layer_locked(h)
                || scene.native_edit_disabled(h)
                || scene.session.is_reference_only(h)
        };
        let planned = ops.len();
        ops.retain(|op| match op {
            pdf_csv::PlannedCsvOp::Delete(h) | pdf_csv::PlannedCsvOp::Replace(h, ..) => !fixed(*h),
            pdf_csv::PlannedCsvOp::Edit(entity, _) => !fixed(entity.common().handle),
            pdf_csv::PlannedCsvOp::Keep | pdf_csv::PlannedCsvOp::Add(..) => true,
        });
        let refused = planned - ops.len();
        if refused > 0 {
            self.command_line.push_info(&format!(
                "PDFCSVIMPORT: {refused} object(s) are on a locked layer or read-only and stay as they are."
            ));
        }

        let enc = if used_cp949 { "CP949/EUC-KR" } else { "UTF-8" };
        if ops.iter().all(|op| matches!(op, pdf_csv::PlannedCsvOp::Keep)) {
            self.command_line.push_output(&format!(
                "PDFCSVIMPORT ({enc}): 0 updated, 0 added, 0 deleted, {} kept (no changes).",
                ops.len()
            ));
            return;
        }

        self.push_undo_snapshot(i, "PDFCSVIMPORT");
        let scene = &mut self.tabs[i].scene;
        let mut erase: Vec<document::Handle> = Vec::new();
        let mut edits: Vec<document::EntityType> = Vec::new();
        let mut report = pdf_csv::CsvApplyReport::default();
        for op in ops {
            match op {
                pdf_csv::PlannedCsvOp::Keep => report.kept += 1,
                pdf_csv::PlannedCsvOp::Delete(h) => {
                    erase.push(h);
                    report.deleted += 1;
                }
                pdf_csv::PlannedCsvOp::Edit(entity, hangul) => {
                    if hangul {
                        pdf_csv::ensure_korean_style(&mut scene.session.document);
                    }
                    edits.push(entity);
                }
                pdf_csv::PlannedCsvOp::Replace(old_h, entity, hangul) => {
                    let layer_name = entity.common().layer.clone();
                    if !scene.session.document.layers.contains(&layer_name) {
                        let mut layer = document::tables::Layer::new(layer_name.as_str());
                        layer.handle = scene.session.document.allocate_handle();
                        layer.color = document::types::Color::Index(7);
                        let _ = scene.session.document.layers.add(layer);
                    }
                    if hangul {
                        pdf_csv::ensure_korean_style(&mut scene.session.document);
                    }
                    erase.push(old_h);
                    scene.add_entity(entity);
                    report.updated += 1;
                }
                pdf_csv::PlannedCsvOp::Add(entity, hangul) => {
                    let layer_name = entity.common().layer.clone();
                    if !scene.session.document.layers.contains(&layer_name) {
                        let mut layer = document::tables::Layer::new(layer_name.as_str());
                        layer.handle = scene.session.document.allocate_handle();
                        layer.color = document::types::Color::Index(7);
                        let _ = scene.session.document.layers.add(layer);
                    }
                    if hangul {
                        pdf_csv::ensure_korean_style(&mut scene.session.document);
                    }
                    scene.add_entity(entity);
                    report.added += 1;
                }
            }
        }
        if !erase.is_empty() {
            erase.sort();
            erase.dedup();
            scene.erase_entities(&erase);
        }
        report.updated += scene.update_entities(edits);
        self.tabs[i].dirty = true;
        self.refresh_properties();

        self.command_line.push_output(&format!(
            "PDFCSVIMPORT ({enc}): {} updated, {} added, {} deleted, {} kept.",
            report.updated, report.added, report.deleted, report.kept
        ));
    }
}

fn matches_pdf_csv_with_arg(cmd: &str) -> bool {
    let trimmed = cmd.trim();
    let Some((verb, rest)) = trimmed.split_once(char::is_whitespace) else {
        return false;
    };
    !rest.trim().is_empty()
        && (verb.eq_ignore_ascii_case("PDFCSVEXPORT") || verb.eq_ignore_ascii_case("PDFCSVIMPORT"))
}

fn start_pdf_csv(
    app: &mut OpenCADStudio,
    command_text: &str,
    i: usize,
) -> Option<Task<Message>> {
    let trimmed = command_text.trim();
    let (cmd, rest) = match trimmed.split_once(char::is_whitespace) {
        Some((c, r)) => (c, r.trim()),
        None => (trimmed, ""),
    };
    let upper = cmd.to_ascii_uppercase();
    let task = match upper.as_str() {
        "PDFCSVEXPORT" => app.run_pdf_csv_export(i, rest),
        "PDFCSVIMPORT" => app.run_pdf_csv_import(i, rest),
        _ => return None,
    };
    let finish = app.finish_dispatch(command_text);
    Some(Task::batch([task, finish]))
}

inventory::submit!(crate::app::commands::AppCommandStart::new(
    &["PDFCSVEXPORT", "PDFCSVIMPORT"],
    start_pdf_csv
));
inventory::submit!(crate::app::commands::AppCommandMatch {
    matches: matches_pdf_csv_with_arg,
    start: start_pdf_csv,
});

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn pdf_csv_export_import_cp949_and_single_undo_work_end_to_end() {
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let i = app.active_tab;

        let mut line = document::entities::Line::new();
        line.start = document::types::Vector3::new(0.0, 0.0, 0.0);
        line.end = document::types::Vector3::new(10.0, 0.0, 0.0);
        line.common.layer = "PDF_벽체".to_string();
        let line_h = app.tabs[i].scene.add_entity(document::EntityType::Line(line));

        let dir = tempfile::tempdir().unwrap();
        let out_csv = dir.path().join("한글_검토.csv");
        let _ = app.dispatch_command(&format!("pdfcsvexport \"{}\"", out_csv.display()));
        let exported = std::fs::read_to_string(&out_csv).unwrap();
        assert!(exported.starts_with('\u{FEFF}'));
        assert!(exported.contains("PDF_벽체"));

        // Re-importing the untouched KEEP-only export must not dirty the drawing.
        app.tabs[i].dirty = false;
        let _ = app.dispatch_command(&format!("pdfcsvimport \"{}\"", out_csv.display()));
        assert!(!app.tabs[i].dirty, "KEEP-only CSV import should not dirty tab");

        // Edit as Korean Excel CP949 CSV: update LINE to SPLINE, add Hangul MTEXT.
        let edited_utf8 = format!(
            "handle,action,entity_type,layer,text,x1,y1,points,closed,height\n\
             {:X},UPDATE,SPLINE,PDF_곡선,,,\"\",0:0;5:10;10:0,false,\n\
             NEW,ADD,MTEXT,PDF_Text,\"1층 평면도\",20,30,,false,3.5\n",
            line_h.value()
        );
        let (cp949_bytes, _, had_err) = encoding_rs::EUC_KR.encode(&edited_utf8);
        assert!(!had_err);
        let in_csv = dir.path().join("cp949_overrides.csv");
        std::fs::write(&in_csv, &*cp949_bytes).unwrap();

        let _ = app.dispatch_command(&format!("pdfcsvimport \"{}\"", in_csv.display()));

        let doc = &app.tabs[i].scene.session.document;
        assert!(doc.get_entity(line_h).is_none(), "old line replaced");
        let spline = doc.entities().find_map(|e| match e {
            document::EntityType::Spline(s) => Some(s),
            _ => None,
        });
        let spline = spline.expect("SPLINE added");
        assert_eq!(spline.control_points.len(), 3);
        assert_eq!(spline.knots.len(), 3 + spline.degree as usize + 1);
        assert!(spline.flags.planar);

        let mtext = doc.entities().find_map(|e| match e {
            document::EntityType::MText(m) => Some(m),
            _ => None,
        });
        assert_eq!(mtext.expect("MTEXT added").value, "1층 평면도");
        assert!(doc.layers.contains("PDF_곡선"));
        assert!(doc.text_styles.contains("PDF Korean"));

        // Single Undo restores original line and removes both overrides.
        let _ = app.dispatch_command("U");
        let doc = &app.tabs[i].scene.session.document;
        assert!(doc.get_entity(line_h).is_some(), "single Undo restored original entity");
        assert!(doc.entities().all(|e| !matches!(e, document::EntityType::Spline(_))));
    }

    /// An app with a text in it, and the table of its drawing with the text
    /// corrected.
    fn app_with_a_corrected_table() -> (OpenCADStudio, document::EntityType, String) {
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let i = app.active_tab;
        let mut text = document::entities::Text::new();
        text.value = "명 칭".to_string();
        text.insertion_point = document::types::Vector3::new(17.0, 250.0, 0.0);
        text.height = 2.5;
        text.width_factor = 0.8;
        text.common.color = document::types::Color::Index(7);
        let scene = &mut app.tabs[i].scene;
        let handle = scene.add_entity(document::EntityType::Text(text));
        let before = scene.session.document.get_entity(handle).unwrap().clone();
        let table = pdf_csv::export_entities_csv(&scene.session.document, &[], &HashMap::new());
        let table = table.replace(",KEEP,", ",UPDATE,").replace("명 칭", "명칭");
        (app, before, table)
    }

    #[test]
    fn a_corrected_text_keeps_its_look_and_one_undo_takes_it_back() {
        let (mut app, before, table) = app_with_a_corrected_table();
        let (i, handle) = (app.active_tab, before.common().handle);
        app.apply_pdf_csv_bytes(i, table.as_bytes());
        let mut after = before.clone();
        if let document::EntityType::Text(text) = &mut after {
            text.value = "명칭".to_string();
        }
        let document = &app.tabs[i].scene.session.document;
        assert_eq!(document.get_entity(handle), Some(&after));
        assert_eq!(document.model_space_entities().count(), 1);

        let _ = app.dispatch_command("U");
        let document = &app.tabs[i].scene.session.document;
        assert_eq!(document.get_entity(handle), Some(&before));
    }

    #[test]
    fn a_text_on_a_locked_layer_stays_and_the_command_says_so() {
        let (mut app, before, table) = app_with_a_corrected_table();
        let (i, handle) = (app.active_tab, before.common().handle);
        let document = &mut app.tabs[i].scene.session.document;
        document.layers.get_mut("0").unwrap().lock();
        app.tabs[i].dirty = false;
        let line = format!(
            "handle,action,entity_type,x1,y1,x2,y2\n{:X},",
            handle.value()
        );
        // Correct it, erase it, or make another object of it.
        for table in [
            table,
            line.clone() + "DELETE,MTEXT,,,,\n",
            line + "UPDATE,LINE,0,0,1,1\n",
        ] {
            app.command_line.history.clear();
            app.apply_pdf_csv_bytes(i, table.as_bytes());
            let document = &app.tabs[i].scene.session.document;
            assert_eq!(document.get_entity(handle), Some(&before));
            assert_eq!(document.model_space_entities().count(), 1);
            let said = |text: &str| {
                app.command_line
                    .history
                    .iter()
                    .any(|h| h.text.contains(text))
            };
            assert!(said("0 updated, 0 added, 0 deleted"));
            assert!(said("1 object(s) are on a locked layer"));
            assert!(!app.tabs[i].dirty, "nothing changed");
        }
    }
}
