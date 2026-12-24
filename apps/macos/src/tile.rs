//! Pictures of stations: the logo, or initials on a coloured background.

use crate::kit::{ns, picture, rect};
use block2::RcBlock;
use daboxide_core::{State, StationInfo};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2::{AnyThread, msg_send};
use objc2_app_kit::*;
use objc2_foundation::{NSAttributedString, NSDictionary, NSPoint, NSRect, NSSize};

pub fn station(state: &State, station: &StationInfo, size: f64) -> Retained<NSImage> {
    state
        .logos
        .get(&station.id)
        .and_then(|logo| picture(&logo.data))
        .map_or_else(|| initials(station, size), |logo| square(logo, size))
}

fn drawn(size: f64, draw: impl Fn(NSRect) + 'static) -> Retained<NSImage> {
    let draw = RcBlock::new(move |area: NSRect| {
        draw(area);
        Bool::YES
    });
    NSImage::imageWithSize_flipped_drawingHandler(rect(size, size).size, false, &draw)
}

/// The largest area in the middle of `space` with the shape of the image.
fn fitted(image: &NSImage, space: NSRect) -> NSRect {
    let NSSize { width, height } = image.size();
    let scale = (space.size.width / width.max(1.0)).min(space.size.height / height.max(1.0));
    let (width, height) = (width * scale, height * scale);
    let corner = NSPoint::new(
        space.origin.x + (space.size.width - width) / 2.0,
        space.origin.y + (space.size.height - height) / 2.0,
    );
    NSRect::new(corner, NSSize::new(width, height))
}

/// Fills the space beside a wide or tall image with the colour at its edge.
fn square(image: Retained<NSImage>, size: f64) -> Retained<NSImage> {
    let NSSize { width, height } = image.size();
    if (width - height).abs() < 1.0 {
        return image;
    }
    let edge = image
        .TIFFRepresentation()
        .and_then(|data| NSBitmapImageRep::imageRepWithData(&data))
        .and_then(|map| map.colorAtX_y(1, 1));
    drawn(size, move |area| {
        if let Some(edge) = &edge {
            edge.setFill();
            NSBezierPath::fillRect(area);
        }
        image.drawInRect(fitted(&image, area));
    })
}

/// A large image with round corners, whatever its shape.
pub fn rounded(image: Retained<NSImage>, size: f64, radius: f64) -> Retained<NSImage> {
    drawn(size, move |area| {
        let area = fitted(&image, area);
        NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(area, radius, radius).addClip();
        image.drawInRect(area);
    })
}

fn initials(station: &StationInfo, size: f64) -> Retained<NSImage> {
    let tile = station.tile();
    let [r, g, b] = tile.colour.map(|c| f64::from(c) / 255.0);
    drawn(size, move |area| {
        NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, 1.0).setFill();
        NSBezierPath::fillRect(area);
        // Long initials get smaller letters.
        let scale = if tile.initials.chars().count() > 2 {
            0.34
        } else {
            0.42
        };
        let font = NSFont::systemFontOfSize_weight(size * scale, unsafe { NSFontWeightSemibold });
        let white = NSColor::whiteColor();
        let attributes = unsafe {
            NSDictionary::from_slices::<objc2_foundation::NSString>(
                &[NSFontAttributeName, NSForegroundColorAttributeName],
                &[&*font as &AnyObject, &*white as &AnyObject],
            )
        };
        let text = unsafe {
            NSAttributedString::initWithString_attributes(
                NSAttributedString::alloc(),
                &ns(&tile.initials),
                Some(&attributes),
            )
        };
        let extent: NSSize = unsafe { msg_send![&*text, size] };
        let corner = NSPoint::new((size - extent.width) / 2.0, (size - extent.height) / 2.0);
        let _: () = unsafe { msg_send![&*text, drawAtPoint: corner] };
    })
}
