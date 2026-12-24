//! App-wide looks that the toolkit has no functions for: the accent colour, and mirrored
//! layouts for languages that are written from right to left. Both are standard WinUI
//! resources, so they are added the way a XAML file would do it.

use std::ffi::c_void;
use windows::Win32::System::WinRT::RoGetActivationFactory;
use windows::core::{GUID, HRESULT, HSTRING, IInspectable, IUnknown, Interface, Result, h};

const APPLICATION_STATICS: GUID = GUID::from_u128(0x4e0d09f5_4358_512c_a987_503b52848e95);
const XAML_READER_STATICS: GUID = GUID::from_u128(0x82a4cd9e_435e_5aeb_8c4f_300cece45cae);
const RESOURCE_DICTIONARY: GUID = GUID::from_u128(0x1b690975_a710_5783_a6e1_15836f6186c2);

/// Positions in the interfaces' function tables, after the six that all of them share.
const CURRENT: usize = 6;
const RESOURCES: usize = 6;
const MERGED_DICTIONARIES: usize = 8;
const LOAD: usize = 6;
const VECTOR_SIZE: usize = 7;
const VECTOR_REMOVE_AT: usize = 12;
const VECTOR_APPEND: usize = 13;

/// The address of a function of a COM object.
unsafe fn function(object: &IUnknown, position: usize) -> *const c_void {
    unsafe {
        let table = *object.as_raw().cast::<*const *const c_void>();
        *table.add(position)
    }
}

/// Calls a function that only returns an object.
unsafe fn get(object: &IUnknown, position: usize) -> Result<IUnknown> {
    type Getter = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT;
    let mut result = std::ptr::null_mut();
    unsafe {
        let call: Getter = std::mem::transmute(function(object, position));
        call(object.as_raw(), &raw mut result).ok()?;
        IUnknown::from_raw_checked(result)
    }
}

trait FromRawChecked: Sized {
    unsafe fn from_raw_checked(raw: *mut c_void) -> Result<Self>;
}

impl FromRawChecked for IUnknown {
    unsafe fn from_raw_checked(raw: *mut c_void) -> Result<Self> {
        if raw.is_null() {
            return Err(windows::core::Error::empty());
        }
        Ok(unsafe { Self::from_raw(raw) })
    }
}

fn factory(class: &HSTRING, interface: &GUID) -> Result<IUnknown> {
    let mut result = std::ptr::null_mut();
    unsafe {
        let factory: IInspectable = RoGetActivationFactory(class)?;
        factory.query(interface, &raw mut result).ok()?;
        IUnknown::from_raw_checked(result)
    }
}

fn load(xaml: &str) -> Result<IUnknown> {
    type Load = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> HRESULT;
    let reader = factory(
        h!("Microsoft.UI.Xaml.Markup.XamlReader"),
        &XAML_READER_STATICS,
    )?;
    let xaml = HSTRING::from(xaml);
    let mut result = std::ptr::null_mut();
    unsafe {
        let call: Load = std::mem::transmute(function(&reader, LOAD));
        // A string is a single pointer.
        let text = std::mem::transmute_copy::<HSTRING, *mut c_void>(&xaml);
        call(reader.as_raw(), text, &raw mut result).ok()?;
        let object = IUnknown::from_raw_checked(result)?;
        let mut dictionary = std::ptr::null_mut();
        object
            .query(&RESOURCE_DICTIONARY, &raw mut dictionary)
            .ok()?;
        IUnknown::from_raw_checked(dictionary)
    }
}

/// Replaces our resources in the running application. Call it again after changing the
/// direction, then open the window anew.
pub fn install(right_to_left: bool) -> Result<()> {
    type Size = unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT;
    type RemoveAt = unsafe extern "system" fn(*mut c_void, u32) -> HRESULT;
    type Append = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT;
    thread_local!(static ADDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

    let dictionary = load(&resources(right_to_left))?;
    let statics = factory(h!("Microsoft.UI.Xaml.Application"), &APPLICATION_STATICS)?;
    unsafe {
        let application = get(&statics, CURRENT)?;
        let all = get(&get(&application, RESOURCES)?, MERGED_DICTIONARIES)?;
        if ADDED.replace(true) {
            let mut size = 0;
            let call: Size = std::mem::transmute(function(&all, VECTOR_SIZE));
            call(all.as_raw(), &raw mut size).ok()?;
            let call: RemoveAt = std::mem::transmute(function(&all, VECTOR_REMOVE_AT));
            call(all.as_raw(), size - 1).ok()?;
        }
        let call: Append = std::mem::transmute(function(&all, VECTOR_APPEND));
        call(all.as_raw(), dictionary.as_raw()).ok()
    }
}

fn resources(right_to_left: bool) -> String {
    // Dark1 fills controls in the light theme, Light2 in the dark theme.
    const ACCENT: [(&str, &str); 7] = [
        ("", "#D95F0E"),
        ("Dark1", "#CC5200"),
        ("Dark2", "#A84300"),
        ("Dark3", "#7A3100"),
        ("Light1", "#E8742B"),
        ("Light2", "#FF8F45"),
        ("Light3", "#FFB182"),
    ];
    let colours: String = ACCENT
        .iter()
        .map(|(name, value)| format!("<Color x:Key='SystemAccentColor{name}'>{value}</Color>"))
        .collect();
    // Logos and slides must not be mirrored. Their round frame has to share their direction,
    // or its edges get rough.
    let direction = if right_to_left {
        "<Style TargetType='Grid'><Setter Property='FlowDirection' Value='RightToLeft'/></Style>\
         <Style TargetType='RelativePanel'><Setter Property='FlowDirection' Value='LeftToRight'/></Style>"
    } else {
        ""
    };
    format!(
        "<ResourceDictionary xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' \
         xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml'>{colours}{direction}\
         </ResourceDictionary>"
    )
}
