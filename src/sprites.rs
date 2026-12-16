//! Pixel art kept as text: each figure is the left half of a symmetrical 16 x 16
//! picture, plus rectangles for what it holds.

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

pub const SIZE: usize = 16;
type Half = [&'static str; SIZE];
type Rgb = [u8; 3];

struct Figure {
    half: Half,
    /// The rows that change while the figure acts.
    acting: &'static [(usize, &'static str)],
    palette: &'static [(char, Rgb)],
    held: &'static [Held],
}

/// Something in a hand. It turns about the grip, which is given in pixels.
struct Held {
    grip: (f32, f32),
    /// x, y, width, height, colour.
    parts: &'static [(usize, usize, usize, usize, char)],
}

impl Figure {
    fn acting_half(&self) -> Half {
        let mut half = self.half;
        for &(row, pixels) in self.acting {
            half[row] = pixels;
        }
        half
    }
}

const VALOR: Figure = Figure {
    half: [
        "......oo", ".....ohh", "....ohHH", "....ohhh", "....ohss", "....osks", "....osss", "...ocoss",
        "..occaaa", "..ocaAaa", "..osaaAA", "..ocaaaa", "..ocobbb", "...oobbo", "....obbo", "....oooo",
    ],
    acting: &[(8, "occccaaa"), (9, "ssocaAaa"), (10, "...caaAA")],
    palette: &[
        ('o', [38, 24, 44]),
        ('h', [176, 72, 58]),
        ('H', [222, 118, 84]),
        ('s', [246, 208, 176]),
        ('k', [44, 30, 60]),
        ('c', [148, 40, 62]),
        ('a', [142, 158, 186]),
        ('A', [216, 228, 240]),
        ('b', [84, 78, 116]),
        ('w', [230, 240, 250]),
        ('W', [214, 164, 76]),
    ],
    held: &[Held {
        grip: (14.5, 10.5),
        parts: &[(14, 2, 1, 8, 'w'), (13, 10, 3, 1, 'W'), (14, 11, 1, 2, 'W')],
    }],
};

const REASON: Figure = Figure {
    half: [
        ".......o", "......oh", "......oh", ".....ohh", "....ohhH", "..oohhhh", ".ohhHHHH", "..oooooo",
        "....osks", "....osss", "...occos", "..occcaa", "..occcAa", "..oscccA", "..occccc", "..oooooo",
    ],
    acting: &[(8, "....osws"), (10, "occcccos"), (11, "ssocccaa"), (12, "..occcAa"), (13, "..occccA")],
    palette: &[
        ('o', [22, 22, 52]),
        ('h', [58, 74, 156]),
        ('H', [104, 134, 220]),
        ('s', [238, 204, 180]),
        ('k', [30, 30, 70]),
        ('c', [52, 60, 130]),
        ('a', [222, 196, 120]),
        ('A', [250, 232, 168]),
        ('w', [136, 236, 250]),
        ('W', [134, 96, 66]),
    ],
    held: &[Held { grip: (1.5, 11.5), parts: &[(1, 8, 1, 8, 'W'), (0, 5, 3, 3, 'w')] }],
};

const MERCY: Figure = Figure {
    half: [
        "........", ".....ooo", "....ohhh", "...ohhHH", "...ohhhh", "...ohsss", "...ohsks", "...ohsss",
        "...ohhss", "...ohaaa", "..osaaAa", "..osaAAa", "...oaaaA", "...oaaaa", "..oaaaaa", "..oooooo",
    ],
    acting: &[(6, "...ohsss"), (7, "...ohkks"), (9, "osaaaaaa"), (10, "osoaaaAa"), (11, "..oaaAAa")],
    palette: &[
        ('o', [58, 40, 62]),
        ('h', [224, 178, 116]),
        ('H', [252, 224, 160]),
        ('s', [252, 220, 198]),
        ('k', [64, 88, 92]),
        ('a', [226, 226, 240]),
        ('A', [130, 204, 178]),
        ('w', [255, 236, 160]),
        ('W', [150, 112, 72]),
    ],
    held: &[Held { grip: (14.5, 8.5), parts: &[(14, 8, 1, 2, 'W'), (13, 10, 3, 3, 'w')] }],
};

