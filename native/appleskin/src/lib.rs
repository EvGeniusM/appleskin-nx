//! AppleSkin: the saturation behind the hunger bar, and what a food item restores.
//! Wasm mod for the Horizon SDK (api 0.2).
mod logic;

use logic::{
    SATURATION, cell_color, icon_origin, parse_food, saturation_frame_at, saturation_icons,
    tooltip_lines,
};
use mod_api::{
    ClientHost, ComponentId, DrawContext, GuiLayerPostEvent, Hand, Hooks, ItemResource,
    ItemTooltipEvent, PlayerRef, Registrar, RegistrationContext, RenderFramePreEvent, SettingSpec,
    Tag, Text,
};

use std::sync::atomic::{AtomicU32, Ordering};

const PULSE_PERIOD_US: u32 = 1_200_000;

#[derive(Default)]
struct Mod {
    pulse_us: AtomicU32,
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let _ = r.register_setting(SettingSpec::toggle(
            "enable_mod",
            "appleskin_hzn.setting.enable",
            true,
        ));
        let _ = r.register_setting(SettingSpec::toggle(
            "show_saturation",
            "appleskin_hzn.setting.saturation",
            true,
        ));
        let _ = r.register_setting(SettingSpec::toggle(
            "show_preview",
            "appleskin_hzn.setting.preview",
            true,
        ));
        let _ = r.register_setting(SettingSpec::toggle(
            "show_tooltip",
            "appleskin_hzn.setting.tooltip",
            true,
        ));
    }

    fn render_frame_pre(&self, _: &mut dyn ClientHost, event: &mut RenderFramePreEvent) {
        let elapsed_us = (event.elapsed.as_micros() % u128::from(PULSE_PERIOD_US)) as u32;
        let phase = self.pulse_us.load(Ordering::Relaxed);
        self.pulse_us
            .store((phase + elapsed_us) % PULSE_PERIOD_US, Ordering::Relaxed);
    }

    fn gui_layer_post(&self, host: &dyn ClientHost, event: &mut GuiLayerPostEvent<'_>) {
        // Draw beside the vanilla food row, before screens are composited or blurred.
        if event.layer != "minecraft:player_health"
            || !host.setting_bool("enable_mod").unwrap_or(true)
        {
            return;
        }
        // The hunger bar is drawn for a survival player only.
        let Some(player) = host.local_player() else {
            return;
        };
        if player.is_creative(host).unwrap_or(false) || player.is_spectator(host).unwrap_or(false) {
            return;
        }
        let Some(food) = player.food(host) else {
            return;
        };
        let show_saturation = host.setting_bool("show_saturation").unwrap_or(true);
        let [width, height] = event.draw.size();
        if host.setting_bool("show_preview").unwrap_or(true)
            && let Some((level, saturation)) =
                held_food_preview(host, player, food.level, food.saturation)
        {
            let phase = self.pulse_us.load(Ordering::Relaxed) as f32 / PULSE_PERIOD_US as f32;
            let alpha = (128.0 + 72.0 * (phase * std::f32::consts::TAU).sin()).round() as u32;
            let preview_alpha = alpha << 24;
            for index in 0..10 {
                let before = (food.level - index as i32 * 2).clamp(0, 2);
                let after = (level - index as i32 * 2).clamp(0, 2);
                if after > before {
                    let sprite = if after == 1 {
                        "gui/sprites/hud/food_half"
                    } else {
                        "gui/sprites/hud/food_full"
                    };
                    let [x, y] = icon_origin(width, height, index);
                    event.draw.sprite(
                        sprite,
                        [0.0, 0.0, 9.0, 9.0],
                        [x, y, 9.0, 9.0],
                        Some(preview_alpha | 0x00FFFFFF),
                    );
                }
            }
            if show_saturation {
                for (index, frame) in saturation_icons(saturation) {
                    if saturation_frame_at(food.saturation, index) != Some(frame) {
                        let origin = icon_origin(width, height, index);
                        draw_saturation_icon(event.draw, origin, frame, preview_alpha);
                    }
                }
            }
        }
        if show_saturation {
            for (index, frame) in saturation_icons(food.saturation) {
                let origin = icon_origin(width, height, index);
                draw_saturation_icon(event.draw, origin, frame, 0xFF000000);
            }
        }
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        if !host.setting_bool("enable_mod").unwrap_or(true)
            || !host.setting_bool("show_tooltip").unwrap_or(true)
        {
            return;
        }
        // Read the *effective* component of the actual stack, not the item's
        // prototype default: a stack can override or remove `minecraft:food`,
        // and that is the value the player is actually looking at.
        let Some(food_id) = ComponentId::new("minecraft:food") else {
            return;
        };
        let resource = ItemResource::of(event.stack);
        let Some(tag) = resource.value(host, &food_id) else {
            return;
        };
        let Some(value) = parse_food(&tag) else {
            return;
        };
        for (key, argument, rgb) in tooltip_lines(value) {
            let mut text = Text::translate(key, vec![Text::literal(argument)]);
            text.style.color = Some(format!("#{:06X}", rgb & 0x00FF_FFFF));
            // Trailing u32 is RGBA: a bare 0xRRGGBB has alpha 0 and hides the
            // line. u32::MAX keeps the colour set on the Text above.
            event.lines.push((text, u32::MAX));
        }
    }
}

fn held_food_preview(
    host: &dyn ClientHost,
    player: PlayerRef,
    level: i32,
    saturation: f32,
) -> Option<(i32, f32)> {
    let living = host.living(player.entity())?;
    let food = ComponentId::new("minecraft:food")?;
    let consumable = ComponentId::new("minecraft:consumable")?;
    let stack = living.hand_item(host, Hand::Main)?;
    let resource = ItemResource::of(&stack);
    let tag = resource.value(host, &food)?;
    let value = parse_food(&tag)?;
    let always = match tag.get("can_always_eat") {
        Some(Tag::Byte(value)) => *value != 0,
        Some(Tag::Short(value)) => *value != 0,
        Some(Tag::Int(value)) => *value != 0,
        _ => false,
    };
    let after = value.after_eating(level, saturation, always)?;
    resource.value(host, &consumable)?;
    Some(after)
}

fn draw_saturation_icon(draw: &mut dyn DrawContext, [x, y]: [f32; 2], frame: usize, alpha: u32) {
    for (row, line) in SATURATION[frame].iter().enumerate() {
        for (col, ch) in line.bytes().enumerate() {
            if let Some(color) = cell_color(ch) {
                let argb = alpha | (color & 0x00FFFFFF);
                draw.fill([x + col as f32, y + row as f32, 1.0, 1.0], argb);
            }
        }
    }
}
