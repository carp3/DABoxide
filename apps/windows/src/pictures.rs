//! Station pictures: a logo or a slide, or else a coloured tile with initials.

use daboxide_core::{Image as Data, State, StationInfo};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::core::{HSTRING, Interface, Result};
use windows_reactor::*;

/// A picture that the toolkit can show.
#[derive(Clone, PartialEq)]
pub struct Picture {
    source: EncodedImage,
    width: f64,
    height: f64,
    /// The colour in the corner. It fills the rest of a square.
    edge: Color,
}

thread_local! {
    /// Decoded facts about pictures, by picture number.
    static KNOWN: RefCell<HashMap<u64, Option<Picture>>> = RefCell::default();
}

fn imaging() -> Result<IWICImagingFactory> {
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
}

fn picture(image: &Data) -> Option<Picture> {
    KNOWN.with_borrow_mut(|known| {
        if known.len() > 500 {
            known.clear();
        }
        known
            .entry(image.id)
            .or_insert_with(|| decode(image).ok())
            .clone()
    })
}

fn decode(image: &Data) -> Result<Picture> {
    unsafe {
        let factory = imaging()?;
        let stream = SHCreateMemStream(Some(&image.data)).ok_or(windows::core::Error::empty())?;
        let frame = factory
            .CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?
            .GetFrame(0)?;
        let (mut width, mut height) = (0, 0);
        frame.GetSize(&raw mut width, &raw mut height)?;
        let pixels = WICConvertBitmapSource(&GUID_WICPixelFormat32bppBGRA, &frame)?;
        let corner = WICRect {
            Width: 1,
            Height: 1,
            ..Default::default()
        };
        let mut pixel = [0_u8; 4];
        pixels.CopyPixels(&raw const corner, 4, &mut pixel)?;
        let [b, g, r, a] = pixel;
        Ok(Picture {
            source: EncodedImage::new(Arc::<[u8]>::from(&image.data[..])),
            width: f64::from(width.max(1)),
            height: f64::from(height.max(1)),
            edge: Color::argb(a, r, g, b),
        })
    }
}

/// A picture with round corners. Small ones are always square, large ones keep the shape of
/// a slide.
pub fn show(image: Option<&Data>, station: Option<&StationInfo>, size: f64) -> View {
    let large = size > 100.0;
    let corners = CornerRadius::uniform(if large { 14.0 } else { (size / 6.0).round() });
    let frame = Border::new().corner_radius(corners);
    let centred = |frame: Border| -> View {
        // The space around a wide slide belongs to the picture.
        Grid::new()
            .width(size)
            .height(size)
            .children((RelativePanel::new()
                .horizontal_alignment(HorizontalAlignment::Center)
                .vertical_alignment(VerticalAlignment::Center)
                .children((frame,)),))
            .into()
    };
    if let Some(picture) = image.and_then(picture) {
        let scale = size / picture.width.max(picture.height);
        let (width, height) = (picture.width * scale, picture.height * scale);
        let image = Image::new()
            .source_data(picture.source)
            .stretch(Stretch::Uniform)
            .width(width)
            .height(height);
        return centred(if large {
            frame.width(width).height(height).content(image)
        } else {
            frame
                .width(size)
                .height(size)
                .background(picture.edge)
                .content(image)
        });
    }
    let Some(tile) = station.map(StationInfo::tile) else {
        return centred(
            frame
                .width(size)
                .height(size)
                .background(ThemeBrush::CardBackground),
        );
    };
    let [r, g, b] = tile.colour;
    // Three digits need a little less room each.
    let scale = if tile.initials.chars().count() > 2 {
        0.3
    } else {
        0.4
    };
    centred(
        frame
            .width(size)
            .height(size)
            .background(Color::rgb(r, g, b))
            .content(
                TextBlock::new()
                    .text(tile.initials)
                    .font_size((size * scale).round())
                    .font_weight(FontWeight::SEMI_BOLD)
                    .foreground(Color::rgb(255, 255, 255))
                    .horizontal_alignment(HorizontalAlignment::Center)
                    .vertical_alignment(VerticalAlignment::Center),
            ),
    )
}

/// The picture of a station in lists.
pub fn logo(state: &State, station: &StationInfo, size: f64) -> View {
    show(
        state.logos.get(&station.id).map(AsRef::as_ref),
        Some(station),
        size,
    )
}

/// Reads a picture file and makes it at most 480 pixels wide and high.
pub fn shrink(file: &Path) -> Option<Data> {
    const MOST: u32 = 480;
    let shrink = || -> Result<Vec<u8>> {
        unsafe {
            let factory = imaging()?;
            let frame = factory
                .CreateDecoderFromFilename(
                    &HSTRING::from(file),
                    None,
                    GENERIC_READ,
                    WICDecodeMetadataCacheOnDemand,
                )?
                .GetFrame(0)?;
            let (mut width, mut height) = (0, 0);
            frame.GetSize(&raw mut width, &raw mut height)?;
            let side = width.max(height).max(1);
            let part = |n: u32| (n * MOST.min(side) / side).max(1);
            let scaler = factory.CreateBitmapScaler()?;
            scaler.Initialize(
                &frame,
                part(width),
                part(height),
                WICBitmapInterpolationModeFant,
            )?;
            let pixels = WICConvertBitmapSource(&GUID_WICPixelFormat32bppBGRA, &scaler)?;
            let stream = SHCreateMemStream(None).ok_or(windows::core::Error::empty())?;
            let encoder = factory.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
            encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
            let mut target = None;
            encoder.CreateNewFrame(&raw mut target, std::ptr::null_mut())?;
            let target = target.ok_or(windows::core::Error::empty())?;
            target.Initialize(None)?;
            target.WriteSource(&pixels, std::ptr::null())?;
            target.Commit()?;
            encoder.Commit()?;
            read_all(&stream.cast()?)
        }
    };
    Some(Data::new("image/png", shrink().ok()?))
}

fn read_all(stream: &windows::Win32::System::Com::IStream) -> Result<Vec<u8>> {
    use windows::Win32::System::Com::STREAM_SEEK_SET;
    let mut data = Vec::new();
    let mut part = vec![0_u8; 1 << 16];
    unsafe {
        stream.Seek(0, STREAM_SEEK_SET, None)?;
        loop {
            let mut read = 0;
            stream
                .Read(
                    part.as_mut_ptr().cast(),
                    part.len() as u32,
                    Some(&raw mut read),
                )
                .ok()?;
            if read == 0 {
                return Ok(data);
            }
            data.extend(&part[..read as usize]);
        }
    }
}
