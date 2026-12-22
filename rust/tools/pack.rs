//! Copies the files of the game to a folder, for the players: `cargo run --example pack -- FOLDER`.
//!
//! With `--shrink`, images are reduced to 256 colors each, which divides their size by about
//! three. This is meant for the web version, where players wait for the download.

use std::error::Error;
use std::path::Path;
use std::{env, fs};

use dino_odyssey::files::all_files;

fn main() -> Result<(), Box<dyn Error>> {
    let (options, folders): (Vec<_>, Vec<_>) = env::args().skip(1).partition(|arg| arg.starts_with("--"));
    let [folder] = folders.as_slice() else {
        return Err("usage: pack [--shrink] FOLDER".into());
    };
    let shrink = options.iter().any(|option| option == "--shrink");

    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let (mut before, mut after) = (0, 0);
    for file in all_files() {
        let mut bytes = fs::read(source.join(&file)).map_err(|error| format!("{file}: {error}"))?;
        before += bytes.len();
        if shrink && file.ends_with(".png") {
            let smaller = shrink_image(&bytes).map_err(|error| format!("{file}: {error}"))?;
            if smaller.len() < bytes.len() {
                bytes = smaller;
            }
        }
        after += bytes.len();

        let target = Path::new(folder).join(&file);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(target, bytes)?;
    }
    println!("{} files, {:.1} MB (from {:.1} MB)", all_files().len(), megabytes(after), megabytes(before));
    Ok(())
}

fn megabytes(bytes: usize) -> f64 {
    bytes as f64 / 1e6
}

fn shrink_image(bytes: &[u8]) -> Result<Vec<u8>, Box<dyn Error>> {
    let (width, height, pixels) = read_rgba(bytes)?;

    let image = quantizr::Image::new(&pixels, width as usize, height as usize)?;
    let mut options = quantizr::Options::default();
    options.set_max_colors(256)?;
    let mut result = quantizr::QuantizeResult::quantize(&image, &options);
    result.set_dithering_level(0.9)?;
    let mut indexes = vec![0; (width * height) as usize];
    result.remap_image(&image, &mut indexes)?;
    let palette = result.get_palette();
    let colors = &palette.entries[..palette.count as usize];

    let mut output = Vec::new();
    let mut encoder = png::Encoder::new(&mut output, width, height);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_palette(colors.iter().flat_map(|c| [c.r, c.g, c.b]).collect::<Vec<u8>>());
    encoder.set_trns(colors.iter().map(|c| c.a).collect::<Vec<u8>>());
    encoder.set_compression(png::Compression::High);
    encoder.set_filter(png::Filter::NoFilter);
    encoder.write_header()?.write_image_data(&indexes)?;
    Ok(output)
}

fn read_rgba(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), Box<dyn Error>> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = decoder.read_info()?;
    let mut pixels = vec![0; reader.output_buffer_size().ok_or("the image is too large")?];
    let info = reader.next_frame(&mut pixels)?;
    pixels.truncate(info.buffer_size());
    let pixels = match info.color_type {
        png::ColorType::Rgba => pixels,
        png::ColorType::GrayscaleAlpha => pixels.chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        other => return Err(format!("unexpected colors: {other:?}").into()),
    };
    Ok((info.width, info.height, pixels))
}
