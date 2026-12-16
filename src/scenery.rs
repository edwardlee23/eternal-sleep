//! What stands around the floor: each place of the dream has things of its own, built from
//! simple shapes. One mesh holds all that stands still in a place, which costs the browser
//! less than one for each piece.

use crate::{app::Dream, settings::Settings, sim::STRATA, stage::scatter};
use bevy::{math::ops, prelude::*};

/// All that stands in one place. The one the party is in stands on the floor, and the
/// others wait below it, out of sight.
#[derive(Component)]
pub struct Place {
    stratum: u32,
    /// From 0, below the floor, to 1.
    up: f32,
}

/// A wheel that turns for ever, in turns a second.
#[derive(Component)]
pub struct Turning(f32);

/// How far below the floor the places wait, and how long one needs to come up.
const BELOW: f32 = 4.2;
const RISE_SECS: f32 = 1.1;

/// What drifts by besides the lanterns, in each place.
#[derive(Resource)]
pub struct Flotsam([Handle<Mesh>; STRATA as usize]);

impl Flotsam {
    pub fn mesh(&self, stratum: u32) -> Handle<Mesh> {
        self.0[stratum as usize].clone()
    }

    /// The scale of a piece of this size: slabs, books, wheels, sheets of paper, crumbs.
    pub fn scale(stratum: u32, size: f32) -> Vec3 {
        size * match stratum {
            0 => Vec3::new(1.0, 0.5, 0.8),
            1 => Vec3::new(0.7, 0.16, 0.5),
            2 => Vec3::splat(0.9),
            3 => Vec3::new(1.0, 0.02, 0.7),
            _ => Vec3::splat(0.25),
        }
    }
}

/// Shapes put together in one mesh.
struct Pile(Option<Mesh>);

impl Pile {
    fn add(&mut self, mesh: impl Into<Mesh>, at: Transform) {
        let piece = mesh.into().transformed_by(at);
        match &mut self.0 {
            Some(whole) => whole.merge(&piece).expect("all shapes have the same attributes"),
            None => self.0 = Some(piece),
        }
    }

    /// Without the seams of the paving: all of it has the colour of its lightest stone.
    fn plain(mut self) -> Self {
        if let Some(mesh) = &mut self.0 {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.625f32, 0.59375]; mesh.count_vertices()]);
        }
        self
    }

    /// A box by its size and the middle of its underside.
    fn block(&mut self, stand: Transform, foot: Vec3, size: Vec3) {
        let at = Transform::from_translation(foot + Vec3::Y * size.y / 2.0).with_scale(size);
        self.add(Cuboid::new(1.0, 1.0, 1.0), stand * at);
    }
}

/// A place on the ring behind the party, from 0 on the right to 8 on the left, looking
/// at the middle.
fn ring(n: f32) -> Transform {
    let angle = 0.35 + n * 0.305;
    let (x, z) = (ops::cos(angle) * 5.9, -ops::sin(angle) * 5.2);
    Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(ops::atan2(-x, -z)))
}

fn tilted(stand: Transform, degrees: f32) -> Transform {
    stand * Transform::from_rotation(Quat::from_rotation_z(degrees.to_radians()))
}

fn prism(corners: [(f32, f32); 3], depth: f32) -> Extrusion<Triangle2d> {
    let [a, b, c] = corners.map(|(x, y)| Vec2::new(x, y));
    Extrusion::new(Triangle2d::new(a, b, c), depth)
}

