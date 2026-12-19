//! Game-side glue for Gateways to Eternity: the open gateways, the world reads the
//! state machine needs, and the effects it asks for.
//!
//! [`crate::runtime`] is the pure truth (the wave state machine, the carried table,
//! the spawn placement); this module is the only place that reads the game and
//! writes it back. The retired `.hnmod` kept the same split (`support.rs` plus one
//! per-hook helper); the migration's mapping is in `notes.md` under
//! `## Migration to the SDK format`.
//!
//! Upstream keeps each gateway in a `NormalGatewayEntity` that ticks itself. An SDK
//! mod cannot give a content entity type a tick body, so an open gateway is a record
//! here ([`Live`]), driven once per level tick from `level_tick_post` and started by
//! the pearl's item Part (`use_on`) or by `/gateways open`. The record is saved with
//! the world (`world_saved` and world close write it through
//! `ServerHost::world_data_files`; the first tick of a new world's epoch reads it
//! back and re-resolves its wave mobs by UUID, as upstream re-resolves its
//! `unresolvedWaveEntities`).

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::{
    ActiveEffect, AttributeModifier, AttributeOperation, Billboard, BossBarColor, BossBarOverlay,
    ClientHost, Command, CommandArgument, CommandArgumentValue, Compound, ConfigPath, EntityUuid,
    ExplosionInteraction, ExplosionSettings, Flow, Host, HostSide, HostTransaction, Identifier,
    InteractionResult, ItemPart, ItemPlace, ItemResource, ItemStack, LevelRef, LevelTickPostEvent,
    ModifierLifetime, PermissionLevel, Registrar, RemovalReason, RunModCommandEvent, ServerHost,
    Tag, Text, TextAlignment, TooltipEvent, Transformation, UseOnEvent, WorldEpoch,
    WorldLifecycleEvent, WorldPhase,
};

use crate::runtime::{self, Effect, GATEWAY_KEY, Gate, Probe, Rng, TickView, XorShift};

/// The pearl item (`GatewayObjects.GATE_PEARL`); the Part is attached to it alone.
pub const PEARL: &str = "gateways:gate_pearl";

/// The per-save file the open gateways are written to (in the save's
/// `horizon-mod-data/gateways/` folder, through `world_data_files`).
pub const SAVE_FILE: &str = "gateways.txt";

/// The component the pearl's recipe writes, and the key inside it that names the
/// gateway (upstream's `gateways:gateway` data component).
pub const CUSTOM_DATA: &str = "minecraft:custom_data";

/// The pearl's item model property (`Gateways.loc("size")` in upstream's
/// `GatewaysClient`): the gateway's `Size`, answered per stack by [`pearl_model`]
/// and declared once at client start in `register_select_item_model_property`.
pub const SIZE_PROPERTY: &str = "gateways:size";

/// The pearl's tint source (`Gateways.loc("gateway_color")` in upstream's
/// `GatewaysClient`), declared once at client start in
/// `register_item_tint_sources` and answered per stack by [`pearl_tint`]; the
/// carried item definition names it in each model's `tints`.
pub const COLOR_SOURCE: &str = "gateways:gateway_color";

/// The key a wave mob's name is written under, as `/summon` takes it.
pub const CUSTOM_NAME: &str = "CustomName";

/// A dropped reward waits this long before it may be picked up (`Wave`'s rewards are
/// ordinary item entities; upstream leaves the default 10-tick pickup delay).
pub const PICKUP_DELAY: u32 = 10;

/// The marker tag a gateway's display entity carries, so a display a previous
/// session saved with the world is found and replaced instead of stacking a
/// second portal on the same gateway after a reload.
pub const DISPLAY_TAG: &str = "gateways_gateway";

/// The vanilla display kind the visible gateway is (`DisplayKind::Block`): the
/// pin's display route, since a content entity cannot have upstream's renderer.
pub const DISPLAY_KIND: &str = "minecraft:block_display";

/// The block the display shows: the nether portal's thin plane model reads as
/// the gateway's portal surface (the custom gateway renderer is a gap).
pub const PORTAL_BLOCK: &str = "minecraft:nether_portal";

/// The custom boss bar an open gateway shows (upstream's per-entity
/// `ServerBossEvent`; a custom boss event is keyed by id, so every gateway
/// shares this one). `/bossbar list` renders only the bar's name, so the name
/// carries the id.
pub const BOSS_BAR: &str = "gateways:gateway";

/// The vanilla display kind a NAME_PLATE gateway's name is drawn with: the
/// pin's text display (upstream draws the plate in world; a content entity
/// cannot have a renderer, so the record shows a display entity instead).
pub const NAME_PLATE_KIND: &str = "minecraft:text_display";

/// The marker tag a gateway's name plate carries, so a plate a previous
/// session saved with the world is found and replaced instead of stacking a
/// second one after a reload.
pub const NAME_PLATE_TAG: &str = "gateways_name_plate";

/// The marker tag of the plate's second line, the wave status upstream draws
/// under the title (`GatewayRenderer.extractBossBarState` fills it for both
/// kinds).
pub const NAME_PLATE_STATUS_TAG: &str = "gateways_name_plate_status";

/// The marker tag of the plate's top progress bar, the wave bar
/// (`GatewayRenderer.submitInWorldBossBar` draws two).
pub const NAME_PLATE_TOP_BAR_TAG: &str = "gateways_name_plate_bar_top";

/// The marker tag of the plate's bottom progress bar, the timer bar.
pub const NAME_PLATE_BOTTOM_BAR_TAG: &str = "gateways_name_plate_bar_bottom";

/// The glyph row a plate bar is drawn from: one full block per column. The
/// bar's filled width is this row scaled along x, so the row is always drawn
/// at full length and the fraction lives in the display's transformation.
pub const PLATE_BAR_TEXT: &str = "████████████████████";

/// Half the bar's drawn width in blocks: the row starts at the bar's left
/// edge, so a shrinking bar keeps its left end fixed as upstream's filled
/// sprite does (`submitSpriteQuad` draws from `x` to `x + width * fraction`).
pub const PLATE_BAR_HALF_WIDTH: f64 = 1.5;

/// `/gateways open <x> <y> <z> <type>` — upstream's `/open_gateway <pos> <type>`
/// (`command/GatewayCommand.java`) at its `GAMEMASTERS` level. The gateway is a resource
/// location (`id`): Brigadier's `word` rejects the `:` of a namespaced id, so a `word` here
/// refused every id at the dispatcher and the command could never open anything.
pub const OPEN_USAGE: &str = "gateways open <x:number> <y:number> <z:number> <gateway:id>";

/// `/gateways list`.
pub const LIST_USAGE: &str = "gateways list";

/// What a `/gateways` line asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub {
    /// `/gateways list`
    List,
    /// `/gateways open <x> <y> <z> <gateway>`
    Open,
}

/// The line an unrecognised subcommand answers with (`GatewayCommand`'s usage).
pub const USAGE_LINE: &str = "Usage: /gateways open <x> <y> <z> <type> | /gateways list";

/// The line a command below the usages' level answers with.
pub const PERMISSION_LINE: &str = "You do not have permission to open a Gateway";

/// The line for a dimension this server has not loaded (the 0.1.0 read the game's
/// current dimension and could not meet this case).
pub const NO_LEVEL_LINE: &str = "This Gateway cannot open in that dimension";

/// Why a pearl or `/gateways open` did not open a gateway.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenError {
    /// Another gateway already occupies the box (`GatePearlItem.useOn`'s spacing
    /// check).
    Spacing,
    /// The gateway's box does not fit (`error.gateways.no_space`).
    NoSpace,
}

// ---------------------------------------------------------------------------
// The open gateways
// ---------------------------------------------------------------------------

/// An open gateway and the randomness its spawn placement draws from.
struct Live {
    /// The open of the world this gateway belongs to (`LevelRef::epoch`). A gate's tracked
    /// mobs are raw entity ids, and an id is only meaningful inside the world it was read
    /// from: after a save switch in the same process the same number names another world's
    /// entity, so a gate never outlives (or leaks into) the world it was opened in.
    world: WorldEpoch,
    gate: Gate,
    rng: XorShift,
    /// Wave-mob UUIDs restored from a save whose entities have not resolved
    /// yet (upstream's `unresolvedWaveEntities`): retried every tick of the
    /// gate's dimension, because an unloaded chunk's mob is `None` today and
    /// loaded tomorrow.
    pending: Vec<u128>,
    /// `(entity id, UUID)` for each tracked wave mob, captured when the mob
    /// spawns or resolves — in a level tick, where the entity reads work. At
    /// save time there is no level in place, so the UUIDs a snapshot carries
    /// (`wave_entities` upstream) must already be recorded here.
    mob_uuids: Vec<(u32, u128)>,
    /// The block display that makes the gateway visible (upstream's gateway
    /// renderer): spawned at the gateway's centre on open or restore and
    /// removed when the gateway closes. `None` until the gate's dimension
    /// ticks, because a spawn needs the level in place.
    display: Option<u32>,
    /// The text display that names a NAME_PLATE gateway (upstream's in-world
    /// boss plate): spawned above the gate on open or restore and removed
    /// when the gateway closes. `None` for a bar gateway, and until the
    /// gate's dimension ticks.
    name_plate: Option<u32>,
    /// The plate's second line, the wave status (upstream draws it under the
    /// title): kept in step with the record every tick, removed with the plate.
    name_plate_status: Option<u32>,
    /// The plate's top progress bar, the wave bar (upstream's top sprite bar):
    /// its width is the display's x scale, refreshed from the record.
    name_plate_bar_top: Option<u32>,
    /// The plate's bottom progress bar, the timer bar.
    name_plate_bar_bottom: Option<u32>,
}

/// One temporary loot entity (`Reward.EntityLootReward`): summoned to be
/// hurt-killed for its drops, credited to `summoner`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TempLoot {
    id: u32,
    summoner: u128,
    attempts: u32,
}

/// How many tick hurts a temp gets before it is discarded instead (upstream
/// discards its temp entity after the rolls either way).
const MAX_TEMP_ATTEMPTS: u32 = 200;

/// The loot temps still dying, process-wide rather than per gate: a gate
/// that completes closes the same tick its completion loot spawns, and its
/// temps a refused first hurt left alive would otherwise leak standing at
/// the gateway forever (measured in game).
fn temp_loot() -> MutexGuard<'static, Vec<TempLoot>> {
    static TEMPS: Mutex<Vec<TempLoot>> = Mutex::new(Vec::new());
    TEMPS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Partition the temps after one tick of hurts: still-alive ones under the
