use bevy::prelude::*;

pub struct SpritesPlugin;

impl Plugin for SpritesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (animate_frames, y_sort));
    }
}

#[derive(Clone)]
pub struct Sheet {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub frames: usize,
}

impl Sheet {
    pub fn load(
        asset_server: &AssetServer,
        layouts: &mut Assets<TextureAtlasLayout>,
        path: &str,
        frame_size: UVec2,
        frames: usize,
    ) -> Self {
        let layout = TextureAtlasLayout::from_grid(frame_size, frames as u32, 1, None, None);
        Self {
            image: asset_server.load(path.to_owned()),
            layout: layouts.add(layout),
            frames,
        }
    }

    pub fn sprite(&self, index: usize) -> Sprite {
        Sprite::from_atlas_image(
            self.image.clone(),
            TextureAtlas {
                layout: self.layout.clone(),
                index: index % self.frames.max(1),
            },
        )
    }

    pub fn animation(&self, fps: f32) -> FrameAnimation {
        FrameAnimation::new(self.frames, fps)
    }
}

#[derive(Component)]
pub struct FrameAnimation {
    pub frames: usize,
    pub timer: Timer,
}

impl FrameAnimation {
    pub fn new(frames: usize, fps: f32) -> Self {
        Self {
            frames,
            timer: Timer::from_seconds(1.0 / fps, TimerMode::Repeating),
        }
    }
}

pub fn next_frame(current: usize, steps: usize, frames: usize) -> usize {
    if frames == 0 {
        return 0;
    }
    (current + steps) % frames
}

fn animate_frames(time: Res<Time>, mut query: Query<(&mut FrameAnimation, &mut Sprite)>) {
    for (mut anim, mut sprite) in &mut query {
        anim.timer.tick(time.delta());
        let steps = anim.timer.times_finished_this_tick() as usize;
        if steps == 0 {
            continue;
        }
        let frames = anim.frames;
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = next_frame(atlas.index, steps, frames);
        }
    }
}

#[derive(Component)]
pub struct YSort;

const Y_SORT_BASE_Z: f32 = 10.0;

pub fn y_sort_z(y: f32) -> f32 {
    Y_SORT_BASE_Z - y * 0.001
}

fn y_sort(mut query: Query<&mut Transform, With<YSort>>) {
    for mut transform in &mut query {
        let z = y_sort_z(transform.translation.y);
        if transform.translation.z != z {
            transform.translation.z = z;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_frame_wraps_around() {
        assert_eq!(next_frame(0, 1, 6), 1);
        assert_eq!(next_frame(5, 1, 6), 0);
        assert_eq!(next_frame(4, 5, 6), 3);
    }

    #[test]
    fn next_frame_with_no_frames_is_zero() {
        assert_eq!(next_frame(3, 2, 0), 0);
    }

    #[test]
    fn lower_objects_are_drawn_in_front() {
        assert!(y_sort_z(-100.0) > y_sort_z(100.0));
    }
}
