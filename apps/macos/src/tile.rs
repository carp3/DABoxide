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
        .unwrap_or_else(|| initials(station, size))
}

fn initials(station: &StationInfo, size: f64) -> Retained<NSImage> {
    let tile = station.tile();
    let [r, g, b] = tile.colour.map(|c| f64::from(c) / 255.0);
    let draw = RcBlock::new(move |area: NSRect| {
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
        Bool::YES
    });
    NSImage::imageWithSize_flipped_drawingHandler(rect(size, size).size, false, &draw)
}