/// attempt cap are kept for the next tick, expired ones are returned for
/// discarding, and dead ones (their drops have fallen) drop out.
fn temps_step(temps: Vec<TempLoot>, alive: impl Fn(u32) -> bool) -> (Vec<TempLoot>, Vec<u32>) {
    let mut kept = Vec::new();
    let mut discard = Vec::new();
    for mut temp in temps {
        if !alive(temp.id) {
            continue;
        }
        temp.attempts += 1;
        if temp.attempts >= MAX_TEMP_ATTEMPTS {
            discard.push(temp.id);
        } else {
            kept.push(temp);
        }
    }
    (kept, discard)
}

/// The gateways open in this process. `Hooks` is `Send + Sync` and the record is
/// process-wide, so the list is a `Mutex`: a `RefCell` would not compile. A poisoned
/// lock is recovered rather than re-raised — the world has already seen the panic
/// that poisoned it, and aborting the game's tick is worse than carrying on with
/// the records that are still there.
fn live() -> MutexGuard<'static, Vec<Live>> {
    static LIVE: Mutex<Vec<Live>> = Mutex::new(Vec::new());
    LIVE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The open gateways a tick of `world`'s `dimension` may act on: the world's epoch first,
/// then the dimension name. A gate of another world is never selected, however its
/// dimension is called.
fn open_in<'a>(
    live: &'a [Live],
    world: WorldEpoch,
    dimension: &'a str,
) -> impl Iterator<Item = &'a Live> + 'a {
    live.iter()
        .filter(move |open| open.world == world && open.gate.dimension() == dimension)
}

/// Drop every open gateway and answer how many went: the world closed, so no handle it
/// handed out may be resolved in the next world's epoch.
fn close_all(live: &mut Vec<Live>) -> usize {
    let dropped = live.len();
    live.clear();
    dropped
}

// ---------------------------------------------------------------------------
// The visible gateway: a block display driven from the record
// ---------------------------------------------------------------------------

/// The summon compound of a gateway's display: the marker tag alone. The block
/// state and the transform are set through the typed display handle, not NBT.
pub fn display_nbt() -> Compound {
    let mut nbt = Compound::new();
    nbt.insert(
        "Tags".into(),
        Tag::List(vec![Tag::String(DISPLAY_TAG.into())]),
    );
    nbt
}

/// The centre of a gateway's box: `pos` is its bottom centre
/// ([`crate::runtime::bounds`]), so the display plane is lifted by half the height.
pub fn portal_center(pos: [f64; 3], size: runtime::Size) -> [f64; 3] {
    let (_, height) = size.dims();
    [pos[0], pos[1] + height / 2.0, pos[2]]
}

/// The display's transform: the gateway's own size, one block deep, shifted by
/// half so the block model (drawn from the display's position outward) is
/// centred on the gateway's box; no rotation (`Transformation::IDENTITY`
/// otherwise).
pub fn portal_transform(size: runtime::Size) -> Transformation {
    Transformation {
        translation: size.display_translation(),
        scale: size.display_scale(),
        ..Transformation::IDENTITY
    }
}

/// Make one gateway visible: a block display at its centre, showing the portal
/// plane at the gateway's scale. Adopted while it is still there; otherwise a
/// display a previous session saved at this gate is removed and a fresh one
/// spawned, so a reload shows one portal, never a stack.
fn ensure_display(host: &mut dyn ServerHost, level: LevelRef, dimension: &str, open: &mut Live) {
    if let Some(id) = open.display {
        if host
            .entity(id)
            .is_some_and(|entity| host.display(entity).is_some())
        {
            return;
        }
        open.display = None;
    }
    let size = open.gate.def().size;
    let centre = portal_center(open.gate.pos(), size);
    remove_stale_display(host, level, centre);
    let Some(id) = host.summon(dimension, DISPLAY_KIND, centre, display_nbt()) else {
        return;
    };
    if let Some(entity) = host.entity(id)
        && let Some(display) = host.display(entity)
    {
        if let Some(state) = host.block_state_id(PORTAL_BLOCK) {
            display.set_block_state(host, state);
        }
        display.set_transformation(host, portal_transform(size));
        // The portal glows on its own: no light in the gateway's box is needed.
        display.set_brightness(host, Some((15, 15)));
    }
    open.display = Some(id);
}

/// Remove a display a previous session saved at this gateway: the same marker
/// tag at the same centre. Display entities persist with the world, so without
/// this a reload would leave the saved portal beside the restored record's.
fn remove_stale_display(host: &mut dyn ServerHost, level: LevelRef, centre: [f64; 3]) {
    let min = [centre[0] - 8.0, centre[1] - 8.0, centre[2] - 8.0];
    let max = [centre[0] + 8.0, centre[1] + 8.0, centre[2] + 8.0];
    let Some(entities) = level.entities_in(host, min, max) else {
        return;
    };
    for entity in entities {
        let marked = entity
            .tags(host)
            .is_some_and(|tags| tags.iter().any(|tag| tag == DISPLAY_TAG));
        let at_gate = entity
            .position(host)
            .is_some_and(|at| distance_sq(at, centre) < 0.25);
        if marked && at_gate && host.display(entity).is_some() {
            entity.remove(host, RemovalReason::Discarded);
        }
    }
}

/// Remove an open gateway's display: the gateway closed (completed, failed), so
/// its visual goes with it.
fn remove_display(host: &mut dyn ServerHost, open: &mut Live) {
    if let Some(id) = open.display.take()
        && let Some(entity) = host.entity(id)
    {
        entity.remove(host, RemovalReason::Discarded);
    }
}

// ---------------------------------------------------------------------------
// The name plate: a text display for a NAME_PLATE gateway
// ---------------------------------------------------------------------------

/// The summon compound of a gateway's name plate title: the marker tag alone.
/// The text is set through the typed display handle, not NBT.
pub fn name_plate_nbt() -> Compound {
    plate_nbt(NAME_PLATE_TAG)
}

/// The summon compound of the plate's status line.
pub fn name_plate_status_nbt() -> Compound {
    plate_nbt(NAME_PLATE_STATUS_TAG)
}

fn plate_nbt(marker: &str) -> Compound {
    let mut nbt = Compound::new();
    nbt.insert("Tags".into(), Tag::List(vec![Tag::String(marker.into())]));
    nbt
}

/// Where a gateway's name plate sits: one block above the top of its box, as
/// upstream's renderer lifts its plate by `bbHeight + 1` from the entity's feet
/// (`pos` is the box's bottom centre).
pub fn name_plate_pos(pos: [f64; 3], size: runtime::Size) -> [f64; 3] {
    let (_, height) = size.dims();
    [pos[0], pos[1] + height + 1.0, pos[2]]
}

/// One font line in world units: the vanilla line height (9 px) at a text
/// display's 0.025 scale is 0.225, drawn a hair apart at a quarter block.
const NAME_PLATE_LINE_STEP: f64 = 0.25;

/// Where the plate's status line sits: one line under the title.
pub fn name_plate_status_pos(pos: [f64; 3], size: runtime::Size) -> [f64; 3] {
    let title = name_plate_pos(pos, size);
    [title[0], title[1] - NAME_PLATE_LINE_STEP, title[2]]
}

/// The plate's title: upstream's custom name, the definition id as a
/// translation key (`GatewayEntity`'s `id.replace(':', '.')`), which the
/// carried `en_us.json` resolves ("Endless Blaze Gateway").
pub fn name_plate_text(key: &str) -> Text {
    Text::translate(key.to_string(), Vec::new())
}

/// The plate's status line: the record's rendered `boss.gateways.*` text
/// (already English, so a literal, not a translation key).
pub fn name_plate_status_text(status: &str) -> Text {
    Text::literal(status)
}

/// The summon compound of the plate's top progress bar.
pub fn name_plate_top_bar_nbt() -> Compound {
    plate_nbt(NAME_PLATE_TOP_BAR_TAG)
}

/// The summon compound of the plate's bottom progress bar.
pub fn name_plate_bottom_bar_nbt() -> Compound {
    plate_nbt(NAME_PLATE_BOTTOM_BAR_TAG)
}

/// Where a plate bar sits: `line` font lines under the title (the status line
/// takes the first, so the top bar is line 2), starting at the bar's left edge
/// so only its right end moves as the fraction shrinks.
pub fn name_plate_bar_pos(pos: [f64; 3], size: runtime::Size, line: usize) -> [f64; 3] {
    let title = name_plate_pos(pos, size);
    [
        title[0] - PLATE_BAR_HALF_WIDTH,
        title[1] - NAME_PLATE_LINE_STEP * (2.0 + line as f64),
        title[2],
    ]
}

/// A bar's transformation: the glyph row scaled along x by its fraction, so
/// the drawn width is the bar's (`submitSpriteQuad`'s `drawWidth = width *
/// widthFraction`). A fraction outside 0..=1 is clamped as upstream's
/// `Mth.clamp` is.
pub fn bar_transform(fraction: f32) -> Transformation {
    Transformation {
        scale: [fraction.clamp(0.0, 1.0), 1.0, 1.0],
        ..Transformation::IDENTITY
    }
}

/// Make a NAME_PLATE gateway's plate visible above it: the title, the status
/// line and the two progress bars, each adopted while it is still there,
/// otherwise a display a previous session saved at this gate is removed and a
/// fresh one spawned. Bar gateways have no plate.
fn ensure_name_plate(host: &mut dyn ServerHost, level: LevelRef, dimension: &str, open: &mut Live) {
    let Some(key) = open.gate.name_plate() else {
        return;
    };
    let status = open.gate.boss_status().unwrap_or_default();
    let size = open.gate.def().size;
    let pos = name_plate_pos(open.gate.pos(), size);
    ensure_plate(
        host,
        level,
        dimension,
        &mut open.name_plate,
        PlateLine {
            marker: NAME_PLATE_TAG,
            pos,
            background: 0,
        },
        name_plate_text(&key),
    );
    ensure_plate(
        host,
        level,
        dimension,
        &mut open.name_plate_status,
        PlateLine {
            marker: NAME_PLATE_STATUS_TAG,
            pos: [pos[0], pos[1] - NAME_PLATE_LINE_STEP, pos[2]],
            background: 0,
        },
        name_plate_status_text(&status),
    );
    if let Some(bars) = open.gate.plate_bars() {
        let background = open.gate.def().bar_background();
        ensure_bar(
            host,
            level,
            dimension,
            &mut open.name_plate_bar_top,
            PlateLine {
                marker: NAME_PLATE_TOP_BAR_TAG,
                pos: name_plate_bar_pos(open.gate.pos(), size, 0),
                background,
            },
            bars.top.fraction(),
        );
        ensure_bar(
            host,
            level,
            dimension,
            &mut open.name_plate_bar_bottom,
            PlateLine {
                marker: NAME_PLATE_BOTTOM_BAR_TAG,
                pos: name_plate_bar_pos(open.gate.pos(), size, 1),
                background,
            },
            bars.bottom.fraction(),
        );
    }
}

