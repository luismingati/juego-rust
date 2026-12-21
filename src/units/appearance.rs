use std::collections::HashMap;

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::units::troops::ARCHER_DRAW_SECS;
use crate::units::{Facing, Faction, Path, Unit, UnitKind};
use crate::world::sprites::{FrameAnimation, Sheet, YSort};

const ANIMATION_FPS: f32 = 10.0;
const ARCHER_RELEASE_FRAME: usize = 5;
const FACTION_SLOT: &str = "{faction}";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetFile {
    pub path: &'static str,
    pub frames: usize,
    pub fps: f32,
}

const fn sheet(path: &'static str, frames: usize) -> SheetFile {
    SheetFile {
        path,
        frames,
        fps: ANIMATION_FPS,
    }
}

impl SheetFile {
    pub fn path_for(&self, colors: Faction) -> String {
        self.path.replace(FACTION_SLOT, colors.folder())
    }

    pub fn seconds(&self) -> f32 {
        self.frames as f32 / self.fps
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AttackFiles {
    Single(SheetFile),
    Aimed {
        up: SheetFile,
        up_right: SheetFile,
        right: SheetFile,
        down_right: SheetFile,
        down: SheetFile,
    },
}

impl AttackFiles {
    fn towards(&self, aim: AimDir) -> SheetFile {
        match *self {
            Self::Single(file) => file,
            Self::Aimed {
                up,
                up_right,
                right,
                down_right,
                down,
            } => match aim {
                AimDir::Up => up,
                AimDir::UpRight => up_right,
                AimDir::Right => right,
                AimDir::DownRight => down_right,
                AimDir::Down => down,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetSet {
    pub frame: u32,
    pub anchor: Vec2,
    pub idle: SheetFile,
    pub run: SheetFile,
    pub guard: SheetFile,
    pub attack: AttackFiles,
}

impl SheetSet {
    pub fn file(&self, anim: UnitAnim) -> SheetFile {
        match anim {
            UnitAnim::Idle => self.idle,
            UnitAnim::Run => self.run,
            UnitAnim::Guard => self.guard,
            UnitAnim::Attack(aim) => self.attack.towards(aim),
        }
    }

    pub fn attack_anim(&self, offset: Vec2) -> UnitAnim {
        match self.attack {
            AttackFiles::Single(_) => UnitAnim::Attack(AimDir::Right),
            AttackFiles::Aimed { .. } => UnitAnim::Attack(aim_dir(offset)),
        }
    }
}

pub static WARRIOR_SHEETS: SheetSet = SheetSet {
    frame: 192,
    anchor: Vec2::new(0.0, -0.167),
    idle: sheet(
        "tiny_swords/Units/{faction} Units/Warrior/Warrior_Idle.png",
        8,
    ),
    run: sheet(
        "tiny_swords/Units/{faction} Units/Warrior/Warrior_Run.png",
        6,
    ),
    guard: sheet(
        "tiny_swords/Units/{faction} Units/Warrior/Warrior_Guard.png",
        6,
    ),
    attack: AttackFiles::Single(sheet(
        "tiny_swords/Units/{faction} Units/Warrior/Warrior_Attack1.png",
        4,
    )),
};

const LANCER_RUN: SheetFile = sheet("tiny_swords/Units/{faction} Units/Lancer/Lancer_Run.png", 6);

pub static LANCER_SHEETS: SheetSet = SheetSet {
    frame: 320,
    anchor: Vec2::new(0.0, -0.09),
    idle: sheet(
        "tiny_swords/Units/{faction} Units/Lancer/Lancer_Idle.png",
        12,
    ),
    run: LANCER_RUN,
    guard: LANCER_RUN,
    attack: AttackFiles::Aimed {
        up: sheet(
            "tiny_swords/Units/{faction} Units/Lancer/Lancer_Up_Attack.png",
            3,
        ),
        up_right: sheet(
            "tiny_swords/Units/{faction} Units/Lancer/Lancer_UpRight_Attack.png",
            3,
        ),
        right: sheet(
            "tiny_swords/Units/{faction} Units/Lancer/Lancer_Right_Attack.png",
            3,
        ),
        down_right: sheet(
            "tiny_swords/Units/{faction} Units/Lancer/Lancer_DownRight_Attack.png",
            3,
        ),
        down: sheet(
            "tiny_swords/Units/{faction} Units/Lancer/Lancer_Down_Attack.png",
            3,
        ),
    },
};

const ARCHER_RUN: SheetFile = sheet("tiny_swords/Units/{faction} Units/Archer/Archer_Run.png", 4);

pub static ARCHER_SHEETS: SheetSet = SheetSet {
    frame: 192,
    anchor: Vec2::new(0.0, -0.167),
    idle: sheet(
        "tiny_swords/Units/{faction} Units/Archer/Archer_Idle.png",
        6,
    ),
    run: ARCHER_RUN,
    guard: ARCHER_RUN,
    attack: AttackFiles::Single(SheetFile {
        path: "tiny_swords/Units/{faction} Units/Archer/Archer_Shoot.png",
        frames: 8,
        fps: ARCHER_RELEASE_FRAME as f32 / ARCHER_DRAW_SECS,
    }),
};

const MONK_RUN: SheetFile = sheet("tiny_swords/Units/{faction} Units/Monk/Run.png", 4);

pub static MONK_SHEETS: SheetSet = SheetSet {
    frame: 192,
    anchor: Vec2::new(0.0, -0.15),
    idle: sheet("tiny_swords/Units/{faction} Units/Monk/Idle.png", 6),
    run: MONK_RUN,
    guard: MONK_RUN,
    attack: AttackFiles::Single(sheet("tiny_swords/Units/{faction} Units/Monk/Heal.png", 11)),
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub sheets: &'static SheetSet,
    pub tint: Color,
    pub scale: f32,
}

impl Look {
    pub fn plain(sheets: &'static SheetSet) -> Self {
        Self {
            sheets,
            tint: Color::WHITE,
            scale: 1.0,
        }
    }

    pub fn of_unit(kind: UnitKind) -> Self {
        Self::plain(match kind {
            UnitKind::Warrior => &WARRIOR_SHEETS,
            UnitKind::Lancer => &LANCER_SHEETS,
            UnitKind::Archer => &ARCHER_SHEETS,
            UnitKind::Monk => &MONK_SHEETS,
        })
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Appearance {
    pub look: Look,
    pub colors: Faction,
}

pub fn overlaid(base: Color, overlay: Color) -> Color {
    if base == Color::WHITE {
        return overlay;
    }
    let (base, overlay) = (base.to_srgba(), overlay.to_srgba());
    Color::srgba(
        base.red * overlay.red,
        base.green * overlay.green,
        base.blue * overlay.blue,
        base.alpha * overlay.alpha,
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AimDir {
    Up,
    UpRight,
    #[default]
    Right,
    DownRight,
    Down,
}

pub fn aim_dir(offset: Vec2) -> AimDir {
    if offset == Vec2::ZERO {
        return AimDir::Right;
    }
    let degrees = offset.y.atan2(offset.x.abs()).to_degrees();
    match degrees {
        d if d > 67.5 => AimDir::Up,
        d if d > 22.5 => AimDir::UpRight,
        d if d >= -22.5 => AimDir::Right,
        d if d >= -67.5 => AimDir::DownRight,
        _ => AimDir::Down,
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnitAnim {
    Idle,
    Run,
    Attack(AimDir),
    Guard,
}

#[derive(Component, Clone, Debug)]
pub struct AttackPose {
    pub timer: Timer,
    pub anim: UnitAnim,
}

impl AttackPose {
    pub fn new(sheets: &SheetSet, offset: Vec2) -> Self {
        let anim = sheets.attack_anim(offset);
        Self {
            timer: Timer::from_seconds(sheets.file(anim).seconds(), TimerMode::Once),
            anim,
        }
    }
}

pub fn idle_or_run(moving: bool, pose: Option<&AttackPose>) -> UnitAnim {
    match pose {
        Some(pose) => pose.anim,
        None if moving => UnitAnim::Run,
        None => UnitAnim::Idle,
    }
}

pub struct AppearanceViewPlugin;

impl Plugin for AppearanceViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UnitSprites>().add_systems(
            Update,
            (attach_unit_sprites, sync_unit_animation, sync_facing).chain(),
        );
    }
}

#[derive(Resource, Default)]
struct UnitSprites {
    sheets: HashMap<(&'static str, Faction), Sheet>,
}

impl UnitSprites {
    fn get(
        &mut self,
        asset_server: &AssetServer,
        layouts: &mut Assets<TextureAtlasLayout>,
        appearance: &Appearance,
        anim: UnitAnim,
    ) -> &Sheet {
        let set = appearance.look.sheets;
        let file = set.file(anim);
        self.sheets
            .entry((file.path, appearance.colors))
            .or_insert_with(|| {
                Sheet::load(
                    asset_server,
                    layouts,
                    &file.path_for(appearance.colors),
                    UVec2::splat(set.frame),
                    file.frames,
                )
            })
    }
}

fn attach_unit_sprites(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut sprites: ResMut<UnitSprites>,
    mut units: Query<(Entity, &Appearance, &mut Transform), Added<Unit>>,
) {
    for (entity, appearance, mut transform) in &mut units {
        let look = appearance.look;
        let sheet = sprites.get(&asset_server, &mut layouts, appearance, UnitAnim::Idle);
        let mut sprite = sheet.sprite(entity.index_u32() as usize);
        sprite.color = look.tint;
        transform.scale = Vec3::splat(look.scale);
        commands.entity(entity).insert((
            UnitAnim::Idle,
            sprite,
            sheet.animation(ANIMATION_FPS),
            Anchor(look.sheets.anchor),
            YSort,
        ));
    }
}

fn sync_unit_animation(
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut sprites: ResMut<UnitSprites>,
    mut query: Query<
        (
            &Appearance,
            &mut UnitAnim,
            &mut Sprite,
            &mut FrameAnimation,
            Has<Path>,
            Option<&AttackPose>,
        ),
        With<Unit>,
    >,
) {
    for (appearance, mut current, mut sprite, mut animation, moving, pose) in &mut query {
        let wanted = idle_or_run(moving, pose);
        if *current == wanted {
            continue;
        }
        *current = wanted;
        let sheet = sprites.get(&asset_server, &mut layouts, appearance, wanted);
        let flip_x = sprite.flip_x;
        *sprite = sheet.sprite(0);
        sprite.flip_x = flip_x;
        sprite.color = appearance.look.tint;
        *animation = sheet.animation(appearance.look.sheets.file(wanted).fps);
    }
}

pub fn sync_facing(mut query: Query<(&Facing, &mut Sprite), Changed<Facing>>) {
    for (facing, mut sprite) in &mut query {
        sprite.flip_x = facing.left;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attack_pose_wins_over_moving_or_standing() {
        let pose = AttackPose::new(&WARRIOR_SHEETS, Vec2::X);
        assert_eq!(idle_or_run(true, Some(&pose)), pose.anim);
        assert_eq!(idle_or_run(true, None), UnitAnim::Run);
        assert_eq!(idle_or_run(false, None), UnitAnim::Idle);
    }

    #[test]
    fn the_archer_lets_go_on_the_frame_the_arrow_leaves() {
        let shoot = ARCHER_SHEETS.file(UnitAnim::Attack(AimDir::Right));
        let frame = ARCHER_DRAW_SECS * shoot.fps;
        assert!((frame - ARCHER_RELEASE_FRAME as f32).abs() < 1e-3);
        assert!(ARCHER_RELEASE_FRAME < shoot.frames);
    }

    #[test]
    fn aim_picks_nearest_of_five_directions_mirrored_on_x() {
        assert_eq!(aim_dir(Vec2::new(10.0, 0.0)), AimDir::Right);
        assert_eq!(aim_dir(Vec2::new(-10.0, 1.0)), AimDir::Right);
        assert_eq!(aim_dir(Vec2::new(0.0, 10.0)), AimDir::Up);
        assert_eq!(aim_dir(Vec2::new(0.0, -10.0)), AimDir::Down);
        assert_eq!(aim_dir(Vec2::new(10.0, 9.0)), AimDir::UpRight);
        assert_eq!(aim_dir(Vec2::new(-10.0, -9.0)), AimDir::DownRight);
        assert_eq!(aim_dir(Vec2::new(10.0, 30.0)), AimDir::Up);
    }

    #[test]
    fn only_the_lancer_aims_its_attack_animation() {
        let up = Vec2::new(0.0, 10.0);
        assert_eq!(LANCER_SHEETS.attack_anim(up), UnitAnim::Attack(AimDir::Up));
        assert_eq!(
            WARRIOR_SHEETS.attack_anim(up),
            UnitAnim::Attack(AimDir::Right)
        );
    }

    #[test]
    fn unit_sheets_wear_the_colors_and_own_art_ignores_them() {
        assert_eq!(
            LANCER_SHEETS
                .file(UnitAnim::Attack(AimDir::UpRight))
                .path_for(Faction::Purple),
            "tiny_swords/Units/Purple Units/Lancer/Lancer_UpRight_Attack.png"
        );
        assert_eq!(
            sheet("goblins/Idle.png", 4).path_for(Faction::Black),
            "goblins/Idle.png"
        );
    }

    #[test]
    fn every_unit_sheet_exists_in_the_pack() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let anims = [
            UnitAnim::Idle,
            UnitAnim::Run,
            UnitAnim::Guard,
            UnitAnim::Attack(AimDir::Up),
            UnitAnim::Attack(AimDir::UpRight),
            UnitAnim::Attack(AimDir::Right),
            UnitAnim::Attack(AimDir::DownRight),
            UnitAnim::Attack(AimDir::Down),
        ];
        for set in [
            &WARRIOR_SHEETS,
            &LANCER_SHEETS,
            &ARCHER_SHEETS,
            &MONK_SHEETS,
        ] {
            for anim in anims {
                for colors in [Faction::Blue, Faction::Red, Faction::Black] {
                    let path = set.file(anim).path_for(colors);
                    assert!(assets.join(&path).exists(), "{path}");
                }
            }
        }
    }

    #[test]
    fn an_overlay_on_white_is_the_overlay_itself() {
        let blue = Color::srgb(0.62, 0.78, 1.0);
        assert_eq!(overlaid(Color::WHITE, blue), blue);
        let mixed = overlaid(Color::srgb(0.5, 1.0, 0.5), blue).to_srgba();
        assert!((mixed.red - 0.31).abs() < 1e-6);
        assert!((mixed.green - 0.78).abs() < 1e-6);
        assert!((mixed.blue - 0.5).abs() < 1e-6);
    }

    #[test]
    fn the_sprite_is_built_from_the_appearance_alone() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<TextureAtlasLayout>()
            .add_plugins(AppearanceViewPlugin);
        let look = Look {
            sheets: &MONK_SHEETS,
            tint: Color::srgb(1.0, 0.5, 0.5),
            scale: 1.8,
        };
        let colors = Faction::Black;
        let unit = app
            .world_mut()
            .spawn((
                Unit,
                UnitKind::Lancer,
                Faction::Red,
                Appearance { look, colors },
                Transform::from_xyz(3.0, 4.0, 0.0),
            ))
            .id();
        let shown = |app: &App| {
            let sprite = app.world().get::<Sprite>(unit).unwrap();
            let path = sprite.image.path().unwrap().to_string();
            (path, sprite.color)
        };
        app.update();
        let folder = "tiny_swords/Units/Black Units/Monk";
        assert_eq!(shown(&app), (format!("{folder}/Idle.png"), look.tint));
        let transform = app.world().get::<Transform>(unit).unwrap();
        assert_eq!(transform.scale, Vec3::splat(1.8));
        app.world_mut().entity_mut(unit).insert(Path::default());
        app.update();
        assert_eq!(shown(&app), (format!("{folder}/Run.png"), look.tint));
    }
}
