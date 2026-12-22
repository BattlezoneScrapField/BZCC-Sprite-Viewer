//! The folders of the game, its pictures, and putting a table into it.
//!
//! The game reads `Documents\My Games\Battlezone Combat Commander\addon` before
//! its own files. A table in a folder of ours there replaces its own without a
//! change to the game, and goes away with the folder.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::UI::Shell::{FOLDERID_Documents, SHGetKnownFolderPath};

use crate::picture::ENDINGS;
use crate::{tr, wide};

const FOLDER: &str = "BZCC Sprite Viewer";
/// Tells our folder from any other and says what is in it.
const NOTE: &str = "BZCC Sprite Viewer.txt";
const TABLE: &str = "sprite.stb";

/// `Documents\My Games\Battlezone Combat Commander`, once the game has run.
pub fn documents() -> Option<PathBuf> {
    let path = unsafe {
        let mut text: *mut u16 = null_mut();
        let found = SHGetKnownFolderPath(&FOLDERID_Documents, 0, null_mut(), &mut text) >= 0;
        let len = if found { (0..).take_while(|&i| *text.add(i) != 0).count() } else { 0 };
        let path = if found {
            String::from_utf16_lossy(std::slice::from_raw_parts(text, len))
        } else {
            String::new()
        };
        CoTaskMemFree(text as *const _);
        PathBuf::from(path)
    };
    Some(path.join(r"My Games\Battlezone Combat Commander")).filter(|p| p.is_dir())
}

fn registry(root: HKEY, key: &str, value: &str) -> Option<String> {
    let mut text = [0u16; 1024];
    let mut size = size_of_val(&text) as u32;
    let (key, value) = (wide(key), wide(value));
    let code = unsafe {
        let to = text.as_mut_ptr() as *mut _;
        RegGetValueW(root, key.as_ptr(), value.as_ptr(), RRF_RT_REG_SZ, null_mut(), to, &mut size)
    };
    let len = text.iter().position(|&c| c == 0)?;
    (code == 0 && len > 0).then(|| String::from_utf16_lossy(&text[..len]))
}