/// One line of a NAME_PLATE gateway's plate: the marker tag it is found by,
/// where it sits, and the ARGB its text display carries as its background.
/// The text lines are transparent (upstream draws no background behind text);
/// the bar rows carry the gateway's colour (`Gateway::bar_background`).
struct PlateLine<'a> {
    marker: &'a str,
    pos: [f64; 3],
    background: i32,
}

/// Keep one plate line alive: adopt the display still at the gate (its text is
/// refreshed every tick, the status line changes), else sweep a saved one at
/// this spot and summon a fresh display.
fn ensure_plate(
    host: &mut dyn ServerHost,
    level: LevelRef,
    dimension: &str,
    slot: &mut Option<u32>,
    line: PlateLine<'_>,
    text: Text,
) {
    let PlateLine {
        marker,
        pos,
        background,
    } = line;
    if let Some(id) = *slot {
        if let Some(entity) = host.entity(id)
            && let Some(display) = host.display(entity)
        {
            let _ = display.set_text(host, text);
            return;
        }
        *slot = None;
    }
    remove_stale_plate(host, level, pos, marker);
    let Some(id) = host.summon(dimension, NAME_PLATE_KIND, pos, plate_nbt(marker)) else {
        return;
    };
    if let Some(entity) = host.entity(id)
        && let Some(display) = host.display(entity)
    {
        let _ = display.set_text(host, text);
        // The plate faces the player and is centred over the gate, as
        // upstream draws it (it rotates to the viewer).
        display.set_billboard(host, Billboard::Center);
        display.set_alignment(host, TextAlignment::Center);
        // A see-through plate, so the portal behind it stays visible.
        display.set_see_through(host, true);
        display.set_background(host, background);
    }
    *slot = Some(id);
}

/// Remove a plate line a previous session saved at this gateway: the same
/// marker tag at the same spot. Display entities persist with the world, so
/// without this a reload would leave the saved plate beside the restored
/// record's.
fn remove_stale_plate(host: &mut dyn ServerHost, level: LevelRef, centre: [f64; 3], marker: &str) {
    let min = [centre[0] - 8.0, centre[1] - 8.0, centre[2] - 8.0];
    let max = [centre[0] + 8.0, centre[1] + 8.0, centre[2] + 8.0];
    let Some(entities) = level.entities_in(host, min, max) else {
        return;
    };
    for entity in entities {
        let marked = entity
            .tags(host)
            .is_some_and(|tags| tags.iter().any(|tag| tag == marker));
        let at_gate = entity
            .position(host)
            .is_some_and(|at| distance_sq(at, centre) < 0.25);
        if marked && at_gate && host.display(entity).is_some() {
            entity.remove(host, RemovalReason::Discarded);
        }
    }
}

/// Keep one plate bar alive: adopt the display still at the gate (its width is
/// refreshed every tick), else sweep a saved one at this spot and summon a
/// fresh display showing the fixed glyph row scaled to the fraction. The
/// background row behind it is the gateway's colour, opaque
/// (`Gateway::bar_background`, upstream's `barColor`), where the title and
/// status lines stay transparent: upstream draws no background behind text.
fn ensure_bar(
    host: &mut dyn ServerHost,
    level: LevelRef,
    dimension: &str,
    slot: &mut Option<u32>,
    line: PlateLine<'_>,
    fraction: f32,
) {
    let PlateLine {
        marker,
        pos,
        background,
    } = line;
    if let Some(id) = *slot {
        if let Some(entity) = host.entity(id)
            && let Some(display) = host.display(entity)
        {
            display.set_transformation(host, bar_transform(fraction));
            return;
        }
        *slot = None;
    }
    remove_stale_plate(host, level, pos, marker);
    let Some(id) = host.summon(dimension, NAME_PLATE_KIND, pos, plate_nbt(marker)) else {
        return;
    };
    if let Some(entity) = host.entity(id)
        && let Some(display) = host.display(entity)
    {
        let _ = display.set_text(host, Text::literal(PLATE_BAR_TEXT));
        // Facing the player, starting at the bar's left edge: the x scale then
        // shrinks the row toward that edge as the fraction falls.
        display.set_billboard(host, Billboard::Center);
        display.set_alignment(host, TextAlignment::Left);
        display.set_see_through(host, true);
        display.set_background(host, background);
        display.set_transformation(host, bar_transform(fraction));
    }
    *slot = Some(id);
}

/// Remove an open gateway's name plate lines: the gateway closed.
fn remove_name_plate(host: &mut dyn ServerHost, open: &mut Live) {
    for slot in [
        &mut open.name_plate,
        &mut open.name_plate_status,
        &mut open.name_plate_bar_top,
        &mut open.name_plate_bar_bottom,
    ] {
        if let Some(id) = slot.take()
            && let Some(entity) = host.entity(id)
        {
            entity.remove(host, RemovalReason::Discarded);
        }
    }
}

// ---------------------------------------------------------------------------
// The boss bar: one custom boss event driven from the record
// ---------------------------------------------------------------------------

/// The bar's shown name: the gateway it belongs to, the shared bar id and the
/// gate's status line. The `/bossbar list` reply renders the name only (the id
/// is an insertion), so the id has to be part of it, and the status is the only
/// readback `/bossbar get` cannot give.
pub fn boss_bar_name(gateway: &str, status: &str) -> String {
    format!("Gateways: {gateway} [{BOSS_BAR}] {status}")
}

/// Keep the shared boss bar in step with an open gateway: create it on the
/// first open (or adopt the one a reload saved), show the wave's enemy
/// fraction and its status line in it, and give every online player of the
/// level a viewer. Blue with the progress overlay, as upstream's
/// `ServerBossEvent` is.
fn ensure_boss_bar(host: &mut dyn ServerHost, level: LevelRef, open: &Live) {
    let Some(view) = open.gate.boss_bar() else {
        return;
    };
    let name = Text::literal(boss_bar_name(open.gate.def().id, &view.status));
    let bar = match host.boss_bar(BOSS_BAR) {
        Some(bar) => bar,
        None => match host.create_boss_bar(BOSS_BAR, name.clone()) {
            Ok(Some(bar)) => bar,
            _ => return,
        },
    };
    let _ = bar.set_name(host, name);
    let _ = bar.set_value(host, view.value);
    let _ = bar.set_max(host, view.max);
    let _ = bar.set_color(host, BossBarColor::Blue);
    let _ = bar.set_overlay(host, BossBarOverlay::Progress);
    let _ = bar.set_visible(host, true);
    if let Some(players) = level.online_players(host) {
        for player in players {
            let _ = bar.add_player(host, player);
        }
    }
}

/// Remove the shared bar: the last gateway closed, or the world did. A saved
/// bar from a session that left no gateway is removed on the next tick.
fn remove_boss_bar(host: &mut dyn ServerHost) {
    if let Some(bar) = host.boss_bar(BOSS_BAR) {
        let _ = bar.remove(host);
    }
}

/// A world closed (or failed to open): write the open gateways into the
/// closing save, then forget every gateway, so no handle it handed out is
/// resolved in the next world's epoch. A failed open has no save to write to.
pub fn world_lifecycle(host: &mut dyn ServerHost, event: &mut WorldLifecycleEvent<'_>) {
    match event.phase {
        WorldPhase::WorldCloseFinal | WorldPhase::WorldCloseFailed => {
            save_gates(host);
            remove_boss_bar(host);
            let _ = close_all(&mut live());
            temp_loot().clear();
        }
        WorldPhase::WorldOpenFailed => {
            remove_boss_bar(host);
            let _ = close_all(&mut live());
            temp_loot().clear();
        }
        // `WorldPhase` is non-exhaustive: a phase this pin adds later needs no handling here.
        _ => {}
    }
}

/// The world was saved: the open gateways go into the save beside it, so a
/// reload restores them (<code>GatewayEntity.addAdditionalSaveData</code>'s
/// job, done for a record instead of an entity).
pub fn world_saved(host: &mut dyn ServerHost) {
    save_gates(host);
}

/// Write every open gate's snapshot to the save's own data file. A gate's
/// tracked mobs travel by UUID (`wave_entities` upstream): raw ids mean
/// nothing in the next epoch.
fn save_gates(host: &mut dyn ServerHost) {
    let saved: Vec<runtime::SavedGate> = {
        let guard = live();
        guard
            .iter()
            .filter_map(|open| {
                // Recorded at spawn/resolve time: at save time no level is in
                // place for an entity read to resolve against.
                let mut uuids: Vec<u128> = open.mob_uuids.iter().map(|(_, uuid)| *uuid).collect();
                uuids.extend_from_slice(&open.pending);
                open.gate.snapshot(uuids)
            })
            .collect()
    };
    let text = runtime::encode_save(&saved);
    if let Ok(path) = ConfigPath::new(SAVE_FILE) {
        let _ = host.world_data_files().write(&path, text.as_bytes());
    }
}

/// The epoch whose save file has been read into [`live`], if any. A new epoch
/// (a reload, or the next save in this process) reads its own file once.
fn loaded_epoch() -> &'static Mutex<Option<WorldEpoch>> {
    static LOADED: Mutex<Option<WorldEpoch>> = Mutex::new(None);
    &LOADED
}

/// Read this epoch's save file into the live list, once per epoch. A missing
/// file (a fresh world), an unreadable one, or a refused decode restores
/// nothing — and is not retried this epoch, so a corrupt file fails closed
/// instead of being re-read every tick.
fn ensure_loaded(host: &dyn ServerHost, epoch: WorldEpoch) {
    {
        let mut slot = loaded_epoch()
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if *slot == Some(epoch) {
            return;
        }
        *slot = Some(epoch);
    }
    let Ok(path) = ConfigPath::new(SAVE_FILE) else {
        return;
    };
    let Ok(bytes) = host.world_data_files().read(&path) else {
        return;
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return;
    };
    let Some(saved) = runtime::decode_save(&text) else {
        return;
    };
    let mut guard = live();
    for saved_gate in &saved {
        let Some((gate, pending)) = runtime::restore_gate(saved_gate) else {
            continue;
        };
        let pos = gate.pos();
        let seed = pos[0].to_bits() ^ (pos[2].to_bits() << 32) ^ gate.summoner() as u64;
        guard.push(Live {
            world: epoch,
            gate,
            rng: XorShift::seeded(seed),
            pending,
            mob_uuids: Vec::new(),
            display: None,
            name_plate: None,
            name_plate_status: None,
            name_plate_bar_top: None,
            name_plate_bar_bottom: None,
        });
    }
}

