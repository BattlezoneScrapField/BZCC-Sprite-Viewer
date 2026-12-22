//! The page of the window.

use super::app::*;
use super::draw::*;
use super::frame::*;
use crate::tr;

pub const TITLE: i32 = 20;
/// Of the buttons at the right end of the title.
pub const TITLE_BUTTONS: i32 = 3 * 24 + 64;

pub fn window(f: &mut Frame, app: &mut App, mut all: Rect, maximized: bool) {
    f.c.fill(all, BACKGROUND);
    title(f, all.top(TITLE), maximized);
    status(f, app, all.bottom(24));
    let hint = all.bottom(18);
    let mut page = Rect { l: all.l + 8, t: all.t + 8, r: all.r - 8, b: all.b - 2 };
    actions(f, app, page.bottom(PRIMARY + 4));
    page.b -= 4;
    let left = page.left((page.w() * 3 / 10).min(260));
    page.l += 8;
    sprites(f, app, left);
    colours(f, app, page.bottom(2 * 24));
    numbers(f, app, page.bottom(2 * 24));
    page.b -= 4;
    picture(f, app, page);
    if let Some(q) = &app.question {
        question(f, q, Rect { l: 0, t: TITLE, r: all.r, b: all.b });
    }
    let text = f
        .hots
        .iter()
        .rev()
        .find(|h| h.rect.has(f.st.mouse))
        .or_else(|| f.hots.iter().find(|h| f.st.keyboard && f.st.focus.as_ref() == Some(&h.act)))
        .map(|h| h.hint.clone())
        .or_else(|| below_mouse(f, app))
        .unwrap_or_default();
    let hint = Rect { l: hint.l + 10, r: hint.r - 10, ..hint };
    f.c.text(hint, &text, Font::Normal, TEXT_SECONDARY, Align::Left);
}

/// What the mouse is over in the picture.
fn below_mouse(f: &Frame, app: &App) -> Option<String> {
    if app.question.is_some() || !app.sight.has(f.st.pixel) {
        return None;
    }
    if app.sides_at(f.st.pixel, f.c.px(4)).is_some() {
        return Some(
            tr!(
                "Drag the frame or its sides. The wheel makes the picture bigger.",
                "Тяни рамку или её стороны. Колесо приближает."
            )
            .into(),
        );
    }
    let name = app.sprite_at(f.st.pixel).map(|i| app.table.sprites[i].name.clone());
    Some(name.unwrap_or_else(|| {
        tr!(
            "Drag to move the picture, the wheel makes it bigger.",
            "Тяни, чтобы сдвинуть картинку. Колесо приближает."
        )
        .into()
    }))
}

fn title(f: &mut Frame, mut r: Rect, maximized: bool) {
    f.c.fill(r, SURFACE);
    f.button(r.right(24), "×", Act::Close, Look::Normal, "", false);
    f.button(r.right(24), if maximized { "▫" } else { "□" }, Act::Maximize, Look::Normal, "", false);
    f.button(r.right(24), "_", Act::Minimize, Look::Normal, "", false);
    f.button(r.right(64), tr!("Русский", "English"), Act::Language, Look::Normal, "", false);
    r.l += 8;
    let name = r.left(f.c.width("BZCC Sprite Viewer", Font::Bold) + 8);
    f.c.text(name, "BZCC Sprite Viewer", Font::Bold, BORDER_HIGHLIGHT, Align::Left);
    f.c.text(r, env!("CARGO_PKG_VERSION"), Font::Small, TEXT_MUTED, Align::Left);
}

