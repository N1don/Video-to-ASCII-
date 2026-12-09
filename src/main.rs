//! vid2ascii: play a video as ASCII art in a native window.
//!
//! Requires `ffmpeg` and `ffprobe` on your PATH (used only for decoding).
//!
//! Usage:
//!   vid2ascii <video> [--width N] [--scale N] [--fps N] [--color] [--invert]
//!                     [--enhance] [--chars " .:-=+*#%@"]
//!
//! Keys: Space = pause/resume, Esc = quit. The window is resizable.
 
use font8x8::legacy::BASIC_LEGACY;
use minifb::{Key, KeyRepeat, ScaleMode, Window, WindowOptions};
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};
 
struct Opts {
    input: String,
    width: usize,  // columns of characters
    scale: usize,  // pixel multiplier for each glyph pixel (cell = 8 * scale)
    fps: Option<f64>,
    color: bool,
    invert: bool,
    enhance: bool,
    ramp: Vec<u8>, // ASCII bytes, dark -> light
}
 
const USAGE: &str = "usage: vid2ascii <video> [--width N] [--scale N] [--fps N] \
[--color] [--invert] [--enhance] [--chars \" .:-=+*#%@\"]";
 
fn parse_args() -> Result<Opts, String> {
    let mut args = std::env::args().skip(1);
    let mut input = None;
    let mut width = 160usize;
    let mut scale = 1usize;
    let mut fps = None;
    let mut color = false;
    let mut invert = false;
    let mut enhance = false;
    let mut ramp: Vec<u8> = b" .:-=+*#%@".to_vec();
 
    while let Some(a) = args.next() {
        match a.as_str() {
            "--width" | "-w" => {
                width = args.next().and_then(|v| v.parse().ok()).ok_or("--width needs a number")?;
            }
            "--scale" | "-s" => {
                scale = args.next().and_then(|v| v.parse().ok()).ok_or("--scale needs a number")?;
            }
            "--fps" | "-f" => {
                fps = Some(args.next().and_then(|v| v.parse().ok()).ok_or("--fps needs a number")?);
            }
            "--chars" | "-c" => {
                let s = args.next().ok_or("--chars needs a string")?;
                // The built-in font only has ASCII glyphs.
                ramp = s.bytes().filter(|b| b.is_ascii() && !b.is_ascii_control()).collect();
                if ramp.len() < 2 {
                    return Err("--chars needs at least 2 ASCII characters".into());
                }
            }
            "--color" => color = true,
            "--invert" => invert = true,
            "--enhance" => enhance = true,
            "--help" | "-h" => return Err(String::new()),
            _ if input.is_none() => input = Some(a),
            _ => return Err(format!("unexpected argument: {a}")),
        }
    }
 
    Ok(Opts {
        input: input.ok_or("missing input video")?,
        width: width.max(1),
        scale: scale.max(1),
        fps,
        color,
        invert,
        enhance,
        ramp,
    })
}
 
/// Returns (width, height, fps) of the first video stream.
fn probe(path: &str) -> Result<(usize, usize, f64), String> {
    let out = Command::new("ffprobe")
        .args([
            "-v", "error",
            "-select_streams", "v:0",
            "-show_entries", "stream=width,height,r_frame_rate",
            "-of", "csv=p=0",
            path,
        ])
        .output()
        .map_err(|e| format!("failed to run ffprobe (is it installed?): {e}"))?;
 
    if !out.status.success() {
        return Err(format!("ffprobe error: {}", String::from_utf8_lossy(&out.stderr)));
    }
 
    let text = String::from_utf8_lossy(&out.stdout);
    let parts: Vec<&str> = text.trim().split(',').collect();
    if parts.len() < 3 {
        return Err(format!("unexpected ffprobe output: {text:?}"));
    }
 
    let w = parts[0].parse().map_err(|_| "bad width")?;
    let h = parts[1].parse().map_err(|_| "bad height")?;
    let fps = match parts[2].split_once('/') {
        Some((n, d)) => {
            let n: f64 = n.parse().map_err(|_| "bad fps")?;
            let d: f64 = d.parse().map_err(|_| "bad fps")?;
            if d == 0.0 { 30.0 } else { n / d }
        }
        None => parts[2].parse().map_err(|_| "bad fps")?,
    };
    Ok((w, h, fps))
}
 