const WHIMSY: Figure = Figure {
    half: [
        "...oo...", "..ohho..", "..ohhhoo", "...ohhhh", "...ohHhh", "....ohhh", "....osss", "....osks",
        "....osss", ".....oss", "...occaa", "..ocoaAa", "..os.oaa", "....obbo", "....obo.", "....ooo.",
    ],
    acting: &[(10, "osccccaa"), (11, "osooaaAa"), (12, ".....oaa")],
    palette: &[
        ('o', [34, 26, 46]),
        ('h', [132, 78, 172]),
        ('H', [196, 134, 226]),
        ('s', [240, 200, 170]),
        ('k', [40, 96, 74]),
        ('c', [74, 152, 118]),
        ('a', [66, 128, 104]),
        ('A', [240, 206, 98]),
        ('b', [72, 50, 92]),
        ('w', [222, 232, 246]),
        ('W', [196, 134, 226]),
    ],
    held: &[
        Held { grip: (14.5, 12.5), parts: &[(14, 8, 1, 4, 'w'), (14, 12, 1, 2, 'W')] },
        Held { grip: (1.5, 12.5), parts: &[(1, 8, 1, 4, 'w'), (1, 12, 1, 2, 'W')] },
    ],
};

/// Foes share letters (b body, B light, d dark, e glow) and take their stratum's colours.
const FOES: [Half; crate::sim::FOE_KINDS as usize] = [
    [
        "........", "........", "........", ".....ooo", "...oobbb", "..obbBBb", ".obbBbbb", ".obbbbbb",
        "obbboobb", "obbboebb", "obbbbbbb", "obbbbddd", "obbbbbdd", ".obbbbbb", ".obobbob", "..o.oo.o",
    ],
    [
        "........", ".o....o.", "..o...o.", "ooo..o.o", "obboo.ob", "obBBboob", "obBeeBob", "obBeeBbb",
        "obbBBbbB", ".obbbbbB", "..oobbbb", "..obbobb", "..obBBob", "...obbob", "....oo.o", "........",
    ],
    [
        "........", "..o..o..", "...o..oo", "....oobb", "..oobBBB", ".obbBBBB", ".obBBBoo", "obbBBoee",
        "obbBBoed", "obbBBoee", ".obBBBoo", ".obbBBBB", "..oobbbb", "....oobb", ".....o.o", "....o..o",
    ],
    [
        ".....ooo", "....oBBB", "...oBBBB", "...oBdeB", "...oBddB", "...oBBBB", "...oBBBd", "....oBBB",
        "..ooobBB", ".obbbbob", ".obbbbbb", ".obobbbb", ".o.obbbb", "....obbo", ".....ob.", "......o.",
    ],
    [
        "......oo", ".....o..", "......oo", "....oobb", "...obBBB", "..obBeee", "..oBeeee", "..oBeeed",
        "..oBeeed", "..oBeeee", "..obBeee", "...obBBB", "....oobb", "....o.oo", "...o....", "........",
    ],
];

