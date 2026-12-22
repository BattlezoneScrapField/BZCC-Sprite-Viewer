//! What the window shows and what its buttons do.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::sight::Sight;
use crate::colours::Colours;
use crate::picture::Picture;
use crate::settings::Settings;
use crate::table::{Frame, Sprite, Table};
use crate::{game, i18n, tr};

/// Number of the flags after the six numbers of a frame.
pub const FLAGS: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Search,
    /// A number of the chosen sprite.
    Number(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Knob {
    Brightness,
    Contrast,
    Saturation,
    Gamma,
    Hue,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// A row of the list.
    Row(usize),
    Field(Field),
    /// Moves a number of the frame.
    Nudge(usize, i32),
    /// One step up or down; zero sets the usual value.
    Step(Knob, i32),
    Invert,
    ResetColours,
    ResetSprite,
    Undo,
    /// The whole sheet or the chosen sprite only.
    Whole,
    /// What is seen behind the picture.
    Behind,
    /// Bigger or smaller; zero fits it into the window.
    Zoom(i32),
    Open,
    ShowFile,
    Refresh,
    Install,
    Remove,
    SaveTable,
    SavePng,
    SaveAll,
    Copy,
    Language,
    Yes,
    No,
    Minimize,
    Maximize,
    Close,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Ask {
    Table,
    /// Where to put all pictures.
    Folder,
    /// A picture or a table to save, with a name for it.
    SavePng(String),
    SaveTable(String),
}

/// What only the window can do.
pub enum Later {
    Pick(Ask),
    Copy(Picture, String),
    Show(PathBuf),
    Minimize,
    Maximize,
    Close,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Plain,
    Good,
    Bad,
}

/// What waits for a yes, because changes would be lost.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Question {
    Close,
    Open(PathBuf),
}

pub struct Sheet {
    pub file: String,
    pub sprites: Vec<usize>,
    pub open: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Row {
    Sheet(usize),
    Sprite(usize),
}

/// What the mouse holds.
enum Grip {
    Picture((i32, i32)),
    /// Which sides of the frame move, and how it was.
    Frame {
        sides: [bool; 4],
        from: (i32, i32),
        was: Sprite,
    },
}

pub struct App {
    pub settings: Settings,
    pub table: Table,
    /// The table as it was read.
    first: Vec<Sprite>,
    /// Where it is from, when it is not that of the game.
    pub other: Option<PathBuf>,
    pub sheets: Vec<Sheet>,
    pub rows: Vec<Row>,
    pub search: String,
    pub typing: Field,
    /// What is typed into a number, before it makes sense.
    draft: Option<String>,
    pub sheet: usize,
    pub chosen: Option<usize>,
    whole: bool,
    pub sight: Sight,
    /// Pictures by their names.
    files: HashMap<String, PathBuf>,
    source: Option<(PathBuf, Rc<Picture>)>,
    /// What is drawn: the sheet or a part of it, in the chosen colours.
    pub shown: Option<Picture>,
    /// Why there is nothing to draw.
    pub problem: String,
    pub colours: Colours,
    pub message: (Tone, String),
    pub question: Option<Question>,
    pub in_game: bool,
    pub docs: Option<PathBuf>,
    pub game: Option<PathBuf>,
    undo: Vec<(usize, Sprite)>,
    /// Goes on with the last change, so that one undo takes back all of it.
    same_change: bool,
    saved: bool,
    grip: Option<Grip>,
    moved: bool,
}

impl App {
    pub fn new(settings: Settings, docs: Option<PathBuf>, game: Option<PathBuf>) -> App {
        i18n::set(settings.russian);
        let mut app = App {
            settings,
            table: Table::empty(),
            first: Vec::new(),
            other: None,
            sheets: Vec::new(),
            rows: Vec::new(),
            search: String::new(),
            typing: Field::Search,
            draft: None,
            sheet: 0,
            chosen: None,
            whole: false,
            sight: Sight::default(),
            files: HashMap::new(),
            source: None,
            shown: None,
            problem: String::new(),
            colours: Colours::default(),
            message: (Tone::Plain, String::new()),
            question: None,
            in_game: false,
            docs,
            game,
            undo: Vec::new(),
            same_change: false,
            saved: true,
            grip: None,
            moved: false,
        };
        app.open_game();
        app
    }

    fn say(&mut self, tone: Tone, text: impl Into<String>) {
        self.message = (tone, text.into());
    }

    // ---- Tables ---------------------------------------------------------

    /// The table of the game with the changes that are in it already.
    fn open_game(&mut self) {
        let Some(game) = self.game.clone() else { return };
        let path = game::own_table(&game);
        match Table::read(&path, |_| None) {
            Ok(table) => {
                self.take(table, None, vec![game.join("bz2r_res")]);
                let ours = self.docs.as_deref().and_then(game::in_game);
                self.in_game = ours.is_some();
                if let Some(ours) = ours.and_then(|p| Table::read(&p, |_| None).ok()) {
                    let changed: HashMap<&str, &Sprite> =
                        ours.sprites.iter().map(|s| (s.name.as_str(), s)).collect();
                    for sprite in &mut self.table.sprites {
                        if let Some(s) = changed.get(sprite.name.as_str()).filter(|s| s.file == sprite.file) {
                            *sprite = (*s).clone();
                        }
                    }
                    self.refresh();
                }
            }
            Err(e) => self.say(Tone::Bad, format!("{}: {e}", path.display())),
        }
    }

    /// A table or the folder of a mod.
    pub fn open(&mut self, path: &Path) {
        if self.saved {
            self.read(path);
        } else {
            self.question = Some(Question::Open(path.to_owned()));
        }
    }

    fn read(&mut self, path: &Path) {
        let found = if path.is_dir() { game::table_in(path) } else { Some(path.to_owned()) };
        let Some(file) = found else {
            let text = tr!("No sprite.stb or sprite.txt in", "Нет sprite.stb или sprite.txt в");
            return self.say(Tone::Bad, format!("{text} {}", path.display()));
        };
        if self.game.as_deref().is_some_and(|g| game::own_table(g) == file) {
            return self.open_game();
        }
        match Table::read(&file, |name| game::included(&file, self.game.as_deref(), name)) {
            Ok(table) => {
                let mut folders = vec![if path.is_dir() { path.to_owned() } else { game::root(&file) }];
                folders.extend(self.game.iter().map(|g| g.join("bz2r_res")));
                let missing = table.missing().map(str::to_owned);
                self.take(table, Some(file), folders);
                if let Some(name) = missing {
                    let text = tr!(
                        "is not there, so its sprites are not shown.",
                        "не найден, поэтому его спрайтов здесь нет."
                    );
                    self.say(Tone::Bad, format!("{name} {text}"));
                }
            }
            Err(e) => self.say(Tone::Bad, format!("{}: {e}", file.display())),
        }
    }

    fn take(&mut self, table: Table, other: Option<PathBuf>, folders: Vec<PathBuf>) {
        self.files = game::pictures(&folders);
        self.first = table.sprites.clone();
        self.table = table;
        self.other = other;
        self.sheets.clear();
        for (i, sprite) in self.first.iter().enumerate() {
            let same = |s: &&mut Sheet| s.file.eq_ignore_ascii_case(&sprite.file);
            match self.sheets.iter_mut().find(same) {
                Some(sheet) => sheet.sprites.push(i),
                None => self.sheets.push(Sheet { file: sprite.file.clone(), sprites: vec![i], open: false }),
            }
        }
        self.undo.clear();
        self.same_change = false;
        self.saved = true;
        self.search.clear();
        self.typing = Field::Search;
        self.draft = None;
        self.source = None;
        self.message.1.clear();
        self.choose(Row::Sheet(0));
        self.filter();
    }

    // ---- The list -------------------------------------------------------

    fn fits(&self, sprite: usize) -> bool {
        let s = &self.table.sprites[sprite];
        let text = format!("{} {}", s.name, s.file).to_lowercase();
        self.search.to_lowercase().split(' ').all(|w| text.contains(w))
    }

    pub fn filter(&mut self) {
        self.rows.clear();
        let all = self.search.trim().is_empty();
        for (i, sheet) in self.sheets.iter().enumerate() {
            let fit: Vec<usize> = sheet.sprites.iter().copied().filter(|&s| all || self.fits(s)).collect();
            if !fit.is_empty() {
                self.rows.push(Row::Sheet(i));
                if sheet.open || !all {
                    self.rows.extend(fit.into_iter().map(Row::Sprite));
                }
            }
        }
    }

    /// Place of what is chosen among the rows.
    pub fn row(&self) -> Option<usize> {
        let now = self.chosen.map_or(Row::Sheet(self.sheet), Row::Sprite);
        self.rows.iter().position(|r| *r == now)
    }

    pub fn choose(&mut self, row: Row) {
        let sheet = match row {
            Row::Sheet(i) => i,
            Row::Sprite(s) => self.sheets.iter().position(|h| h.sprites.contains(&s)).unwrap_or(0),
        };
        self.chosen = match row {
            Row::Sheet(_) => None,
            Row::Sprite(s) => Some(s),
        };
        if self.sheet != sheet || !self.sees_whole() {
            self.sight.fit = true;
        }
        self.sheet = sheet;
        self.draft = None;
        self.same_change = false;
        self.typing = Field::Search;
        self.message.1.clear();
        self.refresh();
    }

    /// Goes on in the list, or to its first row.
    pub fn go(&mut self, by: i32) {
        let Some(last) = self.rows.len().checked_sub(1) else { return };
        let row = self.row().map_or(0, |r| (r as i32).saturating_add(by).clamp(0, last as i32) as usize);
        self.choose(self.rows[row]);
    }

    /// Opens or folds the chosen sheet.
    pub fn fold(&mut self, open: bool) {
        if let Some(sheet) = self.sheets.get_mut(self.sheet) {
            sheet.open = open;
            if !open && self.chosen.is_some() {
                self.choose(Row::Sheet(self.sheet));
            }
            self.filter();
        }
    }

    // ---- The picture ----------------------------------------------------

    pub fn sees_whole(&self) -> bool {
        self.whole || self.chosen.is_none()
    }

    pub fn sprite(&self) -> Option<&Sprite> {
        self.table.sprites.get(self.chosen?)
    }

    pub fn changed(&self, i: usize) -> bool {
        self.table.sprites[i] != self.first[i]
    }

    pub fn changes(&self) -> usize {
        (0..self.first.len()).filter(|&i| self.changed(i)).count()
    }

    pub fn file(&self, sheet: usize) -> Option<&PathBuf> {
        self.files.get(&self.sheets.get(sheet)?.file.to_lowercase())
    }

    fn sheet_picture(&mut self) -> Result<Rc<Picture>, String> {
        let Some(path) = self.file(self.sheet).cloned() else {
            let name = self.sheets.get(self.sheet).map(|s| s.file.as_str()).unwrap_or_default();
            return Err(format!("{} {name}", tr!("There is no picture", "Нет картинки")));
        };
        if let Some((_, picture)) = self.source.as_ref().filter(|s| s.0 == path) {
            return Ok(picture.clone());
        }
        let picture = Rc::new(Picture::read(&path).map_err(|e| format!("{}: {e}", path.display()))?);
        self.source = Some((path, picture.clone()));
        Ok(picture)
    }

    /// Makes the shown picture anew.
    fn refresh(&mut self) {
        self.shown = None;
        self.problem.clear();
        if self.sheets.is_empty() {
            return;
        }
        let made = self.sheet_picture().and_then(|picture| {
            if self.sees_whole() {
                return Ok((*picture).clone());
            }
            self.sprite()
                .and_then(|s| picture.cut(s.frame))
                .ok_or_else(|| tr!("Nothing is inside of this frame.", "В этой рамке ничего нет.").into())
        });
        match made {
            Ok(mut picture) => {
                self.colours.on(&mut picture);
                self.shown = Some(picture);
            }
            Err(e) => self.problem = e,
        }
    }

    fn size(&self) -> (usize, usize) {
        self.shown.as_ref().map_or((1, 1), |p| (p.w, p.h))
    }

    /// A frame on the screen: left, top, right, bottom.
    pub fn on_screen(&self, frame: Frame) -> Option<[i32; 4]> {
        let [l, t, r, b] = self.shown.as_ref()?.area(frame);
        let (left, top) = self.sight.corner();
        let at = |start: i32, n: i32| start + (n as f32 * self.sight.zoom()).round() as i32;
        Some([at(left, l), at(top, t), at(left, r), at(top, b)])
    }

    /// The smallest sprite of the sheet at a point of the screen.
    pub fn sprite_at(&self, at: (i32, i32)) -> Option<usize> {
        if !self.sees_whole() || !self.sight.has(at) {
            return None;
        }
        let inside = |&i: &usize| {
            self.on_screen(self.table.sprites[i].frame)
                .is_some_and(|[l, t, r, b]| at.0 >= l && at.0 < r && at.1 >= t && at.1 < b)
        };
        let size = |&i: &usize| {
            let f = self.table.sprites[i].frame;
            f[2] as u32 * f[3] as u32
        };
        let sprites = &self.sheets.get(self.sheet)?.sprites;
        sprites.iter().copied().filter(inside).min_by_key(size)
    }

    /// Which sides of the chosen frame a point takes: left, top, right, bottom.
    /// All of them inside of it.
    pub fn sides_at(&self, at: (i32, i32), near: i32) -> Option<[bool; 4]> {
        if !self.sees_whole() || !self.sight.has(at) {
            return None;
        }
        let [l, t, r, b] = self.on_screen(self.sprite()?.frame)?;
        let inside = at.0 >= l && at.0 < r && at.1 >= t && at.1 < b;
        if at.0 < l - near || at.0 >= r + near || at.1 < t - near || at.1 >= b + near {
            return None;
        }
        // The inside of a small frame is for moving it.
        let side = |n: i32, edge: i32, low: bool, size: i32| {
            let out = if low { edge - n } else { n - edge };
            out.abs() <= near && (out > 0 || size > 4 * near)
        };
        let sides = [
            side(at.0, l, true, r - l),
            side(at.1, t, true, b - t),
            side(at.0, r, false, r - l),
            side(at.1, b, false, b - t),
        ];
        if sides.contains(&true) { Some(sides) } else { inside.then_some([true; 4]) }
    }

    pub fn grab(&mut self, at: (i32, i32), near: i32) {
        self.moved = false;
        self.draft = None;
        self.same_change = false;
        self.grip = Some(match (self.sides_at(at, near), self.sprite()) {
            (Some(sides), Some(sprite)) => Grip::Frame { sides, from: at, was: sprite.clone() },
            _ => Grip::Picture(at),
        });
    }

    pub fn pull(&mut self, at: (i32, i32)) -> bool {
        let size = self.size();
        match self.grip.as_mut() {
            None => return false,
            Some(Grip::Picture(from)) => {
                let by = (at.0 - from.0, at.1 - from.1);
                // A hand is never quite still in a click.
                if !self.moved && by.0.abs() < 4 && by.1.abs() < 4 {
                    return false;
                }
                *from = at;
                self.sight.pull(by, size);
            }
            Some(Grip::Frame { sides, from, was }) => {
                let units = |by: i32, of: u16, all: usize| {
                    (by as f32 / self.sight.zoom() * of as f32 / all as f32).round() as i32
                };
                let mut new = was.clone();
                let [u, v, w, h, tw, th] = was.frame;
                let (x, y) = (units(at.0 - from.0, tw, size.0), units(at.1 - from.1, th, size.1));
                (new.frame[0], new.frame[2]) = slide(u, w, tw, x, sides[0], sides[2]);
                (new.frame[1], new.frame[3]) = slide(v, h, th, y, sides[1], sides[3]);
                self.change(new);
            }
        }
        self.moved = true;
        true
    }

    /// A click without a move chooses what lies there.
    pub fn release(&mut self, at: (i32, i32)) -> bool {
        self.same_change = false;
        if self.grip.take().is_none() || self.moved {
            return false;
        }
        let Some(i) = self.sprite_at(at) else { return false };
        self.sheets[self.sheet].open = true;
        // The sheet stays in sight, or the next click would have no target.
        self.whole = true;
        self.choose(Row::Sprite(i));
        self.filter();
        true
    }

    /// The mouse was taken away by something else.
    pub fn let_go(&mut self) {
        self.grip = None;
        self.same_change = false;
    }

    pub fn held(&self) -> bool {
        self.grip.is_some()
    }

    // ---- Changes --------------------------------------------------------

    fn change(&mut self, new: Sprite) {
        let Some(i) = self.chosen else { return };
        if self.table.sprites[i] == new {
            return;
        }
        let old = std::mem::replace(&mut self.table.sprites[i], new);
        if !self.same_change {
            self.undo.push((i, old));
            self.same_change = true;
        }
        self.saved = false;
        self.message.1.clear();
        if !self.sees_whole() {
            self.refresh();
        }
    }

    fn set_number(&mut self, number: usize, value: u32) {
        let Some(mut sprite) = self.sprite().cloned() else { return };
        if number == FLAGS {
            sprite.flags = value;
        } else {
            // A sheet of no width has no frames.
            let least = u32::from(number > 3);
            sprite.frame[number] = value.clamp(least, u16::MAX as u32) as u16;
        }
        self.change(sprite);
    }

    pub fn number(&self, number: usize) -> String {
        let Some(s) = self.sprite() else { return String::new() };
        if self.typing == Field::Number(number)
            && let Some(draft) = &self.draft
        {
            return draft.clone();
        }
        if number == FLAGS { format!("{:08x}", s.flags) } else { s.frame[number].to_string() }
    }

    fn take_back(&mut self) {
        let Some((i, old)) = self.undo.pop() else { return };
        self.table.sprites[i] = old;
        self.saved = self.changes() == 0 && !self.in_game;
        self.choose(Row::Sprite(i));
        self.show_row();
    }

    /// Opens the sheet of the chosen sprite in the list.
    fn show_row(&mut self) {
        if let Some(sheet) = self.sheets.get_mut(self.sheet) {
            sheet.open = true;
            self.filter();
        }
    }

    fn step(&mut self, knob: Knob, by: i32) {
        let usual = Colours::default();
        let c = &mut self.colours;
        let (value, step, range, normal) = match knob {
            Knob::Brightness => (&mut c.brightness, 10, 0..=300, usual.brightness),
            Knob::Contrast => (&mut c.contrast, 10, 0..=300, usual.contrast),
            Knob::Saturation => (&mut c.saturation, 10, 0..=300, usual.saturation),
            Knob::Gamma => (&mut c.gamma, 10, 10..=300, usual.gamma),
            Knob::Hue => (&mut c.hue, 10, -180..=180, usual.hue),
        };
        *value = if by == 0 { normal } else { *value + step * by }.clamp(*range.start(), *range.end());
        self.refresh();
    }

    pub fn type_in(&mut self, c: char) {
        match self.typing {
            Field::Search => {
                match c {
                    '\u{8}' => _ = self.search.pop(),
                    // Ctrl and Backspace.
                    '\u{7F}' => {
                        self.search.truncate(self.search.trim_end().rfind(' ').map_or(0, |i| i + 1));
                    }
                    c if !c.is_control() && self.search.chars().count() < 100 => self.search.push(c),
                    _ => return,
                }
                self.filter();
            }
            Field::Number(number) => {
                let hex = number == FLAGS;
                let text = match c {
                    '\u{8}' => {
                        let mut text = self.number(number);
                        text.pop();
                        text
                    }
                    '\u{7F}' => String::new(),
                    // The first letter begins a new number.
                    c if c.is_digit(if hex { 16 } else { 10 }) => {
                        let mut text = self.draft.clone().unwrap_or_default();
                        text.push(c);
                        text
                    }
                    _ => return,
                };
                if text.len() > if hex { 8 } else { 5 } {
                    return;
                }
                let value = u32::from_str_radix(&text, if hex { 16 } else { 10 });
                self.draft = Some(text);
                if let Ok(value) = value {
                    self.set_number(number, value);
                }
            }
        }
    }

    pub fn write_into(&mut self, field: Field) {
        self.typing = field;
        self.draft = None;
        self.same_change = false;
    }

    // ---- Saving ---------------------------------------------------------

    fn install(&mut self) {
        let Some(docs) = &self.docs else { return };
        match self.table.binary().and_then(|data| game::install(docs, &data)) {
            Ok(()) => {
                self.in_game = true;
                self.saved = true;
                self.say(
                    Tone::Good,
                    tr!("Done. Start the game again to see it.", "Готово. Перезапусти игру и любуйся."),
                );
            }
            Err(e) => self.say(Tone::Bad, e),
        }
    }

    fn remove(&mut self) {
        let Some(docs) = &self.docs else { return };
        match game::remove(docs) {
            Ok(()) => {
                self.in_game = false;
                self.saved = self.other.is_some() || self.changes() == 0;
                self.say(
                    Tone::Good,
                    tr!(
                        "The game has its own sprites again. Start it anew.",
                        "У игры снова родные спрайты. Перезапусти её."
                    ),
                );
            }
            Err(e) => self.say(Tone::Bad, e),
        }
    }

    /// A path from a dialog.
    pub fn picked(&mut self, ask: &Ask, path: &Path) {
        let saved = || format!("{} {}", tr!("Saved:", "Сохранено:"), path.display());
        let result = match ask {
            Ask::Table => return self.open(path),
            Ask::Folder => self.save_all(path),
            Ask::SavePng(_) => self.now().and_then(|(p, _)| p.save(path)).map(|_| saved()),
            Ask::SaveTable(_) => {
                let text = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt"));
                let data = if text { self.table.as_text() } else { self.table.binary() };
                data.and_then(|d| game::write(path, &d)).map(|_| {
                    self.saved = true;
                    saved()
                })
            }
        };
        match result {
            Ok(text) => self.say(Tone::Good, text),
            Err(e) => self.say(Tone::Bad, e),
        }
    }

    /// The chosen sprite or, without one, the sheet, and its name.
    fn now(&mut self) -> Result<(Picture, String), String> {
        let picture = self.sheet_picture()?;
        let (mut picture, name) = match self.sprite() {
            Some(s) => {
                let empty = || tr!("Nothing is inside of this frame.", "В этой рамке ничего нет.").to_owned();
                (picture.cut(s.frame).ok_or_else(empty)?, s.name.clone())
            }
            None => ((*picture).clone(), self.sheets[self.sheet].file.clone()),
        };
        self.colours.on(&mut picture);
        Ok((picture, name))
    }

    /// Every sprite that fits the search, into a new folder. Returns what was done.
    fn save_all(&mut self, within: &Path) -> Result<String, String> {
        let folder = game::new_folder(within)?;
        let (mut count, mut empty) = (0, 0);
        let mut names: HashMap<String, usize> = HashMap::new();
        for sheet in 0..self.sheets.len() {
            let fit: Vec<usize> =
                self.sheets[sheet].sprites.iter().copied().filter(|&s| self.fits(s)).collect();
            if fit.is_empty() {
                continue;
            }
            let picture = self.file(sheet).and_then(|p| Picture::read(p).ok());
            for i in fit {
                let sprite = &self.table.sprites[i];
                let Some(mut cut) = picture.as_ref().and_then(|p| p.cut(sprite.frame)) else {
                    empty += 1;
                    continue;
                };
                self.colours.on(&mut cut);
                // Windows takes `a` and `A` for one file.
                let mut name = game::file_name(&sprite.name);
                let same = names.entry(name.to_lowercase()).or_default();
                *same += 1;
                if *same > 1 {
                    name += &format!(" ({same})");
                }
                cut.save(&folder.join(name + ".png"))?;
                count += 1;
            }
        }
        let mut text = format!("{} {count}", tr!("Saved pictures:", "Сохранено картинок:"));
        if empty > 0 {
            text += &format!(". {} {empty}", tr!("Empty or without a sheet:", "Пустых или без листа:"));
        }
        Ok(format!("{text}. {}", folder.display()))
    }

    // ---- Buttons --------------------------------------------------------

    /// Whether the window may close without a question.
    pub fn may_close(&mut self) -> bool {
        if !self.saved {
            self.question = Some(Question::Close);
        }
        self.saved
    }

    pub fn act(&mut self, act: Act) -> Option<Later> {
        if self.question.is_some()
            && !matches!(act, Act::Yes | Act::No | Act::Minimize | Act::Maximize | Act::Close)
        {
            return None;
        }
        if !matches!(act, Act::Field(_)) {
            self.same_change = false;
        }
        match act {
            Act::Row(row) => {
                let row = *self.rows.get(row)?;
                if let Row::Sheet(i) = row {
                    // The second click folds it again.
                    let again = self.chosen.is_none() && self.sheet == i && self.sheets[i].open;
                    self.sheets[i].open = !again;
                }
                self.choose(row);
                self.filter();
            }
            Act::Field(field) => self.write_into(field),
            Act::Nudge(number, by) => {
                self.draft = None;
                let now = *self.sprite()?.frame.get(number)? as i32;
                self.set_number(number, (now + by).max(0) as u32);
            }
            Act::Step(knob, by) => self.step(knob, by),
            Act::Invert => {
                self.colours.invert ^= true;
                self.refresh();
            }
            Act::ResetColours => {
                self.colours = Colours::default();
                self.refresh();
            }
            Act::ResetSprite => {
                self.draft = None;
                self.change(self.first[self.chosen?].clone());
            }
            Act::Undo => self.take_back(),
            Act::Whole => {
                self.whole ^= true;
                self.sight.fit = true;
                self.refresh();
            }
            Act::Behind => self.settings.behind += 1,
            Act::Zoom(0) => self.sight.fit = true,
            Act::Zoom(by) => self.sight.turn(self.sight.middle(), by),
            Act::Open => return Some(Later::Pick(Ask::Table)),
            Act::ShowFile => return Some(Later::Show(self.file(self.sheet)?.clone())),
            Act::Refresh => {
                self.source = None;
                self.refresh();
            }
            Act::Install => self.install(),
            Act::Remove => self.remove(),
            Act::SaveTable => {
                let name =
                    self.other.as_ref().and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned()));
                return Some(Later::Pick(Ask::SaveTable(name.unwrap_or("sprite.stb".into()))));
            }
            Act::SavePng => {
                let sheet = self.sheets.get(self.sheet)?;
                let name = self.sprite().map_or(&sheet.file, |s| &s.name);
                return Some(Later::Pick(Ask::SavePng(game::file_name(name) + ".png")));
            }
            Act::SaveAll => return Some(Later::Pick(Ask::Folder)),
            Act::Copy => match self.now() {
                Ok((picture, name)) => {
                    self.say(
                        Tone::Good,
                        tr!("Copied: the picture and its name.", "Скопированы картинка и её имя."),
                    );
                    return Some(Later::Copy(picture, name));
                }
                Err(e) => self.say(Tone::Bad, e),
            },
            Act::Language => {
                self.settings.russian ^= true;
                i18n::set(self.settings.russian);
                self.message.1.clear();
                self.refresh();
            }
            Act::Yes => match self.question.take()? {
                Question::Close => {
                    self.saved = true;
                    return Some(Later::Close);
                }
                Question::Open(path) => self.read(&path),
            },
            Act::No => self.question = None,
            Act::Minimize => return Some(Later::Minimize),
            Act::Maximize => return Some(Later::Maximize),
            Act::Close => return Some(Later::Close),
        }
        None
    }
}

/// Moves one side of a frame, or both, and keeps it on its sheet.
fn slide(start: u16, size: u16, all: u16, by: i32, low: bool, high: bool) -> (u16, u16) {
    let (start, size, all) = (start as i32, size as i32, (all as i32).max(start as i32 + size as i32));
    let (from, to) = (start, start + size);
    let (from, to) = match (low, high) {
        (true, true) => {
            let from = (from + by).clamp(0, all - size);
            (from, from + size)
        }
        (true, false) => ((from + by).clamp(0, (to - 1).max(0)), to),
        (false, true) => (from, (to + by).clamp(from + 1, all.max(from + 1))),
        (false, false) => (from, to),
    };
    let short = |n: i32| n.min(u16::MAX as i32) as u16;
    (short(from), short(to - from))
}
