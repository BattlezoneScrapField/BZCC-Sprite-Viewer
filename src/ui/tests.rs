use std::fs;
use std::path::PathBuf;

use super::app::{Ask, FLAGS, Knob, Question, Row, Tone};
use super::*;
use crate::tests::{folder, map, real_game, sprite};

/// A small game: two sheets of 32 by 32 units in pictures of 64 pixels, and one
/// without a picture.
fn small_game(name: &str) -> (PathBuf, App) {
    let root = folder(name);
    let (game, docs) = (root.join("BZ2R"), root.join("docs"));
    let table = game::own_table(&game);
    fs::create_dir_all(table.parent().unwrap()).unwrap();
    fs::create_dir_all(&docs).unwrap();
    let sprites = [
        sprite("gun.1", "guns", [0, 0, 16, 16, 32, 32]),
        sprite("gun.2", "guns", [16, 0, 16, 16, 32, 32]),
        sprite("dot", "guns", [20, 4, 2, 2, 32, 32]),
        sprite("Gun.1", "marks", [0, 0, 8, 8, 32, 32]),
        sprite("lost", "nothing", [0, 0, 8, 8, 32, 32]),
    ];
    let mut made = crate::table::Table::empty();
    made.sprites = sprites.to_vec();
    fs::write(&table, made.binary().unwrap()).unwrap();
    for sheet in ["guns", "marks"] {
        map(64, 64).save(&table.with_file_name(sheet).with_extension("png")).unwrap();
    }
    let settings = Settings { russian: false, ..Settings::default() };
    let app = App::new(settings, Some(docs), Some(game));
    (root, app)
}

fn canvas(w: i32, h: i32) -> (HDC, HBITMAP) {
    unsafe {
        let screen = GetDC(null_mut());
        let (dc, bitmap) = (CreateCompatibleDC(screen), CreateCompatibleBitmap(screen, w, h));
        SelectObject(dc, bitmap);
        ReleaseDC(null_mut(), screen);
        (dc, bitmap)
    }
}

fn paint(shell: &mut Shell, (w, h): (i32, i32)) {
    let (dc, bitmap) = canvas(w, h);
    shell.paint(dc, w, h, false);
    unsafe {
        DeleteDC(dc);
        DeleteObject(bitmap);
    }
}

