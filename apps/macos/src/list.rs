//! A list of stations. Clicking one, or pressing Return, plays it.

use crate::app::app;
use crate::kit::*;
use crate::tile;
use daboxide_core::{Command, State, StationInfo};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::*;
use objc2_foundation::{NSIndexSet, NSInteger};
use std::cell::{Cell, RefCell};
use std::sync::Arc;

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
    }
);

#[derive(Default)]
struct Rows {
    state: RefCell<Arc<State>>,
    stations: RefCell<Vec<StationInfo>>,
    /// Show details and a heart. Without, the list is a plain sidebar.
    full: Cell<bool>,
}

impl Rows {
    fn cell(&self, mtm: MainThreadMarker, row: NSInteger) -> Option<Retained<NSView>> {
        let stations = self.stations.borrow();
        let station = stations.get(usize::try_from(row).ok()?)?;
        Some(cell(mtm, &self.state.borrow(), station, self.full.get()))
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
            self.ivars().stations.borrow().len() as NSInteger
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
    }
);

fn cell(
    mtm: MainThreadMarker,
    state: &State,
    station: &StationInfo,
    full: bool,
) -> Retained<NSView> {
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
    let content = if full {
        let channel = label(
            mtm,
            &format!("{}  ·  {} kbit/s", station.channel, station.bitrate),
        );
        secondary(&channel);
        let id = station.id;
        let favourite = state.is_favourite(id);
        let heart = icon_button(
            mtm,
            if favourite { "heart.fill" } else { "heart" },
            15.0,
            move || {
                app().engine.send(Command::Favourite(id, !favourite));
            },
        );
        let colour = if favourite {
            orange()
        } else {
            NSColor::secondaryLabelColor()
        };
        heart.setContentTintColor(Some(&colour));
        describe(
            &heart,
            &daboxide_ui::favourite_label(favourite, &app().texts()),
        );
        set_width(&heart, 28.0);
        row(
            mtm,
            &[&picture, &texts, &spacer(mtm), &channel, &heart],
            10.0,
        )
    } else {
        row(mtm, &[&picture, &texts, &spacer(mtm)], 10.0)
    };
    fill(&cell, &content, [4.0, if full { 8.0 } else { 2.0 }, 4.0]);
    set_direction(&cell, app().texts().language().rtl);
    cell.into_super()
}

pub struct StationList {
    pub view: Retained<NSScrollView>,
    table: Retained<Table>,
    source: Retained<Source>,
}

impl StationList {
    pub fn new(mtm: MainThreadMarker, full: bool) -> Self {
        let source = Source::alloc(mtm).set_ivars(Rows::default());
        let source: Retained<Source> = unsafe { msg_send![super(source), init] };
        source.ivars().full.set(full);

        let table: Retained<Table> = unsafe { msg_send![Table::alloc(mtm), init] };
        table.addTableColumn(&NSTableColumn::new(mtm));
        table.setHeaderView(None);
        table.setRowHeight(46.0);
        table.setStyle(if full {
            NSTableViewStyle::Inset
        } else {
            NSTableViewStyle::SourceList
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
            let stations = rows.ivars().stations.borrow();
            if let Some(station) = usize::try_from(row).ok().and_then(|r| stations.get(r)) {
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

    /// Shows these stations, and marks the current one.
    pub fn update(&self, state: &Arc<State>, stations: Vec<StationInfo>) {
        let rows = self.source.ivars();
        let old = rows.state.replace(state.clone());
        let same = Arc::ptr_eq(&old.logos, &state.logos)
            && old.favourites == state.favourites
            && *rows.stations.borrow() == stations;
        if !same {
            *rows.stations.borrow_mut() = stations;
            self.table.reloadData();
        }
        if !same || old.station != state.station {
            let current = rows
                .stations
                .borrow()
                .iter()
                .position(|s| Some(s.id) == state.station);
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