/// The folder `BZ2R` of the game in one of the Steam libraries.
pub fn installed_game() -> Option<PathBuf> {
    let steam = PathBuf::from(registry(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath")?);
    let list = fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")).unwrap_or_default();
    let mut libraries = libraries(&list);
    libraries.push(steam);
    libraries.into_iter().map(|l| l.join("steamapps/common/BZ2R")).find(|p| p.join("bz2r_res").is_dir())
}

/// Lines `"path" "D:\\Games"` of Steam's list.
fn libraries(list: &str) -> Vec<PathBuf> {
    list.lines()
        .filter_map(|l| l.trim().strip_prefix("\"path\"")?.trim().strip_prefix('"')?.strip_suffix('"'))
        .map(|p| PathBuf::from(p.replace(r"\\", r"\")))
        .collect()
}

/// The table of the game itself.
pub fn own_table(game: &Path) -> PathBuf {
    game.join("bz2r_res/interface").join(TABLE)
}

/// A file that a text table includes: beside it or among those of the game.
pub fn included(table: &Path, game: Option<&Path>, name: &str) -> Option<PathBuf> {
    let beside = table.with_file_name(name);
    let own = game.map(|g| g.join("bz2r_res/datapak").join(name));
    [Some(beside), own].into_iter().flatten().find(|p| p.is_file())
}

fn ending(path: &Path) -> Option<usize> {
    let end = path.extension()?.to_str()?;
    ENDINGS.iter().position(|e| e.eq_ignore_ascii_case(end))
}

/// Pictures by their names in small letters. An earlier folder goes first.
pub fn pictures(folders: &[PathBuf]) -> HashMap<String, PathBuf> {
    let mut found: HashMap<String, PathBuf> = HashMap::new();
    for folder in folders {
        let mut files = Vec::new();
        _ = walk(folder, &mut files);
        files.retain(|p| ending(p).is_some());
        // Stable: of the same kind the first stays.
        files.sort_by_key(|p| ending(p));
        for path in files {
            if let Some(name) = path.file_stem().and_then(|n| n.to_str()) {
                found.entry(name.to_lowercase()).or_insert(path);
            }
        }
    }
    found
}

/// The folder of the mod a table belongs to: its pictures may lie anywhere in it.
pub fn root(table: &Path) -> PathBuf {
    let shelf = |p: &Path| {
        let name = p.parent().and_then(|p| p.file_name()).unwrap_or_default();
        name == "624970" || name.eq_ignore_ascii_case("addon")
    };
    let beside = table.parent().unwrap_or(table);
    beside.ancestors().find(|p| shelf(p)).unwrap_or(beside).to_owned()
}

/// The table of a mod: the binary one goes first.
pub fn table_in(folder: &Path) -> Option<PathBuf> {
    let mut files = Vec::new();
    _ = walk(folder, &mut files);
    let named = |name: &str| {
        files.iter().find(|p| p.file_name().is_some_and(|n| n.eq_ignore_ascii_case(name))).cloned()
    };
    named(TABLE).or_else(|| named("sprite.txt"))
}

/// What an error of the disk means for the player.
fn explain(e: io::Error) -> String {
    match e.kind() {
        io::ErrorKind::PermissionDenied => {
            tr!("The files are in use. Close the game and try again.", "Файлы заняты. Закрой игру и повтори.")
                .into()
        }
        _ => e.to_string(),
    }
}

/// First beside the old one, so that a full disk leaves no half of a file.
pub fn write(path: &Path, data: &[u8]) -> Result<(), String> {
    let mut part = path.to_owned().into_os_string();
    part.push(".part");
    fs::write(&part, data)
        .and_then(|_| fs::rename(&part, path))
        .inspect_err(|_| _ = fs::remove_file(&part))
        .map_err(explain)
}

fn ours(docs: &Path) -> PathBuf {
    docs.join("addon").join(FOLDER)
}

/// Our table that is in the game now.
pub fn in_game(docs: &Path) -> Option<PathBuf> {
    let folder = ours(docs);
    Some(folder.join(TABLE)).filter(|p| p.is_file() && folder.join(NOTE).is_file())
}

/// Puts a table before that of the game.
pub fn install(docs: &Path, table: &[u8]) -> Result<(), String> {
    if let Some(other) = other(docs) {
        return Err(format!(
            "{} addon\\{other}. {}",
            tr!("There is already a sprite table in", "Таблица спрайтов уже есть в"),
            tr!("The game does not take two", "Две сразу игра не принимает")
        ));
    }
    let folder = ours(docs);
    let used = fs::read_dir(&folder).is_ok_and(|mut files| files.next().is_some());
    if used && !folder.join(NOTE).is_file() {
        return Err(format!(
            "addon\\{FOLDER}: {}",
            tr!("not made by this program", "папка не от этой программы")
        ));
    }
    let note = "Made by BZCC Sprite Viewer. This table replaces that of the game.\r\n\
                Take it out with the program, or close the game and delete this folder.\r\n\
                https://github.com/vacterro/BZCC-Sprite-Viewer\r\n";
    fs::create_dir_all(&folder).map_err(explain)?;
    write(&folder.join(NOTE), note.as_bytes())?;
    write(&folder.join(TABLE), table)
}

/// Back to the game's own table.
pub fn remove(docs: &Path) -> Result<(), String> {
    let folder = ours(docs);
    if !folder.join(NOTE).is_file() {
        return Ok(());
    }
    // Only what is ours, the table first: without it the folder does nothing.
    let gone = |name: &str| match fs::remove_file(folder.join(name)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(explain(e)),
        _ => Ok(()),
    };
    gone(TABLE)?;
    gone(NOTE)?;
    _ = fs::remove_dir(&folder);
    Ok(())
}

fn walk(folder: &Path, found: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            walk(&entry.path(), found)?;
        } else if kind.is_file() {
            found.push(entry.path());
        }
    }
    Ok(())
}

/// Another folder of `addon` with a table: the game does not take a name twice.
fn other(docs: &Path) -> Option<String> {
    let addon = docs.join("addon");
    let mut files = Vec::new();
    _ = walk(&addon, &mut files);
    let file = files.iter().find(|p| {
        !p.starts_with(ours(docs)) && p.file_name().is_some_and(|n| n.eq_ignore_ascii_case(TABLE))
    })?;
    Some(file.strip_prefix(&addon).ok()?.iter().next()?.to_string_lossy().into_owned())
}

/// A new folder with the time in its name.
pub fn new_folder(within: &Path) -> Result<PathBuf, String> {
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    let (y, mo, d, h, mi, s) = (t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
    let folder = within.join(format!("BZCC sprites {y}-{mo:02}-{d:02} {h:02}.{mi:02}.{s:02}"));
    fs::create_dir(&folder).map_err(explain)?;
    Ok(folder)
}

/// A name that Windows takes for a file.
pub fn file_name(name: &str) -> String {
    name.chars().map(|c| if c < ' ' || r#"\/:*?"<>|"#.contains(c) { '_' } else { c }).collect()
}