/// The Nightmare of each stratum, finer than the rest since it stands twice as tall, in
/// the letters and colours of the foes there.
const NIGHTMARES: [[&str; SIZE * 2]; crate::sim::STRATA as usize] = [
    // A wave with a face.
    [
        "................",
        "......o.........",
        "....ooBoo.......",
        "...oBBBBBo......",
        "..oBBBBBBBo.....",
        ".oBBbbbbbBBo....",
        "oBBbbbbbbbBBo...",
        "oBBbbbooobbBo...",
        "oBBbboo..obBo...",
        "oBbbbbbo..oo....",
        "oBbbbbbo.....ooo",
        "oBbbbbbo...ooBBB",
        "oBbbbbbooooBBBBb",
        "obBbbbbobbBbbbbb",
        "obbbbbbobBbbbbbb",
        "obbbbbbbbbbdddbb",
        "obbbbbbbbbdeeebb",
        "obbbbbbbbbdeeedb",
        "obbbbbbbbbdeeebb",
        "obbbbbbbbbbdddbb",
        "obbbbbbbbbbbbbbb",
        "obbbbbbbbbbbdddd",
        "obbbbbbbbbbbbddd",
        "obbbbbbbbbbbbbbb",
        "obbBBbbbbbBBbbbb",
        "obBbbBBbbBbbBBbb",
        "BBbbbbbBBbbbbbBB",
        "BBbbbbBBBbbbbBBB",
        "bbBbbBbbbBbbBbbb",
        "bbbBBbbbbbBBbbbb",
        "dddddddddddddddd",
        "dddddddddddddddd",
    ],
    // The keeper of a tower of books.
    [
        "...........ooooo",
        "..........obebbb",
        "..........obbbbb",
        ".........ooooooo",
        "........odeddddd",
        "........oddddddd",
        "........oooooooo",
        ".........ooBBBBB",
        "........oooBBBBB",
        ".......obebbbbbb",
        ".......obbbbbbbb",
        ".......ooooooooo",
        "........ooBBBBBB",
        ".........oBBBBBB",
        "..........oobddd",
        "..........obBBBd",
        "..........oBeeeB",
        "..........oBeeeB",
        "..........obBBBd",
        ".........obbbddd",
        ".........obbbbbd",
        "........obbbbbbb",
        "........obbbbbbb",
        ".......obBBBBBBd",
        "......obbBBBBBBd",
        "......obbBbbbbBd",
        ".....obbbBBBBBBd",
        ".....obbbbbbBBBd",
        "....obbbbooooooo",
        "....odbbdbbdbbdb",
        "...obdbbdbbdbbdb",
        "...obdbbdbbdbbdb",
    ],
    // A clock on a chain.
    [
        "..............oB",
        "..............oB",
        ".............oBo",
        ".............oBo",
        "..............oB",
        "..............oB",
        ".............obb",
        "............obbo",
        "............obbo",
        "..........ooobbb",
        ".........obbbbbb",
        "........obbbbbbd",
        ".......obbbbBBBd",
        "......obbbBbBBBB",
        ".....obbbBBBBBBB",
        ".....obbbBBBBBBB",
        "....obbbBBBdeeBB",
        "....obbbBBBdeeBB",
        "....obbBBBBdeeBB",
        "....obbddBBBBBBd",
        "....obbddBBBBBdd",
        "....obbBBBBBBBdd",
        "....obbbBBBBBddd",
        "....odbbBBBBddBB",
        ".....obbbBdddBBB",
        ".....odbbBdBBBBB",
        "......odbbBbBBBB",
        ".......odbbbBBBd",
        "........odbbbbbd",
        ".........odddbbb",
        "..........oooddd",
        ".............ooo",
    ],
    // A bird of folded paper.
    [
        "................",
        "o...............",
        "Bo..............",
        "oBo............o",
        "oBBo..........oB",
        "oBBBo........oBB",
        "oBBBBo......oBBB",
        "oBBBBBo....oBeeB",
        "oBBBBBBo...obeeB",
        "oBBBBBBo...obbbb",
        ".obBBBBBo...obbb",
        ".obbbBBBBo...obd",
        ".obbbbBBBBo..oBd",
        ".obbbbbbBBBooBBd",
        ".obbbbbbbbBBBBBB",
        ".obbbbbbbbbbBBBB",
        "..obbbbbbbbBBBBB",
        "..obbbbbbbBBBBBB",
        "..odddddddddBBBB",
        "...oddddddbbddBB",
        "....oddddddbbbdd",
        ".....oddddobbbbb",
        "......oddo.obbbb",
        ".......oo..obbbb",
        "............obbb",
        "............obbb",
        ".............obb",
        ".............obb",
        "..............ob",
        "..............ob",
        "...............o",
        "................",
    ],
    // One with eyes and no mouth.
    [
        ".............ooo",
        "............obbb",
        "...........obbbb",
        "..........obbbbd",
        "..........obbddd",
        ".........obbddBB",
        ".........obbdBBB",
        ".........obbdBBB",
        ".........obdBeeB",
        ".........obdBddB",
        ".........obbBBBB",
        ".......oooobdBBB",
        "......obbbbbdBBB",
        "......obbbbbbddB",
        "......obbbbbbbbd",
        "......obbbobbbbd",
        "......obbobbbbbd",
        ".....obbbobbbbbd",
        ".....obbbobbbbbd",
        ".....obbbobbdbbd",
        ".....obbbobbdbbd",
        ".....obbbobbdbbd",
        ".....obbbobbdbbd",
        ".....obbbbbbdbbd",
        ".....obbbbbbdbbd",
        ".....oBBBbbbdbbd",
        ".....oBBBbbbdbbd",
        ".....oBoBbbbdbbd",
        ".....oBoBbobdobd",
        "......oobbobdobd",
        ".......obbobdobd",
        ".......obbobdobd",
    ],
];

