//! Small Windows services: one running copy, waking the interface, colours of the taskbar,
//! opening links and choosing files.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONULL, MonitorFromRect};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, Result, w};

/// Something that happened on another thread, for the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Wake {
    /// The radio's state changed.
    Changed = WM_APP + 1,
    /// Someone started the app again.
    Show = WM_APP + 2,
    /// The taskbar became light or dark.
    Theme = WM_APP + 3,
    /// The stick has a driver now.
    DriverReady = WM_APP + 4,
    DriverFailed = WM_APP + 5,
    /// The installer is about to replace the program.
    Quit = WM_CLOSE,
}

/// An invisible window that carries messages to the interface's thread.
#[derive(Clone, Copy)]
struct Post(HWND);

// SAFETY: any thread may post messages to a window.
unsafe impl Send for Post {}
unsafe impl Sync for Post {}

static POST: OnceLock<Post> = OnceLock::new();

type Handler = Box<dyn Fn(Wake)>;

thread_local! {
    static HANDLER: std::cell::RefCell<Option<Handler>> =
        const { std::cell::RefCell::new(None) };
}

/// Calls the handler on this thread whenever another one calls [`wake`].
pub fn on_wake(handler: impl Fn(Wake) + 'static) -> Result<()> {
    unsafe extern "system" fn receive(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        let wake = [
            Wake::Changed,
            Wake::Show,
            Wake::Theme,
            Wake::DriverReady,
            Wake::DriverFailed,
            Wake::Quit,
        ]
        .into_iter()
        .find(|&m| m as u32 == message);
        // Windows tells every window when colours change, with this name.
        let theme = message == WM_SETTINGCHANGE
            && l.0 != 0
            && unsafe { PCWSTR(l.0 as *const u16).to_string() }
                .is_ok_and(|name| name == "ImmersiveColorSet");
        if let Some(wake) = wake.or(theme.then_some(Wake::Theme)) {
            HANDLER.with_borrow(|handler| {
                if let Some(handler) = handler {
                    handler(wake);
                }
            });
            return LRESULT(0);
        }
        unsafe { DefWindowProcW(window, message, w, l) }
    }
    HANDLER.set(Some(Box::new(handler)));
    let class = w!("DABoxide messages");
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(receive),
            hInstance: instance,
            lpszClassName: class,
            ..Default::default()
        });
        // An ordinary window that is never shown: message-only windows get no news about
        // changed colours.
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class,
            w!(""),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )?;
        let _ = POST.set(Post(window));
    }
    Ok(())
}

/// Tells the interface about something, from any thread.
pub fn wake(message: Wake) {
    if let Some(post) = POST.get() {
        let _ = unsafe { PostMessageW(Some(post.0), message as u32, WPARAM(0), LPARAM(0)) };
    }
}

/// Makes sure that the app runs only once. Returns false if it was running already, after
/// asking that one to show its window.
pub fn first() -> bool {
    unsafe {
        let Ok(event) = CreateEventW(None, false, false, w!("Local\\DABoxide.Show")) else {
            return true;
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // Otherwise its window could only blink in the taskbar.
            let _ = AllowSetForegroundWindow(ASFW_ANY);
            let _ = SetEvent(event);
            return false;
        }
        let event = event.0 as usize;
        std::thread::spawn(move || {
            let event = HANDLE(event as *mut _);
            while WaitForSingleObject(event, INFINITE) == WAIT_OBJECT_0 {
                wake(Wake::Show);
            }
        });
    }
    true
}

/// Whether the taskbar is light, so that the icon on it must be black.
pub fn light_taskbar() -> bool {
    let mut value = 0_u32;
    let mut size = 4;
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&raw mut size),
        )
    };
    read.is_ok() && value != 0
}

/// The name under which Windows groups our windows and knows the app in its media controls.
pub fn identify() {
    let _ = unsafe { SetCurrentProcessExplicitAppUserModelID(w!("io.github.carp3.DABoxide")) };
}

/// Opens a web page, or a file with its usual program.
pub fn open(address: &str) {
    let address = HSTRING::from(address);
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &address,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// Lets the program that talks to the stick set up its driver. Windows asks for permission.
pub fn install_driver(helper: &Path) {
    let helper = HSTRING::from(helper);
    std::thread::spawn(move || unsafe {
        let mut run = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            lpVerb: w!("runas"),
            lpFile: PCWSTR(helper.as_ptr()),
            lpParameters: w!("install-driver"),
            nShow: SW_HIDE.0,
            ..Default::default()
        };
        if let Err(error) = ShellExecuteExW(&raw mut run) {
            // Nothing happens when the person says no.
            if error.code() != ERROR_CANCELLED.to_hresult() {
                wake(Wake::DriverFailed);
            }
            return;
        }
        WaitForSingleObject(run.hProcess, INFINITE);
        let mut code = 1;
        let _ = GetExitCodeProcess(run.hProcess, &raw mut code);
        let _ = CloseHandle(run.hProcess);
        wake(if code == 0 {
            Wake::DriverReady
        } else {
            Wake::DriverFailed
        });
    });
}

/// Whether a window with this place would be visible on any screen.
pub fn on_screen(x: i32, y: i32, width: i32, height: i32) -> bool {
    let place = RECT {
        left: x,
        top: y,
        right: x + width,
        bottom: y + height,
    };
    !unsafe { MonitorFromRect(&raw const place, MONITOR_DEFAULTTONULL) }.is_invalid()
}

/// Shows the program's own icon for a window, in the taskbar and when switching windows.
pub fn set_icon(window: isize) {
    let window = HWND(window as *mut _);
    unsafe {
        let Ok(program) = GetModuleHandleW(None) else {
            return;
        };
        let dpi = GetDpiForWindow(window);
        for (kind, size) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
            let size = GetSystemMetricsForDpi(size, dpi);
            // The build script gives the icon this number.
            let number = PCWSTR(std::ptr::without_provenance(1));
            let icon = LoadImageW(
                Some(program.into()),
                number,
                IMAGE_ICON,
                size,
                size,
                LR_SHARED,
            );
            if let Ok(icon) = icon {
                let _ = SendMessageW(
                    window,
                    WM_SETICON,
                    Some(WPARAM(kind as usize)),
                    Some(LPARAM(icon.0 as isize)),
                );
            }
        }
    }
}

pub fn is_minimised(window: isize) -> bool {
    unsafe { IsIconic(HWND(window as *mut _)) }.as_bool()
}

/// Lets the person choose a picture.
pub fn choose_picture(owner: isize, title: &str) -> Option<PathBuf> {
    let choose = || -> Result<PathBuf> {
        unsafe {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            dialog.SetTitle(&HSTRING::from(title))?;
            dialog.SetFileTypes(&[COMDLG_FILTERSPEC {
                pszName: w!("PNG, JPEG"),
                pszSpec: w!("*.png;*.jpg;*.jpeg;*.gif;*.bmp;*.webp"),
            }])?;
            dialog.Show(Some(HWND(owner as *mut _)))?;
            let name = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let path = name.to_string();
            CoTaskMemFree(Some(name.0.cast()));
            Ok(PathBuf::from(path?))
        }
    };
    choose().ok()
}

/// Writes a file that is part of the program, unless it is there already.
pub fn unpack(folder: &Path, name: &str, data: &[u8]) -> PathBuf {
    let path = folder.join(name);
    if std::fs::read(&path).ok().as_deref() != Some(data) {
        let _ = std::fs::create_dir_all(folder);
        let _ = std::fs::write(&path, data);
    }
    path
}
