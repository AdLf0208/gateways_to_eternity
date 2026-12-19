// Gateways to Eternity: the normal gateway's wave state machine.
//
// Upstream (`Shadows-of-Fire/GatewaysToEternity`, 26.1.2 source) keeps the
// gateway in a `NormalGatewayEntity` that ticks itself. A content mod at this
// pin cannot give an entity type a tick body, so the same machine runs here as
// pure state driven once per level tick, and the glue (`support.rs`) spawns,
// drops and messages.
//
// Every number below is carried from the jar's own data files
// (`data/gateways/gateways/emerald_grove.json`) or from the upstream classes
// named beside it (`entity/GatewayEntity.java` `tick`, `entity/NormalGatewayEntity.java`,
// `gate/Wave.java`, `gate/SpawnAlgorithms.java`, `gate/GateRules.java`).

use std::collections::VecDeque;

/// `data/gateways/gateways/emerald_grove.json`.
pub const EMERALD_GROVE: &str = "gateways:emerald_grove";

/// `data/gateways/gateways/basic/blaze.json`.
pub const BASIC_BLAZE: &str = "gateways:basic/blaze";

/// `data/gateways/gateways/basic/slime.json`.
pub const BASIC_SLIME: &str = "gateways:basic/slime";

/// `data/gateways/gateways/basic/enderman.json`.
pub const BASIC_ENDERMAN: &str = "gateways:basic/enderman";

/// `data/gateways/gateways/overworldian_nights.json`.
pub const OVERWORLD_NIGHTS: &str = "gateways:overworldian_nights";

/// `data/gateways/gateways/hellish_fortress.json`.
pub const HELLISH_FORTRESS: &str = "gateways:hellish_fortress";

/// `data/gateways/gateways/endless/blaze.json`.
pub const ENDLESS_BLAZE: &str = "gateways:endless/blaze";

/// One entry of a jar gear set (Placebo's `WeightedItemStack`): the item a
/// slot receives and the drop chance it is given. Each carried slot list has
/// exactly one weight-1 entry, so the weighted pick is trivial and the weight
/// is not carried.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GearPiece {
    /// The slot name the pin's `equipment` and `drop_chances` compounds share
    /// (`mainhand`, `offhand`, `head`, `chest`, `legs`, `feet`).
    pub slot: &'static str,
    /// The item id the slot receives.
    pub item: &'static str,
    /// `WeightedItemStack.dropChance`: the chance the mob drops that slot,
    /// when the jar declares one (`drop_chance` in its JSON). `None` is
    /// upstream's -1: no `setDropChance`, the vanilla chance stays.
    pub drop_chance: Option<f32>,
}

/// `data/gateways/gear_sets/chain_with_bow.json`: bow in hand, chainmail on
/// every armor slot (each jar slot list has the one entry, drop chance 0).
pub const CHAIN_WITH_BOW: &[GearPiece] = &[
    GearPiece {
        slot: "head",
        item: "minecraft:chainmail_helmet",
        drop_chance: Some(0.0),
    },
    GearPiece {
        slot: "chest",
        item: "minecraft:chainmail_chestplate",
        drop_chance: Some(0.0),
    },
    GearPiece {
        slot: "legs",
        item: "minecraft:chainmail_leggings",
        drop_chance: Some(0.0),
    },
    GearPiece {
        slot: "feet",
        item: "minecraft:chainmail_boots",
        drop_chance: Some(0.0),
    },
    GearPiece {
        slot: "mainhand",
        item: "minecraft:bow",
        drop_chance: Some(0.0),
    },
];

/// `data/gateways/gear_sets/gold_with_axe.json`: golden axe in hand, golden
/// armor on every slot (each jar slot list has the one entry, drop chance 0).
pub const GOLD_WITH_AXE: &[GearPiece] = &[
    GearPiece {
        slot: "head",
        item: "minecraft:golden_helmet",
        drop_chance: Some(0.0),
    },
    GearPiece {
        slot: "chest",
        item: "minecraft:golden_chestplate",
        drop_chance: Some(0.0),
    },
    GearPiece {
        slot: "legs",
        item: "minecraft:golden_leggings",
        drop_chance: Some(0.0),
    },
    GearPiece {
        slot: "feet",
        item: "minecraft:golden_boots",
        drop_chance: Some(0.0),
    },
    GearPiece {
        slot: "mainhand",
        item: "minecraft:golden_axe",
        drop_chance: Some(0.0),
    },
];

/// `minecraft:custom_data` key on the pearl that names its gateway
/// (upstream's `gateways:gateway` data component, `GatewayObjects.GATEWAY_COMPONENT`).
pub const GATEWAY_KEY: &str = "gateway";

/// Upstream's `Gateway.Size`: the render scale and the entity's box.
// The injected module is not a library, so the sizes this slice does not use are
// dead there while a `pub` item in the standalone crate is reachable: `allow`,
// not `expect`, is the one that holds in both builds.
#[allow(
    dead_code,
    reason = "upstream's Size has three sizes; this slice carries the medium gateway"
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Small,
    Medium,
    Large,
}

impl Size {
    /// `Gateway.Size` in the upstream source: `EntityDimensions.fixed(width, height)`.
    #[must_use]
    pub fn dims(self) -> (f64, f64) {
        match self {
            Size::Small => (2.0, 2.0),
            Size::Medium => (4.0, 4.0),
            Size::Large => (5.5, 5.5),
        }
    }

    /// `Gateway.Size.getScale`, used by the spawn algorithm's `y` offset.
    #[must_use]
    pub fn scale(self) -> f64 {
        match self {
            Size::Small => 1.0,
            Size::Medium => 2.0,
            Size::Large => 2.5,
        }
    }

    /// The visible gateway's display scale: the gateway's own box (`dims`),
    /// one block deep - the portal plane fills what the entity would occupy.
    #[must_use]
    pub fn display_scale(self) -> [f32; 3] {
        let (width, height) = self.dims();
        [width as f32, height as f32, 1.0]
    }

    /// The visible gateway's display translation: a block model spans `[0, 1]`
    /// from the display's position, so shifting it by half the display scale
    /// centres the plane on the gateway's box (`bounds` centres it on `pos`).
    #[must_use]
    pub fn display_translation(self) -> [f32; 3] {
        let [x, y, z] = self.display_scale();
        [-x / 2.0, -y / 2.0, -z / 2.0]
    }
}

/// The gate pearl's model case for a gateway's size, as the item definition's
/// `minecraft:select` `when` values name them (upstream `client/GatewaySizeProperty`):
/// the size's name in lowercase, or the large model for a pearl with no gateway
/// bound (upstream answers `"large"` there, and its definition's fallback is the
/// large model too).
#[must_use]
pub fn pearl_model(size: Option<Size>) -> &'static str {
    match size {
        Some(Size::Small) => "small",
        Some(Size::Medium) => "medium",
        Some(Size::Large) | None => "large",
    }
}

/// The gate pearl's ARGB tint for a gateway's colour (upstream
/// `client/GatewayColorTintSource.calculate`): the gateway's own `0xRRGGBB` with
/// an opaque alpha, or upstream's pale blue `0xFFAAAAFF` for a pearl with no
/// gateway bound (or one this port does not carry).
#[must_use]
pub fn pearl_tint(gateway: Option<u32>) -> u32 {
    match gateway {
        Some(color) => 0xFF00_0000 | (color & 0x00FF_FFFF),
        None => 0xFFAA_AAFF,
    }
}

/// `gate/GateRules.java`: the rules a gateway runs under. Defaults are the
/// codec's `optionalFieldOf` values, which is what a definition without a
/// `rules` object gets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rules {
    pub spawn_range: f64,
    pub leash_range: f64,
    pub spacing: f64,
    pub remove_on_failure: bool,
    pub fail_on_out_of_bounds: bool,
    pub lives: i32,
    /// `allow_discarding`: entities removed as DISCARDED count as wave kills
    /// (`GatewayEntity`'s defeated check). The port prunes on any
    /// disappearance, which matches `true`; for `false` defs the distinction
    /// is not readable at this pin (recorded deviation, unchanged behavior).
    pub allow_discarding: bool,
    /// `follow_range_boost`: the follow-range bonus every wave mob gets
    /// (`GateRules`' codec default is 32; `Wave.spawnWaveEntity` applies it
    /// as a permanent `gateways:follow_range_boost` modifier when positive).
    pub follow_range_boost: f64,
}

impl Default for Rules {
    fn default() -> Self {
        Rules {
            spawn_range: 8.0,
            leash_range: 32.0,
            spacing: 0.0,
            remove_on_failure: true,
            fail_on_out_of_bounds: false,
            lives: -1,
            allow_discarding: false,
            follow_range_boost: 32.0,
        }
    }
}

impl Rules {
    /// `Gateway.getLeashRangeSq`.
    #[must_use]
    pub fn leash_range_sq(self) -> f64 {
        self.leash_range * self.leash_range
    }

    /// `GateRules.followRangeBoost` as the permanent modifier
    /// `Wave.spawnWaveEntity` puts on every spawned wave entity: a positive
    /// boost is one `add_value` modifier on `minecraft:follow_range`; zero or
    /// less adds none (upstream's `if (rules.followRangeBoost() > 0)` guard).
    #[must_use]
    pub fn follow_range_modifier(self) -> Option<AttrMod> {
        (self.follow_range_boost > 0.0).then_some(AttrMod {
            attribute: "minecraft:follow_range",
            operation: AttrOp::AddValue,
            value: self.follow_range_boost,
        })
    }
}

/// One mob-effect application (`WaveModifier.EffectModifier`): the effect id
/// and amplifier. Upstream applies it for `Integer.MAX_VALUE` ticks
/// (`WaveModifier.java` apply), so no duration is carried.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectMod {
    pub effect: &'static str,
    pub amplifier: i32,
}

/// One `entities` entry of a wave (`gate/StandardWaveEntity.java`).
#[derive(Clone, Debug, PartialEq)]
pub struct WaveEntity {
    pub kind: &'static str,
    pub count: u32,
    /// A name over the mob (upstream's `desc` / `nbt.CustomName`).
    pub name: Option<&'static str>,
    /// The entity's `Size` NBT field when the jar declares one (slimes);
    /// `None` spawns without it.
    pub size: Option<i32>,
    /// The entity's `Fire` NBT field (remaining burn ticks) when declared.
    pub fire_ticks: Option<i32>,
    /// Per-entity mob effects (`modifiers` of type `gateways:mob_effect`).
    pub effects: Vec<EffectMod>,
    /// Per-entity attribute modifiers (the flaming enderman's own list).
    pub mods: Vec<AttrMod>,
    /// Gear-set equipment as a jar gear set's pieces riding the summon
    /// compound (the pin's lowercase `equipment` slots and their
    /// `drop_chances`); empty when the jar declares no gear set for this
    /// entity.
    pub equipment: &'static [GearPiece],
    /// `IsImmuneToZombification` NBT when the jar declares it (the hellish
    /// piglin brute); rides the summon compound like `Fire`/`Size` do.
    pub immune_to_zombification: bool,
}

/// One attribute operation (`AttributeModifier.Operation` in 26.3 ids).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AttrOp {
    /// `add_value`.
    AddValue,
    /// `add_multiplied_base`.
    AddMultipliedBase,
    /// `add_multiplied_total`.
    AddMultipliedTotal,
}

/// One wave-level attribute modifier (`Wave.WaveModifier.AttributeModifier`),
/// applied permanently to every mob the wave spawns.
#[derive(Clone, Debug, PartialEq)]
pub struct AttrMod {
    /// The attribute id, as the jar declares it (`minecraft:generic.max_health`).
    pub attribute: &'static str,
    pub operation: AttrOp,
    pub value: f64,
}

/// One reward (`gate/Reward.java`), limited to the kinds the carried
/// definitions use.
#[derive(Clone, Debug, PartialEq)]
pub enum Reward {
    /// `gateways:stack` / `gateways:stack_list`: item stacks, split into
    /// stacks of at most four by `Wave.spawnRewards`.
    Stack { item: &'static str, count: u32 },
    /// `gateways:summon`: mobs spawned when the gateway completes.
    Summon { kind: &'static str, count: u32 },
    /// `gateways:entity_loot`: an entity's loot table rolled `rolls` times
    /// (`Reward.EntityLootReward`), its temp entity carrying `size` when the
    /// jar declares an NBT Size for the rolls.
    EntityLoot {
        entity: &'static str,
        rolls: u32,
        size: Option<i32>,
    },
    /// `gateways:experience`: `xp` experience at the gateway
    /// (`Reward.ExperienceReward`; its `orb_size` only sizes the orbs).
    Experience { xp: u32 },
    /// `gateways:loot_table`: a loot table rolled `rolls` times directly
    /// (`Reward.LootTableReward`).
    LootTable { table: &'static str, rolls: u32 },
    /// A `gateways:stack` whose item NBT the jar spells out: a spawner stack
    /// whose `block_entity_data` SpawnData names `spawn_entity`, displayed
    /// as `display_name` (its `BlockEntityTag`/`display.Name` in the jar).
    TaggedStack {
        item: &'static str,
        count: u32,
        spawn_entity: &'static str,
        display_name: &'static str,
    },
}

/// One wave (`gate/Wave.java`).
#[derive(Clone, Debug, PartialEq)]
pub struct Wave {
    pub entities: Vec<WaveEntity>,
    pub rewards: Vec<Reward>,
    /// Wave-level attribute modifiers for every spawned mob.
    pub modifiers: Vec<AttrMod>,
    /// Ticks the player has to finish the wave before it fails.
    pub max_wave_time: u32,
    /// Ticks between the previous wave's end and this wave's start.
    pub setup_time: u32,
}

/// One endless modifier (`gate/endless/EndlessModifier.java`): after every
/// `waves` waves (1-indexed wave number), applied up to `max` times, stacking.
/// Each application adds its entities and rewards again, re-applies its wave
/// modifiers to every spawned mob, and adjusts the wave/setup times by the
/// deltas (setup floored at 0), as `EndlessGatewayEntity.startNextWave` does.
#[derive(Clone, Debug, PartialEq)]
pub struct EndlessModifier {
    pub waves: u32,
    pub max: u32,
    pub entities: Vec<WaveEntity>,
    pub rewards: Vec<Reward>,
    pub modifiers: Vec<AttrMod>,
    pub max_wave_time_delta: i32,
    pub setup_time_delta: i32,
}

impl EndlessModifier {
    /// `ApplicationMode.AfterEveryNWaves.getApplicationCount` for the
    /// 1-indexed wave number `wave`: `min(wave / waves, max)`.
    #[must_use]
    pub fn applications(&self, wave: u32) -> u32 {
        (wave / self.waves).min(self.max)
    }
}

/// An endless gateway's generator (`gate/endless/EndlessGateway.java`): a base
/// wave repeated forever, grown by its modifiers. It never completes.
#[derive(Clone, Debug, PartialEq)]
pub struct Endless {
    pub base: Wave,
    pub modifiers: Vec<EndlessModifier>,
}

impl Endless {
    /// The total applications of every endless modifier at the 1-indexed
    /// `wave`, counting re-applications: `EndlessGatewayEntity.executeModifiers`
    /// sums each modifier's `getApplicationCount`, and the synced
    /// `getModifiersApplied` is that total for the wave being fought.
    #[must_use]
    pub fn applications_applied(&self, wave: u32) -> u32 {
        self.modifiers
            .iter()
            .map(|modifier| modifier.applications(wave))
            .sum()
    }
}

/// A gateway definition (`gate/normal/NormalGateway.java`).
#[derive(Clone, Debug, PartialEq)]
pub struct Gateway {
    pub id: &'static str,
    pub size: Size,
    pub rules: Rules,
    pub waves: Vec<Wave>,
    /// Rewards paid once the last wave is done and its loot has been dropped.
    pub rewards: Vec<Reward>,
    /// The negative effects run, in order, when the gateway fails
    /// (`Gateway.failures`): the jar's `failures` list.
    pub failures: Vec<Failure>,
    /// The endless generator when the jar definition is `gateways:endless`;
    /// its `waves` list is empty and [`Gateway::wave_at`] generates each wave.
    pub endless: Option<Endless>,
    /// The jar's `boss_event` mode (`BossEventSettings`, default BOSS_BAR):
    /// a HUD bar, or an in-world name plate above the gate.
    pub boss_event: BossEventMode,
    /// The jar's `color` (`#RRGGBB`), upstream's `Gateway.color()`: the pearl
    /// and portal textures, the boss bar and the plate's bars take it. Carried
    /// as `0xRRGGBB`; the portal plane's tint stays blocked (a block display has
    /// no colour setter at this pin), the plate bars apply it as their
    /// background ARGB.
    pub color: u32,
}

impl Gateway {
    /// The effective wave at 0-indexed `index`: the fixed list's wave for a
    /// normal gateway, or the generated wave for an endless one (base wave
    /// plus, per application, each modifier's entities, rewards and wave
    /// modifiers repeated, with its time deltas accumulated per application).
    #[must_use]
    pub fn wave_at(&self, index: usize) -> Wave {
        let Some(endless) = &self.endless else {
            return self.waves.get(index).cloned().unwrap_or_else(|| Wave {
                entities: Vec::new(),
                rewards: Vec::new(),
                modifiers: Vec::new(),
                max_wave_time: 0,
                setup_time: 0,
            });
        };
        let number = index as u32 + 1;
        let mut wave = endless.base.clone();
        let mut max_time = i64::from(wave.max_wave_time);
        let mut setup = i64::from(wave.setup_time);
        for modifier in &endless.modifiers {
            for _ in 0..modifier.applications(number) {
                wave.entities.extend(modifier.entities.iter().cloned());
                wave.rewards.extend(modifier.rewards.iter().cloned());
                wave.modifiers.extend(modifier.modifiers.iter().cloned());
                max_time += i64::from(modifier.max_wave_time_delta);
                setup = (setup + i64::from(modifier.setup_time_delta)).max(0);
            }
        }
        wave.max_wave_time = u32::try_from(max_time.max(0)).unwrap_or(u32::MAX);
        wave.setup_time = u32::try_from(setup).unwrap_or(0);
        wave
    }

    /// Whether this definition is endless (`EndlessGatewayEntity.isCompleted`
    /// is always false).
    #[must_use]
    pub fn is_endless(&self) -> bool {
        self.endless.is_some()
    }

    /// The ARGB of the background row behind a plate bar: upstream's
    /// `int barColor = 0xFF000000 | state.color;`
    /// (`GatewayRenderer.submitInWorldBossBar`), the gateway's own colour made
    /// opaque. Each bar's text display carries it instead of the transparent
    /// default, and the progress glyph row is drawn over it.
    #[must_use]
    pub fn bar_background(&self) -> i32 {
        (0xFF00_0000 | self.color) as i32
    }
}

/// Why a gateway imploded (`GatewayEntity.FailureReason`), with upstream's lang
/// key. `NoSpace` is the pearl's placement refusal, not a failure of an open gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureReason {
    SpawnFailed,
    TooFar,
    TimerElapsed,
    NoNearbyPlayer,
}

impl FailureReason {
    /// The line upstream sends to the summoner (`error.gateways.*` in
    /// `assets/gateways/lang/en_us.json`): the port has no chat-component
    /// translation, so the English text is sent.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            FailureReason::SpawnFailed => {
                "The Gateway imploded because there was not enough space to spawn the next wave"
            }
            FailureReason::TooFar => "The Gateway imploded because a wave entity ran too far away",
            FailureReason::TimerElapsed => "Wave Timer Expired",
            FailureReason::NoNearbyPlayer => {
                "The Gateway imploded because there was no player nearby"
            }
        }
    }
}

/// One negative effect run when a gateway fails (`gate/Failure.java`), in the
/// definition's declared order after the reason line. Only the kinds the
/// carried jar definitions use are carried; `chanced` and `command` are gaps.
#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    /// `gateways:explosion`: a blast centred on the gateway.
    Explosion {
        strength: f32,
        fire: bool,
        block_damage: bool,
    },
    /// `gateways:mob_effect`: applied to every nearby player within the
    /// gateway's leash range.
    MobEffect {
        effect: &'static str,
        duration: u32,
        amplifier: u8,
    },
    /// `gateways:summon`: wave entities summoned around the gateway.
    Summon { kind: &'static str, count: u32 },
}

/// A source of randomness, so the spawn placement is testable without a world.
pub trait Rng {
    /// `[0, 1)`.
    fn next_f64(&mut self) -> f64;
    /// `[0, bound)`; zero when `bound` is not positive.
    fn next_below(&mut self, bound: i32) -> i32;
}

/// What the level says about a block position, for the spawn placement.
pub trait Probe {
    /// No block collision at this cell (air, a fluid, grass...).
    fn empty(&self, pos: [i32; 3]) -> bool;
    /// The lowest `y` of the level.
    fn min_y(&self) -> i32;
}

/// A small deterministic `Rng` for the glue: xorshift64*, seeded per gateway.
#[derive(Clone, Debug)]
pub struct XorShift(pub u64);

