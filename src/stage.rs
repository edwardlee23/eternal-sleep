//! The 2.5D scene: flat pixel figures standing in a lit 3D world that keeps sinking.

use crate::{
    app::{Dream, Happened},
    hud::{Layout, Pages, Shape},
    matter::Matter,
    moves::{self, Glimpse, Move, On, Pose, Shape as Seeing, TINTS, Tint, Travel, WIND_SECS, Who},
    scenery::{self, Flotsam},
    settings::Settings,
    sim::{
        ARMOURED, Deed, Event, FOE_KINDS, HEAVY, HEROES, HUNGRY, KEEPSAKE_KINDS, MERCY, Phase, RESTLESS,
        STRATA, Unit, burdens,
    },
    sprites,
};
use bevy::{
    asset::RenderAssetUsages,
    core_pipeline::tonemapping::Tonemapping,
    light::{NotShadowCaster, NotShadowReceiver},
    math::ops,
    mesh::{Indices, PrimitiveTopology},
    post_process::{
        bloom::Bloom,
        dof::{DepthOfField, DepthOfFieldMode},
    },
    prelude::*,
};

const CAMERA: Vec3 = Vec3::new(0.0, 4.2, 11.5);
const LOOK_AT: Vec3 = Vec3::new(0.0, 0.75, 0.0);
const FIELD_OF_VIEW: f32 = 38.0 * std::f32::consts::PI / 180.0;
const DRIFT_TOP: f32 = 9.0;
const DRIFT_BOTTOM: f32 = -7.0;

pub fn plugin(app: &mut App) {
    app.init_resource::<Mood>().add_systems(Startup, (load_art, build).chain()).add_systems(
        Update,
        (
            frame_scene,
            change_mood,
            scenery::raise_places,
            scenery::turn_wheels,
            sync_foes,
            react,
            animate_actors,
            turn_marks,
            show_glimpses,
            shake,
            show_health,
            drift,
            fly_sparks,
        )
            .chain(),
    );
}

/// Colours of one stratum of the dream.
#[derive(Clone, Copy)]
struct Palette {
    fog: Vec3,
    ground: Vec3,
    light: Vec3,
    glow: Vec3,
}

const PALETTES: [Palette; STRATA as usize] = [
    Palette {
        fog: Vec3::new(0.030, 0.050, 0.130),
        ground: Vec3::new(0.30, 0.40, 0.62),
        light: Vec3::new(0.70, 0.82, 1.00),
        glow: Vec3::new(1.00, 0.78, 0.36),
    },
    Palette {
        fog: Vec3::new(0.018, 0.075, 0.075),
        ground: Vec3::new(0.28, 0.46, 0.40),
        light: Vec3::new(0.70, 1.00, 0.86),
        glow: Vec3::new(0.66, 1.00, 0.46),
    },
    Palette {
        fog: Vec3::new(0.120, 0.045, 0.040),
        ground: Vec3::new(0.58, 0.38, 0.28),
        light: Vec3::new(1.00, 0.84, 0.64),
        glow: Vec3::new(1.00, 0.52, 0.20),
    },
    Palette {
        fog: Vec3::new(0.150, 0.125, 0.200),
        ground: Vec3::new(0.68, 0.62, 0.72),
        light: Vec3::new(1.00, 0.92, 0.96),
        glow: Vec3::new(1.00, 0.46, 0.52),
    },
    Palette {
        fog: Vec3::new(0.012, 0.008, 0.020),
        ground: Vec3::new(0.24, 0.18, 0.28),
        light: Vec3::new(0.86, 0.68, 0.90),
        glow: Vec3::new(1.00, 0.24, 0.46),
    },
];

/// The room above the dream, while its pages are read.
const ROOM: Palette = Palette {
    fog: Vec3::new(0.62, 0.54, 0.44),
    ground: Vec3::new(0.86, 0.80, 0.72),
    light: Vec3::new(1.00, 0.95, 0.86),
    glow: Vec3::new(1.00, 0.84, 0.56),
};

/// The palette on show, easing towards the stratum's own.
#[derive(Resource)]
struct Mood {
    now: Palette,
    flash: f32,
    /// Seconds until the ground is still again; it shakes during the last of them.
    jolt: f32,
    /// How much of the light is gone, from 0 to 1.
    drained: f32,
}

impl Default for Mood {
    fn default() -> Self {
        Self { now: PALETTES[0], flash: 0.0, jolt: 0.0, drained: 0.0 }
    }
}

#[derive(Resource)]
struct Art {
    card: Handle<Mesh>,
    cube: Handle<Mesh>,
    foes: Vec<Vec<Handle<Image>>>,
    ground: Handle<Matter>,
    glow: Handle<Matter>,
    bar_back: Handle<Matter>,
    bar_fill: Handle<Matter>,
    /// What is seen of the actions: a cut, a ring, and their colours.
    crescent: Handle<Mesh>,
    ring: Handle<Mesh>,
    tints: [Handle<Matter>; TINTS.len()],
}

impl Art {
    fn tint(&self, tint: Tint) -> Handle<Matter> {
        let at = TINTS.iter().position(|(t, _)| *t == tint).unwrap_or(0);
        self.tints[at].clone()
    }
}

/// Pictures of the heroes, shared with the HUD.
#[derive(Resource)]
pub struct Portraits(pub [Handle<Image>; HEROES]);

/// Pictures of the foes by kind, and of the Nightmares by stratum, for the book.
#[derive(Resource)]
pub struct FoeArt {
    pub foes: [Handle<Image>; FOE_KINDS as usize],
    pub nightmares: [Handle<Image>; STRATA as usize],
}

/// Pictures of the keepsakes, by kind, for the HUD.
#[derive(Resource)]
pub struct KeepsakeArt(pub [Handle<Image>; KEEPSAKE_KINDS as usize]);

#[derive(Component)]
pub struct Actor {
    pub unit: Unit,
    home: Vec3,
    height: f32,
    /// The card with the picture, and what it holds with the grip of each.
    body: Entity,
    held: Vec<(Entity, Vec2)>,
    /// At rest and while acting; foes have one picture.
    poses: Vec<Handle<Image>>,
    acting: bool,
    doing: Option<Doing>,
    /// How far it has wound up for its next action, from 0 to 1.
    wind: f32,
    /// How far it is from its place.
    away: Vec3,
    /// Seconds left of the trembling after a hit.
    hurt: f32,
    /// 1 standing, 0 gone.
    presence: f32,
    /// It has been drawn once.
    begun: bool,
    /// How brightly it gathers itself.
    glow: f32,
    /// How much it moves with that, from 0 to 1.
    stir: f32,
}

/// A move on its way.
struct Doing {
    what: &'static Move,
    to: Vec3,
    secs: f32,
    /// Faster than written for those who act again soon.
    pace: f32,
}

impl Actor {
    fn new(unit: Unit, home: Vec3, height: f32, body: Entity) -> Self {
        Self {
            unit,
            home,
            height,
            body,
            held: Vec::new(),
            poses: Vec::new(),
            acting: false,
            doing: None,
            wind: 0.0,
            away: Vec3::ZERO,
            hurt: 0.0,
            presence: 0.0,
            glow: 0.0,
            stir: 0.0,
            begun: false,
        }
    }

    fn facing(&self) -> f32 {
        if matches!(self.unit, Unit::Hero(_)) { -1.0 } else { 1.0 }
    }

