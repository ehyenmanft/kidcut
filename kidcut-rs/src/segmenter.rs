use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::dto::CameraStyleDto;

pub const CAMERA_SHAPES: &[&str] = &[
    "circle", "rounded", "square", "hexagon", "octagon",
    "diamond", "star", "heart", "blob", "pill",
];

pub const CAMERA_BORDERS: &[&str] = &[
    "none", "solid", "double", "neon", "brush", "dashed",
];

pub const CAMERA_FILTERS: &[&str] = &[
    "none", "bw", "sepia", "vintage", "pixel", "cyber", "warm", "cool",
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmenterStatus {
    pub available: bool,
    pub model_path: String,
    pub runtime_dll_path: String,
    pub model_exists: bool,
    pub runtime_exists: bool,
}

/// Checks presence of the bundled MediaPipe Selfie Segmentation ONNX model and runtime DLL.
pub fn inspect_segmenter(base_dir: &Path) -> SegmenterStatus {
    let runtime_dir = base_dir.join("runtime");
    let model = runtime_dir.join("selfie_segmentation.onnx");
    let dll = runtime_dir.join("onnxruntime.dll");
    let model_exists = model.is_file();
    let runtime_exists = dll.is_file();

    SegmenterStatus {
        available: model_exists && runtime_exists,
        model_path: path_str(&model),
        runtime_dll_path: path_str(&dll),
        model_exists,
        runtime_exists,
    }
}

/// Validates and clamps a `CameraStyleDto` against KidCut's supported values.
pub fn normalize_camera_style(mut style: CameraStyleDto) -> CameraStyleDto {
    if !CAMERA_SHAPES.contains(&style.shape.as_str()) {
        style.shape = "circle".to_string();
    }
    if !CAMERA_BORDERS.contains(&style.border.as_str()) {
        style.border = "solid".to_string();
    }
    if !CAMERA_FILTERS.contains(&style.filter.as_str()) {
        style.filter = "none".to_string();
    }
    style.pos_x = style.pos_x.clamp(0.0, 1.0);
    style.pos_y = style.pos_y.clamp(0.0, 1.0);
    style.size_percent = style.size_percent.clamp(30, 100);
    if style.colors.is_empty() {
        style.colors = vec!["#F72585".into(), "#7209B7".into(), "#3A0CA3".into()];
    }
    style
}

fn path_str(p: &PathBuf) -> String {
    p.display().to_string()
}