/// The Shallows: what is left of a pier, and stones.
fn pier() -> Pile {
    let mut pile = Pile(None);
    for n in 0..9u8 {
        let height = 0.8 + scatter(u32::from(n) + 50) * 1.9;
        let lean = (scatter(u32::from(n) + 70) - 0.5) * 12.0;
        pile.block(tilted(ring(f32::from(n)), lean), Vec3::ZERO, Vec3::new(0.26, height, 0.26));
        if [0, 1, 4, 6, 7].contains(&n) {
            let between = ring(f32::from(n) + 0.5);
            pile.block(tilted(between, lean * 0.4), Vec3::new(0.0, 0.58, 0.1), Vec3::new(2.0, 0.10, 0.42));
        }
        let size = 0.45 + scatter(u32::from(n) + 90) * 0.6;
        let stone = Transform::from_xyz(0.5, 0.08, 0.35).with_scale(Vec3::new(size, size * 0.5, size * 0.8));
        pile.add(Sphere::new(0.5), ring(f32::from(n) + 0.2) * stone);
    }
    pile
}

/// The Drowned Library: shelves that have begun to lean, and books beside them.
fn library() -> Pile {
    let mut pile = Pile(None);
    let shelves = [(0.2, 2.2, 3.0), (2.1, 3.2, -2.0), (4.1, 2.7, 1.5), (5.9, 3.3, -3.0), (7.8, 2.3, 5.0)];
    for (s, (n, height, lean)) in shelves.into_iter().enumerate() {
        let stand = tilted(ring(n), lean);
        const WIDTH: f32 = 1.3;
        for side in [-1.0, 1.0] {
            pile.block(stand, Vec3::new(side * WIDTH / 2.0, 0.0, 0.0), Vec3::new(0.09, height, 0.44));
        }
        pile.block(stand, Vec3::new(0.0, 0.0, -0.2), Vec3::new(WIDTH, height, 0.05));
        let boards = (height / 0.55) as u32;
        for board in 0..=boards {
            let y = board as f32 * (height - 0.08) / boards as f32;
            pile.block(stand, Vec3::Y * y, Vec3::new(WIDTH, 0.08, 0.44));
            for book in 0..7 {
                let chance = scatter(s as u32 * 100 + board * 10 + book);
                if board == boards || chance < 0.3 {
                    continue;
                }
                let x = (book as f32 - 3.0) * 0.165;
                let size = Vec3::new(0.11, 0.24 + chance * 0.14, 0.28);
                pile.block(stand, Vec3::new(x, y + 0.08, 0.05), size);
            }
        }
        for book in 0..3 {
            let turn = Transform::from_rotation(Quat::from_rotation_y(scatter(s as u32 * 7 + book) * 3.0));
            let stack = ring(n + 0.9) * Transform::from_xyz(0.0, book as f32 * 0.11, 0.5) * turn;
            pile.block(stack, Vec3::ZERO, Vec3::new(0.5, 0.11, 0.36));
        }
    }
    pile
}

/// Where the trees of the orchard stand, and how high they are.
const TREES: [(f32, f32); 5] = [(0.1, 1.7), (2.0, 2.3), (4.1, 1.8), (6.0, 2.4), (7.9, 1.6)];
/// The wheels of each tree: from the top of its trunk, how large, and how fast.
const WHEELS: [(f32, f32, f32, f32); 3] =
    [(0.0, 0.25, 1.15, 0.05), (-0.72, -0.28, 0.70, -0.08), (0.70, -0.22, 0.60, -0.10)];

/// The Clockwork Orchard: trunks and boughs; their leaves are wheels.
fn orchard() -> Pile {
    let mut pile = Pile(None);
    for (n, height) in TREES {
        let stand = ring(n);
        let trunk = Transform::from_xyz(0.0, height / 2.0, -0.12).with_scale(Vec3::new(0.24, height, 0.24));
        pile.add(Cylinder::new(0.5, 1.0), stand * trunk);
        for side in [-1.0f32, 1.0] {
            let bough = Transform::from_xyz(side * 0.36, height - 0.46, -0.12)
                .with_rotation(Quat::from_rotation_z(-side * 1.0))
                .with_scale(Vec3::new(0.12, 0.9, 0.12));
            pile.add(Cylinder::new(0.5, 1.0), stand * bough);
            let root = Vec3::new(side * 0.2, 0.0, 0.0);
            pile.block(tilted(stand, side * -8.0), root, Vec3::new(0.34, 0.16, 0.3));
        }
    }
    pile
}

