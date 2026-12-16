//! The 2.5D scene: flat pixel figures standing in a lit 3D world that keeps sinking.

use crate::{
    app::{Dream, Happened},
    hud::{Layout, Pages, Shape},
    scenery::{self, Flotsam},
    settings::Settings,
    sim::{Event, FOE_KINDS, Foe, HEROES, KEEPSAKE_KINDS, Phase, STRATA, Unit},
    sprites,
};
use bevy::{
    core_pipeline::tonemapping::Tonemapping,
    light::{NotShadowCaster, NotShadowReceiver},
    math::ops,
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
}

impl Default for Mood {
    fn default() -> Self {
        Self { now: PALETTES[0], flash: 0.0 }
    }
}

#[derive(Resource)]
struct Art {
    card: Handle<Mesh>,
    cube: Handle<Mesh>,
    foes: Vec<Vec<Handle<Image>>>,
    ground: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
    bar_back: Handle<StandardMaterial>,
    bar_fill: Handle<StandardMaterial>,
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
    /// Seconds left of each movement.
    lunge: f32,
    hurt: f32,
    /// 1 standing, 0 gone.
    presence: f32,
    /// How brightly it gathers itself.
    glow: f32,
    /// How much it moves with that, from 0 to 1.
    stir: f32,
}

impl Actor {
    /// A point above the figure's head, for numbers.
    pub fn crown(&self) -> Vec3 {
        self.home + Vec3::Y * (self.height + 0.15)
    }
}

const LUNGE_SECS: f32 = 0.28;
const HURT_SECS: f32 = 0.22;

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
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let foes: Vec<Vec<Handle<Image>>> = (0..STRATA as usize)
        .map(|s| (0..=FOE_KINDS as usize).map(|k| images.add(sprites::foe(k, s))).collect())
        .collect();
    let flat = |colour: Color| StandardMaterial { base_color: colour, unlit: true, ..default() };
    commands.insert_resource(Art {
        card: meshes.add(Rectangle::new(1.0, 1.0)),
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        foes: foes.clone(),
        ground: materials.add(StandardMaterial {
            base_color_texture: Some(images.add(paving())),
            perceptual_roughness: 1.0,
            reflectance: 0.1,
            ..default()
        }),
        glow: materials.add(StandardMaterial { base_color: Color::BLACK, ..default() }),
        bar_back: materials.add(flat(Color::srgb(0.06, 0.05, 0.10))),
        bar_fill: materials.add(flat(Color::srgb(0.90, 0.34, 0.40))),
    });
    commands.insert_resource(FoeArt {
        foes: std::array::from_fn(|kind| foes[0][kind].clone()),
        nightmares: std::array::from_fn(|stratum| foes[stratum][FOE_KINDS as usize].clone()),
    });
    commands.insert_resource(KeepsakeArt(std::array::from_fn(|k| images.add(sprites::keepsake(k)))));
    commands.insert_resource(Portraits(std::array::from_fn(|h| images.add(sprites::hero(h)))));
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

fn figure(
    commands: &mut Commands,
    art: &Art,
    materials: &mut Assets<StandardMaterial>,
    image: Handle<Image>,
    unit: Unit,
    home: Vec3,
    height: f32,
) -> Entity {
    commands
        .spawn((
            Actor { unit, home, height, lunge: 0.0, hurt: 0.0, presence: 0.0, glow: 0.0, stir: 0.0 },
            Mesh3d(art.card.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(image.clone()),
                // Enough light of their own to read against a dark stratum.
                emissive: LinearRgba::gray(0.35),
                emissive_texture: Some(image),
                alpha_mode: AlphaMode::Mask(0.5),
                perceptual_roughness: 1.0,
                reflectance: 0.0,
                double_sided: true,
                cull_mode: None,
                ..default()
            })),
            Transform::from_translation(home).with_scale(Vec3::ZERO),
        ))
        .id()
}

fn build(
    mut commands: Commands,
    art: Res<Art>,
    portraits: Res<Portraits>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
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
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.93, 0.93, 0.86),
            unlit: true,
            fog_enabled: false,
            ..default()
        })),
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
        let image = portraits.0[hero].clone();
        figure(&mut commands, &art, &mut materials, image, Unit::Hero(hero), Vec3::new(x, 0.0, z), 1.7);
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

