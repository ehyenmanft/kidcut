use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineExportDto {
    #[serde(default = "default_resolution")]
    pub resolution: String,
    #[serde(default = "default_ratio")]
    pub ratio: String,
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default = "default_fps")]
    pub fps: u32,
    #[serde(default = "default_duration")]
    pub duration: f64,
    #[serde(default)]
    pub clips: Vec<ClipExportDto>,
    #[serde(default)]
    pub audio_tracks: Vec<AudioTrackExportDto>,
    #[serde(default)]
    pub overlay_image_path: Option<String>,
}

fn default_resolution() -> String { "1080".to_string() }
fn default_ratio() -> String { "16:9".to_string() }
fn default_format() -> String { "mp4".to_string() }
fn default_fps() -> u32 { 30 }
fn default_duration() -> f64 { 5.0 }
fn default_one() -> f64 { 1.0 }
fn default_half() -> f64 { 0.5 }
fn default_track_order() -> i32 { 1 }

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipExportDto {
    #[serde(default, rename = "type")]
    pub clip_type: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub start: f64,
    #[serde(default)]
    pub duration: f64,
    #[serde(default)]
    pub trim_in: f64,
    #[serde(default = "default_one")]
    pub speed: f64,
    #[serde(default = "default_one")]
    pub volume: f64,
    #[serde(default)]
    pub pixelate: bool,
    #[serde(default)]
    pub scanlines: bool,
    #[serde(default)]
    pub monochrome: bool,
    #[serde(default)]
    pub brightness: f64,
    #[serde(default)]
    pub contrast: f64,

    // Multi-track, scale, and canvas layout properties
    #[serde(default = "default_one")]
    pub scale: f64,
    #[serde(default = "default_half")]
    pub pos_x: f64,
    #[serde(default = "default_half")]
    pub pos_y: f64,
    #[serde(default)]
    pub render_width: i32,
    #[serde(default)]
    pub render_height: i32,
    #[serde(default)]
    pub offset_x: i32,
    #[serde(default)]
    pub offset_y: i32,
    #[serde(default)]
    pub rotation: f64,
    #[serde(default = "default_one")]
    pub opacity: f64,
    #[serde(default = "default_track_order")]
    pub track_order: i32,
}

impl Default for ClipExportDto {
    fn default() -> Self {
        Self {
            clip_type: None,
            path: None,
            start: 0.0,
            duration: 0.0,
            trim_in: 0.0,
            speed: 1.0,
            volume: 1.0,
            pixelate: false,
            scanlines: false,
            monochrome: false,
            brightness: 0.0,
            contrast: 0.0,
            scale: 1.0,
            pos_x: 0.5,
            pos_y: 0.5,
            render_width: 0,
            render_height: 0,
            offset_x: 0,
            offset_y: 0,
            rotation: 0.0,
            opacity: 1.0,
            track_order: 1,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AudioTrackExportDto {
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub start: f64,
    #[serde(default)]
    pub duration: f64,
    #[serde(default)]
    pub trim_in: f64,
    #[serde(default = "default_one")]
    pub speed: f64,
    #[serde(default = "default_one")]
    pub volume: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamStartRequestDto {
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    #[serde(default = "default_fps")]
    pub fps: u32,
    #[serde(default)]
    pub total_frames: u64,
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default)]
    pub audio_path: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExportStatusDto {
    pub is_running: bool,
    pub is_finished: bool,
    pub is_error: bool,
    pub current_frame: u64,
    pub total_frames: u64,
    pub percent: u32,
    pub fps: f64,
    pub speed: String,
    pub ram_mb: u64,
    pub output_path: Option<String>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertRequestDto {
    pub path: String,
    pub format: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CameraStyleDto {
    #[serde(rename = "Shape", default = "default_shape")]
    pub shape: String,
    #[serde(rename = "Border", default = "default_border")]
    pub border: String,
    #[serde(rename = "Filter", default = "default_filter")]
    pub filter: String,
    #[serde(rename = "Colors", default = "default_colors")]
    pub colors: Vec<String>,
    #[serde(rename = "Background", default = "default_bg")]
    pub background: String,
    #[serde(rename = "Mirror", default)]
    pub mirror: bool,
    #[serde(rename = "PosX", default = "default_pos")]
    pub pos_x: f64,
    #[serde(rename = "PosY", default = "default_pos")]
    pub pos_y: f64,
    #[serde(rename = "SizePercent", default = "default_size_pct")]
    pub size_percent: u32,
    #[serde(rename = "IsWide", default)]
    pub is_wide: bool,
    #[serde(rename = "BorderWidth", default = "default_border_width")]
    pub border_width: u32,
    #[serde(rename = "CornerRadius", default = "default_corner_radius")]
    pub corner_radius: u32,
    #[serde(rename = "Angle", default)]
    pub angle: f64,
    #[serde(rename = "Brightness", default = "default_hundred")]
    pub brightness: u32,
    #[serde(rename = "Contrast", default = "default_hundred")]
    pub contrast: u32,
    #[serde(rename = "UseBackground", default)]
    pub use_background: bool,
}

fn default_shape() -> String { "circle".to_string() }
fn default_border() -> String { "solid".to_string() }
fn default_filter() -> String { "none".to_string() }
fn default_colors() -> Vec<String> { vec!["#F72585".into(), "#7209B7".into(), "#3A0CA3".into()] }
fn default_bg() -> String { "none".to_string() }
fn default_pos() -> f64 { 0.7 }
fn default_size_pct() -> u32 { 40 }
fn default_border_width() -> u32 { 4 }
fn default_corner_radius() -> u32 { 18 }
fn default_hundred() -> u32 { 100 }

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TakeManifestDto {
    pub stamp: String,
    pub fps: u32,
    pub segments: Vec<String>,
    pub segment_starts: Vec<f64>,
    pub sys_wav: Option<String>,
    pub mic_wav: Option<String>,
    pub enhance_voice: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingItemDto {
    pub name: String,
    pub file_path: String,
    pub size_mb: f64,
    pub modified: String,
}