fn sprites(f: &mut Frame, app: &App, mut r: Rect) {
    let search = r.top(BUTTON + 2);
    r.t += GAP;
    f.field(
        search,
        &app.search,
        tr!("Type to search", "Печатай, чтобы найти"),
        Field::Search,
        app.typing == Field::Search,
        tr!(
            "Names of sprites or of their sheets. Arrows go through the list.",
            "Имена спрайтов или их листов. По списку можно ходить стрелками."
        ),
    );
    let open = r.bottom(BUTTON);
    r.b -= GAP;
    let empty = if app.sheets.is_empty() {
        tr!(
            "The game was not found. Open sprite.stb or sprite.txt, or drop the folder of a mod here.",
            "Игра не нашлась. Открой sprite.stb или sprite.txt или брось сюда папку мода."
        )
    } else {
        tr!("Nothing found.", "Ничего не нашлось.")
    };
    let chosen = app.row();
    f.list(r, app.rows.len(), ROW, empty, |f, i, row| {
        if chosen == Some(i) {
            f.c.fill(row, ACCENT_DEEP);
        }
        let bright = |on: bool, usual: u32| if on || chosen == Some(i) { BORDER_HIGHLIGHT } else { usual };
        match app.rows[i] {
            Row::Sheet(n) => {
                let sheet = &app.sheets[n];
                let searching = !app.search.trim().is_empty();
                let sign = if sheet.open || searching { "−" } else { "+" };
                let mut row = Rect { l: row.l + 6, r: row.r - 6, ..row };
                f.c.text(row.left(12), sign, Font::Normal, TEXT_MUTED, Align::Left);
                let count = sheet.sprites.len().to_string();
                let count_at = row.right(f.c.width(&count, Font::Normal));
                f.c.text(count_at, &count, Font::Normal, TEXT_MUTED, Align::Left);
                let changed = sheet.sprites.iter().any(|&s| app.changed(s));
                let usual = if app.file(n).is_some() { TEXT } else { TEXT_MUTED };
                f.c.text(row, &sheet.file, Font::Normal, bright(changed, usual), Align::Left);
            }
            Row::Sprite(s) => {
                let name = Rect { l: row.l + 26, ..row };
                let color = bright(app.changed(s), TEXT_SECONDARY);
                f.c.text(name, &app.table.sprites[s].name, Font::Normal, color, Align::Left);
            }
        }
        f.hot(row, Act::Row(i), "", false);
    });
    f.button(
        open,
        tr!("Open a mod's table…", "Открыть таблицу мода…"),
        Act::Open,
        Look::Normal,
        tr!(
            "sprite.stb or sprite.txt. You can also drop a file or the folder of a mod on the window.",
            "sprite.stb или sprite.txt. Файл или папку мода можно и просто бросить в окно."
        ),
        false,
    );
}

fn picture(f: &mut Frame, app: &mut App, mut r: Rect) {
    let mut top = r.top(BUTTON + 2);
    r.t += GAP;
    let none = app.shown.is_none();
    let place = tr!("Show the file", "Показать файл");
    let place_button = top.right(f.button_width(place, Look::Normal));
    top.r -= GAP;
    let behind = top.right(26);
    top.r -= GAP;
    let zoom = top.right(104);
    top.r -= GAP;
    let whole = tr!("Whole sheet", "Весь лист");
    let whole_button = top.right(f.button_width(whole, Look::Normal));
    top.r -= GAP;

    f.c.sunken(r, DEEP);
    let area = f.c.rect(r.inset(2));
    let area = [area.left, area.top, area.right - area.left, area.bottom - area.top];
    match &app.shown {
        Some(p) => {
            let size = (p.w, p.h);
            app.sight.place(area, size);
            f.c.picture(&app.sight, p, Behind::number(app.settings.behind));
            if app.sees_whole() {
                frames(f, app);
            }
        }
        None => {
            app.sight.area = [0, 0, 0, 0];
            f.c.paragraph(r.inset(10), &app.problem, DANGER_TEXT);
        }
    }

    if let Some(sheet) = app.sheets.get(app.sheet) {
        let mut text = app.sprite().map_or(&sheet.file, |s| &s.name).clone();
        if let Some(p) = &app.shown
            && !(app.sees_whole() && app.chosen.is_some())
        {
            text += &format!("   {} × {}", p.w, p.h);
        }
        f.c.text(Rect { l: top.l + 2, ..top }, &text, Font::Bold, TEXT, Align::Left);
    }
    f.button(
        whole_button,
        whole,
        Act::Whole,
        if app.sees_whole() { Look::On } else { Look::Normal },
        tr!(
            "The sheet with all its frames. Click a frame to choose it, drag it to change it.",
            "Лист со всеми рамками. Щёлкни рамку, чтобы выбрать, тяни, чтобы изменить."
        ),
        app.chosen.is_none(),
    );
    let text = format!("{} %", (app.sight.zoom() * 1000.0).round() / 10.0);
    f.stepper(
        zoom,
        &text,
        Act::Zoom,
        tr!(
            "Bigger or smaller. A click on the number fits the picture into the window.",
            "Больше или меньше. Щёлкни по числу, чтобы вписать в окно."
        ),
        none,
    );
    let hint = tr!("What is seen behind the picture.", "Что видно позади картинки.");
    f.button(behind, "", Act::Behind, Look::Normal, hint, false);
    let inner = Rect::new(behind.l + 7, behind.t + 5, 12, 12);
    for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        let color = Behind::number(app.settings.behind).colour(x, y);
        f.c.fill(Rect::new(inner.l + x * 6, inner.t + y * 6, 6, 6), color);
    }
    f.button(
        place_button,
        place,
        Act::ShowFile,
        Look::Normal,
        tr!(
            "The picture of the sheet in the Explorer. F5 reads it again.",
            "Картинка листа в Проводнике. F5 читает её заново."
        ),
        app.file(app.sheet).is_none(),
    );
}

