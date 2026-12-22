//! The sprite table: `sprite.stb`, which the game reads, and `sprite.txt`, from
//! which its authors made it with `datapak\sprite.pl`.

use std::path::{Path, PathBuf};

use crate::tr;

/// Left, top, width, height of a sprite, then width and height of its sheet in
/// the same units. A sheet of 128 units may be a picture of 512 pixels.
pub type Frame = [u16; 6];

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Sprite {
    pub name: String,
    /// Name of the sheet, without a folder and an ending.
    pub file: String,
    pub frame: Frame,
    pub flags: u32,
}

const NAME: usize = 32;
const FILE: usize = 8;
const RECORD: usize = NAME + FILE + 6 * 2 + 4;

pub struct Table {
    pub sprites: Vec<Sprite>,
    text: Option<Text>,
}

/// A table that was read from a text keeps everything else that stands in it.
struct Text {
    lines: Vec<String>,
    places: Vec<Place>,
    missing: Option<String>,
}

/// Where a sprite stands in a text.
enum Place {
    Line(usize),
    /// In an included file, which is not ours to change.
    Other(String, Sprite),
}

/// Every byte is one letter, so that any file comes back as it was.
fn letters(data: &[u8]) -> String {
    data.iter().map(|&b| b as char).collect()
}
fn bytes(text: &str) -> Vec<u8> {
    text.chars().map(|c| u8::try_from(c).unwrap_or(b'?')).collect()
}

fn until_zero(data: &[u8]) -> String {
    letters(data.split(|&b| b == 0).next().unwrap_or_default())
}

/// `"name" file 0 0 32 32 128 128 0x40650000`, and where the numbers stand.
fn parse_line(line: &str) -> Option<(Sprite, Vec<(usize, usize)>)> {
    let start = line.find(|c: char| !c.is_whitespace())?;
    let rest = line[start..].strip_prefix('"')?;
    let name = &rest[..rest.find('"')?];
    let mut at = start + name.len() + 2;
    let mut parts = Vec::new();
    while parts.len() < 8 {
        let from = at + line[at..].find(|c: char| !c.is_whitespace())?;
        let to = line[from..].find(char::is_whitespace).map_or(line.len(), |n| from + n);
        parts.push((from, to));
        at = to;
    }
    let part = |i: usize| &line[parts[i].0..parts[i].1];
    let mut frame = [0; 6];
    for (i, n) in frame.iter_mut().enumerate() {
        *n = part(i + 1).parse().ok()?;
    }
    let flags = u32::from_str_radix(part(7).strip_prefix("0x")?, 16).ok()?;
    // The game keeps this many letters and no more.
    let cut = |s: &str, n: usize| s.chars().take(n).collect();
    let sprite = Sprite { name: cut(name, NAME), file: cut(part(0), FILE), frame, flags };
    parts.remove(0);
    Some((sprite, parts))
}

fn included(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix("@include")?.trim_start().strip_prefix('"')?;
    rest.split('"').next()
}

impl Table {
    pub fn empty() -> Table {
        Table { sprites: Vec::new(), text: None }
    }

    /// `find` looks for a file that a text includes.
    pub fn read(path: &Path, find: impl Fn(&str) -> Option<PathBuf>) -> Result<Table, String> {
        let data = std::fs::read(path).map_err(|e| e.to_string())?;
        let is_text = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt"));
        let table = if is_text { Table::from_text(&data, find) } else { Table::from_binary(&data) };
        table.filter(|t| !t.sprites.is_empty()).ok_or_else(|| {
            tr!("This is not a sprite table of the game.", "Это не таблица спрайтов игры.").into()
        })
    }

    pub fn from_binary(data: &[u8]) -> Option<Table> {
        let (records, rest) = data.as_chunks::<RECORD>();
        let sprites: Vec<Sprite> = records
            .iter()
            .map(|r| {
                let short = |i: usize| u16::from_le_bytes([r[40 + 2 * i], r[41 + 2 * i]]);
                Sprite {
                    name: until_zero(&r[..NAME]),
                    file: until_zero(&r[NAME..NAME + FILE]),
                    frame: std::array::from_fn(short),
                    flags: u32::from_le_bytes([r[52], r[53], r[54], r[55]]),
                }
            })
            .collect();
        let sound = |s: &Sprite| {
            let plain = |s: &str| !s.is_empty() && s.chars().all(|c| c >= ' ');
            plain(&s.name) && plain(&s.file)
        };
        (rest.is_empty() && sprites.iter().all(sound)).then_some(Table { sprites, text: None })
    }

