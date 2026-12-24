//! Lists of stations. Clicking one, or pressing Return, plays it.

use crate::app::app;
use crate::kit::*;
use crate::{pictures, tile};
use daboxide_core::{Command, State, StationInfo};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::*;
use objc2_foundation::{NSIndexSet, NSInteger};
use std::cell::RefCell;
use std::sync::Arc;

/// A line of a list.
#[derive(Clone, PartialEq)]
pub enum Entry {
    Heading(String),
    /// Says why a section is empty.
    Hint(String),
    Station(StationInfo),
    /// A station with a heart.
    Recent(StationInfo),
    /// A station with details and a heart.
    Full(StationInfo),
}

impl Entry {
    fn station(&self) -> Option<&StationInfo> {
        match self {
            Self::Station(s) | Self::Recent(s) | Self::Full(s) => Some(s),
            Self::Heading(_) | Self::Hint(_) => None,
        }
    }
}

define_class!(
    /// A table that also reacts to the Return key.
    #[unsafe(super(NSTableView))]
    #[thread_kind = MainThreadOnly]
    #[name = "DABoxideTable"]
    struct Table;

    impl Table {
        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            const RETURN: u16 = 36;
            const ENTER: u16 = 76;
            if matches!(event.keyCode(), RETURN | ENTER) {
                unsafe { self.sendAction_to(self.action(), self.target().as_deref()) };
            } else {
                let _: () = unsafe { msg_send![super(self), keyDown: event] };
            }
        }

        #[unsafe(method_id(menuForEvent:))]
        fn menu(&self, event: &NSEvent) -> Option<Retained<NSMenu>> {
            menu(self, event)
        }
    }
);

fn menu(table: &Table, event: &NSEvent) -> Option<Retained<NSMenu>> {
    let row = table.rowAtPoint(table.convertPoint_fromView(event.locationInWindow(), None));
    let source = unsafe { table.dataSource() }?;
    // Every table's source is made in this file.
    let source: &Source = unsafe { &*Retained::as_ptr(&source).cast() };
    let entries = source.ivars().entries.borrow();
    let station = entries.get(usize::try_from(row).ok()?)?.station()?;
    Some(pictures::station_menu(station.id))
}

#[derive(Default)]
struct Rows {
    state: RefCell<Arc<State>>,
    entries: RefCell<Vec<Entry>>,
}

impl Rows {
    fn cell(&self, mtm: MainThreadMarker, row: NSInteger) -> Option<Retained<NSView>> {
        let entries = self.entries.borrow();
        let entry = entries.get(usize::try_from(row).ok()?)?;
        Some(cell(mtm, &self.state.borrow(), entry))
    }
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DABoxideRows"]
    #[ivars = Rows]
    struct Source;

    unsafe impl NSObjectProtocol for Source {}

    unsafe impl NSControlTextEditingDelegate for Source {}

    unsafe impl NSTableViewDataSource for Source {
        #[unsafe(method(numberOfRowsInTableView:))]
        fn count(&self, _: &NSTableView) -> NSInteger {
            self.ivars().entries.borrow().len() as NSInteger
        }
    }

    unsafe impl NSTableViewDelegate for Source {
        #[unsafe(method_id(tableView:viewForTableColumn:row:))]
        fn view(
            &self,
            _: &NSTableView,
            _: Option<&NSTableColumn>,
            row: NSInteger,
        ) -> Option<Retained<NSView>> {
            self.ivars().cell(self.mtm(), row)
        }

        #[unsafe(method(tableView:heightOfRow:))]
        fn height(&self, _: &NSTableView, row: NSInteger) -> f64 {
            match self.ivars().entries.borrow().get(row as usize) {
                Some(Entry::Heading(_)) => 30.0,
                _ => 46.0,
            }
        }

        #[unsafe(method(tableView:shouldSelectRow:))]
        fn may_select(&self, _: &NSTableView, row: NSInteger) -> bool {
            let entries = self.ivars().entries.borrow();
            entries
                .get(row as usize)
                .is_some_and(|e| e.station().is_some())
        }
    }
);

/// A heading, or the explanation for an empty section.
fn text_cell(mtm: MainThreadMarker, text: &str, heading: bool) -> Retained<NSView> {
    let text = if heading {
        label(mtm, text)
    } else {
        paragraph(mtm, text, 170.0)
    };
    style(&text, unsafe { NSFontTextStyleSubheadline }, heading);
    secondary(&text);
    let cell = NSView::new(mtm);
    fill(
        &cell,
        &text,
        if heading {
            [9.0, 2.0, 5.0]
        } else {
            [2.0, 2.0, 4.0]
        },
    );
    set_direction(&cell, app().texts().language().rtl);
    cell
}