/// The fruits, which give off light.
fn fruits() -> Pile {
    let mut pile = Pile(None);
    for (t, (n, height)) in TREES.into_iter().enumerate() {
        for side in [-1.0, 1.0] {
            let drop = scatter(t as u32 * 2 + side as u32 + 20) * 0.2;
            let at =
                Transform::from_xyz(side * 0.42, height - 0.85 - drop, 0.15).with_scale(Vec3::splat(0.14));
            pile.add(Sphere::new(0.5), ring(n) * at);
        }
    }
    pile
}

/// A wheel with teeth and spokes, one across, that shows its face.
fn wheel() -> Pile {
    let mut pile = Pile(None);
    pile.add(Extrusion::new(Annulus::new(0.30, 0.42), 0.12), Transform::IDENTITY);
    pile.add(Extrusion::new(Circle::new(0.10), 0.16), Transform::IDENTITY);
    for tooth in 0..8u8 {
        let turn =
            Transform::from_rotation(Quat::from_rotation_z(f32::from(tooth) * std::f32::consts::FRAC_PI_4));
        pile.block(turn, Vec3::new(0.0, 0.40, 0.0), Vec3::new(0.14, 0.12, 0.12));
        if tooth % 2 == 0 {
            pile.block(turn, Vec3::new(0.0, 0.06, 0.0), Vec3::new(0.06, 0.28, 0.08));
        }
    }
    pile
}

/// The Paper Sea: folded waves, and boats on them.
fn paper() -> Pile {
    let mut pile = Pile(None);
    for n in 0..9u8 {
        let height = 0.5 + scatter(u32::from(n) + 30) * 0.7;
        let wave = prism([(-0.75, 0.0), (0.75, 0.0), (0.25, height)], 0.5);
        pile.add(wave, ring(f32::from(n)) * Transform::from_xyz(0.0, 0.0, -0.5));
        let low = prism([(-0.7, 0.0), (0.7, 0.0), (-0.2, height * 0.6)], 0.4);
        pile.add(low, ring(f32::from(n) + 0.4) * Transform::from_xyz(0.0, 0.0, 0.1));
    }
    for (n, size, lean) in [(0.6, 1.0, -9.0), (2.9, 1.35, 7.0), (5.2, 1.0, -6.0), (7.2, 1.25, 10.0)] {
        let up = Transform::from_xyz(0.0, 0.45, -0.1).with_scale(Vec3::splat(size));
        let stand = tilted(ring(n) * up, lean);
        // The hull is wider at the top.
        pile.add(prism([(-0.55, 0.0), (0.55, 0.0), (1.0, 0.55)], 0.5), stand);
        pile.add(prism([(-0.55, 0.0), (1.0, 0.55), (-1.0, 0.55)], 0.5), stand);
        pile.add(prism([(-0.5, 0.5), (0.5, 0.5), (0.0, 1.5)], 0.12), stand);
    }
    pile
}

/// Where the door of the Quiet is.
const DOOR: f32 = 4.0;

