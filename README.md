# ░▒▓ VIDEO TO ASCII ▓▒░

<p align="center">
  **Turn videos into moving ASCII art.**
  <br>
  A lightweight video-to-ASCII player written in Rust.
  <br><br>
  <img src="https://img.shields.io/badge/Rust-2021-orange?style=flat-square&logo=rust" />
  <img src="https://img.shields.io/badge/Platform-Linux-blue?style=flat-square&logo=linux" />
  <img src="https://img.shields.io/badge/Status-In%20Development-yellow?style=flat-square" />
</p>

---

## ✧ What is this?

**Video-to-ASCII** is a small Rust application that transforms video into animated ASCII art.

Instead of displaying ordinary pixels, it converts frames into characters and renders them in a window in real time.

The project focuses on simplicity, performance, and customizable output.

## Features

- **Real-time rendering** — convert and display video frames as ASCII.
- **Custom character sets** — choose which characters represent image brightness.
- **Adjustable output** — control rendering width and character scale.
- **Color mode** — preserve color in ASCII output.
- **Image enhancement** — improve visual contrast.
- **Invert mode** — reverse brightness mapping.
- **Playback controls** — pause, resume, and quit using your keyboard.

## Preview

<img width="1275" height="714" alt="image" src="https://github.com/user-attachments/assets/3642dccf-82ab-407e-991e-bedb7cc11b6f" />


<p align="center">
  <!-- Replace this with your own preview -->
  <i>Video frames transformed into animated ASCII characters.</i>
</p>

## Requirements

Make sure you have the following installed:

- [Rust](https://www.rust-lang.org/tools/install) and Cargo
- [FFmpeg](https://ffmpeg.org/) — video decoding
- FFprobe — video metadata

On Arch Linux:

```bash
sudo pacman -S rust ffmpeg
```

## Installation

Clone the repository:

```bash
git clone https://github.com/N1don/Video-to-ASCII-.git
cd Video-to-ASCII-
```

Build the project:

```bash
cargo build --release
```

Run it:

```bash
cargo run --release -- path/to/video.mp4
```

Or execute the compiled binary:

```bash
./target/release/vid2ascii path/to/video.mp4
```

## Usage

```bash
vid2ascii [OPTIONS] <VIDEO>
```

### Options

| Option | Description |
|:--|:--|
| `--width` | Set the ASCII output width |
| `--scale` | Adjust character size |
| `--fps` | Set playback frame rate |
| `--color` | Enable colored output |
| `--invert` | Invert brightness mapping |
| `--enhance` | Enhance image contrast |
| `--chars` | Define a custom character set |

### Keyboard controls

| Key | Action |
|:--:|:--|
| `Space` | Pause / Resume |
| `Esc` | Quit |

## Built With

| Technology | Purpose |
|:--|:--|
| [Rust](https://www.rust-lang.org/) | Core application |
| [FFmpeg](https://ffmpeg.org/) | Video decoding |
| [minifb](https://crates.io/crates/minifb) | Window creation and rendering |
| [font8x8](https://crates.io/crates/font8x8) | Bitmap character rendering |

## Project Structure

```text
Video-to-ASCII-/
├── src/
│   └── main.rs
├── Cargo.toml
├── Cargo.lock
├── .gitignore
└── README.md
```

## Roadmap

- [x] Basic video-to-ASCII conversion
- [x] Real-time playback window
- [x] Customizable character rendering
- [x] Playback controls
- [ ] Improved rendering performance
- [ ] More visual customization options
- [ ] Better cross-platform support

## Contributing

Suggestions, bug reports, and contributions are welcome.

1. Fork the repository.
2. Create a new branch.
3. Make your changes.
4. Submit a pull request.

## License

<p align="center">
  **Made with Rust and a little bit of ASCII magic.**
  <br>
  <a href="https://github.com/N1don">N1don</a>
</p>