fn cell(mtm: MainThreadMarker, state: &State, entry: &Entry) -> Retained<NSView> {
    let (station, full, hearted) = match entry {
        Entry::Heading(text) => return text_cell(mtm, text, true),
        Entry::Hint(text) => return text_cell(mtm, text, false),
        Entry::Station(s) => (s, false, false),
        Entry::Recent(s) => (s, false, true),
        Entry::Full(s) => (s, true, true),
    };
    const TILE: f64 = 34.0;
    let picture = NSImageView::new(mtm);
    picture.setImage(Some(&tile::station(state, station, TILE)));
    picture.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
    set_width(&picture, TILE);
    set_height(&picture, TILE);
    round_corners(&picture, 7.0);

    let name = label(mtm, &station.name);
    let detail = label(mtm, &station.ensemble);
    style(&detail, unsafe { NSFontTextStyleSubheadline }, false);
    secondary(&detail);
    let texts = column(mtm, &[&name, &detail], 1.0, NSLayoutAttribute::Leading);

    let cell = NSTableCellView::new(mtm);
    unsafe { cell.setTextField(Some(&name)) };
    let space = spacer(mtm);
    let mut parts: Vec<&NSView> = vec![&picture, &texts, &space];
    let facts = format!("{}  ·  {} kbit/s", station.channel, station.bitrate);
    let facts = label(mtm, &facts);
    secondary(&facts);
    if full {
        parts.push(&facts);
    }
    let heart = heart(mtm, station.id, state.is_favourite(station.id));
    if hearted {
        parts.push(&heart);
    }
    let content = row(mtm, &parts, 10.0);
    if hearted && !full {
        // The heart has space around it already, which long names need more.
        content.setCustomSpacing_afterView(0.0, &texts);
        content.setCustomSpacing_afterView(0.0, &space);
    }
    fill(&cell, &content, [4.0, if full { 8.0 } else { 2.0 }, 4.0]);
    set_direction(&cell, app().texts().language().rtl);
    cell.into_super()
}

fn heart(mtm: MainThreadMarker, station: u32, favourite: bool) -> Retained<NSButton> {
    let icon = if favourite { "heart.fill" } else { "heart" };
    let heart = icon_button(mtm, icon, 15.0, move || {
        let command = Command::Favourite(station, !favourite);
        app().engine.send(command);
    });
    let colour = if favourite {
        orange()
    } else {
        NSColor::secondaryLabelColor()
    };
    heart.setContentTintColor(Some(&colour));
    let label = daboxide_ui::favourite_label(favourite, &app().texts());
    describe(&heart, &label);
    set_width(&heart, 28.0);
    heart
}

pub struct StationList {
    pub view: Retained<NSScrollView>,
    table: Retained<Table>,
    source: Retained<Source>,
}

impl StationList {
    pub fn new(mtm: MainThreadMarker, sidebar: bool) -> Self {
        let source = Source::alloc(mtm).set_ivars(Rows::default());
        let source: Retained<Source> = unsafe { msg_send![super(source), init] };

        let table: Retained<Table> = unsafe { msg_send![Table::alloc(mtm), init] };
        table.addTableColumn(&NSTableColumn::new(mtm));
        table.setHeaderView(None);
        table.setRowHeight(46.0);
        table.setStyle(if sidebar {
            NSTableViewStyle::SourceList
        } else {
            NSTableViewStyle::Inset
        });
        table.setAllowsEmptySelection(true);
        unsafe {
            table.setDataSource(Some(ProtocolObject::from_ref(&*source)));
            table.setDelegate(Some(ProtocolObject::from_ref(&*source)));
        }
        let (weak, rows) = (objc2::rc::Weak::from_retained(&table), source.clone());
        on_action(&table, move || {
            let Some(table) = weak.load() else { return };
            let row = match table.clickedRow() {
                -1 => table.selectedRow(),
                clicked => clicked,
            };
            let entries = rows.ivars().entries.borrow();
            let entry = usize::try_from(row).ok().and_then(|r| entries.get(r));
            if let Some(station) = entry.and_then(Entry::station) {
                app().engine.send(Command::Play(Some(station.id)));
            }
        });

        let view = NSScrollView::new(mtm);
        view.setDocumentView(Some(&table));
        view.setHasVerticalScroller(true);
        view.setAutohidesScrollers(true);
        view.setDrawsBackground(false);
        Self {
            view,
            table,
            source,
        }
    }

    /// Rows and sizes, for the test mode.
    #[cfg(feature = "tour")]
    pub fn report(&self) -> String {
        let (table, view) = (self.table.frame(), self.view.frame());
        let rows = self.table.numberOfRows();
        format!("{rows} rows, table {table:?}, view {view:?}")
    }

    /// Shows these lines, and marks the current station.
    pub fn update(&self, state: &Arc<State>, entries: Vec<Entry>) {
        let rows = self.source.ivars();
        let old = rows.state.replace(state.clone());
        let same = Arc::ptr_eq(&old.logos, &state.logos)
            && old.favourites == state.favourites
            && *rows.entries.borrow() == entries;
        if !same {
            *rows.entries.borrow_mut() = entries;
            self.table.reloadData();
        }
        if !same || old.station != state.station {
            // The last one, because the listener's own stations follow the recent ones.
            let playing = |e: &Entry| e.station().is_some_and(|s| Some(s.id) == state.station);
            let current = rows.entries.borrow().iter().rposition(playing);
            match current {
                Some(row) => self.table.selectRowIndexes_byExtendingSelection(
                    &NSIndexSet::indexSetWithIndex(row),
                    false,
                ),
                None => unsafe { self.table.deselectAll(None::<&AnyObject>) },
            }
        }
    }
}