    pub fn from_text(data: &[u8], find: impl Fn(&str) -> Option<PathBuf>) -> Option<Table> {
        let lines: Vec<String> = letters(data).split_inclusive('\n').map(str::to_owned).collect();
        let mut table = Table { sprites: Vec::new(), text: None };
        let mut text = Text { lines: Vec::new(), places: Vec::new(), missing: None };
        for (i, line) in lines.iter().enumerate() {
            if let Some((sprite, _)) = parse_line(line) {
                table.sprites.push(sprite);
                text.places.push(Place::Line(i));
            } else if let Some(name) = included(line) {
                match find(name).and_then(|p| std::fs::read(p).ok()) {
                    Some(more) => {
                        for (sprite, _) in letters(&more).lines().filter_map(parse_line) {
                            text.places.push(Place::Other(name.to_owned(), sprite.clone()));
                            table.sprites.push(sprite);
                        }
                    }
                    None => text.missing = Some(name.to_owned()),
                }
            }
        }
        text.lines = lines;
        table.text = Some(text);
        Some(table)
    }

    /// A file that the text includes and that was not found.
    pub fn missing(&self) -> Option<&str> {
        self.text.as_ref()?.missing.as_deref()
    }

    /// What the game reads.
    pub fn binary(&self) -> Result<Vec<u8>, String> {
        if let Some(name) = self.missing() {
            return Err(format!(
                "{name}: {}",
                tr!(
                    "the text includes this file, but it is not there. Its sprites would be lost",
                    "текст включает этот файл, но его нет. Его спрайты потерялись бы"
                )
            ));
        }
        let mut data = Vec::with_capacity(self.sprites.len() * RECORD);
        for s in &self.sprites {
            for (text, size) in [(&s.name, NAME), (&s.file, FILE)] {
                let mut part = bytes(text);
                part.resize(size, 0);
                data.extend(part);
            }
            data.extend(s.frame.iter().flat_map(|n| n.to_le_bytes()));
            data.extend(s.flags.to_le_bytes());
        }
        Ok(data)
    }

    /// The text for people. In a text that was read only the changed numbers change.
    pub fn as_text(&self) -> Result<Vec<u8>, String> {
        let Some(text) = &self.text else { return Ok(self.new_text()) };
        let mut lines = text.lines.clone();
        for (sprite, place) in self.sprites.iter().zip(&text.places) {
            let line = match place {
                Place::Line(i) => &mut lines[*i],
                Place::Other(_, same) if same == sprite => continue,
                Place::Other(file, _) => {
                    let text = tr!(
                        "stands in another file. Save the table as .stb",
                        "записан в другом файле. Сохрани таблицу как .stb"
                    );
                    return Err(format!("{} {text}: {file}", sprite.name));
                }
            };
            let Some((old, parts)) = parse_line(line) else { continue };
            // From the end, so that the places before stay right.
            if old.flags != sprite.flags {
                line.replace_range(parts[6].0..parts[6].1, &format!("0x{:08x}", sprite.flags));
            }
            for i in (0..6).rev() {
                if old.frame[i] != sprite.frame[i] {
                    line.replace_range(parts[i].0..parts[i].1, &sprite.frame[i].to_string());
                }
            }
        }
        Ok(bytes(&lines.concat()))
    }

    fn new_text(&self) -> Vec<u8> {
        let mut text = String::from("sprite_table\r\n\r\n# Name\tFile\tU\tV\tW\tH\tTW\tTH\tFlags\r\n");
        let mut file = "";
        for s in &self.sprites {
            if s.file != file {
                file = &s.file;
                text += "\r\n";
            }
            let numbers = s.frame.map(|n| n.to_string()).join("\t");
            text += &format!("\"{}\"\t{file}\t{numbers}\t0x{:08x}\r\n", s.name, s.flags);
        }
        bytes(&text)
    }
}