/// In both languages and on several screens buttons stay inside of the
/// smallest window and do not cover each other or the picture.
#[test]
fn everything_fits_the_smallest_window() {
    let (root, _) = small_game("fits");
    for (dpi, russian) in [(96, true), (96, false), (120, true), (144, false), (192, true)] {
        let settings = Settings { russian, ..Settings::default() };
        let mut app = App::new(settings, Some(root.join("docs")), Some(root.join("BZ2R")));
        app.choose(Row::Sprite(1));
        app.act(Act::Step(Knob::Hue, -18));
        let mut shell = Shell::new(app, dpi);
        paint(&mut shell, (MIN.0 * dpi / 96, MIN.1 * dpi / 96));
        let [l, t, w, h] = shell.app.sight.area.map(|n| n * 96 / dpi);
        assert!(w > 400 && h > 200, "{w} {h}");
        for (i, a) in shell.hots.iter().enumerate() {
            let r = a.rect;
            let place = format!("{russian} {dpi} {:?} {r:?}", a.act);
            assert!(r.l >= 0 && r.r <= MIN.0 && r.b <= MIN.1 && r.w() > 8 && r.h() > 8, "{place}");
            assert!(r.r <= l || l + w <= r.l || r.b <= t || t + h <= r.t, "{place} on the picture");
            for b in &shell.hots[i + 1..] {
                let o = b.rect;
                let apart = r.r <= o.l || o.r <= r.l || r.b <= o.t || o.b <= r.t;
                assert!(apart, "{place} and {:?} {o:?}", b.act);
            }
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_list_and_the_search() {
    let (root, mut app) = small_game("list");
    assert_eq!(app.rows, [Row::Sheet(0), Row::Sheet(1), Row::Sheet(2)]);
    assert!(app.sees_whole() && app.shown.as_ref().unwrap().w == 64);
    app.act(Act::Row(0));
    assert_eq!(app.rows.len(), 6);
    app.go(1);
    assert_eq!(app.sprite().unwrap().name, "gun.1");
    assert_eq!(app.shown.as_ref().unwrap().w, 32);
    app.fold(false);
    assert_eq!((app.rows.len(), app.chosen, app.row()), (3, None, Some(0)));
    "GUN 1".chars().for_each(|c| app.type_in(c));
    // The sheet `guns` fits the first word, the sprites both.
    assert_eq!(app.rows, [Row::Sheet(0), Row::Sprite(0), Row::Sheet(1), Row::Sprite(3)]);
    app.type_in('\u{7F}');
    assert_eq!(app.search, "GUN ");
    app.search.clear();
    app.filter();
    app.go(i32::MAX / 2);
    assert!(app.shown.is_none() && app.problem.contains("nothing"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn numbers_are_typed_and_taken_back() {
    let (root, mut app) = small_game("typed");
    app.choose(Row::Sprite(0));
    app.act(Act::Field(Field::Number(2)));
    "128".chars().for_each(|c| app.type_in(c));
    assert_eq!((app.number(2), app.sprite().unwrap().frame[2]), ("128".into(), 128));
    app.type_in('\u{8}');
    app.type_in('x');
    assert_eq!(app.sprite().unwrap().frame[2], 12);
    "3456".chars().for_each(|c| app.type_in(c));
    assert_eq!(app.sprite().unwrap().frame[2], 12345);
    app.act(Act::Field(Field::Number(FLAGS)));
    "aB".chars().for_each(|c| app.type_in(c));
    assert_eq!(app.sprite().unwrap().flags, 0xAB);
    app.act(Act::Nudge(1, 8));
    app.act(Act::Nudge(1, -90));
    assert_eq!(app.sprite().unwrap().frame[1], 0);
    // A sheet cannot be of no width.
    app.act(Act::Nudge(4, -90));
    assert_eq!(app.sprite().unwrap().frame[4], 1);
    assert_eq!(app.changes(), 1);
    // The steps back: the sheet, two of V, the flags, the width as one.
    app.choose(Row::Sprite(3));
    app.act(Act::Undo);
    assert_eq!(app.chosen, Some(0));
    (0..3).for_each(|_| _ = app.act(Act::Undo));
    assert_eq!(app.sprite().unwrap().frame, [0, 0, 12345, 16, 32, 32]);
    assert!(!app.may_close());
    app.act(Act::No);
    app.act(Act::Undo);
    app.act(Act::Undo);
    assert_eq!(app.changes(), 0);
    assert!(app.may_close());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_frame_is_dragged_on_its_sheet() {
    let (root, app) = small_game("drag");
    let mut shell = Shell::new(app, 96);
    paint(&mut shell, USUAL);
    let app = &mut shell.app;
    // One unit of the sheet is two pixels of the picture.
    let unit = 2 * app.sight.zoom() as i32;
    let (left, top) = app.sight.corner();
    let at = |u: i32, v: i32| (left + u * unit, top + v * unit);
    let click = |app: &mut App, p: (i32, i32)| {
        app.grab(p, 4);
        app.release(p)
    };
    // The smallest sprite at that place, then the one around it.
    assert!(click(app, at(21, 5)));
    assert_eq!(app.sprite().unwrap().name, "dot");
    assert!(click(app, at(30, 14)));
    assert_eq!(app.sprite().unwrap().name, "gun.2");
    assert!(app.sees_whole() && app.row().is_some());

    let drag = |app: &mut App, from: (i32, i32), to: (i32, i32)| {
        app.grab(from, 4);
        // Not in one step, as a hand does.
        app.pull(((from.0 + to.0) / 2, (from.1 + to.1) / 2));
        app.pull(to);
        app.release(to);
        app.sprite().unwrap().frame
    };
    assert_eq!(app.sides_at(at(24, 8), 4), Some([true; 4]));
    assert_eq!(app.sides_at(at(16, 16), 4), Some([true, false, false, true]));
    assert_eq!(app.sides_at(at(8, 8), 4), None);
    // Down and to the left, then beyond the sheet.
    assert_eq!(drag(app, at(24, 8), at(20, 18)), [12, 10, 16, 16, 32, 32]);
    assert_eq!(drag(app, at(20, 18), at(60, 90)), [16, 16, 16, 16, 32, 32]);
    // The right lower corner, then the left side beyond the right one.
    assert_eq!(drag(app, at(32, 32), at(26, 24)), [16, 16, 10, 8, 32, 32]);
    assert_eq!(drag(app, at(16, 20), at(31, 20)), [25, 16, 1, 8, 32, 32]);
    // One undo for every drag.
    app.act(Act::Undo);
    assert_eq!(app.sprite().unwrap().frame, [16, 16, 10, 8, 32, 32]);
    app.act(Act::ResetSprite);
    assert_eq!(app.changes(), 0);

    // Beside of the frame the picture itself moves, and the wheel keeps the
    // point below the mouse.
    let before = app.sight.corner();
    app.grab(at(4, 4), 4);
    app.pull((at(4, 4).0 + 30, at(4, 4).1 + 10));
    app.release((at(4, 4).0 + 30, at(4, 4).1 + 10));
    assert_eq!(app.sight.corner(), (before.0 + 30, before.1 + 10));
    let mouse = (left + 40, top + 50);
    let point = app.sight.point(mouse);
    app.sight.turn(mouse, 3);
    let now = app.sight.point(mouse);
    assert!((point.0 - now.0).abs() < 0.2 && (point.1 - now.1).abs() < 0.2);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn changes_go_into_the_game_and_are_there_next_time() {
    let (root, mut app) = small_game("install");
    let again = || {
        App::new(
            Settings { russian: false, ..Settings::default() },
            Some(root.join("docs")),
            Some(root.join("BZ2R")),
        )
    };
    app.choose(Row::Sprite(1));
    app.act(Act::Nudge(0, -4));
    app.act(Act::Install);
    assert_eq!(app.message.0, Tone::Good, "{}", app.message.1);
    assert!(app.may_close());
    let mut app = again();
    assert_eq!((app.in_game, app.changes(), app.table.sprites[1].frame[0]), (true, 1, 12));
    app.act(Act::Remove);
    // Still in the window, but nowhere else.
    assert!(!app.may_close());
    app.act(Act::No);
    let app = again();
    assert_eq!((app.in_game, app.changes()), (false, 0));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn pictures_and_tables_are_saved() {
    let (root, mut app) = small_game("save");
    app.choose(Row::Sprite(0));
    let path = root.join("one.png");
    app.act(Act::Invert);
    app.picked(&Ask::SavePng(String::new()), &path);
    let one = crate::picture::Picture::read(&path).unwrap();
    assert_eq!((one.w, one.pixels[1]), (32, [254, 255, 248, 255]));
    // Two names that are one for Windows, and one without a sheet.
    app.picked(&Ask::Folder, &root);
    assert!(app.message.1.starts_with("Saved pictures: 4. Empty or without a sheet: 1"), "{}", app.message.1);
    let made =
        fs::read_dir(&root).unwrap().flatten().find(|e| e.file_name().to_string_lossy().starts_with("BZCC"));
    let mut names: Vec<_> =
        fs::read_dir(made.unwrap().path()).unwrap().flatten().map(|e| e.file_name()).collect();
    names.sort();
    assert_eq!(names, ["Gun.1 (2).png", "dot.png", "gun.1.png", "gun.2.png"]);

    app.act(Act::Nudge(0, 3));
    let (text, table) = (root.join("mod/sprite.txt"), root.join("mod/sprite.stb"));
    fs::create_dir_all(text.parent().unwrap()).unwrap();
    app.picked(&Ask::SaveTable(String::new()), &text);
    assert!(app.may_close());
    app.picked(&Ask::SaveTable(String::new()), &table);
    assert!(fs::read(&text).unwrap().starts_with(b"sprite_table\r\n"));

    // The folder of a mod: its table, and the sheets of the game.
    app.act(Act::Nudge(0, 3));
    app.open(text.parent().unwrap());
    assert!(matches!(app.question, Some(Question::Open(_))));
    app.act(Act::Install);
    assert!(app.question.is_some(), "only the question can be answered");
    app.act(Act::Yes);
    assert_eq!((app.other.clone(), app.changes()), (Some(table), 0));
    assert_eq!(app.table.sprites[0].frame[0], 3);
    assert!(app.shown.is_some());
    // Back to the game.
    let own = game::own_table(app.game.as_ref().unwrap());
    app.open(&own);
    assert_eq!((app.other.clone(), app.table.sprites[0].frame[0]), (None, 0));
    app.open(&root.join("docs"));
    assert_eq!(app.message.0, Tone::Bad);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn without_the_game_nothing_breaks() {
    let app = App::new(Settings { russian: false, ..Settings::default() }, None, None);
    let mut shell = Shell::new(app, 96);
    paint(&mut shell, USUAL);
    let all: Vec<Act> = shell.hots.iter().map(|h| h.act).collect();
    for act in all.into_iter().chain([Act::Undo, Act::Refresh, Act::Copy, Act::SavePng, Act::ShowFile]) {
        shell.app.act(act);
        shell.app.go(1);
        shell.app.fold(true);
        shell.app.grab((400, 300), 4);
        shell.app.pull((500, 300));
        shell.app.release((500, 300));
        paint(&mut shell, USUAL);
    }
}

/// `BZCC_GAME=...\BZ2R cargo test pictures_for -- --ignored`: the pictures of the README.
#[test]
#[ignore = "writes to assets"]
fn pictures_for_the_readme() {
    for (russian, chosen, name) in [
        (false, Some("gsitecam.0"), "window-en"),
        (true, Some("gsitecam.0"), "window-ru"),
        (false, None, "window-sheet"),
    ] {
        let docs = std::env::temp_dir();
        let mut app = App::new(Settings { russian, ..Settings::default() }, Some(docs), Some(real_game()));
        let find = |n: &str| app.table.sprites.iter().position(|s| s.name == n);
        match chosen.and_then(find) {
            Some(i) => {
                app.choose(Row::Sprite(i));
                app.act(Act::Whole);
                app.fold(true);
            }
            None => _ = app.act(Act::Row(0)),
        }
        let mut shell = Shell::new(app, 96);
        let (w, h) = USUAL;
        paint(&mut shell, USUAL);
        shell.show_chosen();
        let (dc, bitmap) = canvas(w, h);
        shell.paint(dc, w, h, false);
        let mut info: BITMAPINFO = unsafe { std::mem::zeroed() };
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        (info.bmiHeader.biWidth, info.bmiHeader.biHeight) = (w, -h);
        (info.bmiHeader.biPlanes, info.bmiHeader.biBitCount) = (1, 32);
        let mut data = vec![0u8; (w * h * 4) as usize];
        unsafe { GetDIBits(dc, bitmap, 0, h as u32, data.as_mut_ptr() as *mut _, &mut info, DIB_RGB_COLORS) };
        let pixels = data.as_chunks::<4>().0.iter().map(|p| [p[2], p[1], p[0], 255]).collect();
        let to = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("assets/{name}.png"));
        crate::picture::Picture { w: w as usize, h: h as usize, pixels }.save(&to).unwrap();
    }
}

/// `BZCC_GAME=...\BZ2R BZCC_DOCS=folder cargo test into_a_profile -- --ignored`: another
/// crosshair for the machine gun, to look at in the game itself.
#[test]
#[ignore = "writes into the given folder"]
fn into_a_profile() {
    let docs = PathBuf::from(std::env::var_os("BZCC_DOCS").unwrap());
    let mut app = App::new(Settings::default(), Some(docs), Some(real_game()));
    let gun = app.table.sprites.iter().position(|s| s.name == "gminigun").unwrap();
    app.choose(Row::Sprite(gun));
    app.act(Act::Nudge(0, 64));
    app.act(Act::Nudge(1, 64));
    app.act(Act::Install);
    assert_eq!(app.message.0, Tone::Good, "{}", app.message.1);
}