fn frames(f: &Frame, app: &App) {
    let mut frames = Vec::new();
    let mut add = |i: usize, color| {
        if let Some(r) = app.on_screen(app.table.sprites[i].frame).filter(|r| r[2] > r[0] && r[3] > r[1]) {
            frames.push((r, color));
        }
    };
    let below = app.sprite_at(f.st.pixel).filter(|_| !app.held());
    app.sheets[app.sheet].sprites.iter().for_each(|&i| add(i, FRAME));
    below.into_iter().for_each(|i| add(i, TEXT));
    app.chosen.into_iter().for_each(|i| add(i, BORDER_HIGHLIGHT));
    if let Some((r, _)) = frames.last().copied().filter(|_| app.chosen.is_some()) {
        // Dark on both sides, so that it is seen on any picture.
        let wider = |n: i32| [r[0] - n, r[1] - n, r[2] + n, r[3] + n];
        frames.insert(frames.len() - 1, (wider(1), BORDER_DARK));
    }
    f.c.frames(app.sight.area, &frames);
}

fn numbers(f: &mut Frame, app: &App, mut r: Rect) {
    let hints = [
        tr!("Left side of the frame on the sheet.", "Левая сторона рамки на листе."),
        tr!("Top side of the frame on the sheet.", "Верхняя сторона рамки на листе."),
        tr!("Width: of the frame and of the sprite in the game.", "Ширина рамки и спрайта в игре."),
        tr!("Height: of the frame and of the sprite in the game.", "Высота рамки и спрайта в игре."),
        tr!(
            "Width of the whole sheet in the same units. It need not be that of the picture.",
            "Ширина всего листа в тех же единицах. С размером картинки может не совпадать."
        ),
        tr!(
            "Height of the whole sheet in the same units. It need not be that of the picture.",
            "Высота всего листа в тех же единицах. С размером картинки может не совпадать."
        ),
    ];
    let w = (r.w() - 3 * GAP) / 4;
    let cell = |row: &mut Rect| {
        let cell = row.left(w);
        row.l += GAP;
        Rect { b: cell.b - 4, ..cell }
    };
    let mut row = r.top(24);
    for (i, name) in ["U", "V", "W", "H"].into_iter().enumerate() {
        f.number(cell(&mut row), name, i, app, hints[i]);
    }
    let mut row = r.top(24);
    for (i, name) in [(4, "TW"), (5, "TH")] {
        f.number(cell(&mut row), name, i, app, hints[i]);
    }
    let mut flags = cell(&mut row);
    let label = tr!("Flags", "Флаги");
    f.c.text(flags.left(38), label, Font::Normal, TEXT_SECONDARY, Align::Left);
    let hint = tr!(
        "How the game mixes the sprite with the picture. Leave them if you are not sure.",
        "Как игра смешивает спрайт с картинкой. Не уверен, не трогай."
    );
    f.digits(flags, FLAGS, app, hint);
    f.button(
        cell(&mut row),
        tr!("As it was", "Как было"),
        Act::ResetSprite,
        Look::Normal,
        tr!(
            "All numbers of this sprite as they were. Ctrl+Z takes back one change.",
            "Все числа этого спрайта как были. Ctrl+Z отменяет одно изменение."
        ),
        !app.chosen.is_some_and(|i| app.changed(i)),
    );
}

