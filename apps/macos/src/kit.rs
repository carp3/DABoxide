//! Small helpers that make AppKit pleasant to use from Rust.

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, ffi, msg_send, sel,
};
use objc2_app_kit::*;
use objc2_foundation::{NSArray, NSDictionary, NSPoint, NSRect, NSSize, NSString, NSURL};
use std::ptr::NonNull;

pub fn ns(text: &str) -> Retained<NSString> {
    NSString::from_str(text)
}

type Callback = Box<dyn Fn(&AnyObject)>;

define_class!(
    /// Calls a closure when a control or menu item is used.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DABoxideHandler"]
    #[ivars = Callback]
    struct Handler;

    impl Handler {
        #[unsafe(method(fire:))]
        fn fire(&self, sender: &AnyObject) {
            (self.ivars())(sender);
        }
    }

    unsafe impl NSObjectProtocol for Handler {}
);

/// Makes a handler that lives as long as its owner, which only refers to it weakly.
fn handler(mtm: MainThreadMarker, owner: &AnyObject, run: Callback) -> Retained<Handler> {
    static KEY: u8 = 0;
    let this = Handler::alloc(mtm).set_ivars(run);
    let this: Retained<Handler> = unsafe { msg_send![super(this), init] };
    unsafe {
        ffi::objc_setAssociatedObject(
            std::ptr::from_ref(owner).cast_mut(),
            (&raw const KEY).cast(),
            Retained::as_ptr(&this).cast_mut().cast(),
            ffi::OBJC_ASSOCIATION_RETAIN_NONATOMIC,
        );
    }
    this
}

/// Runs a closure whenever the control is used.
pub fn on_action(control: &NSControl, run: impl Fn() + 'static) {
    let target = handler(control.mtm(), control, Box::new(move |_| run()));
    unsafe {
        control.setTarget(Some(&target));
        control.setAction(Some(sel!(fire:)));
    }
}

/// A menu entry that runs a closure. An empty `key` means no shortcut.
pub fn menu_item(
    mtm: MainThreadMarker,
    title: &str,
    key: &str,
    run: impl Fn() + 'static,
) -> Retained<NSMenuItem> {
    let item = plain_item(mtm, title);
    item.setKeyEquivalent(&ns(key));
    let target = handler(mtm, &item, Box::new(move |_| run()));
    unsafe {
        item.setTarget(Some(&target));
        item.setAction(Some(sel!(fire:)));
    }
    item
}

/// A menu entry without any action.
pub fn plain_item(mtm: MainThreadMarker, title: &str) -> Retained<NSMenuItem> {
    let item = NSMenuItem::new(mtm);
    item.setTitle(&ns(title));
    item
}

pub fn label(mtm: MainThreadMarker, text: &str) -> Retained<NSTextField> {
    let label = NSTextField::labelWithString(&ns(text), mtm);
    label.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
    label.setContentCompressionResistancePriority_forOrientation(
        250.0,
        NSLayoutConstraintOrientation::Horizontal,
    );
    label
}

/// Text that wraps to several lines.
pub fn paragraph(mtm: MainThreadMarker, text: &str, width: f64) -> Retained<NSTextField> {
    let label = NSTextField::wrappingLabelWithString(&ns(text), mtm);
    label.setSelectable(false);
    label.setPreferredMaxLayoutWidth(width);
    label
}

pub fn style(label: &NSTextField, style: &NSFontTextStyle, bold: bool) {
    let mut font =
        unsafe { NSFont::preferredFontForTextStyle_options(style, &NSDictionary::new()) };
    if bold {
        font = NSFont::systemFontOfSize_weight(font.pointSize(), unsafe { NSFontWeightSemibold });
    }
    label.setFont(Some(&font));
}

pub fn secondary(label: &NSTextField) {
    label.setTextColor(Some(&NSColor::secondaryLabelColor()));
}

/// Changes a text only if needed, so that screen readers are not disturbed.
pub fn set_text(label: &NSTextField, text: &str) {
    if label.stringValue().to_string() != text {
        label.setStringValue(&ns(text));
    }
}

pub fn symbol(name: &str, size: f64) -> Option<Retained<NSImage>> {
    let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(&ns(name), None)?;
    let configuration =
        NSImageSymbolConfiguration::configurationWithPointSize_weight(size, unsafe {
            NSFontWeightRegular
        });
    image.imageWithSymbolConfiguration(&configuration)
}

/// A button that only shows a symbol.
pub fn icon_button(
    mtm: MainThreadMarker,
    name: &str,
    size: f64,
    run: impl Fn() + 'static,
) -> Retained<NSButton> {
    let button = NSButton::new(mtm);
    button.setBordered(false);
    button.setTitle(&ns(""));
    button.setImagePosition(NSCellImagePosition::ImageOnly);
    button.setImage(symbol(name, size).as_deref());
    on_action(&button, run);
    button
}

pub fn text_button(
    mtm: MainThreadMarker,
    title: &str,
    run: impl Fn() + 'static,
) -> Retained<NSButton> {
    let button = unsafe { NSButton::buttonWithTitle_target_action(&ns(title), None, None, mtm) };
    on_action(&button, run);
    button
}

/// Names a control for its tooltip and for screen readers.
pub fn describe(view: &NSView, text: &str) {
    let text = ns(text);
    view.setToolTip(Some(&text));
    unsafe {
        let _: () = msg_send![view, setAccessibilityLabel: &*text];
    }
}

