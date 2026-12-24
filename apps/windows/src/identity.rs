//! The app's name in Windows: in the media controls, and for notifications. Without an
//! entry in the registry, Windows calls the app "unknown".

use crate::system::{Wake, wake};
use std::path::Path;
use windows::Data::Xml::Dom::XmlElement;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows::core::{HSTRING, Interface, PCWSTR, Result, w};

const ID: PCWSTR = w!("io.github.carp3.DABoxide");
const KEY: PCWSTR = w!("Software\\Classes\\AppUserModelId\\io.github.carp3.DABoxide");

/// Introduces the app to Windows, until [`leave`].
pub fn introduce(icon: &Path) {
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(ID);
        for (name, value) in [
            (w!("DisplayName"), HSTRING::from("DABoxide")),
            (w!("IconUri"), HSTRING::from(icon)),
        ] {
            let _ = RegSetKeyValueW(
                HKEY_CURRENT_USER,
                KEY,
                name,
                REG_SZ.0,
                Some(value.as_ptr().cast()),
                (value.len() as u32 + 1) * 2,
            );
        }
    }
}

/// Takes everything back, so that the portable version leaves no traces.
pub fn leave() {
    unsafe {
        if let Ok(history) = ToastNotificationManager::History() {
            let _ = history.ClearWithId(&ID.to_hstring());
        }
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, KEY);
    }
}

/// Shows a silent notification. A click on it opens the window.
pub fn notify(title: &str, text: &str) -> Result<()> {
    let content = ToastNotificationManager::GetTemplateContent(ToastTemplateType::ToastText02)?;
    let lines = content.GetElementsByTagName(&HSTRING::from("text"))?;
    for (n, line) in [title, text].into_iter().enumerate() {
        lines
            .Item(n as u32)?
            .AppendChild(&content.CreateTextNode(&HSTRING::from(line))?)?;
    }
    let audio = content.CreateElement(&HSTRING::from("audio"))?;
    audio.SetAttribute(&HSTRING::from("silent"), &HSTRING::from("true"))?;
    content
        .DocumentElement()?
        .cast::<XmlElement>()?
        .AppendChild(&audio)?;
    let toast = ToastNotification::CreateToastNotification(&content)?;
    toast.Activated(&TypedEventHandler::new(|_, _| {
        wake(Wake::Show);
        Ok(())
    }))?;
    let notifier =
        ToastNotificationManager::CreateToastNotifierWithId(&unsafe { ID.to_hstring() })?;
    notifier.Show(&toast)
}