impl XorShift {
    #[must_use]
    pub fn seeded(seed: u64) -> Self {
        XorShift(seed | 1)
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

impl Rng for XorShift {
    fn next_f64(&mut self) -> f64 {
        // 53 bits of mantissa, as `java.util.Random.nextDouble` takes.
        ((self.next_u64() >> 11) as f64) * (1.0 / (1u64 << 53) as f64)
    }

    fn next_below(&mut self, bound: i32) -> i32 {
        if bound <= 0 {
            return 0;
        }
        (self.next_u64() % bound as u64) as i32
    }
}

/// What one tick sees of the world.
pub struct TickView<'a> {
    /// `Level.getNearestPlayer(this, leashRangeSq) != null`.
    pub nearby_player: bool,
    /// Distance squared to tracked mob `id`, or `None` once it is gone.
    pub distance_sq: &'a dyn Fn(u32) -> Option<f64>,
}

/// What the glue does after a tick.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// Spawn one mob of a wave at `pos`, with the wave's attribute modifiers
    /// and its declared Size NBT when it has one.
    Spawn {
        kind: &'static str,
        name: Option<&'static str>,
        pos: [f64; 3],
        modifiers: Vec<AttrMod>,
        size: Option<i32>,
        fire_ticks: Option<i32>,
        effects: Vec<EffectMod>,
        entity_modifiers: Vec<AttrMod>,
        equipment: &'static [GearPiece],
        immune_to_zombification: bool,
    },
    /// Roll an entity's loot table `rolls` times and drop what it gives; the
    /// temp entity carries `size` when declared.
    Loot {
        entity: &'static str,
        rolls: u32,
        size: Option<i32>,
    },
    /// Award experience at the gateway.
    Experience { xp: u32 },
    /// Roll a loot table `rolls` times and drop what it gives.
    LootTable { table: &'static str, rolls: u32 },
    /// Drop one reward stack from the gateway.
    Drop { item: &'static str, count: u32 },
    /// Drop one reward stack carrying component patches (a tagged spawner).
    DropTagged {
        item: &'static str,
        count: u32,
        spawn_entity: &'static str,
        display_name: &'static str,
    },
    /// Summon a completion-reward mob at `pos`.
    Summon { kind: &'static str, pos: [f64; 3] },
    /// Move an out-of-leash mob back near the gateway.
    Move { id: u32, pos: [f64; 3] },
    /// Explode at the gateway (`Failure.ExplosionFailure`).
    Explode {
        strength: f32,
        fire: bool,
        block_damage: bool,
    },
    /// Give a mob effect to the players near the gateway
    /// (`Failure.MobEffectFailure`).
    MobEffect {
        effect: &'static str,
        duration: u32,
        amplifier: u8,
    },
    /// Strike a lightning bolt at `pos`; `visual_only` is upstream's
    /// `setVisualOnly` (the bolt on the gateway is real, the one on a
    /// discarded wave mob only flashes).
    Lightning { pos: [f64; 3], visual_only: bool },
    /// Strike a visual-only bolt on tracked wave mob `id` and discard it
    /// (`spawnLightningOn(e, true)` + `e.remove(DISCARDED)`).
    LightningOnMob { id: u32 },
    /// The gateway imploded; the glue says why.
    Failed(FailureReason),
    /// The last wave is done and paid: the gateway closes.
    Completed,
}

/// The custom boss bar's view of one gateway: what the shared
/// `gateways:gateway` bar shows. Upstream gives every gateway entity its own
/// `ServerBossEvent` and redraws it each tick (`NormalGateClient` /
/// `EndlessGateClient.renderBossBar`: a wave bar, a timer bar and a status
/// line). A custom boss event is keyed by id, so the port keeps one bar, and
/// this view is what it displays: the wave's enemy fraction as value/max, and
/// the status line as the bar's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BossBarView {
    /// The current wave's enemies already killed: 0 at a wave's start, the
    /// wave's total once it is cleared (the bar fills as the wave dies).
    pub value: i32,
    /// The current wave's total enemy count (at least one, so the bar is
    /// always valid).
    pub max: i32,
    /// The status line beside the bar: the wave counter, the ticking timer
    /// and the enemies left, as the jar's `boss.gateways.*` lines render them.
    pub status: String,
}

/// A tick count as a duration: tenths of a second under a minute, minutes and
/// tenths past it (twenty ticks a second, the shape of
/// `StringUtil.formatTickDuration` at the default tick rate).
fn format_ticks(ticks: u32) -> String {
    if ticks < 1200 {
        format!("{:.1}s", f64::from(ticks) / 20.0)
    } else {
        format!("{}m {:.1}s", ticks / 1200, f64::from(ticks % 1200) / 20.0)
    }
}

/// How a gateway presents its boss event (`BossEventSettings.Mode`): the HUD
/// boss bar, or an in-world name plate above the gate. The codec default is
/// the bar; `endless/blaze` declares the name plate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BossEventMode {
    /// A `ServerBossEvent` in the player's HUD (`BOSS_BAR`, the default).
    #[default]
    Bar,
    /// An in-world plate drawn above the gateway (`NAME_PLATE`).
    NamePlate,
}

/// One progress bar on a NAME_PLATE gateway's plate: the drawn part of a
/// whole. Upstream fills each bar by its own ratio
/// (`GatewayRenderer.submitSpriteQuad`: `drawWidth = width * widthFraction`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlateBar {
    /// The part drawn filled.
    pub filled: u32,
    /// The whole the bar stands for.
    pub total: u32,
}

impl PlateBar {
    /// The bar's filled fraction, `0.0..=1.0`: a bar never draws past its whole,
    /// and an empty whole draws nothing (upstream's `Mth.clamp` of an undefined
    /// ratio draws no foreground).
    #[must_use]
    pub fn fraction(self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            self.filled.min(self.total) as f32 / self.total as f32
        }
    }
}

/// The two progress bars a NAME_PLATE gateway's plate draws under its status
/// line (`GatewayRenderer.submitInWorldBossBar`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlateBars {
    /// The wave bar: the remaining enemies while the wave is fought, the
    /// setup's elapsed part while it waits (`topBarProgress`).
    pub top: PlateBar,
    /// The timer bar: the wave timer's remaining part, or the setup's elapsed
    /// part while it waits (`bottomBarProgress`).
    pub bottom: PlateBar,
}

/// The live state of one open gateway.
#[derive(Clone, Debug)]
pub struct Gate {
    def: Gateway,
    dimension: String,
    pos: [f64; 3],
    summoner: u128,
    /// Ticks since the gateway opened (`GatewayEntity.tickCount`), for the
    /// periodic checks.
    age: u64,
    wave: usize,
    active: bool,
    ticks_active: u32,
    nearby_timer: u32,
    tracked: Vec<u32>,
    queued: VecDeque<(&'static str, u32)>,
    finished: bool,
}

impl Gate {
    /// A freshly opened gateway at `pos` (its feet), summoning player `summoner`.
    #[must_use]
    pub fn new(def: Gateway, dimension: &str, pos: [f64; 3], summoner: u128) -> Self {
        Gate {
            def,
            dimension: dimension.to_owned(),
            pos,
            summoner,
            age: 0,
            wave: 0,
            active: false,
            ticks_active: 0,
            nearby_timer: 200,
            tracked: Vec::new(),
            queued: VecDeque::new(),
            finished: false,
        }
    }

    #[must_use]
    pub fn def(&self) -> &Gateway {
        &self.def
    }

    #[must_use]
    pub fn dimension(&self) -> &str {
        &self.dimension
    }

    #[must_use]
    pub fn pos(&self) -> [f64; 3] {
        self.pos
    }

    #[must_use]
    pub fn summoner(&self) -> u128 {
        self.summoner
    }

    /// The wave being fought, or the number of waves once all are done
    /// (`GatewayEntity.getWave`).
    #[cfg(test)]
    #[must_use]
    pub fn wave(&self) -> usize {
        self.wave
    }

    #[cfg(test)]
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// The gateway has closed: completed or failed.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// The shared boss bar's view of this gateway: the current wave's enemy
    /// fraction and its status line. `None` once the gateway closed (its bar
    /// is removed with it), and for a NAME_PLATE gateway, which draws a plate
    /// instead of a bar (`createBossEvent` returns null when `drawAsName`).
    #[must_use]
    pub fn boss_bar(&self) -> Option<BossBarView> {
        if self.finished || self.def.boss_event == BossEventMode::NamePlate {
            return None;
        }
        let total = self.wave_total();
        let max = i32::try_from(total).unwrap_or(i32::MAX).max(1);
        let enemies = i32::try_from(self.tracked.len()).unwrap_or(i32::MAX);
        let value = if self.active {
            max.saturating_sub(enemies)
        } else {
            0
        };
        Some(BossBarView {
            value,
            max,
            status: self.status_line(total),
        })
    }

    /// The enemies the current wave declares in total.
    fn wave_total(&self) -> u32 {
        self.def
            .wave_at(self.wave)
            .entities
            .iter()
            .map(|entity| entity.count)
            .sum::<u32>()
    }

    /// The status line a gateway's boss event shows under its name, the jar's
    /// `boss.gateways.*` text: the wave counter, the stage's ticking timer and
    /// the enemies left. `None` once the gateway closed. The bar puts it in the
    /// bar's name; a NAME_PLATE gateway draws it as the second line of its
    /// plate (`GatewayRenderer.extractBossBarState` fills it for both kinds).
    #[must_use]
    pub fn boss_status(&self) -> Option<String> {
        if self.finished {
            return None;
        }
        Some(self.status_line(self.wave_total()))
    }

    /// The two progress bars a NAME_PLATE gateway's plate draws under its
    /// status line (`GatewayRenderer.extractBossBarState` fills them,
    /// `submitInWorldBossBar` draws them): `None` for a bar gateway or a closed
    /// one, like [`Gate::name_plate`]. While a wave is fought the top bar is
    /// its remaining enemies and the bottom bar the wave timer's remaining
    /// part; while it sets up both are the setup's elapsed part.
    #[must_use]
    pub fn plate_bars(&self) -> Option<PlateBars> {
        if self.finished || self.def.boss_event != BossEventMode::NamePlate {
            return None;
        }
        let (top, bottom) = if self.active {
            let total = self.wave_total().max(1);
            let enemies = u32::try_from(self.tracked.len()).unwrap_or(u32::MAX);
            (
                PlateBar {
                    filled: enemies,
                    total,
                },
                PlateBar {
                    filled: self.stage_ticks_left(),
                    total: self.max_wave_time().max(1),
                },
            )
        } else {
            let setup = self.setup_time().max(1);
            let elapsed = setup.saturating_sub(self.stage_ticks_left());
            let bar = PlateBar {
                filled: elapsed,
                total: setup,
            };
            (bar, bar)
        };
        Some(PlateBars { top, bottom })
    }

    /// The bar's status line, the jar's `boss.gateways.*` text: the wave
    /// counter, the stage's ticking timer and the enemies left.
    fn status_line(&self, total: u32) -> String {
        // Displayed 1-based, as `GatewayEntity.getWave() + 1`.
        let wave = self.wave + 1;
        let time = format_ticks(self.stage_ticks_left());
        if self.active {
            let enemies = self.tracked.len();
            if self.def.is_endless() {
                format!(
                    "Wave: {wave}/\u{221E} | Time Remaining: {time} | Enemies: {enemies}/{total} | Modifiers Active: {}",
                    self.modifiers_applied()
                )
            } else {
                format!(
                    "Wave: {wave}/{} | Time: {time} | Enemies: {enemies}",
                    self.def.waves.len()
                )
            }
        } else if self.def.is_endless() {
            format!("Wave {wave} starting in {time} | Enemies Incoming: {total}")
        } else if self.wave >= self.def.waves.len() {
            "Gate Completed!".to_owned()
        } else {
            format!("Wave {wave} starting in {time}")
        }
    }

    /// The endless modifiers applied at the current wave, the jar's
    /// `EndlessGatewayEntity.getModifiersApplied` (the sum of every modifier's
    /// application count, re-applications included); 0 for a normal gateway.
    fn modifiers_applied(&self) -> u32 {
        let wave = self.wave as u32 + 1;
        self.def
            .endless
            .as_ref()
            .map_or(0, |endless| endless.applications_applied(wave))
    }

    /// Ticks left in the current stage: the wave's timer while it is fought,
    /// the next wave's setup time while it waits.
    fn stage_ticks_left(&self) -> u32 {
        if self.active {
            self.max_wave_time().saturating_sub(self.ticks_active)
        } else {
            self.setup_time().saturating_sub(self.ticks_active)
        }
    }

    /// The name plate a NAME_PLATE gateway draws above itself, or `None` for a
    /// bar gateway or a closed one. Upstream titles the plate with the entity's
    /// custom name, the definition id as a translation key
    /// (`GatewayEntity`'s `id.replace(':', '.')`), which the carried lang file
    /// resolves.
    #[must_use]
    pub fn name_plate(&self) -> Option<String> {
        if self.finished || self.def.boss_event != BossEventMode::NamePlate {
            return None;
        }
        Some(self.def.id.replace(':', "."))
    }

    /// The mobs of the wave being fought.
    #[must_use]
    pub fn tracked(&self) -> &[u32] {
        &self.tracked
    }

    /// How many reward stacks are still waiting to drop.
    #[cfg(test)]
    #[must_use]
    pub fn queued(&self) -> usize {
        self.queued.len()
    }

    /// The queued reward stacks still waiting to drop, in drip order.
    #[must_use]
    pub fn queued_items(&self) -> Vec<(&'static str, u32)> {
        self.queued.iter().copied().collect()
    }

    /// Ticks since the gateway opened (`age`), for a save snapshot.
    #[must_use]
    pub fn snapshot_age(&self) -> u64 {
        self.age
    }

    /// The savable state of this gate (`GatewayEntity.addAdditionalSaveData`),
    /// with the UUIDs of its tracked mobs beside it. A finished gate has none.
    #[must_use]
    pub fn snapshot(&self, mob_uuids: impl IntoIterator<Item = u128>) -> Option<SavedGate> {
        if self.finished {
            return None;
        }
        Some(SavedGate {
            id: self.def.id.to_string(),
            dimension: self.dimension.clone(),
            pos: self.pos,
            summoner: self.summoner,
            age: self.age,
            wave: self.wave,
            active: self.active,
            ticks_active: self.ticks_active,
            nearby_timer: self.nearby_timer,
            mobs: mob_uuids.into_iter().collect(),
            queued: self
                .queued
                .iter()
                .map(|(item, count)| (item.to_string(), *count))
                .collect(),
        })
    }

    /// The ids the glue spawned for this wave.
    pub fn add_spawned(&mut self, ids: impl IntoIterator<Item = u32>) {
        self.tracked.extend(ids);
    }

    /// The glue could not spawn a wave mob: upstream fails the gate at once.
    /// Returns the effects to run (the reason line and the failure list);
    /// empty when the gate was already finished. Without a level in scope a
    /// summon uses the gateway's own position (upstream's fallback).
    pub fn spawn_failed(&mut self) -> Vec<Effect> {
        if self.finished {
            return Vec::new();
        }
        self.finished = true;
        self.failure_effects(FailureReason::SpawnFailed, None, None)
    }

    /// One server tick. `rng` places spawned mobs, `probe` reads the level.
    pub fn tick(&mut self, view: &TickView, rng: &mut dyn Rng, probe: &dyn Probe) -> Vec<Effect> {
        let mut out = Vec::new();
        if self.finished {
            return out;
        }
        self.age = self.age.saturating_add(1);

        // `GatewayEntity.tick`: an active wave past its timer fails.
        if self.active && self.ticks_active > self.max_wave_time() {
            return self.fail(FailureReason::TimerElapsed, rng, probe);
        }
        self.ticks_active = self.ticks_active.saturating_add(1);

        // No nearby player counts down a 200-tick grace period.
        if view.nearby_player {
            self.nearby_timer = 200;
        } else {
            self.nearby_timer = self.nearby_timer.saturating_sub(1);
            if self.nearby_timer == 0 {
                return self.fail(FailureReason::NoNearbyPlayer, rng, probe);
            }
        }

        // Mobs that are gone no longer hold the wave open.
        self.tracked.retain(|id| (view.distance_sq)(*id).is_some());

        // Every 20 ticks an out-of-leash mob fails the gate or is re-placed.
        if self.age.is_multiple_of(20) {
            let leash_sq = self.def.rules.leash_range_sq();
            let far: Vec<u32> = self
                .tracked
                .iter()
                .copied()
                .filter(|id| (view.distance_sq)(*id).is_some_and(|d| d > leash_sq))
                .collect();
            for id in far {
                if self.def.rules.fail_on_out_of_bounds {
                    return self.fail(FailureReason::TooFar, rng, probe);
                }
                let Some(pos) = self.spawn_position(rng, probe) else {
                    return self.fail(FailureReason::TooFar, rng, probe);
                };
                out.push(Effect::Move { id, pos });
            }
        }

        // Queued reward stacks drip out, three per fourth tick plus one per
        // hundred still queued (`GatewayEntity.getDropCount`).
        if self.age.is_multiple_of(4) && !self.queued.is_empty() {
            let per = 3 + self.queued.len() / 100;
            for _ in 0..per {
                let Some((item, count)) = self.queued.pop_front() else {
                    break;
                };
                out.push(Effect::Drop { item, count });
            }
        }

        if self.active {
            if self.tracked.is_empty() {
                // `NormalGatewayEntity.completeWave`.
                self.queue_wave_rewards();
                let finished_wave = self.def.wave_at(self.wave);
                for reward in &finished_wave.rewards {
                    match reward {
                        Reward::EntityLoot {
                            entity,
                            rolls,
                            size,
                        } => out.push(Effect::Loot {
                            entity,
                            rolls: *rolls,
                            size: *size,
                        }),
                        Reward::Experience { xp } => out.push(Effect::Experience { xp: *xp }),
                        Reward::LootTable { table, rolls } => out.push(Effect::LootTable {
                            table,
                            rolls: *rolls,
                        }),
                        Reward::Stack { .. }
                        | Reward::TaggedStack { .. }
                        | Reward::Summon { .. } => {}
                    }
                }
                self.active = false;
                self.ticks_active = 0;
                self.wave += 1;
            }
        } else if self.can_start_next_wave() {
            self.active = true;
            self.ticks_active = 0;
            let wave = self.def.wave_at(self.wave);
            for wave_entity in &wave.entities {
                for _ in 0..wave_entity.count {
                    let Some(pos) = self.spawn_position(rng, probe) else {
                        return self.fail(FailureReason::SpawnFailed, rng, probe);
                    };
                    out.push(Effect::Spawn {
                        kind: wave_entity.kind,
                        name: wave_entity.name,
                        pos,
                        modifiers: wave.modifiers.clone(),
                        size: wave_entity.size,
                        fire_ticks: wave_entity.fire_ticks,
                        effects: wave_entity.effects.clone(),
                        entity_modifiers: wave_entity.mods.clone(),
                        equipment: wave_entity.equipment,
                        immune_to_zombification: wave_entity.immune_to_zombification,
                    });
                }
            }
        } else if self.is_completed() {
            // `NormalGatewayEntity.completeGateway`.
            self.finished = true;
            for reward in &self.def.rewards {
                match reward {
                    Reward::Summon { kind, count } => {
                        for _ in 0..*count {
                            let pos = self.spawn_position(rng, probe).unwrap_or(self.pos);
                            out.push(Effect::Summon { kind, pos });
                        }
                    }
                    Reward::EntityLoot {
                        entity,
                        rolls,
                        size,
                    } => out.push(Effect::Loot {
                        entity,
                        rolls: *rolls,
                        size: *size,
                    }),
                    Reward::Experience { xp } => out.push(Effect::Experience { xp: *xp }),
                    Reward::LootTable { table, rolls } => out.push(Effect::LootTable {
                        table,
                        rolls: *rolls,
                    }),
                    Reward::TaggedStack {
                        item,
                        count,
                        spawn_entity,
                        display_name,
                    } => out.push(Effect::DropTagged {
                        item,
                        count: *count,
                        spawn_entity,
                        display_name,
                    }),
                    Reward::Stack { .. } => {}
                }
            }
            out.push(Effect::Completed);
        }
        out
    }

    /// `GatewayEntity.canStartNextWave`: the setup time has elapsed and another
    /// wave is left. An endless gateway always has another wave
    /// (`EndlessGatewayEntity` never completes).
    fn can_start_next_wave(&self) -> bool {
        self.ticks_active > self.setup_time()
            && (self.def.is_endless() || self.wave < self.def.waves.len())
    }

    /// `NormalGatewayEntity.isCompleted`; always false for an endless gateway.
    fn is_completed(&self) -> bool {
        !self.def.is_endless() && self.queued.is_empty() && self.wave >= self.def.waves.len()
    }

    /// `GatewayEntity.getSetupTime` for the wave about to start.
    fn setup_time(&self) -> u32 {
        self.def.wave_at(self.wave).setup_time
    }

    /// `GatewayEntity.getMaxWaveTime` for the wave being fought.
    fn max_wave_time(&self) -> u32 {
        self.def.wave_at(self.wave).max_wave_time
    }

    /// `Wave.spawnRewards`: split each stack into copies of at most four.
    fn queue_wave_rewards(&mut self) {
        let wave = self.def.wave_at(self.wave);
        for reward in &wave.rewards {
            if let Reward::Stack { item, count } = reward {
                for (item, count) in split_stack(item, *count) {
                    self.queued.push_back((item, count));
                }
            }
        }
    }

    /// `SpawnAlgorithms.open_field` against `probe`.
    #[must_use]
    pub fn spawn_position(&self, rng: &mut dyn Rng, probe: &dyn Probe) -> Option<[f64; 3]> {
        let (width, _) = self.def.size.dims();
        let range = width / 2.0 + self.def.rules.spawn_range;
        let scale = self.def.size.scale();
        let leash_sq = self.def.rules.leash_range_sq();
        let min_y = probe.min_y();
        // `SpawnAlgorithms.MAX_SPAWN_TRIES`.
        for _ in 0..15 {
            let x = self.pos[0] + triangular(rng) * range + 0.5;
            let mut y = self.pos[1] + f64::from(rng.next_below(3 * scale as i32) + 1);
            let z = self.pos[2] + triangular(rng) * range + 0.5;

            // Descend to the floor while the block below is empty.
            while y > f64::from(min_y) && probe.empty([floor(x), floor(y) - 1, floor(z)]) {
                y -= 1.0;
            }
            // Ascend until the mob fits (a two-block body).
            let mut lifted = 0;
            while !fits(probe, [floor(x), floor(y), floor(z)]) && lifted < 24 {
                y += 1.0;
                lifted += 1;
            }
            if !fits(probe, [floor(x), floor(y), floor(z)]) {
                continue;
            }
            let dx = x - self.pos[0];
            let dy = y - self.pos[1];
            let dz = z - self.pos[2];
            if dx * dx + dy * dy + dz * dz > leash_sq {
                continue;
            }
            return Some([x, y, z]);
        }
        None
    }
}

/// `(rng - rng)`: the triangular offset `open_field` draws.
fn triangular(rng: &mut dyn Rng) -> f64 {
    rng.next_f64() - rng.next_f64()
}

fn floor(v: f64) -> i32 {
    v.floor() as i32
}

/// Whether a two-block-tall body fits at this cell: the cell and the one above
/// are both collision-free.
fn fits(probe: &dyn Probe, pos: [i32; 3]) -> bool {
    probe.empty(pos) && probe.empty([pos[0], pos[1] + 1, pos[2]])
}

impl Gate {
    fn fail(&mut self, reason: FailureReason, rng: &mut dyn Rng, probe: &dyn Probe) -> Vec<Effect> {
        self.finished = true;
        self.failure_effects(reason, Some(rng), Some(probe))
    }