    fn middle(&self) -> Vec3 {
        self.home + Vec3::Y * self.height * 0.5
    }

    /// Where a move of this one leads, from its place.
    fn way(&self, what: &Move, target: Option<&Self>) -> Vec3 {
        let gap = |target: &Self| 0.4 + (self.height + target.height) * 0.16;
        match (what.travel, target) {
            (Travel::Forward(far), _) => Vec3::X * self.facing() * far,
            (Travel::Reaches(_), Some(target)) => {
                // A little nearer to the eye than the target, so that the blow is seen.
                target.home - self.home + Vec3::new(-self.facing() * gap(target), 0.0, 0.12)
            }
            (Travel::Behind, Some(target)) => {
                target.home - self.home + Vec3::new(self.facing() * gap(target), 0.0, 0.12)
            }
            _ => Vec3::ZERO,
        }
    }

    /// A point above the figure's head, for numbers.
    pub fn crown(&self) -> Vec3 {
        self.home + Vec3::Y * (self.height + 0.15)
    }
}

const HURT_SECS: f32 = 0.22;
const JOLT_SECS: f32 = 0.30;

/// One of the things that are seen of the actions. There is a fixed number of them, used
/// again and again.
#[derive(Component, Default)]
struct Seen(Option<Showing>);

struct Showing {
    what: Glimpse,
    from: Vec3,
    to: Vec3,
    /// Below zero while it waits for its time.
    secs: f32,
    /// It does not move.
    still: bool,
}

/// Enough for arts on a full stage, one after another.
const MOST_SEEN: usize = 32;

#[derive(Component)]
struct HealthBar;

#[derive(Component)]
struct HealthFill(usize);

/// Scenery that rises past the party and comes round again from below.
#[derive(Component)]
struct Drifting {
    speed: f32,
    spin: Vec3,
    /// How large a piece of the place it is; lanterns are the same everywhere.
    size: Option<f32>,
    /// The place it belongs to, from the first frame on.
    from: Option<u32>,
}

#[derive(Component)]
struct Moon;

#[derive(Component)]
struct Spark {
    velocity: Vec3,
    left: f32,
}

fn colour(v: Vec3) -> Color {
    Color::srgb(v.x, v.y, v.z)
}

fn glowing(v: Vec3, strength: f32) -> LinearRgba {
    colour(v).to_linear() * strength
}

/// Positions are fixed, so the scene looks the same each time.
pub fn scatter(n: u32) -> f32 {
    let x = ops::sin(n as f32 * 12.9898 + 4.1414) * 43_758.547;
    x - x.floor()
}

fn load_art(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Matter>>,
) {
    let foes: Vec<Vec<Handle<Image>>> = (0..STRATA as usize)
        .map(|s| (0..=FOE_KINDS as usize).map(|k| images.add(sprites::foe(k, s))).collect())
        .collect();
    commands.insert_resource(Art {
        card: meshes.add(Rectangle::new(1.0, 1.0)),
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        foes: foes.clone(),
        ground: materials.add(Matter::textured(images.add(paving()))),
        glow: materials.add(Matter::plain(Color::BLACK)),
        bar_back: materials.add(Matter::flat(Color::srgb(0.06, 0.05, 0.10))),
        bar_fill: materials.add(Matter::flat(Color::srgb(0.90, 0.34, 0.40))),
        crescent: meshes.add(crescent()),
        ring: meshes.add(Annulus::new(0.88, 1.0)),
        tints: TINTS.map(|(_, [r, g, b])| {
            let mut material = Matter::plain(Color::BLACK);
            material.emissive = LinearRgba::rgb(r, g, b);
            materials.add(material)
        }),
    });
    commands.insert_resource(FoeArt {
        foes: std::array::from_fn(|kind| foes[0][kind].clone()),
        nightmares: std::array::from_fn(|stratum| foes[stratum][FOE_KINDS as usize].clone()),
    });
    commands.insert_resource(KeepsakeArt(std::array::from_fn(|k| images.add(sprites::keepsake(k)))));
    commands.insert_resource(Portraits(std::array::from_fn(|h| images.add(sprites::hero(h)))));
}

/// The trace of a blade: the upper half of a ring that thins out to both ends.
fn crescent() -> Mesh {
    const PARTS: u32 = 12;
    let mut points = Vec::new();
    let mut corners = Vec::new();
    for n in 0..=PARTS {
        let share = n as f32 / PARTS as f32;
        let (y, x) = ops::sin_cos(share * std::f32::consts::PI);
        let inner = 1.0 - 0.26 * ops::sin(share * std::f32::consts::PI);
        points.extend([[x, y, 0.0], [x * inner, y * inner, 0.0]]);
        if n < PARTS {
            let at = n * 2;
            corners.extend([at, at + 2, at + 1, at + 1, at + 2, at + 3]);
        }
    }
    let count = points.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; count])
        .with_inserted_indices(Indices::U32(corners))
}

/// Worn stone tiles, in greys that the stratum colours.
fn paving() -> Image {
    const SIZE: usize = 128;
    let mut pixels = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let row = y / 8;
            let shifted = x + (row % 2) * 8;
            let seam = y % 8 == 0 || shifted % 16 == 0;
            let tile = scatter((row * 37 + (shifted % SIZE) / 16 * 101) as u32);
            let grain = scatter((y * SIZE + x) as u32);
            let grey = if seam { 70.0 } else { 150.0 + tile * 60.0 + grain * 22.0 };
            pixels.extend([grey as u8, grey as u8, grey as u8, 255]);
        }
    }
    sprites::image(SIZE, pixels)
}

/// A figure stands on the point of its actor; its picture is a child that leans and turns.
fn figure(
    commands: &mut Commands,
    art: &Art,
    materials: &mut Assets<Matter>,
    image: Handle<Image>,
    actor: impl FnOnce(Entity) -> Actor,
) -> Entity {
    let body = commands
        .spawn((
            Mesh3d(art.card.clone()),
            // Enough light of their own to read against a dark stratum.
            MeshMaterial3d(materials.add(Matter::figure(image, LinearRgba::gray(0.35)))),
            Transform::from_scale(Vec3::splat(0.001)),
        ))
        .id();
    let actor = actor(body);
    let place = Transform::from_translation(actor.home);
    commands.spawn((actor, place, Visibility::default())).add_child(body).id()
}