/// The level as the spawn placement sees it: collision shapes and the world's
/// lowest `y`.
struct LevelProbe<'a> {
    host: &'a dyn Host,
    level: LevelRef,
}

impl Probe for LevelProbe<'_> {
    fn empty(&self, pos: [i32; 3]) -> bool {
        let (x, y, z) = (f64::from(pos[0]), f64::from(pos[1]), f64::from(pos[2]));
        // A read that fails (a stale level, a column this side does not hold) counts
        // as blocked, so a spawn is refused rather than placed inside a wall.
        !self
            .level
            .has_collisions(self.host, [x, y, z, x + 1.0, y + 1.0, z + 1.0])
            .unwrap_or(true)
    }

    fn min_y(&self) -> i32 {
        self.level.height(self.host).map_or(-64, |(min, _)| min)
    }
}

// ---------------------------------------------------------------------------
// The item Part: a gate pearl opens its gateway on the clicked block
// ---------------------------------------------------------------------------

/// The pearl's Part (`GatePearlItem`): attached to `gateways:gate_pearl` alone, so no
/// hook has to test the item id.
pub struct Pearl;

#[mod_api::horizon_part]
impl ItemPart for Pearl {
    /// `ItemStack.useOn` → `GatePearlItem.useOn`: once the clicked block let the click
    /// through, open the gateway the pearl names.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        pearl_use_on(host, event)
    }

    /// `GatePearlItem.appendHoverText` → the gateway's own tooltip lines: the
    /// name, the wave count (or the wave's entities and rewards with shift held),
    /// the penalties and rule changes (expanded with control/alt), the key rewards.
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let Some(id) = gateway_of(event.stack) else {
            return;
        };
        let Some(def) = runtime::gateway(&id) else {
            return;
        };
        let modifiers = host.modifiers();
        let keys = runtime::TooltipKeys {
            shift: modifiers.shift(),
            control: modifiers.control(),
            alt: modifiers.alt(),
        };
        for tooltip in runtime::pearl_tooltip(&def, keys) {
            let color = tooltip_color(tooltip.color, def.color);
            event.lines.push((Text::literal(tooltip.text), color));
        }
    }
}

/// One tooltip line's colour as the pin packs it (`hud::rgba`: alpha, blue,
/// green, red), the gateway's own `0xRRGGBB` for its name line.
fn tooltip_color(color: runtime::TooltipColor, gateway: u32) -> u32 {
    let rgb = match color {
        runtime::TooltipColor::Gray => 0x00AA_AAAA,
        runtime::TooltipColor::Red => 0x00FF_5555,
        runtime::TooltipColor::Gold => 0x00FF_AA00,
        runtime::TooltipColor::DarkGreen => 0x0000_AA00,
        runtime::TooltipColor::LightPurple => 0x00FF_55FF,
        runtime::TooltipColor::SkyBlue => 0x0087_CEEB,
        runtime::TooltipColor::Green => 0x0033_AA20,
        runtime::TooltipColor::Gateway => gateway,
    };
    let (red, green, blue) = ((rgb >> 16) & 0xFF, (rgb >> 8) & 0xFF, rgb & 0xFF);
    0xFF00_0000 | (blue << 16) | (green << 8) | red
}

/// A bound pearl names its gateway; an unbound one is the errored pearl upstream
/// refuses (`text.gateways.errored_gate_pearl`).
fn gateway_of(stack: &ItemStack) -> Option<String> {
    let Some(Tag::Compound(custom)) = stack
        .components()
        .and_then(|data| tag(data.as_nbt(), CUSTOM_DATA))
    else {
        return None;
    };
    match tag(custom, GATEWAY_KEY) {
        Some(Tag::String(id)) => Some(id.to_string_lossy()),
        _ => None,
    }
}

/// The model case for a pearl's gateway (upstream `GatewaySizeProperty.get`):
/// the size's name, the large model for a pearl with no gateway bound or one
/// naming a gateway this port does not carry.
pub fn pearl_model(stack: &ItemStack) -> &'static str {
    let size = gateway_of(stack)
        .and_then(|id| runtime::gateway(&id))
        .map(|def| def.size);
    runtime::pearl_model(size)
}

/// The pearl's ARGB tint (upstream `GatewayColorTintSource.calculate`): its
/// gateway's colour, or upstream's pale blue for a pearl with no gateway bound.
pub fn pearl_tint(stack: &ItemStack) -> u32 {
    let color = gateway_of(stack)
        .and_then(|id| runtime::gateway(&id))
        .map(|def| def.color);
    runtime::pearl_tint(color)
}

fn pearl_use_on(host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
    let Some(id) = gateway_of(event.stack) else {
        return Some(InteractionResult::Fail);
    };
    let HostSide::Server(host) = host else {
        // Upstream answers SUCCESS on the client for a bound pearl; only the server
        // decides whether the gateway opens.
        return Some(InteractionResult::Success);
    };
    let player = host.player(event.player)?;
    let level = player.level(&*host)?;
    let dimension = level.dimension().id(&*host)?;
    let Some(def) = runtime::gateway(&id) else {
        say(host, event.player, format!("Unknown Gateway: {id}"));
        return Some(InteractionResult::Fail);
    };
    // `GatePearlItem.useOn` places the entity on the clicked block's collision shape,
    // then lifts it while the box collides.
    let top = block_top(&*host, level, event.pos);
    let placed = {
        let probe = LevelProbe {
            host: &*host,
            level,
        };
        runtime::placement(event.pos, top, def.size, &probe)
    };
    let Some(at) = placed else {
        say(host, event.player, open_error_line(OpenError::NoSpace));
        return Some(InteractionResult::Fail);
    };
    match open_at(host, level, &dimension, at, def, event.player) {
        Ok(()) => {
            consume(host, event);
            Some(InteractionResult::Success)
        }
        // Upstream's spacing answer is FAIL: nothing opens, nothing is spent.
        Err(error) => {
            if error == OpenError::NoSpace {
                say(host, event.player, open_error_line(error));
            }
            Some(InteractionResult::Fail)
        }
    }
}

/// Take one pearl from the clicking hand (`stack.shrink(1)`, unless the player is
/// creative — `ItemPlace::extract` gives without losing any for a creative player).
fn consume(host: &mut dyn ServerHost, event: &UseOnEvent<'_>) {
    let place = ItemPlace::PlayerHand {
        player: event.player,
        hand: event.hand,
    };
    let resource = ItemResource::of(event.stack);
    let _ = host.transaction(|host, tx| {
        place.extract(host, tx, &resource, 1);
        Ok::<(), ()>(())
    });
}

/// The height of the clicked block's collision shapes above its own `y`.
fn block_top(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> f64 {
    let (x, y, z) = (f64::from(pos[0]), f64::from(pos[1]), f64::from(pos[2]));
    let floor = f64::from(pos[1]);
    level
        .collision_boxes(host, [x, y, z, x + 1.0, y + 1.0, z + 1.0])
        .unwrap_or_default()
        .iter()
        .map(|box_| box_[4])
        .fold(floor, f64::max)
        - floor
}

/// Open the gateway `def` at `pos` (its feet) for `summoner`.
fn open_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    dimension: &str,
    pos: [f64; 3],
    def: runtime::Gateway,
    summoner: u128,
) -> Result<(), OpenError> {
    {
        let guard = live();
        let clashes = open_in(&guard, level.epoch(), dimension).any(|open| {
            runtime::overlaps(
                pos,
                def.size,
                open.gate.pos(),
                open.gate.def().size,
                def.rules.spacing,
            )
        });
        if clashes {
            return Err(OpenError::Spacing);
        }
    }
    let clear = {
        let probe = LevelProbe {
            host: &*host,
            level,
        };
        runtime::box_is_clear(&probe, pos, def.size)
    };
    if !clear {
        return Err(OpenError::NoSpace);
    }
    let seed = pos[0].to_bits() ^ (pos[2].to_bits() << 32) ^ summoner as u64;
    let mut guard = live();
    guard.push(Live {
        world: level.epoch(),
        gate: Gate::new(def, dimension, pos, summoner),
        rng: XorShift::seeded(seed),
        pending: Vec::new(),
        mob_uuids: Vec::new(),
        display: None,
        name_plate: None,
        name_plate_status: None,
        name_plate_bar_top: None,
        name_plate_bar_bottom: None,
    });
    let index = guard.len() - 1;
    // The visible gateway: a block display driven from this record.
    ensure_display(host, level, dimension, &mut guard[index]);
    // ... its name plate when the definition draws one ...
    ensure_name_plate(host, level, dimension, &mut guard[index]);
    // ... and its bar, once the level is in place.
    ensure_boss_bar(host, level, &guard[index]);
    Ok(())
}

// ---------------------------------------------------------------------------
// The level tick: every open gateway in that level
// ---------------------------------------------------------------------------

/// After a level's tick, with the level in place: advance every gateway open in it.
pub fn level_tick(host: HostSide<'_>, event: &mut LevelTickPostEvent) {
    let HostSide::Server(host) = host else {
        return;
    };
    tick_level(host, event.level);
}

