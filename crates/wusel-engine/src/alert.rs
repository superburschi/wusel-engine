// SPDX-License-Identifier: GPL-3.0-or-later

//! A message in a window of the system's own, for when there is none of ours: the program could not
//! start, or the first start of all has ended by itself. On Linux `zenity` shows it; where that is
//! missing, nothing is seen, and a question is answered with no.

const TITLE: &str = "Wusel Engine";

/// Whoever started it from a terminal reads it there.
#[cfg(not(windows))]
fn has_terminal() -> bool {
    std::io::IsTerminal::is_terminal(&std::io::stderr())
}

/// Shows `text` and waits until it is read.
#[cfg(any(windows, target_os = "linux"))]
pub fn say(text: &str) {
    #[cfg(not(windows))]
    if has_terminal() {
        return;
    }
    _ = shown(text, rfd::MessageLevel::Error).set_buttons(rfd::MessageButtons::Ok).show();
}

/// Yes or no.
#[cfg(any(windows, target_os = "linux"))]
pub fn ask(text: &str) -> bool {
    shown(text, rfd::MessageLevel::Warning).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes
}

#[cfg(any(windows, target_os = "linux"))]
fn shown(text: &str, level: rfd::MessageLevel) -> rfd::MessageDialog {
    rfd::MessageDialog::new().set_level(level).set_title(TITLE).set_description(text)
}

#[cfg(target_os = "macos")]
pub fn say(text: &str) {
    if !has_terminal() {
        _ = told(&["display dialog (item 1 of argv) with title (item 2 of argv) buttons {\"OK\"} default button 1 with icon stop"], &[text, TITLE]);
    }
}

#[cfg(target_os = "macos")]
pub fn ask(text: &str) -> bool {
    let line = "display dialog (item 1 of argv) with title (item 2 of argv) buttons {item 4 of argv, item 3 of argv} default button 2 with icon caution";
    let same = "if button returned of result is not item 3 of argv then error number -128";
    told(&[line, same], &[text, TITLE, &tr!("alert-yes"), &tr!("alert-no")])
}

/// (what is said is an argument, no part of the script)
#[cfg(target_os = "macos")]
fn told(script: &[&str], words: &[&str]) -> bool {
    let lines = ["on run argv", "activate"].iter().chain(script).chain(&["end run"]).flat_map(|l| ["-e", *l]);
    let done = std::process::Command::new("osascript").args(lines).args(words).stdin(std::process::Stdio::null()).output();
    done.is_ok_and(|d| d.status.success())
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn say(_: &str) {}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn ask(_: &str) -> bool {
    false
}
