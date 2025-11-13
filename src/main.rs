#![windows_subsystem = "windows"]
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

use windows::Win32::Foundation::HANDLE;
use windows::core::PCWSTR;
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::{DeviceIoControl};
use windows::Win32::System::Ioctl::{IOCTL_STORAGE_EJECT_MEDIA};
use windows::Win32::Foundation::GENERIC_READ;

/// Opens the CD/DVD tray for the given drive letter by sending the
/// IOCTL_STORAGE_EJECT_MEDIA control code to the device.
///
/// This function constructs a device path of the form "\\.\X:" (where X is
/// the provided `drive_letter`), opens the device with CreateFileW and then
/// issues DeviceIoControl to eject the media.
///
/// Parameters:
/// - `drive_letter`: ASCII drive letter (e.g. 'D'). Only the letter character
///   is used; pass a capital or lowercase alphabetical character.
///
/// Returns:
/// - `Ok(())` when the eject request was successfully sent.
/// - `Err(windows::core::Error)` when an underlying Win32 API call fails
///   (CreateFileW or DeviceIoControl). Errors from the `windows` crate are
///   propagated directly.
///
/// Safety and platform notes:
/// - This code uses raw Win32 APIs and therefore contains an `unsafe` block.
/// - It only runs on Windows; compiling or running on other OSes is not supported.
/// - The target device must be a CD/DVD or a device that supports
///   IOCTL_STORAGE_EJECT_MEDIA. If the target drive does not support eject,
///   DeviceIoControl will fail with an appropriate error.
/// - The function currently opens a device handle. To avoid leaking OS handles,
///   ensure the handle is closed (for example by calling CloseHandle or using
///   a safe wrapper) if you modify this function to persist handles longer
///   than the call scope.
///
/// Usage example:
/// - Call `open_cd_tray('D')` to request eject of drive D.
/// - Check the returned Result to handle failures (access denied, invalid
///   drive letter, no media, etc.).
///
/// Implementation tips:
/// - Consider validating `drive_letter` to be A–Z or a–z before constructing
///   the device path.
/// - Consider adding a small retry/backoff or user-visible error handling
///   when DeviceIoControl returns recoverable errors (e.g. device busy).
/// - If integrating into a long-running program, avoid tight indefinite loops;
///   add a delay or an exit condition to prevent busy-waiting and excessive CPU usage.
/// Entry point that repeatedly attempts to open a CD tray.
///
/// The provided `main` in the selection runs an infinite loop calling
/// `open_cd_tray('D')` and printing the result. This is useful for testing
/// but not recommended for production because it creates a busy loop and
/// repeatedly opens handles without delay.
///
/// Recommendations:
/// - Remove the infinite loop or add a sleep/delay between iterations.
/// - Limit the number of retries or provide a user-triggered action instead
///   of a continuously running loop.
/// - Propagate or log errors in a user-friendly way rather than printing raw
///   debug output.
fn open_cd_tray(drive_letter: char) -> windows::core::Result<()> {
    let path: String = format!("\\\\.\\{}:", drive_letter);
    let wide: Vec<u16> = OsStr::new(&path).encode_wide().chain(std::iter::once(0)).collect();

    unsafe {
        // CreateFileW expects a PCWSTR (pointer to wide string)
        let filename: PCWSTR = PCWSTR(wide.as_ptr());

        // CreateFileW returns Result<HANDLE> from the windows crate; propagate errors with `?`.
        let handle: HANDLE = CreateFileW(
            filename,
            GENERIC_READ.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )?;

        // Prepare bytes returned as a u32 and call DeviceIoControl. It returns a Result<()> so `?` will
        // propagate any failure as an Err from this function.
        let mut bytes_returned: u32 = 0;
        DeviceIoControl(
            handle,
            IOCTL_STORAGE_EJECT_MEDIA,
            None,
            0,
            None,
            0,
            Some(&mut bytes_returned),
            None,
        )?;
    }

    Ok(())
}

fn main() {
    // Not necessarily a loop, unless you are running a program to ragebait someone.
    loop {
        // ASCII drive letter (e.g. 'D'). Only the letter character is used; pass a capital or lowercase alphabetical character.
        match open_cd_tray('D') {
            Ok(_) => println!("CD tray opened!"),
            Err(e) => println!("Error: {:?}", e),
        }
    }
}