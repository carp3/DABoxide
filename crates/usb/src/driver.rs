// SPDX-License-Identifier: GPL-2.0-or-later
//! Sets up `WinUSB` for the connected sticks. This driver is part of Windows and signed by
//! Microsoft, but Windows only uses it by itself for devices that ask for it.

use std::io::{Error, Result};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::GetWindowsDirectoryW;
use windows_sys::core::{BOOL, GUID};

/// Windows' name for its driver.
const WANTED: &str = r"USB\MS_COMP_WINUSB";
/// The class "Universal Serial Bus devices".
const CLASS: GUID = GUID::from_u128(0x88bae032_5a81_49f0_bc3d_a4ff138216d6);
const CLASS_TEXT: &str = "{88BAE032-5A81-49F0-BC3D-A4FF138216D6}";
/// How `libusb` finds the stick. Any fixed value will do.
const INTERFACE: &str = "{A2F0B6C4-6E0B-4D0C-9C43-0DAB0D1DE001}";

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// The texts in a list where each ends with a zero.
fn texts(data: &[u16]) -> impl Iterator<Item = String> + '_ {
    data.split(|&c| c == 0)
        .take_while(|part| !part.is_empty())
        .map(String::from_utf16_lossy)
}

fn check(result: BOOL) -> Result<()> {
    if result == 0 {
        Err(Error::last_os_error())
    } else {
        Ok(())
    }
}

/// All connected USB devices.
struct Devices(HDEVINFO);

impl Drop for Devices {
    fn drop(&mut self) {
        unsafe { SetupDiDestroyDeviceInfoList(self.0) };
    }
}

impl Devices {
    fn connected() -> Result<Self> {
        let usb = wide("USB");
        let all = unsafe {
            SetupDiGetClassDevsW(
                null(),
                usb.as_ptr(),
                null_mut(),
                DIGCF_PRESENT | DIGCF_ALLCLASSES,
            )
        };
        if all == INVALID_HANDLE_VALUE as HDEVINFO {
            return Err(Error::last_os_error());
        }
        Ok(Self(all))
    }

    fn iter(&self) -> impl Iterator<Item = SP_DEVINFO_DATA> + '_ {
        (0..).map_while(|index| {
            let mut device = SP_DEVINFO_DATA {
                cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
                ..Default::default()
            };
            (unsafe { SetupDiEnumDeviceInfo(self.0, index, &raw mut device) } != 0)
                .then_some(device)
        })
    }

    fn property(&self, device: &SP_DEVINFO_DATA, which: u32) -> Vec<String> {
        let mut data = [0_u16; 2048];
        let read = unsafe {
            SetupDiGetDeviceRegistryPropertyW(
                self.0,
                device,
                which,
                null_mut(),
                data.as_mut_ptr().cast(),
                size_of_val(&data) as u32,
                null_mut(),
            )
        };
        if read == 0 {
            return Vec::new();
        }
        texts(&data).collect()
    }

    /// Whether this is the radio part of a stick.
    fn is_radio(&self, device: &SP_DEVINFO_DATA) -> bool {
        // The whole stick, when Windows shows its two parts one by one.
        let composite = self
            .property(device, SPDRP_SERVICE)
            .iter()
            .any(|s| s.eq_ignore_ascii_case("usbccgp"));
        !composite
            && self
                .property(device, SPDRP_HARDWAREID)
                .iter()
                .any(|id| radio_id(id))
    }

    /// Finds the driver in the file that comes with Windows. Looks among those of the
    /// device's class, or without a device, of the list's class.
    fn driver(&self, device: *mut SP_DEVINFO_DATA) -> Result<SP_DRVINFO_DATA_V2_W> {
        let mut options = SP_DEVINSTALL_PARAMS_W {
            cbSize: size_of::<SP_DEVINSTALL_PARAMS_W>() as u32,
            ..Default::default()
        };
        unsafe {
            check(SetupDiGetDeviceInstallParamsW(
                self.0,
                device,
                &raw mut options,
            ))?;
            options.Flags |= DI_ENUMSINGLEINF;
            options.FlagsEx |= DI_FLAGSEX_ALLOWEXCLUDEDDRVS;
            let length = GetWindowsDirectoryW(options.DriverPath.as_mut_ptr(), MAX_PATH) as usize;
            let file = wide(r"\INF\winusb.inf");
            options.DriverPath[length..length + file.len()].copy_from_slice(&file);
            check(SetupDiSetDeviceInstallParamsW(
                self.0,
                device,
                &raw const options,
            ))?;
            check(SetupDiBuildDriverInfoList(
                self.0,
                device,
                SPDIT_CLASSDRIVER,
            ))?;
        }
        for index in 0.. {
            let mut driver = SP_DRVINFO_DATA_V2_W {
                cbSize: size_of::<SP_DRVINFO_DATA_V2_W>() as u32,
                ..Default::default()
            };
            check(unsafe {
                SetupDiEnumDriverInfoW(self.0, device, SPDIT_CLASSDRIVER, index, &raw mut driver)
            })?;
            if self
                .driver_id(device, &driver)
                .is_some_and(|id| id.eq_ignore_ascii_case(WANTED))
            {
                return Ok(driver);
            }
        }
        unreachable!("the list ends with an error")
    }

    /// The first device that a driver is meant for.
    fn driver_id(
        &self,
        device: *const SP_DEVINFO_DATA,
        driver: &SP_DRVINFO_DATA_V2_W,
    ) -> Option<String> {
        // Aligned room for the details and the texts behind them.
        let mut room = vec![0_u64; 1024];
        let details = room.as_mut_ptr().cast::<SP_DRVINFO_DETAIL_DATA_W>();
        unsafe {
            (*details).cbSize = size_of::<SP_DRVINFO_DETAIL_DATA_W>() as u32;
            let read = SetupDiGetDriverInfoDetailW(
                self.0,
                device,
                driver,
                details,
                size_of_val(&*room) as u32,
                null_mut(),
            );
            if read == 0 {
                return None;
            }
            let first = (&raw const (*details).HardwareID).cast::<u16>();
            let start = first.addr() - room.as_ptr().addr();
            let length = (size_of_val(&*room) - start) / 2;
            texts(std::slice::from_raw_parts(first, length)).next()
        }
    }

    /// Notes in the registry under which name programs find the stick.
    fn name_interface(&self, device: &SP_DEVINFO_DATA) -> Result<()> {
        let mut value = wide(INTERFACE);
        value.push(0);
        unsafe {
            let mut key = SetupDiOpenDevRegKey(
                self.0,
                device,
                DICS_FLAG_GLOBAL,
                0,
                DIREG_DEV,
                KEY_SET_VALUE,
            );
            if key == INVALID_HANDLE_VALUE {
                key = SetupDiCreateDevRegKeyW(
                    self.0,
                    device,
                    DICS_FLAG_GLOBAL,
                    0,
                    DIREG_DEV,
                    null(),
                    null(),
                );
            }
            if key == INVALID_HANDLE_VALUE {
                return Err(Error::last_os_error());
            }
            let status = RegSetValueExW(
                key,
                wide("DeviceInterfaceGUIDs").as_ptr(),
                0,
                REG_MULTI_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as u32,
            );
            RegCloseKey(key);
            if status != 0 {
                return Err(Error::from_raw_os_error(status as i32));
            }
        }
        Ok(())
    }

    /// Starts the device again, so that the new name counts.
    fn restart(&self, device: &SP_DEVINFO_DATA) -> Result<()> {
        let change = SP_PROPCHANGE_PARAMS {
            ClassInstallHeader: SP_CLASSINSTALL_HEADER {
                cbSize: size_of::<SP_CLASSINSTALL_HEADER>() as u32,
                InstallFunction: DIF_PROPERTYCHANGE,
            },
            StateChange: DICS_PROPCHANGE,
            Scope: DICS_FLAG_CONFIGSPECIFIC,
            HwProfile: 0,
        };
        unsafe {
            check(SetupDiSetClassInstallParamsW(
                self.0,
                device,
                &raw const change.ClassInstallHeader,
                size_of::<SP_PROPCHANGE_PARAMS>() as u32,
            ))?;
            check(SetupDiCallClassInstaller(
                DIF_PROPERTYCHANGE,
                self.0,
                device,
            ))
        }
    }

    fn install(&self, mut device: SP_DEVINFO_DATA) -> Result<()> {
        // Windows lists only drivers of the class that a device has.
        let class = wide(CLASS_TEXT);
        check(unsafe {
            SetupDiSetDeviceRegistryPropertyW(
                self.0,
                &raw mut device,
                SPDRP_CLASSGUID,
                class.as_ptr().cast(),
                (class.len() * 2) as u32,
            )
        })?;
        device.ClassGuid = CLASS;
        let driver = self.driver(&raw mut device)?;
        let device = &device;
        self.name_interface(device)?;
        let mut reboot = 0;
        check(unsafe {
            DiInstallDevice(
                null_mut(),
                self.0,
                device,
                &raw const driver,
                0,
                &raw mut reboot,
            )
        })?;
        self.name_interface(device)?;
        self.restart(device)
    }
}

