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
    palette: &'static [(char, Rgb)],
    /// x, y, width, height, colour.
    held: &'static [(usize, usize, usize, usize, char)],
}

const VALOR: Figure = Figure {
    half: [
        "......oo", ".....ohh", "....ohHH", "....ohhh", "....ohss", "....osks", "....osss", "...ocoss",
        "..occaaa", "..ocaAaa", "..osaaAA", "..ocaaaa", "..ocobbb", "...oobbo", "....obbo", "....oooo",
    ],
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
    held: &[(14, 2, 1, 8, 'w'), (13, 10, 3, 1, 'W'), (14, 11, 1, 2, 'W')],
};

const REASON: Figure = Figure {
    half: [
        ".......o", "......oh", "......oh", ".....ohh", "....ohhH", "..oohhhh", ".ohhHHHH", "..oooooo",
        "....osks", "....osss", "...occos", "..occcaa", "..occcAa", "..oscccA", "..occccc", "..oooooo",
    ],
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
    held: &[(1, 8, 1, 8, 'W'), (0, 5, 3, 3, 'w')],
};

const MERCY: Figure = Figure {
    half: [
        "........", ".....ooo", "....ohhh", "...ohhHH", "...ohhhh", "...ohsss", "...ohsks", "...ohsss",
        "...ohhss", "...ohaaa", "..osaaAa", "..osaAAa", "...oaaaA", "...oaaaa", "..oaaaaa", "..oooooo",
    ],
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
    held: &[(14, 8, 1, 2, 'W'), (13, 10, 3, 3, 'w')],
};

const WHIMSY: Figure = Figure {
    half: [
        "...oo...", "..ohho..", "..ohhhoo", "...ohhhh", "...ohHhh", "....ohhh", "....osss", "....osks",
        "....osss", ".....oss", "...occaa", "..ocoaAa", "..os.oaa", "....obbo", "....obo.", "....ooo.",
    ],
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
    held: &[(14, 8, 1, 4, 'w'), (14, 12, 1, 2, 'W'), (1, 8, 1, 4, 'w'), (1, 12, 1, 2, 'W')],
};

/// Foes share letters (b body, B light, d dark, e glow) and take their stratum's colours.
const FOES: [Half; 6] = [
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
    [
        ".o......", "obo.....", "obbo..oo", ".obboobb", "..obbbbB", "..obbbBB", "..obddBB", ".obbdedB",
        ".obbbddB", "obbbbbBB", "obBbbbbb", "obBbdBdB", "obbbddBd", ".obbbbbb", ".oboobbo", "..o..oo.",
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

fn paint(half: &Half, colour: impl Fn(char) -> Option<Rgb>) -> Vec<u8> {
    let mut pixels = vec![0; SIZE * SIZE * 4];
    for (y, row) in half.iter().enumerate() {
        for (x, letter) in row.chars().enumerate() {
            let Some([r, g, b]) = colour(letter) else { continue };
            for x in [x, SIZE - 1 - x] {
                let at = (y * SIZE + x) * 4;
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

pub fn hero(index: usize) -> Image {
    let figure = [&VALOR, &REASON, &MERCY, &WHIMSY][index];
    let mut pixels = paint(&figure.half, |l| find(figure.palette, l));
    for &(left, top, width, height, letter) in figure.held {
        let [r, g, b] = find(figure.palette, letter).expect("held items use palette colours");
        for y in top..top + height {
            for x in left..left + width {
                let at = (y * SIZE + x) * 4;
                pixels[at..at + 4].copy_from_slice(&[r, g, b, 255]);
            }
        }
    }
    image(SIZE, pixels)
}

pub fn foe(kind: usize, stratum: usize) -> Image {
    image(SIZE, paint(&FOES[kind], |l| find(&FOE_PALETTES[stratum], l)))
}

pub fn keepsake(kind: usize) -> Image {
    image(SIZE, paint(&KEEPSAKES[kind], |l| find(&KEEPSAKE_PALETTE, l)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_figure_is_whole_and_coloured() {
        let check = |half: &Half, palette: &[(char, Rgb)]| {
            for row in half {
                assert_eq!(row.len(), SIZE / 2, "{row}");
                for letter in row.chars().filter(|&l| l != '.') {
                    assert!(find(palette, letter).is_some(), "{letter} in {row}");
                }
            }
        };
        for figure in [&VALOR, &REASON, &MERCY, &WHIMSY] {
            check(&figure.half, figure.palette);
        }
        for palette in &FOE_PALETTES {
            for half in &FOES {
                check(half, palette);
            }
        }
        for half in &KEEPSAKES {
            check(half, &KEEPSAKE_PALETTE);
        }
        assert_eq!(FOES.len(), crate::sim::FOE_KINDS as usize + 1);
        for index in 0..crate::sim::HEROES {
            hero(index);
        }
    }
}
