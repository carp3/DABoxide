//! Renders the app, tray and web icons from `packaging/icons/src`.
//!
//! Run `cargo run -p daboxide-icons` after changing an SVG. The results are committed,
//! so nobody needs this to build the apps.

use resvg::{tiny_skia, usvg};
use std::fs::{self, File};
use std::path::Path;

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// Draws at this width.
fn render(svg: &str, size: u32) -> Res<tiny_skia::Pixmap> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default())?;
    let scale = size as f32 / tree.size().width();
    let height = (tree.size().height() * scale).round() as u32;
    let mut map = tiny_skia::Pixmap::new(size, height).ok_or("bad size")?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut map.as_mut(),
    );
    Ok(map)
}

/// Straight (not premultiplied) RGBA, as icon formats expect.
fn rgba(map: &tiny_skia::Pixmap) -> Vec<u8> {
    map.pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}

/// `small` is used up to 48 px, where the normal artwork would lose its detail.
fn ico(svg: &str, small: &str, sizes: &[u32], out: &Path) -> Res<()> {
    let mut dir = ico::IconDir::new(ico::ResourceType::Icon);
    for &s in sizes {
        let svg = if s <= 48 { small } else { svg };
        let image = ico::IconImage::from_rgba_data(s, s, rgba(&render(svg, s)?));
        dir.add_entry(ico::IconDirEntry::encode(&image)?);
    }
    dir.write(File::create(out)?)?;
    Ok(())
}

fn icns(svg: &str, out: &Path) -> Res<()> {
    use icns::IconType::*;
    let mut family = icns::IconFamily::new();
    for (kind, size) in [
        (RGBA32_16x16, 16),
        (RGBA32_16x16_2x, 32),
        (RGBA32_32x32, 32),
        (RGBA32_32x32_2x, 64),
        (RGBA32_128x128, 128),
        (RGBA32_128x128_2x, 256),
        (RGBA32_256x256, 256),
        (RGBA32_256x256_2x, 512),
        (RGBA32_512x512, 512),
        (RGBA32_512x512_2x, 1024),
    ] {
        let data = rgba(&render(svg, size)?);
        let image = icns::Image::from_data(icns::PixelFormat::RGBA, size, size, data)?;
        family.add_icon_with_type(&image, kind)?;
    }
    family.write(File::create(out)?)?;
    Ok(())
}

/// A plain 24-bit bitmap, the only picture that the Windows installer understands.
fn bmp(svg: &str, width: u32, out: &Path) -> Res<()> {
    let map = render(svg, width)?;
    let row = (width as usize * 3).next_multiple_of(4);
    let size = row * map.height() as usize;
    let mut data = b"BM".to_vec();
    for n in [54 + size as u32, 0, 54, 40, width, map.height()] {
        data.extend(n.to_le_bytes());
    }
    data.extend([1, 0, 24, 0]);
    for n in [0, size as u32, 0, 0, 0, 0] {
        data.extend(n.to_le_bytes());
    }
    for line in rgba(&map).chunks(width as usize * 4).rev() {
        let start = data.len();
        data.extend(line.chunks(4).flat_map(|c| [c[2], c[1], c[0]]));
        data.resize(start + row, 0);
    }
    fs::write(out, data)?;
    Ok(())
}

fn main() -> Res<()> {
    let icons = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/icons");
    let read = |name: &str| fs::read_to_string(icons.join("src").join(name));
    let (app, mac, tray) = (read("app.svg")?, read("app-macos.svg")?, read("tray.svg")?);
    let small = read("app-small.svg")?;
    let dmg = read("dmg.svg")?;
    let white = tray.replace("<svg ", "<svg fill=\"#fff\" ");

    icns(&mac, &icons.join("DABoxide.icns"))?;
    ico(
        &app,
        &small,
        &[16, 20, 24, 32, 40, 48, 64, 128, 256],
        &icons.join("DABoxide.ico"),
    )?;
    let tray_sizes = [16, 20, 24, 32, 40, 48, 64];
    ico(&tray, &tray, &tray_sizes, &icons.join("tray-black.ico"))?;
    ico(&white, &white, &tray_sizes, &icons.join("tray-white.ico"))?;
    for (svg, size, name) in [
        (&app, 512, "DABoxide-512.png"),
        (&app, 256, "DABoxide-256.png"),
        (&app, 192, "web-192.png"),
        (&small, 32, "favicon-32.png"),
        (&tray, 18, "trayTemplate.png"),
        (&tray, 36, "trayTemplate@2x.png"),
        (&dmg, 640, "dmg.png"),
        (&dmg, 1280, "dmg@2x.png"),
    ] {
        render(svg, size)?.save_png(icons.join(name))?;
    }
    // For the usual scalings of a Windows screen.
    let (side, header) = (read("setup-side.svg")?, read("setup-header.svg")?);
    for scale in [100, 125, 150, 200] {
        let file = |name| icons.join(format!("setup-{name}-{scale}.bmp"));
        bmp(&side, 164 * scale / 100, &file("side"))?;
        bmp(&header, 57 * scale / 100, &file("header"))?;
    }
    println!("icons written to {}", icons.display());
    Ok(())
}