/// Recognises names like `USB\VID_0BDA&PID_2838&MI_00`.
fn radio_id(id: &str) -> bool {
    let id = id.to_ascii_uppercase();
    let number = |name: &str| {
        let start = id.find(name)? + name.len();
        u16::from_str_radix(id.get(start..start + 4)?, 16).ok()
    };
    let (Some(vendor), Some(product)) = (number("VID_"), number("PID_")) else {
        return false;
    };
    // The second part, if there is one, is for the remote control.
    (!id.contains("&MI_") || id.contains("&MI_00"))
        && librtlsdr_rs::find_known_device(vendor, product).is_some()
}

/// Sets up the driver for every connected stick. Needs administrator rights.
pub fn install() -> Result<()> {
    let devices = Devices::connected()?;
    let radios: Vec<_> = devices.iter().filter(|d| devices.is_radio(d)).collect();
    if radios.is_empty() {
        return Err(Error::other("no stick found"));
    }
    radios.into_iter().try_for_each(|d| devices.install(d))
}

/// Shows what [`install`] would work on, without changing anything.
pub fn check_only() -> Result<()> {
    let devices = Devices::connected()?;
    for device in devices.iter().filter(|d| devices.is_radio(d)) {
        println!(
            "stick: {}\ndriver: {}",
            devices.property(&device, SPDRP_HARDWAREID).join(" "),
            devices.property(&device, SPDRP_SERVICE).join(" "),
        );
    }
    let class = Devices(unsafe { SetupDiCreateDeviceInfoList(&CLASS, null_mut()) });
    let found = class.driver(null_mut())?;
    println!(
        "available: {}",
        texts(&found.Description).collect::<String>()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn recognises_sticks() {
        assert!(super::radio_id(r"USB\VID_0BDA&PID_2838&REV_0100&MI_00"));
        assert!(super::radio_id(r"USB\VID_0BDA&PID_2832"));
        assert!(!super::radio_id(r"USB\VID_0BDA&PID_2838&MI_01"));
        // A card reader by the same maker.
        assert!(!super::radio_id(r"USB\VID_0BDA&PID_0129"));
        assert!(!super::radio_id(r"USB\ROOT_HUB30"));
    }
}