fn build(
    mut commands: Commands,
    art: Res<Art>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Matter>>,
) {
    commands.spawn((
        Camera3d::default(),
        Projection::from(PerspectiveProjection { fov: FIELD_OF_VIEW, ..default() }),
        Transform::from_translation(CAMERA).looking_at(LOOK_AT, Vec3::Y),
        Tonemapping::TonyMcMapface,
        Bloom::NATURAL,
        // Sharp party, soft surroundings: the scene reads as a miniature.
        DepthOfField {
            mode: DepthOfFieldMode::Gaussian,
            focal_distance: CAMERA.distance(Vec3::new(0.0, 0.8, 0.4)),
            aperture_f_stops: 0.12,
            ..default()
        },
        DistanceFog { falloff: FogFalloff::Linear { start: 12.0, end: 30.0 }, ..default() },
    ));
    commands.spawn((
        DirectionalLight { illuminance: 5_000.0, shadow_maps_enabled: true, ..default() },
        Transform::from_xyz(-4.0, 9.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        PointLight { intensity: 260_000.0, range: 14.0, ..default() },
        Transform::from_xyz(0.0, 2.6, 1.6),
    ));

    // The floating floor, with its underside lost in the dark.
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(6.6, 0.5))),
        MeshMaterial3d(art.ground.clone()),
        Transform::from_xyz(0.0, -0.25, 0.0),
    ));
    let flotsam = scenery::build(&mut commands, &mut meshes, &art.ground, &art.glow);
    commands.insert_resource(flotsam);

    commands.spawn((
        Moon,
        Mesh3d(meshes.add(Circle::new(1.0))),
        MeshMaterial3d(materials.add(Matter::flat(Color::srgb(0.93, 0.93, 0.86)))),
        Transform::from_xyz(0.0, 8.0, -26.0),
        NotShadowCaster,
        NotShadowReceiver,
    ));

    for n in 0..46 {
        let lantern = n % 3 == 0;
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        // Only in the distance does anything cross the middle of the view.
        let z = 1.0 - scatter(n) * 17.0;
        let x =
            if z < -7.0 { (scatter(n + 100) - 0.5) * 26.0 } else { side * (7.2 + scatter(n + 100) * 6.0) };
        let y = DRIFT_BOTTOM + scatter(n + 200) * (DRIFT_TOP - DRIFT_BOTTOM);
        let size = if lantern { 0.10 + scatter(n + 300) * 0.12 } else { 0.3 + scatter(n + 300) * 0.9 };
        // What is not a lantern gets its shape from the place.
        let shape = Vec3::new(size, size * 1.4, size);
        commands.spawn((
            Drifting {
                speed: 0.14 + scatter(n + 400) * 0.3,
                spin: if lantern {
                    Vec3::ZERO
                } else {
                    Vec3::new(scatter(n + 500), scatter(n + 600), 0.2) * 0.3
                },
                size: (!lantern).then_some(size),
                from: None,
            },
            Mesh3d(art.cube.clone()),
            MeshMaterial3d(if lantern { art.glow.clone() } else { art.ground.clone() }),
            Transform::from_xyz(x, y, z).with_scale(shape),
            NotShadowCaster,
        ));
    }

    let homes = [(1.2, 1.1), (3.5, -0.4), (4.55, 0.9), (2.35, 0.2)];
    for (hero, (x, z)) in homes.into_iter().enumerate() {
        let poses = sprites::hero_poses(hero).map(|image| images.add(image));
        let mut held = Vec::new();
        for (image, grip) in sprites::hero_held(hero) {
            let material = materials.add(Matter::figure(images.add(image), LinearRgba::gray(0.35)));
            let card = (Mesh3d(art.card.clone()), MeshMaterial3d(material), Transform::default());
            held.push((commands.spawn(card).id(), grip));
        }
        let parts: Vec<Entity> = held.iter().map(|(part, _)| *part).collect();
        let home = Vec3::new(x, 0.0, z);
        let mut body = None;
        figure(&mut commands, &art, &mut materials, poses[0].clone(), |card| {
            body = Some(card);
            Actor { held, poses: poses.to_vec(), ..Actor::new(Unit::Hero(hero), home, 1.7, card) }
        });
        if let Some(body) = body {
            commands.entity(body).add_children(&parts);
        }
    }

    for _ in 0..MOST_SEEN {
        commands.spawn((
            Seen::default(),
            Mesh3d(art.cube.clone()),
            MeshMaterial3d(art.tints[0].clone()),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

/// How far the camera steps back so that everyone fits into a narrow window, and how
/// far it looks below them so that they stand clear of the cards, in their heights.
fn framing(layout: Layout) -> (f32, f32) {
    const NEEDED_ASPECT: f32 = 1.5;
    let back = (NEEDED_ASPECT / layout.aspect).max(1.0);
    let below = match layout.shape {
        Shape::Wide => 0.0,
        Shape::Short => 0.18,
        Shape::Upright => 0.17,
    };
    (back, below)
}

fn frame_scene(
    layout: Res<Layout>,
    mut camera: Single<(&mut Transform, &mut DistanceFog, &mut DepthOfField), With<Camera3d>>,
) {
    if !layout.is_changed() {
        return;
    }
    let (back, below) = framing(*layout);
    let away = (CAMERA - LOOK_AT) * back;
    let seen = 2.0 * away.length() * ops::tan(FIELD_OF_VIEW / 2.0);
    let (place, fog, focus) = &mut *camera;
    **place = Transform::from_translation(LOOK_AT + away).looking_at(LOOK_AT, Vec3::Y);
    place.translation.y -= below * seen;
    let further = away.length() - (CAMERA - LOOK_AT).length();
    fog.falloff = FogFalloff::Linear { start: 12.0 + further, end: 30.0 + further };
    focus.focal_distance = CAMERA.distance(Vec3::new(0.0, 0.8, 0.4)) + further;
}

/// How far the colours and the moon go towards where they belong in a frame. A game that has
/// just begun, also one resumed from a save, starts where it is.
fn easing(dt: f32, begun: bool) -> f32 {
    if begun { 1.0 - ops::exp(-dt * 1.2) } else { 1.0 }
}

/// The fight whose foes are drawn, if any: the foes stand over a fallen party too, and the fall
/// it has just counted does not make them new.
fn fight_shown(game: &crate::sim::Game) -> Option<(u64, u64, u32)> {
    let falls = match game.phase {
        Phase::Fighting => game.falls,
        Phase::Fallen(_) => game.falls.saturating_sub(1),
        Phase::Sinking(_) => return None,
    };
    Some((game.victories, falls, game.awakenings))
}

fn change_mood(
    time: Res<Time>,
    dream: Res<Dream>,
    pages: Res<Pages>,
    settings: Res<Settings>,
    art: Res<Art>,
    mut mood: ResMut<Mood>,
    mut materials: ResMut<Assets<Matter>>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut fog: Single<&mut DistanceFog>,
    mut sun: Single<&mut DirectionalLight>,
    mut lamp: Single<&mut PointLight>,
    mut moon: Single<&mut Transform, With<Moon>>,
    mut begun: Local<bool>,
) {
    let dt = time.delta_secs();
    let target = if pages.awake() { ROOM } else { PALETTES[dream.0.stratum() as usize] };
    let ease = easing(dt, std::mem::replace(&mut *begun, true));
    let now = &mut mood.now;
    for (from, to) in [
        (&mut now.fog, target.fog),
        (&mut now.ground, target.ground),
        (&mut now.light, target.light),
        (&mut now.glow, target.glow),
    ] {
        *from = from.lerp(to, ease);
    }
    mood.flash = if settings.calm { 0.0 } else { (mood.flash - dt * 1.6).max(0.0) };
    mood.jolt = if settings.calm { 0.0 } else { (mood.jolt - dt).max(0.0) };
    mood.drained = if settings.calm { 0.0 } else { (mood.drained - dt * 0.9).max(0.0) };

    let Palette { fog: haze, ground, light, glow } = mood.now;
    // It goes at once and comes back slowly.
    let dark = mood.drained * mood.drained * 0.85;
    let light = light.lerp(Vec3::splat(light.element_sum() / 3.0), dark) * (1.0 - dark);
    let glow = glow * (1.0 - dark);
    let haze = colour(haze.lerp(light, mood.flash * 0.4) * (1.0 - dark));
    clear.0 = haze;
    fog.color = haze;
    ambient.color = colour(light);
    ambient.brightness = 260.0 + mood.flash * 900.0;
    sun.color = colour(light);
    lamp.color = colour(glow);
    if let Some(mut material) = materials.get_mut(&art.ground) {
        material.colour = colour(ground).to_linear();
    }
    if let Some(mut material) = materials.get_mut(&art.glow) {
        material.emissive = glowing(glow, 14.0);
    }

    // The surface: the deeper the party is, the smaller and higher the moon.
    let far = 1.0 - ops::exp(-((dream.0.depth - 1) as f32) / 45.0);
    let place = Vec3::new(-5.5, 1.6 + far * 2.4, -26.0);
    moon.translation = moon.translation.lerp(place, ease);
    moon.scale = moon.scale.lerp(Vec3::splat(2.7 - far * 2.3), ease);
}

/// Puts up the foes of the current fight. It follows the state rather than the
/// events, so a fight resumed from a save is drawn as well.
fn sync_foes(
    mut commands: Commands,
    dream: Res<Dream>,
    art: Res<Art>,
    layout: Res<Layout>,
    mut materials: ResMut<Assets<Matter>>,
    actors: Query<(Entity, &Actor)>,
    mut shown: Local<Option<(u64, u64, u32, Shape)>>,
) {
    let game = &dream.0;
    let Some((victories, falls, awakenings)) = fight_shown(game) else { return };
    let fight = (victories, falls, awakenings, layout.shape);
    if *shown == Some(fight) {
        return;
    }
    *shown = Some(fight);
    for (entity, actor) in &actors {
        if matches!(actor.unit, Unit::Foe(_)) {
            commands.entity(entity).despawn();
        }
    }
    let places: &[(f32, f32)] = match game.foes.len() {
        1 => &[(-2.5, 0.4)],
        2 => &[(-1.7, 1.0), (-3.1, -0.3)],
        3 => &[(-1.6, 1.1), (-2.8, -0.3), (-4.0, 1.0)],
        _ => &[(-1.5, 1.2), (-2.4, -0.4), (-3.4, 1.0), (-4.3, -0.4)],
    };
    for (index, (foe, (x, z))) in game.foes.iter().zip(places).enumerate() {
        let height = match (foe.boss, layout.shape) {
            (false, _) => 1.45,
            // There is less room above the cards of a phone on its side.
            (true, Shape::Short) => 1.75,
            (true, _) => 3.3,
        };
        let image = art.foes[game.stratum() as usize][foe.kind as usize].clone();
        let home = Vec3::new(*x, 0.0, *z);
        let entity = figure(&mut commands, &art, &mut materials, image, |body| {
            Actor::new(Unit::Foe(index), home, height, body)
        });
        let carried = burdens(game.depth).take(if foe.boss { usize::MAX } else { 0 });
        for (slot, burden) in carried.enumerate() {
            let (mesh, tint, size) = mark(&art, burden);
            let size = size * height / 3.3;
            commands.entity(entity).with_children(|parent| {
                for piece in 0..MARKS {
                    parent.spawn((
                        Mark { slot, piece, size },
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(art.tint(tint)),
                        Transform::from_scale(size),
                        NotShadowCaster,
                    ));
                }
            });
        }
        // The bar goes along, but does not lean with the picture.
        commands.entity(entity).with_children(|parent| {
            let plate = (HealthBar, Transform::from_scale(Vec3::splat(0.001)), Visibility::default());
            parent.spawn(plate).with_children(|bar| {
                bar.spawn((
                    Mesh3d(art.card.clone()),
                    MeshMaterial3d(art.bar_back.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.02).with_scale(Vec3::new(0.74, 0.055, 1.0)),
                    NotShadowCaster,
                ));
                bar.spawn((
                    HealthFill(index),
                    Mesh3d(art.card.clone()),
                    MeshMaterial3d(art.bar_fill.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.04).with_scale(Vec3::new(0.70, 0.030, 1.0)),
                    NotShadowCaster,
                ));
            });
        });
    }
}

/// Circles a Nightmare that carries a burden, three for each.
#[derive(Component)]
struct Mark {
    slot: usize,
    piece: usize,
    size: Vec3,
}

const MARKS: usize = 3;

/// What the marks of a burden look like.
fn mark(art: &Art, burden: usize) -> (Handle<Mesh>, Tint, Vec3) {
    match burden {
        ARMOURED => (art.cube.clone(), Tint::Steel, Vec3::new(0.24, 0.32, 0.05)),
        RESTLESS => (art.crescent.clone(), Tint::Lamp, Vec3::splat(0.30)),
        HUNGRY => (art.cube.clone(), Tint::Claw, Vec3::new(0.07, 0.34, 0.07)),
        HEAVY => (art.cube.clone(), Tint::Water, Vec3::splat(0.20)),
        _ => (art.ring.clone(), Tint::Trick, Vec3::splat(0.20)),
    }
}

fn turn_marks(
    time: Res<Time>,
    settings: Res<Settings>,
    actors: Query<&Actor>,
    mut marks: Query<(&Mark, &ChildOf, &mut Transform)>,
) {
    for (mark, of, mut place) in &mut marks {
        let Ok(actor) = actors.get(of.parent()) else { continue };
        let way = if mark.slot == 0 { 1.0 } else { -1.0 };
        let turned = if settings.calm { 0.0 } else { moment(time.elapsed_secs_f64()) * 0.7 * way };
        // The second burden stands between the marks of the first.
        let share = (mark.piece as f32 + mark.slot as f32 * 0.5) / MARKS as f32;
        let angle = turned + share * std::f32::consts::TAU + 0.5;
        let around = actor.height * 0.46;
        // They go with a Nightmare that dissolves.
        place.scale = mark.size * actor.presence.max(0.001);
        place.translation = Vec3::new(
            ops::cos(angle) * around,
            actor.height * (0.30 + 0.34 * mark.slot as f32) + (1.0 - actor.presence),
            ops::sin(angle) * around,
        );
    }
}

fn throw_sparks(
    commands: &mut Commands,
    shape: &Handle<Mesh>,
    material: &Handle<Matter>,
    from: Vec3,
    sparks: u32,
    count: &mut u32,
) {
    for _ in 0..sparks {
        *count = count.wrapping_add(1) % 10_000;
        let angle = scatter(*count) * std::f32::consts::TAU;
        let speed = 1.2 + scatter(*count + 7) * 2.4;
        commands.spawn((
            Spark {
                velocity: Vec3::new(ops::cos(angle) * speed, 1.0 + ops::sin(angle) * speed, 0.6),
                left: 0.45,
            },
            Mesh3d(shape.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(from).with_scale(Vec3::splat(0.07)),
            NotShadowCaster,
        ));
    }
}

/// Whom an action is for: the target, or all on that side who are still to be seen.
fn aims<'a>(
    deed: Deed,
    doer: Unit,
    target: Option<&'a Actor>,
    actors: &'a Query<&mut Actor>,
) -> impl Iterator<Item = &'a Actor> {
    // Mercy's art is the only one for friends.
    let kind = matches!(doer, Unit::Hero(MERCY)) && deed == Deed::Art;
    let heroes = matches!(doer, Unit::Hero(_)) == kind;
    let everyone = target.is_none();
    let others = actors
        .iter()
        .filter(move |a| everyone && matches!(a.unit, Unit::Hero(_)) == heroes && (kind || a.presence > 0.3));
    target.into_iter().chain(others)
}

/// Shows something in one of the free places, if there is one.
fn show(
    seen: &mut Query<(&mut Seen, &mut Mesh3d, &mut MeshMaterial3d<Matter>)>,
    art: &Art,
    tint: Tint,
    what: Glimpse,
    from: Vec3,
    to: Vec3,
    still: bool,
) {
    let Some((mut seen, mut mesh, mut material)) = seen.iter_mut().find(|(seen, ..)| seen.0.is_none()) else {
        return;
    };
    let (from, to) = match what.shape {
        Seeing::Fall => (to + Vec3::new(0.6, 4.5, 0.0), to),
        Seeing::Rise => (to.with_y(0.1), to + Vec3::Y * to.y),
        Seeing::Sink => (to + Vec3::Y * to.y, to.with_y(0.04)),
        Seeing::Wave => (from, to + Vec3::X * 2.6),
        Seeing::Shred => (to, from),
        _ => (from, to),
    };
    mesh.0 = match what.shape {
        Seeing::Bolt | Seeing::Fall | Seeing::Knife | Seeing::Beam => art.cube.clone(),
        Seeing::Slash | Seeing::Wave => art.crescent.clone(),
        Seeing::Ring | Seeing::Rise | Seeing::Sink => art.ring.clone(),
        Seeing::Page | Seeing::Shred => art.card.clone(),
    };
    material.0 = art.tint(tint);
    seen.0 = Some(Showing { what, from, to, secs: -what.after, still });
}

fn show_glimpses(time: Res<Time>, mut seen: Query<(&mut Seen, &mut Transform, &mut Visibility)>) {
    for (mut seen, mut transform, mut visibility) in &mut seen {
        let Some(showing) = &mut seen.0 else { continue };
        showing.secs += time.delta_secs();
        let share = showing.secs / showing.what.secs;
        if share >= 1.0 {
            seen.0 = None;
            *visibility = Visibility::Hidden;
        } else if share >= 0.0 {
            let share = if showing.still { 0.5 } else { share };
            *transform =
                moves::glimpsed(showing.what.shape, showing.what.size, showing.from, showing.to, share);
            *visibility = Visibility::Visible;
        }
    }
}

/// A heavy blow shakes the ground under the eye.
fn shake(
    mood: Res<Mood>,
    layout: Res<Layout>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    mut last: Local<f32>,
) {
    if layout.is_changed() {
        // The camera was put in its place just now.
        *last = 0.0;
    }
    let much = if mood.jolt < JOLT_SECS { mood.jolt / JOLT_SECS } else { 0.0 };
    let now = ops::sin(mood.jolt * 75.0) * 0.07 * much;
    if now != *last {
        camera.translation.y += now - *last;
        *last = now;
    }
}

fn react(
    mut commands: Commands,
    art: Res<Art>,
    settings: Res<Settings>,
    mut happened: MessageReader<Happened>,
    mut mood: ResMut<Mood>,
    dream: Res<Dream>,
    mut actors: Query<&mut Actor>,
    mut seen: Query<(&mut Seen, &mut Mesh3d, &mut MeshMaterial3d<Matter>)>,
    mut count: Local<u32>,
) {
    for Happened(event) in happened.read() {
        match *event {
            Event::Act { unit, deed, target } => {
                let what = moves::of(Who::of(&dream.0, unit), deed);
                // A move has to be over before the next action.
                let whole = dream.0.turn(unit).map_or(2.4, |(_, whole)| whole as f32);
                let eager = if what.quickens { (2.4 / whole).clamp(0.8, 1.8) } else { 1.0 };
                let pace = (what.secs() / (whole * 0.8)).max(eager);
                let Some(doer) = actors.iter().find(|a| a.unit == unit) else { continue };
                let aim = target.and_then(|target| actors.iter().find(|a| a.unit == target));
                let to = doer.way(what, aim);
                // A friend may stand behind.
                let side = aim.map_or(doer.facing(), |aim| (aim.home.x - doer.home.x).signum());
                let from = doer.middle() + Vec3::X * side * doer.height * 0.3;
                for glimpse in what.glimpses {
                    let places: Vec<Vec3> = match glimpse.on {
                        _ if settings.calm => break,
                        On::Doer => vec![doer.middle()],
                        On::Party => vec![Vec3::new(2.9, 0.0, 0.4)],
                        On::Target => aims(deed, unit, aim, &actors).map(|a| a.middle()).collect(),
                    };
                    let what_tint = what.tint;
                    for place in places {
                        let what = Glimpse { after: glimpse.after / pace, ..*glimpse };
                        show(&mut seen, &art, what_tint, what, from, place, false);
                    }
                }
                if settings.calm {
                    // A steady light at the feet of whoever acts and of those it is for.
                    let lit =
                        Glimpse { shape: Seeing::Ring, on: On::Doer, after: 0.0, secs: 0.6, size: 0.75 };
                    let places: Vec<Vec3> =
                        aims(deed, unit, aim, &actors).map(|a| a.middle()).chain([doer.middle()]).collect();
                    for place in places {
                        show(&mut seen, &art, what.tint, lit, from, place, true);
                    }
                }
                if what.heavy && !settings.calm {
                    mood.jolt = what.go / pace + JOLT_SECS;
                }
                if what.drains && !settings.calm {
                    mood.drained = 1.0;
                }
                if let Some(mut actor) = actors.iter_mut().find(|a| a.unit == unit) {
                    actor.doing = Some(Doing { what, to, secs: 0.0, pace });
                    actor.wind = 0.0;
                }
            }
            Event::Hurt { unit, crit, .. } => {
                let Some(mut actor) = actors.iter_mut().find(|a| a.unit == unit) else { continue };
                actor.hurt = HURT_SECS;
                if settings.calm {
                    continue;
                }
                let from = actor.home + Vec3::new(0.0, actor.height * 0.5, 0.2);
                let sparks = if crit { 10 } else { 5 };
                throw_sparks(&mut commands, &art.cube, &art.glow, from, sparks, &mut count);
            }
            // A shell hardly moves, and grey splinters come off it.
            Event::Glanced { unit } => {
                if let Some(mut actor) = actors.iter_mut().find(|a| a.unit == unit) {
                    actor.hurt = 0.0;
                    if !settings.calm {
                        let from = actor.home + Vec3::new(0.0, actor.height * 0.5, 0.3);
                        throw_sparks(&mut commands, &art.card, &art.bar_back, from, 4, &mut count);
                    }
                }
            }
            Event::Healed { unit: unit @ Unit::Foe(_), .. } if !settings.calm => {
                if let Some(actor) = actors.iter().find(|a| a.unit == unit) {
                    let from = actor.home + Vec3::new(0.0, actor.height * 0.6, 0.3);
                    throw_sparks(&mut commands, &art.cube, &art.bar_fill, from, 8, &mut count);
                }
            }
            Event::Surge | Event::Awoke { .. } => mood.flash = 1.0,
            _ => {}
        }
    }
}

fn animate_actors(
    time: Res<Time>,
    dream: Res<Dream>,
    settings: Res<Settings>,
    mut materials: ResMut<Assets<Matter>>,
    mut actors: Query<(&mut Actor, &mut Transform, &Children)>,
    mut bars: Query<&mut Transform, (With<HealthBar>, Without<Actor>)>,
    mut parts: Query<(&mut Transform, &MeshMaterial3d<Matter>), (Without<Actor>, Without<HealthBar>)>,
) {
    let dt = time.delta_secs();
    let sway = if settings.calm { 0.0 } else { 1.0 };
    let fighting = dream.0.phase == Phase::Fighting;
    for (mut actor, mut place, children) in &mut actors {
        let actor = &mut *actor;
        let (alive, offset) = match actor.unit {
            Unit::Hero(h) => (dream.0.heroes[h].hp > 0.0, h as f32),
            Unit::Foe(f) => (dream.0.foes.get(f).is_some_and(|f| f.hp > 0.0), 4.0 + f as f32),
        };
        let was_hurt = actor.hurt > 0.0;
        actor.hurt = (actor.hurt - dt).max(0.0);
        let step = if alive { dt * 4.0 } else { -dt * 3.0 };
        actor.presence = (actor.presence + step).clamp(0.0, 1.0);
        // A hero is where the game has it from the first frame; foes that come with a fight
        // may come into sight.
        if !std::mem::replace(&mut actor.begun, true) && matches!(actor.unit, Unit::Hero(_)) {
            actor.presence = if alive { 1.0 } else { 0.0 };
        }

        // The move it is in the middle of, or the winding up for the next one.
        if let Some(doing) = &mut actor.doing {
            doing.secs += dt * doing.pace;
        }
        if actor.doing.as_ref().is_some_and(|d| !alive || d.secs >= d.what.secs()) {
            actor.doing = None;
        }
        let (pose, wide, acting) = if let Some(doing) = &actor.doing {
            let now = doing.what.at(doing.secs, doing.to);
            actor.away = now.away * sway;
            (now.pose, if settings.calm { 1.0 } else { now.width }, now.acting)
        } else {
            // It walks home when something ended the move early.
            actor.away *= ops::exp(-dt * 14.0);
            if actor.away.length_squared() < 1e-4 {
                actor.away = Vec3::ZERO;
            }
            let soon = dream.0.turn(actor.unit).is_some_and(|(left, _)| left as f32 <= WIND_SECS);
            actor.wind = (actor.wind + if soon { dt } else { -dt } / WIND_SECS).clamp(0.0, 1.0);
            let deed = dream.0.next_deed(actor.unit);
            (
                Pose::REST.lerp(moves::of(Who::of(&dream.0, actor.unit), deed).wind, actor.wind),
                1.0,
                actor.wind > 0.4,
            )
        };

        // A fallen hero lies down; a fallen foe dissolves upwards.
        let gone = 1.0 - actor.presence;
        let hero = matches!(actor.unit, Unit::Hero(_));
        let facing = actor.facing();
        let breath = 1.0 + ops::sin(moment(time.elapsed_secs_f64()) * 2.2 + offset * 1.3) * 0.018;
        let tremble = ops::sin(actor.hurt * 90.0) * 0.07 * (actor.hurt / HURT_SECS) * sway;
        let (width, tall) =
            if hero { (1.0, breath) } else { (actor.presence, breath * (1.0 + gone * 0.6) * actor.presence) };
        let lie = if hero { gone * 1.45 } else { 0.0 };
        let size = Vec3::new(actor.height * width * wide, actor.height * tall, 1.0);
        place.translation = actor.home + actor.away + Vec3::X * tremble;

        let gathers = match actor.unit {
            Unit::Foe(f) => fighting && dream.0.foes.get(f).is_some_and(|foe| dream.0.gathers(foe)),
            Unit::Hero(_) => false,
        };
        // How far it is into what it does while it gathers, so that it starts and ends still.
        actor.stir = (actor.stir + if gathers { dt } else { -dt } * 2.0).clamp(0.0, 1.0);
        let (swing, rise) = stir(dream.0.stratum(), moment(time.elapsed_secs_f64()), actor.stir * sway);

        let Ok((mut body, material)) = parts.get_mut(actor.body) else { continue };
        let lift = (size.y / 2.0).lerp(actor.height * 0.28, if hero { gone } else { 0.0 });
        let raised = pose.lift * sway + rise;
        *body = Transform::from_xyz(0.0, lift + raised * actor.height + if hero { 0.0 } else { gone }, 0.0)
            .with_rotation(Quat::from_rotation_z(-lie - facing * pose.spin * sway))
            .with_scale(size.max(Vec3::splat(0.001)));
        // To lean towards the foes is to turn to the left.
        body.rotate_around(Vec3::ZERO, Quat::from_rotation_z(-facing * pose.lean * sway));
        body.rotate_around(Vec3::Y * actor.height, Quat::from_rotation_z(swing));

        // A Nightmare glows while it gathers itself for its art.
        let glow = match (gathers, settings.calm) {
            (false, _) => 0.0,
            (true, true) => 1.6,
            (true, false) => 1.6 + ops::sin(moment(time.elapsed_secs_f64()) * 6.0) * 0.9,
        };
        let glowed = actor.glow > 0.0;
        actor.glow = glow;
        let posed = acting != actor.acting;
        actor.acting = acting;
        // Touch the material only around a hit, a glow or an action; every change uploads
        // it again.
        if (was_hurt || actor.hurt > 0.0 || glow > 0.0 || glowed || (posed && actor.poses.len() > 1))
            && let Some(mut material) = materials.get_mut(&material.0)
        {
            let flash = if settings.calm { 0.0 } else { 5.0 * actor.hurt / HURT_SECS };
            let white = LinearRgba::gray(0.35 + flash);
            material.emissive = white + LinearRgba::rgb(2.4, 0.7, 0.5) * glow;
            if let Some(picture) = actor.poses.get(usize::from(acting)) {
                material.show(picture);
            }
        }

        for &(part, grip) in &actor.held {
            let Ok((mut held, _)) = parts.get_mut(part) else { continue };
            // What is held moves with the body, and is still when calm motion is.
            let reach = Vec2::new(facing * pose.reach.x, pose.reach.y) * sway;
            *held = Transform::from_xyz(reach.x, reach.y, 0.03);
            held.rotate_around(
                (grip + reach).extend(0.03),
                Quat::from_rotation_z(-facing * pose.turn * sway),
            );
        }
        for &child in children {
            let Ok(mut bar) = bars.get_mut(child) else { continue };
            *bar = Transform::from_xyz(0.0, actor.height * (tall * 1.08) + gone, 0.0)
                .with_scale(Vec3::splat((actor.height * actor.presence).max(0.001)));
        }
    }
}

/// How a Nightmare moves while it gathers itself: the angle it has turned about its top,
/// and how far it has risen, in its heights. Only two of them move.
/// Seconds for what moves round and round, as precise after days as in the first minute: every
/// such motion turns a whole number of times in `MOMENT_SECS`, since it turns by a multiple of
/// 0.1 a second, so they do not jump where the count begins again.
const MOMENT_SECS: f64 = 20.0 * std::f64::consts::PI;

fn moment(secs: f64) -> f32 {
    secs.rem_euclid(MOMENT_SECS) as f32
}

fn stir(stratum: u32, secs: f32, much: f32) -> (f32, f32) {
    match stratum {
        // The Undertow draws back and comes up again.
        0 => (0.0, (ops::cos(secs * 2.6) - 1.0) * 0.09 * much),
        // The Pendulum swings on its chain.
        2 => (ops::sin(secs * 3.0) * 0.24 * much, 0.0),
        _ => (0.0, 0.0),
    }
}

fn show_health(dream: Res<Dream>, mut fills: Query<(&HealthFill, &mut Transform)>) {
    for (fill, mut transform) in &mut fills {
        let share = dream.0.foes.get(fill.0).map_or(0.0, |f| (f.hp / f.max_hp) as f32);
        transform.scale.x = (0.70 * share).max(0.0001);
        transform.translation.x = -0.35 * (1.0 - share);
    }
}

/// Everything rises because the party sinks, fastest between two fights.
fn drift(
    time: Res<Time>,
    dream: Res<Dream>,
    settings: Res<Settings>,
    mut pace: Local<f32>,
    flotsam: Res<Flotsam>,
    mut drifting: Query<(&mut Drifting, &mut Transform, &mut Mesh3d)>,
) {
    let here = dream.0.stratum();
    let dt = time.delta_secs();
    let rushing = matches!(dream.0.phase, Phase::Sinking(_)) && !settings.calm;
    let target = if rushing { 9.0 } else { 1.0 };
    *pace += (target - *pace) * (1.0 - ops::exp(-dt * 3.0));
    for (mut d, mut transform, mut mesh) in &mut drifting {
        transform.translation.y += d.speed * *pace * dt;
        if transform.translation.y > DRIFT_TOP {
            transform.translation.y -= DRIFT_TOP - DRIFT_BOTTOM;
            d.from = None;
        }
        if let (Some(size), None) = (d.size, d.from) {
            d.from = Some(here);
            mesh.0 = flotsam.mesh(here);
            transform.scale = Flotsam::scale(here, size);
        }
        transform.rotate(Quat::from_scaled_axis(d.spin * dt));
    }
}

fn fly_sparks(
    mut commands: Commands,
    time: Res<Time>,
    mut sparks: Query<(Entity, &mut Spark, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut spark, mut transform) in &mut sparks {
        spark.left -= dt;
        if spark.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        spark.velocity.y -= 6.0 * dt;
        transform.translation += spark.velocity * dt;
        transform.scale = Vec3::splat(0.07 * spark.left / 0.45);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Game, VALOR, WHIMSY};

    /// A stage with one hero on it, holding something.
    fn stage_with(hero: usize, calm: bool) -> (App, Entity, Entity) {
        let mut app = App::new();
        let mut materials = Assets::<Matter>::default();
        let material = materials.add(Matter::figure(default(), LinearRgba::gray(0.35)));
        let mut settings = Settings::default();
        settings.calm = calm;
        app.init_resource::<Time>()
            .insert_resource(Dream(Game::new(1)))
            .insert_resource(settings)
            .insert_resource(materials)
            .add_systems(Update, animate_actors);
        let body = app.world_mut().spawn((Transform::default(), MeshMaterial3d(material.clone()))).id();
        let held = app.world_mut().spawn((Transform::default(), MeshMaterial3d(material))).id();
        let actor = Actor {
            presence: 1.0,
            held: vec![(held, Vec2::new(0.3, 0.5))],
            ..Actor::new(Unit::Hero(hero), Vec3::X, 1.7, body)
        };
        let actor = app.world_mut().spawn((actor, Transform::default())).add_child(body).add_child(held).id();
        (app, actor, body)
    }

    /// How much light of its own a hero gives off at the moment of a hit.
    fn light_when_hurt(calm: bool) -> LinearRgba {
        let (mut app, actor, body) = stage_with(0, calm);
        app.world_mut().get_mut::<Actor>(actor).unwrap().hurt = HURT_SECS;
        app.update();
        let material = app.world().get::<MeshMaterial3d<Matter>>(body).unwrap();
        app.world().resource::<Assets<Matter>>().get(&material.0).unwrap().emissive
    }

    /// How far what the hero holds turns and moves during its art, at most.
    fn swing_of(hero: usize, calm: bool) -> (f32, f32) {
        let (mut app, actor, _) = stage_with(hero, calm);
        let doing = Doing {
            what: moves::of(Who::Hero(hero), Deed::Art),
            to: Vec3::NEG_X * 5.0,
            secs: 0.0,
            pace: 1.0,
        };
        app.world_mut().get_mut::<Actor>(actor).unwrap().doing = Some(doing);
        let held = app.world().get::<Actor>(actor).unwrap().held[0].0;
        let (mut turned, mut moved) = (0.0f32, 0.0f32);
        for _ in 0..90 {
            app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_millis(16));
            app.update();
            let place = app.world().get::<Transform>(held).unwrap();
            turned = turned.max(place.rotation.angle_between(Quat::IDENTITY));
            moved = moved.max((place.translation - Vec3::Z * 0.03).length());
        }
        (turned, moved)
    }

    #[test]
    fn what_a_hero_holds_is_still_with_calm_motion() {
        for hero in 0..HEROES {
            let (turned, moved) = swing_of(hero, false);
            assert!(turned > 0.5 || moved > 0.1, "hero {hero} swings: {turned}, {moved}");
            assert_eq!(swing_of(hero, true), (0.0, 0.0), "hero {hero} with calm motion");
        }
    }

    /// How far the hero gets from its place during an art, and where it ends up.
    fn art_of(hero: usize, calm: bool, falls: bool) -> (f32, f32) {
        let (mut app, actor, _) = stage_with(hero, calm);
        let doing = Doing {
            what: moves::of(Who::Hero(hero), Deed::Art),
            to: Vec3::NEG_X * 5.0,
            secs: 0.0,
            pace: 1.0,
        };
        app.world_mut().get_mut::<Actor>(actor).unwrap().doing = Some(doing);
        let mut furthest = 0.0f32;
        for frame in 0..90 {
            if falls && frame == 15 {
                app.world_mut().resource_mut::<Dream>().0.heroes[hero].hp = 0.0;
            }
            app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_millis(16));
            app.update();
            let place = app.world().get::<Transform>(actor).unwrap().translation;
            furthest = furthest.max(place.distance(Vec3::X));
        }
        (furthest, app.world().get::<Transform>(actor).unwrap().translation.distance(Vec3::X))
    }

    #[test]
    fn a_hero_is_back_in_place_after_a_move() {
        for hero in [VALOR, WHIMSY] {
            for falls in [false, true] {
                let (furthest, end) = art_of(hero, false, falls);
                assert!(furthest > 4.5 && end == 0.0, "hero {hero}, falls {falls}: {furthest}, {end}");
            }
            assert_eq!(art_of(hero, true, false), (0.0, 0.0), "calm motion has no dashes");
        }
    }

    #[test]
    fn only_two_nightmares_move_while_they_gather() {
        let moves = |stratum, much| (0..40).any(|n| stir(stratum, n as f32 * 0.1, much) != (0.0, 0.0));
        assert_eq!(std::array::from_fn(|s| moves(s as u32, 1.0)), [true, false, true, false, false]);
        // Calm motion comes in as zero.
        assert!(!(0..STRATA).any(|s| moves(s, 0.0)));
    }

    #[test]
    fn a_resumed_game_is_drawn_as_it_is() {
        assert_eq!(easing(0.016, false), 1.0, "the colours of the place at once");
        assert!(easing(0.016, true) < 0.05);

        let mut game = Game::new(3);
        while game.phase != Phase::Fighting {
            game.advance(0.1, &mut Vec::new());
        }
        let fighting = fight_shown(&game);
        assert!(fighting.is_some());
        (game.falls, game.phase) = (game.falls + 1, Phase::Fallen(2.0));
        assert_eq!(fight_shown(&game), fighting, "the same foes stand over the fallen");
        game.phase = Phase::Sinking(1.0);
        assert_eq!(fight_shown(&game), None);
    }

    #[test]
    fn what_turns_stays_smooth_after_days_and_where_the_count_begins_again() {
        let week = 7.0 * 24.0 * 3600.0;
        let frame = 1.0 / 60.0;
        assert!((moment(week + frame) - moment(week) - frame as f32).abs() < 1e-4);
        // Breath, glow, marks, and the stir of the two Nightmares that move.
        for per_sec in [2.2, 6.0, 0.7, 2.6, 3.0] {
            let at = |secs: f64| ops::sin(moment(secs) * per_sec);
            let (before, after) = (at(MOMENT_SECS - 0.001), at(MOMENT_SECS + 0.001));
            assert!((before - after).abs() < 0.02, "{per_sec}: {before} {after}");
        }
    }

    #[test]
    fn a_hero_stands_from_the_first_frame_and_a_fallen_one_lies() {
        for alive in [true, false] {
            let (mut app, actor, body) = stage_with(VALOR, false);
            app.world_mut().get_mut::<Actor>(actor).unwrap().presence = 0.5;
            if !alive {
                app.world_mut().resource_mut::<Dream>().0.heroes[VALOR].hp = 0.0;
            }
            app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_millis(16));
            app.update();
            let lie = app.world().get::<Transform>(body).unwrap().rotation.angle_between(Quat::IDENTITY);
            let expected = if alive { 0.0 } else { 1.45 };
            assert!((lie - expected).abs() < 0.01, "alive {alive}: turned {lie}");
        }
    }

    /// The whole stage, without a renderer, playing its game as the program does.
    fn whole_stage(game: crate::sim::Game) -> App {
        use bevy::time::TimeUpdateStrategy;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<Matter>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(50)))
            .insert_resource(Dream(game))
            .init_resource::<Settings>()
            .init_resource::<Pages>()
            .init_resource::<Layout>()
            .init_resource::<ClearColor>()
            .init_resource::<GlobalAmbientLight>()
            .add_message::<Happened>()
            .add_systems(PreUpdate, play)
            .add_plugins(plugin);
        app
    }

    /// What app::pass_time does, without the clock of the wall.
    fn play(time: Res<Time>, mut dream: ResMut<Dream>, mut happened: MessageWriter<Happened>) {
        let mut events = Vec::new();
        dream.0.advance(time.delta_secs_f64(), &mut events);
        happened.write_batch(events.into_iter().map(Happened));
    }

    /// What is seen that follows the game: the colours and the moon as numbers, and who stands
    /// there. Effects that come and go are left out.
    fn seen(app: &mut App) -> (Vec<f32>, Vec<String>) {
        let world = app.world_mut();
        let Palette { fog, ground, light, glow } = world.resource::<Mood>().now;
        let moon = *world.query_filtered::<&Transform, With<Moon>>().single(world).unwrap();
        let numbers = [fog, ground, light, glow, moon.translation, moon.scale];
        let mut who: Vec<String> = world
            .query::<&Actor>()
            .iter(world)
            .map(|a| format!("{:?} presence {:.2}", a.unit, a.presence))
            .collect();
        who.sort();
        who.push(format!("marks {}", world.query::<&Mark>().iter(world).count()));
        (numbers.iter().flat_map(|v| v.to_array()).collect(), who)
    }

    /// Plays a game a while, then starts it again from a save of that moment: after a few
    /// seconds both show the same.
    fn resumed_as_played(game: crate::sim::Game) -> [(Vec<f32>, Vec<String>); 2] {
        let mut live = whole_stage(game);
        for _ in 0..200 {
            live.update();
        }
        use crate::{i18n::Language, save};
        let game = live.world().resource::<Dream>().0.clone();
        let text =
            save::to_text(&save::Save::new(game, Language::English, Settings::default(), 0.0)).unwrap();
        let mut resumed = whole_stage(save::from_text(&text).unwrap().game);
        // The first frame of an app has no time in it, so the game would fall a frame behind.
        resumed.update();
        for _ in 0..60 {
            live.update();
            resumed.update();
        }
        [seen(&mut live), seen(&mut resumed)]
    }

    /// The first whole second at which a new game is so.
    fn first(seed: u64, holds: impl Fn(&crate::sim::Game) -> bool) -> f64 {
        let mut game = crate::sim::Game::new(seed);
        let mut secs = 0.0;
        while !holds(&game) {
            game.fast_forward(1.0);
            secs += 1.0;
            assert!(secs < 48.0 * 3600.0, "never so");
        }
        secs
    }

    #[test]
    fn a_resumed_stage_shows_what_a_played_one_does() {
        use crate::sim::Game;
        let moments: [(&str, fn(&Game) -> bool); 6] = [
            ("sinking", |g| matches!(g.phase, Phase::Sinking(_)) && g.victories > 3),
            ("fighting", |g| g.phase == Phase::Fighting && g.victories > 3),
            ("a Nightmare gathers", |g| g.phase == Phase::Fighting && g.foes.iter().any(|f| g.gathers(f))),
            ("fallen", |g| matches!(g.phase, Phase::Fallen(_))),
            ("deep", |g| g.depth > 25 && g.phase == Phase::Fighting),
            ("a memory back", |g| g.memories > 0 && matches!(g.phase, Phase::Sinking(_))),
        ];
        let mut games: Vec<(&str, Game)> = moments
            .into_iter()
            .map(|(what, holds)| {
                // The game that is played starts a while before the moment it is saved at.
                let secs = first(5, holds);
                let mut game = Game::new(5);
                game.fast_forward((secs - 10.0).max(0.0));
                (what, game)
            })
            .collect();
        let mut late = Game::new(5);
        late.fast_forward(first(5, |g| g.cleared >= crate::sim::AWAKEN_DEPTH));
        let mut awoken = late.clone();
        assert!(awoken.awaken());
        let mut vowed = late.clone();
        (vowed.memories, vowed.ended, vowed.next_vows) =
            (crate::sim::MEMORIES, true, [true; crate::sim::VOWS]);
        assert!(vowed.awaken());
        vowed.fast_forward(600.0);
        let mut away = late.clone();
        away.fast_forward(24.0 * 3600.0);
        games.extend([
            ("after an awakening", awoken),
            ("vowed after the ending", vowed),
            ("a day away", away),
        ]);
        for (what, game) in games {
            let [live, resumed] = resumed_as_played(game);
            assert_eq!(live.1, resumed.1, "{what}");
            // What eases towards a target that moves lags behind it a little, live or resumed.
            let near = live.0.iter().zip(&resumed.0).all(|(a, b)| (a - b).abs() < 0.02);
            assert!(near, "{what}: {:?} and {:?}", live.0, resumed.0);
        }
    }

    #[test]
    fn calm_motion_does_not_flash_at_a_hit() {
        assert_eq!(light_when_hurt(true), LinearRgba::gray(0.35));
        assert!(light_when_hurt(false).red > 5.0);
    }
}
