#![windows_subsystem = "windows"]

use std::env;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::thread;
use std::time::Duration;

const MB_OK: u32 = 0x0000_0000;
const MB_ICONERROR: u32 = 0x0000_0010;

#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(
        hwnd: *mut core::ffi::c_void,
        text: *const u16,
        caption: *const u16,
        utype: u32,
    ) -> i32;
}

fn show_error(message: &str) -> ! {
    let title: Vec<u16> = "PES Quick Launcher"
        .encode_utf16()
        .chain(core::iter::once(0))
        .collect();
    let body: Vec<u16> = message
        .encode_utf16()
        .chain(core::iter::once(0))
        .collect();
    unsafe {
        MessageBoxW(
            core::ptr::null_mut(),
            body.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
    process::exit(1);
}

fn find_exe(base_dir: &Path, candidates: &[&str]) -> Option<PathBuf> {
    candidates
        .iter()
        .map(|rel| base_dir.join(rel))
        .find(|p| p.is_file())
}

fn launch(exe_path: &Path) {
    let work_dir = exe_path
        .parent()
        .unwrap_or_else(|| show_error("Failed to determine executable directory."));
    if let Err(err) = Command::new(exe_path).current_dir(work_dir).spawn() {
        show_error(&format!(
            "Failed to launch {}:\n{}",
            exe_path.display(),
            err
        ));
    }
}

fn main() {
    let exe_path = env::current_exe()
        .unwrap_or_else(|err| show_error(&format!("Failed to locate launcher path:\n{}", err)));
    let base_dir = exe_path
        .parent()
        .unwrap_or_else(|| show_error("Failed to determine launcher directory."));

    let sider_path = find_exe(base_dir, &["sider.exe", r"sider\sider.exe"]).unwrap_or_else(|| {
        show_error("Could not find sider.exe.\nPlace PESQuickLauncher.exe in your PES 2017 folder.")
    });
    let pes_path = find_exe(base_dir, &["PES2017.exe"]).unwrap_or_else(|| {
        show_error(
            "Could not find PES2017.exe.\nPlace PESQuickLauncher.exe in your PES 2017 folder.",
        )
    });

    launch(&sider_path);
    thread::sleep(Duration::from_millis(300));
    launch(&pes_path);
}