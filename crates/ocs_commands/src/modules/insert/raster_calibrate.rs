//! `RASTERCALIBRATE` (`CALIBRATESCALE`) — 2-point scale calibration command.
//!
//! Pick two known reference points on an imported scan, PDF underlay, or traced
//! drawing, then enter the true real-world distance (e.g. `3600` mm or `=3.6`).
//! Scales all selected entities uniformly about the first point by
//! `actual_length / measured_distance` in one single Undo step.

use document::Handle;
use glam::DVec3;

use crate::command::result::DocumentEdit;
use crate::command::{CadCommand, CmdResult, DynField, EntityTransform};
use crate::scene::model::wire_model::WireModel;
use crate::t;

enum Step {
    FirstPoint,
    SecondPoint { first: DVec3 },
    ActualLength { first: DVec3, measured: f64 },
}

pub struct RasterCalibrateCommand {
    handles: Vec<Handle>,
    wire_models: Vec<WireModel>,
    step: Step,
}

impl RasterCalibrateCommand {
    pub fn new(handles: Vec<Handle>, wire_models: Vec<WireModel>) -> Self {
        Self {
            handles,
            wire_models,
            step: Step::FirstPoint,
        }
    }

    fn commit(&self, center: DVec3, measured: f64, actual: f64) -> CmdResult {
        if !(actual.is_finite() && actual > f64::EPSILON) {
            return CmdResult::ReportError(
                t!("Calibration length must be a positive number.").into_owned(),
            );
        }
        let factor = actual / measured;
        if !(factor.is_finite() && factor > f64::EPSILON) {
            return CmdResult::ReportError(
                t!("Computed scale factor is invalid.").into_owned(),
            );
        }
        CmdResult::Edit(DocumentEdit::TransformSelected(
            self.handles.clone(),
            EntityTransform::Scale { center, factor },
        ))
    }
}

impl CadCommand for RasterCalibrateCommand {
    fn name(&self) -> &'static str {
        "RASTERCALIBRATE"
    }

    fn prompt(&self) -> String {
        match &self.step {
            Step::FirstPoint => t!(
                "RASTERCALIBRATE  Specify first calibration point  [%{count} objects]:",
                count = self.handles.len()
            )
            .into_owned(),
            Step::SecondPoint { .. } => {
                t!("RASTERCALIBRATE  Specify second calibration point:").into_owned()
            }
            Step::ActualLength { measured, .. } => {
                let d = crate::entities::prompt_values::length(*measured);
                t!(
                    "RASTERCALIBRATE  Specify actual length  [measured=%{d}]:",
                    d = d
                )
                .into_owned()
            }
        }
    }

    fn on_point(&mut self, pt: DVec3) -> CmdResult {
        match &self.step {
            Step::FirstPoint => {
                self.step = Step::SecondPoint { first: pt };
                CmdResult::NeedPoint
            }
            Step::SecondPoint { first } => {
                let first = *first;
                let measured = first.distance(pt);
                if measured <= f64::EPSILON {
                    return CmdResult::ReportError(
                        t!("Calibration points must be distinct.").into_owned(),
                    );
                }
                self.step = Step::ActualLength { first, measured };
                CmdResult::NeedPoint
            }
            Step::ActualLength { first, measured } => {
                let actual = first.distance(pt);
                self.commit(*first, *measured, actual)
            }
        }
    }

    fn on_enter(&mut self) -> CmdResult {
        CmdResult::Cancel
    }

    fn on_escape(&mut self) -> CmdResult {
        CmdResult::Cancel
    }

    fn on_text_input(&mut self, text: &str) -> Option<CmdResult> {
        let Step::ActualLength { first, measured } = &self.step else {
            return None;
        };
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Some(CmdResult::Cancel);
        }
        let parsed = crate::entities::common::parse_typed_length(trimmed).or_else(|| {
            crate::entities::entry::parse_entry(trimmed, crate::entities::entry::EntryKind::Scalar)
                .ok()
        });
        match parsed {
            Some(actual) => Some(self.commit(*first, *measured, actual)),
            None => Some(CmdResult::ReportError(
                t!("Calibration length must be a positive number.").into_owned(),
            )),
        }
    }

    fn on_preview_wires(&mut self, pt: DVec3) -> Vec<WireModel> {
        match &self.step {
            Step::SecondPoint { first } => vec![WireModel::solid_f64(
                "raster_calibrate_measure".into(),
                vec![first.to_array(), pt.to_array()],
                WireModel::CYAN,
                false,
            )],
            Step::ActualLength { first, measured } => {
                let factor = first.distance(pt) / *measured;
                if !(factor.is_finite() && factor > f64::EPSILON) {
                    return Vec::new();
                }
                let mut out: Vec<WireModel> = self
                    .wire_models
                    .iter()
                    .map(|w| w.scaled_precise(*first, factor))
                    .collect();
                out.push(WireModel::solid_f64(
                    "raster_calibrate_measure".into(),
                    vec![first.to_array(), pt.to_array()],
                    WireModel::CYAN,
                    false,
                ));
                out
            }
            Step::FirstPoint => Vec::new(),
        }
    }

    fn point_step_reads_number(&self) -> bool {
        matches!(self.step, Step::ActualLength { .. })
    }

    fn dynamic_input(&self) -> Option<&dyn crate::command::DynamicInput> {
        Some(self)
    }
}