fn tick_level(host: &mut dyn ServerHost, level: LevelRef) {
    let Some(dimension) = level.dimension().id(&*host) else {
        return;
    };
    let world = level.epoch();
    let dimension = dimension.as_str();
    // The first tick of a new epoch restores this save's gateways before
    // anything asks whether any are open.
    ensure_loaded(host, world);
    // Loot temps a refused hurt left alive get hurt again each tick until
    // their death drops have fallen, whoever owns them now (a completed
    // gate is already gone); expired ones are discarded as upstream
    // discards its temp entity.
    {
        let mut temps = temp_loot();
        if !temps.is_empty() {
            let taken = std::mem::take(&mut *temps);
            let (kept, discard) = temps_step(taken, |id| host.entity(id).is_some());
            for temp in &kept {
                if let Some(victim) = host.entity(temp.id) {
                    let summoner_entity = host.player(temp.summoner).map(|player| player.entity());
                    let _ = victim.hurt(
                        host,
                        "minecraft:generic_kill",
                        1_000_000.0,
                        summoner_entity,
                        summoner_entity,
                    );
                }
            }
            for id in discard {
                if let Some(victim) = host.entity(id) {
                    victim.remove(host, RemovalReason::Discarded);
                }
            }
            *temps = kept;
        }
    }
    let mut guard = live();
    if guard.is_empty() {
        // No gateway is open: a bar a previous session saved is stale.
        remove_boss_bar(host);
        return;
    }
    // Only the gates this world opened: an entity id from another world's epoch is never
    // looked up (it would name an unrelated entity here).
    let selected: Vec<usize> = guard
        .iter()
        .enumerate()
        .filter(|(_, open)| open.world == world && open.gate.dimension() == dimension)
        .map(|(index, _)| index)
        .collect();
    let mut closed = Vec::new();
    for index in selected {
        let gate_pos = guard[index].gate.pos();
        let leash_sq = guard[index].gate.def().rules.leash_range_sq();
        let nearby = level.online_players(host).is_some_and(|players| {
            players.iter().any(|player| {
                player
                    .entity()
                    .position(host)
                    .is_some_and(|pos| distance_sq(pos, gate_pos) <= leash_sq)
            })
        });
        // Restored wave mobs resolve by UUID in the level in place, as
        // upstream re-resolves `unresolvedWaveEntities` when they load.
        if !guard[index].pending.is_empty() {
            let mut pending = Vec::new();
            let mut resolved_pairs = Vec::new();
            for uuid in guard[index].pending.drain(..) {
                match host.entity_by_uuid(EntityUuid(uuid)) {
                    Some(entity) => resolved_pairs.push((entity.id(), uuid)),
                    None => pending.push(uuid),
                }
            }
            guard[index].pending = pending;
            if !resolved_pairs.is_empty() {
                for (id, uuid) in &resolved_pairs {
                    guard[index].mob_uuids.push((*id, *uuid));
                }
                guard[index]
                    .gate
                    .add_spawned(resolved_pairs.iter().map(|(id, _)| *id));
            }
        }
        // The visible gateway is kept for as long as the record lives.
        if !guard[index].gate.is_finished() {
            ensure_display(host, level, dimension, &mut guard[index]);
            ensure_name_plate(host, level, dimension, &mut guard[index]);
            ensure_boss_bar(host, level, &guard[index]);
        }
        let effects = {
            let distance = |id: u32| {
                host.entity(id)
                    .and_then(|entity| entity.position(host))
                    .map(|pos| distance_sq(pos, gate_pos))
            };
            let view = TickView {
                nearby_player: nearby,
                distance_sq: &distance,
            };
            let probe = LevelProbe {
                host: &*host,
                level,
            };
            let open = &mut guard[index];
            open.gate.tick(&view, &mut open.rng, &probe)
        };
        let mut spawned = Vec::new();
        for effect in effects {
            apply(
                host,
                level,
                dimension,
                &mut guard[index],
                effect,
                &mut spawned,
            );
        }
        if !spawned.is_empty() {
            // Record each new mob's UUID now, in the level tick: a later
            // save has no level in place to read it back from.
            for id in &spawned {
                if let Some(uuid) = host.entity(*id).and_then(|entity| entity.uuid(host)) {
                    guard[index].mob_uuids.push((*id, uuid));
                }
            }
            guard[index].gate.add_spawned(spawned);
        }
        // Forget the UUIDs of mobs the tick just pruned as gone.
        let tracked = guard[index].gate.tracked().to_vec();
        guard[index]
            .mob_uuids
            .retain(|(id, _)| tracked.contains(id));
        if guard[index].gate.is_finished() {
            closed.push(index);
        }
    }
    for index in closed.into_iter().rev() {
        remove_display(host, &mut guard[index]);
        remove_name_plate(host, &mut guard[index]);
        guard.remove(index);
    }
    if guard.is_empty() {
        // The last gateway closed: the shared bar goes with it.
        remove_boss_bar(host);
    }
}

/// Do one effect. `spawned` collects the ids the wave now tracks.
fn apply(
    host: &mut dyn ServerHost,
    level: LevelRef,
    dimension: &str,
    open: &mut Live,
    effect: Effect,
    spawned: &mut Vec<u32>,
) {
    let pos = open.gate.pos();
    let summoner = open.gate.summoner();
    match effect {
        Effect::Spawn {
            kind,
            name,
            pos: at,
            modifiers,
            size,
            fire_ticks,
            effects,
            entity_modifiers,
            equipment,
            immune_to_zombification,
        } => match host.summon(
            dimension,
            kind,
            at,
            spawn_nbt(name, size, fire_ticks, equipment, immune_to_zombification),
        ) {
            Some(id) => {
                spawned.push(id);
                // Wave modifiers first, then the mob's own (distinct
                // modifier ids), so its health top-up reads the final
                // maximum either way.
                apply_modifiers(host, id, &modifiers, "wave");
                apply_modifiers(host, id, &entity_modifiers, "own");
                // `Wave.spawnWaveEntity`: the rules' follow-range boost is a
                // permanent modifier on every wave mob, after the wave and
                // per-entity modifiers and before the effects.
                if let Some(boost) = open.gate.def().rules.follow_range_modifier() {
                    apply_follow_range(host, id, &boost);
                }
                apply_effects(host, id, &effects);
            }
            None => {
                // Upstream fails the gate at once when a wave mob cannot be
                // created; the failure list runs as on any failure (a summon
                // falls back to the gate position here: no level is in scope
                // for the spawn placement).
                for follow_up in open.gate.spawn_failed() {
                    apply(host, level, dimension, open, follow_up, spawned);
                }
            }
        },
        Effect::Loot {
            entity,
            rolls,
            size,
        } => {
            // `Reward.EntityLootReward`: a temporary entity hurt-killed
            // `rolls` times, its drops captured. The pin's typed
            // `LevelRef::roll_loot` cannot express this table: its context
            // carries no killer, so a `killed_by_player`-gated pool (the
            // blaze table's only pool) rolls empty — measured in game. The
            // faithful route is upstream's own: summon the temp entity and
            // hurt it dead with the summoner as the causing player, so the
            // real death drops fall at the gateway. They land at once rather
            // than dripping from the queue (recorded deviation).
            let summoner_entity = host.player(summoner).map(|player| player.entity());
            for _ in 0..rolls {
                let Some(temp) = host.summon(
                    dimension,
                    entity,
                    pos,
                    spawn_nbt(None, size, None, &[], false),
                ) else {
                    continue;
                };
                temp_loot().push(TempLoot {
                    id: temp,
                    summoner,
                    attempts: 1,
                });
                if let Some(victim) = host.entity(temp) {
                    let _ = victim.hurt(
                        host,
                        "minecraft:generic_kill",
                        1_000_000.0,
                        summoner_entity,
                        summoner_entity,
                    );
                }
            }
        }
        Effect::Experience { xp } => {
            let _ = level.award_experience(host, pos[0], pos[1], pos[2], xp);
        }
        Effect::LootTable { table, rolls } => {
            // `Reward.LootTableReward`: the table rolled directly, its stacks
            // falling at the gateway like a wave's drip.
            for _ in 0..rolls {
                let Ok(Some(stacks)) = level.roll_loot(host, table, pos, None, None) else {
                    continue;
                };
                for stack in stacks {
                    let at = drop_position(pos, &mut open.rng);
                    let _ = level.spawn_item(host, at[0], at[1], at[2], stack, PICKUP_DELAY);
                }
            }
        }
        Effect::Drop { item, count } => {
            let Some(stack) = item_stack(host, item, count) else {
                return;
            };
            // A typed item entity, not `/summon minecraft:item` with an NBT compound: the
            // compound shape the 0.2.0 glue built spawned no item in game (the wave paid
            // nothing in the first in-game run this package ever had).
            let at = drop_position(pos, &mut open.rng);
            let _ = level.spawn_item(host, at[0], at[1], at[2], stack, PICKUP_DELAY);
        }
        Effect::DropTagged {
            item,
            count,
            spawn_entity,
            display_name,
        } => {
            // A stack whose item NBT the jar spells out (hellish's wither
            // skeleton spawner): patch the components the jar's
            // BlockEntityTag/display fields declare, then drop it like any
            // other completion stack.
            let Some(mut stack) = item_stack(host, item, count) else {
                return;
            };
            let mut entity = Compound::new();
            entity.insert("id".into(), Tag::String(spawn_entity.into()));
            let mut spawn_data = Compound::new();
            spawn_data.insert("entity".into(), Tag::Compound(entity));
            let mut block_entity = Compound::new();
            // The block entity TYPE id (not the block's): a mismatched id is
            // ignored when the item is placed (measured: spawner spawned
            // nothing with minecraft:spawner, run 49657965887).
            block_entity.insert("id".into(), Tag::String("minecraft:mob_spawner".into()));
            block_entity.insert("SpawnData".into(), Tag::Compound(spawn_data));
            let mut patch = Compound::new();
            patch.insert(
                "minecraft:block_entity_data".into(),
                Tag::Compound(block_entity),
            );
            patch.insert(
                "minecraft:custom_name".into(),
                Tag::String(format!("{{\"text\":\"{display_name}\"}}").as_str().into()),
            );
            let _ = stack.apply_components(&patch);
            let at = drop_position(pos, &mut open.rng);
            let _ = level.spawn_item(host, at[0], at[1], at[2], stack, PICKUP_DELAY);
        }
        Effect::Summon { kind, pos } => {
            host.summon(dimension, kind, pos, Compound::new());
        }
        Effect::Move { id, pos } => {
            if let Some(entity) = host.entity(id) {
                entity.teleport_to(host, pos, None);
            }
        }
        Effect::Explode {
            strength,
            fire,
            block_damage,
        } => {
            // Upstream centres the blast on the gateway entity and passes it as
            // the source; this port has no gateway entity, so the centre is the
            // gateway's position and the source is None (the blast's default
            // attribution). Block damage maps to MOB, else NONE, as upstream.
            let interaction = if block_damage {
                ExplosionInteraction::Mob
            } else {
                ExplosionInteraction::None
            };
            let _ = level.explode(
                host,
                None,
                pos,
                strength,
                fire,
                interaction,
                ExplosionSettings::default(),
            );
        }
        Effect::MobEffect {
            effect,
            duration,
            amplifier,
        } => {
            let Some(key) = host.effect_key(effect) else {
                return;
            };
            let leash_sq = open.gate.def().rules.leash_range_sq();
            let Some(players) = level.online_players(host) else {
                return;
            };
            for player in players {
                let entity = player.entity();
                let near = entity
                    .position(host)
                    .is_some_and(|at| distance_sq(at, pos) <= leash_sq);
                if !near {
                    continue;
                }
                if let Some(living) = host.living(entity) {
                    let _ = living.add_effect(
                        host,
                        &ActiveEffect::new(
                            key,
                            i32::try_from(duration).unwrap_or(i32::MAX),
                            i32::from(amplifier),
                            false,
                            true,
                            true,
                        ),
                    );
                }
            }
        }
        Effect::Lightning { pos, visual_only } => {
            // `spawnLightningOn`: a bolt at the position, real (hurts,
            // converts, sets fire near a player) or visual-only (flash and
            // thunder only).
            let _ = level.strike_lightning(host, pos, visual_only);
        }
        Effect::LightningOnMob { id } => {
            // `spawnLightningOn(e, true)` then `e.remove(DISCARDED)`: the
            // visual bolt never hurts or ignites, so it is safe on the mob.
            if let Some(entity) = host.entity(id) {
                if let Some(at) = entity.position(host) {
                    let _ = level.strike_lightning(host, at, true);
                }
                entity.remove(host, RemovalReason::Discarded);
            }
        }
        Effect::Failed(reason) => {
            say(host, summoner, reason.text());
        }
        Effect::Completed => {}
    }
}