fn colours(f: &mut Frame, app: &App, mut r: Rect) {
    let c = &app.colours;
    let w = (r.w() - 2 * GAP) / 3;
    let cell = |row: &mut Rect| {
        let cell = row.left(w);
        row.l += GAP;
        Rect { b: cell.b - 4, ..cell }
    };
    let hint = tr!(
        "Only for the pictures that you save. The game keeps its colours.",
        "Только для картинок, которые сохраняешь. В игре цвета прежние."
    );
    let mut row = r.top(24);
    let knob = |f: &mut Frame, row: &mut Rect, name: &str, value: String, knob: Knob| {
        f.stepper(cell(row), &format!("{name} {value}"), |by| Act::Step(knob, by), hint, false);
    };
    let percent = |n: i32| format!("{n} %");
    knob(f, &mut row, tr!("Brightness", "Яркость"), percent(c.brightness), Knob::Brightness);
    knob(f, &mut row, tr!("Contrast", "Контраст"), percent(c.contrast), Knob::Contrast);
    knob(f, &mut row, tr!("Colour", "Цветность"), percent(c.saturation), Knob::Saturation);
    let mut row = r.top(24);
    knob(f, &mut row, tr!("Gamma", "Гамма"), percent(c.gamma), Knob::Gamma);
    knob(f, &mut row, tr!("Hue", "Оттенок"), format!("{:+}°", c.hue), Knob::Hue);
    let mut last = Rect { b: row.b - 4, ..row };
    f.check(&mut last, tr!("Invert", "Негатив"), c.invert, Act::Invert, hint, false);
    let reset = tr!("Reset", "Сбросить");
    let button = last.right(f.button_width(reset, Look::Normal));
    let hint = tr!("The colours as they are in the file.", "Цвета как в файле.");
    f.button(button, reset, Act::ResetColours, Look::Normal, hint, *c == Default::default());
}

fn actions(f: &mut Frame, app: &App, r: Rect) {
    let mut r = Rect { t: r.t + 4, ..r };
    let changes = app.changes();
    f.put(
        &mut r,
        tr!("Put it into the game", "Поставить в игру"),
        Act::Install,
        Look::Primary,
        if app.other.is_some() {
            tr!(
                "This is the table of a mod: save it with Save the table.",
                "Это таблица мода: сохрани её кнопкой Таблица."
            )
        } else {
            tr!(
                "The changed frames go into the game. Its own files stay untouched.",
                "Изменённые рамки попадут в игру. Её собственные файлы не трогает."
            )
        },
        changes == 0 || app.docs.is_none() || app.other.is_some(),
    );
    let mut small = Rect { t: r.t + 2, b: r.b - 2, ..r };
    f.put(
        &mut small,
        tr!("Take it out", "Убрать из игры"),
        Act::Remove,
        Look::Normal,
        tr!("Back to the sprites of the game.", "Вернуть родные спрайты игры."),
        !app.in_game,
    );
    small.l += 12;
    let none = app.sheets.is_empty();
    f.put(
        &mut small,
        tr!("Save PNG…", "Сохранить PNG…"),
        Act::SavePng,
        Look::Normal,
        tr!(
            "The chosen sprite, or the whole sheet when a sheet is chosen. Also TGA and BMP.",
            "Выбранный спрайт или весь лист, если выбран лист. Можно и TGA, и BMP."
        ),
        app.shown.is_none(),
    );
    f.put(
        &mut small,
        tr!("Save all…", "Все…"),
        Act::SaveAll,
        Look::Normal,
        tr!(
            "All sprites that fit the search, as PNG in a new folder.",
            "Все спрайты, что подходят под поиск, в PNG в новую папку."
        ),
        none,
    );
    f.put(
        &mut small,
        tr!("Copy", "Копировать"),
        Act::Copy,
        Look::Normal,
        tr!(
            "The picture for a picture program, the name for a text. Ctrl+C.",
            "Картинка вставится в редактор, имя в текст. Ctrl+C."
        ),
        app.shown.is_none(),
    );
    f.put(
        &mut small,
        tr!("Save the table…", "Таблица…"),
        Act::SaveTable,
        Look::Normal,
        tr!(
            "For authors: sprite.stb is what the game reads, sprite.txt is for people.",
            "Для авторов: sprite.stb читает игра, sprite.txt читают люди."
        ),
        none,
    );
}

