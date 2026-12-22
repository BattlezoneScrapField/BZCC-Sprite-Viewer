//! Tests of the table, the pictures and the folders. Those with the real game
//! run with `BZCC_GAME=...\BZ2R cargo test -- --ignored`.

use std::fs;
use std::path::PathBuf;

use crate::colours::Colours;
use crate::game;
use crate::picture::Picture;
use crate::table::{Sprite, Table};

/// An empty folder of this test.
pub fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("bzcc-sprite-viewer-{name}-{}", std::process::id()));
    _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

pub fn sprite(name: &str, file: &str, frame: [u16; 6]) -> Sprite {
    Sprite { name: name.into(), file: file.into(), frame, flags: 0x4065_0000 }
}

/// A picture whose pixels tell where they are.
pub fn map(w: usize, h: usize) -> Picture {
    let pixels = (0..w * h).map(|i| [(i % w) as u8, (i / w) as u8, 7, 255]).collect();
    Picture { w, h, pixels }
}

const TEXT: &str = "sprite_table\r\n\r\n# Name\tFile\r\n\"dot.3\"\t\tcolorize\t124\t79\t3\t3\t128\t128\t0x40650000\r\n\
                    \"gun\"  ir_cann 0 32  64 32 128 128 0x40220000 # mine\r\n\"broken\" x 1 2\r\n@include \"more.lst\"\r\n";

#[test]
fn a_text_keeps_everything_but_the_changed_numbers() {
    let mut table = Table::from_text(TEXT.as_bytes(), |_| None).unwrap();
    assert_eq!(table.missing(), Some("more.lst"));
    assert_eq!(table.sprites.len(), 2);
    assert_eq!(table.sprites[0], sprite("dot.3", "colorize", [124, 79, 3, 3, 128, 128]));
    assert_eq!(table.as_text().unwrap(), TEXT.as_bytes());
    // Sprites of the lost file would be missing in the game.
    assert!(table.binary().is_err());
    table.sprites[1].frame = [7, 32, 100, 32, 128, 256];
    table.sprites[1].flags = 0xAB;
    let new = "\"gun\"  ir_cann 7 32  100 32 128 256 0x000000ab # mine";
    let old = "\"gun\"  ir_cann 0 32  64 32 128 128 0x40220000 # mine";
    assert_eq!(table.as_text().unwrap(), TEXT.replace(old, new).as_bytes());
}