/// The 26.3 spelling of a jar attribute id: 1.21.1 `generic.`-segment ids
/// (`generic.max_health`, `minecraft:generic.max_health`) lost the segment
/// (`minecraft:max_health`); foreign ids pass through untouched.
fn attribute_id(raw: &str) -> String {
    if let Some(rest) = raw.strip_prefix("minecraft:generic.") {
        format!("minecraft:{rest}")
    } else if let Some(rest) = raw.strip_prefix("generic.") {
        format!("minecraft:{rest}")
    } else {
        raw.to_string()
    }
}

/// Apply one mob's own effects at spawn (`WaveModifier.EffectModifier`:
/// infinite duration upstream, amplifier from the jar entry).
fn apply_effects(host: &mut dyn ServerHost, id: u32, effects: &[runtime::EffectMod]) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    for effect in effects {
        let Some(key) = host.effect_key(effect.effect) else {
            continue;
        };
        let _ = living.add_effect(
            host,
            &ActiveEffect::new(key, i32::MAX, effect.amplifier, false, true, true),
        );
    }
}

/// Apply a wave's attribute modifiers to a freshly spawned mob, permanently
/// (`Wave`'s `addPermanentModifier`). An attribute no loaded mod registered
/// (the jar's `apothic_attributes:*` entries) refuses and is skipped; the
/// modifier id is derived from the attribute so repeats never collide.
fn apply_modifiers(host: &mut dyn ServerHost, id: u32, modifiers: &[runtime::AttrMod], tag: &str) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    let mut applied = false;
    for (index, modifier) in modifiers.iter().enumerate() {
        // Modifier ids are unique per attribute per entity: wave and
        // per-entity applications of the same attribute (the flaming
        // enderman's +8 health over the wave's ×1.35) must not collide, and
        // repeated entries of one endless wave (its stacked +0.15 health)
        // must stack like upstream's generated modifier ids do.
        let Ok(mod_id) = Identifier::parse(&format!(
            "gateways:{}_{}_{}",
            tag,
            index,
            modifier.attribute.replace([':', '.'], "_")
        )) else {
            continue;
        };
        let operation = attribute_operation(modifier.operation);
        let owned_attribute;
        let attribute = match attribute_id(modifier.attribute) {
            id if id == modifier.attribute => modifier.attribute,
            id => {
                owned_attribute = id;
                owned_attribute.as_str()
            }
        };
        applied |= living.add_attribute_modifier(
            host,
            attribute,
            AttributeModifier::new(mod_id, modifier.value, operation),
            ModifierLifetime::Permanent,
        );
    }
    // A summoned mob finalizes at its unmodified max health; upstream adds
    // the modifiers as part of the spawn, so top the mob back up to the
    // modified maximum.
    if applied && let Some(max) = living.max_health(host) {
        let _ = living.set_health(host, max);
    }
}

/// One runtime attribute operation as the pin's typed operation.
fn attribute_operation(operation: runtime::AttrOp) -> AttributeOperation {
    match operation {
        runtime::AttrOp::AddValue => AttributeOperation::AddValue,
        runtime::AttrOp::AddMultipliedBase => AttributeOperation::AddMultipliedBase,
        runtime::AttrOp::AddMultipliedTotal => AttributeOperation::AddMultipliedTotal,
    }
}

/// `Wave.spawnWaveEntity`'s follow-range boost: one permanent modifier under
/// upstream's own id (`Gateways.loc("follow_range_boost")`) on every wave mob.
fn apply_follow_range(host: &mut dyn ServerHost, id: u32, boost: &runtime::AttrMod) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    let Ok(mod_id) = Identifier::parse("gateways:follow_range_boost") else {
        return;
    };
    let _ = living.add_attribute_modifier(
        host,
        boost.attribute,
        AttributeModifier::new(mod_id, boost.value, attribute_operation(boost.operation)),
        ModifierLifetime::Permanent,
    );
}

fn distance_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

/// One line to a player; `tell`'s `bool` is not interesting here.
fn say(host: &mut dyn ServerHost, player: u128, line: impl Into<String>) {
    let Some(target) = host.player(player) else {
        return;
    };
    let _ = target.tell(host, Text::literal(line.into()));
}

/// A command's answer, in the source's feedback (what `/gateways list` prints to the
/// player or the console that ran it).
fn note(host: &mut dyn ServerHost, line: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(line.into()));
}

// ---------------------------------------------------------------------------
// The commands
// ---------------------------------------------------------------------------

/// `/gateways …` in the server's command tree, at upstream's `GAMEMASTERS` level.
pub fn declare_commands(commands: &mut Vec<Command>) {
    commands.push(Command::op(OPEN_USAGE, 2));
    commands.push(Command::op(LIST_USAGE, 2));
}

/// Run a parsed `/gateways` line, or leave it alone.
pub fn run_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let Some(sub) = subcommand(&event.command.literals) else {
        return Flow::Continue;
    };
    if event.source.permission() < PermissionLevel::Gamemasters {
        note(host, PERMISSION_LINE);
        return Flow::Cancel;
    }
    match sub {
        Sub::List => note(host, list_line()),
        Sub::Open => open_command(host, event),
    }
    Flow::Cancel
}

/// `/gateways open <x> <y> <z> <type>` — upstream's `/open_gateway <pos> <type>`.
fn open_command(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) {
    let Some((at, id)) = open_arguments(&event.command.arguments) else {
        note(host, USAGE_LINE);
        return;
    };
    let Some(def) = runtime::gateway(&id) else {
        note(host, format!("Unknown Gateway: {id}"));
        return;
    };
    let summoner = match &event.source {
        mod_api::CommandSource::Player { player, .. } => player.uuid(),
        _ => 0,
    };
    let Some(dimension) = event.command.dimension.id(&*host) else {
        note(host, NO_LEVEL_LINE);
        return;
    };
    let Some(level) = host.level(&dimension) else {
        note(host, NO_LEVEL_LINE);
        return;
    };
    if let Err(error) = open_at(host, level, &dimension, at, def, summoner) {
        note(host, open_error_line(error));
    }
}

/// The subcommand a parsed literal path names, or `None` for another command.
pub fn subcommand(literals: &[String]) -> Option<Sub> {
    if literals.first().map(String::as_str) != Some("gateways") {
        return None;
    }
    match literals.get(1).map(String::as_str) {
        Some("open") => Some(Sub::Open),
        Some("list") => Some(Sub::List),
        _ => None,
    }
}

/// The position and the gateway id of `/gateways open`'s arguments, or `None` when
/// one is missing or mistyped. The declared kind is `id`, delivered as a resource location;
/// a plain word is accepted too, so a tree that still spells it `word` says the same thing.
pub fn open_arguments(arguments: &[CommandArgument]) -> Option<([f64; 3], String)> {
    let number = |name: &str| match argument(arguments, name) {
        Some(CommandArgumentValue::Number(value)) => Some(*value),
        _ => None,
    };
    let gateway = match argument(arguments, "gateway")? {
        CommandArgumentValue::Id(id) => id.to_string(),
        CommandArgumentValue::String(text) => text.clone(),
        _ => return None,
    };
    Some(([number("x")?, number("y")?, number("z")?], gateway))
}

fn argument<'a>(arguments: &'a [CommandArgument], name: &str) -> Option<&'a CommandArgumentValue> {
    arguments
        .iter()
        .find(|argument| argument.name == name)
        .map(|argument| &argument.value)
}

/// What `/gateways list` prints (`Carried gateways: …`): every definition this
/// port carries, in registry order.
pub fn list_line() -> String {
    format!(
        "Carried gateways: {}, {}, {}, {}, {}, {}",
        runtime::EMERALD_GROVE,
        runtime::BASIC_BLAZE,
        runtime::BASIC_SLIME,
        runtime::BASIC_ENDERMAN,
        runtime::OVERWORLD_NIGHTS,
        runtime::HELLISH_FORTRESS
    )
}

/// The summon compound for one wave mob: its name when it has one, else nothing.
pub fn name_nbt(name: Option<&str>) -> Compound {
    spawn_nbt(name, None, None, &[], false)
}

