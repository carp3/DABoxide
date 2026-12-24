//! The menu for a station's picture, and choosing one.

use crate::app::app;
use crate::kit::*;
use daboxide_core::{Command, Image};
use daboxide_ui as ui;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2::{class, msg_send};
use objc2_app_kit::*;
use objc2_foundation::{NSArray, NSData, NSDictionary, NSRect, NSSize};

/// Everything that can be done with a station, for a right click.
pub fn station_menu(station: u32) -> Retained<NSMenu> {
    let app = app();
    let (state, texts, mtm) = (app.engine.state(), app.texts(), app.mtm);
    let menu = NSMenu::new(mtm);
    if texts.language().rtl {
        menu.setUserInterfaceLayoutDirection(NSUserInterfaceLayoutDirection::RightToLeft);
    }
    let favourite = state.is_favourite(station);
    let label = ui::favourite_label(favourite, &texts);
    menu.addItem(&menu_item(mtm, &label, "", move || {
        crate::app::app()
            .engine
            .send(Command::Favourite(station, !favourite));
    }));
    let (choose, remove) = ui::picture_menu(&state, station, &texts);
    if choose.is_some() || remove.is_some() {
        menu.addItem(&NSMenuItem::separatorItem(mtm));
    }
    if let Some(title) = choose {
        menu.addItem(&menu_item(mtm, &title, "", move || self::choose(station)));
    }
    if let Some(title) = remove {
        menu.addItem(&menu_item(mtm, &title, "", move || {
            crate::app::app()
                .engine
                .send(Command::Picture(station, None));
        }));
    }
    menu
}

fn choose(station: u32) {
    let app = app();
    let panel = NSOpenPanel::openPanel(app.mtm);
    // Offers only files that contain an image.
    let kind: Option<Retained<AnyObject>> =
        unsafe { msg_send![class!(UTType), typeWithIdentifier: &*ns("public.image")] };
    if let Some(kind) = kind {
        let kinds = NSArray::from_retained_slice(&[kind]);
        let _: () = unsafe { msg_send![&*panel, setAllowedContentTypes: &*kinds] };
    }
    if panel.runModal() != NSModalResponseOK {
        return;
    }
    let image = panel
        .URL()
        .and_then(|url| NSData::dataWithContentsOfURL(&url))
        .and_then(|data| picture(&data.to_vec()))
        .and_then(|image| shrink(&image));
    match image {
        Some(image) => app.engine.send(Command::Picture(station, Some(image))),
        None => NSBeep(),
    }
}

/// Makes a square PNG of moderate size, whatever kind of image it was. The middle of the
/// image is used.
pub fn shrink(image: &NSImage) -> Option<Image> {
    const SIDE: isize = 480;
    let size = image.size();
    let short = size.width.min(size.height);
    if short <= 0.0 {
        return None;
    }
    let map = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            objc2::AnyThread::alloc(), std::ptr::null_mut(), SIDE, SIDE, 8, 4, true, false,
            NSCalibratedRGBColorSpace, 0, 0,
        )
    }?;
    let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&map)?;
    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&context));
    let mut from: NSRect = rect(short, short);
    from.origin.x = (size.width - short) / 2.0;
    from.origin.y = (size.height - short) / 2.0;
    let side = SIDE as f64;
    let whole = NSRect::new(objc2_foundation::NSPoint::ZERO, NSSize::new(side, side));
    let _: () = unsafe {
        msg_send![
            image, drawInRect: whole, fromRect: from,
            operation: NSCompositingOperation::Copy, fraction: 1.0f64,
            respectFlipped: Bool::NO, hints: None::<&NSDictionary>
        ]
    };
    NSGraphicsContext::restoreGraphicsState_class();
    let png = unsafe {
        map.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }?;
    Image::from_file(png.to_vec())
}
