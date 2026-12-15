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
        }
    }
}

impl Rules {
    /// `Gateway.getLeashRangeSq`.
    #[must_use]
    pub fn leash_range_sq(self) -> f64 {
        self.leash_range * self.leash_range
    }
}

/// One `entities` entry of a wave (`gate/StandardWaveEntity.java`).
#[derive(Clone, Debug, PartialEq)]
pub struct WaveEntity {
    pub kind: &'static str,
    pub count: u32,
    /// A name over the mob (upstream's `desc` / `nbt.CustomName`).
    pub name: Option<&'static str>,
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
    /// (`Reward.EntityLootReward`).
    EntityLoot { entity: &'static str, rolls: u32 },
    /// `gateways:experience`: `xp` experience at the gateway
    /// (`Reward.ExperienceReward`; its `orb_size` only sizes the orbs).
    Experience { xp: u32 },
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

/// A gateway definition (`gate/normal/NormalGateway.java`).
#[derive(Clone, Debug, PartialEq)]
pub struct Gateway {
    pub id: &'static str,
    pub size: Size,
    pub rules: Rules,
    pub waves: Vec<Wave>,
    /// Rewards paid once the last wave is done and its loot has been dropped.
    pub rewards: Vec<Reward>,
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
    /// Spawn one mob of a wave at `pos`, with the wave's attribute modifiers.
    Spawn {
        kind: &'static str,
        name: Option<&'static str>,
        pos: [f64; 3],
        modifiers: Vec<AttrMod>,
    },
    /// Roll an entity's loot table `rolls` times and drop what it gives.
    Loot { entity: &'static str, rolls: u32 },
    /// Award experience at the gateway.
    Experience { xp: u32 },
    /// Drop one reward stack from the gateway.
    Drop { item: &'static str, count: u32 },
    /// Summon a completion-reward mob at `pos`.
    Summon { kind: &'static str, pos: [f64; 3] },
    /// Move an out-of-leash mob back near the gateway.
    Move { id: u32, pos: [f64; 3] },
    /// The gateway imploded; the glue removes the tracked mobs and says why.
    Failed(FailureReason),
    /// The last wave is done and paid: the gateway closes.
    Completed,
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
    /// True when this is the failure, so the glue reports it once.
    pub fn spawn_failed(&mut self) -> bool {
        if self.finished {
            return false;
        }
        self.finished = true;
        true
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
            return fail(&mut self.finished, FailureReason::TimerElapsed);
        }
        self.ticks_active = self.ticks_active.saturating_add(1);

        // No nearby player counts down a 200-tick grace period.
        if view.nearby_player {
            self.nearby_timer = 200;
        } else {
            self.nearby_timer = self.nearby_timer.saturating_sub(1);
            if self.nearby_timer == 0 {
                return fail(&mut self.finished, FailureReason::NoNearbyPlayer);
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
                    return fail(&mut self.finished, FailureReason::TooFar);
                }
                let Some(pos) = self.spawn_position(rng, probe) else {
                    return fail(&mut self.finished, FailureReason::TooFar);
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
                for reward in &self.def.waves[self.wave].rewards {
                    match reward {
                        Reward::EntityLoot { entity, rolls } => out.push(Effect::Loot {
                            entity,
                            rolls: *rolls,
                        }),
                        Reward::Experience { xp } => out.push(Effect::Experience { xp: *xp }),
                        Reward::Stack { .. } | Reward::Summon { .. } => {}
                    }
                }
                self.active = false;
                self.ticks_active = 0;
                self.wave += 1;
            }
        } else if self.can_start_next_wave() {
            self.active = true;
            self.ticks_active = 0;
            for wave_entity in self.current_wave_entities() {
                for _ in 0..wave_entity.count {
                    let Some(pos) = self.spawn_position(rng, probe) else {
                        return fail(&mut self.finished, FailureReason::SpawnFailed);
                    };
                    out.push(Effect::Spawn {
                        kind: wave_entity.kind,
                        name: wave_entity.name,
                        pos,
                        modifiers: self.def.waves[self.wave].modifiers.clone(),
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
                    Reward::EntityLoot { entity, rolls } => out.push(Effect::Loot {
                        entity,
                        rolls: *rolls,
                    }),
                    Reward::Experience { xp } => out.push(Effect::Experience { xp: *xp }),
                    Reward::Stack { .. } => {}
                }
            }
            out.push(Effect::Completed);
        }
        out
    }

    /// `GatewayEntity.canStartNextWave`: the setup time has elapsed and another
    /// wave is left.
    fn can_start_next_wave(&self) -> bool {
        self.ticks_active > self.setup_time() && self.wave < self.def.waves.len()
    }

    /// `NormalGatewayEntity.isCompleted`.
    fn is_completed(&self) -> bool {
        self.queued.is_empty() && self.wave >= self.def.waves.len()
    }

    /// `GatewayEntity.getSetupTime` for the wave about to start.
    fn setup_time(&self) -> u32 {
        self.def
            .waves
            .get(self.wave)
            .map_or(0, |wave| wave.setup_time)
    }

    /// `GatewayEntity.getMaxWaveTime` for the wave being fought.
    fn max_wave_time(&self) -> u32 {
        self.def
            .waves
            .get(self.wave.min(self.def.waves.len().saturating_sub(1)))
            .map_or(0, |wave| wave.max_wave_time)
    }

    /// The entities of the wave about to start (`NormalGatewayEntity.getCurrentWave`).
    fn current_wave_entities(&self) -> &[WaveEntity] {
        self.def
            .waves
            .get(self.wave)
            .map_or(&[], |wave| wave.entities.as_slice())
    }

    /// `Wave.spawnRewards`: split each stack into copies of at most four.
    fn queue_wave_rewards(&mut self) {
        let Some(wave) = self.def.waves.get(self.wave) else {
            return;
        };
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

fn fail(finished: &mut bool, reason: FailureReason) -> Vec<Effect> {
    *finished = true;
    vec![Effect::Failed(reason)]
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
    if saved.wave > def.waves.len() {
        return None;
    }
    let pays = |item: &str| {
        def.waves
            .iter()
            .flat_map(|wave| &wave.rewards)
            .chain(&def.rewards)
            .any(|reward| matches!(reward, Reward::Stack { item: paid, .. } if *paid == item))
    };
    let mut queued = VecDeque::new();
    for (item, count) in &saved.queued {
        if !pays(item) {
            return None;
        }
        // The validated name is the definition's own static string.
        let known = def
            .waves
            .iter()
            .flat_map(|wave| &wave.rewards)
            .chain(&def.rewards)
            .find_map(|reward| match reward {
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
            count,
            name: None,
        }
    }
    fn loot(rolls: u32) -> Reward {
        Reward::EntityLoot {
            entity: "minecraft:blaze",
            rolls,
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
                    },
                    WaveEntity {
                        kind: "minecraft:spider",
                        count: 2,
                        name: None,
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
                    },
                    WaveEntity {
                        kind: "minecraft:zombie",
                        count: 3,
                        name: None,
                    },
                    WaveEntity {
                        kind: "minecraft:spider",
                        count: 2,
                        name: None,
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
            gateway("gateways:basic/slime").is_none(),
            "the other basic gateways are a gap"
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
                rolls: 10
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
                rolls: 75
            }]
        );
        assert!(
            gateway("gateways:basic/slime").is_none(),
            "slime is a later slice"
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
}