/// The summon compound for one spawned mob: its plain name when it has one
/// (upstream's `desc`/`CustomName`, carried as plain text), its declared
/// `Size`/`Fire` NBT when the jar gives them (slimes, the flaming enderman;
/// `/summon` semantics apply them on load and never finalize, matching
/// `finalize_spawn: false`), and its gear set: the items under the pin's
/// lowercase `equipment` key plus each declared drop chance under the separate
/// top-level `drop_chances` compound (`Mob.setDropChance`). A burning mob's
/// name is shown, as the jar's `CustomNameVisible: 1` declares.
pub fn spawn_nbt(
    name: Option<&str>,
    size: Option<i32>,
    fire_ticks: Option<i32>,
    equipment: &[runtime::GearPiece],
    immune_to_zombification: bool,
) -> Compound {
    let mut nbt = Compound::new();
    if let Some(name) = name {
        nbt.insert(CUSTOM_NAME.into(), Tag::String(name.into()));
        if fire_ticks.is_some() {
            nbt.insert("CustomNameVisible".into(), Tag::Byte(1));
        }
    }
    if let Some(size) = size {
        nbt.insert("Size".into(), Tag::Int(size));
    }
    if let Some(fire) = fire_ticks {
        nbt.insert("Fire".into(), Tag::Int(fire));
    }
    if !equipment.is_empty() {
        // The gear set as the entity `equipment` codec applies on load (the
        // same compound that carries Size/Fire above), and the drop chances:
        // `WeightedItemStack.apply` calls `Mob.setDropChance` only for a
        // chance the jar declared (>= 0; its codec default is -1).
        let mut gear = Compound::new();
        let mut chances = Compound::new();
        for piece in equipment {
            let mut stack = Compound::new();
            stack.insert("id".into(), Tag::String(piece.item.into()));
            stack.insert("count".into(), Tag::Int(1));
            gear.insert(piece.slot.into(), Tag::Compound(stack));
            if let Some(chance) = piece.drop_chance.filter(|chance| *chance >= 0.0) {
                chances.insert(piece.slot.into(), Tag::Float(chance.to_bits()));
            }
        }
        nbt.insert("equipment".into(), Tag::Compound(gear));
        if !chances.is_empty() {
            nbt.insert("drop_chances".into(), Tag::Compound(chances));
        }
    }
    if immune_to_zombification {
        nbt.insert("IsImmuneToZombification".into(), Tag::Byte(1));
    }
    nbt
}

/// Where one dropped reward lands: the gateway's own feet, one and a half blocks up, scattered
/// by up to half a block either way on x and z (`GatewayEntity.dropRewards`).
fn drop_position(pos: [f64; 3], rng: &mut XorShift) -> [f64; 3] {
    [
        pos[0] + (rng.next_f64() - 0.5),
        pos[1] + 1.5,
        pos[2] + (rng.next_f64() - 0.5),
    ]
}

/// The line an [`OpenError`] answers with (`error.gateways.*`).
pub fn open_error_line(error: OpenError) -> &'static str {
    match error {
        OpenError::Spacing => "Another Gateway is too close",
        OpenError::NoSpace => "There's not enough space to open this Gateway",
    }
}

/// One field of a compound. `Compound` is a `BTreeMap<JavaString, Tag>` and
/// `JavaString` is not part of the mod surface, so a lookup by `&str` goes through the
/// UTF-16 keys (what `Tag::get` does).
fn tag<'a>(compound: &'a Compound, key: &str) -> Option<&'a Tag> {
    compound
        .iter()
        .find(|(name, _)| name.to_string_lossy() == key)
        .map(|(_, value)| value)
}

/// The item `id` names as a stack of `count`, or `None` for an id this build does not
/// know or a count outside a stack.
fn item_stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(id).ok()?)?;
    ItemStack::new(key, count)
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

