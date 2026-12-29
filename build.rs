use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

fn label(out: &mut impl Write, name: &str, w: usize, rows: &[u16], pixels: &[u32]) {
    let mut colors = Vec::new();
    let mut runs = Vec::new();
    let mut lines = Vec::new();
    for row in pixels.chunks_exact(w) {
        let start = runs.len();
        let mut x = 0;
        while x < w {
            let left = x;
            let color = row[x];
            while x < w && row[x] == color {
                x += 1;
            }
            if color != 0 {
                let index = colors.iter().position(|&c| c == color).unwrap_or_else(|| {
                    colors.push(color);
                    colors.len() - 1
                });
                runs.push((left, x, index));
            }
        }
        lines.push((start, runs.len()));
    }
    let ranges: Vec<_> = rows.iter().map(|&i| lines[i as usize / w]).collect();
    writeln!(out,"static {name}: Label = Label {{ w: {w}, rows: &{ranges:?}, runs: &{runs:?}, colors: &{colors:?} }};").unwrap();
}

fn sprite(out: &mut impl Write, name: &str, file: &str, skip: usize, height: usize) {
    let path = format!("assets/{file}.png");
    println!("cargo:rerun-if-changed={path}");
    let mut decoder = png::Decoder::new(File::open(path).unwrap());
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut data).unwrap();
    let channels = info.color_type.samples();
    assert!(matches!(
        info.color_type,
        png::ColorType::Rgb | png::ColorType::Rgba
    ));
    let mut unique = BTreeMap::new();
    let mut rows = Vec::new();
    let mut pixels = Vec::new();
    for line in data[..info.buffer_size()]
        .chunks_exact(info.line_size)
        .skip(skip)
        .take(height)
    {
        let row: Vec<u32> = line
            .chunks_exact(channels)
            .map(|p| {
                if channels == 4 && p[3] < 128 {
                    0
                } else {
                    u32::from_be_bytes([255, p[0], p[1], p[2]])
                }
            })
            .collect();
        let offset = *unique.entry(row).or_insert_with_key(|line| {
            let offset = u16::try_from(pixels.len()).unwrap();
            pixels.extend_from_slice(line);
            offset
        });
        rows.push(offset);
    }
    if matches!(name, "READY" | "TITLE" | "GAME_OVER") || name.starts_with("DIGIT_") {
        return label(out, name, info.width as usize, &rows, &pixels);
    }
    if name == "PIPE" {
        let edges: Vec<_> = rows
            .iter()
            .map(|&offset| {
                let row = &pixels[offset as usize..offset as usize + info.width as usize];
                let start = row.iter().position(|&p| p != 0).unwrap();
                let end = row.iter().rposition(|&p| p != 0).unwrap() + 1;
                assert!(row[start..end].iter().all(|&p| p != 0));
                (start, end)
            })
            .collect();
        writeln!(out, "const PIPE_EDGES: &[(u8,u8)] = &{edges:?};").unwrap();
    }
    if name == "BASE" {
        let moving = rows
            .iter()
            .rposition(|&i| {
                let start = i as usize;
                pixels[start..start + info.width as usize]
                    .iter()
                    .any(|&p| p != pixels[start])
            })
            .map_or(0, |row| row + 1);
        writeln!(out, "const SCROLL_HEIGHT: i32 = {moving};").unwrap();
    }
    writeln!(
        out,
        "pub static {name}: Sprite = Sprite {{ w: {}, rows: &{rows:?}, pixels: &{pixels:?} }};",
        info.width
    )
    .unwrap();
}

fn main() {
    let output = PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("sprites.rs");
    let mut out = BufWriter::new(File::create(output).unwrap());
    sprite(&mut out, "BACKGROUND", "background-day", 0, 404);
    sprite(&mut out, "BASE", "base", 0, 108);
    sprite(&mut out, "READY", "message", 102, usize::MAX);
    for (name, file) in [
        ("PIPE", "pipe-green"),
        ("DOWN", "yellowbird-downflap"),
        ("MID", "yellowbird-midflap"),
        ("UP", "yellowbird-upflap"),
        ("TITLE", "rustbird"),
        ("GAME_OVER", "gameover"),
    ] {
        sprite(&mut out, name, file, 0, usize::MAX);
    }
    for i in 0..10 {
        sprite(
            &mut out,
            &format!("DIGIT_{i}"),
            &i.to_string(),
            0,
            usize::MAX,
        );
    }
    println!("cargo:rerun-if-changed=assets/rustbird.ico");
    println!("cargo:rerun-if-changed=Cargo.toml");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("assets/rustbird.ico")
        .compile()
        .unwrap();
}