fn status(f: &mut Frame, app: &App, r: Rect) {
    f.c.raised(r, SURFACE);
    let r = Rect { l: r.l + 8, r: r.r - 8, ..r };
    let (tone, text) = &app.message;
    let changes = match app.changes() {
        0 => String::new(),
        n => format!(". {} {n}", tr!("Changed sprites:", "Изменено спрайтов:")),
    };
    let (color, text) = if !text.is_empty() {
        let color = match tone {
            Tone::Plain => TEXT,
            Tone::Good => BORDER_HIGHLIGHT,
            Tone::Bad => DANGER_TEXT,
        };
        (color, text.clone())
    } else if let Some(path) = &app.other {
        (TEXT, format!("{} {}{changes}", tr!("Table:", "Таблица:"), path.display()))
    } else if app.game.is_some() && app.docs.is_none() {
        let text = tr!(
            "The game has made no folder yet. Start it once, then this program again.",
            "Игра ещё не создала свою папку. Запусти её один раз, потом снова эту программу."
        );
        (DANGER_TEXT, text.into())
    } else if app.sheets.is_empty() {
        (TEXT, String::new())
    } else {
        let now = if app.in_game {
            tr!("yours", "твои")
        } else {
            tr!("its own sprites", "родные спрайты")
        };
        (TEXT, format!("{} {now}{changes}", tr!("In the game now:", "Сейчас в игре:")))
    };
    f.c.text(r, &text, Font::Normal, color, Align::Left);
}

fn question(f: &mut Frame, q: &Question, all: Rect) {
    // Only the question can be answered now.
    f.hots.retain(|h| matches!(h.act, Act::Close | Act::Maximize | Act::Minimize));
    f.list = None;
    let (text, yes) = match q {
        Question::Close => (
            tr!(
                "The changes are neither in the game nor saved. Close and lose them?",
                "Изменения не в игре и не сохранены. Закрыть и потерять их?"
            ),
            tr!("Close", "Закрыть"),
        ),
        Question::Open(_) => (
            tr!(
                "The changes are neither in the game nor saved. Open the other table and lose them?",
                "Изменения не в игре и не сохранены. Открыть другую таблицу и потерять их?"
            ),
            tr!("Open", "Открыть"),
        ),
    };
    let w = 420;
    let h = 110;
    let mut r = Rect::new(all.l + (all.w() - w) / 2, all.t + (all.h() - h) / 2, w, h);
    f.c.raised(r, SURFACE_RAISED);
    r = r.inset(12);
    let mut buttons = r.bottom(PRIMARY);
    f.c.paragraph(r, text, TEXT);
    let no = tr!("Cancel", "Отмена");
    f.button(buttons.right(f.button_width(no, Look::Normal)), no, Act::No, Look::Normal, "", false);
    buttons.r -= GAP;
    f.button(buttons.right(f.button_width(yes, Look::Normal)), yes, Act::Yes, Look::Normal, "", false);
}