const FOE_PALETTES: [[(char, Rgb); 5]; crate::sim::STRATA as usize] = [
    [
        ('o', [16, 22, 48]),
        ('b', [58, 88, 138]),
        ('B', [118, 168, 206]),
        ('d', [24, 32, 70]),
        ('e', [255, 226, 140]),
    ],
    [
        ('o', [12, 32, 34]),
        ('b', [46, 108, 94]),
        ('B', [128, 192, 148]),
        ('d', [16, 50, 50]),
        ('e', [214, 255, 170]),
    ],
    [
        ('o', [42, 22, 22]),
        ('b', [150, 84, 50]),
        ('B', [226, 158, 84]),
        ('d', [72, 34, 34]),
        ('e', [255, 244, 180]),
    ],
    [
        ('o', [52, 44, 70]),
        ('b', [156, 146, 178]),
        ('B', [230, 224, 232]),
        ('d', [82, 66, 106]),
        ('e', [255, 128, 130]),
    ],
    [
        ('o', [8, 6, 14]),
        ('b', [52, 38, 66]),
        ('B', [104, 76, 112]),
        ('d', [20, 14, 28]),
        ('e', [255, 92, 128]),
    ],
];

/// What heroes can wear, in the order of the kinds in the rules.
const KEEPSAKES: [Half; crate::sim::KEEPSAKE_KINDS as usize] = [
    [
        "......oo", "......og", "......oo", "....oogg", "...ogggG", "..oggwww", "..ogwwww", ".oggwwwk",
        ".oggwwwk", ".oggwwkk", "..ogwwww", "..oggwww", "...ogggg", "....oogg", "......oo", "........",
    ],
    [
        "........", "........", "..oooooo", ".orrrrrr", ".orRRRRR", ".orrrrrr", ".ooooooo", ".okkkkgk",
        ".okkkggg", ".okkkkgk", ".ooooooo", ".orrrrrr", ".orrrggr", ".orrrrrr", ".ooooooo", "........",
    ],
    [
        "........", "........", "........", "oooooooo", "owwwwwww", "oowwwwww", "owowwwww", "owwowwww",
        "owwwowww", "owwwworr", "owwwwwrR", "owwwwwrr", "owwwwwww", "oooooooo", "........", "........",
    ],
    [
        "......oo", "......ok", "....oooo", "...okkkk", "..orrRRg", ".orrRRgg", ".orrRggG", ".orrRggG",
        ".orrRggG", ".orrRggG", ".orrRRgg", "..orrRRg", "...okkkk", "....oooo", "......gg", "......gg",
    ],
    [
        "........", ".....ooo", "...ooggg", "..oggGGG", "..ogGggg", ".ogGggoo", ".ogGgogg", ".ogGgogg",
        ".ogGgogg", ".ogGgogg", ".ogGggoo", "..ogGggg", "..oggggg", "...ooggg", ".....ooo", "........",
    ],
];

const KEEPSAKE_PALETTE: [(char, Rgb); 7] = [
    ('o', [30, 24, 44]),
    ('g', [214, 160, 72]),
    ('G', [255, 226, 140]),
    ('r', [156, 52, 66]),
    ('R', [222, 104, 92]),
    ('w', [236, 236, 246]),
    ('k', [62, 54, 92]),
];