impl crate::command::DynamicInput for RasterCalibrateCommand {
    fn dyn_field(&self) -> DynField {
        match self.step {
            Step::ActualLength { .. } => DynField::Distance,
            _ => DynField::Point,
        }
    }

    fn dyn_spec(&self) -> Option<crate::command::DynSpec> {
        use crate::command::{DynAnchor, DynFieldSpec, DynGuide, DynRole, DynSpec};
        match self.step {
            Step::SecondPoint { first } | Step::ActualLength { first, .. } => Some(DynSpec {
                anchor: DynAnchor::Point(first),
                fields: vec![DynFieldSpec::new(DynRole::Distance)],
                guide: DynGuide::Radius,
                ref_point: None,
            }),
            Step::FirstPoint => None,
        }
    }

    fn dyn_commit_as_text(&self) -> bool {
        matches!(self.step, Step::ActualLength { .. })
    }

    fn dyn_live_value(&self, cursor: DVec3) -> Option<f64> {
        match self.step {
            Step::SecondPoint { first } | Step::ActualLength { first, .. } => {
                Some(first.distance(cursor))
            }
            Step::FirstPoint => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calibrates_two_points_to_typed_actual_length() {
        let handles = vec![Handle::new(42)];
        let mut cmd = RasterCalibrateCommand::new(handles.clone(), Vec::new());

        assert!(matches!(cmd.on_point(DVec3::new(10.0, 20.0, 0.0)), CmdResult::NeedPoint));
        assert!(matches!(cmd.on_point(DVec3::new(35.0, 20.0, 0.0)), CmdResult::NeedPoint));
        // Measured = 25.0, actual = 3600.0 => factor = 144.0
        let res = cmd.on_text_input("3600").expect("consumes length");
        let CmdResult::Edit(DocumentEdit::TransformSelected(out_h, EntityTransform::Scale { center, factor })) = res else {
            panic!("expected TransformSelected Scale");
        };
        assert_eq!(out_h, handles);
        assert!((center - DVec3::new(10.0, 20.0, 0.0)).length() < 1e-9);
        assert!((factor - 144.0).abs() < 1e-9);
    }

    #[test]
    fn supports_arithmetic_entry_and_rejects_zero_or_negative() {
        let mut cmd = RasterCalibrateCommand::new(vec![Handle::new(1)], Vec::new());
        cmd.on_point(DVec3::ZERO);
        // Same second point rejected cleanly.
        assert!(matches!(cmd.on_point(DVec3::ZERO), CmdResult::ReportError(_)));
        assert!(matches!(cmd.on_point(DVec3::new(2.0, 0.0, 0.0)), CmdResult::NeedPoint));
        assert!(matches!(cmd.on_text_input("-5"), Some(CmdResult::ReportError(_))));

        let res = cmd.on_text_input("=100/2").expect("arithmetic parses");
        let CmdResult::Edit(DocumentEdit::TransformSelected(_, EntityTransform::Scale { factor, .. })) = res else {
            panic!("expected Scale");
        };
        assert!((factor - 25.0).abs() < 1e-9);
    }
}