/// The Quiet: a door, and chairs that somebody has left.
fn quiet() -> Pile {
    let mut pile = Pile(None);
    let door = ring(DOOR);
    for side in [-1.0, 1.0] {
        pile.block(door, Vec3::new(side * 0.72, 0.0, 0.0), Vec3::new(0.16, 2.9, 0.3));
    }
    pile.block(door, Vec3::new(0.0, 2.9, 0.0), Vec3::new(1.75, 0.18, 0.36));
    pile.block(door, Vec3::ZERO, Vec3::new(1.75, 0.08, 0.5));
    pile.block(door, Vec3::new(-0.05, 0.08, -0.05), Vec3::new(1.12, 2.78, 0.08));
    for (n, turn, fallen) in [(0.4, 0.5, false), (1.9, -0.4, false), (6.1, 0.6, true), (7.6, -0.3, false)] {
        let mut stand = ring(n) * Transform::from_rotation(Quat::from_rotation_y(turn));
        if fallen {
            stand = stand
                * Transform::from_xyz(0.0, 0.32, 0.0)
                * Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
        }
        for (x, z) in [(-0.27, -0.27), (0.27, -0.27), (-0.27, 0.27), (0.27, 0.27)] {
            pile.block(stand, Vec3::new(x, 0.0, z), Vec3::new(0.08, 0.62, 0.08));
        }
        pile.block(stand, Vec3::Y * 0.62, Vec3::new(0.66, 0.09, 0.66));
        for x in [-0.27, 0.0, 0.27] {
            pile.block(stand, Vec3::new(x, 0.70, -0.28), Vec3::new(0.08, 0.75, 0.07));
        }
        pile.block(stand, Vec3::new(0.0, 1.38, -0.28), Vec3::new(0.66, 0.16, 0.09));
    }
    pile
}

/// Light that comes past the door.
fn gap() -> Pile {
    let mut pile = Pile(None);
    pile.block(ring(DOOR), Vec3::new(0.575, 0.08, -0.04), Vec3::new(0.05, 2.78, 0.02));
    pile
}

pub fn build(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    ground: &Handle<StandardMaterial>,
    glow: &Handle<StandardMaterial>,
) -> Flotsam {
    let mut made = |pile: Pile| meshes.add(pile.0.expect("every place has something in it"));
    let wheel = made(wheel());
    let mut slab = Pile(None);
    slab.add(Cuboid::new(1.0, 1.0, 1.0), Transform::IDENTITY);
    let sheet = made(Pile(slab.0.clone()).plain());
    let slab = made(slab);
    let places = [
        (pier(), None),
        (library(), None),
        (orchard(), Some(fruits())),
        (paper().plain(), None),
        (quiet(), Some(gap())),
    ];
    for (stratum, (still, shining)) in (0..STRATA).zip(places) {
        let place = Place { stratum, up: 0.0 };
        let root = (place, Transform::from_xyz(0.0, -BELOW, 0.0), Visibility::Hidden);
        commands.spawn(root).with_children(|all| {
            all.spawn((Mesh3d(made(still)), MeshMaterial3d(ground.clone())));
            if let Some(shining) = shining {
                all.spawn((Mesh3d(made(shining)), MeshMaterial3d(glow.clone())));
            }
            if stratum != 2 {
                return;
            }
            for (n, height) in TREES {
                for (x, y, size, turns) in WHEELS {
                    let at = Transform::from_xyz(x, height + y, 0.0).with_scale(Vec3::splat(size));
                    all.spawn((
                        Turning(turns),
                        Mesh3d(wheel.clone()),
                        MeshMaterial3d(ground.clone()),
                        ring(n) * at,
                    ));
                }
            }
        });
    }
    Flotsam([slab.clone(), slab.clone(), wheel, sheet, slab])
}