fn change_mood(
    time: Res<Time>,
    dream: Res<Dream>,
    pages: Res<Pages>,
    settings: Res<Settings>,
    art: Res<Art>,
    mut mood: ResMut<Mood>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut fog: Single<&mut DistanceFog>,
    mut sun: Single<&mut DirectionalLight>,
    mut lamp: Single<&mut PointLight>,
    mut moon: Single<&mut Transform, With<Moon>>,
) {
    let dt = time.delta_secs();
    let target = if pages.awake() { ROOM } else { PALETTES[dream.0.stratum() as usize] };
    let ease = 1.0 - ops::exp(-dt * 1.2);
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

    let Palette { fog: haze, ground, light, glow } = mood.now;
    let haze = colour(haze.lerp(light, mood.flash * 0.4));
    clear.0 = haze;
    fog.color = haze;
    ambient.color = colour(light);
    ambient.brightness = 260.0 + mood.flash * 900.0;
    sun.color = colour(light);
    lamp.color = colour(glow);
    if let Some(mut material) = materials.get_mut(&art.ground) {
        material.base_color = colour(ground);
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
    mut materials: ResMut<Assets<StandardMaterial>>,
    actors: Query<(Entity, &Actor)>,
    mut shown: Local<Option<(u64, u64, u32, Shape)>>,
) {
    let game = &dream.0;
    let fight = (game.victories, game.falls, game.awakenings, layout.shape);
    if game.phase != Phase::Fighting || *shown == Some(fight) {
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
        let entity = figure(&mut commands, &art, &mut materials, image, Unit::Foe(index), home, height);
        commands.entity(entity).with_children(|parent| {
            parent.spawn((
                Mesh3d(art.card.clone()),
                MeshMaterial3d(art.bar_back.clone()),
                Transform::from_xyz(0.0, 0.58, 0.02).with_scale(Vec3::new(0.74, 0.055, 1.0)),
                NotShadowCaster,
            ));
            parent.spawn((
                HealthFill(index),
                Mesh3d(art.card.clone()),
                MeshMaterial3d(art.bar_fill.clone()),
                Transform::from_xyz(0.0, 0.58, 0.04).with_scale(Vec3::new(0.70, 0.030, 1.0)),
                NotShadowCaster,
            ));
        });
    }
}

fn throw_sparks(
    commands: &mut Commands,
    shape: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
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

fn react(
    mut commands: Commands,
    art: Res<Art>,
    settings: Res<Settings>,
    mut happened: MessageReader<Happened>,
    mut mood: ResMut<Mood>,
    mut actors: Query<&mut Actor>,
    mut count: Local<u32>,
) {
    for Happened(event) in happened.read() {
        match *event {
            Event::Act { unit, .. } => {
                if let Some(mut actor) = actors.iter_mut().find(|a| a.unit == unit) {
                    actor.lunge = LUNGE_SECS;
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
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut actors: Query<(&mut Actor, &mut Transform, &MeshMaterial3d<StandardMaterial>)>,
) {
    let dt = time.delta_secs();
    let sway = if settings.calm { 0.0 } else { 1.0 };
    let fighting = dream.0.phase == Phase::Fighting;
    for (mut actor, mut transform, material) in &mut actors {
        let (alive, facing, offset) = match actor.unit {
            Unit::Hero(h) => (dream.0.heroes[h].hp > 0.0, -1.0, h as f32),
            Unit::Foe(f) => (dream.0.foes.get(f).is_some_and(|f| f.hp > 0.0), 1.0, 4.0 + f as f32),
        };
        let was_hurt = actor.hurt > 0.0;
        actor.lunge = (actor.lunge - dt).max(0.0);
        actor.hurt = (actor.hurt - dt).max(0.0);
        let step = if alive { dt * 4.0 } else { -dt * 3.0 };
        actor.presence = (actor.presence + step).clamp(0.0, 1.0);

        // A fallen hero lies down; a fallen foe dissolves upwards.
        let gone = 1.0 - actor.presence;
        let hero = matches!(actor.unit, Unit::Hero(_));
        let breath = 1.0 + ops::sin(time.elapsed_secs() * 2.2 + offset * 1.3) * 0.018;
        let lunge = ops::sin((actor.lunge / LUNGE_SECS) * std::f32::consts::PI) * sway;
        let shake = ops::sin(actor.hurt * 90.0) * 0.07 * (actor.hurt / HURT_SECS) * sway;
        let (width, tall) =
            if hero { (1.0, breath) } else { (actor.presence, breath * (1.0 + gone * 0.6) * actor.presence) };
        let lie = if hero { gone * 1.45 } else { 0.0 };
        let size = Vec3::new(actor.height * width, actor.height * tall, 1.0);
        transform.scale = size.max(Vec3::splat(0.001));
        transform.rotation = Quat::from_rotation_z(-lie);
        let lift = (size.y / 2.0).lerp(actor.height * 0.28, if hero { gone } else { 0.0 });
        transform.translation = actor.home
            + Vec3::new(
                facing * lunge * 0.55 + shake,
                lift + lunge * 0.12 + if hero { 0.0 } else { gone },
                0.0,
            );

        let gathers = match actor.unit {
            Unit::Foe(f) => fighting && dream.0.foes.get(f).is_some_and(Foe::gathers),
            Unit::Hero(_) => false,
        };
        // How far it is into what it does while it gathers, so that it starts and ends still.
        actor.stir = (actor.stir + if gathers { dt } else { -dt } * 2.0).clamp(0.0, 1.0);
        let (turn, rise) = stir(dream.0.stratum(), time.elapsed_secs(), actor.stir * sway);
        transform.rotate_around(actor.home + Vec3::Y * actor.height, Quat::from_rotation_z(turn));
        transform.translation.y += rise * actor.height;

        // A Nightmare glows while it gathers itself for its art.
        let glow = match (gathers, settings.calm) {
            (false, _) => 0.0,
            (true, true) => 1.6,
            (true, false) => 1.6 + ops::sin(time.elapsed_secs() * 6.0) * 0.9,
        };
        let glowed = actor.glow > 0.0;
        actor.glow = glow;
        // Touch the material only around a hit or a glow; every change uploads it again.
        if (was_hurt || actor.hurt > 0.0 || glow > 0.0 || glowed)
            && let Some(mut material) = materials.get_mut(&material.0)
        {
            let flash = if settings.calm { 0.0 } else { 5.0 * actor.hurt / HURT_SECS };
            let white = LinearRgba::gray(0.35 + flash);
            material.emissive = white + LinearRgba::rgb(2.4, 0.7, 0.5) * glow;
        }
    }
}

/// How a Nightmare moves while it gathers itself: the angle it has turned about its top,
/// and how far it has risen, in its heights. Only two of them move.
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
    use crate::sim::Game;

    /// How much light of its own a hero gives off at the moment of a hit.
    fn light_when_hurt(calm: bool) -> LinearRgba {
        let mut app = App::new();
        let mut materials = Assets::<StandardMaterial>::default();
        let material = materials.add(StandardMaterial { emissive: LinearRgba::gray(0.35), ..default() });
        let mut settings = Settings::default();
        settings.calm = calm;
        app.init_resource::<Time>()
            .insert_resource(Dream(Game::new(1)))
            .insert_resource(settings)
            .insert_resource(materials)
            .add_systems(Update, animate_actors);
        app.world_mut().spawn((
            Actor {
                unit: Unit::Hero(0),
                home: Vec3::ZERO,
                height: 1.7,
                lunge: 0.0,
                hurt: HURT_SECS,
                presence: 1.0,
                glow: 0.0,
                stir: 0.0,
            },
            Transform::default(),
            MeshMaterial3d(material.clone()),
        ));
        app.update();
        app.world().resource::<Assets<StandardMaterial>>().get(&material).unwrap().emissive
    }

    #[test]
    fn only_two_nightmares_move_while_they_gather() {
        let moves = |stratum, much| (0..40).any(|n| stir(stratum, n as f32 * 0.1, much) != (0.0, 0.0));
        assert_eq!(std::array::from_fn(|s| moves(s as u32, 1.0)), [true, false, true, false, false]);
        // Calm motion comes in as zero.
        assert!(!(0..STRATA).any(|s| moves(s, 0.0)));
    }

    #[test]
    fn calm_motion_does_not_flash_at_a_hit() {
        assert_eq!(light_when_hurt(true), LinearRgba::gray(0.35));
        assert!(light_when_hurt(false).red > 5.0);
    }
}