/// Attach the pearl's Part. The key is bound first: `r.item_part(r.item_key(..), ..)`
/// borrows the registrar twice.
pub fn declare(r: &mut dyn Registrar) {
    let pearl = r.item_key(PEARL);
    r.item_part(pearl, Pearl);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A live record for a world, opened in `dimension` by `summoner` (the fields the tick
    /// selects on; nothing here asks the game).
    fn live_in(world: u64, dimension: &str, summoner: u128) -> Live {
        let def =
            runtime::gateway(runtime::EMERALD_GROVE).expect("the carried gateway is in runtime");
        Live {
            world: WorldEpoch::new(world),
            gate: Gate::new(def, dimension, [0.5, 100.0, 0.5], summoner),
            rng: XorShift::seeded(1),
            pending: Vec::new(),
            mob_uuids: Vec::new(),
            display: None,
            name_plate: None,
            name_plate_status: None,
            name_plate_bar_top: None,
            name_plate_bar_bottom: None,
        }
    }

    #[test]
    fn attribute_ids_normalize_to_the_26_3_spelling() {
        assert_eq!(attribute_id("generic.max_health"), "minecraft:max_health");
        assert_eq!(attribute_id("minecraft:generic.armor"), "minecraft:armor");
        assert_eq!(
            attribute_id("minecraft:generic.knockback_resistance"),
            "minecraft:knockback_resistance"
        );
        assert_eq!(
            attribute_id("apothic_attributes:fire_damage"),
            "apothic_attributes:fire_damage",
            "foreign attributes pass through untouched"
        );
        assert_eq!(attribute_id("minecraft:max_health"), "minecraft:max_health");
    }

    #[test]
    fn loot_temps_step_drops_the_dead_keeps_the_living_and_discards_the_expired() {
        let temps = vec![
            TempLoot {
                id: 1,
                summoner: 9,
                attempts: 3,
            },
            TempLoot {
                id: 2,
                summoner: 9,
                attempts: MAX_TEMP_ATTEMPTS - 1,
            },
            TempLoot {
                id: 3,
                summoner: 9,
                attempts: 7,
            },
        ];
        // 1 and 3 are gone (died: drops fallen); 2 lives but expires this tick.
        let (kept, discard) = temps_step(temps, |id| id == 2);
        assert!(kept.is_empty());
        assert_eq!(discard, [2]);
        // A living temp under the cap is kept with one more attempt.
        let (kept, discard) = temps_step(
            vec![TempLoot {
                id: 5,
                summoner: 9,
                attempts: 3,
            }],
            |_| true,
        );
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].attempts, 4);
        assert!(discard.is_empty());
    }

    /// The review finding: a gate used to be keyed by the dimension name alone, so a raw entity
    /// id recorded before a save switch could be resolved against the new world's epoch and
    /// resume, teleport or discard an unrelated entity. A gate is ticked only in the world it was
    /// opened in, even when the dimension name is the same.
    #[test]
    fn gates_of_another_world_are_never_ticked() {
        let live = vec![
            live_in(1, "minecraft:overworld", 11),
            live_in(2, "minecraft:overworld", 22),
        ];
        let second: Vec<u128> = open_in(&live, WorldEpoch::new(2), "minecraft:overworld")
            .map(|open| open.gate.summoner())
            .collect();
        assert_eq!(second, vec![22], "world 2's tick saw another world's gate");
        let none: Vec<u128> = open_in(&live, WorldEpoch::new(3), "minecraft:overworld")
            .map(|open| open.gate.summoner())
            .collect();
        assert!(
            none.is_empty(),
            "a world with no gates ticked someone else's"
        );
        let first_dim: Vec<u128> = open_in(&live, WorldEpoch::new(1), "minecraft:the_nether")
            .map(|open| open.gate.summoner())
            .collect();
        assert!(
            first_dim.is_empty(),
            "the dimension name alone selected a gate"
        );
    }

    /// The other half: closing a world drops every record, so no surviving handle is ever
    /// resolved in the next world's epoch.
    #[test]
    fn closing_a_world_drops_its_gates() {
        let mut live = vec![
            live_in(1, "minecraft:overworld", 11),
            live_in(2, "minecraft:the_nether", 22),
        ];
        let dropped = close_all(&mut live);
        assert_eq!(dropped, 2, "a close kept a stale gate");
        assert!(live.is_empty());
        assert_eq!(close_all(&mut live), 0);
    }

    fn argument(name: &str, value: CommandArgumentValue) -> CommandArgument {
        CommandArgument::new(name.to_owned(), value)
    }

    fn path(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| (*word).to_owned()).collect()
    }

    #[test]
    fn the_literal_path_names_its_subcommand() {
        assert_eq!(subcommand(&path(&["gateways", "list"])), Some(Sub::List));
        assert_eq!(subcommand(&path(&["gateways", "open"])), Some(Sub::Open));
        assert_eq!(subcommand(&path(&["gateways"])), None);
        assert_eq!(subcommand(&path(&["other", "open"])), None);
        assert_eq!(subcommand(&path(&["gateways", "frobnicate"])), None);
    }

    #[test]
    fn the_open_arguments_are_three_numbers_and_a_gateway() {
        let arguments = vec![
            argument("x", CommandArgumentValue::Number(0.5)),
            argument("y", CommandArgumentValue::Number(100.0)),
            argument("z", CommandArgumentValue::Number(6.5)),
            argument(
                "gateway",
                CommandArgumentValue::String(runtime::EMERALD_GROVE.to_owned()),
            ),
        ];
        assert_eq!(
            open_arguments(&arguments),
            Some(([0.5, 100.0, 6.5], runtime::EMERALD_GROVE.to_owned()))
        );
    }

    /// The review fix: `gateway:word` could never carry `gateways:emerald_grove` — Brigadier's
    /// `word` rejects `:`, so `/gateways open …` answered "Expected whitespace to end one
    /// argument" in game and no gateway opened. The declared kind is `id` (vanilla's
    /// resource location), which accepts a namespace and is delivered as `Id`.
    #[test]
    fn the_open_arguments_take_a_namespaced_gateway_id() {
        assert!(
            OPEN_USAGE.contains("<gateway:id>"),
            "the usage must declare a resource-location argument: {OPEN_USAGE}"
        );
        let id = Identifier::parse(runtime::EMERALD_GROVE).expect("the carried id parses");
        let arguments = vec![
            argument("x", CommandArgumentValue::Number(0.5)),
            argument("y", CommandArgumentValue::Number(100.0)),
            argument("z", CommandArgumentValue::Number(6.5)),
            argument("gateway", CommandArgumentValue::Id(id)),
        ];
        assert_eq!(
            open_arguments(&arguments),
            Some(([0.5, 100.0, 6.5], runtime::EMERALD_GROVE.to_owned()))
        );
    }

    #[test]
    fn a_missing_or_mistyped_open_argument_is_refused() {
        let two = vec![
            argument("x", CommandArgumentValue::Number(1.0)),
            argument("y", CommandArgumentValue::Number(2.0)),
        ];
        assert_eq!(open_arguments(&two), None);
        let mistyped = vec![
            argument("x", CommandArgumentValue::Integer(1)),
            argument("y", CommandArgumentValue::Number(2.0)),
            argument("z", CommandArgumentValue::Number(3.0)),
            argument("gateway", CommandArgumentValue::Number(4.0)),
        ];
        assert_eq!(open_arguments(&mistyped), None);
    }

    #[test]
    fn the_list_line_names_the_carried_gateway() {
        assert_eq!(
            list_line(),
            format!(
                "Carried gateways: {}, {}, {}, {}, {}, {}",
                runtime::EMERALD_GROVE,
                runtime::BASIC_BLAZE,
                runtime::BASIC_SLIME,
                runtime::BASIC_ENDERMAN,
                runtime::OVERWORLD_NIGHTS,
                runtime::HELLISH_FORTRESS
            )
        );
    }

    #[test]
    fn a_named_wave_mob_carries_its_name_and_an_unnamed_one_nothing() {
        let named = name_nbt(Some("Necrotic Farmer"));
        assert_eq!(
            tag(&named, CUSTOM_NAME),
            Some(&Tag::String("Necrotic Farmer".into()))
        );
        assert_eq!(tag(&name_nbt(None), CUSTOM_NAME), None);
    }

    /// One slot of a summon compound's nested compound, or `None`.
    fn slot_tag<'a>(nbt: &'a Compound, compound: &str, slot: &str) -> Option<&'a Tag> {
        match tag(nbt, compound) {
            Some(Tag::Compound(inner)) => tag(inner, slot),
            _ => None,
        }
    }

    /// The item id the summon compound puts in one equipment slot.
    fn equipped(nbt: &Compound, slot: &str) -> Option<String> {
        match slot_tag(nbt, "equipment", slot) {
            Some(Tag::Compound(stack)) => match tag(stack, "id") {
                Some(Tag::String(id)) => Some(id.to_string_lossy()),
                _ => None,
            },
            _ => None,
        }
    }

    /// The drop chance the summon compound stores for one slot.
    fn drop_chance(nbt: &Compound, slot: &str) -> Option<f32> {
        match slot_tag(nbt, "drop_chances", slot) {
            Some(Tag::Float(bits)) => Some(f32::from_bits(*bits)),
            _ => None,
        }
    }

    /// The gear set's two halves in the summon compound: the items under the pin's
    /// lowercase `equipment` key, and each declared drop chance under the separate
    /// top-level `drop_chances` compound (`Mob.setDropChance`; the legacy
    /// HandDropChances/ArmorDropChances keys are stripped on load).
    #[test]
    fn a_gear_set_rides_the_equipment_and_its_drop_chances() {
        let nbt = spawn_nbt(None, None, None, runtime::CHAIN_WITH_BOW, false);
        assert_eq!(
            equipped(&nbt, "head").as_deref(),
            Some("minecraft:chainmail_helmet")
        );
        assert_eq!(equipped(&nbt, "mainhand").as_deref(), Some("minecraft:bow"));
        assert_eq!(
            equipped(&nbt, "offhand"),
            None,
            "the set declares no offhand"
        );
        // The retired capital-E key is not a field of the pin's entity save.
        assert_eq!(tag(&nbt, "Equipment"), None);
        assert_eq!(drop_chance(&nbt, "mainhand"), Some(0.0));
        assert_eq!(drop_chance(&nbt, "head"), Some(0.0));
        assert_eq!(drop_chance(&nbt, "offhand"), None);
    }

    /// Upstream's `drop_chance` codec default is -1 (`WeightedItemStack.apply` then
    /// leaves the mob's chance): no declared chance, no `drop_chances` entry.
    #[test]
    fn an_entry_without_a_declared_chance_writes_no_drop_chance() {
        let piece = [runtime::GearPiece {
            slot: "mainhand",
            item: "minecraft:bow",
            drop_chance: None,
        }];
        let nbt = spawn_nbt(None, None, None, &piece, false);
        assert!(matches!(tag(&nbt, "equipment"), Some(Tag::Compound(_))));
        assert_eq!(tag(&nbt, "drop_chances"), None);
    }

    /// The reward drop is a *typed* item entity (`LevelRef::spawn_item`), not a
    /// `/summon minecraft:item` with a compound: the 0.2.0 glue built that compound and the
    /// engine spawned no item at all, which this port's first in-game run found (the wave paid
    /// nothing). The position is the source's `pos.y + 1.5`, scattered by up to half a block on
    /// x and z (`GatewayEntity.dropRewards`).
    #[test]
    fn a_reward_drop_lands_at_the_gateways_feet_and_scatters() {
        let mut rng = XorShift::seeded(7);
        let pos = [10.0, 100.0, -3.0];
        for _ in 0..64 {
            let at = drop_position(pos, &mut rng);
            assert!(
                (at[0] - pos[0]).abs() < 0.5,
                "x spread {} is not within half a block",
                at[0] - pos[0]
            );
            assert!(
                (at[2] - pos[2]).abs() < 0.5,
                "z spread {} is not within half a block",
                at[2] - pos[2]
            );
            assert_eq!(at[1], pos[1] + 1.5);
        }
        assert_eq!(PICKUP_DELAY, 10, "vanilla's block-drop delay");
    }

    #[test]
    fn an_open_refusal_has_the_sources_line() {
        assert_eq!(
            open_error_line(OpenError::NoSpace),
            "There's not enough space to open this Gateway"
        );
        assert_eq!(
            open_error_line(OpenError::Spacing),
            "Another Gateway is too close"
        );
    }

    /// The visible gateway is one marked block display at the gate's centre: the
    /// marker makes the saved display findable again on restore, and the centre
    /// is the middle of the gateway's own box (`pos` is its bottom centre).
    #[test]
    fn the_gateway_display_is_marked_and_centred() {
        let nbt = display_nbt();
        assert_eq!(
            tag(&nbt, "Tags"),
            Some(&Tag::List(vec![Tag::String(DISPLAY_TAG.into())]))
        );
        assert_eq!(
            portal_center([0.5, 100.0, 6.5], runtime::Size::Medium),
            [0.5, 102.0, 6.5]
        );
        assert_eq!(
            portal_center([0.5, 100.0, 6.5], runtime::Size::Small),
            [0.5, 101.0, 6.5]
        );
    }

    /// The display shows the portal plane at the gateway's scale, centred on the
    /// box with identity rotations: the block model draws from the position
    /// outward, so the offset is half the scale, not the identity's zero.
    #[test]
    fn the_portal_transform_is_the_recorded_scale_centred() {
        let transform = portal_transform(runtime::Size::Medium);
        assert_eq!(transform.scale, [4.0, 4.0, 1.0]);
        assert_eq!(transform.translation, [-2.0, -2.0, -0.5]);
        assert_eq!(transform.left_rotation, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(transform.right_rotation, [0.0, 0.0, 0.0, 1.0]);
    }

    /// The bar's name is what `/bossbar list` renders: the gateway it belongs
    /// to and the shared bar id (the id itself is only an insertion there).
    #[test]
    fn the_boss_bar_name_carries_the_gateway_and_the_shared_bar_id() {
        assert_eq!(
            boss_bar_name(
                runtime::EMERALD_GROVE,
                "Wave: 1/4 | Time: 10.0s | Enemies: 5"
            ),
            "Gateways: gateways:emerald_grove [gateways:gateway] Wave: 1/4 | Time: 10.0s | Enemies: 5"
        );
        assert!(
            Identifier::parse(BOSS_BAR).is_ok(),
            "the shared bar id is a valid identifier"
        );
    }

    /// The name plate is titled with the definition id as a translation key
    /// (upstream's custom name) and sits one block above the gateway's box.
    #[test]
    fn the_name_plate_names_the_gateway_above_its_box() {
        assert_eq!(
            name_plate_text("gateways.endless/blaze").plain(),
            "gateways.endless/blaze",
            "no language file on the server: a translation falls back to its key"
        );
        assert_eq!(
            name_plate_pos([0.5, 100.0, -12.5], runtime::Size::Medium),
            [0.5, 105.0, -12.5],
            "the medium box is 4 high; the plate is one above it"
        );
        assert_eq!(
            tag(&name_plate_nbt(), "Tags"),
            Some(&Tag::List(vec![Tag::String(NAME_PLATE_TAG.into())]))
        );
    }

    /// The status line is the second text line under the plate title: one
    /// font line lower, tagged for the e2e, and literal text (the status is
    /// already rendered by the record, not a lang key).
    #[test]
    fn the_name_plate_status_sits_a_line_under_the_title() {
        assert_eq!(
            name_plate_status_pos([0.5, 100.0, -12.5], runtime::Size::Medium),
            [0.5, 104.75, -12.5],
            "one line under the title at 105.0"
        );
        assert_eq!(
            name_plate_status_text("Wave: 1/4 | Time: 43.5s | Enemies: 5").plain(),
            "Wave: 1/4 | Time: 43.5s | Enemies: 5"
        );
        assert_eq!(
            tag(&name_plate_status_nbt(), "Tags"),
            Some(&Tag::List(vec![Tag::String(NAME_PLATE_STATUS_TAG.into())]))
        );
    }

    /// The two progress bars sit under the status line, one font line apart,
    /// left-aligned so a shrinking bar keeps its left end: their width is the
    /// display's x scale, the fraction the record computes.
    #[test]
    fn the_plate_bars_sit_under_the_status_line() {
        assert_eq!(
            name_plate_bar_pos([0.5, 100.0, -12.5], runtime::Size::Medium, 0),
            [-1.0, 104.5, -12.5],
            "the top bar starts at the left edge of the bar, one line under the status"
        );
        assert_eq!(
            name_plate_bar_pos([0.5, 100.0, -12.5], runtime::Size::Medium, 1),
            [-1.0, 104.25, -12.5],
            "the bottom bar is one line lower"
        );
        assert_eq!(
            tag(&name_plate_top_bar_nbt(), "Tags"),
            Some(&Tag::List(vec![Tag::String(NAME_PLATE_TOP_BAR_TAG.into())]))
        );
        assert_eq!(
            tag(&name_plate_bottom_bar_nbt(), "Tags"),
            Some(&Tag::List(vec![Tag::String(
                NAME_PLATE_BOTTOM_BAR_TAG.into()
            )]))
        );
    }

    /// The bar's width is its fraction: the fixed glyph row is scaled along x,
    /// and a fraction outside 0..=1 is clamped as upstream's `Mth.clamp` is.
    #[test]
    fn a_bar_transform_is_the_fraction_of_the_glyph_row() {
        assert_eq!(bar_transform(0.25).scale, [0.25, 1.0, 1.0]);
        assert_eq!(bar_transform(1.0).scale, [1.0, 1.0, 1.0]);
        assert_eq!(
            bar_transform(0.0).scale,
            [0.0, 1.0, 1.0],
            "an empty bar draws nothing"
        );
        assert_eq!(
            bar_transform(1.5).scale,
            [1.0, 1.0, 1.0],
            "clamped like upstream"
        );
        assert_eq!(bar_transform(0.25).translation, [0.0; 3]);
        assert_eq!(PLATE_BAR_TEXT.chars().count(), 20);
        assert!(PLATE_BAR_TEXT.chars().all(|c| c == '\u{2588}'));
    }
}