/// Brings up what belongs to the place the party is in, once the rest is gone.
pub fn raise_places(
    time: Res<Time>,
    dream: Res<Dream>,
    settings: Res<Settings>,
    mut begun: Local<bool>,
    mut places: Query<(&mut Place, &mut Transform, &mut Visibility)>,
) {
    let here = dream.0.stratum();
    // At the start it is there already, and calm motion does without the way up.
    let at_once = settings.calm || !*begun;
    *begun = true;
    let step = if at_once { 1.0 } else { time.delta_secs() / RISE_SECS };
    let others_gone = at_once || places.iter().all(|(p, ..)| p.stratum == here || p.up == 0.0);
    for (mut place, mut transform, mut visibility) in &mut places {
        let up = match place.stratum == here {
            true if others_gone => (place.up + step).min(1.0),
            true => place.up,
            false => (place.up - step).max(0.0),
        };
        if up != place.up {
            place.up = up;
            transform.translation.y = -BELOW * (1.0 - up * up * (3.0 - 2.0 * up));
        }
        visibility.set_if_neq(if up > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
    }
}

pub fn turn_wheels(
    time: Res<Time>,
    settings: Res<Settings>,
    mut wheels: Query<(&Turning, &mut Transform, &ViewVisibility)>,
) {
    if settings.calm {
        return;
    }
    for (turning, mut transform, seen) in &mut wheels {
        if seen.get() {
            transform.rotate_local_z(turning.0 * std::f32::consts::TAU * time.delta_secs());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{DEPTHS_PER_STRATUM, Game};
    use std::time::Duration;

    fn places(calm: bool, depth: u32) -> App {
        let mut settings = Settings::default();
        settings.calm = calm;
        let mut game = Game::new(1);
        game.depth = depth;
        let mut app = App::new();
        app.init_resource::<Time>()
            .insert_resource(Dream(game))
            .insert_resource(settings)
            .add_systems(Update, raise_places);
        for stratum in 0..STRATA {
            app.world_mut().spawn((Place { stratum, up: 0.0 }, Transform::default(), Visibility::Hidden));
        }
        app
    }

    /// The places on show, with how far up they are.
    fn shown(app: &mut App) -> Vec<(u32, f32)> {
        let mut all = app.world_mut().query::<(&Place, &Transform, &Visibility)>();
        all.iter(app.world())
            .filter(|(.., visibility)| **visibility != Visibility::Hidden)
            .map(|(place, transform, _)| (place.stratum, 1.0 + transform.translation.y / BELOW))
            .collect()
    }

    fn wait(app: &mut App, frames: u32) {
        for _ in 0..frames {
            app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(50));
            app.update();
            assert!(shown(app).len() <= 1, "two places stand in each other");
        }
    }

    #[test]
    fn a_game_begins_with_the_scenery_of_its_place() {
        for depth in 1..=2 * STRATA * DEPTHS_PER_STRATUM {
            let mut app = places(false, depth);
            app.update();
            assert_eq!(shown(&mut app), [((depth - 1) / DEPTHS_PER_STRATUM % STRATA, 1.0)], "depth {depth}");
        }
    }

    #[test]
    fn one_place_goes_before_the_next_comes() {
        let mut app = places(false, 10);
        wait(&mut app, 1);
        app.world_mut().resource_mut::<Dream>().0.depth = 11;
        wait(&mut app, 10);
        let (stratum, up) = shown(&mut app)[0];
        assert!(stratum == 0 && up > 0.0 && up < 1.0);
        wait(&mut app, 60);
        assert_eq!(shown(&mut app), [(1, 1.0)]);
        // Back at the surface after an awakening, and back again before it has come up.
        app.world_mut().resource_mut::<Dream>().0.depth = 1;
        wait(&mut app, 35);
        app.world_mut().resource_mut::<Dream>().0.depth = 11;
        wait(&mut app, 70);
        assert_eq!(shown(&mut app), [(1, 1.0)]);
    }

    #[test]
    fn calm_motion_changes_the_place_at_once() {
        let mut app = places(true, 10);
        wait(&mut app, 1);
        app.world_mut().resource_mut::<Dream>().0.depth = 11;
        wait(&mut app, 1);
        assert_eq!(shown(&mut app), [(1, 1.0)]);
    }

    #[test]
    fn nothing_stands_in_the_way() {
        for (n, pile) in [pier(), library(), orchard(), paper(), quiet()].into_iter().enumerate() {
            let mesh = pile.0.unwrap();
            let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
            for &[x, y, z] in corners {
                // The figures stand within 4.6 of the middle, and no further back than -0.4.
                assert!(x.hypot(z) > 4.6 || z < -2.5, "place {n}: ({x}, {y}, {z})");
                assert!((-0.5..3.6).contains(&y), "place {n}: {y}");
            }
        }
    }
}