    /// The reason line, the bolts and then the definition's failure list, in
    /// order, as `GatewayEntity.onFailure` runs them: the message, a real
    /// lightning bolt on the gateway, a visual-only bolt on every remaining
    /// wave mob (which is then discarded, when the rules say so), and the
    /// declared failures. `rng`/`probe` place a summon; without a level in
    /// scope (the glue's failed spawn) a summon falls back to the gateway's
    /// own position, which is upstream's own fallback.
    fn failure_effects(
        &self,
        reason: FailureReason,
        mut rng: Option<&mut dyn Rng>,
        probe: Option<&dyn Probe>,
    ) -> Vec<Effect> {
        let mut out = vec![
            Effect::Failed(reason),
            // `spawnLightningOn(this, false)`.
            Effect::Lightning {
                pos: self.pos,
                visual_only: false,
            },
        ];
        if self.def.rules.remove_on_failure {
            // `spawnLightningOn(e, true)` for each remaining wave mob, then
            // its discard. The bolt is visual-only: no fire, no damage.
            out.extend(
                self.tracked
                    .iter()
                    .map(|id| Effect::LightningOnMob { id: *id }),
            );
        }
        for failure in &self.def.failures {
            match failure {
                Failure::Explosion {
                    strength,
                    fire,
                    block_damage,
                } => out.push(Effect::Explode {
                    strength: *strength,
                    fire: *fire,
                    block_damage: *block_damage,
                }),
                Failure::MobEffect {
                    effect,
                    duration,
                    amplifier,
                } => out.push(Effect::MobEffect {
                    effect,
                    duration: *duration,
                    amplifier: *amplifier,
                }),
                Failure::Summon { kind, count } => {
                    for _ in 0..*count {
                        let pos = match (rng.as_deref_mut(), probe) {
                            (Some(rng), Some(probe)) => {
                                self.spawn_position(rng, probe).unwrap_or(self.pos)
                            }
                            _ => self.pos,
                        };
                        out.push(Effect::Summon { kind, pos });
                    }
                }
            }
        }
        out
    }
}

/// `Wave.spawnRewards`' split: every stack over four becomes copies of four.
#[must_use]
pub fn split_stack(item: &'static str, count: u32) -> Vec<(&'static str, u32)> {
    let mut out = Vec::new();
    let mut left = count;
    while left > 4 {
        out.push((item, 4));
        left -= 4;
    }
    if left > 0 {
        out.push((item, left));
    }
    out
}

/// One open gateway's savable state: the fields upstream's
/// `GatewayEntity.addAdditionalSaveData` writes, as this port's record holds
/// them (its position and dimension included, because a record is not saved
/// with a chunk), plus the gate's age. `lives` is upstream's too, but this
/// port carries infinite lives already, so it is not stored.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedGate {
    /// The gateway definition id (`gate` upstream).
    pub id: String,
    /// The dimension the gate stands in.
    pub dimension: String,
    /// The gate's feet.
    pub pos: [f64; 3],
    /// The summoning player's UUID (`summoner` upstream).
    pub summoner: u128,
    /// Ticks since the gateway opened.
    pub age: u64,
    /// Index of the wave being fought.
    pub wave: usize,
    /// Whether that wave's mobs are spawned and being fought.
    pub active: bool,
    /// Ticks in the current wave stage (setup or fight).
    pub ticks_active: u32,
    /// Ticks left before the no-nearby-player grace fails the gate.
    pub nearby_timer: u32,
    /// UUIDs of the wave mobs being fought (`wave_entities` upstream); raw
    /// entity ids do not survive a reload, UUIDs do.
    pub mobs: Vec<u128>,
    /// Reward stacks still waiting to drop (`queued_stacks` upstream), split
    /// as queued.
    pub queued: Vec<(String, u32)>,
}

/// The save file's first line and format version.
pub const SAVE_HEADER: &str = "gateways-save 1";

/// The whole save file for `gates`: the header, then one line per gate.
/// Positions travel as hex bit patterns, so they round-trip exactly.
#[must_use]
pub fn encode_save(gates: &[SavedGate]) -> String {
    let mut out = String::from(SAVE_HEADER);
    out.push('\n');
    for gate in gates {
        let mut line = String::from("gate");
        line.push(' ');
        line.push_str(&gate.id);
        line.push(' ');
        line.push_str(&gate.dimension);
        for axis in gate.pos {
            line.push(' ');
            line.push_str(&format!("{:016x}", axis.to_bits()));
        }
        line.push_str(&format!(
            " {} {} {} {} {} {} {} {}",
            gate.summoner,
            gate.age,
            gate.wave,
            u8::from(gate.active),
            gate.ticks_active,
            gate.nearby_timer,
            join_numbers(&gate.mobs),
            join_queued(&gate.queued),
        ));
        out.push_str(&line);
        out.push('\n');
    }
    out
}

fn join_numbers(values: &[u128]) -> String {
    if values.is_empty() {
        "-".to_string()
    } else {
        values
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    }
}

fn join_queued(values: &[(String, u32)]) -> String {
    if values.is_empty() {
        "-".to_string()
    } else {
        values
            .iter()
            .map(|(item, count)| format!("{item}:{count}"))
            .collect::<Vec<_>>()
            .join(",")
    }
}

/// Parse a save file. `None` refuses the WHOLE file: a bad header, an unknown
/// version, or any malformed line (a partial write must never restore half a
/// gate). A well-formed line naming an unknown gate still parses; skipping it
/// is [`restore_gate`]'s call, as upstream removes an invalid gate.
#[must_use]
pub fn decode_save(text: &str) -> Option<Vec<SavedGate>> {
    let mut lines = text.lines();
    if lines.next()? != SAVE_HEADER {
        return None;
    }
    let mut gates = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        gates.push(decode_gate(line)?);
    }
    Some(gates)
}

fn decode_gate(line: &str) -> Option<SavedGate> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.len() != 14 || fields[0] != "gate" {
        return None;
    }
    let pos = [
        decode_coord(fields[3])?,
        decode_coord(fields[4])?,
        decode_coord(fields[5])?,
    ];
    let mobs = if fields[12] == "-" {
        Vec::new()
    } else {
        fields[12]
            .split(',')
            .map(|part| part.parse::<u128>().ok())
            .collect::<Option<Vec<_>>>()?
    };
    let queued = if fields[13] == "-" {
        Vec::new()
    } else {
        let mut stacks = Vec::new();
        for part in fields[13].split(',') {
            // The count hangs off the LAST colon: the item id itself is
            // namespaced (`minecraft:hay_block:4`).
            let (item, count) = part.rsplit_once(':')?;
            let count: u32 = count.parse().ok()?;
            if count == 0 || item.is_empty() {
                return None;
            }
            stacks.push((item.to_string(), count));
        }
        stacks
    };
    Some(SavedGate {
        id: fields[1].to_string(),
        dimension: fields[2].to_string(),
        pos,
        summoner: fields[6].parse().ok()?,
        age: fields[7].parse().ok()?,
        wave: fields[8].parse().ok()?,
        active: match fields[9] {
            "0" => false,
            "1" => true,
            _ => return None,
        },
        ticks_active: fields[10].parse().ok()?,
        nearby_timer: fields[11].parse().ok()?,
        mobs,
        queued,
    })
}

fn decode_coord(text: &str) -> Option<f64> {
    let value = f64::from_bits(u64::from_str_radix(text, 16).ok()?);
    value.is_finite().then_some(value)
}

/// Rebuild a gate from its saved state, with its wave mobs' UUIDs still
/// unresolved beside it. `None` skips the gate: an unknown definition, a wave
/// index past its waves, or a queued stack the definition never pays
/// (upstream removes an invalid gate rather than resuming it).
#[must_use]
pub fn restore_gate(saved: &SavedGate) -> Option<(Gate, Vec<u128>)> {
    let def = gateway(&saved.id)?;
    if !def.is_endless() && saved.wave > def.waves.len() {
        return None;
    }
    // Every stack reward the definition can pay, endless base and modifiers
    // included (an endless gate's queued stacks come from the same Reward
    // kinds whichever wave paid them).
    let mut stack_rewards: Vec<&Reward> = def
        .waves
        .iter()
        .flat_map(|wave| &wave.rewards)
        .chain(&def.rewards)
        .collect();
    if let Some(endless) = &def.endless {
        stack_rewards.extend(&endless.base.rewards);
        for modifier in &endless.modifiers {
            stack_rewards.extend(&modifier.rewards);
        }
    }
    let pays = |item: &str| {
        stack_rewards
            .iter()
            .any(|reward| matches!(reward, Reward::Stack { item: paid, .. } if *paid == item))
    };
    let mut queued = VecDeque::new();
    for (item, count) in &saved.queued {
        if !pays(item) {
            return None;
        }
        // The validated name is the definition's own static string.
        let known = stack_rewards.iter().find_map(|reward| match reward {
            Reward::Stack { item: paid, .. } if *paid == item.as_str() => Some(*paid),
            _ => None,
        })?;
        queued.push_back((known, *count));
    }
    let mut gate = Gate::new(def, &saved.dimension, saved.pos, saved.summoner);
    gate.age = saved.age;
    gate.wave = saved.wave;
    gate.active = saved.active;
    gate.ticks_active = saved.ticks_active;
    gate.nearby_timer = saved.nearby_timer;
    gate.queued = queued;
    Some((gate, saved.mobs.clone()))
}

/// The carried gateway for `id`, or `None` for an id this slice does not carry.
#[must_use]
pub fn gateway(id: &str) -> Option<Gateway> {
    match id {
        EMERALD_GROVE => Some(emerald_grove()),
        BASIC_BLAZE => Some(basic_blaze()),
        BASIC_SLIME => Some(basic_slime()),
        BASIC_ENDERMAN => Some(basic_enderman()),
        OVERWORLD_NIGHTS => Some(overworldian_nights()),
        HELLISH_FORTRESS => Some(hellish_fortress()),
        ENDLESS_BLAZE => Some(endless_blaze()),
        _ => None,
    }
}

/// `data/gateways/gateways/basic/blaze.json`, carried verbatim: five blaze
/// waves with wave-level attribute modifiers (the `apothic_attributes` one has
/// no registered attribute at this pin and applies as a no-op in the glue),
/// `entity_loot` rewards and a 500-xp final wave. No rules or failures are
/// declared in the jar file, so the defaults stand as for emerald_grove.
#[must_use]
pub fn basic_blaze() -> Gateway {
    fn blaze(count: u32) -> WaveEntity {
        WaveEntity {
            kind: "minecraft:blaze",
            size: None,
            fire_ticks: None,
            effects: Vec::new(),
            mods: Vec::new(),
            equipment: &[],
            immune_to_zombification: false,
            count,
            name: None,
        }
    }
    fn loot(rolls: u32) -> Reward {
        Reward::EntityLoot {
            entity: "minecraft:blaze",
            rolls,
            size: None,
        }
    }
    fn mods(max_health: f64, armor: f64, attack: f64, kb: f64, speed: f64) -> Vec<AttrMod> {
        vec![
            AttrMod {
                attribute: "minecraft:generic.max_health",
                operation: AttrOp::AddMultipliedTotal,
                value: max_health,
            },
            AttrMod {
                attribute: "minecraft:generic.armor",
                operation: AttrOp::AddValue,
                value: armor,
            },
            AttrMod {
                attribute: "minecraft:generic.attack_damage",
                operation: AttrOp::AddMultipliedTotal,
                value: attack,
            },
            AttrMod {
                attribute: "apothic_attributes:projectile_damage",
                operation: AttrOp::AddMultipliedTotal,
                value: attack,
            },
            AttrMod {
                attribute: "minecraft:generic.knockback_resistance",
                operation: AttrOp::AddValue,
                value: kb,
            },
            AttrMod {
                attribute: "minecraft:generic.movement_speed",
                operation: AttrOp::AddMultipliedTotal,
                value: speed,
            },
        ]
    }
    Gateway {
        id: BASIC_BLAZE,
        size: Size::Small,
        rules: Rules::default(),
        waves: vec![
            Wave {
                entities: vec![blaze(3)],
                rewards: vec![loot(10)],
                modifiers: vec![],
                max_wave_time: 800,
                setup_time: 100,
            },
            Wave {
                entities: vec![blaze(4)],
                rewards: vec![loot(15)],
                modifiers: mods(0.15, 2.0, 0.15, 0.05, 0.05),
                max_wave_time: 800,
                setup_time: 150,
            },
            Wave {
                entities: vec![blaze(5)],
                rewards: vec![loot(20)],
                modifiers: mods(0.2, 3.0, 0.2, 0.15, 0.1),
                max_wave_time: 800,
                setup_time: 200,
            },
            Wave {
                entities: vec![blaze(6)],
                rewards: vec![loot(25)],
                modifiers: mods(0.25, 5.0, 0.3, 0.15, 0.15),
                max_wave_time: 1000,
                setup_time: 280,
            },
            Wave {
                entities: vec![blaze(7)],
                rewards: vec![Reward::Experience { xp: 500 }],
                modifiers: mods(0.35, 5.0, 0.5, 0.2, 0.15),
                max_wave_time: 1200,
                setup_time: 340,
            },
        ],
        rewards: vec![loot(75)],
        failures: Vec::new(),
        endless: None,
        boss_event: BossEventMode::Bar,
        color: 0x00FF_FF84,
    }
}

/// `data/gateways/gateways/basic/slime.json`, carried verbatim except that the
/// per-entity apothic modifiers (no such attributes registered at this pin;
/// refused at application like blaze's) and the translate/color name
/// components (plain names ride, as emerald's do) are recorded deviations.
/// Every wave entity declares `finalize_spawn: false` upstream; the glue's
/// `/summon`-semantics spawn never finalizes, so the Size NBT rides as-is.
#[must_use]
pub fn basic_slime() -> Gateway {
    fn slime(count: u32, size: i32, name: Option<&'static str>) -> WaveEntity {
        WaveEntity {
            kind: "minecraft:slime",
            count,
            name,
            size: Some(size),
            fire_ticks: None,
            effects: Vec::new(),
            mods: Vec::new(),
            equipment: &[],
            immune_to_zombification: false,
        }
    }
    fn loot(rolls: u32) -> Reward {
        Reward::EntityLoot {
            entity: "minecraft:slime",
            rolls,
            size: Some(0),
        }
    }
    fn mods(max_health: f64, armor: f64, attack: f64, kb: f64, speed: f64) -> Vec<AttrMod> {
        vec![
            AttrMod {
                attribute: "generic.max_health",
                operation: AttrOp::AddMultipliedTotal,
                value: max_health,
            },
            AttrMod {
                attribute: "generic.armor",
                operation: AttrOp::AddValue,
                value: armor,
            },
            AttrMod {
                attribute: "generic.attack_damage",
                operation: AttrOp::AddMultipliedTotal,
                value: attack,
            },
            AttrMod {
                attribute: "generic.knockback_resistance",
                operation: AttrOp::AddValue,
                value: kb,
            },
            AttrMod {
                attribute: "generic.movement_speed",
                operation: AttrOp::AddMultipliedTotal,
                value: speed,
            },
        ]
    }
    Gateway {
        id: BASIC_SLIME,
        size: Size::Small,
        rules: Rules::default(),
        waves: vec![
            Wave {
                entities: vec![slime(3, 1, None)],
                rewards: vec![loot(5)],
                modifiers: vec![],
                max_wave_time: 800,
                setup_time: 100,
            },
            Wave {
                entities: vec![slime(3, 3, None)],
                rewards: vec![loot(7)],
                modifiers: mods(0.15, 2.0, 0.15, 0.05, 0.05),
                max_wave_time: 800,
                setup_time: 150,
            },
            Wave {
                entities: vec![slime(3, 3, Some("Acidic Slime"))],
                rewards: vec![loot(15)],
                modifiers: mods(0.15, 2.0, 0.1, 0.15, 0.1),
                max_wave_time: 1200,
                setup_time: 200,
            },
            Wave {
                entities: vec![slime(3, 3, Some("Magicbane Slime"))],
                rewards: vec![loot(12)],
                modifiers: mods(0.15, 2.0, 0.1, 0.1, 0.1),
                max_wave_time: 1800,
                setup_time: 280,
            },
            Wave {
                entities: vec![
                    slime(1, 7, Some("Huge Slime")),
                    slime(2, 3, Some("Magicbane Slime")),
                    slime(2, 3, Some("Acidic Slime")),
                ],
                rewards: vec![Reward::Experience { xp: 500 }],
                modifiers: vec![
                    AttrMod {
                        attribute: "generic.armor",
                        operation: AttrOp::AddValue,
                        value: 4.0,
                    },
                    AttrMod {
                        attribute: "generic.knockback_resistance",
                        operation: AttrOp::AddValue,
                        value: 0.2,
                    },
                ],
                max_wave_time: 2600,
                setup_time: 200,
            },
        ],
        rewards: vec![loot(75)],
        failures: Vec::new(),
        endless: None,
        boss_event: BossEventMode::Bar,
        color: 0x0033_AE53,
    }
}

/// `data/gateways/gateways/basic/enderman.json`, carried verbatim except that
/// the flaming enderman's apothic fire_damage modifier is recorded data the
/// glue's application refuses (no such attribute registered at this pin),
/// and its name rides as plain text (emerald precedent). Its Fire NBT and
/// fire_resistance effect ride the summon/effect routes; `finalize_spawn:
/// false` is the summon default.
#[must_use]
pub fn basic_enderman() -> Gateway {
    fn man(count: u32) -> WaveEntity {
        WaveEntity {
            kind: "minecraft:enderman",
            count,
            name: None,
            size: None,
            fire_ticks: None,
            effects: Vec::new(),
            mods: Vec::new(),
            equipment: &[],
            immune_to_zombification: false,
        }
    }
    fn loot(rolls: u32) -> Reward {
        Reward::EntityLoot {
            entity: "minecraft:enderman",
            rolls,
            size: None,
        }
    }
    fn mods(max_health: f64, armor: f64, attack: f64, kb: f64) -> Vec<AttrMod> {
        vec![
            AttrMod {
                attribute: "generic.max_health",
                operation: AttrOp::AddMultipliedTotal,
                value: max_health,
            },
            AttrMod {
                attribute: "generic.armor",
                operation: AttrOp::AddValue,
                value: armor,
            },
            AttrMod {
                attribute: "generic.attack_damage",
                operation: AttrOp::AddMultipliedTotal,
                value: attack,
            },
            AttrMod {
                attribute: "generic.knockback_resistance",
                operation: AttrOp::AddValue,
                value: kb,
            },
            AttrMod {
                attribute: "generic.movement_speed",
                operation: AttrOp::AddMultipliedTotal,
                value: -0.2,
            },
        ]
    }
    Gateway {
        id: BASIC_ENDERMAN,
        size: Size::Small,
        rules: Rules::default(),
        waves: vec![
            Wave {
                entities: vec![man(3)],
                rewards: vec![loot(15)],
                modifiers: vec![AttrMod {
                    attribute: "generic.movement_speed",
                    operation: AttrOp::AddMultipliedTotal,
                    value: -0.2,
                }],
                max_wave_time: 800,
                setup_time: 100,
            },
            Wave {
                entities: vec![man(3)],
                rewards: vec![loot(25)],
                modifiers: mods(0.15, 2.0, 0.15, 0.05),
                max_wave_time: 1200,
                setup_time: 150,
            },
            Wave {
                entities: vec![man(4)],
                rewards: vec![loot(35)],
                modifiers: mods(0.2, 3.0, 0.2, 0.15),
                max_wave_time: 1400,
                setup_time: 200,
            },
            Wave {
                entities: vec![man(4)],
                rewards: vec![loot(45)],
                modifiers: mods(0.25, 5.0, 0.3, 0.15),
                max_wave_time: 1600,
                setup_time: 280,
            },
            Wave {
                entities: vec![
                    WaveEntity {
                        kind: "minecraft:enderman",
                        count: 1,
                        name: Some("Flaming Enderman"),
                        size: None,
                        fire_ticks: Some(32767),
                        effects: vec![EffectMod {
                            effect: "minecraft:fire_resistance",
                            amplifier: 0,
                        }],
                        mods: vec![
                            AttrMod {
                                attribute: "apothic_attributes:fire_damage",
                                operation: AttrOp::AddValue,
                                value: 4.0,
                            },
                            AttrMod {
                                attribute: "generic.max_health",
                                operation: AttrOp::AddValue,
                                value: 8.0,
                            },
                        ],
                        equipment: &[],
                        immune_to_zombification: false,
                    },
                    man(3),
                ],
                rewards: vec![Reward::Experience { xp: 500 }],
                modifiers: mods(0.35, 5.0, 0.5, 0.2),
                max_wave_time: 2000,
                setup_time: 340,
            },
        ],
        rewards: vec![loot(100)],
        failures: Vec::new(),
        endless: None,
        boss_event: BossEventMode::Bar,
        color: 0x0066_2266,
    }
}

/// `data/gateways/gateways/hellish_fortress.json`, carried verbatim except
/// the apothic modifiers (recorded data the glue's application refuses) and
/// the named entities' translate/color names (plain names ride). The jar
/// declares no rules object, so every rule takes the codec default. Its
/// failure effects (explosion, blaze summons) stay uncarried as for every
/// definition.
#[must_use]
pub fn hellish_fortress() -> Gateway {
    fn mob(kind: &'static str, count: u32) -> WaveEntity {
        WaveEntity {
            kind,
            count,
            name: None,
            size: None,
            fire_ticks: None,
            effects: Vec::new(),
            mods: Vec::new(),
            equipment: &[],
            immune_to_zombification: false,
        }
    }
    fn ranger(count: u32) -> WaveEntity {
        WaveEntity {
            kind: "minecraft:wither_skeleton",
            count,
            name: Some("Withered Ranger"),
            size: None,
            fire_ticks: None,
            effects: Vec::new(),
            mods: vec![AttrMod {
                attribute: "apothic_attributes:arrow_damage",
                operation: AttrOp::AddMultipliedBase,
                value: 0.2,
            }],
            equipment: CHAIN_WITH_BOW,
            immune_to_zombification: false,
        }
    }
    fn loot(entity: &'static str, rolls: u32) -> Reward {
        Reward::EntityLoot {
            entity,
            rolls,
            size: None,
        }
    }
    fn amod(attribute: &'static str, value: f64) -> AttrMod {
        AttrMod {
            attribute,
            operation: AttrOp::AddMultipliedTotal,
            value,
        }
    }
    fn aval(attribute: &'static str, value: f64) -> AttrMod {
        AttrMod {
            attribute,
            operation: AttrOp::AddValue,
            value,
        }
    }
    Gateway {
        id: HELLISH_FORTRESS,
        size: Size::Large,
        rules: Rules::default(),
        waves: vec![
            Wave {
                entities: vec![
                    mob("minecraft:zombified_piglin", 5),
                    mob("minecraft:wither_skeleton", 3),
                ],
                rewards: vec![
                    loot("minecraft:zombified_piglin", 10),
                    loot("minecraft:wither_skeleton", 10),
                ],
                modifiers: vec![],
                max_wave_time: 600,
                setup_time: 100,
            },
            Wave {
                entities: vec![
                    mob("minecraft:zombified_piglin", 8),
                    mob("minecraft:wither_skeleton", 5),
                    mob("minecraft:blaze", 3),
                ],
                rewards: vec![
                    loot("minecraft:zombified_piglin", 15),
                    loot("minecraft:wither_skeleton", 15),
                    loot("minecraft:blaze", 10),
                ],
                modifiers: vec![
                    amod("generic.max_health", 0.1),
                    amod("generic.movement_speed", 0.05),
                    aval("apothic_attributes:fire_damage", 2.0),
                ],
                max_wave_time: 1200,
                setup_time: 200,
            },
            Wave {
                entities: vec![
                    mob("minecraft:zombified_piglin", 8),
                    mob("minecraft:wither_skeleton", 5),
                    ranger(3),
                    mob("minecraft:blaze", 3),
                ],
                rewards: vec![
                    loot("minecraft:zombified_piglin", 15),
                    loot("minecraft:wither_skeleton", 30),
                    loot("minecraft:blaze", 15),
                ],
                modifiers: vec![
                    amod("generic.max_health", 0.15),
                    amod("generic.movement_speed", 0.05),
                    aval("apothic_attributes:fire_damage", 3.0),
                    aval("apothic_attributes:arrow_damage", 0.1),
                    aval("apothic_attributes:life_steal", 0.1),
                ],
                max_wave_time: 1600,
                setup_time: 400,
            },
            Wave {
                entities: vec![
                    WaveEntity {
                        kind: "minecraft:piglin_brute",
                        count: 1,
                        name: Some("Butcher"),
                        size: None,
                        fire_ticks: None,
                        effects: Vec::new(),
                        mods: vec![
                            aval("generic.max_health", 30.0),
                            aval("apothic_attributes:armor_shred", 0.5),
                            aval("apothic_attributes:prot_shred", 0.25),
                            aval("generic.attack_knockback", 2.5),
                            aval("generic.knockback_resistance", 0.25),
                            aval("apothic_attributes:life_steal", 0.1),
                        ],
                        equipment: GOLD_WITH_AXE,
                        immune_to_zombification: true,
                    },
                    ranger(5),
                    mob("minecraft:blaze", 3),
                ],
                rewards: vec![
                    loot("minecraft:piglin_brute", 20),
                    loot("minecraft:wither_skeleton", 40),
                    loot("minecraft:blaze", 40),
                ],
                modifiers: vec![
                    amod("generic.max_health", 0.25),
                    aval("generic.knockback_resistance", 0.5),
                    aval("generic.armor", 3.0),
                    aval("apothic_attributes:fire_damage", 4.0),
                    aval("apothic_attributes:life_steal", 0.1),
                ],
                max_wave_time: 2400,
                setup_time: 400,
            },
        ],
        rewards: vec![
            Reward::LootTable {
                table: "minecraft:chests/nether_bridge",
                rolls: 10,
            },
            Reward::TaggedStack {
                item: "minecraft:spawner",
                count: 1,
                spawn_entity: "minecraft:wither_skeleton",
                display_name: "Wither Skeleton Spawner",
            },
        ],
        failures: vec![
            Failure::Explosion {
                strength: 4.0,
                fire: true,
                block_damage: true,
            },
            Failure::Summon {
                kind: "minecraft:blaze",
                count: 2,
            },
        ],
        endless: None,
        boss_event: BossEventMode::Bar,
        color: 0x00CF_352E,
    }
}

