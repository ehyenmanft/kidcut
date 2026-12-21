use crate::dto::CameraStyleDto;

/// Builds the FFmpeg filter chain applied to the webcam stream before PiP overlay.
/// Mirrors KidCut's `CameraStyle` (mirror, size, color filters, and optional circle alpha mask).
pub fn build_webcam_filter(style: &CameraStyleDto, base_screen_height: u32) -> (String, u32) {
    let pct = style.size_percent.clamp(30, 100) as f64 / 100.0;
    let mut cam_h = ((base_screen_height as f64 * 0.28 * pct).round() as u32).max(120);
    if cam_h % 2 != 0 {
        cam_h += 1;
    }

    let mut parts: Vec<String> = Vec::new();
    parts.push(format!("scale=-2:{}:flags=bicubic", cam_h));

    if style.mirror {
        parts.push("hflip".to_string());
    }

    match style.filter.as_str() {
        "bw" => parts.push("hue=s=0".to_string()),
        "sepia" => parts.push(
            "colorchannelmixer=.393:.769:.189:0:.349:.686:.168:0:.272:.534:.131:0".to_string(),
        ),
        "vintage" => parts.push("curves=vintage,eq=saturation=0.85".to_string()),
        "pixel" => parts.push(format!(
            "scale=iw/6:ih/6:flags=neighbor,scale=-2:{}:flags=neighbor",
            cam_h
        )),
        "cyber" => parts.push("eq=contrast=1.2:saturation=1.4,hue=h=15".to_string()),
        "warm" => parts.push("colorbalance=rs=0.1:gs=0.04:bs=-0.08".to_string()),
        "cool" => parts.push("colorbalance=rs=-0.08:gs=0.02:bs=0.12".to_string()),
        _ => {}
    }

    if style.shape == "circle" {
        parts.push("format=rgba".to_string());
        parts.push(
            "geq=r='r(X,Y)':g='g(X,Y)':b='b(X,Y)':a='if(lte(hypot(X-W/2,Y-H/2),min(W,H)/2),255,0)'"
                .to_string(),
        );
    }

    (parts.join(","), cam_h)
}

/// Computes FFmpeg `overlay=x:y` expression for the webcam bubble from normalized style position.
pub fn overlay_position_expr(style: &CameraStyleDto) -> String {
    let px = style.pos_x.clamp(0.0, 1.0);
    let py = style.pos_y.clamp(0.0, 1.0);
    format!(
        "x='max(0,min(main_w-overlay_w,main_w*{:.3}-overlay_w/2))':y='max(0,min(main_h-overlay_h,main_h*{:.3}-overlay_h/2))'",
        px, py
    )
}
