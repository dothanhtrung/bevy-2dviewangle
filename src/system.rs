use crate::component::{
    ActorSpriteSheets,
    Angle,
    AngleSpriteSheets,
    LastFrame,
    NextFrame,
    Notification,
    SpriteSheet,
    View2dActor,
    ViewChanged,
    get_act_id,
};
use bevy::asset::Assets;
use bevy::ecs::observer::On;
use bevy::image::TextureAtlas;
use bevy::platform::collections::HashMap;
use bevy::prelude::{
    Commands,
    Entity,
    Query,
    Res,
    Sprite,
    TextureAtlasLayout,
    Time,
};

/// Check on `ViewChanged` event and change to corresponding spritesheet.
/// If spritesheet for an angle does not exist, it will try to flip the spritesheet of the opposite angle.
/// If the opposite is not available, spritesheet will not change.
pub(crate) fn on_view_changed(
    trigger: On<ViewChanged>,
    mut sprites: Query<(&View2dActor, &mut Sprite)>,
    animation2d: Res<ActorSpriteSheets>,
) {
    if let Ok((view, mut sprite)) = sprites.get_mut(trigger.entity) {
        let Some((viewsprite, is_flipped)) = find_in_actor(&animation2d, view.actor, view.action, view.angle) else {
            return;
        };

        sprite.flip_x = is_flipped;
        if let Some(sprite_image) = viewsprite.image.as_ref() {
            sprite.image = sprite_image.clone();
            if let Some(atlas) = &mut sprite.texture_atlas {
                if let Some(view_atlas) = &viewsprite.layout {
                    atlas.layout = view_atlas.clone();
                }
            } else if let Some(next_layout) = viewsprite.layout.clone() {
                sprite.texture_atlas = Some(TextureAtlas {
                    layout: next_layout,
                    index: 0,
                });
            }
        }
    }
}

pub(crate) fn animated_timer(time: Res<Time>, mut query: Query<(&mut View2dActor, Entity)>, mut commands: Commands) {
    for (mut actor, entity) in &mut query {
        if let Some(ref mut animation_timer) = actor.animation_timer {
            animation_timer.tick(time.delta());
            if animation_timer.just_finished() {
                commands.trigger(NextFrame { entity });
            }
        }
    }
}

pub(crate) fn animating(
    trigger: On<NextFrame>,
    mut commands: Commands,
    atlases: Res<Assets<TextureAtlasLayout>>,
    mut query: Query<(&mut View2dActor, &mut Sprite)>,
) {
    if let Ok((mut actor, mut sprite)) = query.get_mut(trigger.entity)
        && let Some(atlas) = &mut sprite.texture_atlas
        && let Some(layout) = atlases.get(&atlas.layout)
    {
        for notify in &actor.notify {
            match *notify {
                Notification::LastFrame => {
                    if atlas.index == layout.textures.len() - 1 {
                        commands.trigger(LastFrame { entity: trigger.entity });
                    }
                }
            }
        }

        if atlas.index == layout.textures.len() - 1
            && let Some(next_action) = actor.next_action.first()
        {
            actor.action = *next_action;
            commands.trigger(ViewChanged { entity: trigger.entity });
            actor.next_action.remove(0);
        }

        atlas.index = (atlas.index + 1) % layout.textures.len();
    }
}

fn get_opposite_view(texture: &AngleSpriteSheets, direction: Angle) -> Option<&SpriteSheet> {
    match direction {
        Angle::Left => texture.get(&Angle::Right),
        Angle::Right => texture.get(&Angle::Left),
        Angle::FrontLeft => texture.get(&Angle::FrontRight),
        Angle::FrontRight => texture.get(&Angle::FrontLeft),
        Angle::BackLeft => texture.get(&Angle::BackRight),
        Angle::BackRight => texture.get(&Angle::BackLeft),
        _ => None,
    }
}

/// Return spritesheet and is_flipped or not
fn find_in_angle(angles: &AngleSpriteSheets, angle: Angle) -> Option<(&SpriteSheet, bool)> {
    if let Some(spritesheet) = angles.get(&angle) {
        Some((spritesheet, false))
    } else if let Some(spritesheet) = get_opposite_view(angles, angle) {
        Some((spritesheet, true))
    } else if let Some(spritesheet) = angles.get(&Angle::Any) {
        Some((spritesheet, false))
    } else {
        None
    }
}

fn find_in_action(
    actions: &HashMap<u64, AngleSpriteSheets>,
    action: u64,
    angle: Angle,
) -> Option<(&SpriteSheet, bool)> {
    let angles = if let Some(angles) = actions.get(&action) { angles } else { actions.get(&get_act_id("any"))? };
    find_in_angle(angles, angle)
}

fn find_in_actor(actors: &ActorSpriteSheets, actor: u64, action: u64, angle: Angle) -> Option<(&SpriteSheet, bool)> {
    let actions = if let Some(actions) = actors.get(&actor) { actions } else { actors.get(&get_act_id("any"))? };
    find_in_action(actions, action, angle)
}