/// `data/gateways/gateways/overworldian_nights.json`, carried verbatim except
/// the apothic wave modifiers (recorded data the glue's application refuses)
/// and the legionnaire's translate/color name (plain name rides). Its only
/// declared rule is `allow_discarding: true`; the failure effects (blindness,
/// witch summons) stay uncarried as for every definition.
#[must_use]
pub fn overworldian_nights() -> Gateway {
    fn mob(kind: &'static str, count: u32, name: Option<&'static str>) -> WaveEntity {
        WaveEntity {
            kind,
            count,
            name,
            size: None,
            fire_ticks: None,
            effects: Vec::new(),
            mods: Vec::new(),
            equipment: &[],
            immune_to_zombification: false,
        }
    }
    fn loot(entity: &'static str, rolls: u32) -> Reward {
        Reward::EntityLoot {
            entity,
            rolls,
            size: None,
        }
    }
    fn amod(attribute: &'static str, value: f64) -> AttrMod {
        AttrMod {
            attribute,
            operation: AttrOp::AddMultipliedTotal,
            value,
        }
    }
    fn aval(attribute: &'static str, value: f64) -> AttrMod {
        AttrMod {
            attribute,
            operation: AttrOp::AddValue,
            value,
        }
    }
    Gateway {
        id: OVERWORLD_NIGHTS,
        size: Size::Medium,
        rules: Rules {
            allow_discarding: true,
            ..Rules::default()
        },
        waves: vec![
            Wave {
                entities: vec![
                    mob("minecraft:zombie", 5, None),
                    mob("minecraft:skeleton", 3, None),
                    mob("minecraft:spider", 1, None),
                    mob("minecraft:creeper", 1, None),
                ],
                rewards: vec![
                    loot("minecraft:zombie", 10),
                    loot("minecraft:skeleton", 10),
                    loot("minecraft:spider", 5),
                    loot("minecraft:creeper", 5),
                ],
                modifiers: vec![],
                max_wave_time: 1000,
                setup_time: 100,
            },
            Wave {
                entities: vec![
                    mob("minecraft:zombie", 8, None),
                    mob("minecraft:skeleton", 5, None),
                    mob("minecraft:spider", 3, None),
                    mob("minecraft:creeper", 2, None),
                    mob("minecraft:witch", 1, None),
                ],
                rewards: vec![
                    loot("minecraft:zombie", 15),
                    loot("minecraft:skeleton", 15),
                    loot("minecraft:spider", 10),
                    loot("minecraft:creeper", 10),
                    loot("minecraft:witch", 10),
                ],
                modifiers: vec![
                    amod("generic.max_health", 0.1),
                    amod("generic.movement_speed", 0.05),
                ],
                max_wave_time: 1000,
                setup_time: 400,
            },
            Wave {
                entities: vec![
                    mob("minecraft:zombie", 8, None),
                    mob("minecraft:skeleton", 5, None),
                    mob("minecraft:spider", 3, None),
                    mob("minecraft:creeper", 2, None),
                    mob("minecraft:witch", 1, None),
                ],
                rewards: vec![
                    loot("minecraft:zombie", 15),
                    loot("minecraft:skeleton", 15),
                    loot("minecraft:spider", 15),
                    loot("minecraft:creeper", 15),
                    loot("minecraft:witch", 25),
                ],
                modifiers: vec![
                    amod("generic.max_health", 0.15),
                    amod("generic.movement_speed", 0.05),
                    aval("generic.attack_damage", 2.5),
                    aval("apothic_attributes:arrow_damage", 0.1),
                    aval("apothic_attributes:life_steal", 0.1),
                ],
                max_wave_time: 1600,
                setup_time: 400,
            },
            Wave {
                entities: vec![
                    mob("minecraft:zombie", 5, Some("Undead Legionnaire")),
                    mob("minecraft:skeleton", 3, None),
                    mob("minecraft:creeper", 2, None),
                    mob("minecraft:witch", 1, None),
                ],
                rewards: vec![
                    loot("minecraft:zombie", 20),
                    loot("minecraft:skeleton", 20),
                    loot("minecraft:spider", 20),
                    loot("minecraft:creeper", 20),
                    loot("minecraft:witch", 30),
                ],
                modifiers: vec![
                    amod("generic.max_health", 0.25),
                    aval("generic.knockback_resistance", 0.5),
                    aval("generic.armor", 3.0),
                    aval("generic.attack_damage", 3.0),
                    aval("apothic_attributes:armor_pierce", 3.0),
                    aval("apothic_attributes:life_steal", 0.1),
                ],
                max_wave_time: 2000,
                setup_time: 400,
            },
        ],
        rewards: vec![Reward::LootTable {
            table: "minecraft:chests/simple_dungeon",
            rolls: 10,
        }],
        failures: vec![
            Failure::MobEffect {
                effect: "minecraft:blindness",
                duration: 400,
                amplifier: 0,
            },
            Failure::Summon {
                kind: "minecraft:witch",
                count: 2,
            },
        ],
        endless: None,
        boss_event: BossEventMode::Bar,
        color: 0x005C_54A4,
    }
}

/// `data/gateways/gateways/endless/blaze.json`, carried verbatim: a base wave
/// of three blazes (setup 100, max 800, loot 10) grown by two endless
/// modifiers — every third wave (max 10 times) +3 blazes, +10 loot rolls,
/// setup -10, max time -40; every fifth wave (max 3 times) +0.15 health
/// (multiplied total, stacking per application). The jar's `inward_spiral`
/// spawn algorithm is not carried (the port uses open-field placement for
/// every definition); its `name_plate` boss event is (`boss_event`), so this
/// gateway shows no boss bar. The jar declares no rules object and no
/// failures, so the defaults stand. It never completes.
#[must_use]
pub fn endless_blaze() -> Gateway {
    fn blaze(count: u32) -> WaveEntity {
        WaveEntity {
            kind: "minecraft:blaze",
            count,
            name: None,
            size: None,
            fire_ticks: None,
            effects: Vec::new(),
            mods: Vec::new(),
            equipment: &[],
            immune_to_zombification: false,
        }
    }
    fn loot(rolls: u32) -> Reward {
        Reward::EntityLoot {
            entity: "minecraft:blaze",
            rolls,
            size: None,
        }
    }
    Gateway {
        id: ENDLESS_BLAZE,
        size: Size::Medium,
        rules: Rules::default(),
        waves: Vec::new(),
        rewards: Vec::new(),
        failures: Vec::new(),
        endless: Some(Endless {
            base: Wave {
                entities: vec![blaze(3)],
                rewards: vec![loot(10)],
                modifiers: Vec::new(),
                max_wave_time: 800,
                setup_time: 100,
            },
            modifiers: vec![
                EndlessModifier {
                    waves: 3,
                    max: 10,
                    entities: vec![blaze(3)],
                    rewards: vec![loot(10)],
                    modifiers: Vec::new(),
                    max_wave_time_delta: -40,
                    setup_time_delta: -10,
                },
                EndlessModifier {
                    waves: 5,
                    max: 3,
                    entities: Vec::new(),
                    rewards: Vec::new(),
                    modifiers: vec![AttrMod {
                        attribute: "minecraft:generic.max_health",
                        operation: AttrOp::AddMultipliedTotal,
                        value: 0.15,
                    }],
                    max_wave_time_delta: 0,
                    setup_time_delta: 0,
                },
            ],
        }),
        // `endless/blaze.json`: boss_event {mode: name_plate, fog: false}.
        boss_event: BossEventMode::NamePlate,
        color: 0x00FF_FF84,
    }
}

/// `data/gateways/gateways/emerald_grove.json`, carried verbatim except that the
/// wave attribute modifiers (no attribute API at the pin), the gear set and the
/// failure explosion are recorded gaps.
#[must_use]
pub fn emerald_grove() -> Gateway {
    Gateway {
        id: EMERALD_GROVE,
        size: Size::Medium,
        rules: Rules::default(),
        waves: vec![
            Wave {
                entities: vec![WaveEntity {
                    kind: "minecraft:zombie",
                    count: 5,
                    name: None,
                    size: None,
                    fire_ticks: None,
                    effects: Vec::new(),
                    mods: Vec::new(),
                    equipment: &[],
                    immune_to_zombification: false,
                }],
                rewards: vec![Reward::Stack {
                    item: "minecraft:hay_block",
                    count: 16,
                }],
                modifiers: vec![],
                max_wave_time: 1000,
                setup_time: 200,
            },
            Wave {
                entities: vec![WaveEntity {
                    kind: "minecraft:spider",
                    count: 5,
                    name: None,
                    size: None,
                    fire_ticks: None,
                    effects: Vec::new(),
                    mods: Vec::new(),
                    equipment: &[],
                    immune_to_zombification: false,
                }],
                rewards: vec![
                    Reward::Stack {
                        item: "minecraft:cactus",
                        count: 16,
                    },
                    Reward::Stack {
                        item: "minecraft:sugar_cane",
                        count: 16,
                    },
                    Reward::Stack {
                        item: "minecraft:bamboo",
                        count: 16,
                    },
                ],
                modifiers: vec![],
                max_wave_time: 1000,
                setup_time: 200,
            },
            Wave {
                entities: vec![
                    WaveEntity {
                        kind: "minecraft:zombie",
                        count: 5,
                        name: None,
                        size: None,
                        fire_ticks: None,
                        effects: Vec::new(),
                        mods: Vec::new(),
                        equipment: &[],
                        immune_to_zombification: false,
                    },
                    WaveEntity {
                        kind: "minecraft:spider",
                        count: 2,
                        name: None,
                        size: None,
                        fire_ticks: None,
                        effects: Vec::new(),
                        mods: Vec::new(),
                        equipment: &[],
                        immune_to_zombification: false,
                    },
                ],
                rewards: vec![
                    Reward::Stack {
                        item: "minecraft:carrot",
                        count: 32,
                    },
                    Reward::Stack {
                        item: "minecraft:potato",
                        count: 32,
                    },
                    Reward::Stack {
                        item: "minecraft:apple",
                        count: 32,
                    },
                    Reward::Stack {
                        item: "minecraft:beetroot",
                        count: 32,
                    },
                ],
                modifiers: vec![],
                max_wave_time: 1000,
                setup_time: 200,
            },
            Wave {
                entities: vec![
                    WaveEntity {
                        kind: "minecraft:zombie_villager",
                        count: 1,
                        name: Some("Necrotic Farmer"),
                        size: None,
                        fire_ticks: None,
                        effects: Vec::new(),
                        mods: Vec::new(),
                        equipment: &[],
                        immune_to_zombification: false,
                    },
                    WaveEntity {
                        kind: "minecraft:zombie",
                        count: 3,
                        name: None,
                        size: None,
                        fire_ticks: None,
                        effects: Vec::new(),
                        mods: Vec::new(),
                        equipment: &[],
                        immune_to_zombification: false,
                    },
                    WaveEntity {
                        kind: "minecraft:spider",
                        count: 2,
                        name: None,
                        size: None,
                        fire_ticks: None,
                        effects: Vec::new(),
                        mods: Vec::new(),
                        equipment: &[],
                        immune_to_zombification: false,
                    },
                ],
                rewards: vec![
                    Reward::Stack {
                        item: "minecraft:oak_sapling",
                        count: 16,
                    },
                    Reward::Stack {
                        item: "minecraft:birch_sapling",
                        count: 16,
                    },
                    Reward::Stack {
                        item: "minecraft:spruce_sapling",
                        count: 16,
                    },
                    Reward::Stack {
                        item: "minecraft:dark_oak_sapling",
                        count: 16,
                    },
                    Reward::Stack {
                        item: "minecraft:acacia_sapling",
                        count: 16,
                    },
                    Reward::Stack {
                        item: "minecraft:cherry_sapling",
                        count: 16,
                    },
                ],
                modifiers: vec![],
                max_wave_time: 1200,
                setup_time: 200,
            },
        ],
        rewards: vec![
            Reward::Summon {
                kind: "minecraft:cow",
                count: 6,
            },
            Reward::Summon {
                kind: "minecraft:chicken",
                count: 6,
            },
            Reward::Summon {
                kind: "minecraft:sheep",
                count: 6,
            },
            Reward::Summon {
                kind: "minecraft:pig",
                count: 6,
            },
        ],
        failures: vec![Failure::Explosion {
            strength: 2.0,
            fire: true,
            block_damage: true,
        }],
        endless: None,
        boss_event: BossEventMode::Bar,
        color: 0x0005_6608,
    }
}

/// `GatewayEntity.getBoundingBox` at `pos`: a box `width` wide and `height` tall
/// with its feet at `pos`.
#[must_use]
pub fn bounds(pos: [f64; 3], size: Size) -> ([f64; 3], [f64; 3]) {
    let (width, height) = size.dims();
    let half = width / 2.0;
    (
        [pos[0] - half, pos[1], pos[2] - half],
        [pos[0] + half, pos[1] + height, pos[2] + half],
    )
}

/// `AABB.intersects` for two gateway boxes, the new one inflated by `spacing`
/// (`GatePearlItem.useOn`).
#[must_use]
pub fn overlaps(
    a_pos: [f64; 3],
    a_size: Size,
    b_pos: [f64; 3],
    b_size: Size,
    spacing: f64,
) -> bool {
    let (a_min, a_max) = bounds(a_pos, a_size);
    let (b_min, b_max) = bounds(b_pos, b_size);
    a_min[0] - spacing < b_max[0]
        && a_max[0] + spacing > b_min[0]
        && a_min[1] - spacing < b_max[1]
        && a_max[1] + spacing > b_min[1]
        && a_min[2] - spacing < b_max[2]
        && a_max[2] + spacing > b_min[2]
}

/// Whether every cell the gateway's box covers is collision-free
/// (`Level.noCollision(entity)`).
#[must_use]
pub fn box_is_clear(probe: &dyn Probe, pos: [f64; 3], size: Size) -> bool {
    let (min, max) = bounds(pos, size);
    for x in floor(min[0])..ceil(max[0]) {
        for y in floor(min[1])..ceil(max[1]) {
            for z in floor(min[2])..ceil(max[2]) {
                if !probe.empty([x, y, z]) {
                    return false;
                }
            }
        }
    }
    true
}

fn ceil(v: f64) -> i32 {
    v.ceil() as i32
}

/// `GatePearlItem.useOn`'s placement: the clicked block's top, then up to four
/// lifts of one block while the gateway's box collides, else `None` (`no_space`).
#[must_use]
pub fn placement(clicked: [i32; 3], top: f64, size: Size, probe: &dyn Probe) -> Option<[f64; 3]> {
    let mut pos = [
        f64::from(clicked[0]) + 0.5,
        f64::from(clicked[1]) + top,
        f64::from(clicked[2]) + 0.5,
    ];
    for _ in 0..4 {
        if box_is_clear(probe, pos, size) {
            return Some(pos);
        }
        pos[1] += 1.0;
    }
    box_is_clear(probe, pos, size).then_some(pos)
}

// ---------------------------------------------------------------------------
// The pearl's tooltip: what a bound pearl says about its gateway
// ---------------------------------------------------------------------------

/// A tooltip line's colour: upstream's `ChatFormatting`, or the gateway's own
/// colour for its name line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipColor {
    Gray,
    Red,
    Gold,
    DarkGreen,
    LightPurple,
    SkyBlue,
    Green,
    /// The gateway's `color` (`0xRRGGBB`), as upstream colours the pearl's name.
    Gateway,
}

/// One line a gate pearl's tooltip adds: the text and its colour.
#[derive(Clone, Debug, PartialEq)]
pub struct TooltipLine {
    pub text: String,
    pub color: TooltipColor,
}

/// The modifier keys held while a tooltip is built (`Minecraft.hasShiftDown`,
/// `hasControlDown`, `hasAltDown`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TooltipKeys {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
}

fn line(text: impl Into<String>, color: TooltipColor) -> TooltipLine {
    TooltipLine {
        text: text.into(),
        color,
    }
}

/// A title-cased display name from an id: the namespace is dropped and
/// `_`/`/` separate words (`minecraft:hay_block` is "Hay Block",
/// `gateways:endless/blaze` is "Endless Blaze").
#[must_use]
pub fn display_name(id: &str) -> String {
    let path = id.split_once(':').map_or(id, |(_, path)| path);
    let mut name = String::new();
    for word in path.split(['_', '/', '.']).filter(|word| !word.is_empty()) {
        if !name.is_empty() {
            name.push(' ');
        }
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            name.extend(first.to_uppercase());
            name.extend(chars);
        }
    }
    name
}

/// A gateway's display name: the jar's `en_us` entry where the port carries
/// one, a title-cased id otherwise.
#[must_use]
pub fn gateway_name(id: &str) -> String {
    match id {
        EMERALD_GROVE => "Gateway of the Emerald Grove".to_owned(),
        BASIC_BLAZE => "Blaze Gateway".to_owned(),
        BASIC_SLIME => "Slime Gateway".to_owned(),
        BASIC_ENDERMAN => "Enderman Gateway".to_owned(),
        OVERWORLD_NIGHTS => "Gateway of Overworldian Nights".to_owned(),
        HELLISH_FORTRESS => "Gateway of the Hellish Fortress".to_owned(),
        ENDLESS_BLAZE => "Endless Blaze Gateway".to_owned(),
        other => display_name(other),
    }
}

/// A loot table's name as the tooltip shows it: the jar's `en_us` name where
/// the port carries one, a title-cased id otherwise.
fn loot_table_name(table: &str) -> String {
    match table {
        "minecraft:chests/simple_dungeon" => "Dungeon Loot".to_owned(),
        "minecraft:chests/nether_bridge" => "Nether Fortress Loot".to_owned(),
        other => display_name(other),
    }
}

/// One wave entity as a tooltip names it: upstream's `tooltip.gateways.with_count`,
/// the count and the display name (the jar's own custom name when it has one).
fn entity_text(entity: &WaveEntity) -> String {
    let count = entity.count;
    let name = entity
        .name
        .map_or_else(|| display_name(entity.kind), str::to_owned);
    format!("{count} {name}")
}

/// One reward's line, upstream's `reward.gateways.*` shapes for the carried
/// reward kinds.
fn reward_text(reward: &Reward) -> String {
    match reward {
        Reward::Stack { item, count } => format!("{count} {}", display_name(item)),
        Reward::Summon { kind, count } => format!("Summons {count} {}", display_name(kind)),
        Reward::EntityLoot { entity, rolls, .. } => {
            format!("{rolls} {} Loot Rolls", display_name(entity))
        }
        Reward::Experience { xp } => format!("{xp} Experience"),
        Reward::LootTable { table, rolls } => format!("{rolls} {} Rolls", loot_table_name(table)),
        Reward::TaggedStack {
            display_name: name,
            count,
            ..
        } => format!("{count} {name}"),
    }
}

/// One attribute modifier's line. Upstream renders the attribute's own
/// component; the port has no attribute-name registry, so the id's display
/// name and the operation stand in.
fn attribute_text(modifier: &AttrMod) -> String {
    // The 26.3 spelling drops the 1.21 `generic.` segment (`attribute_id`).
    let name = display_name(&modifier.attribute.replace("generic.", ""));
    match modifier.operation {
        AttrOp::AddValue => format!("{:+} {name}", modifier.value),
        AttrOp::AddMultipliedBase => format!("{:+}% {name} (base)", modifier.value),
        AttrOp::AddMultipliedTotal => format!("{:+}% {name}", modifier.value),
    }
}

/// One failure's line, upstream's `failure.gateways.*` shapes for the carried
/// failure kinds.
fn failure_text(failure: &Failure) -> String {
    match failure {
        Failure::Explosion { strength, .. } => format!("Explosion of Radius {strength:?}"),
        Failure::MobEffect {
            effect,
            duration,
            amplifier,
        } => {
            let mut text = display_name(effect);
            if *amplifier > 0 {
                text = format!("{text} (amplifier {amplifier})");
            }
            if *duration > 20 {
                text = format!("{text} ({}:{:02})", duration / 1200, duration % 1200 / 20);
            }
            text
        }
        Failure::Summon { kind, count } => format!("Summons {count} {}", display_name(kind)),
    }
}

/// A rule value as the tooltip prints it: whole numbers without a fraction.
fn number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}

/// A boolean rule as the tooltip prints it (`tooltip.gateways.true/false`).
fn enabled(value: bool) -> &'static str {
    if value { "Enabled" } else { "Disabled" }
}

