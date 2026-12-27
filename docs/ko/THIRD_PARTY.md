# 서드파티 코드 고지 (Third-party code)

## ecw2tiff (MIT)

네이티브 ECW 이미지 부착 기능은 [ecw2tiff](https://github.com/itamarwe/ecw2tiff)의 Rust 디코더를 사용합니다.
고정(pin)된 리비전에서 해당 프로젝트의 [라이선스](https://github.com/itamarwe/ecw2tiff/blob/20aab5cb82c010cf23fbdd37fece1a4c97bd3b9b/LICENSE)와 [출처 성명서(provenance statement)](https://github.com/itamarwe/ecw2tiff/blob/20aab5cb82c010cf23fbdd37fece1a4c97bd3b9b/PROVENANCE.md)를 확인할 수 있습니다.

## solidcore (Apache-2.0)

[solidcore](https://github.com/tangency-labs/solidcore)는 NVIDIA의 USD BRep SMLib 및 SM_API를 Rust로 포팅한 라이브러리입니다(Copyright (c) 2020-2026 NVIDIA CORPORATION & AFFILIATES, Apache-2.0).

- 벤더링(vendoring)된 크레이트 `crates/step-export` 및 `crates/solidcore-record`(Part 21 파서, STEP 기하 및 단위 리더, 중립 B-rep 모델 및 ISO 10303-21 라이터)에는 원본 `LICENSE` 및 `NOTICE`가 함께 포함되어 있습니다. 복사된 파일과 OpenCADStudio에서 수정한 내역은 [`crates/step-export/VENDORED.md`](../../crates/step-export/VENDORED.md)에 정리되어 있습니다.
- `src/io/step_import.rs`: `SURFACE_OF_REVOLUTION`, `SURFACE_OF_LINEAR_EXTRUSION`, `OFFSET_SURFACE`, `RECTANGULAR_TRIMMED_SURFACE`, 베지어(Bezier)·균일(uniform)·준균일(quasi-uniform) B-스플라인(암시적 매듭 벡터 포함), `PARABOLA`, `HYPERBOLA`, `PCURVE`, `POLY_LOOP`/`FACETED_BREP`, `VERTEX_LOOP` 및 불확도 단위 리더는 solidcore의 `solidcore-record/src/step/read.rs`와 `units.rs`를 따릅니다. 리더의 상한(caps)은 `p21.rs`를, 시드 기반 패닉 퍼징 테스트는 `solidcore-step/tests/panic_fuzz.rs`를 따릅니다.
- `src/io/step.rs`: 커널 바디를 STEP 모델로 변환하는 어댑터는 solidcore의 `step-export/src/brep_to_model.rs`를 따릅니다.
- `tests/fixtures/step/solidcore/*.step`: `crates/solidcore-step/tests/fixtures/`의 STEP 픽스처를 수정 없이 그대로 포함합니다.
- `examples/step_eval.rs`: Solidcore의 `bench/step/run.py`가 읽는 `eval FILE --json-out OUT` 형식을 출력하며, Solidcore 코드는 복사되지 않았습니다.

## Open BIM Suite (LGPL-3.0-or-later)

[Open BIM Suite](https://github.com/OpenAEC-Foundation/open-bim-suite) v2026.46.5의 `src/drawing.rs`: `src/ifc_plan/section.rs`(현 `crates/ocs_ifc`)의 평면도 단면 분할 로직은 해당 코드를 기반으로 작성되었으며, LGPL-3.0 제2조(b)항에 따라 GPL-3.0 라이선스로 배포됩니다.