pub fn row(mtm: MainThreadMarker, views: &[&NSView], spacing: f64) -> Retained<NSStackView> {
    let stack = NSStackView::stackViewWithViews(&NSArray::from_slice(views), mtm);
    stack.setSpacing(spacing);
    stack
}

pub fn column(
    mtm: MainThreadMarker,
    views: &[&NSView],
    spacing: f64,
    alignment: NSLayoutAttribute,
) -> Retained<NSStackView> {
    let stack = row(mtm, views, spacing);
    stack.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
    stack.setAlignment(alignment);
    stack
}

/// Takes up all free space in a row or column.
pub fn spacer(mtm: MainThreadMarker) -> Retained<NSView> {
    let view = NSView::new(mtm);
    for direction in [
        NSLayoutConstraintOrientation::Horizontal,
        NSLayoutConstraintOrientation::Vertical,
    ] {
        view.setContentHuggingPriority_forOrientation(1.0, direction);
        view.setContentCompressionResistancePriority_forOrientation(1.0, direction);
    }
    view
}

pub fn separator(mtm: MainThreadMarker) -> Retained<NSBox> {
    let line = NSBox::new(mtm);
    line.setBoxType(NSBoxType::Separator);
    line
}

pub fn set_width(view: &NSView, width: f64) {
    view.widthAnchor()
        .constraintEqualToConstant(width)
        .setActive(true);
}

pub fn set_height(view: &NSView, height: f64) {
    view.heightAnchor()
        .constraintEqualToConstant(height)
        .setActive(true);
}

/// Adds a view that fills its parent, except for the margins top, side and bottom.
pub fn fill(parent: &NSView, child: &NSView, [top, side, bottom]: [f64; 3]) {
    child.setTranslatesAutoresizingMaskIntoConstraints(false);
    parent.addSubview(child);
    let guide = parent.safeAreaLayoutGuide();
    NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
        child
            .topAnchor()
            .constraintEqualToAnchor_constant(&guide.topAnchor(), top),
        child
            .leadingAnchor()
            .constraintEqualToAnchor_constant(&guide.leadingAnchor(), side),
        guide
            .trailingAnchor()
            .constraintEqualToAnchor_constant(&child.trailingAnchor(), side),
        guide
            .bottomAnchor()
            .constraintEqualToAnchor_constant(&child.bottomAnchor(), bottom),
    ]));
}

/// Adds a view in the middle of its parent.
pub fn center(parent: &NSView, child: &NSView) {
    child.setTranslatesAutoresizingMaskIntoConstraints(false);
    parent.addSubview(child);
    let guide = parent.safeAreaLayoutGuide();
    NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
        child
            .centerXAnchor()
            .constraintEqualToAnchor(&guide.centerXAnchor()),
        child
            .centerYAnchor()
            .constraintEqualToAnchor(&guide.centerYAnchor()),
        child
            .topAnchor()
            .constraintGreaterThanOrEqualToAnchor_constant(&guide.topAnchor(), 12.0),
        child
            .leadingAnchor()
            .constraintGreaterThanOrEqualToAnchor_constant(&guide.leadingAnchor(), 24.0),
    ]));
}

/// Identifies playback buttons. Time runs to the right on them, in all languages.
pub const PLAYBACK: &str = "playback";

/// Lays a view and everything in it out for the language's writing direction.
pub fn set_direction(view: &NSView, rtl: bool) {
    let rtl = rtl && view.identifier().is_none_or(|i| *i != *ns(PLAYBACK));
    let direction = if rtl {
        NSUserInterfaceLayoutDirection::RightToLeft
    } else {
        NSUserInterfaceLayoutDirection::LeftToRight
    };
    view.setUserInterfaceLayoutDirection(direction);
    for child in view.subviews() {
        set_direction(&child, rtl);
    }
}

/// A colour that adapts to light and dark mode.
pub fn colour(light: u32, dark: u32) -> Retained<NSColor> {
    let make = |rgb: u32| {
        let part = |shift: u32| f64::from(rgb >> shift & 0xFF) / 255.0;
        NSColor::colorWithSRGBRed_green_blue_alpha(part(16), part(8), part(0), 1.0)
    };
    let (light, dark) = (make(light), make(dark));
    let provider = RcBlock::new(move |appearance: NonNull<NSAppearance>| {
        let names =
            unsafe { NSArray::from_slice(&[NSAppearanceNameAqua, NSAppearanceNameDarkAqua]) };
        let best = unsafe { appearance.as_ref() }.bestMatchFromAppearancesWithNames(&names);
        let is_dark = best.is_some_and(|b| &*b == unsafe { NSAppearanceNameDarkAqua });
        NonNull::from(if is_dark { &*dark } else { &*light })
    });
    unsafe { NSColor::colorWithName_dynamicProvider(None, &provider) }
}

/// DABoxide's orange.
pub fn orange() -> Retained<NSColor> {
    colour(0x00CC_5200, 0x00FF_8A3D)
}

pub fn round_corners(view: &NSView, radius: f64) {
    view.setWantsLayer(true);
    if let Some(layer) = view.layer() {
        layer.setCornerRadius(radius);
        layer.setMasksToBounds(true);
    }
}

pub fn rect(width: f64, height: f64) -> NSRect {
    NSRect::new(NSPoint::ZERO, NSSize::new(width, height))
}

pub fn open_url(address: &str) {
    if let Some(url) = NSURL::URLWithString(&ns(address)) {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}

/// A picture from a file's contents.
pub fn picture(data: &[u8]) -> Option<Retained<NSImage>> {
    NSImage::initWithData(
        NSImage::alloc(),
        &objc2_foundation::NSData::with_bytes(data),
    )
}