/// The rules a gateway changes from the defaults, as upstream's
/// `GateRules.buildDeviations` lines: the value and the default in brackets,
/// for the rules this port carries.
fn rule_deviations(rules: &Rules) -> Vec<String> {
    let default = Rules::default();
    let mut lines = Vec::new();
    if rules.spawn_range != default.spawn_range {
        lines.push(format!(
            "Spawn Range: {} [was {}]",
            number(rules.spawn_range),
            number(default.spawn_range)
        ));
    }
    if rules.leash_range != default.leash_range {
        lines.push(format!(
            "Leash Range: {} [was {}]",
            number(rules.leash_range),
            number(default.leash_range)
        ));
    }
    if rules.allow_discarding != default.allow_discarding {
        lines.push(format!(
            "Allow Discarding: {} [was {}]",
            enabled(rules.allow_discarding),
            enabled(default.allow_discarding)
        ));
    }
    if rules.remove_on_failure != default.remove_on_failure {
        lines.push(format!(
            "Remove Mobs on Failure: {} [was {}]",
            enabled(rules.remove_on_failure),
            enabled(default.remove_on_failure)
        ));
    }
    if rules.fail_on_out_of_bounds != default.fail_on_out_of_bounds {
        lines.push(format!(
            "Fail on Out of Bounds: {} [was {}]",
            enabled(rules.fail_on_out_of_bounds),
            enabled(default.fail_on_out_of_bounds)
        ));
    }
    if rules.spacing != default.spacing {
        lines.push(format!(
            "Spacing: {} [was {}]",
            number(rules.spacing),
            number(default.spacing)
        ));
    }
    if rules.lives != default.lives {
        lines.push(format!("Lives: {} [was {}]", rules.lives, default.lives));
    }
    lines
}

fn entity_lines(lines: &mut Vec<TooltipLine>, entities: &[WaveEntity]) {
    lines.push(line("Entities: ", TooltipColor::SkyBlue));
    for entity in entities {
        let text = format!("\u{2022} {}", entity_text(entity));
        lines.push(line(text, TooltipColor::SkyBlue));
    }
}

fn modifier_lines(lines: &mut Vec<TooltipLine>, modifiers: &[AttrMod]) {
    if modifiers.is_empty() {
        return;
    }
    lines.push(line("Modifiers: ", TooltipColor::Red));
    for modifier in modifiers {
        let text = format!("\u{2022} {}", attribute_text(modifier));
        lines.push(line(text, TooltipColor::Red));
    }
}

fn reward_lines(lines: &mut Vec<TooltipLine>, rewards: &[Reward]) {
    lines.push(line("Rewards: ", TooltipColor::Gold));
    for reward in rewards {
        let text = format!("\u{2022} {}", reward_text(reward));
        lines.push(line(text, TooltipColor::Gold));
    }
}

fn failure_lines(lines: &mut Vec<TooltipLine>, gateway: &Gateway, keys: TooltipKeys) {
    if gateway.failures.is_empty() {
        return;
    }
    if keys.control {
        lines.push(line("Failure Penalties", TooltipColor::Red));
        for failure in &gateway.failures {
            lines.push(line(failure_text(failure), TooltipColor::Red));
        }
        return;
    }
    let count = gateway.failures.len();
    let text = if count == 1 {
        "1 Penalty [ctrl]".to_owned()
    } else {
        format!("{count} Penalties [ctrl]")
    };
    lines.push(line(text, TooltipColor::Red));
}

fn rule_lines(lines: &mut Vec<TooltipLine>, gateway: &Gateway, keys: TooltipKeys) {
    let deviations = rule_deviations(&gateway.rules);
    if deviations.is_empty() {
        return;
    }
    if keys.alt {
        lines.push(line("Rule Changes", TooltipColor::DarkGreen));
        for deviation in deviations {
            lines.push(line(deviation, TooltipColor::DarkGreen));
        }
        return;
    }
    let count = deviations.len();
    let text = if count == 1 {
        "1 Rule Change [alt]".to_owned()
    } else {
        format!("{count} Rule Changes [alt]")
    };
    lines.push(line(text, TooltipColor::DarkGreen));
}

fn key_reward_lines(lines: &mut Vec<TooltipLine>, gateway: &Gateway) {
    if gateway.rewards.is_empty() {
        return;
    }
    lines.push(line("Key Rewards", TooltipColor::Green));
    for reward in &gateway.rewards {
        lines.push(line(reward_text(reward), TooltipColor::Green));
    }
}

fn normal_lines(lines: &mut Vec<TooltipLine>, gateway: &Gateway, keys: TooltipKeys) {
    let count = gateway.waves.len();
    if !keys.shift {
        let text = if count == 1 {
            "1 Wave [shift]".to_owned()
        } else {
            format!("{count} Waves [shift]")
        };
        lines.push(line(text, TooltipColor::Gray));
        return;
    }
    let text = format!("Wave 1/{count} [scroll]");
    lines.push(line(text, TooltipColor::Gray));
    let wave = gateway.wave_at(0);
    entity_lines(lines, &wave.entities);
    modifier_lines(lines, &wave.modifiers);
    reward_lines(lines, &wave.rewards);
}

fn endless_lines(lines: &mut Vec<TooltipLine>, gateway: &Gateway, keys: TooltipKeys) {
    let Some(endless) = &gateway.endless else {
        return;
    };
    lines.push(line("Base Wave", TooltipColor::Gray));
    entity_lines(lines, &endless.base.entities);
    modifier_lines(lines, &endless.base.modifiers);
    reward_lines(lines, &endless.base.rewards);
    let count = endless.modifiers.len();
    if !keys.shift {
        let text = if count == 1 {
            "1 Endless Modifier [shift]".to_owned()
        } else {
            format!("{count} Endless Modifiers [shift]")
        };
        lines.push(line(text, TooltipColor::LightPurple));
        return;
    }
    let Some(modifier) = endless.modifiers.first() else {
        return;
    };
    let text = format!("Endless Modifier 1/{count} [scroll]");
    lines.push(line(text, TooltipColor::LightPurple));
    let text = format!(
        "Applies every {} waves. Max {} applications.",
        modifier.waves, modifier.max
    );
    lines.push(line(text, TooltipColor::LightPurple));
    if modifier.max_wave_time_delta != 0 {
        let text = format!("{:+} Max Wave Time", modifier.max_wave_time_delta);
        lines.push(line(text, TooltipColor::LightPurple));
    }
    if modifier.setup_time_delta != 0 {
        let text = format!("{:+} Setup Time", modifier.setup_time_delta);
        lines.push(line(text, TooltipColor::LightPurple));
    }
    entity_lines(lines, &modifier.entities);
    modifier_lines(lines, &modifier.modifiers);
    reward_lines(lines, &modifier.rewards);
}