#[test]
fn a_text_takes_its_other_file_too() {
    let root = folder("include");
    let more = root.join("more.lst");
    fs::write(&more, "\"char.1\" bzone 1 2 3 4 128 128 0x40650000\n").unwrap();
    let path = root.join("sprite.TXT");
    fs::write(&path, TEXT).unwrap();
    let mut table = Table::read(&path, |name| game::included(&path, None, name)).unwrap();
    assert_eq!((table.sprites.len(), table.missing()), (3, None));
    let binary = Table::from_binary(&table.binary().unwrap()).unwrap();
    assert!(binary.sprites == table.sprites);
    assert_eq!(table.as_text().unwrap(), TEXT.as_bytes());
    table.sprites[2].frame[0] = 9;
    assert!(table.as_text().unwrap_err().contains("more.lst"));
    // And back: a text made from the binary table has the same sprites.
    let text = binary.as_text().unwrap();
    assert!(Table::from_text(&text, |_| None).unwrap().sprites == binary.sprites);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn other_files_are_no_tables() {
    let root = folder("other");
    for (name, data) in
        [("a.stb", &b"MZ\0\x01"[..]), ("b.stb", &[0; 112]), ("c.txt", b"hello"), ("d.stb", b"")]
    {
        fs::write(root.join(name), data).unwrap();
        assert!(Table::read(&root.join(name), |_| None).is_err(), "{name}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_frame_is_cut_from_a_bigger_picture() {
    let picture = map(64, 32);
    // The sheet has 32 by 32 units: two pixels across are one unit.
    let cut = picture.cut([4, 8, 8, 4, 32, 32]).unwrap();
    assert_eq!(
        (cut.w, cut.h, cut.pixels[0], cut.pixels[16 * 4 - 1]),
        (16, 4, [8, 8, 7, 255], [23, 11, 7, 255])
    );
    assert!(picture.cut([0, 0, 0, 8, 32, 32]).is_none());
    assert!(picture.cut([40, 0, 8, 8, 32, 32]).is_none());
    // What reaches beyond the sheet is left out.
    assert_eq!(picture.cut([24, 0, 60, 8, 32, 32]).unwrap().w, 16);
    assert_eq!(picture.area([1, 1, 65535, 1, 1, 0]), [64, 32, 4194304, 64]);
}

fn dds(w: u32, h: u32, flags: u32, code: &[u8; 4], bits: u32, masks: [u32; 4], data: &[u8]) -> Vec<u8> {
    let mut head = [0u32; 32];
    (head[1], head[3], head[4], head[19], head[20]) = (124, h, w, 32, flags);
    head[21] = u32::from_le_bytes(*code);
    head[22] = bits;
    head[23..27].copy_from_slice(&masks);
    let mut out: Vec<u8> = head.iter().flat_map(|n| n.to_le_bytes()).collect();
    out[..4].copy_from_slice(b"DDS ");
    out.extend(data);
    out
}

#[test]
fn pictures_of_all_kinds() {
    let root = folder("kinds");
    let path = root.join("a.dds");
    let read = |data: Vec<u8>| {
        fs::write(&path, data).unwrap();
        Picture::read(&path)
    };
    let argb = [0xFF_0000, 0xFF00, 0xFF, 0xFF00_0000];
    let two = read(dds(2, 1, 0x41, &[0; 4], 32, argb, &[3, 2, 1, 4, 7, 6, 5, 8])).unwrap();
    assert_eq!(two.pixels, [[1, 2, 3, 4], [5, 6, 7, 8]]);
    // Sixteen bits: 5 red, 6 green, 5 blue, no alpha.
    let short = read(dds(1, 1, 0x40, &[0; 4], 16, [0xF800, 0x7E0, 0x1F, 0], &[0x1F, 0xF8])).unwrap();
    assert_eq!(short.pixels, [[255, 0, 255, 255]]);
    let light = read(dds(1, 1, 0x20000, &[0; 4], 8, [0xFF, 0, 0, 0], &[9])).unwrap();
    assert_eq!(light.pixels, [[9, 9, 9, 255]]);
    // A red block, and a picture that is no multiple of four.
    let red = [0x00, 0xF8, 0x00, 0xF8, 0, 0, 0, 0];
    let block = read(dds(3, 2, 4, b"DXT1", 0, [0; 4], &red)).unwrap();
    assert_eq!((block.w, block.h, block.pixels), (3, 2, vec![[255, 0, 0, 255]; 6]));
    let mut newer = 72u32.to_le_bytes().to_vec();
    newer.extend([0; 16]);
    newer.extend(red);
    assert_eq!(read(dds(4, 4, 4, b"DX10", 0, [0; 4], &newer)).unwrap().pixels, [[255, 0, 0, 255]; 16]);
    // Too short, too big, unknown.
    assert!(read(dds(8, 8, 4, b"DXT1", 0, [0; 4], &red)).is_err());
    assert!(read(dds(1 << 20, 1 << 20, 4, b"DXT1", 0, [0; 4], &red)).is_err());
    assert!(read(dds(4, 4, 4, b"BC5S", 0, [0; 4], &red)).is_err());
    assert!(read(b"DDS ".to_vec()).is_err());

    let mut picture = map(5, 3);
    picture.pixels[4] = [1, 2, 3, 0];
    for ending in ["png", "tga"] {
        let path = root.join("b").with_extension(ending);
        picture.save(&path).unwrap();
        assert!(Picture::read(&path).unwrap() == picture, "{ending}");
    }
    picture.save(&root.join("b.bmp")).unwrap();
    assert!(picture.save(&root.join("b.what")).is_err());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn colours_do_what_they_say() {
    let turn = |change: Colours, pixel: [u8; 4]| {
        let mut p = Picture { w: 1, h: 1, pixels: vec![pixel] };
        change.on(&mut p);
        p.pixels[0]
    };
    let usual = Colours::default();
    for pixel in [[0, 0, 0, 0], [255, 1, 128, 77], [13, 200, 90, 255]] {
        assert_eq!(turn(usual, pixel), pixel);
        // Through the whole way without a change.
        assert_eq!(turn(Colours { hue: 360, ..usual }, pixel), pixel);
        let twice = Colours { invert: true, ..usual };
        assert_eq!(turn(twice, turn(twice, pixel)), pixel);
    }
    assert_eq!(turn(Colours { hue: 120, ..usual }, [255, 0, 0, 9]), [0, 255, 0, 9]);
    assert_eq!(turn(Colours { hue: -120, ..usual }, [200, 100, 100, 9]), [100, 100, 200, 9]);
    assert_eq!(turn(Colours { saturation: 0, ..usual }, [255, 0, 0, 9]), [76, 76, 76, 9]);
    assert_eq!(turn(Colours { brightness: 50, ..usual }, [200, 100, 0, 9]), [100, 50, 0, 9]);
    assert_eq!(turn(Colours { contrast: 200, ..usual }, [128, 64, 250, 9]), [129, 1, 255, 9]);
    assert_eq!(turn(Colours { gamma: 200, ..usual }, [64, 255, 0, 9]), [128, 255, 0, 9]);
}

#[test]
fn into_the_game_and_out_again() {
    let docs = folder("docs");
    let table = |name: &str| {
        let t = Table::from_text(format!("\"{name}\" a 0 0 1 1 2 2 0x1").as_bytes(), |_| None).unwrap();
        t.binary().unwrap()
    };
    assert_eq!(game::in_game(&docs), None);
    game::remove(&docs).unwrap();
    game::install(&docs, &table("one")).unwrap();
    game::install(&docs, &table("two")).unwrap();
    let ours = game::in_game(&docs).unwrap();
    assert_eq!(fs::read(&ours).unwrap(), table("two"));
    // A file that someone else put there stays.
    let guest = ours.with_file_name("notes.md");
    fs::write(&guest, "mine").unwrap();
    game::remove(&docs).unwrap();
    assert!(guest.is_file() && game::in_game(&docs).is_none());
    assert!(game::install(&docs, &table("one")).is_err(), "a folder of someone else");
    fs::remove_file(&guest).unwrap();
    // The game does not take the same name twice.
    fs::create_dir_all(docs.join("addon/Mod/deep")).unwrap();
    fs::write(docs.join("addon/Mod/deep/SPRITE.stb"), b"x").unwrap();
    assert!(game::install(&docs, &table("one")).unwrap_err().contains("Mod"));
    fs::remove_dir_all(docs.join("addon/Mod")).unwrap();
    game::install(&docs, &table("one")).unwrap();
    game::remove(&docs).unwrap();
    assert_eq!(fs::read_dir(docs.join("addon")).unwrap().count(), 0);
    fs::remove_dir_all(docs).unwrap();
}

#[test]
fn a_mod_and_its_pictures_are_found() {
    let root = folder("mods");
    let item = root.join("624970/123");
    let table = item.join("Units/Weapons/sprite.stb");
    fs::create_dir_all(table.parent().unwrap()).unwrap();
    fs::create_dir_all(item.join("Art")).unwrap();
    for file in ["Units/Weapons/sprite.stb", "Units/sprite.txt", "Art/gun.png", "Art/Gun.DDS", "Art/read.me"]
    {
        fs::write(item.join(file), "").unwrap();
    }
    fs::write(root.join("gun.dds"), "").unwrap();
    assert_eq!(game::root(&table), item);
    assert_eq!(game::root(&root.join("sprite.stb")), root);
    assert_eq!(game::table_in(&item), Some(table));
    assert_eq!(game::table_in(&item.join("Art")), None);
    let found = game::pictures(&[item.clone(), root.clone()]);
    assert_eq!(found.len(), 1);
    assert_eq!(found["gun"], item.join("Art/Gun.DDS"));
    assert_eq!(game::file_name(r#"a:b/c"d.1"#), "a_b_c_d.1");
    fs::remove_dir_all(root).unwrap();
}

/// The folder `BZ2R`.
pub fn real_game() -> PathBuf {
    PathBuf::from(std::env::var_os("BZCC_GAME").expect("BZCC_GAME"))
}

#[test]
#[ignore = "needs the game"]
fn the_table_of_the_game_comes_back_byte_for_byte() {
    let path = game::own_table(&real_game());
    let table = Table::read(&path, |_| None).unwrap();
    assert!(table.binary().unwrap() == fs::read(&path).unwrap());
    // Its text says the same, with the letters from the other file.
    let path = path.with_file_name("sprite.txt");
    let text = Table::read(&path, |name| game::included(&path, Some(&real_game()), name)).unwrap();
    assert_eq!((text.sprites.len(), text.missing()), (table.sprites.len(), None));
    assert!(text.sprites == table.sprites);
    assert!(text.as_text().unwrap() == fs::read(&path).unwrap());
    // Every sheet of the game can be read.
    let found = game::pictures(&[real_game().join("bz2r_res")]);
    for s in &table.sprites {
        let file = found.get(&s.file.to_lowercase()).unwrap_or_else(|| panic!("{}", s.file));
        if let Err(e) = Picture::read(file) {
            panic!("{}: {e}", file.display());
        }
    }
}

/// `BZCC_OLD=folder`: sprites cut by the Python version, as `width height pixels`.
#[test]
#[ignore = "needs sprites cut by the old tool"]
fn sprites_are_cut_like_the_old_tool_did() {
    let old = PathBuf::from(std::env::var_os("BZCC_OLD").unwrap());
    let table = Table::read(&game::own_table(&real_game()), |_| None).unwrap();
    let found = game::pictures(&[real_game().join("bz2r_res")]);
    let (mut same, mut off) = (0, 0);
    for s in &table.sprites {
        let Ok(data) = fs::read(old.join(format!("{}.raw", s.name))) else { continue };
        let int = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) as usize;
        let cut = Picture::read(&found[&s.file.to_lowercase()]).unwrap().cut(s.frame).unwrap();
        assert_eq!((cut.w, cut.h), (int(0), int(4)), "{}", s.name);
        let far =
            cut.pixels.as_flattened().iter().zip(&data[8..]).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
        // The two ways to unpack a block round differently.
        assert!(far <= 1, "{}: {far}", s.name);
        off += usize::from(far > 0);
        same += 1;
    }
    println!("{same} sprites, {off} of them with a pixel lighter or darker by one of 255");
    assert!(same > 100);
}