/// The moon, asleep.
const ICON: [(char, Rgb); 4] =
    [('n', [26, 24, 58]), ('m', [240, 236, 212]), ('k', [58, 50, 92]), ('r', [232, 170, 160])];
const ICON_HALF: Half = [
    "..nnnnnn", ".nnnnnnn", "nnnnnmmm", "nnnmmmmm", "nnnmmmmm", "nnmmmmmm", "nnmmmmmm", "nnmkmmkm",
    "nnmmkkmm", "nnrrmmmm", "nnmmmmmm", "nnnmmmmk", "nnnmmmmm", "nnnnnmmm", ".nnnnnnn", "..nnnnnn",
];

fn paint(half: &[&str], colour: impl Fn(char) -> Option<Rgb>) -> Vec<u8> {
    let size = half.len();
    let mut pixels = vec![0; size * size * 4];
    for (y, row) in half.iter().enumerate() {
        for (x, letter) in row.chars().enumerate() {
            let Some([r, g, b]) = colour(letter) else { continue };
            for x in [x, size - 1 - x] {
                let at = (y * size + x) * 4;
                pixels[at..at + 4].copy_from_slice(&[r, g, b, 255]);
            }
        }
    }
    pixels
}

fn find(palette: &[(char, Rgb)], letter: char) -> Option<Rgb> {
    palette.iter().find(|(l, _)| *l == letter).map(|(_, rgb)| *rgb)
}