/// The lines a gate pearl bound to `gateway` adds to its tooltip: upstream's
/// `NormalGateClient`/`EndlessGateClient.appendPearlTooltip`, plus the
/// gateway's name (upstream puts it in the item's own name, which a Part
/// cannot change at this pin), and the wave/modifier scroll index fixed at 0
/// (the tooltip event carries no scroll state).
#[must_use]
pub fn pearl_tooltip(gateway: &Gateway, keys: TooltipKeys) -> Vec<TooltipLine> {
    let mut lines = vec![line(gateway_name(gateway.id), TooltipColor::Gateway)];
    if gateway.is_endless() {
        endless_lines(&mut lines, gateway, keys);
    } else {
        normal_lines(&mut lines, gateway, keys);
    }
    failure_lines(&mut lines, gateway, keys);
    rule_lines(&mut lines, gateway, keys);
    key_reward_lines(&mut lines, gateway);
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A probe for a flat floor at `y = 99` with air above, and walls outside
    /// `±40` so the placement tests are bounded.
    struct Flat {
        floor: i32,
    }

    impl Probe for Flat {
        fn empty(&self, pos: [i32; 3]) -> bool {
            pos[1] > self.floor
        }
        fn min_y(&self) -> i32 {
            -64
        }
    }

    /// A probe that is air everywhere (no floor).
    struct Void;

    impl Probe for Void {
        fn empty(&self, _pos: [i32; 3]) -> bool {
            true
        }
        fn min_y(&self) -> i32 {
            -64
        }
    }

    /// Records the mobs the glue reports as spawned.
    struct World {
        alive: Vec<u32>,
        distances: Vec<(u32, f64)>,
    }

    impl World {
        /// Distance squared to a tracked mob, or `None` once it is dead.
        fn distance(&self, id: u32) -> Option<f64> {
            self.distances
                .iter()
                .find(|(tracked, _)| *tracked == id)
                .map(|(_, d)| *d)
                .filter(|_| self.alive.contains(&id))
        }
    }

    /// One tick against a flat floor at `y = 99`.
    fn tick_once(gate: &mut Gate, world: &World, nearby: bool) -> Vec<Effect> {
        let distance = |id: u32| world.distance(id);
        let view = TickView {
            nearby_player: nearby,
            distance_sq: &distance,
        };
        gate.tick(&view, &mut rng(), &Flat { floor: 99 })
    }

    fn rng() -> XorShift {
        XorShift::seeded(20261112)
    }

    fn gate() -> Gate {
        Gate::new(emerald_grove(), "minecraft:overworld", [0.5, 100.0, 0.5], 7)
    }

    /// Ticks the gate `n` times, feeding back the spawns the glue would make and
    /// returning every effect.
    fn run(gate: &mut Gate, world: &mut World, n: usize, nearby: bool) -> Vec<Effect> {
        let mut all = Vec::new();
        for _ in 0..n {
            let effects = tick_once(gate, world, nearby);
            for effect in &effects {
                if let Effect::Spawn { .. } = effect {
                    let id = 100 + world.alive.len() as u32;
                    world.alive.push(id);
                    world.distances.push((id, 1.0));
                    gate.add_spawned([id]);
                }
            }
            all.extend(effects);
        }
        all
    }

    fn spawns(effects: &[Effect]) -> Vec<(&'static str, Option<&'static str>)> {
        effects
            .iter()
            .filter_map(|effect| match effect {
                Effect::Spawn { kind, name, .. } => Some((*kind, *name)),
                _ => None,
            })
            .collect()
    }

    fn drops(effects: &[Effect]) -> Vec<(&'static str, u32)> {
        effects
            .iter()
            .filter_map(|effect| match effect {
                Effect::Drop { item, count } => Some((*item, *count)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_carried_gateway_is_the_jar_definition() {
        let def = gateway(EMERALD_GROVE).expect("the carried gateway resolves");
        assert_eq!(def.size, Size::Medium);
        assert_eq!(def.rules, Rules::default());
        assert_eq!(def.waves.len(), 4, "emerald_grove.json has four waves");
        assert_eq!(def.waves[0].setup_time, 200);
        assert_eq!(def.waves[0].max_wave_time, 1000);
        assert_eq!(def.waves[0].entities[0].count, 5);
        assert_eq!(def.waves[3].max_wave_time, 1200);
        assert_eq!(def.waves[3].entities[0].name, Some("Necrotic Farmer"));
        assert_eq!(def.rewards.len(), 4, "four animal summons");
        assert!(
            gateway("gateways:endless/blaze").is_some(),
            "endless blaze resolves"
        );
    }

    #[test]
    fn setup_time_gates_the_first_wave() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        let early = run(&mut gate, &mut world, 200, true);
        assert!(
            spawns(&early).is_empty(),
            "wave 1 spawned before its 200-tick setup time"
        );
        let late = run(&mut gate, &mut world, 1, true);
        assert_eq!(
            spawns(&late).len(),
            5,
            "wave 1 must spawn five zombies on tick 201"
        );
        assert!(gate.is_active());
        assert_eq!(
            gate.wave(),
            0,
            "the wave index moves on completion, not start"
        );
    }

    #[test]
    fn wave_one_spawns_the_jars_five_zombies() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 200, true);
        let effects = run(&mut gate, &mut world, 1, true);
        let spawned = spawns(&effects);
        assert_eq!(spawned.len(), 5);
        assert!(spawned.iter().all(|(kind, _)| *kind == "minecraft:zombie"));
        assert_eq!(gate.tracked().len(), 5);
    }

    #[test]
    fn an_unkilled_wave_never_pays() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        let effects = run(&mut gate, &mut world, 201, true);
        assert_eq!(spawns(&effects).len(), 5);
        let waited = run(&mut gate, &mut world, 100, true);
        assert!(
            drops(&waited).is_empty(),
            "a wave with living mobs paid out: {:?}",
            drops(&waited)
        );
        assert_eq!(gate.queued(), 0);
    }

    #[test]
    fn the_wave_pays_when_every_mob_is_gone() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 201, true);
        assert_eq!(gate.tracked().len(), 5);
        world.alive.clear();
        // The first tick after the last mob is gone completes the wave and
        // queues its reward; the drop happens on the next fourth tick.
        run(&mut gate, &mut world, 1, true);
        assert_eq!(gate.wave(), 1, "the wave index advanced once");
        assert!(!gate.is_active());
        let effects = run(&mut gate, &mut world, 4, true);
        assert_eq!(
            drops(&effects),
            vec![
                ("minecraft:hay_block", 4),
                ("minecraft:hay_block", 4),
                ("minecraft:hay_block", 4),
            ],
            "16 hay blocks drip out as three stacks of four on the first drop tick"
        );
        let rest = run(&mut gate, &mut world, 4, true);
        assert_eq!(drops(&rest), vec![("minecraft:hay_block", 4)]);
    }

    #[test]
    fn the_reward_is_granted_once() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 201, true);
        world.alive.clear();
        let paid = run(&mut gate, &mut world, 20, true);
        let total: u32 = drops(&paid).iter().map(|(_, count)| *count).sum();
        assert_eq!(total, 16, "the wave must pay exactly 16 hay blocks");
        let again = run(&mut gate, &mut world, 60, true);
        let more: u32 = drops(&again).iter().map(|(_, count)| *count).sum();
        assert_eq!(more, 0, "the same wave paid twice");
    }

    #[test]
    fn stacks_over_four_are_split() {
        assert_eq!(
            split_stack("minecraft:hay_block", 16),
            vec![("minecraft:hay_block", 4); 4]
        );
        assert_eq!(split_stack("minecraft:carrot", 32).len(), 8);
        assert_eq!(
            split_stack("minecraft:apple", 4),
            vec![("minecraft:apple", 4)]
        );
        assert_eq!(
            split_stack("minecraft:apple", 3),
            vec![("minecraft:apple", 3)]
        );
        assert!(split_stack("minecraft:apple", 0).is_empty());
    }

    #[test]
    fn the_wave_timer_fails_an_unfinished_wave() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 201, true);
        // Wave 1 allows 1000 ticks after it starts.
        let effects = run(&mut gate, &mut world, 1000, true);
        assert!(
            !effects.contains(&Effect::Failed(FailureReason::TimerElapsed)),
            "the wave failed before its 1000-tick timer"
        );
        let late = run(&mut gate, &mut world, 2, true);
        assert!(late.contains(&Effect::Failed(FailureReason::TimerElapsed)));
        assert!(gate.is_finished());
        assert!(drops(&late).is_empty(), "a timed-out wave must not pay");
    }

    #[test]
    fn no_player_nearby_fails_after_two_hundred_ticks() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        let effects = run(&mut gate, &mut world, 199, false);
        assert!(!effects.contains(&Effect::Failed(FailureReason::NoNearbyPlayer)));
        let late = run(&mut gate, &mut world, 2, false);
        assert!(late.contains(&Effect::Failed(FailureReason::NoNearbyPlayer)));
        assert!(gate.is_finished());
    }

    #[test]
    fn a_player_returning_resets_the_grace_period() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 150, false);
        run(&mut gate, &mut world, 1, true);
        let effects = run(&mut gate, &mut world, 150, false);
        assert!(
            !effects.contains(&Effect::Failed(FailureReason::NoNearbyPlayer)),
            "the grace period did not reset when a player came back"
        );
        assert!(!gate.is_finished());
    }

    #[test]
    fn the_last_wave_queues_the_completion_summons() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        // Walk all four waves: spawn, kill, wait out the setup and the drip.
        let mut all = Vec::new();
        for wave in 0..4 {
            let effects = run(&mut gate, &mut world, 201, true);
            assert_eq!(
                spawns(&effects).len(),
                gate.def().waves[wave]
                    .entities
                    .iter()
                    .map(|entity| entity.count as usize)
                    .sum::<usize>(),
                "wave {wave} spawned the wrong count"
            );
            all.extend(effects);
            world.alive.clear();
            all.extend(run(&mut gate, &mut world, 40, true));
        }
        all.extend(run(&mut gate, &mut world, 8, true));
        let summoned: Vec<&'static str> = all
            .iter()
            .filter_map(|effect| match effect {
                Effect::Summon { kind, .. } => Some(*kind),
                _ => None,
            })
            .collect();
        assert_eq!(summoned.len(), 24, "six of each animal");
        assert_eq!(
            summoned
                .iter()
                .filter(|kind| **kind == "minecraft:cow")
                .count(),
            6
        );
        assert!(all.contains(&Effect::Completed));
        assert!(gate.is_finished());
    }

    #[test]
    fn the_wave_list_advances_only_after_its_setup_time() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 201, true);
        world.alive.clear();
        // One tick to complete wave 1 and start its 200-tick setup.
        run(&mut gate, &mut world, 1, true);
        let early = run(&mut gate, &mut world, 200, true);
        assert!(
            spawns(&early).is_empty(),
            "wave 2 spawned before its setup time"
        );
        let late = run(&mut gate, &mut world, 1, true);
        assert_eq!(spawns(&late).len(), 5);
        assert!(
            spawns(&late)
                .iter()
                .all(|(kind, _)| *kind == "minecraft:spider")
        );
    }

    #[test]
    fn an_out_of_leash_mob_is_moved_back_by_default() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 201, true);
        // Put the tracked mobs 40 blocks out (leash is 32).
        for (_, distance) in &mut world.distances {
            *distance = 1600.0;
        }
        let effects = run(&mut gate, &mut world, 20, true);
        let moved = effects
            .iter()
            .filter(|effect| matches!(effect, Effect::Move { .. }))
            .count();
        assert_eq!(
            moved, 5,
            "every far mob is re-placed when the rule allows it"
        );
        assert!(!effects.contains(&Effect::Failed(FailureReason::TooFar)));
        assert!(!gate.is_finished());
    }

    #[test]
    fn out_of_leash_fails_when_the_rule_says_so() {
        let mut def = emerald_grove();
        def.rules.fail_on_out_of_bounds = true;
        let mut gate = Gate::new(def, "minecraft:overworld", [0.5, 100.0, 0.5], 7);
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 201, true);
        for (_, distance) in &mut world.distances {
            *distance = 1600.0;
        }
        let effects = run(&mut gate, &mut world, 20, true);
        assert!(effects.contains(&Effect::Failed(FailureReason::TooFar)));
        assert!(gate.is_finished());
    }

    #[test]
    fn a_failed_spawn_implodes_the_gateway() {
        let mut gate = gate();
        // A probe with no air at all: the spawn placement can never find room.
        struct Solid;
        impl Probe for Solid {
            fn empty(&self, _pos: [i32; 3]) -> bool {
                false
            }
            fn min_y(&self) -> i32 {
                -64
            }
        }
        let world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        let mut effects = Vec::new();
        for _ in 0..201 {
            let distance = |id: u32| world.distance(id);
            let view = TickView {
                nearby_player: true,
                distance_sq: &distance,
            };
            effects.extend(gate.tick(&view, &mut rng(), &Solid));
        }
        assert!(effects.contains(&Effect::Failed(FailureReason::SpawnFailed)));
        assert!(gate.is_finished());
    }

    #[test]
    fn the_spawn_position_lands_on_the_floor_inside_the_leash() {
        let gate = gate();
        let probe = Flat { floor: 99 };
        for seed in 0..64 {
            let mut rng = XorShift::seeded(seed);
            let pos = gate
                .spawn_position(&mut rng, &probe)
                .unwrap_or_else(|| panic!("no spawn position for seed {seed}"));
            assert_eq!(pos[1], 100.0, "the mob stands on the floor at y=100");
            let (dx, dy, dz) = (pos[0] - 0.5, pos[1] - 100.0, pos[2] - 0.5);
            assert!(
                dx * dx + dy * dy + dz * dz <= 32.0 * 32.0,
                "outside the leash: {pos:?}"
            );
            // Medium gateway: width 4, so 2 + spawn_range 8 = 10 blocks.
            assert!(
                dx.abs() <= 10.0 && dz.abs() <= 10.0,
                "outside the spawn range: {pos:?}"
            );
        }
    }

    #[test]
    fn the_placement_lifts_a_block_at_a_time_and_refuses_when_full() {
        let size = Size::Medium;
        // A floor with a ceiling 1 block above it: no 4-high box fits.
        struct Cramped;
        impl Probe for Cramped {
            fn empty(&self, pos: [i32; 3]) -> bool {
                pos[1] == 100
            }
            fn min_y(&self) -> i32 {
                -64
            }
        }
        assert!(placement([0, 99, 0], 1.0, size, &Cramped).is_none());
        // A floor with room: the box sits on top of the clicked block.
        let open = Flat { floor: 99 };
        let pos = placement([0, 99, 0], 1.0, size, &open).expect("room above the floor");
        assert_eq!(pos, [0.5, 100.0, 0.5]);
        // A ceiling one block above the floor at y=100: the box lifts until it fits.
        struct Step;
        impl Probe for Step {
            fn empty(&self, pos: [i32; 3]) -> bool {
                pos[1] > 99 && pos[1] != 100
            }
            fn min_y(&self) -> i32 {
                -64
            }
        }
        let lifted = placement([0, 99, 0], 1.0, size, &Step).expect("lifts clear");
        assert_eq!(
            lifted[1], 101.0,
            "lifted past the blocked layer: {lifted:?}"
        );
        // The `Void` probe is air everywhere, so the box always fits.
        assert!(placement([0, 99, 0], 1.0, size, &Void).is_some());
    }

    /// The visible gateway is a block display scaled to the gateway's own box:
    /// `Size.getScale` sizes the entity, so the display is one block deep and
    /// exactly `dims` wide and tall.
    #[test]
    fn the_display_fills_the_gateway_box() {
        assert_eq!(Size::Small.display_scale(), [2.0, 2.0, 1.0]);
        assert_eq!(Size::Medium.display_scale(), [4.0, 4.0, 1.0]);
        assert_eq!(Size::Large.display_scale(), [5.5, 5.5, 1.0]);
    }

    /// The block model draws from the display's position outward (`[0, 1]` on
    /// every axis), so the transform shifts it back by half the display scale:
    /// the plane then fills the gateway box, which `bounds` centres on `pos`.
    #[test]
    fn the_display_translation_centres_the_model_on_the_box() {
        assert_eq!(Size::Small.display_translation(), [-1.0, -1.0, -0.5]);
        assert_eq!(Size::Medium.display_translation(), [-2.0, -2.0, -0.5]);
        assert_eq!(Size::Large.display_translation(), [-2.75, -2.75, -0.5]);
    }

    #[test]
    fn a_second_gateway_in_the_same_box_is_refused() {
        let size = Size::Medium;
        assert!(overlaps(
            [0.5, 100.0, 0.5],
            size,
            [0.5, 100.0, 0.5],
            size,
            0.0
        ));
        assert!(overlaps(
            [0.5, 100.0, 0.5],
            size,
            [3.0, 100.0, 0.5],
            size,
            0.0
        ));
        assert!(!overlaps(
            [0.5, 100.0, 0.5],
            size,
            [9.0, 100.0, 0.5],
            size,
            0.0
        ));
        assert!(overlaps(
            [0.5, 100.0, 0.5],
            size,
            [9.0, 100.0, 0.5],
            size,
            5.0
        ));
        // Vertically: the box is four tall.
        assert!(!overlaps(
            [0.5, 100.0, 0.5],
            size,
            [0.5, 104.0, 0.5],
            size,
            0.0
        ));
    }

    /// A gate mid-wave-2 with queued rewards, the state a save must carry.
    fn mid_wave_gate() -> Gate {
        let mut gate = gate();
        gate.age = 999;
        gate.wave = 1;
        gate.active = true;
        gate.ticks_active = 37;
        gate.nearby_timer = 123;
        gate.queued.push_back(("minecraft:hay_block", 4));
        gate.queued.push_back(("minecraft:cactus", 4));
        gate
    }

    #[test]
    fn a_saved_gate_round_trips_every_field() {
        let saved = mid_wave_gate()
            .snapshot([11, 22])
            .expect("an open gate snapshots");
        let text = encode_save(std::slice::from_ref(&saved));
        let decoded = decode_save(&text).expect("our own file decodes");
        assert_eq!(decoded.len(), 1);
        let (restored, pending) = restore_gate(&decoded[0]).expect("the gate restores");
        assert_eq!(restored.def().id, EMERALD_GROVE);
        assert_eq!(restored.dimension(), "minecraft:overworld");
        assert_eq!(restored.pos(), [0.5, 100.0, 0.5]);
        assert_eq!(restored.summoner(), 7);
        assert_eq!(restored.snapshot_age(), 999);
        assert_eq!(restored.wave, 1);
        assert!(restored.active);
        assert_eq!(restored.ticks_active, 37);
        assert_eq!(restored.nearby_timer, 123);
        assert_eq!(
            restored.queued_items(),
            [("minecraft:hay_block", 4), ("minecraft:cactus", 4)]
        );
        assert_eq!(pending, [11, 22], "mob UUIDs come back unresolved");
        assert!(!restored.is_finished());
    }

    #[test]
    fn a_finished_gate_has_no_snapshot() {
        let mut gate = gate();
        gate.finished = true;
        assert!(gate.snapshot([]).is_none(), "closed gates are not saved");
    }

    #[test]
    fn an_unknown_save_version_is_refused_wholesale() {
        let saved = mid_wave_gate().snapshot([]).expect("snapshots");
        let text =
            encode_save(std::slice::from_ref(&saved)).replace("gateways-save 1", "gateways-save 2");
        assert!(decode_save(&text).is_none(), "version 2 refuses the file");
        assert!(decode_save("not a save file\n").is_none());
        assert!(decode_save("").is_none());
    }

    #[test]
    fn a_partial_or_corrupt_line_refuses_the_whole_file() {
        let saved = mid_wave_gate().snapshot([]).expect("snapshots");
        let text = encode_save(std::slice::from_ref(&saved));
        let cut = text[..text.len() - 5].to_string() + "\n";
        assert!(decode_save(&cut).is_none(), "a truncated line refuses all");
        let garbled = text.replace(" 37 ", " xx ");
        assert!(decode_save(&garbled).is_none(), "a bad number refuses all");
    }

    #[test]
    fn a_header_only_save_restores_no_gates() {
        let decoded = decode_save("gateways-save 1\n").expect("a bare header decodes");
        assert!(decoded.is_empty());
    }

    #[test]
    fn an_unknown_gate_or_wave_is_skipped_not_fatal() {
        let mut saved = mid_wave_gate().snapshot([]).expect("snapshots");
        let alien = SavedGate {
            id: "gateways:basic/blaze".to_string(),
            ..saved.clone()
        };
        let mut bad_wave = saved.clone();
        bad_wave.wave = 99;
        let text = encode_save(&[alien, bad_wave, saved.clone()]);
        let decoded = decode_save(&text).expect("the file itself is well-formed");
        assert_eq!(decoded.len(), 3);
        assert!(restore_gate(&decoded[0]).is_none(), "unknown gate skipped");
        assert!(
            restore_gate(&decoded[1]).is_none(),
            "wave past the end skipped"
        );
        assert!(
            restore_gate(&decoded[2]).is_some(),
            "the valid gate restores"
        );
        saved.wave = 0;
        let _ = saved;
    }

    #[test]
    fn a_queued_item_the_def_never_pays_is_skipped() {
        let mut saved = mid_wave_gate().snapshot([]).expect("snapshots");
        saved.queued = vec![("minecraft:bedrock".to_string(), 4)];
        assert!(restore_gate(&saved).is_none());
    }

    #[test]
    fn the_basic_blaze_gateway_is_the_jar_definition() {
        let def = gateway(BASIC_BLAZE).expect("basic/blaze resolves");
        assert_eq!(def.id, "gateways:basic/blaze");
        assert_eq!(def.size, Size::Small);
        assert_eq!(def.rules, Rules::default(), "the jar declares no rules");
        assert_eq!(def.waves.len(), 5);
        let counts: Vec<u32> = def
            .waves
            .iter()
            .map(|wave| wave.entities.iter().map(|e| e.count).sum())
            .collect();
        assert_eq!(counts, [3, 4, 5, 6, 7]);
        assert!(def.waves.iter().all(|wave| {
            wave.entities
                .iter()
                .all(|e| e.kind == "minecraft:blaze" && e.name.is_none())
        }));
        let setups: Vec<u32> = def.waves.iter().map(|wave| wave.setup_time).collect();
        assert_eq!(setups, [100, 150, 200, 280, 340]);
        let maxes: Vec<u32> = def.waves.iter().map(|wave| wave.max_wave_time).collect();
        assert_eq!(maxes, [800, 800, 800, 1000, 1200]);
        assert!(def.waves[0].modifiers.is_empty());
        assert_eq!(
            def.waves[0].rewards,
            [Reward::EntityLoot {
                entity: "minecraft:blaze",
                rolls: 10,
                size: None,
            }]
        );
        assert_eq!(
            def.waves[1].modifiers,
            [
                AttrMod {
                    attribute: "minecraft:generic.max_health",
                    operation: AttrOp::AddMultipliedTotal,
                    value: 0.15,
                },
                AttrMod {
                    attribute: "minecraft:generic.armor",
                    operation: AttrOp::AddValue,
                    value: 2.0,
                },
                AttrMod {
                    attribute: "minecraft:generic.attack_damage",
                    operation: AttrOp::AddMultipliedTotal,
                    value: 0.15,
                },
                AttrMod {
                    attribute: "apothic_attributes:projectile_damage",
                    operation: AttrOp::AddMultipliedTotal,
                    value: 0.15,
                },
                AttrMod {
                    attribute: "minecraft:generic.knockback_resistance",
                    operation: AttrOp::AddValue,
                    value: 0.05,
                },
                AttrMod {
                    attribute: "minecraft:generic.movement_speed",
                    operation: AttrOp::AddMultipliedTotal,
                    value: 0.05,
                },
            ]
        );
        assert_eq!(def.waves[4].rewards, [Reward::Experience { xp: 500 }]);
        assert_eq!(
            def.rewards,
            [Reward::EntityLoot {
                entity: "minecraft:blaze",
                rolls: 75,
                size: None,
            }]
        );
        assert!(
            gateway("gateways:endless/blaze").is_some(),
            "endless blaze resolves"
        );
        assert!(
            gateway(EMERALD_GROVE).is_some(),
            "emerald_grove still resolves"
        );
    }

    #[test]
    fn blaze_wave_one_spawns_three_blazes_after_its_setup() {
        let mut gate = Gate::new(basic_blaze(), "minecraft:the_nether", [0.5, 100.0, 0.5], 7);
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        let early = run(&mut gate, &mut world, 100, true);
        assert!(
            spawns(&early).is_empty(),
            "wave 1 before its 100-tick setup"
        );
        let late = run(&mut gate, &mut world, 1, true);
        let spawned = spawns(&late);
        assert_eq!(spawned.len(), 3);
        assert!(spawned.iter().all(|(kind, _)| *kind == "minecraft:blaze"));
        for effect in &late {
            if let Effect::Spawn { modifiers, .. } = effect {
                assert!(modifiers.is_empty(), "wave 1 declares no modifiers");
            }
        }
    }

    #[test]
    fn blaze_wave_two_spawns_carry_modifiers_and_wave_one_pays_loot() {
        let mut gate = Gate::new(basic_blaze(), "minecraft:the_nether", [0.5, 100.0, 0.5], 7);
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 101, true);
        assert_eq!(gate.tracked().len(), 3);
        world.alive.clear();
        let completing = run(&mut gate, &mut world, 1, true);
        assert!(
            completing.contains(&Effect::Loot {
                entity: "minecraft:blaze",
                rolls: 10,
                size: None,
            }),
            "wave 1 completes into ten loot rolls, got {completing:?}"
        );
        assert!(gate.queued_items().is_empty(), "loot is not queued stacks");
        let early = run(&mut gate, &mut world, 150, true);
        assert!(
            spawns(&early).is_empty(),
            "wave 2 before its 150-tick setup"
        );
        let late = run(&mut gate, &mut world, 1, true);
        assert_eq!(spawns(&late).len(), 4);
        for effect in &late {
            if let Effect::Spawn { modifiers, .. } = effect {
                assert_eq!(
                    modifiers.len(),
                    6,
                    "every wave-2 spawn carries the modifiers"
                );
                assert!(modifiers.contains(&AttrMod {
                    attribute: "minecraft:generic.armor",
                    operation: AttrOp::AddValue,
                    value: 2.0,
                }));
            }
        }
    }

    #[test]
    fn the_basic_slime_gateway_is_the_jar_definition() {
        let def = gateway(BASIC_SLIME).expect("basic/slime resolves");
        assert_eq!(def.id, "gateways:basic/slime");
        assert_eq!(def.size, Size::Small);
        assert_eq!(def.waves.len(), 5);
        let counts: Vec<u32> = def
            .waves
            .iter()
            .map(|wave| wave.entities.iter().map(|e| e.count).sum())
            .collect();
        assert_eq!(counts, [3, 3, 3, 3, 5]);
        let setups: Vec<u32> = def.waves.iter().map(|wave| wave.setup_time).collect();
        assert_eq!(setups, [100, 150, 200, 280, 200]);
        let maxes: Vec<u32> = def.waves.iter().map(|wave| wave.max_wave_time).collect();
        assert_eq!(maxes, [800, 800, 1200, 1800, 2600]);
        let sizes = |wave: usize| -> Vec<Option<i32>> {
            def.waves[wave].entities.iter().map(|e| e.size).collect()
        };
        assert_eq!(sizes(0), [Some(1)]);
        assert_eq!(sizes(1), [Some(3)]);
        assert_eq!(sizes(2), [Some(3)]);
        assert_eq!(sizes(3), [Some(3)]);
        assert_eq!(sizes(4), [Some(7), Some(3), Some(3)]);
        assert_eq!(def.waves[2].entities[0].name, Some("Acidic Slime"));
        assert_eq!(def.waves[3].entities[0].name, Some("Magicbane Slime"));
        assert_eq!(def.waves[4].entities[0].name, Some("Huge Slime"));
        assert_eq!(
            def.waves[1].modifiers[0].attribute, "generic.max_health",
            "jar spelling kept in data; the glue normalizes ids"
        );
        assert_eq!(
            def.waves[0].rewards,
            [Reward::EntityLoot {
                entity: "minecraft:slime",
                rolls: 5,
                size: Some(0),
            }]
        );
        assert_eq!(def.waves[4].rewards, [Reward::Experience { xp: 500 }]);
        assert_eq!(
            def.rewards,
            [Reward::EntityLoot {
                entity: "minecraft:slime",
                rolls: 75,
                size: Some(0),
            }]
        );
        assert!(
            gateway("gateways:endless/blaze").is_some(),
            "endless blaze resolves"
        );
    }

    #[test]
    fn slime_wave_one_spawns_carry_their_size() {
        let mut gate = Gate::new(basic_slime(), "minecraft:overworld", [0.5, 100.0, 0.5], 7);
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        let early = run(&mut gate, &mut world, 100, true);
        assert!(
            spawns(&early).is_empty(),
            "wave 1 before its 100-tick setup"
        );
        let late = run(&mut gate, &mut world, 1, true);
        assert_eq!(spawns(&late).len(), 3);
        for effect in &late {
            if let Effect::Spawn { kind, size, .. } = effect {
                assert_eq!(*kind, "minecraft:slime");
                assert_eq!(*size, Some(1));
            }
        }
    }

    #[test]
    fn a_slime_gate_persists_like_emerald() {
        let mut gate = Gate::new(basic_slime(), "minecraft:overworld", [1.5, 90.0, -2.5], 42);
        gate.wave = 2;
        gate.active = true;
        let saved = gate.snapshot([401]).expect("an open slime gate snapshots");
        assert_eq!(saved.id, BASIC_SLIME);
        let text = encode_save(std::slice::from_ref(&saved));
        let decoded = decode_save(&text).expect("decodes");
        let (restored, pending) = restore_gate(&decoded[0]).expect("restores");
        assert_eq!(restored.def().id, BASIC_SLIME);
        assert_eq!(restored.def().waves[4].entities[0].size, Some(7));
        assert_eq!(pending, [401]);
    }

    #[test]
    fn the_basic_enderman_gateway_is_the_jar_definition() {
        let def = gateway(BASIC_ENDERMAN).expect("basic/enderman resolves");
        assert_eq!(def.id, "gateways:basic/enderman");
        assert_eq!(def.size, Size::Small);
        assert_eq!(def.rules, Rules::default(), "the jar declares no rules");
        assert_eq!(def.waves.len(), 5);
        let counts: Vec<u32> = def
            .waves
            .iter()
            .map(|wave| wave.entities.iter().map(|e| e.count).sum())
            .collect();
        assert_eq!(counts, [3, 3, 4, 4, 4]);
        assert!(
            def.waves
                .iter()
                .flat_map(|wave| &wave.entities)
                .all(|e| e.kind == "minecraft:enderman")
        );
        let setups: Vec<u32> = def.waves.iter().map(|wave| wave.setup_time).collect();
        assert_eq!(setups, [100, 150, 200, 280, 340]);
        let maxes: Vec<u32> = def.waves.iter().map(|wave| wave.max_wave_time).collect();
        assert_eq!(maxes, [800, 1200, 1400, 1600, 2000]);
        assert_eq!(
            def.waves[0].modifiers,
            [AttrMod {
                attribute: "generic.movement_speed",
                operation: AttrOp::AddMultipliedTotal,
                value: -0.2,
            }]
        );
        assert_eq!(
            def.waves[0].rewards,
            [Reward::EntityLoot {
                entity: "minecraft:enderman",
                rolls: 15,
                size: None,
            }]
        );
        assert_eq!(
            def.waves[3].rewards,
            [Reward::EntityLoot {
                entity: "minecraft:enderman",
                rolls: 45,
                size: None,
            }]
        );
        let flaming = &def.waves[4].entities[0];
        assert_eq!(flaming.count, 1);
        assert_eq!(flaming.name, Some("Flaming Enderman"));
        assert_eq!(flaming.fire_ticks, Some(32767));
        assert_eq!(
            flaming.effects,
            [EffectMod {
                effect: "minecraft:fire_resistance",
                amplifier: 0,
            }]
        );
        assert!(flaming.mods.contains(&AttrMod {
            attribute: "generic.max_health",
            operation: AttrOp::AddValue,
            value: 8.0,
        }));
        assert!(flaming.mods.contains(&AttrMod {
            attribute: "apothic_attributes:fire_damage",
            operation: AttrOp::AddValue,
            value: 4.0,
        }));
        assert_eq!(def.waves[4].entities[1].count, 3);
        assert_eq!(def.waves[4].entities[1].fire_ticks, None);
        assert_eq!(def.waves[4].rewards, [Reward::Experience { xp: 500 }]);
        assert_eq!(
            def.rewards,
            [Reward::EntityLoot {
                entity: "minecraft:enderman",
                rolls: 100,
                size: None,
            }]
        );
    }

    #[test]
    fn enderman_wave_five_spawns_carry_fire_name_and_effects() {
        let mut gate = Gate::new(
            basic_enderman(),
            "minecraft:overworld",
            [0.5, 100.0, 0.5],
            7,
        );
        gate.wave = 4;
        gate.ticks_active = 341;
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        let effects = run(&mut gate, &mut world, 1, true);
        let spawned: Vec<&Effect> = effects
            .iter()
            .filter(|e| matches!(e, Effect::Spawn { .. }))
            .collect();
        assert_eq!(spawned.len(), 4);
        let flaming = spawned.first().expect("the flaming spawn is first");
        match flaming {
            Effect::Spawn {
                kind,
                name,
                fire_ticks,
                effects,
                entity_modifiers,
                ..
            } => {
                assert_eq!(*kind, "minecraft:enderman");
                assert_eq!(*name, Some("Flaming Enderman"));
                assert_eq!(*fire_ticks, Some(32767));
                assert_eq!(
                    effects,
                    &[EffectMod {
                        effect: "minecraft:fire_resistance",
                        amplifier: 0,
                    }]
                );
                assert!(entity_modifiers.contains(&AttrMod {
                    attribute: "generic.max_health",
                    operation: AttrOp::AddValue,
                    value: 8.0,
                }));
            }
            _ => unreachable!(),
        }
        for plain in &spawned[1..] {
            match plain {
                Effect::Spawn {
                    fire_ticks,
                    effects,
                    entity_modifiers,
                    name,
                    ..
                } => {
                    assert_eq!(*name, None);
                    assert_eq!(*fire_ticks, None);
                    assert!(effects.is_empty());
                    assert!(entity_modifiers.is_empty());
                }
                _ => unreachable!(),
            }
        }
    }

    #[test]
    fn an_enderman_gate_persists_like_emerald() {
        let mut gate = Gate::new(
            basic_enderman(),
            "minecraft:overworld",
            [1.5, 90.0, -2.5],
            42,
        );
        gate.wave = 4;
        gate.active = true;
        let saved = gate
            .snapshot([501, 502])
            .expect("an open enderman gate snapshots");
        assert_eq!(saved.id, BASIC_ENDERMAN);
        let text = encode_save(std::slice::from_ref(&saved));
        let decoded = decode_save(&text).expect("decodes");
        let (restored, pending) = restore_gate(&decoded[0]).expect("restores");
        assert_eq!(restored.def().id, BASIC_ENDERMAN);
        assert_eq!(restored.def().waves[4].entities[0].fire_ticks, Some(32767));
        assert_eq!(pending, [501, 502]);
    }

    #[test]
    fn the_overworldian_nights_gateway_is_the_jar_definition() {
        let def = gateway(OVERWORLD_NIGHTS).expect("overworldian_nights resolves");
        assert_eq!(def.id, "gateways:overworldian_nights");
        assert_eq!(def.size, Size::Medium);
        assert!(def.rules.allow_discarding, "the jar's only rule");
        assert_eq!(def.rules.spawn_range, 8.0);
        assert_eq!(def.rules.leash_range, 32.0);
        assert!(!Rules::default().allow_discarding);
        assert_eq!(def.waves.len(), 4);
        let counts: Vec<u32> = def
            .waves
            .iter()
            .map(|wave| wave.entities.iter().map(|e| e.count).sum())
            .collect();
        assert_eq!(counts, [10, 19, 19, 11]);
        let setups: Vec<u32> = def.waves.iter().map(|wave| wave.setup_time).collect();
        assert_eq!(setups, [100, 400, 400, 400]);
        let maxes: Vec<u32> = def.waves.iter().map(|wave| wave.max_wave_time).collect();
        assert_eq!(maxes, [1000, 1000, 1600, 2000]);
        let kinds = |wave: usize| -> Vec<(&'static str, u32)> {
            def.waves[wave]
                .entities
                .iter()
                .map(|e| (e.kind, e.count))
                .collect()
        };
        assert_eq!(
            kinds(0),
            [
                ("minecraft:zombie", 5),
                ("minecraft:skeleton", 3),
                ("minecraft:spider", 1),
                ("minecraft:creeper", 1),
            ]
        );
        assert_eq!(
            kinds(3),
            [
                ("minecraft:zombie", 5),
                ("minecraft:skeleton", 3),
                ("minecraft:creeper", 2),
                ("minecraft:witch", 1),
            ]
        );
        assert_eq!(def.waves[3].entities[0].name, Some("Undead Legionnaire"));
        assert_eq!(
            def.waves[0].rewards[0],
            Reward::EntityLoot {
                entity: "minecraft:zombie",
                rolls: 10,
                size: None,
            }
        );
        assert!(
            def.waves[3].rewards.contains(&Reward::EntityLoot {
                entity: "minecraft:spider",
                rolls: 20,
                size: None,
            }),
            "wave 4 pays spider loot though it spawns none (jar quirk)"
        );
        assert_eq!(
            def.rewards,
            [Reward::LootTable {
                table: "minecraft:chests/simple_dungeon",
                rolls: 10,
            }]
        );
    }

    #[test]
    fn overworldian_wave_one_spawns_the_mixed_ten() {
        let mut gate = Gate::new(
            overworldian_nights(),
            "minecraft:overworld",
            [0.5, 100.0, 0.5],
            7,
        );
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        let early = run(&mut gate, &mut world, 100, true);
        assert!(
            spawns(&early).is_empty(),
            "wave 1 before its 100-tick setup"
        );
        let late = run(&mut gate, &mut world, 1, true);
        let mut by_kind: Vec<(&str, usize)> = Vec::new();
        for (kind, _) in spawns(&late) {
            match by_kind.iter_mut().find(|(k, _)| *k == kind) {
                Some((_, n)) => *n += 1,
                None => by_kind.push((kind, 1)),
            }
        }
        by_kind.sort();
        assert_eq!(
            by_kind,
            [
                ("minecraft:creeper", 1),
                ("minecraft:skeleton", 3),
                ("minecraft:spider", 1),
                ("minecraft:zombie", 5),
            ]
        );
    }

    #[test]
    fn overworldian_completion_pays_the_loot_table() {
        let mut gate = Gate::new(
            overworldian_nights(),
            "minecraft:overworld",
            [0.5, 100.0, 0.5],
            7,
        );
        gate.wave = 4;
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        let effects = run(&mut gate, &mut world, 1, true);
        assert!(
            effects.contains(&Effect::LootTable {
                table: "minecraft:chests/simple_dungeon",
                rolls: 10,
            }),
            "completion emits the loot table, got {effects:?}"
        );
        assert!(effects.contains(&Effect::Completed));
        assert!(gate.is_finished());
    }

    #[test]
    fn an_overworldian_gate_persists_like_emerald() {
        let mut gate = Gate::new(
            overworldian_nights(),
            "minecraft:overworld",
            [1.5, 90.0, -2.5],
            42,
        );
        gate.wave = 1;
        gate.active = true;
        let saved = gate.snapshot([601]).expect("an open nights gate snapshots");
        assert_eq!(saved.id, OVERWORLD_NIGHTS);
        let text = encode_save(std::slice::from_ref(&saved));
        let decoded = decode_save(&text).expect("decodes");
        let (restored, pending) = restore_gate(&decoded[0]).expect("restores");
        assert_eq!(restored.def().id, OVERWORLD_NIGHTS);
        assert!(restored.def().rules.allow_discarding);
        assert_eq!(pending, [601]);
    }

    #[test]
    fn the_hellish_fortress_gateway_is_the_jar_definition() {
        let def = gateway(HELLISH_FORTRESS).expect("hellish_fortress resolves");
        assert_eq!(def.id, "gateways:hellish_fortress");
        assert_eq!(def.size, Size::Large);
        assert_eq!(def.rules, Rules::default(), "the jar declares no rules");
        assert!(!def.rules.allow_discarding);
        assert_eq!(def.rules.spawn_range, 8.0);
        assert_eq!(def.rules.leash_range, 32.0);
        assert_eq!(def.waves.len(), 4);
        let counts: Vec<u32> = def
            .waves
            .iter()
            .map(|wave| wave.entities.iter().map(|e| e.count).sum())
            .collect();
        assert_eq!(counts, [8, 16, 19, 9]);
        let setups: Vec<u32> = def.waves.iter().map(|wave| wave.setup_time).collect();
        assert_eq!(setups, [100, 200, 400, 400]);
        let maxes: Vec<u32> = def.waves.iter().map(|wave| wave.max_wave_time).collect();
        assert_eq!(maxes, [600, 1200, 1600, 2400]);
        let kinds = |wave: usize| -> Vec<(&'static str, u32)> {
            def.waves[wave]
                .entities
                .iter()
                .map(|e| (e.kind, e.count))
                .collect()
        };
        assert_eq!(
            kinds(0),
            [
                ("minecraft:zombified_piglin", 5),
                ("minecraft:wither_skeleton", 3),
            ]
        );
        assert_eq!(
            kinds(3),
            [
                ("minecraft:piglin_brute", 1),
                ("minecraft:wither_skeleton", 5),
                ("minecraft:blaze", 3),
            ]
        );
        let ranger = &def.waves[2].entities[2];
        assert_eq!(ranger.name, Some("Withered Ranger"));
        assert_eq!(ranger.equipment, CHAIN_WITH_BOW);
        let brute = &def.waves[3].entities[0];
        assert_eq!(brute.name, Some("Butcher"));
        assert!(brute.immune_to_zombification);
        assert_eq!(brute.equipment, GOLD_WITH_AXE);
        assert!(brute.mods.contains(&AttrMod {
            attribute: "generic.max_health",
            operation: AttrOp::AddValue,
            value: 30.0,
        }));
        assert_eq!(
            def.waves[0].rewards[0],
            Reward::EntityLoot {
                entity: "minecraft:zombified_piglin",
                rolls: 10,
                size: None,
            }
        );
        assert_eq!(
            def.rewards,
            [
                Reward::LootTable {
                    table: "minecraft:chests/nether_bridge",
                    rolls: 10,
                },
                Reward::TaggedStack {
                    item: "minecraft:spawner",
                    count: 1,
                    spawn_entity: "minecraft:wither_skeleton",
                    display_name: "Wither Skeleton Spawner",
                },
            ]
        );
    }

    /// The gear sets' drop chances (Placebo `WeightedItemStack`): the jar
    /// declares one entry per slot with `drop_chance: 0`, so the gear never
    /// drops - `Some(0.0)` on every carried piece, never `None` (upstream's -1
    /// leaves the vanilla chance).
    #[test]
    fn every_gear_piece_carries_its_jar_drop_chance() {
        let chain = [
            ("head", "minecraft:chainmail_helmet"),
            ("chest", "minecraft:chainmail_chestplate"),
            ("legs", "minecraft:chainmail_leggings"),
            ("feet", "minecraft:chainmail_boots"),
            ("mainhand", "minecraft:bow"),
        ];
        let gold = [
            ("head", "minecraft:golden_helmet"),
            ("chest", "minecraft:golden_chestplate"),
            ("legs", "minecraft:golden_leggings"),
            ("feet", "minecraft:golden_boots"),
            ("mainhand", "minecraft:golden_axe"),
        ];
        for (set, expected) in [(CHAIN_WITH_BOW, chain), (GOLD_WITH_AXE, gold)] {
            assert_eq!(set.len(), expected.len(), "one entry per declared slot");
            for (piece, (slot, item)) in set.iter().zip(expected) {
                assert_eq!((piece.slot, piece.item), (slot, item));
                assert_eq!(
                    piece.drop_chance,
                    Some(0.0),
                    "{}: the jar declares drop_chance 0",
                    piece.item
                );
            }
        }
    }

    #[test]
    fn hellish_wave_one_spawns_the_mixed_eight() {
        let mut gate = Gate::new(
            hellish_fortress(),
            "minecraft:overworld",
            [0.5, 100.0, 0.5],
            7,
        );
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        let early = run(&mut gate, &mut world, 100, true);
        assert!(
            spawns(&early).is_empty(),
            "wave 1 before its 100-tick setup"
        );
        let late = run(&mut gate, &mut world, 1, true);
        let mut by_kind: Vec<(&str, usize)> = Vec::new();
        for (kind, _) in spawns(&late) {
            match by_kind.iter_mut().find(|(k, _)| *k == kind) {
                Some((_, n)) => *n += 1,
                None => by_kind.push((kind, 1)),
            }
        }
        by_kind.sort();
        assert_eq!(
            by_kind,
            [
                ("minecraft:wither_skeleton", 3),
                ("minecraft:zombified_piglin", 5),
            ]
        );
    }

    #[test]
    fn hellish_completion_pays_the_bridge_table_and_tagged_spawner() {
        let mut gate = Gate::new(
            hellish_fortress(),
            "minecraft:overworld",
            [0.5, 100.0, 0.5],
            7,
        );
        gate.wave = 4;
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        let effects = run(&mut gate, &mut world, 1, true);
        assert!(
            effects.contains(&Effect::LootTable {
                table: "minecraft:chests/nether_bridge",
                rolls: 10,
            }),
            "completion emits the bridge table, got {effects:?}"
        );
        assert!(
            effects.contains(&Effect::DropTagged {
                item: "minecraft:spawner",
                count: 1,
                spawn_entity: "minecraft:wither_skeleton",
                display_name: "Wither Skeleton Spawner",
            }),
            "completion emits the tagged spawner, got {effects:?}"
        );
        assert!(effects.contains(&Effect::Completed));
        assert!(gate.is_finished());
    }

    #[test]
    fn a_hellish_gate_persists_like_emerald() {
        let mut gate = Gate::new(
            hellish_fortress(),
            "minecraft:overworld",
            [1.5, 90.0, -2.5],
            42,
        );
        gate.wave = 1;
        gate.active = true;
        let saved = gate
            .snapshot([601])
            .expect("an open fortress gate snapshots");
        assert_eq!(saved.id, HELLISH_FORTRESS);
        let text = encode_save(std::slice::from_ref(&saved));
        let decoded = decode_save(&text).expect("decodes");
        let (restored, pending) = restore_gate(&decoded[0]).expect("restores");
        assert_eq!(restored.def().id, HELLISH_FORTRESS);
        assert_eq!(pending, [601]);
    }

    fn endless_total(wave: &Wave) -> u32 {
        wave.entities.iter().map(|e| e.count).sum()
    }

    fn endless_loot_rolls(wave: &Wave) -> u32 {
        wave.rewards
            .iter()
            .map(|r| match r {
                Reward::EntityLoot { rolls, .. } => *rolls,
                _ => 0,
            })
            .sum()
    }

    #[test]
    fn the_endless_blaze_gateway_generates_the_jar_waves() {
        let def = gateway(ENDLESS_BLAZE).expect("endless/blaze resolves");
        assert_eq!(def.id, "gateways:endless/blaze");
        assert_eq!(def.size, Size::Medium);
        assert_eq!(def.rules, Rules::default());
        // Wave 1: the plain base wave (applications min(1/3,10)=0, min(1/5,3)=0).
        let w1 = def.wave_at(0);
        assert_eq!(endless_total(&w1), 3);
        assert_eq!(w1.setup_time, 100);
        assert_eq!(w1.max_wave_time, 800);
        assert!(w1.modifiers.is_empty());
        assert_eq!(endless_loot_rolls(&w1), 10);
        // Wave 3: first entity stacking (min(3/3,10)=1): +3 blazes, +10 rolls,
        // setup 100-10, max 800-40. Health not yet (min(3/5,3)=0).
        let w3 = def.wave_at(2);
        assert_eq!(endless_total(&w3), 6);
        assert_eq!(w3.setup_time, 90);
        assert_eq!(w3.max_wave_time, 760);
        assert!(w3.modifiers.is_empty());
        assert_eq!(endless_loot_rolls(&w3), 20);
        // Wave 5: first health application (min(5/5,3)=1): one +0.15 entry.
        let w5 = def.wave_at(4);
        assert_eq!(endless_total(&w5), 6);
        assert_eq!(
            w5.modifiers,
            [AttrMod {
                attribute: "minecraft:generic.max_health",
                operation: AttrOp::AddMultipliedTotal,
                value: 0.15,
            }]
        );
        // Wave 6: second entity stacking (min(6/3,10)=2): 9 blazes, loot 30.
        let w6 = def.wave_at(5);
        assert_eq!(endless_total(&w6), 9);
        assert_eq!(w6.setup_time, 80);
        assert_eq!(w6.max_wave_time, 720);
        assert_eq!(endless_loot_rolls(&w6), 30);
        // Wave 10: a=3 (12 blazes, setup 70, max 680), h=2 (two +0.15 entries).
        let w10 = def.wave_at(9);
        assert_eq!(endless_total(&w10), 12);
        assert_eq!(w10.setup_time, 70);
        assert_eq!(w10.max_wave_time, 680);
        assert_eq!(w10.modifiers.len(), 2);
        assert_eq!(endless_loot_rolls(&w10), 40);
        // Wave 33: caps reached: a=10 (33 blazes, setup floored at 0, max 400),
        // h=3 (three +0.15 entries).
        let w33 = def.wave_at(32);
        assert_eq!(endless_total(&w33), 33);
        assert_eq!(w33.setup_time, 0);
        assert_eq!(w33.max_wave_time, 400);
        assert_eq!(w33.modifiers.len(), 3);
    }

    #[test]
    fn endless_waves_spawn_stacked_counts_and_never_complete() {
        let mut gate = Gate::new(endless_blaze(), "minecraft:overworld", [0.5, 100.0, 0.5], 7);
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        let expected = [3u32, 3, 6, 6, 6, 9];
        for (index, want) in expected.iter().enumerate() {
            let mut spawned = 0usize;
            let mut guard = 0;
            while spawned == 0 && guard < 600 {
                let effects = run(&mut gate, &mut world, 1, true);
                spawned = spawns(&effects).len();
                guard += 1;
            }
            assert_eq!(spawned as u32, *want, "wave {} count", index + 1);
            world.alive.clear();
            let done = run(&mut gate, &mut world, 1, true);
            assert!(
                done.iter()
                    .any(|e| matches!(e, Effect::Loot { rolls: 10, .. })
                        || matches!(e, Effect::Loot { rolls: 20..=30, .. })),
            );
            assert!(!gate.is_finished(), "endless gate never completes");
            assert!(
                !done.contains(&Effect::Completed),
                "no completion at wave {}",
                index + 1
            );
        }
        assert_eq!(gate.wave(), expected.len());
    }

    #[test]
    fn an_endless_gate_persists_past_the_fixed_wave_lists() {
        let mut gate = Gate::new(
            endless_blaze(),
            "minecraft:the_nether",
            [1.5, 90.0, -2.5],
            42,
        );
        gate.wave = 6;
        gate.active = true;
        gate.ticks_active = 55;
        let saved = gate
            .snapshot([701, 702])
            .expect("an open endless gate snapshots");
        assert_eq!(saved.id, ENDLESS_BLAZE);
        let text = encode_save(std::slice::from_ref(&saved));
        let decoded = decode_save(&text).expect("decodes");
        let (restored, pending) = restore_gate(&decoded[0]).expect("restores");
        assert_eq!(restored.def().id, ENDLESS_BLAZE);
        assert_eq!(endless_total(&restored.def().wave_at(6)), 9);
        assert_eq!(pending, [701, 702]);
    }

    #[test]
    fn a_blaze_gate_persists_like_emerald() {
        let mut gate = Gate::new(basic_blaze(), "minecraft:the_nether", [1.5, 90.0, -2.5], 42);
        gate.wave = 2;
        gate.active = true;
        gate.ticks_active = 55;
        let saved = gate
            .snapshot([301, 302])
            .expect("an open blaze gate snapshots");
        assert_eq!(saved.id, BASIC_BLAZE);
        let text = encode_save(std::slice::from_ref(&saved));
        let decoded = decode_save(&text).expect("decodes");
        let (restored, pending) = restore_gate(&decoded[0]).expect("restores");
        assert_eq!(restored.def().id, BASIC_BLAZE);
        assert_eq!(restored.def().waves.len(), 5);
        assert_eq!(pending, [301, 302]);
    }

    // ---- failure effects (gate/Failure.java) --------------------------------

    #[test]
    fn every_definition_carries_its_jar_failures() {
        assert_eq!(
            emerald_grove().failures,
            vec![Failure::Explosion {
                strength: 2.0,
                fire: true,
                block_damage: true
            }]
        );
        assert_eq!(
            hellish_fortress().failures,
            vec![
                Failure::Explosion {
                    strength: 4.0,
                    fire: true,
                    block_damage: true
                },
                Failure::Summon {
                    kind: "minecraft:blaze",
                    count: 2
                },
            ]
        );
        assert_eq!(
            overworldian_nights().failures,
            vec![
                Failure::MobEffect {
                    effect: "minecraft:blindness",
                    duration: 400,
                    amplifier: 0
                },
                Failure::Summon {
                    kind: "minecraft:witch",
                    count: 2
                },
            ]
        );
        for id in [BASIC_BLAZE, BASIC_SLIME, BASIC_ENDERMAN, ENDLESS_BLAZE] {
            assert!(
                gateway(id)
                    .expect("the definition resolves")
                    .failures
                    .is_empty(),
                "{id} declares no failures"
            );
        }
    }

    #[test]
    fn a_timed_out_wave_runs_its_failure_list_in_order() {
        let mut gate = Gate::new(
            hellish_fortress(),
            "minecraft:the_nether",
            [0.5, 100.0, 0.5],
            7,
        );
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 101, true);
        // Wave 1's max time is 600 ticks after it starts.
        let effects = run(&mut gate, &mut world, 700, true);
        let failed = effects
            .iter()
            .position(|effect| matches!(effect, Effect::Failed(FailureReason::TimerElapsed)))
            .expect("the wave timer failed the gate");
        // The real bolt on the gate, then the visual bolts of the discarded
        // wave mobs (hellish wave 1 tracks eight), then the jar's failure list.
        assert!(
            matches!(
                effects[failed + 1],
                Effect::Lightning {
                    visual_only: false,
                    ..
                }
            ),
            "the gate bolt runs first: {:?}",
            effects[failed + 1]
        );
        let bolts = effects[failed + 2..]
            .iter()
            .take_while(|effect| matches!(effect, Effect::LightningOnMob { .. }))
            .count();
        assert_eq!(bolts, 8, "one visual bolt per remaining wave mob");
        match &effects[failed + 2 + bolts] {
            Effect::Explode {
                strength,
                fire,
                block_damage,
            } => {
                assert!((*strength - 4.0).abs() < f32::EPSILON);
                assert!(*fire);
                assert!(*block_damage);
            }
            other => panic!("the explosion failure did not run first: {other:?}"),
        }
        match &effects[failed + 3 + bolts] {
            Effect::Summon { kind, .. } => assert_eq!(*kind, "minecraft:blaze"),
            other => panic!("the blaze summon did not run second: {other:?}"),
        }
        assert_eq!(
            effects[failed + 3 + bolts..]
                .iter()
                .filter(|effect| matches!(effect, Effect::Summon { .. }))
                .count(),
            2,
            "the jar summons two blazes"
        );
        assert!(gate.is_finished());
    }

    #[test]
    fn a_failure_strikes_the_gate_before_its_failure_list() {
        let mut gate = Gate::new(
            hellish_fortress(),
            "minecraft:the_nether",
            [0.5, 100.0, 0.5],
            7,
        );
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 101, true);
        let tracked = gate.tracked().to_vec();
        assert_eq!(
            tracked.len(),
            8,
            "hellish wave 1 is five piglins and three wither skeletons"
        );
        // Wave 1's max time is 600 ticks after it starts.
        let effects = run(&mut gate, &mut world, 700, true);
        let failed = effects
            .iter()
            .position(|effect| matches!(effect, Effect::Failed(FailureReason::TimerElapsed)))
            .expect("the wave timer failed the gate");
        assert_eq!(
            effects[failed + 1],
            Effect::Lightning {
                pos: [0.5, 100.0, 0.5],
                visual_only: false
            },
            "spawnLightningOn(this, false): the real bolt lands on the gateway first"
        );
        let mob_bolts: Vec<u32> = effects[failed + 2..]
            .iter()
            .map_while(|effect| match effect {
                Effect::LightningOnMob { id } => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(
            mob_bolts, tracked,
            "spawnLightningOn(e, true) for each remaining wave mob, in tracked order"
        );
        assert!(
            matches!(effects[failed + 2 + tracked.len()], Effect::Explode { .. }),
            "the declared failure list runs after the bolts"
        );
    }

    #[test]
    fn kept_wave_mobs_get_no_bolt() {
        let mut def = basic_blaze();
        def.rules.remove_on_failure = false;
        let mut gate = Gate::new(def, "minecraft:overworld", [0.5, 100.0, 0.5], 7);
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 101, true);
        assert_eq!(
            gate.tracked().len(),
            3,
            "basic/blaze wave 1 is three blazes"
        );
        // Wave 1's max time is 800 ticks after its 100-tick setup.
        let effects = run(&mut gate, &mut world, 900, true);
        let failed = effects
            .iter()
            .position(|effect| matches!(effect, Effect::Failed(FailureReason::TimerElapsed)))
            .expect("the wave timer failed the gate");
        assert_eq!(
            effects[failed + 1],
            Effect::Lightning {
                pos: [0.5, 100.0, 0.5],
                visual_only: false
            }
        );
        assert!(
            effects[failed + 2..]
                .iter()
                .all(|effect| !matches!(effect, Effect::LightningOnMob { .. })),
            "remove_on_failure=false keeps the mobs: no bolt discards them"
        );
    }

    #[test]
    fn a_gate_with_no_failure_list_only_reports_the_reason_and_the_bolt() {
        let mut gate = Gate::new(basic_blaze(), "minecraft:overworld", [0.5, 100.0, 0.5], 7);
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 101, true);
        let effects = run(&mut gate, &mut world, 201, false);
        let failed = effects
            .iter()
            .position(|effect| matches!(effect, Effect::Failed(FailureReason::NoNearbyPlayer)))
            .expect("the no-player grace failed the gate");
        assert_eq!(
            effects[failed + 1],
            Effect::Lightning {
                pos: [0.5, 100.0, 0.5],
                visual_only: false
            }
        );
        assert!(
            effects[failed + 2..]
                .iter()
                .all(|effect| matches!(effect, Effect::LightningOnMob { .. })),
            "basic/blaze declares no failures: only the mob bolts may follow"
        );
    }

    #[test]
    fn a_failure_summon_lands_at_a_spawn_position() {
        let mut gate = Gate::new(
            overworldian_nights(),
            "minecraft:overworld",
            [0.5, 100.0, 0.5],
            7,
        );
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 101, true);
        let effects = run(&mut gate, &mut world, 201, false);
        let witch = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::Summon { kind, pos } if *kind == "minecraft:witch" => Some(*pos),
                _ => None,
            })
            .expect("a witch is summoned");
        assert_ne!(
            witch,
            [0.5, 100.0, 0.5],
            "the summon uses open_field placement, not the gate position"
        );
    }

    #[test]
    fn a_failed_spawn_runs_the_failure_list_at_the_gate() {
        let mut gate = Gate::new(
            overworldian_nights(),
            "minecraft:overworld",
            [0.5, 100.0, 0.5],
            7,
        );
        let effects = gate.spawn_failed();
        assert!(matches!(
            effects.first(),
            Some(Effect::Failed(FailureReason::SpawnFailed))
        ));
        assert_eq!(
            effects[1],
            Effect::Lightning {
                pos: [0.5, 100.0, 0.5],
                visual_only: false
            },
            "a failed spawn strikes the gate like any failure"
        );
        let witches: Vec<[f64; 3]> = effects
            .iter()
            .filter_map(|effect| match effect {
                Effect::Summon { kind, pos } if *kind == "minecraft:witch" => Some(*pos),
                _ => None,
            })
            .collect();
        assert_eq!(
            witches,
            vec![[0.5, 100.0, 0.5]; 2],
            "without a level in scope the summon falls back to the gate position"
        );
        assert!(gate.is_finished());
    }

    #[test]
    fn every_carried_definition_gets_the_follow_range_boost() {
        assert_eq!(Rules::default().follow_range_boost, 32.0);
        for id in [
            EMERALD_GROVE,
            BASIC_BLAZE,
            BASIC_SLIME,
            BASIC_ENDERMAN,
            OVERWORLD_NIGHTS,
            HELLISH_FORTRESS,
            ENDLESS_BLAZE,
        ] {
            let def = gateway(id).expect("definition resolves");
            assert_eq!(def.rules.follow_range_boost, 32.0, "{id}");
            assert_eq!(
                def.rules.follow_range_modifier(),
                Some(AttrMod {
                    attribute: "minecraft:follow_range",
                    operation: AttrOp::AddValue,
                    value: 32.0,
                }),
                "{id}"
            );
        }
    }

    #[test]
    fn a_non_positive_follow_range_boost_adds_no_modifier() {
        for boost in [0.0, -1.0] {
            let rules = Rules {
                follow_range_boost: boost,
                ..Rules::default()
            };
            assert_eq!(rules.follow_range_modifier(), None, "{boost}");
        }
        let rules = Rules {
            follow_range_boost: 12.5,
            ..Rules::default()
        };
        assert_eq!(
            rules.follow_range_modifier(),
            Some(AttrMod {
                attribute: "minecraft:follow_range",
                operation: AttrOp::AddValue,
                value: 12.5,
            })
        );
    }

    #[test]
    fn a_new_gateway_shows_an_empty_boss_bar() {
        assert_eq!(
            gate().boss_bar(),
            Some(BossBarView {
                value: 0,
                max: 5,
                status: "Wave 1 starting in 10.0s".to_owned(),
            }),
            "emerald_grove's first wave is five zombies after two hundred setup ticks"
        );
    }

    #[test]
    fn the_boss_bar_counts_the_wave_enemies_as_they_die() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 205, true);
        let bar = gate.boss_bar().expect("an open gateway has a bar");
        assert_eq!(
            (bar.value, bar.max),
            (0, 5),
            "wave 1 spawned five zombies, none dead"
        );
        assert!(
            bar.status.starts_with("Wave: 1/4 | Time: "),
            "{}",
            bar.status
        );
        assert!(bar.status.ends_with(" | Enemies: 5"), "{}", bar.status);
        // Two of the wave's five zombies die; the glue's tracked list prunes
        // them on the next tick.
        world.alive.truncate(3);
        run(&mut gate, &mut world, 1, true);
        let bar = gate.boss_bar().expect("an open gateway has a bar");
        assert_eq!(
            (bar.value, bar.max),
            (2, 5),
            "two of five dead is two fifths"
        );
        assert!(bar.status.ends_with(" | Enemies: 3"), "{}", bar.status);
    }

    #[test]
    fn the_boss_bar_timer_ticks_down() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        let first = gate.boss_bar().expect("an open gateway has a bar").status;
        run(&mut gate, &mut world, 20, true);
        let second = gate.boss_bar().expect("an open gateway has a bar").status;
        assert_ne!(first, second, "one second of ticks changes the timer line");
        assert_eq!(second, "Wave 1 starting in 9.0s");
    }

    #[test]
    fn the_boss_bar_advances_to_the_next_wave() {
        let mut gate = gate();
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 205, true);
        world.alive.clear();
        run(&mut gate, &mut world, 1, true);
        let bar = gate.boss_bar().expect("an open gateway has a bar");
        assert_eq!(
            (bar.value, bar.max),
            (0, 5),
            "wave 2 is five spiders, none dead yet"
        );
        assert!(
            bar.status.starts_with("Wave 2 starting in "),
            "{}",
            bar.status
        );
    }

    #[test]
    fn the_boss_bar_time_format_is_the_vanilla_shape() {
        assert_eq!(format_ticks(0), "0.0s");
        assert_eq!(format_ticks(10), "0.5s");
        assert_eq!(format_ticks(200), "10.0s");
        assert_eq!(format_ticks(1200), "1m 0.0s");
        assert_eq!(format_ticks(1266), "1m 3.3s");
    }

    #[test]
    fn an_endless_gateway_shows_a_name_plate_instead_of_a_bar() {
        let gate = Gate::new(endless_blaze(), "minecraft:overworld", [0.5, 100.0, 0.5], 7);
        assert_eq!(
            gate.boss_bar(),
            None,
            "endless/blaze declares the NAME_PLATE mode, so it has no bar"
        );
        assert_eq!(
            gate.name_plate().as_deref(),
            Some("gateways.endless/blaze"),
            "the plate is titled with the definition id as a translation key"
        );
    }

    #[test]
    fn the_name_plate_status_line_names_the_wave_time_and_enemies() {
        let mut gate = Gate::new(
            endless_blaze(),
            "minecraft:overworld",
            [0.5, 100.0, -12.5],
            7,
        );
        let setup = gate
            .boss_status()
            .expect("an open gateway has a status line");
        assert!(setup.starts_with("Wave 1 starting in "), "{setup}");
        assert!(setup.ends_with(" | Enemies Incoming: 3"), "{setup}");
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 105, true);
        let fighting = gate
            .boss_status()
            .expect("an open gateway has a status line");
        assert!(
            fighting.starts_with("Wave: 1/\u{221E} | Time Remaining: "),
            "{fighting}"
        );
        assert!(
            fighting.ends_with(" | Enemies: 3/3 | Modifiers Active: 0"),
            "{fighting}"
        );
    }

    #[test]
    fn the_name_plate_status_timer_ticks() {
        let mut gate = Gate::new(
            endless_blaze(),
            "minecraft:overworld",
            [0.5, 100.0, -12.5],
            7,
        );
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 105, true);
        let first = gate.boss_status().expect("a status line");
        run(&mut gate, &mut world, 20, true);
        let second = gate.boss_status().expect("a status line");
        assert_ne!(first, second, "twenty ticks change the timer line");
    }

    #[test]
    fn the_name_plate_status_enemies_fall_as_the_wave_dies() {
        let mut gate = Gate::new(
            endless_blaze(),
            "minecraft:overworld",
            [0.5, 100.0, -12.5],
            7,
        );
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 105, true);
        world.alive.truncate(1);
        run(&mut gate, &mut world, 1, true);
        let status = gate.boss_status().expect("a status line");
        assert!(
            status.ends_with(" | Enemies: 1/3 | Modifiers Active: 0"),
            "{status}"
        );
    }

    #[test]
    fn a_finished_gateway_has_no_status_line() {
        let mut gate = Gate::new(
            endless_blaze(),
            "minecraft:overworld",
            [0.5, 100.0, -12.5],
            7,
        );
        assert!(gate.boss_status().is_some());
        gate.spawn_failed();
        assert_eq!(gate.boss_status(), None, "a closed gateway has no status");
    }

    #[test]
    fn an_endless_bar_gateway_shows_its_endless_wave() {
        // No carried definition is both endless and bar-mode (`endless/blaze`
        // is a name plate), but the rule is general: the endless status names
        // the endless wave and the enemies incoming during setup.
        let mut def = endless_blaze();
        def.boss_event = BossEventMode::Bar;
        let mut gate = Gate::new(def, "minecraft:overworld", [0.5, 100.0, 0.5], 7);
        let bar = gate.boss_bar().expect("flipped to the bar mode");
        assert_eq!(bar.value, 0);
        assert!(bar.max >= 1, "the endless wave has enemies");
        assert!(
            bar.status.starts_with("Wave 1 starting in "),
            "{}",
            bar.status
        );
        let incoming = format!(" | Enemies Incoming: {}", bar.max);
        assert!(bar.status.ends_with(incoming.as_str()), "{}", bar.status);
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 105, true);
        let bar = gate.boss_bar().expect("flipped to the bar mode");
        assert!(
            bar.status.contains("Wave: 1/\u{221E} | Time Remaining: "),
            "{}",
            bar.status
        );
        let living = format!(" | Enemies: {}/{}", bar.max, bar.max);
        assert!(bar.status.contains(living.as_str()), "{}", bar.status);
    }

    #[test]
    fn an_endless_status_counts_its_modifier_applications() {
        let mut gate = Gate::new(endless_blaze(), "minecraft:overworld", [0.5, 100.0, 0.5], 7);
        gate.active = true;
        // Wave 1: neither modifier has applied yet (min(1/3,10)=0, min(1/5,3)=0).
        assert!(
            gate.boss_status()
                .expect("open")
                .contains("| Modifiers Active: 0"),
            "{}",
            gate.boss_status().expect("open")
        );
        gate.wave = 2; // wave 3: the every-3 modifier's first application
        assert!(
            gate.boss_status()
                .expect("open")
                .contains("| Modifiers Active: 1"),
            "{}",
            gate.boss_status().expect("open")
        );
        gate.wave = 4; // wave 5: both have applied once
        assert!(
            gate.boss_status()
                .expect("open")
                .contains("| Modifiers Active: 2"),
            "{}",
            gate.boss_status().expect("open")
        );
        gate.wave = 5; // wave 6: the every-3 modifier applied twice
        assert!(
            gate.boss_status()
                .expect("open")
                .contains("| Modifiers Active: 3"),
            "{}",
            gate.boss_status().expect("open")
        );
        gate.wave = 32; // wave 33: both at their caps (10 + 3)
        assert!(
            gate.boss_status()
                .expect("open")
                .contains("| Modifiers Active: 13"),
            "{}",
            gate.boss_status().expect("open")
        );
    }

    #[test]
    fn the_endless_setup_line_names_no_modifier_count() {
        // Upstream shows `endless.incoming`, not the bot line, while a wave sets up.
        let mut gate = Gate::new(endless_blaze(), "minecraft:overworld", [0.5, 100.0, 0.5], 7);
        gate.wave = 2; // the setup of wave 3
        let status = gate.boss_status().expect("open");
        assert!(status.contains("Wave 3 starting in "), "{status}");
        assert!(!status.contains("Modifiers Active"), "{status}");
    }

    #[test]
    fn a_normal_gateway_status_names_no_modifier_count() {
        let mut gate = gate();
        gate.active = true;
        assert!(
            !gate
                .boss_status()
                .expect("open")
                .contains("Modifiers Active")
        );
    }

    #[test]
    fn a_bar_gateway_has_no_name_plate() {
        let gate = gate();
        assert!(gate.boss_bar().is_some());
        assert_eq!(gate.name_plate(), None);
    }

    #[test]
    fn a_finished_name_plate_gateway_shows_no_plate() {
        let mut gate = Gate::new(endless_blaze(), "minecraft:overworld", [0.5, 100.0, 0.5], 7);
        assert!(gate.name_plate().is_some());
        gate.spawn_failed();
        assert_eq!(
            gate.name_plate(),
            None,
            "a closed gateway's plate is removed"
        );
    }

    #[test]
    fn the_endless_plate_bars_follow_the_wave_and_its_timer() {
        let mut gate = Gate::new(
            endless_blaze(),
            "minecraft:overworld",
            [0.5, 100.0, -12.5],
            7,
        );
        let setup = gate.plate_bars().expect("a name-plate gateway draws bars");
        assert_eq!(
            setup.top,
            PlateBar {
                filled: 0,
                total: 100
            }
        );
        assert_eq!(
            setup.bottom, setup.top,
            "during setup both bars are the setup's elapsed part"
        );
        let mut world = World {
            alive: Vec::new(),
            distances: Vec::new(),
        };
        run(&mut gate, &mut world, 50, true);
        let halfway = gate.plate_bars().expect("still open");
        assert_eq!(
            halfway.top,
            PlateBar {
                filled: 50,
                total: 100
            }
        );
        run(&mut gate, &mut world, 55, true);
        let fighting = gate.plate_bars().expect("still open");
        assert_eq!(
            fighting.top,
            PlateBar {
                filled: 3,
                total: 3
            },
            "all three blazes alive: the top bar is the remaining fraction"
        );
        assert!(
            fighting.bottom.filled < fighting.bottom.total,
            "the wave timer runs"
        );
        world.alive.truncate(1);
        run(&mut gate, &mut world, 1, true);
        let two_dead = gate.plate_bars().expect("still open");
        assert_eq!(
            two_dead.top,
            PlateBar {
                filled: 1,
                total: 3
            }
        );
    }

    #[test]
    fn a_bar_gateway_has_no_plate_bars() {
        assert_eq!(gate().plate_bars(), None);
    }

    #[test]
    fn a_finished_name_plate_gateway_has_no_plate_bars() {
        let mut gate = Gate::new(endless_blaze(), "minecraft:overworld", [0.5, 100.0, 0.5], 7);
        assert!(gate.plate_bars().is_some());
        gate.spawn_failed();
        assert_eq!(
            gate.plate_bars(),
            None,
            "a closed gateway's bars are removed with its plate"
        );
    }

    #[test]
    fn a_plate_bar_fills_at_most_its_whole() {
        assert_eq!(
            PlateBar {
                filled: 1,
                total: 4
            }
            .fraction(),
            0.25
        );
        assert_eq!(
            PlateBar {
                filled: 9,
                total: 4
            }
            .fraction(),
            1.0
        );
        assert_eq!(
            PlateBar {
                filled: 0,
                total: 0
            }
            .fraction(),
            0.0,
            "an empty whole draws nothing"
        );
    }

    #[test]
    fn every_definition_carries_its_jar_boss_event() {
        for id in [
            EMERALD_GROVE,
            BASIC_BLAZE,
            BASIC_SLIME,
            BASIC_ENDERMAN,
            OVERWORLD_NIGHTS,
            HELLISH_FORTRESS,
            ENDLESS_BLAZE,
        ] {
            let def = gateway(id).expect("definition resolves");
            let expected = if id == ENDLESS_BLAZE {
                BossEventMode::NamePlate
            } else {
                BossEventMode::Bar
            };
            assert_eq!(def.boss_event, expected, "{id}");
        }
    }

    #[test]
    fn every_definition_carries_its_jar_colour() {
        // The jar's `color` field per definition (`data/gateways/gateways/*.json`,
        // `#RRGGBB`), upstream's `Gateway.color()`: applied to the pearl texture,
        // the portal texture, the boss bar and the plate's bars.
        for (id, colour) in [
            (EMERALD_GROVE, 0x0005_6608),
            (BASIC_BLAZE, 0x00FF_FF84),
            (BASIC_SLIME, 0x0033_AE53),
            (BASIC_ENDERMAN, 0x0066_2266),
            (OVERWORLD_NIGHTS, 0x005C_54A4),
            (HELLISH_FORTRESS, 0x00CF_352E),
            (ENDLESS_BLAZE, 0x00FF_FF84),
        ] {
            let def = gateway(id).expect("definition resolves");
            assert_eq!(def.color, colour, "{id}");
        }
    }

    #[test]
    fn a_plate_bars_background_is_its_colour_at_full_alpha() {
        // Upstream: `int barColor = 0xFF000000 | state.color;` - the background
        // row behind each bar is the gateway's colour, opaque.
        for id in [
            EMERALD_GROVE,
            BASIC_BLAZE,
            BASIC_SLIME,
            BASIC_ENDERMAN,
            OVERWORLD_NIGHTS,
            HELLISH_FORTRESS,
            ENDLESS_BLAZE,
        ] {
            let def = gateway(id).expect("definition resolves");
            let argb = def.bar_background() as u32;
            assert_eq!(argb >> 24, 0xFF, "opaque background: {id}");
            assert_eq!(argb & 0x00FF_FFFF, def.color, "{id}");
            assert_ne!(
                def.bar_background(),
                0x4000_0000,
                "not the text display default: {id}"
            );
        }
        assert_eq!(
            endless_blaze().bar_background(),
            -124,
            "endless/blaze #FFFF84 reads 0xFFFFFF84"
        );
    }

    #[test]
    fn a_finished_gateway_has_no_boss_bar() {
        let mut gate = gate();
        assert!(gate.boss_bar().is_some());
        gate.spawn_failed();
        assert_eq!(gate.boss_bar(), None, "a closed gateway's bar is removed");
    }

    #[test]
    fn every_definition_has_a_boss_bar_of_at_least_one_wave() {
        for id in [
            EMERALD_GROVE,
            BASIC_BLAZE,
            BASIC_SLIME,
            BASIC_ENDERMAN,
            OVERWORLD_NIGHTS,
            HELLISH_FORTRESS,
            ENDLESS_BLAZE,
        ] {
            let def = gateway(id).expect("definition resolves");
            let gate = Gate::new(def, "minecraft:overworld", [0.5, 100.0, 0.5], 7);
            if id == ENDLESS_BLAZE {
                assert_eq!(gate.boss_bar(), None, "{id} declares a name plate");
                continue;
            }
            let bar = gate.boss_bar().expect("an open gateway has a bar");
            assert!(bar.max >= 1, "{id}");
            assert_eq!(bar.value, 0, "{id}");
        }
    }

    /// The tooltip lines as the support glue converts them, for an exact compare.
    fn tooltip_texts(id: &str, keys: TooltipKeys) -> Vec<(String, TooltipColor)> {
        let def = gateway(id).expect("definition resolves");
        let mut texts = Vec::new();
        for line in pearl_tooltip(&def, keys) {
            texts.push((line.text, line.color));
        }
        texts
    }

    fn expected(lines: &[(&str, TooltipColor)]) -> Vec<(String, TooltipColor)> {
        let mut out = Vec::new();
        for (text, color) in lines {
            out.push(((*text).to_owned(), *color));
        }
        out
    }

    #[test]
    fn a_normal_pearls_tooltip_names_its_gateway_and_counts_its_waves() {
        use TooltipColor::*;
        assert_eq!(
            tooltip_texts(EMERALD_GROVE, TooltipKeys::default()),
            expected(&[
                ("Gateway of the Emerald Grove", Gateway),
                ("4 Waves [shift]", Gray),
                ("1 Penalty [ctrl]", Red),
                ("Key Rewards", Green),
                ("Summons 6 Cow", Green),
                ("Summons 6 Chicken", Green),
                ("Summons 6 Sheep", Green),
                ("Summons 6 Pig", Green),
            ])
        );
    }

    #[test]
    fn an_endless_pearls_tooltip_lists_its_base_wave() {
        use TooltipColor::*;
        assert_eq!(
            tooltip_texts(ENDLESS_BLAZE, TooltipKeys::default()),
            expected(&[
                ("Endless Blaze Gateway", Gateway),
                ("Base Wave", Gray),
                ("Entities: ", SkyBlue),
                ("• 3 Blaze", SkyBlue),
                ("Rewards: ", Gold),
                ("• 10 Blaze Loot Rolls", Gold),
                ("2 Endless Modifiers [shift]", LightPurple),
            ])
        );
    }

    #[test]
    fn shift_expands_a_normal_wave_into_entities_and_rewards() {
        use TooltipColor::*;
        let keys = TooltipKeys {
            shift: true,
            ..TooltipKeys::default()
        };
        assert_eq!(
            tooltip_texts(EMERALD_GROVE, keys),
            expected(&[
                ("Gateway of the Emerald Grove", Gateway),
                ("Wave 1/4 [scroll]", Gray),
                ("Entities: ", SkyBlue),
                ("• 5 Zombie", SkyBlue),
                ("Rewards: ", Gold),
                ("• 16 Hay Block", Gold),
                ("1 Penalty [ctrl]", Red),
                ("Key Rewards", Green),
                ("Summons 6 Cow", Green),
                ("Summons 6 Chicken", Green),
                ("Summons 6 Sheep", Green),
                ("Summons 6 Pig", Green),
            ])
        );
    }

    #[test]
    fn shift_expands_an_endless_modifier() {
        use TooltipColor::*;
        let keys = TooltipKeys {
            shift: true,
            ..TooltipKeys::default()
        };
        assert_eq!(
            tooltip_texts(ENDLESS_BLAZE, keys),
            expected(&[
                ("Endless Blaze Gateway", Gateway),
                ("Base Wave", Gray),
                ("Entities: ", SkyBlue),
                ("• 3 Blaze", SkyBlue),
                ("Rewards: ", Gold),
                ("• 10 Blaze Loot Rolls", Gold),
                ("Endless Modifier 1/2 [scroll]", LightPurple),
                ("Applies every 3 waves. Max 10 applications.", LightPurple),
                ("-40 Max Wave Time", LightPurple),
                ("-10 Setup Time", LightPurple),
                ("Entities: ", SkyBlue),
                ("• 3 Blaze", SkyBlue),
                ("Rewards: ", Gold),
                ("• 10 Blaze Loot Rolls", Gold),
            ])
        );
    }

    #[test]
    fn control_expands_penalties_and_alt_expands_rule_changes() {
        use TooltipColor::*;
        let control = TooltipKeys {
            control: true,
            ..TooltipKeys::default()
        };
        assert_eq!(
            tooltip_texts(OVERWORLD_NIGHTS, control),
            expected(&[
                ("Gateway of Overworldian Nights", Gateway),
                ("4 Waves [shift]", Gray),
                ("Failure Penalties", Red),
                ("Blindness (0:20)", Red),
                ("Summons 2 Witch", Red),
                ("1 Rule Change [alt]", DarkGreen),
                ("Key Rewards", Green),
                ("10 Dungeon Loot Rolls", Green),
            ])
        );
        let alt = TooltipKeys {
            alt: true,
            ..TooltipKeys::default()
        };
        assert_eq!(
            tooltip_texts(OVERWORLD_NIGHTS, alt),
            expected(&[
                ("Gateway of Overworldian Nights", Gateway),
                ("4 Waves [shift]", Gray),
                ("2 Penalties [ctrl]", Red),
                ("Rule Changes", DarkGreen),
                ("Allow Discarding: Enabled [was Disabled]", DarkGreen),
                ("Key Rewards", Green),
                ("10 Dungeon Loot Rolls", Green),
            ])
        );
    }

    #[test]
    fn an_id_display_name_is_title_cased() {
        assert_eq!(
            display_name("minecraft:dark_oak_sapling"),
            "Dark Oak Sapling"
        );
        assert_eq!(display_name("minecraft:zombie_villager"), "Zombie Villager");
        assert_eq!(display_name("gateways:endless/blaze"), "Endless Blaze");
        assert_eq!(display_name("minecraft:hay_block"), "Hay Block");
    }

    #[test]
    fn every_carried_gateway_names_itself_first() {
        for id in [
            EMERALD_GROVE,
            BASIC_BLAZE,
            BASIC_SLIME,
            BASIC_ENDERMAN,
            OVERWORLD_NIGHTS,
            HELLISH_FORTRESS,
            ENDLESS_BLAZE,
        ] {
            let lines = tooltip_texts(id, TooltipKeys::default());
            assert!(lines.len() > 1, "{id} adds no tooltip");
            assert_eq!(lines[0].1, TooltipColor::Gateway, "{id}");
            assert!(!lines[0].0.is_empty(), "{id}");
            assert_ne!(lines[0].0, id, "{id} shows its raw id");
        }
    }

    #[test]
    fn the_pearl_model_follows_the_gateway_size() {
        assert_eq!(pearl_model(Some(Size::Small)), "small");
        assert_eq!(pearl_model(Some(Size::Medium)), "medium");
        assert_eq!(pearl_model(Some(Size::Large)), "large");
    }

    #[test]
    fn an_unbound_pearl_shows_the_large_model() {
        // Upstream `GatewaySizeProperty.get` answers "large" for a pearl with no
        // gateway bound, and its item definition's fallback is the large model.
        assert_eq!(pearl_model(None), "large");
    }

    #[test]
    fn the_pearl_tint_is_the_gateways_colour_with_opaque_alpha() {
        // Upstream `GatewayColorTintSource.calculate`: `0xFF000000 | color`.
        assert_eq!(pearl_tint(Some(0x0005_6608)), 0xFF05_6608);
        assert_eq!(pearl_tint(Some(0x00FF_FF84)), 0xFFFF_FF84);
        assert_eq!(pearl_tint(Some(0x00CF_352E)), 0xFFCF_352E);
    }

    #[test]
    fn an_unbound_pearl_keeps_upstreams_pale_blue() {
        // The source's `return 0xFFAAAAFF;` for a pearl with no gateway: the
        // pearl is still tinted, just not with a gateway colour.
        assert_eq!(pearl_tint(None), 0xFFAA_AAFF);
    }
}