/// Draws one frame of characters into the pixel buffer using the 8x8 bitmap font.
#[allow(clippy::too_many_arguments)]
fn render(
    buf: &mut [u32],
    frame: &[u8],
    cols: usize,
    rows: usize,
    scale: usize,
    color: bool,
    invert: bool,
    ramp: &[u8],
) {
    let cell = 8 * scale;
    let stride = cols * cell;
    let last = ramp.len() - 1;
    let ch = if color { 3 } else { 1 };
 
    buf.fill(0);
 
    for cy in 0..rows {
        for cx in 0..cols {
            let i = (cy * cols + cx) * ch;
            let (r, g, b) = if color {
                (frame[i] as u32, frame[i + 1] as u32, frame[i + 2] as u32)
            } else {
                let l = frame[i] as u32;
                (l, l, l)
            };
 
            let lum = (r * 299 + g * 587 + b * 114) / 1000;
            let l = (if invert { 255 - lum } else { lum }) as usize;
            let c = ramp[l * last / 255];
            if c == b' ' {
                continue;
            }
 
            let glyph = &BASIC_LEGACY[c as usize];
            let rgb = if color { (r << 16) | (g << 8) | b } else { 0x00FF_FFFF };
 
            for (gy, &bits) in glyph.iter().enumerate() {
                if bits == 0 {
                    continue;
                }
                for gx in 0..8 {
                    // In font8x8 the least significant bit is the leftmost pixel.
                    if (bits >> gx) & 1 == 0 {
                        continue;
                    }
                    let px = cx * cell + gx * scale;
                    let py = cy * cell + gy * scale;
                    for sy in 0..scale {
                        let o = (py + sy) * stride + px;
                        buf[o..o + scale].fill(rgb);
                    }
                }
            }
        }
    }
}
 
fn run(opts: Opts) -> Result<(), String> {
    let (vw, vh, native_fps) = probe(&opts.input)?;
    let fps = opts.fps.unwrap_or(native_fps).max(1.0);
 
    // Glyphs in the window are square, so no 0.5 aspect correction is needed.
    let cols = opts.width;
    let rows = ((cols as f64 * vh as f64 / vw as f64).round() as usize).max(1);
 
    let channels = if opts.color { 3 } else { 1 };
    let pix_fmt = if opts.color { "rgb24" } else { "gray" };
    let frame_len = cols * rows * channels;
 
    let mut filter = format!("scale={cols}:{rows}:flags=area");
    if opts.enhance {
        filter.push_str(",eq=contrast=1.4:gamma=0.8:brightness=0.03,unsharp=5:5:1.0");
    }
 
    let mut child = Command::new("ffmpeg")
        .args(["-v", "error", "-i", &opts.input, "-an"])
        .args(["-vf", &filter])
        .args(["-r", &format!("{fps}")])
        .args(["-f", "rawvideo", "-pix_fmt", pix_fmt, "-"])
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("failed to run ffmpeg (is it installed?): {e}"))?;
 
    let mut pipe = child.stdout.take().ok_or("could not capture ffmpeg output")?;
 
    // Decoder thread: reads raw frames and hands them to the UI loop.
    let (tx, rx) = mpsc::sync_channel::<Vec<u8>>(3);
    thread::spawn(move || loop {
        let mut frame = vec![0u8; frame_len];
        if pipe.read_exact(&mut frame).is_err() {
            break; // EOF or error
        }
        if tx.send(frame).is_err() {
            break; // window closed
        }
    });
 
    let cell = 8 * opts.scale;
    let (w, h) = (cols * cell, rows * cell);
 
    let mut window = Window::new(
        "vid2ascii  [Space: pause | Esc: quit]",
        w,
        h,
        WindowOptions {
            // Fixed-size window: avoids minifb's scaling code path.
            resize: false,
            scale_mode: ScaleMode::UpperLeft,
            ..WindowOptions::default()
        },
    )
    .map_err(|e| format!("failed to create window: {e}"))?;
 
    let mut buf = vec![0u32; w * h];
    let frame_dur = Duration::from_secs_f64(1.0 / fps);
    let mut next = Instant::now();
    let mut paused = false;
    let mut ended = false;
 
    while window.is_open() && !window.is_key_down(Key::Escape) {
        if window.is_key_pressed(Key::Space, KeyRepeat::No) {
            paused = !paused;
            next = Instant::now();
        }
 
        if paused || ended {
            window.update_with_buffer(&buf, w, h).map_err(|e| e.to_string())?;
            sleep(Duration::from_millis(16));
            continue;
        }
 
        let now = Instant::now();
        if next > now {
            sleep(next - now);
        }
 
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(frame) => {
                render(
                    &mut buf, &frame, cols, rows, opts.scale, opts.color, opts.invert, &opts.ramp,
                );
                next += frame_dur;
                let now = Instant::now();
                if next < now {
                    next = now; // we fell behind; don't try to burst-catch-up
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => ended = true,
        }
 
        window.update_with_buffer(&buf, w, h).map_err(|e| e.to_string())?;
    }
 
    let _ = child.kill();
    let _ = child.wait();
    Ok(())
}
 
fn main() {
    let opts = match parse_args() {
        Ok(o) => o,
        Err(msg) => {
            if !msg.is_empty() {
                eprintln!("error: {msg}\n");
            }
            eprintln!("{USAGE}");
            std::process::exit(if msg.is_empty() { 0 } else { 2 });
        }
    };
 
    if let Err(e) = run(opts) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
 