pub fn image(size: usize, pixels: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d { width: size as u32, height: size as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}

const HEROES: [&Figure; crate::sim::HEROES] = [&VALOR, &REASON, &MERCY, &WHIMSY];

fn hold(pixels: &mut [u8], held: &Held, palette: &[(char, Rgb)]) {
    for &(left, top, width, height, letter) in held.parts {
        let [r, g, b] = find(palette, letter).expect("held items use palette colours");
        for y in top..top + height {
            for x in left..left + width {
                let at = (y * SIZE + x) * 4;
                pixels[at..at + 4].copy_from_slice(&[r, g, b, 255]);
            }
        }
    }
}

/// The whole hero, with what it holds.
pub fn hero(index: usize) -> Image {
    let figure = HEROES[index];
    let mut pixels = paint(&figure.half, |l| find(figure.palette, l));
    for held in figure.held {
        hold(&mut pixels, held, figure.palette);
    }
    image(SIZE, pixels)
}

/// The hero with empty hands, at rest and while acting.
pub fn hero_poses(index: usize) -> [Image; 2] {
    let figure = HEROES[index];
    [figure.half, figure.acting_half()].map(|half| image(SIZE, paint(&half, |l| find(figure.palette, l))))
}

/// What the hero holds, each with its grip as a point of a picture that is 1 wide and
/// high, with the middle at zero.
pub fn hero_held(index: usize) -> Vec<(Image, Vec2)> {
    let figure = HEROES[index];
    let one = |held: &Held| {
        let mut pixels = vec![0; SIZE * SIZE * 4];
        hold(&mut pixels, held, figure.palette);
        let side = SIZE as f32;
        (image(SIZE, pixels), Vec2::new(held.grip.0 / side - 0.5, 0.5 - held.grip.1 / side))
    };
    figure.held.iter().map(one).collect()
}

/// The kind after the last is the stratum's Nightmare, as in the rules.
pub fn foe(kind: usize, stratum: usize) -> Image {
    let half: &[&str] = FOES.get(kind).map_or(&NIGHTMARES[stratum], |half| half);
    image(half.len(), paint(half, |l| find(&FOE_PALETTES[stratum], l)))
}

/// The game's icon as RGBA, each pixel of the art drawn as a square of this size.
pub fn icon(scale: usize) -> Vec<u8> {
    let art = paint(&ICON_HALF, |l| find(&ICON, l));
    let side = SIZE * scale;
    (0..side * side)
        .flat_map(|n| {
            let at = (n / side / scale * SIZE + n % side / scale) * 4;
            [art[at], art[at + 1], art[at + 2], art[at + 3]]
        })
        .collect()
}

pub fn keepsake(kind: usize) -> Image {
    image(SIZE, paint(&KEEPSAKES[kind], |l| find(&KEEPSAKE_PALETTE, l)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::image::{CompressedImageFormats, ImageType};

    /// The icon as a Windows .ico file with uncompressed pictures.
    fn ico() -> Vec<u8> {
        let scales = [1, 2, 3, 4, 8, 16];
        let mut head = Vec::new();
        let mut pictures = Vec::new();
        for n in [0, 1, scales.len() as u16] {
            head.extend(n.to_le_bytes());
        }
        for scale in scales {
            let side = SIZE * scale;
            let mask = side.div_ceil(32) * 4 * side;
            let size = (40 + side * side * 4 + mask) as u32;
            let at = (6 + 16 * scales.len() + pictures.len()) as u32;
            // 256 is written as 0.
            head.extend([side as u8, side as u8, 0, 0, 1, 0, 32, 0]);
            head.extend(size.to_le_bytes());
            head.extend(at.to_le_bytes());
            // The height counts the mask as well.
            for n in [40, side as u32, side as u32 * 2, 32 << 16 | 1, 0, 0, 0, 0, 0, 0] {
                pictures.extend(n.to_le_bytes());
            }
            for row in icon(scale).chunks(side * 4).rev() {
                pictures.extend(row.chunks(4).flat_map(|p| [p[2], p[1], p[0], p[3]]));
            }
            pictures.resize(pictures.len() + mask, 0);
        }
        head.extend(pictures);
        head
    }

    #[test]
    fn the_icon_file_is_drawn_from_the_art() {
        assert!(include_bytes!("../assets/icon.ico") == ico().as_slice(), "run the test draw_icon");
    }

    /// The pictures for a home screen: name, and the icon in that size. Phones cut the
    /// last one to a shape of their own, so its corners are filled.
    fn web_icons() -> [(&'static str, Image); 3] {
        let night = find(&ICON, 'n').unwrap();
        let mut full = icon(32);
        for pixel in full.chunks_mut(4).filter(|p| p[3] == 0) {
            pixel.copy_from_slice(&[night[0], night[1], night[2], 255]);
        }
        [
            ("web/icon-192.png", image(192, icon(12))),
            ("web/icon-512.png", image(512, icon(32))),
            ("web/icon-full.png", image(512, full)),
        ]
    }

    #[test]
    fn the_web_icons_are_drawn_from_the_art() {
        for (file, picture) in web_icons() {
            let kept = Image::from_buffer(
                &std::fs::read(file).unwrap(),
                ImageType::Extension("png"),
                CompressedImageFormats::NONE,
                true,
                ImageSampler::nearest(),
                RenderAssetUsages::RENDER_WORLD,
            );
            assert!(kept.unwrap().data == picture.data, "{file}: run the test draw_icon");
        }
    }

    #[test]
    #[ignore = "writes assets/icon.ico and the icons in web/"]
    fn draw_icon() {
        std::fs::write("assets/icon.ico", ico()).unwrap();
        for (file, picture) in web_icons() {
            picture.try_into_dynamic().unwrap().save(file).unwrap();
        }
    }

    #[test]
    fn every_figure_is_whole_and_coloured() {
        let check = |half: &[&str], palette: &[(char, Rgb)]| {
            for row in half {
                assert_eq!(row.len(), half.len() / 2, "{row}");
                for letter in row.chars().filter(|&l| l != '.') {
                    assert!(find(palette, letter).is_some(), "{letter} in {row}");
                }
            }
        };
        for figure in HEROES {
            check(&figure.half, figure.palette);
            check(&figure.acting_half(), figure.palette);
            assert!(figure.acting_half() != figure.half);
        }
        for palette in &FOE_PALETTES {
            for half in &FOES {
                check(half, palette);
            }
        }
        for (nightmare, palette) in NIGHTMARES.iter().zip(&FOE_PALETTES) {
            check(nightmare, palette);
        }
        check(&ICON_HALF, &ICON);
        for half in &KEEPSAKES {
            check(half, &KEEPSAKE_PALETTE);
        }
        for index in 0..crate::sim::HEROES {
            hero(index);
            assert!(!hero_held(index).is_empty());
        }
    }
}
