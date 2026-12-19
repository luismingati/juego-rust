use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

pub struct UiKitPlugin;

impl Plugin for UiKitPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, paint_kit_buttons);
    }
}

pub const INK: Color = Color::srgb(0.23, 0.16, 0.1);
pub const MUTED_INK: Color = Color::srgb(0.45, 0.36, 0.26);
pub const ALERT_INK: Color = Color::srgb(0.64, 0.2, 0.2);
pub const GOOD_INK: Color = Color::srgb(0.17, 0.48, 0.17);
pub const CREAM: Color = Color::srgb(0.98, 0.93, 0.82);
pub const MUTED_CREAM: Color = Color::srgb(0.8, 0.72, 0.6);
pub const WARNING_CREAM: Color = Color::srgb(1.0, 0.72, 0.55);
pub const SHADE: Color = Color::srgba(0.04, 0.05, 0.07, 0.72);
pub const TRACK_COLOR: Color = Color::srgb(0.29, 0.2, 0.13);
pub const HEALTH_COLOR: Color = Color::srgb(0.37, 0.78, 0.32);

const SHADOW_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
const SHADOW_OFFSET: Vec2 = Vec2::new(0.0, 2.0);
const UI_DIR: &str = "ui";
const ICON_DIR: &str = "tiny_swords/UI Elements/UI Elements/Icons";
const AVATAR_DIR: &str = "tiny_swords/UI Elements/UI Elements/Human Avatars";
const BAR_FILL_PATH: &str = "tiny_swords/UI Elements/UI Elements/Bars/BigBar_Fill.png";
const BAR_FILL_RECT: Rect = Rect {
    min: Vec2::new(0.0, 20.0),
    max: Vec2::new(64.0, 44.0),
};
const SLOT_PATH: &str = "tiny_swords/UI Elements/UI Elements/Wood Table/WoodTable_Slots.png";
const SLOT_RECT: Rect = Rect {
    min: Vec2::new(12.0, 11.0),
    max: Vec2::new(180.0, 181.0),
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tint {
    Blue,
    Red,
    Yellow,
    Purple,
    Black,
}

impl Tint {
    fn file_suffix(self) -> &'static str {
        match self {
            Tint::Blue => "blue",
            Tint::Red => "red",
            Tint::Yellow => "yellow",
            Tint::Purple => "purple",
            Tint::Black => "black",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tone {
    Blue,
    Red,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ButtonLook {
    Regular,
    Hover,
    Pressed,
    Disabled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Skin {
    Paper,
    SpecialPaper,
    Banner,
    Wood,
    Ribbon(Tint),
    Sword(Tint),
    BarBase,
    Button(Tone, ButtonLook),
}

#[derive(Clone, Debug, PartialEq)]
pub struct SkinSpec {
    pub path: String,
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub corner_scale: f32,
}

const PANEL_SCALE: f32 = 0.5;
const BUTTON_SCALE: f32 = 0.3;

fn spec(file: &str, borders: [f32; 4], corner_scale: f32) -> SkinSpec {
    let [left, top, right, bottom] = borders;
    SkinSpec {
        path: format!("{UI_DIR}/{file}.png"),
        left,
        top,
        right,
        bottom,
        corner_scale,
    }
}

fn button_file(tone: Tone, look: ButtonLook) -> String {
    let color = match tone {
        Tone::Blue => "blue",
        Tone::Red => "red",
    };
    match look {
        ButtonLook::Regular => format!("button_{color}_regular"),
        ButtonLook::Hover => format!("button_{color}_hover"),
        ButtonLook::Pressed => format!("button_{color}_pressed"),
        ButtonLook::Disabled => "button_disabled".to_owned(),
    }
}

pub fn skin_spec(skin: Skin) -> SkinSpec {
    match skin {
        Skin::Paper => spec("paper", [52.0, 44.0, 52.0, 45.0], PANEL_SCALE),
        Skin::SpecialPaper => spec("special_paper", [55.0, 44.0, 55.0, 43.0], PANEL_SCALE),
        Skin::Banner => spec("banner", [100.0, 68.0, 84.0, 111.0], PANEL_SCALE),
        Skin::Wood => spec("wood_table", [84.0, 85.0, 84.0, 103.0], PANEL_SCALE),
        Skin::Ribbon(tint) => spec(
            &format!("ribbon_{}", tint.file_suffix()),
            [98.0, 0.0, 97.0, 0.0],
            PANEL_SCALE,
        ),
        Skin::Sword(tint) => spec(
            &format!("sword_{}", tint.file_suffix()),
            [105.0, 0.0, 92.0, 0.0],
            PANEL_SCALE,
        ),
        Skin::BarBase => spec("bar_base", [24.0, 0.0, 24.0, 0.0], PANEL_SCALE),
        Skin::Button(tone, ButtonLook::Pressed) => spec(
            &button_file(tone, ButtonLook::Pressed),
            [50.0, 36.0, 50.0, 49.0],
            BUTTON_SCALE,
        ),
        Skin::Button(tone, look) => spec(
            &button_file(tone, look),
            [45.0, 47.0, 45.0, 47.0],
            BUTTON_SCALE,
        ),
    }
}

pub fn button_look(enabled: bool, hovered: bool, pressed: bool) -> ButtonLook {
    match (enabled, pressed, hovered) {
        (false, _, _) => ButtonLook::Disabled,
        (true, true, _) => ButtonLook::Pressed,
        (true, false, true) => ButtonLook::Hover,
        (true, false, false) => ButtonLook::Regular,
    }
}

fn slicer(spec: &SkinSpec) -> NodeImageMode {
    NodeImageMode::Sliced(TextureSlicer {
        border: BorderRect {
            min_inset: Vec2::new(spec.left, spec.top),
            max_inset: Vec2::new(spec.right, spec.bottom),
        },
        center_scale_mode: SliceScaleMode::Stretch,
        sides_scale_mode: SliceScaleMode::Stretch,
        max_corner_scale: spec.corner_scale,
    })
}

pub fn skin_image(asset_server: &AssetServer, skin: Skin) -> ImageNode {
    let spec = skin_spec(skin);
    ImageNode {
        image: asset_server.load(spec.path.clone()),
        image_mode: slicer(&spec),
        visual_box: VisualBox::BorderBox,
        ..default()
    }
}

pub fn skin_image_scaled(asset_server: &AssetServer, skin: Skin, corner_scale: f32) -> ImageNode {
    let mut image = skin_image(asset_server, skin);
    if let NodeImageMode::Sliced(slicer) = &mut image.image_mode {
        slicer.max_corner_scale = corner_scale;
    }
    image
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitButton {
    pub tone: Tone,
    pub enabled: bool,
}

impl KitButton {
    pub fn new(tone: Tone) -> Self {
        Self {
            tone,
            enabled: true,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct ShownLook(Tone, ButtonLook);

pub fn kit_button(asset_server: &AssetServer, tone: Tone) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        KitButton::new(tone),
        ShownLook(tone, ButtonLook::Regular),
        skin_image(asset_server, Skin::Button(tone, ButtonLook::Regular)),
    )
}

pub fn set_button_enabled(button: &mut KitButton, enabled: bool) {
    if button.enabled != enabled {
        button.enabled = enabled;
    }
}

fn paint_kit_buttons(
    asset_server: Res<AssetServer>,
    mut buttons: Query<(
        &KitButton,
        &Hovered,
        Has<Pressed>,
        &mut ShownLook,
        &mut ImageNode,
    )>,
) {
    for (button, hovered, pressed, mut shown, mut image) in &mut buttons {
        let look = button_look(button.enabled, hovered.get(), pressed);
        let wanted = ShownLook(button.tone, look);
        if *shown == wanted {
            continue;
        }
        *shown = wanted;
        let fresh = skin_image(&asset_server, Skin::Button(button.tone, look));
        image.image = fresh.image;
        image.image_mode = fresh.image_mode;
    }
}

pub fn text(content: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(content),
        TextFont::from_font_size(size),
        TextColor(color),
    )
}

pub fn centered_text(content: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        text(content, size, color),
        TextLayout::justify(Justify::Center),
    )
}

pub fn bold_text(content: impl Into<String>, size: f32) -> impl Bundle {
    shadowed_text(content, size, Color::WHITE)
}

pub fn shadowed_text(content: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        text(content, size, color),
        TextShadow {
            offset: SHADOW_OFFSET,
            color: SHADOW_COLOR,
        },
        TextLayout::justify(Justify::Center),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Gold,
    Sword,
    Shield,
    Play,
    Back,
    Close,
    Gear,
    Info,
}

pub fn icon_path(icon: Icon) -> String {
    let index = match icon {
        Icon::Gold => 3,
        Icon::Sword => 5,
        Icon::Shield => 6,
        Icon::Play => 7,
        Icon::Back => 8,
        Icon::Close => 9,
        Icon::Gear => 10,
        Icon::Info => 11,
    };
    format!("{ICON_DIR}/Icon_{index:02}.png")
}

pub fn icon(asset_server: &AssetServer, icon: Icon, size: f32) -> impl Bundle {
    (
        ImageNode::new(asset_server.load(icon_path(icon))),
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

pub fn avatar_path(index: u32) -> String {
    format!("{AVATAR_DIR}/Avatars_{index:02}.png")
}

pub fn slot_image(asset_server: &AssetServer) -> ImageNode {
    ImageNode {
        image: asset_server.load(SLOT_PATH),
        rect: Some(SLOT_RECT),
        image_mode: NodeImageMode::Stretch,
        ..default()
    }
}

pub fn bar_fill_image(asset_server: &AssetServer) -> ImageNode {
    ImageNode {
        image: asset_server.load(BAR_FILL_PATH),
        rect: Some(BAR_FILL_RECT),
        image_mode: NodeImageMode::Stretch,
        ..default()
    }
}

const BAR_IMAGE_HEIGHT: f32 = 51.0;
const BAR_CAP: f32 = 12.0;

pub fn bar_frame(asset_server: &AssetServer, size: Vec2) -> impl Bundle {
    (
        Node {
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            flex_shrink: 0.0,
            ..default()
        },
        skin_image(asset_server, Skin::BarBase),
    )
}

pub fn bar_fill(height: f32, color: Color) -> impl Bundle {
    let cap = BAR_CAP * (height / BAR_IMAGE_HEIGHT).min(PANEL_SCALE);
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(cap),
            top: Val::Percent(30.0),
            bottom: Val::Percent(34.0),
            width: Val::Px(0.0),
            ..default()
        },
        BackgroundColor(color),
    )
}

pub fn fill_width(bar_width: f32, bar_height: f32, fraction: f32) -> f32 {
    let cap = BAR_CAP * (bar_height / BAR_IMAGE_HEIGHT).min(PANEL_SCALE);
    (bar_width - cap * 2.0).max(0.0) * fraction.clamp(0.0, 1.0)
}

const HINT_CORNER_SCALE: f32 = 0.18;

pub fn hint_plate(asset_server: &AssetServer) -> impl Bundle {
    (
        Node {
            padding: UiRect::new(Val::Px(12.0), Val::Px(12.0), Val::Px(5.0), Val::Px(7.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        skin_image_scaled(asset_server, Skin::Paper, HINT_CORNER_SCALE),
    )
}

pub fn full_screen_shade() -> Node {
    Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        right: Val::Px(0.0),
        top: Val::Px(0.0),
        bottom: Val::Px(0.0),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

pub fn set_display(node: &mut Node, visible: bool) {
    let wanted = if visible {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != wanted {
        node.display = wanted;
    }
}

pub fn set_text(text: &mut Text, wanted: impl Into<String>) {
    let wanted = wanted.into();
    if text.0 != wanted {
        text.0 = wanted;
    }
}

pub fn set_width(node: &mut Node, wanted: Val) {
    if node.width != wanted {
        node.width = wanted;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const ALL_TINTS: [Tint; 5] = [
        Tint::Blue,
        Tint::Red,
        Tint::Yellow,
        Tint::Purple,
        Tint::Black,
    ];
    const ALL_LOOKS: [ButtonLook; 4] = [
        ButtonLook::Regular,
        ButtonLook::Hover,
        ButtonLook::Pressed,
        ButtonLook::Disabled,
    ];

    fn all_skins() -> Vec<Skin> {
        let mut skins = vec![
            Skin::Paper,
            Skin::SpecialPaper,
            Skin::Banner,
            Skin::Wood,
            Skin::BarBase,
        ];
        for tint in ALL_TINTS {
            skins.push(Skin::Ribbon(tint));
            skins.push(Skin::Sword(tint));
        }
        for tone in [Tone::Blue, Tone::Red] {
            for look in ALL_LOOKS {
                skins.push(Skin::Button(tone, look));
            }
        }
        skins
    }

    fn asset(path: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(path)
    }

    #[test]
    fn every_skin_points_to_an_image_whose_slices_fit() {
        for skin in all_skins() {
            let spec = skin_spec(skin);
            let path = asset(&spec.path);
            let bytes = std::fs::read(&path).unwrap_or_else(|_| panic!("{skin:?} sem imagem"));
            let image = image_size(&bytes);
            assert!(spec.left + spec.right < image.x, "{skin:?} largura");
            assert!(spec.top + spec.bottom < image.y, "{skin:?} altura");
        }
    }

    fn image_size(png: &[u8]) -> Vec2 {
        let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
        let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
        Vec2::new(width as f32, height as f32)
    }

    #[test]
    fn icons_and_avatars_exist_in_the_pack() {
        for icon in [Icon::Gold, Icon::Sword, Icon::Gear, Icon::Info] {
            assert!(asset(&icon_path(icon)).exists(), "{icon:?}");
        }
        for index in 1..=25 {
            assert!(asset(&avatar_path(index)).exists(), "avatar {index}");
        }
        assert!(asset(SLOT_PATH).exists());
        assert!(asset(BAR_FILL_PATH).exists());
    }

    #[test]
    fn bar_fill_stays_inside_the_frame_caps() {
        assert_eq!(fill_width(112.0, 51.0, 1.0), 112.0 - 12.0);
        assert_eq!(fill_width(112.0, 51.0, 0.5), (112.0 - 12.0) / 2.0);
        assert_eq!(fill_width(100.0, 20.0, 2.0), fill_width(100.0, 20.0, 1.0));
        assert_eq!(fill_width(100.0, 20.0, -1.0), 0.0);
    }

    #[test]
    fn disabled_wins_over_press_and_press_over_hover() {
        assert_eq!(button_look(false, true, true), ButtonLook::Disabled);
        assert_eq!(button_look(true, true, true), ButtonLook::Pressed);
        assert_eq!(button_look(true, true, false), ButtonLook::Hover);
        assert_eq!(button_look(true, false, false), ButtonLook::Regular);
    }
}
