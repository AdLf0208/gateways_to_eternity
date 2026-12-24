# Gateways to Eternity — port notes

> **Current state: the SDK package, version 0.2.25 (2026-12-19), at pin
> `7ec3f5b`.** 0.2.25 selects the gate pearl's model from its gateway's Size
> (`gateways:size`, the jar's small/medium/large textures), proven hosted by
> comparing the drawn slot pixels. 0.2.24 carries the pearl's tooltip (the gateway name, the wave
> count or the wave's entities/modifiers/rewards with shift, the penalties and
> rule changes expanded with control/alt, the key rewards, the endless base wave
> and modifiers), proven hosted by parsing the drawn tooltip box on a frozen
> world. 0.2.23 carries the gear sets' real `equipment`/`drop_chances` compounds;
> 0.2.14 applies the rules' follow-range boost to every wave mob;
> 0.2.15 shows every open gateway as a shared custom boss bar that moves with
> the waves and goes with the gateway; 0.2.16 carries the jar's NAME_PLATE boss
> event, so the endless blaze gateway draws a name above the gate and no bar;
> 0.2.17 puts the wave fraction and the wave/timer/enemies line on the bar;
> 0.2.18 adds the plate's second line, the same status under its title;
> 0.2.19 adds the plate's two progress bars, each a glyph row whose width is
> the fraction the record computes; 0.2.20 appends the endless modifiers-active
> count to the plate's status line; 0.2.21 centres the portal display's block
> model on the gateway's box (the half-extent translation); 0.2.22 gives the
> plate's two bar rows the gateway's own colour as their background row
> (opaque ARGB, upstream's `barColor`), the title and status lines staying
> backgroundless.
> 0.2.11 runs each definition's `failures`
> list when a gateway implodes (explosion, mob effect, summons); 0.2.12 makes
> every open gateway visible as a block display driven from the record; 0.2.13
> strikes the failure lightning (a real bolt on the gateway, a visual one on
> every discarded wave mob) - each proven hosted, see the sections at the end of
> this file. The retired
> `.hnmod` container is history; read
> [`## Migration to the SDK format`](#migration-to-the-sdk-format-2026-11-18-sdk-0b14f8a)
> at the end of this file for the file map, the helper→hook table, this port's own
> numbered traps, the measured ladder and the changelog. Everything above it
> describes the 0.1.0 slice, which is still the port's behaviour.

## Identity

| | |
|---|---|
| Mod | **Gateways to Eternity** 1.21.1-**5.1.0** (`Shadows_of_Fire`) |
| Class / tier | `content` / **deep** (ATM10 row 209; an entity-driven combat encounter) |
| Slot | core, mechanics, `P0` |
| Licence | **MIT** — read from the jar (`META-INF/neoforge.mods.toml`, `license="MIT License"`) and from the upstream `LICENSE` ("Copyright (c) 2020 Brennan Ward") → **rank 0**, permissive |
| Pin | SDK nightly `0b14f8acfd97fa2c750e42795249dcc981178ca4` (2026-11-18, `package_format` 6, `content_api` "0.2") + mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; the 0.1.0 bundle's campaign pin was Horizon `1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9` + mixins `5a64af938ec86b00d53d16a408aabc0038fb3e57` |
| Source read | `Shadows-of-Fire/GatewaysToEternity`, default branch commit `73aa0726c998214a180df1e2981ef1752ddb56e9` (6.0.2, MC **26.1.2**). The pack ships 1.21.1-5.1.0 and the repo has no 5.1.0 tag, so the 26.1.2 source was read — closer to the 26.3 target than 1.21.1 (the `ironjetpacks` / `silentgems` precedent). The clone was deleted after `FINDINGS.md`; the jar stays in `licence-cache/` |

## What the slice is (and is not)

Upstream's runtime object is an **entity**: `NormalGatewayEntity` ticks itself,
spawns waves, and pays rewards. A content mod at this pin can declare an entity
type from a template but cannot give it a tick body, so the gateway is carried as
a **server-side gateway record** (`mixins/gateways/support.rs`, the `Live` list)
driven from `level_tick_post` (API 23), plus the pearl's `use_item_on` (API 13)
and `/gateways open` (API 8). The state machine, the wave tables, the reward
tables and the rules are the upstream ones, so the *behaviour* is the mod's; the
**entity, its renderer, the boss bar, the particles and the soundtrack are gaps**.

The slice carries **one gateway**, `gateways:emerald_grove`, with its complete
four-wave list from the jar (`data/gateways/gateways/emerald_grove.json`):

| wave | mobs | setup / max | wave reward |
|---:|---|---|---|
| 1 | 5 × zombie | 200 / 1000 | 16 × hay_block |
| 2 | 5 × spider | 200 / 1000 | 16 cactus + 16 sugar cane + 16 bamboo |
| 3 | 5 × zombie + 2 × spider | 200 / 1000 | 32 carrot / potato / apple / beetroot |
| 4 | 1 × zombie_villager "Necrotic Farmer" + 3 zombie + 2 spider | 200 / 1200 | 16 of each sapling |

Completion summons 6 cows, 6 chickens, 6 sheep and 6 pigs; the failure penalty is
an explosion, which is **not** carried (gap).

The runtime is pure and unit-tested (18 tests, also run as
`game::gateways::tests` inside the staged game): the tick order mirrors
`GatewayEntity.tick` (wave timer → nearby-player grace → dead-mob pruning →
out-of-leash every 20 ticks → reward drip every 4 ticks → wave/complete
transitions), `Wave.spawnRewards`' "split at four", `NormalGatewayEntity`'s
completion gate, `SpawnAlgorithms.open_field` and `GatePearlItem.useOn`'s
placement lift.

## Hooks used (all stamped at the pin; the 0.2.0 place is in the migration table)

The 0.1.0 bundle used the hook points below. In 0.2.0 they are typed `Hooks`
methods and one item Part — see *Helper → hook table* in the migration section; the
right-hand column here is the API the 0.1.0 injection named.

| Hook | API | Why |
|---|---|---|
| `content_root` | AE2 pattern | write the embedded `.hmod` to `.horizon-cache/` and append it to the dev list, so one file installs the content |
| `use_item_on` | 13 | a gate pearl opens its gateway on the clicked block |
| `level_tick_post` | 23 | one tick per level, with the level in place: `native_spawn_mob`, `native_mobs`, `native_summon`, `native_teleport_mob`, `native_remove_mob` all need it |
| `register_commands` | 8 | `/gateways open <x> <y> <z> <type>` and `/gateways list`, at level 2 (`GAMEMASTERS`, upstream's `/open_gateway`) |
| `perform_command` | 8 | run them |

Helpers used: `native_spawn_mob`/`native_mobs` (API 37), `native_summon`,
`native_teleport_mob`, `native_remove_mob`, `native_block_collision`,
`native_block`, `native_world_height`, `native_server_players`, `native_tell`,
`native_feedback`.

## Content

The carried content now sits at the **package root**: `assets/gateways/` and
`data/gateways/` (the 0.1.0 `content/` is the evidence copy under
`../_shared/evidence/gateways/retired-hnmod-0.1.0/content/`, and every carried file is
byte-identical — `evidence/gateways/sdk-content-carry.log`).

`assets/gateways/` + `data/gateways/` carry the item `gateways:gate_pearl` (template
`minecraft:emerald` — an inert item — rarity uncommon), the emerald-grove recipe
(8 × `#minecraft:flowers` around an ender eye) whose **result component**
`minecraft:custom_data={gateway:"gateways:emerald_grove"}` is what binds a pearl
to its gateway, the 26.3 item definition and model, the upstream texture
`gate_pearl_small.png`, upstream's `en_us.json`, and the creative tab. The 0.1.0
bundle embedded the built `.hmod` at `mixins/gateways/data/`; in 0.2.0 the content
travels in the same package, so there is nothing to embed.

The jar's `gateways:gate_recipe` type cannot be declared by a content mod, so the
four upstream recipes are carried as **vanilla `crafting_shaped` recipes with a
result component**; one (emerald grove) is shipped. The other three gateway
pearls are gaps.

## Upstream files read

From the 26.1.2 source (`73aa0726…`, clone deleted after these notes):
`entity/GatewayEntity.java`, `entity/NormalGatewayEntity.java`,
`gate/ Gateway.java`, `gate/normal/NormalGateway.java`, `gate/Wave.java`,
`gate/StandardWaveEntity.java`, `gate/Reward.java`, `gate/GateRules.java`,
`gate/SpawnAlgorithms.java`, `item/GatePearlItem.java`,
`command/GatewayCommand.java`, `GatewayEvents.java`, `GatewayObjects.java`,
`gate/GatewayRegistry.java`. From the jar: `META-INF/neoforge.mods.toml`,
`data/gateways/gateways/*.json`, `data/gateways/recipe/*.json`,
`assets/gateways/lang/en_us.json`, the item models and textures,
`assets/gateways/sounds.json`. The behaviour extracted from each is in
[`FINDINGS.md`](FINDINGS.md).

## Upstream defects fixed

None found that the slice carries. Two observations are recorded as *findings*,
not fixes:

- `GateRules.requires_nearby_player` is declared and shown in tooltips but **never
  read** by `GatewayEntity.tick`, which always fails after a 200-tick grace
  period without a nearby player. The port implements the tick's behaviour (the
  rule is inert upstream); it is not "fixed", because that would invent a
  different failure rule.
- The jar's census lists "4 items"; the artefact has **one** item id
  (`gateways:gate_pearl`) and three size textures/model files. The artefact wins
  (see `FINDINGS.md`).

## Deviations (deliberate, recorded)

- **Gateway entity.** The gateway has no entity of its own: it is a server-side record
  (`mixins/gateways/support.rs` in the old layout, `src/support.rs` now, the `Live` list)
  driven from `level_tick_post`. Since 0.2.12 the record also drives a **block display**
  at the gateway's centre (the nether portal's plane at the gateway's size, full
  bright), so the portal is visible; the custom gateway renderer, the boss bar, the
  particles and the loop sound are still gaps.
- **Persisted since 0.2.3.** Open gateways are written to the save's
  `horizon-mod-data/gateways/gateways.txt` on `world_saved` and on world close,
  and restored on the first tick of the next epoch (see the 0.2.3 section).
  The RNG state is not persisted (re-seeded from position and summoner, as on
  open), and `lives` stays uncarried as before.
- **Attribute modifiers not applied.** The pin has no attribute API, so the
  waves' `+% max health` / armour / attack-damage modifiers, the gear set on the
  "Necrotic Farmer" (`finalize_spawn: false`) and `follow_range_boost` are not
  applied. Mobs spawn with vanilla stats. (`native_spawn_mob` can set a name and
  an absolute health only.)
- **Failure effects.** The gateway closes, its mobs are removed and the summoner
  is told the reason; the `explosion` penalty and the lightning are not carried.
- **Lives.** `playerDied` → a lost life → `OUT_OF_LIVES` is not implemented (no
  death hook was wired in this slice); `lives` is -1 (infinite) for this gateway
  anyway.
- **`entity_loot` rewards** (a mob's loot table rolled N times) are not carried;
  this gateway's waves and completion use `stack` / `stack_list` / `summon`.
- **The pearl keeps its size texture.** The three size models are selected by a
  custom item property at this pin's content API, so only the small texture is
  carried.
- Messages are **plain English text** (`native_tell`/`native_feedback`), not
  translatable components; the lang file travels for names and tooltips.

## Gaps (next slices)

1. The other seven gateway definitions (basic blaze/slime/enderman,
   `overworldian_nights`, `hellish_fortress`, the endless pair) and their
   recipes.
2. Attribute/effect/gear modifiers on wave mobs (attribute API), `entity_loot`
   rewards, failure explosions, lives. (Persistence landed in 0.2.3.)
3. The gateway entity itself: renderer, particles, boss bar, sounds, and a
   visible portal (needs a custom entity type with a tick body, or a display
   entity driven from the record).
4. The pearl's tooltip (the wave/reward/summary lines of `NormalGateClient`) and
   the size-driven pearl model.
5. JEI/Jade compat, the `gates_defeated` statistic and the advancement trigger.

## Verification

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

| Check | Command | Result |
|---|---|---|
| fmt | `cargo fmt -- --check` | exit 0 |
| clippy | `cargo clippy --all-targets --locked --offline -- -D warnings` | exit 0, 0 warnings |
| runtime tests | `cargo test --locked --offline` | `18 passed; 0 failed` |
| stage | `tools/horizon.py stage` | pinned export + plan + apply, exit 0 |
| check | `tools/horizon.py check` | `cargo_exit: 0`, 0 warnings |
| embedded tests | `tools/horizon.py test` | `18 passed; 0 failed` (`game::gateways::tests`) |
| build | `tools/horizon.py build` | `cargo_exit: 0`, fast client, 0 warnings |
| e2e default | `tools/e2e.sh` (embedded, no `--dev-mod`, unusable-cache control) | **PASS**, `EXIT:0` — `ports/_shared/evidence/gateways/e2e-default.log` |
| e2e selftest | `SELFTEST=1 tools/e2e.sh` | **FAIL**, `EXIT:1` (the inverted reward assertion) — `e2e-selftest.log` |
| checker | `check-e2e-logs.py gateways --strict` | `logs=2 ok=2`, exit 0 |
| packager | `tools/package.sh` | `.hmod` 5,513 B, `.hnmod` 25,682 B |
| registry check | `cargo horizon-mod check gateways.hnmod --kind native-mod` | exit 0 |

**These rows are the 0.1.0 `.hnmod` ladder and are historical**: the tools that
produced them (`tools/horizon.py`, `tools/package.sh`) are retired and the e2e legs ran
on a game built from the sources with the content embedded in the bundle. The 0.2.0
ladder is in the migration section below; the in-game legs were **not** re-run (no
`horizon-launcher` here).

Test-order note: the runtime tests were written first and watched fail (a
first red run: 5 of 18 failed on wrong expectations, fixed in the tests, not the
code), and the suite was then proved **load-bearing** by two mutations —
dropping `self.active = false` on wave completion (4 tests fail, including
`the_reward_is_granted_once`) and paying a wave with living mobs (2 tests fail,
including `an_unkilled_wave_never_pays`) — each restored and re-run green.

In-game harness facts found here (worth keeping):

- `ctl use-item` after `look-at block` left the crosshair off the block
  (`state.target` null, the click did nothing); **`ctl interact X Y Z FACE`** aims
  and clicks, and its reply names the block it hit.
- A `fill` into a dimension **nobody has entered** applies to a chunk that is not
  loaded, and the chunk regenerates over it when the player arrives (the floor
  read back as the End's bedrock). Teleport first, then fill.
- 26.3's gamerules are `spawn_monsters` / `spawn_mobs` (not `doMobSpawning`).
- A creative player's pearl is **not** consumed — upstream's
  `if (!player.isCreative()) stack.shrink(1)`, and the port follows it.
- `/gateways` needs the `register_commands` hook (the `NativeCommand` usages) for
  the **server** tree; the legacy `commands` hook (`&mut Vec<&'static str>`) only
  colours the chat box, so without both the client says "Unknown command".
- A command's answer belongs in `native_feedback` (the source's feedback): a
  `native_tell` line does not appear in `ctl command`'s reply.

## Migration to the SDK format (2026-11-18, SDK `0b14f8a`)

Horizon's mod-API merge (#16941, launcher ≥ 0.2.70; PR #17992 cleans up the old files)
retired `.hnmod`: the plan, the injection points and the per-hook helper files are gone,
and a native mod is one flat `.hmod` carrying `horizon-mod.toml` (`api = "0.2"`),
`Cargo.toml`, `src/lib.rs` (one `impl Hooks`), `src/runtime.rs`, `assets/` and `data/`.
Pins for this migration: SDK nightly **`0b14f8acfd97fa2c750e42795249dcc981178ca4`**
(2026-11-18, `package_format` 6, `content_api` "0.2"), mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, launcher 0.2.78, for Minecraft 26.3.
The SDK is cached in-tree at `../_shared/sdk/0b14f8a/` and fetched into `.horizon/sdk/`
by any `cargo horizon-mod` command (gitignored, never packed).

**Discrepancy recorded — the artefact wins.** An earlier campaign note claimed this port
had already been migrated to the SDK format. The disk said otherwise: `ports/gateways`
held `mixins/gateways/` (`horizon-mixin.toml`, `runtime.rs`, `support.rs`, six per-hook
helpers), `compatibility.json`, `rust-toolchain.toml`, `content/` and a 25,682 B
`gateways.hnmod`, and there was **no `horizon-mod.toml`**. The artefact is the evidence,
so the migration was done in this job and **0.2.0 is this port's first SDK package and a
first publication** (there is no closed PR to supersede).

**Done in this order:** the retired layout moved to
`../_shared/evidence/gateways/retired-hnmod-0.1.0/` **before** the first
`cargo horizon-mod build` (the tool refuses a root holding retired package paths), the
content moved to the package root, `src/runtime.rs` was copied with `cp` and proved with
`cmp` + `sha256sum`, `cargo test` ran on the new crate **before any glue existed**
(18/18 green), and only then were `src/lib.rs` and `src/support.rs` written — the glue's
seven tests first red on `todo!()`, then green.

### File map

| Old `.hnmod` layout | New SDK package | Where the old one lives |
|---|---|---|
| `horizon-mixin.toml` (`[mod]`, `[compatibility]`, 2 `[[module]]`, 6 `[[injection]]`) | `horizon-mod.toml` (id/name/version/api/side/capabilities + `[native]`) | `retired-hnmod-0.1.0/` |
| `Cargo.toml` (`[lib] path = "mixins/gateways/runtime.rs"`, `[workspace]`) | `Cargo.toml` (`[lib]` implied at `src/lib.rs`, one path dependency: `horizon-mod-api`) | `retired-hnmod-0.1.0/` |
| `mixins/gateways/runtime.rs` (module + crate lib) | `src/runtime.rs` — **byte-identical** (`95ba3e97…fca6c`), `pub mod runtime;` at the crate root | `retired-hnmod-0.1.0/mixins/gateways/` |
| `mixins/gateways/support.rs` (`gateways_state`, 427 lines) | `src/support.rs` (the glue: the open gateways, the tick, the pearl's Part, the commands) | same |
| six per-hook helper `.rs` files (`embedded_content.rs`, `use_item_on.rs`, `level_tick_post.rs`, `register.rs`, `commands.rs`, `perform_command.rs`) | methods of `impl Hooks`, one item Part, or a `Registrar` call; no per-hook files | same |
| `content/` (`horizon-mod.toml`, `assets/`, `data/`, `gateways.hmod` 5,513 B) | package root: `horizon-mod.toml`, `assets/`, `data/` — **every carried file byte-identical** (`sdk-content-carry.log`) | `retired-hnmod-0.1.0/content/` |
| `mixins/gateways/data/gateways-content.hmod` + `embedded_content.rs` (the AE2 write-out) | **gone**: code and content are one package, so there is nothing to embed | `retired-hnmod-0.1.0/mixins/gateways/` |
| `compatibility.json`, `rust-toolchain.toml` | **gone**: `[native]` is the pin and the launcher's toolchain is the one that builds | `retired-hnmod-0.1.0/` |
| `tools/horizon.py` (stage/check/test/build/ctl), `tools/package.py`, `tools/package.sh`, `tools/add-notices.py` | **gone**: no staging, no `.hnmod` packaging | `retired-hnmod-0.1.0/tools/` |
| `gateways.hnmod` (25,682 B, embeds the content) | `gateways.hmod` (33,298 B, native + content) | `retired-hnmod-0.1.0/gateways.hnmod` |
| `Cargo.lock` (160 B) | not kept: it is packed and changes the artifact (trap 5) | not kept |
| `target/` (staged tree, ladder logs) | deleted (disposable); the 0.1.0 `check`/`test`/`build` logs are in `retired-hnmod-0.1.0/target-logs/` | same |

**Kept and updated:** `tools/e2e.sh` (the scenario and its assertions are
format-independent; the launch block now needs a launcher-built game, see below),
`README.md` (rewritten for the SDK package — it is packed), `notes.md`, `FINDINGS.md`,
`VALIDATION.md`, `LICENSE`, `LICENSE-NOTICE.md`.

### Manifest mapping

- identity: `id = "gateways"` (also the resource namespace), `name`, `version = "0.2.0"`
  (the port's version, not upstream's 5.1.0), `authors = ["Shadows_of_Fire", "AdLf0208"]`.
- `api = "0.2"` (exact), `side = "both"` (an integrated server belongs to the client
  installation, so a single-player world and a LAN host need it),
  `capabilities = ["registries"]` (the schema's one value; this package really does
  declare an item, its recipe and a creative tab).
- `[native] game = "26.3"`, `horizon = "0b14f8a…"`, `mixins = "e59da90…"` replace
  `[compatibility] horizon_revision` and the bundle's mixins revision. Both pins are
  **40-hex**: a short one reads as missing (trap 2).
- `license` is not a manifest field (`Cargo.toml` carries `license = "MIT"`); the licence
  text and the notice travel in the package as `LICENSE` / `LICENSE-NOTICE.md`.
- `[mod] priority = 100` and the plan's ordering are gone; this slice needs no ordering
  (`#[listener(priority = …)]` is the new lever).

### Helper → hook table (every `[[module]]` and every `[[injection]]`)

| 0.1.0 plan entry | 0.2.0 place | Mapping notes |
|---|---|---|
| `[[module]] id = "runtime"`, `source = "runtime.rs"` (`crate::game::gateways`) | `src/runtime.rs`, `pub mod runtime;` | byte-identical file; the module name is gone, the path is the crate's |
| `[[module]] id = "state"`, `source = "support.rs"` (`crate::game::gateways_state`) | `src/support.rs`, `pub mod support;` | the same glue, reading hosts instead of `Game` |
| `[[injection]] embedded-content` (`content_root`, HEAD, cancellable) | **gone** | one flat `.hmod` carries `assets/` and `data/`; there is no bundle to write out |
| `[[injection]] use-item-on` (`use_item_on` 13, HEAD) | `ItemPart::use_on` on `support::Pearl`, attached with `Registrar::item_part` in `Hooks::register` | upstream's `GatePearlItem.useOn` is `ItemStack.useOn`, which is what `ItemPart::use_on` is; the Part is attached to the pearl, so no hook tests the item id |
| `[[injection]] level-tick` (`level_tick_post` 23, HEAD) | `Hooks::level_tick_post(host: HostSide, event: &mut LevelTickPostEvent)` | `event.level` is the `LevelRef` in place (`HostSide::Server`); the client side returns |
| `[[injection]] register-commands` (`register_commands` 8, HEAD) | `Hooks::register_commands` → `support::declare_commands` | two `Command::op(…, 2)` usages, the same strings |
| `[[injection]] commands` (`commands` 8, client chat tree) | **gone** | `register_commands` gives every player's chat box the same completion, within their level |
| `[[injection]] perform-command` (`perform_command` 8, HEAD) | `Hooks::run_mod_command` → `support::run_command` | typed `CommandInvocation` (`literals` + `arguments`), `Flow::Cancel` when handled; the usage strings keep `x:number y:number z:number gateway:word` so the arguments resolve to the same three doubles |
| `Cargo.toml` `[workspace] members = ["tools/audit"]` | **gone** | a second crate in the tree is a retired package path |

The glue's game calls, old → new:

| 0.1.0 `Game` call | 0.2.0 host call |
|---|---|
| `game.native_spawn_mob(dim, kind, pos, NativeSpawn{name})` | `host.summon(dim, kind, pos, nbt)` with `CustomName` in the compound (`support::name_nbt`) |
| `game.native_summon(dim, kind, pos, nbt)` | `host.summon(…)` (the same call; a reward stack's `Item` compound comes from `ItemStack::to_nbt(host)`) |
| `game.native_mobs(dim)` + `native_mob(id)` | `host.entity(id)` → `EntityRef::position(host)`; a gone entity is `None`, which is what the tick wants |
| `game.native_teleport_mob(dim, id, pos)` | `entity.teleport_to(host, pos, None)` |
| `game.native_remove_mob(dim, id)` | `entity.remove(host, RemovalReason::Discarded)` |
| `game.native_block_collision(pos)` (boxes relative to the block) | `level.collision_boxes(host, cell)` (world-space) for the click's top; `level.has_collisions(host, cell)` per cell for the spawn probe |
| `game.native_world_height().0` | `level.height(host)` → `(min_y, height)` |
| `game.native_server_players()` | `level.online_players(level)` → `PlayerRef::entity().position(host)` |
| `game.native_acting_player()` | not needed: `UseOnEvent.player` is the clicking player's UUID (`CommandSource::Player` on the command path) |
| `game.native_tell(uuid, text)` | `host.player(uuid)` → `PlayerRef::tell(host, Text::literal(..))` |
| `game.native_feedback(text)` | `host.commands().feedback(Text::literal(..))` |
| `game.held()` / `held_slot()` / `held_mut()` / `game.creative` / `hand_stack_replaced` / `flush_sync` (the LAN re-send) | `ItemPlace::PlayerHand { player, hand }.extract(host, tx, &ItemResource::of(stack), 1)` inside `host.transaction`; a creative player gives without losing any, so the separate creative branch is gone |
| `game.dim.id()` | `LevelRef::dimension().id(host)` (`Option<String>`) |
| `log::warn!(…)` in the content write-out | **none**: there is no logger in the SDK and no content write-out any more |
| `horizon_client::native_data!` (the embedded `.hmod`) | **none**: the content is in the package |

### Ladder (measured 2026-11-18)

`build-slot.sh` still speaks the retired tool, so it is used as the slot guard, not as the
driver; every command below ran **directly in the port** with `BUILD_LOCAL=1`,
`CARGO_INCREMENTAL=0`, no `--target-dir` and no staging step.

| Step | Command | Result | Evidence |
|---|---|---|---|
| runtime only, before any glue | `cargo test --offline` | **18 passed**, 0 failed | `evidence/gateways/sdk-test-runtime.log` |
| glue red | `cargo test --offline` (bodies `todo!()`) | **7 failed** on `not yet implemented`, 18 passed, exit 101 | `sdk-test-red.log` |
| tests | `cargo test --offline` | **25 passed**, 0 failed (18 `runtime::`, 7 `support::`), exit 0 | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings | `sdk-clippy.log` |
| format | `cargo fmt --check` (**not** `--all`) | exit 0, empty diff | `sdk-fmt.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | `Built ./target/horizon-mod/gateways.hmod`, exit 0 | `sdk-build.log` |
| registry check | `cargo horizon-mod check gateways.hmod` | `gateways 0.2.0 (native-mod, format native-1/0b14f8a…/e59da90…, for 26.3)` / `33298 bytes, SHA-256 9478db99…67199, unsigned`, **exit 0** | `sdk-check.log` |
| fits the pinned build | `cargo horizon-mod fits gateways.hmod --build nightly` | `Gateways to Eternity:` / `0b14f8a  made for`, **exit 0** | `sdk-fits.log` |
| same package twice | `rm -f Cargo.lock && cargo horizon-mod build` again | 33,298 B and `9478db99…67199` both times, **byte-identical** | `sdk-build-second.log`, `sdk-sha256.txt` |
| a cleaned tree rebuilds the same file | `target/` removed, then test + build from scratch | 25 passed; the package rebuilt to the same 33,298 B and `9478db99…67199` (`cmp` clean) | `sdk-test.log`, `sdk-build.log` |
| `runtime.rs` untouched | `unzip -p gateways.hmod src/runtime.rs \| sha256sum` | `95ba3e97…fca6c` = `src/runtime.rs` = the retired file | `sdk-sha256.txt` |
| content carry unchanged | `diff -r` against the retired `content/assets` + `content/data` | 0 differences, 7 files | `sdk-content-carry.log` |
| what it uses | `unzip -p gateways.hmod uses.json` | **217 surface entries**: 14 hook (+field), 20 method, 2 part, 1 capability, 2 macro, 18 trait, 98 type, 62 handle | `sdk-uses.json`, `sdk-uses-summary.txt` |

The archive is **16 entries**: `horizon-mod.toml`, `Cargo.toml`, `LICENSE`,
`LICENSE-NOTICE.md`, `README.md`, `src/lib.rs`, `src/runtime.rs`, `src/support.rs`,
`uses.json`, and the seven carried content files under `assets/gateways/` and
`data/gateways/`. **No `Cargo.lock`** (trap 5).

### Traps this migration hit (the next port must know)

1. **`build-slot.sh run` forwards to the remote box unless `BUILD_LOCAL=1` is in the
   *runner's* environment.** Put it before the command
   (`BUILD_LOCAL=1 ports/tools/build-slot.sh run …`); inside the wrapped `bash -c` it is
   too late — the far box ran `cd ports/gateways: No such file or directory`.
2. **A `… | tee log` pipeline returns `tee`'s status.** The first test run printed
   `released slot (exit 0)` while the crate had failed to compile, and the 7-test red run
   printed `exit 0` too. Use `bash -o pipefail -c '…'` for every ladder step (and
   `echo "… exit ${PIPESTATUS[0]}"` where the log must carry the code).
3. **`Compound::get` is `BTreeMap::get` and wants a `&JavaString`, which the SDK does not
   export.** A `&str` lookup goes through `Tag::get` or a UTF-16 key walk; the glue has
   one `support::tag` helper for it, and both tests read fields through it.
4. **`DimensionKey::id(host)` takes the host and answers `Option<String>`** (the 0.1.0
   read `game.dim.id()`). `LevelRef::dimension()` gives the key; the *name* needs a host,
   so every place that compares dimensions resolves it once.
5. **A nameless dimension must not be reported as a space failure.** `open_at` takes the
   dimension string the caller resolved (`pearl_use_on` answers `None`, the command
   answers `NO_LEVEL_LINE`), because folding it into `OpenError` would print the wrong
   line.
6. **Entity and item verbs live on the handles, not on the host.** `entity.teleport_to`,
   `entity.remove`, `entity.position`; `host.entity_teleport_to` does not exist. Same for
   `player.tell`, `level.block`, `player.inventory_slots`.
7. **`PlayerRef` has no position.** The player's own entity handle does:
   `player.entity().position(host)`; `level.online_players(level)` is the list for the
   leash check.
8. **`ItemPart::use_on` is `ItemStack.useOn`, which runs *after* the block's own use.**
   That is exactly where upstream's `GatePearlItem.useOn` sits, so it is the faithful
   route — but it is a behaviour change from 0.1.0's `use_item_on` HEAD, which claimed
   the click first (a pearl clicked on a chest now opens the chest).
9. **`InteractionResult::Fail` is upstream's answer for the spacing refusal**, and it
   ends the interaction; 0.1.0 fell through without claiming, letting vanilla continue.
   The port now answers as upstream does.
10. **The Part must be attached to the pearl's own key**, so the gateway id is the only id
    the hook reads: `stack.components()?` → `minecraft:custom_data` → `gateway`
    (`stack.data()` and the old item-id test are both gone).
11. **`#[mod_api::horizon_part]` on the `impl ItemPart` is not decoration**: without it
    the subscription table is empty and the Part silently never fires.
12. **`Registrar::item_part(r.item_key(id), part)` is two mutable borrows of the
    registrar** — bind the key to a local first.
13. **The LAN inventory re-send workaround is gone.** 0.1.0 kept `SYNC`/`flush_sync` and
    wrote `host.hub.guests[…].inventory` by hand; `ItemPlace::PlayerHand{..}.extract`
    inside `host.transaction` writes the slot through the documented path, and creative
    is handled there, so the separate `game.creative` branch went with it.
14. **A poisoned `Mutex` is recovered, not re-raised**
    (`unwrap_or_else(PoisonError::into_inner)`): the game must not panic its tick a second
    time for a lock a previous panic poisoned. This is the one place the run-time
    guidance is deliberately inverted, and the reason is in the code.
15. **The e2e cannot run here.** `horizon-launcher` is not installed, so there is no
    launcher-built game to point `GAME=` at; `tools/e2e.sh` now *requires* `GAME`, has an
    optional `CONTROL_GAME=` leg (a game built without the package: the pearl and the
    recipe must be unknown) and the `.horizon-cache` embedded-content legs are gone with
    the format. No 0.2.0 in-game result is claimed.
16. **`uses.json` lists `hook:command` and `method:Hooks::command` even though this mod
    implements neither** — those are the `Hooks` trait's surface, not the mod's
    subscriptions (`enderstorage`'s 0.2.0 package lists them too). Read the `part:` and
    `method:ItemPart::use_on` entries for what this port really attaches.

### Behaviour that changed with the format (deliberate)

- **When the pearl's click is claimed** (trap 8): after the block's own use, as upstream's
  `ItemStack.useOn` does, instead of before it.
- **The spacing refusal answers `Fail`** (trap 9) instead of silently falling through.
- **`/gateways open` from the console has no summoner**, so its messages go nowhere
  (`say` finds no player); the player and command-block sources answer as before. The
  gateway still opens (the summoner is only a message target and the RNG seed).
- **The client chat-tree injection is gone**: completion comes from `register_commands`.
- **No content write-out, no log line**: the embedded `.hmod` and the `log::warn!` that
  reported a failed write are both gone with the format.

### Gaps after the migration

Everything in *Gaps (next slices)* above still stands (the entity, persistence, wave
modifiers, `entity_loot`, failure explosions, lives, the other seven gateways, the
tooltip and the size models). Added or restated by the migration:

1. **No in-game run for 0.2.0** (trap 15): the behaviour's evidence is the 0.1.0 e2e
   (`evidence/gateways/e2e-default.log`, `e2e-selftest.log`) on a **byte-identical**
   `runtime.rs`, plus the 25 green tests and the compile gate. The changed transport
   (hosts, a Part, typed commands) is exactly what that run would re-prove.
2. **The optional `CONTROL_GAME=` leg is unexercised** — it needs a second launcher build
   without the package.
3. **The pearl's Part is attached to a *content* item id** (`Registrar::item_key(
   "gateways:gate_pearl")`, a forward reference the registrar validates after all
   declarations). The SDK documents exactly this use and the API accepts it, but only an
   in-game run proves the attach lands on the carried item; `enderstorage` 0.2.0 has the
   same unverified step.
4. **`NO_LEVEL_LINE`** is a port line for a case 0.1.0 could not reach; it is recorded
   here rather than presented as upstream text.

### Changelog (0.2.0 — first publication)

> **0.2.0 — first publication.** Gateways to Eternity for Horizon, built as one flat SDK
> package for `api = "0.2"`. A gate pearl (`gateways:gate_pearl`, made by the emerald-grove
> recipe) opens `gateways:emerald_grove`, which runs the jar's four waves — zombies,
> spiders, a mixed wave and the named "Necrotic Farmer" — each after its setup time, with
> the wave timer, the 200-tick no-player grace period, out-of-leash re-placement, rewards
> split into stacks of four that drop from the gateway, and the completion summons; the
> pearl's placement lift and the spacing refusal follow `GatePearlItem.useOn`.
> `/gateways open <x> <y> <z> <type>` and `/gateways list` stand in for upstream's
> `/open_gateway`. There is no gateway entity yet (no portal, boss bar, particles or
> sound), an open gateway does not survive a reload, and wave attribute modifiers, gear
> sets, `entity_loot` rewards, failure explosions and lives are not carried. The package
> carries its own content (item, recipe, lang, texture, creative tab). Built against SDK
> `0b14f8acfd97fa2c750e42795249dcc981178ca4` and mixins
> `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3; `src/runtime.rs` is unchanged
> from the pre-migration port, byte for byte.

### Publication route (campaign ruling 2026-11-18)

The submission form is gone; publishing is `horizon-rust/horizon-mods#1147` — the artifact
is attached to a release of the author's own repository under the entry's exact `file`
name, a PR adds the `[[versions]]` record and links the file, and a **maintainer** runs
`scripts/stage.sh` (a red `check` before that is the expected `fetch.sh` failure). This is
a **first publication**, so its PR says so instead of naming a superseded PR.
`python3 ports/tools/publish-ready.py gateways` does the bookkeeping; this job owns no
submission.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Review fixes (2026-11-18) — 0.2.1

The registry source review of PR **#1266** (`var/review/1266-gateways.md`) has two package items (its
`kind = "mod"` and missing upstream link are the **orchestrator's** entry fix; this package's own
manifest is consistent — it carries `[native]` with the exact pins and `api = "0.2"`, so it *is* a
native mod). The code finding is fixed, and the port's first in-game run (0.2.0 never had one) found
and fixed three more defects. Rebuilt as **0.2.1**, **35,877 B**, sha256
`d6bf75a9685be9eb9ebd48be5dba9559a136a505eb4e92fc8310d5cc5e040bd0`.

### The reviewer's finding

**"`src/support.rs:96`: Open gates are process-global and indexed only by dimension name. Their raw
entity IDs can be resolved against a new world's epoch after switching saves in the same process. The
gate can resume or teleport or discard an unrelated entity at `src/support.rs:377` and
`src/support.rs:385`. Bind state and entity handles to the originating world and clear them on world
close."**

**Fix, both halves:**
- Every `Live` record carries the **world epoch** it was opened in (`LevelRef::epoch()`, the open of
  the world the handle belongs to). `open_in(live, world, dimension)` — the only selector the tick and
  the spacing check use — requires the epoch *and* the dimension, so a gate of another world is never
  ticked, its tracked ids are never looked up, and `Effect::Move`/`Effect::Failed` (the teleport and the
  discard) can only reach entities of the world that opened it.
- `Hooks::world_lifecycle` clears every record on `WorldCloseFinal` / `WorldCloseFailed` /
  `WorldOpenFailed`, so nothing survives into the next world's epoch even before the second check.
  A save is not a close, and the e2e now proves a save leaves a running gateway running.
- **Tests (red first: the field and both helpers did not exist, exit 101; a mutation that drops the
  epoch check fails the first):** `gates_of_another_world_are_never_ticked` (two worlds, one
  dimension name, one a world with nothing → only its own gate, and never the dimension alone) and
  `closing_a_world_drops_its_gates`.

### Port defects the in-game leg found (fixed in 0.2.1)

1. **The carried recipe could never load.** Its ingredients were 1.21.1's `{"tag": …}` / `{"item": …}`
   objects; 26.3 rejects them (`recipes: invalid ingredient …`) and wants `#minecraft:flowers` /
   `minecraft:ender_eye`. Converted; **in game** `recipe give @s gateways:emerald_grove` answers
   `Unknown recipe` on 0.2.0 and unlocks on 0.2.1 (and the control game still says Unknown, so the
   assertion is about the package).
2. **Wave rewards spawned nothing.** The 0.2.0 glue built `/summon minecraft:item` with an NBT
   compound (`{Item: {id, count}, PickupDelay}`) and the engine spawned no item, so every wave paid
   nothing. The drop is now the typed `LevelRef::spawn_item(host, x, y, z, stack, PICKUP_DELAY)`
   (`ItemEntity` construction, the documented path). **Test:**
   `a_reward_drop_lands_at_the_gateways_feet_and_scatters`; **in game** wave 1 pays exactly 16 hay
   blocks (12 in the bag + 4 on the floor in the probe), and the selftest inverts it.
3. **`/gateways open <…> <gateway:word>` could never carry a namespaced id** — Brigadier's `word`
   rejects `:`, so the command answered "Expected whitespace to end one argument" and opened nothing.
   The usage now declares `<gateway:id>` (vanilla's resource location), `open_arguments` takes the
   delivered `Id`, and it still accepts a plain `String` so an older tree says the same thing.
   **Test:** `the_open_arguments_take_a_namespaced_gateway_id` (the usage must contain `<gateway:id>`
   and an `Id` must resolve). **In game:** `/gateways open 0.5 100 6.5 gateways:emerald_grove` opens a
   second gateway (five more zombies) while the first keeps its wave.

### Verification of 0.2.1

| Step | Command | Result |
|---|---|---|
| tests | `cargo test --offline` | **28 passed**, 0 failed (18 runtime + 10 glue) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt --check` | clean |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | **35,877 B**, sha256 `d6bf75a9…40bd0`, byte-identical twice |
| registry check / fits | `cargo horizon-mod check` / `fits … --build nightly` | exit 0 / exit 0 |
| `runtime.rs` untouched | `sha256sum src/runtime.rs` | `95ba3e97…fca6c` — the 0.2.0 file, byte for byte |
| in-game | `ports/tools/launcher-game.sh run gateways` | **PASS** + `E2E EXIT:0` (`_shared/evidence/gateways-e2e/e2e-launcher.log`) |
| control | the same e2e with `GAME=$CONTROL_GAME` | `FAIL: cannot give the gate pearl` + `EXIT:1` (`e2e-control.log`) |
| selftest | `SELFTEST=1` | `FAIL: SELFTEST: the wave paid 16 hay blocks …` + `EXIT:1` (`e2e-selftest.log`) |
| log checker | `check-e2e-logs.py gateways-e2e --strict` | `logs=3 ok=3 missing-exit=0 bad-exit=0` |

The e2e's own control leg (a game built without this package) still runs first. The new in-game steps
are the world-save control (the record survives a save) and the corrected setup-time measurement (the
200-tick timer is measured from a tick read before the opening click, with a margin: the interact's
round trip is several ticks, and the fixed 188-tick wait of 0.2.0 assumed it was not).

Skills: superpowers/using-superpowers,systematic-debugging,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §0/§5/§8, `var/review/1266-gateways.md`, this
file, `ports/_shared/launcher-e2e.md`, `ports/_shared/build-slots-usage.md`, and the SDK's generated
`Hooks`/host sources for `WorldEpoch`, `LevelRef::epoch`, `world_lifecycle`, `spawn_item` and the
command-argument kinds.

## Recut to 7ec3f5b (2026-12-15) — 0.2.2

Recut-only slice: the frozen 0.2.1 package (35,877 B, sha256
`d6bf75a9685be9eb9ebd48be5dba9559a136a505eb4e92fc8310d5cc5e040bd0`, pin
`0b14f8acfd97fa2c750e42795249dcc981178ca4`) re-cut at campaign pin Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.109, as **0.2.2**,
**35,930 B**, sha256
`5cf821a687319500328e0aca2bf240e1e472abe9e7bcd4554c75b1fbbc262cc0`, built twice
byte-identical (forwarded). Registry main verified via the GitLab API at the
gate: entry `gateways`, kind `native-mod`, owners `["AdLf0208"]`, versions
listed: only 0.2.1 — so 0.2.2 was unused and this is an Update route for the
publisher (nothing published here). Licence MIT, rank 0, unchanged.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

### Repin audit (first, logged in `../_shared/evidence/gateways-recut7ec3f5b/repin-audit.log`)

Crossing `0b14f8a` to `11cd443` (not built) to `7ec3f5b`. Every one of the 239
`uses.json` entries of the frozen package is PRESENT in the `7ec3f5b`
`surface.json` with an identical surface hash (239 same, 0 diff), and the
old-to-mid and mid-to-new per-entry signature/kind/version/side/contract diffs
over the used set are both 0. Per enumerated breaking surface:

| Surface | Verdict |
|---|---|
| `entity_inside` both-sides | not touched (no such use) |
| `living_breathe` gains `[air, max]` | not touched |
| `server_list_ping` gains `address` (version 2) | not touched |
| `Block.scaffolding_collision` / `attachment_direction` | not touched (no `Block` type use; `BlockHit` is unchanged) |
| `GeneralEntityCategory` variants | not touched |
| `SceneBlock.light` | not touched |
| `SpecialModelPart.item_transform` | not touched |
| `PoseOp` Rotate | not touched |
| Datapack List/Object | not touched |
| `type:Command` gains `denied` | touched, source-compatible: `Command::new`/`Command::op` signatures unchanged and `denied` defaults to `None`; no glue change. The wire layout change is absorbed by rebuilding this native package at the new pin |
| trait `Host`/`Registrar`/`ServerHost`/`ClientHost` additive methods | touched as supertraits only; compile proved the defaults |

`uses.json` grew 239 to 241 entries (the `Command.denied` field and its
constructor line). `src/runtime.rs` is byte-identical to the 0.2.1 file
(sha256 `95ba3e97b118…fca6c`); `src/lib.rs` and `src/support.rs` are unchanged.
The only source-tree edits are the manifest flips (`horizon-mod.toml`:
`horizon = "7ec3f5b…"`, `version = "0.2.2"`; `Cargo.toml` version mirror) and
`tools/e2e.sh`'s default `CTL` pin (`horizon-11cd443` to `horizon-7ec3f5b`).
No behaviour change and no scope growth; no irreconcilable surface, so nothing
is `blocked(<symbol>)`.

### Ladder (build-slots; queue-check first: local 5/5 running with a deep waiting list at boot, no orphan gateways lease; Tier R forwarded first per step)

| Step | Route | Result | Evidence |
|---|---|---|---|
| tests | forwarded | 28 passed, 0 failed, EXIT:0 | `../_shared/evidence/gateways-recut7ec3f5b/sdk-test-forwarded.log` |
| clippy / fmt | forwarded | exit 0, 0 warnings / no diff | `sdk-clippy-fmt-forwarded.log` |
| package build | forwarded | `SDK 7ec3f5b … Built`, EXIT:0 | `sdk-build-forwarded1.log` |
| package build x2 | forwarded | 35,930 B sha256 `5cf821a6…bcc0` both times, byte-identical (`cmp` clean) | `sdk-build-forwarded2.log`, `sdk-check-fits-forwarded.log` |
| check | forwarded | `gateways 0.2.2 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, 35,930 bytes, EXIT:0 | `sdk-check-fits-forwarded.log` |
| fits | forwarded passed with the explicit pin commit (`--build 7ec3f5b46c…`): `7ec3f5b made for`, EXIT:0. `--build nightly` fails fresh forwarded (`nightly-2026-12-13-7ec3f5b has no SDK in Horizon's releases list`, logged 3 attempts) because it resolves the newest nightly past this pin | `sdk-fits-forwarded4.log` (plus `sdk-fits-forwarded.log`, `sdk-fits-forwarded2.log`, `sdk-fits-forwarded3.log`) |
| verify package | `verify-sdk-package.py gateways` | 1/1 verified, EXIT:0 (runtime byte-identical, 16 entries, no packed Cargo.lock) | `sdk-verify.log` |
| game build | forwarded failed fresh (exit 127 relative path, then exit 7 far-side Nightly not synced) → scoped-local exact step with `HORIZON_LAUNCHER_OVERRIDE=ports/_shared/bin/launcher-pinbuilt-7ec3f5b/horizon-launcher` | `native-7ec3f5b-0dcc6c17b4c7`, `Compiling gateways (1 of 1)`, EXIT:0 | `launcher-build-forwarded.log`, `launcher-build-forwarded2.log`, `launcher-build-local.log` |
| e2e default | forwarded attempt failed fresh (EXIT:127, far-side export build exit 7) → scoped-local with the pin-built-launcher game | PASS + EXIT:0, every leg parsed (below) | `../_shared/evidence/gateways/e2e-default.log` |
| e2e selftest | scoped-local (same leg route) | FAIL + EXIT:1 at the inverted reward assertion | `../_shared/evidence/gateways/e2e-selftest.log` |
| e2e control game | scoped-local, `GAME=` the no-package control game | FAIL + EXIT:1 (`cannot give the gate pearl`, Unknown item) | `../_shared/evidence/gateways/e2e-control.log` |
| log / package gates | `check-e2e-logs.py gateways --strict`; `check-slice.py gateways --strict` | both exit 0 | slice report `var/migration/slice-gateways-recut7ec3f5b.md` |

Tier G: skipped — this brief names no author-repo workflow probe, and no repo
or branch was created for it.

### Full scenario re-proven on the new bytes (legs stated in the gate log before running)

Behaviour unchanged; every leg below parsed exact in `e2e-default.log`:

- Control game (no package): pearl give answered `Unknown item 'gateways:gate_pearl'`
  with `pearls == 0`; recipe give answered `Unknown recipe: gateways:emerald_grove`.
- Arena in The End: parsed dimension `minecraft:the_end`, stone floor read back.
- Pearls `2` landed; recipe reply `Unlocked 1 recipe(s)` (not Unknown recipe).
- Pearl use on the block: creative keeps `pearls == 2`.
- Second use while open: no second gateway (wave 1 counted 5, not 10).
- World save (`ctl save` ok) is not a world close: the gateway kept running.
- Setup-time-corrected 200-tick timer (tick read before the opening click):
  `zombies after 182 ticks: 0`, then `zombies after 222 ticks: 5`.
- Unkilled wave pays nothing: hay `0 -> 0` over 100 ticks alive.
- Wave 1 killed: hay `0 -> 16` exact (floor+bag), and `16` again 60 ticks later
  (granted once).
- Wave 2 after its setup: `spiders == 5`.
- `/gateways list` parsed line `Carried gateways: gateways:emerald_grove`;
  `/gateways open 0.5 100 6.5 gateways:emerald_grove` accepted (`ok:true`),
  after which `zombies: 5, spiders: 5`.
- PASS line followed by `EXIT:0`.

Counterfactuals: `SELFTEST=1` failed EXIT:1 with `FAIL: SELFTEST: the wave
paid 16 hay blocks, and the inverted expectation said it would not`; the
control-game-only run failed EXIT:1 with `FAIL: cannot give the gate pearl`
(Unknown item). No flakes; no identical-bytes reruns were needed.

### Coverage (unchanged behaviour, re-proven)

| Family | Status on 0.2.2 |
|---|---|
| gate pearl item + emerald-grove recipe (result component carries the gateway id) | tested (control Unknown item/recipe; package give 2, recipe Unlocked) |
| pearl placement lift + spacing refusal (second use) | tested (creative keeps 2; second use opens nothing, wave counts 5 not 10) |
| wave machine: 200-tick setup, 5 zombies, 200-tick no-player grace, leash | tested (182 ticks 0, 222 ticks 5; grace/leash are unit-tested runtime rules, unchanged) |
| wave rewards split in fours, paid once on completion | tested (+16 exact, still 16 sixty ticks later; unkilled wave 0) |
| wave advance to wave 2 (5 spiders) | tested (`spiders == 5`) |
| world epoch binding + world-close clearing | tested (unit tests, unchanged) and the save-is-not-a-close leg in game |
| `/gateways open` with a namespaced id, `/gateways list` | tested (parsed list line; second gateway 5 zombies, first undisturbed) |
| waves 3-4, completion summons, other seven gateways, attribute/gear modifiers, `entity_loot`, failure explosion, lives, persistence, gateway entity/renderer, pearl tooltip/size models | not ported — unchanged gaps below |

### Changelog (0.2.2)

> **0.2.2 — recut at pin 7ec3f5b.** The 0.2.1 package rebuilt unchanged against
> Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` (launcher 0.2.109): no
> source change was needed (the one touched breaking surface, Command gaining
> an optional denied text, keeps its constructors), `src/runtime.rs` stays
> byte-identical, and the full in-game scenario is re-proven on the new bytes:
> the pearl and recipe load only with this package, wave 1 spawns its five
> zombies after the 200-tick setup measured from the opening click, an active
> wave pays nothing and refuses a second gateway, a world save leaves the
> gateway running, the killed wave pays exactly 16 hay blocks once and
> advances to wave 2, and the commands open and list gateways.

### Gaps left after this slice

Unchanged from the 0.2.1 record: the other seven gateway definitions and their
recipes; wave attribute/effect/gear modifiers, `entity_loot` rewards, failure
explosions and lives; persistence across a world reload (memory only); the
gateway entity itself (portal, boss bar, particles, sound); the pearl tooltip
and size-driven model; JEI/Jade compat, the `gates_defeated` statistic and the
advancement trigger. The registry entry text still says the pin has no
attribute API; that wording is the publisher's to refresh, not this slice's
(registry versions are publisher-owned here).

### Next slice

**Persist open gateways across a world reload.** Gap line: Deviations above
("Memory only. A world reload closes every open gateway … a persistence file
would be the next slice") and gap 2 in the slice list. It fits the `deep` tier
already chosen (same server record, plus a `<world>/gateways/` state file
written on save and reloaded on open, epoch-checked as the record already is).
Concrete in-game assertion: open a gateway in The End, `ctl save`, quit and
relaunch the same world, then parse `ctl entities` — wave 1's five zombies
still spawn after the remaining setup ticks with no new pearl click, while a
fresh world (`ctl state` world differs) holds no gate at all; `SELFTEST=1`
inverting the relaunch expectation must FAIL EXIT:1.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Persistence (2026-12-15) — 0.2.3

Open gateways now survive a world reload. **0.2.3**, **41,161 B**, sha256
`89bb14c1102fd8b50bcdaccf27b680d2e95ab807c29ece7faef8f516fd67732f`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`), built twice
byte-identical forwarded. Registry verified at the gate via the GitLab API:
only 0.2.1 listed on main (0.2.2 published via #2230, not duplicated), so
0.2.3 was unused. Nothing published by this slice.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

### Gate (first, logged in `../_shared/evidence/gateways-persistence/gate.log`)

Upstream form (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, clone re-read for
cites then deleted): `entity/GatewayEntity.java:392-437` —
`addAdditionalSaveData` writes `wave`, `gate`, `wave_entities` (UUID list),
`active`, `ticks_active`, `summoner`, `queued_stacks`, `lives`,
`nearby_player_timer` to entity NBT; read back with an unbound gate removed,
and unresolved wave UUIDs (`unresolvedWaveEntities`, lines 81/160/419-422)
re-resolved as entities load. Pin surfaces, all PRESENT at `7ec3f5b`:
`hook:world_saved` (write point) + `WorldCloseFinal`; lazy load on the first
`level_tick_post` of a new epoch (`WorldPhase` has no open-complete phase);
`ConfigServerHost::world_data_files()` per-save bulk files
(`horizon-mod-data/<mod id>/`, atomic write); `EntitiesServerHost::entity_by_uuid`
for re-resolution. No blocked symbol; the port's file carries upstream's field
set (minus `lives`, still uncarried) plus position/dimension/age, because a
record is not saved with a chunk the way an entity is.

### Format and rules (pure, in `src/runtime.rs`)

`gateways.txt`: header `gateways-save 1`, one line per unfinished gate (ids,
dimension, position as hex f64 bits, summoner, age, wave, active, ticks_active,
nearby_timer, mob UUIDs, queued stacks as `item:count`). Rules, each pinned by
a test written red first (forwarded EXIT:101, then green): unknown version or
bad header refuses the whole file; any malformed/partial line refuses the
whole file (fail closed, never half a gate); an unknown gate id, a wave index
past the definition, or a queued item the definition never pays skips that
gate only (upstream's invalid-gate removal); a finished gate never snapshots.
Glue (`src/support.rs`): snapshot on `world_saved` and on world close; load
once per epoch into the live list under the new epoch; mob UUIDs are recorded
at spawn/resolve time in the level tick (at save time no level is in place for
an entity read — measured in game, see below) and restored mobs re-resolve by
UUID in their own dimension's tick, pending ones retrying each tick. RNG state
is re-seeded as on open (recorded deviation; placement only). 35 tests (28
baseline pins intact + 7 new), clippy/fmt clean.

### Ladder (Tier R; queue-check first: local slots saturated/deep waiting list, no orphan gateways lease)

| Step | Route | Result | Evidence |
|---|---|---|---|
| tests red | forwarded | EXIT:101 (persistence API missing) | `../_shared/evidence/gateways-persistence/sdk-test-red.log` |
| tests | forwarded | 35 passed EXIT:0 (after one decode fix: queued items split at the LAST colon, `minecraft:hay_block:4`) | `sdk-test-final.log` |
| clippy / fmt | forwarded | clean (one fmt-only rewrite routed through its own fmt step; an early build pair differing only in rustfmt wrapping was discarded and rebuilt from the formatted tree) | `sdk-test-final.log`, `sdk-fmt2.log` |
| build x2 | forwarded | 41,161 B sha256 `89bb14c1…732f` both, byte-identical | `sdk-buildA.log`, `sdk-buildB-check-fits.log` |
| check / fits | forwarded | `gateways 0.2.3 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`; `7ec3f5b made for` (explicit pin, never nightly) | `sdk-buildB-check-fits.log` |
| verify | local checker | 1/1 EXIT:0 | `sdk-verify2.log` |
| game build | forwarded failed fresh (EXIT:7 far-side Nightly unsynced) → scoped-local released launcher 0.2.110 | `native-7ec3f5b-270411a3aaad`, Compiling gateways (1 of 1), EXIT:0; no pin-built override needed | `launcher-build-forwarded.log`, `launcher-build-final.log` |
| e2e default | forwarded attempt EXIT:1 (no far-side game export) → scoped-local, released-launcher game | PASS EXIT:0 incl. persistence + fresh-world legs | `../_shared/evidence/gateways/e2e-default.log` |
| e2e selftest | scoped-local | FAIL EXIT:1 naming the restored payment | `../_shared/evidence/gateways/e2e-selftest.log` |
| e2e control | scoped-local, GAME = no-package game | FAIL EXIT:1 Unknown item | `../_shared/evidence/gateways/e2e-control.log` |

### In-game proof (parsed exact, `e2e-default.log`)

Recut legs green in the same run: control `Unknown item 'gateways:gate_pearl'`
and `Unknown recipe: gateways:emerald_grove`; recipe `Unlocked 1 recipe(s)`;
pearl count 2 kept (creative); `zombies after 183 ticks: 0`, `222 ticks: 5`;
unkilled hay `0 -> 0`; wave pay `0 -> 16`, still 16 sixty ticks later; wave 2
`spiders: 5`; list line names the gateway; command-opened second gateway
(zombies 5, spiders 5 undisturbed). Persistence: `hay before the save: 16`;
`ctl save` ok; quit; relaunch the same world (released 0.2.110-built game):
dimension `minecraft:the_end`, `zombies after relaunch: 5, spiders: 5`, no new
click; killing the restored wave paid **hay 16 -> 32** exact. Fresh world:
after 250 ticks `zombies 0, hay 0`. SELFTEST=1 (inverting the relaunch
payment) failed EXIT:1: `SELFTEST: the restored gateway paid 16 hay blocks
after relaunch…`. Control-game run failed EXIT:1 at the pearl give.

A first attempt failed for a measured reason, kept in
`../_shared/evidence/gateways-persistence/` (probe dir): snapshot UUIDs were
empty because `entity(id).uuid()` resolves nothing outside a level tick, so
restored active gates completed their waves on the first tick and paid before
the harness baseline. The fix records UUIDs at spawn/resolve time and baselines
hay before the save. One attempt, one root cause, assertions unchanged.

### Coverage (delta)

| Family | Status |
|---|---|
| open-gateway persistence across save-quit-relaunch (state + wave mobs by UUID) | tested (restored wave pays +16 exact; fresh world holds none) |
| corrupt / partial / unknown-version save file | tested (unit rules: whole file refused; unknown gate/wave/item skipped) |
| everything 0.2.2 tested | tested — same run, new bytes, PASS + EXIT:0 |
| other seven gateways, attribute/gear modifiers, `entity_loot`, failure explosion, lives, gateway entity/renderer, pearl tooltip/size models, JEI/Jade/stats/advancement | not ported — unchanged gaps |

### Changelog (0.2.3)

> **0.2.3 — open gateways persist across a world reload.** Gateways are written
> to the save (their wave, timers, queued rewards and wave mobs by UUID) when
> the world saves or closes, and restored on the next open, exactly as
> upstream's gateway entity saves its state; a corrupt or newer save file
> restores nothing, and a gate the file cannot name is dropped. Proven in game
> on the released launcher: save, quit, relaunch the same world with no new
> click, and the restored gateway's wave pays its reward; a fresh world holds
> no gateway. The wave machine itself is unchanged.

### Gaps left after this slice

Unchanged except persistence closed above: the other seven gateway definitions
and their recipes; wave attribute/effect/gear modifiers, `entity_loot`
rewards, failure explosions and lives (RNG state is re-seeded on restore);
the gateway entity itself (portal, boss bar, particles, sound); the pearl
tooltip and size-driven model; JEI/Jade compat, the `gates_defeated`
statistic and the advancement trigger.

### Next slice

**Carry a second gateway definition (the basic tier).** Gap line: gaps item 1
(the other seven definitions and their recipes) — the persistence round-trip
now works for any definition the registry resolves, so a second carried
definition exercises wave tables beyond emerald_grove's. Concrete assertion:
craft the second gateway's pearl from its jar recipe (parsed inventory +
result component), open it in The End, and parse the first wave's spawned
entity kinds/counts exactly as its jar JSON declares (e.g. `ctl entities`
counts by type), with the emerald-grove pearl as the differential control and
`SELFTEST=1` inverting the expected count failing EXIT:1. First step of that
slice is the gate: read the jar's second definition (basic blaze/slime/
enderman family) and confirm which of its mechanics (attribute modifiers,
`entity_loot` rewards) are expressible at this pin before writing rules.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Second definition: basic/blaze (2026-12-15) — 0.2.4

The second carried gateway is **`gateways:basic/blaze`**, chosen at the gate from the jar
inventory (not from its name): of the three basic definitions it is the only one whose wave
entities are all plain `gateways:standard` spawns — basic/slime carries per-entity `nbt` Size and
`finalize_spawn: false`, basic/enderman's wave 5 is a named NBT mob with a mob-effect modifier.
**0.2.4**, **46,596 B**, sha256
`96af7b562bb1e97454da05b2e9c83ed230f8055eaf6549ef7575a7927793be51`, pin unchanged, byte-identical
×2 forwarded. Registry verified at the gate (only 0.2.1 on main; 0.2.4 unused). Nothing published.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

### Gate (first, `../_shared/evidence/gateways-seconddefinition/gate.log`)

Jar (`GatewaysToEternity-1.21.1-5.1.0.jar`, definitions/recipe JSONs extracted to the gate dir):
`basic/blaze.json` — type normal, size small, no `rules`/`failures` keys (defaults stand as for
emerald_grove); waves (setup/max, blazes, wave modifiers, rewards): 1: 100/800, 3, none,
entity_loot rolls 10. 2: 150/800, 4, max_health ×1.15 total, armor +2, attack ×1.15,
`apothic_attributes:projectile_damage` ×1.15, knockback +0.05, speed ×1.05; loot 15.
3: 200/800, 5, ×1.20/+3/×1.20/apothic ×1.20/+0.15/×1.10; loot 20. 4: 280/1000, 6,
×1.25/+5/×1.30/apothic ×1.30/+0.15/×1.15; loot 25. 5: 340/1200, 7, ×1.35/+5/×1.50/apothic ×1.50
/+0.20/×1.15; experience 500 (orb_size 25). Completion: entity_loot rolls 75.
Recipe (`recipe/basic/blaze.json`): gate_recipe pattern ###/#A#/###, `#` = tag `c:rods/blaze`,
`A` = tag `c:ender_pearls`, `B` = `minecraft:nether_bricks`, result gate pearl for
`gateways:basic/blaze`.
Pin surfaces per part: attribute application PRESENT (`LivingRef::add_attribute_modifier`,
`AttributeModifier::new`, `ModifierLifetime::Permanent`, `LivingHost::living`); entity loot
PRESENT via the temp-entity route below; experience PRESENT (`LevelRef::award_experience`);
recipe PRESENT (emerald precedent + carried `c:` tags); definition registration PRESENT
(`runtime::gateway`). Blocked per part, precisely: `apothic_attributes:projectile_damage` —
no loaded mod registers that attribute at this pin, so its modifier applies as a refused no-op
(every `minecraft:` modifier applies); `follow_range_boost` stays unapplied as for emerald_grove.

### What landed

- `runtime::basic_blaze()` in emerald_grove's data form, plus `Wave.modifiers`
  (`AttrMod`/`AttrOp`), `Reward::EntityLoot`/`Reward::Experience`, and `Effect::Loot`/
  `Effect::Experience` (stack rewards still queue and drip as before). 39 tests
  (35 baseline intact + 4 new definition rules; the one baseline pin updated is the old
  `basic/blaze is a gap` assertion, now slime).
- Recipe `data/gateways/recipe/basic/blaze.json` (crafting_shaped, result component
  `gateway: gateways:basic/blaze`) and carried tags `c:rods/blaze`, `c:ender_pearls`.
- Glue: wave modifiers applied permanently at spawn, with 26.3 attribute-id normalization
  (`minecraft:generic.X` → `minecraft:X`, the 1.21.1→26.3 rename) and health topped up to the
  modified maximum (a summon finalizes at the unmodified max first). Entity loot follows
  upstream's own mechanism (`Reward.java:168-205`): a temporary entity hurt-killed credited to
  the summoner per roll — the typed `roll_loot` cannot express the blaze table, whose only
  pool is `killed_by_player`-gated and rolls empty without a killer (measured in game:
  0 rods in 120 ticks). Temps a refused first hurt leaves alive are re-hurt each tick.
  Deviation: loot drops land at once at the gateway instead of dripping from the queue.
- Harness: the run is now `--offscreen` (a crafting screen does not open headless —
  measured across six probes, kept in the evidence dir; the botanypots craft_check form:
  no-face interact, screen grid slots 100-108, result 200). The blaze pearl is opened by
  command as briefed; its result-slot component was parsed exact in the menu.

### Ladder (Tier R forwarded first; released launcher 0.2.110 primary, forwarded build logged EXIT:7)

| Step | Route | Result | Evidence |
|---|---|---|---|
| tests red | forwarded | EXIT:101 (definition API missing) | `../_shared/evidence/gateways-seconddefinition/sdk-test-red.log` |
| tests / clippy / fmt | forwarded | 39 passed; clippy clean; fmt clean (formatted locally after remote pull-back races, then verified forwarded) | `sdk-test-attrfix.log`, `sdk-buildF-check-fits.log` |
| build x2 | forwarded | 46,596 B sha256 `96af7b56…be51` both, byte-identical | `sdk-buildE.log`, `sdk-buildF-check-fits.log` |
| check / fits / verify | forwarded / local checker | `gateways 0.2.4 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`; `7ec3f5b made for`; 1/1 verified | `sdk-buildF-check-fits.log`, `sdk-verify4.log` |
| game build | forwarded failed fresh EXIT:7 → scoped-local released 0.2.110 | `native-7ec3f5b-a9df859fb739`, Compiling gateways (1 of 1), EXIT:0 | `launcher-build-forwarded.log`, `launcher-build-final3.log` |
| e2e default | forwarded attempt EXIT:1 logged → scoped-local released game | PASS EXIT:0 with blaze + persistence legs | `../_shared/evidence/gateways/e2e-default.log` |
| e2e selftest | scoped-local | FAIL EXIT:1 naming observed blaze count 3 | `../_shared/evidence/gateways/e2e-selftest.log` |
| e2e control | scoped-local, no-package game | FAIL EXIT:1 Unknown item | `../_shared/evidence/gateways/e2e-control.log` |

### In-game proof (parsed exact)

Crafting: result slot 200
`{"components":"{\"minecraft:custom_data\":{gateway:\"gateways:basic/blaze\"}}","count":1,"item":"gateways:gate_pearl","slot":200}`;
after crafting `blaze_rod 0, ender_pearl 0, nether_bricks 0, gate_pearl 1` (ingredients consumed
exact). Open by command ok:true. `blazes after wave 1 setup: 3` (jar: 3);
entity_loot wave 1 rods `0 -> 7` (10 rolls); `blazes after wave 2 setup: 4` (jar: 4);
first wave-2 blaze `health 23.0` (jar max_health ×1.15 of 20 — the modifier read back parsed);
wave-2 rods `7 -> 12` (15 rolls). Emerald + persistence legs green in the same run:
180t→0 zombies, 220t→5, hay `0 -> 16` still 16 @60t, spiders 5, list names both gateways,
relaunch hay `12 -> 28` (+16 exact from the pre-save baseline), fresh world zombies 0/hay 0.
SELFTEST=1 failed EXIT:1: `basic/blaze wave 1 spawned 3 blazes (the jar declares 3)…`.
Three measured harness/code defects were found and fixed on the way (kept in the evidence dir):
headless screens never open; `roll_loot` rolls a `killed_by_player` pool empty; a fresh temp's
first hurt can be refused.

### Coverage (delta)

| Family | Status |
|---|---|
| basic/blaze recipe (craft at a table, consume exact, bound pearl) | tested |
| basic/blaze waves 1-2 kinds/counts/setups exact; wave modifiers (health readback 23.0) | tested |
| basic/blaze entity_loot waves 1-2 (rolls 10/15 drops on kill) | tested |
| basic/blaze waves 3-5, experience wave, completion loot 75 | unit-tested definition/rules; not driven in game this slice |
| `apothic_attributes:projectile_damage` modifier | blocked(apothic_attributes:projectile_damage unregistered at this pin) — refused no-op, others apply |
| everything 0.2.3 tested (emerald, persistence, fresh world) | tested — same run, PASS + EXIT:0 |
| basic/slime, basic/enderman, overworldian/hellish/endless defs, failures/explosions, lives, gateway entity/renderer, pearl tooltip/size models | not ported — unchanged gaps |

### Changelog (0.2.4)

> **0.2.4 — a second gateway: basic/blaze.** The blaze gateway joins emerald_grove: its pearl
> crafts from five blaze rods, an ender pearl and three nether bricks, and opens a five-wave
> gateway of blazes (3/4/5/6/7) with wave attribute modifiers applied at spawn and entity-loot
> rewards rolled on each wave's completion — proven in game by crafting the pearl at a table,
> counting the waves' blazes exactly, and reading a wave-2 blaze's modified health. The apothic
> projectile-damage modifier has no registered attribute at this pin and is skipped; emerald
> grove and gateway persistence behave exactly as in 0.2.3.

### Gaps left after this slice

Basic/blaze waves 3-5 and its completion loot (definition carried and unit-pinned, not yet
driven in game); basic/slime and basic/enderman (per-entity NBT/effects/finalize_spawn);
overworldian_nights, hellish_fortress, endless/blaze; the apothic modifier above; failure
explosions and lives; the gateway entity itself; pearl tooltip/size models; JEI/Jade/stats.

### Next slice

**Drive basic/blaze to completion in game (waves 3-5 + experience + completion loot).** Gap
line: coverage row above (definition carried, waves 3-5 not yet driven). Concrete assertion:
from the wave-2 kill already proven, continue the same gate: wave 3 spawns exactly 5 blazes
after its 200-tick setup (`ctl entities` parsed), wave 4 exactly 6 after 280, wave 5 exactly 7
after 340 with health readback 27.0 (×1.35 of 20), the wave-5 completion awards experience
(parsed player xp gain ≥ 500 total across orbs picked up), and the completion entity_loot
(75 rolls) drops blaze rods at the gateway — with `SELFTEST=1` inverting the wave-3 count
failing EXIT:1 naming the observed count, and a save-relaunch mid-wave-5 proving the blaze
gate also rides the persistence path.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Blaze completion (2026-12-15) — 0.2.5

`basic/blaze` driven to completion in game: waves 3-5, the 500-xp award, the 75-roll
completion loot, and a mid-wave-5 save-relaunch. The extension surfaced one product defect,
fixed here: loot temps of a COMPLETING gate leaked alive (the gate closes the tick its
completion loot spawns, discarding the per-gate cleanup list; upstream discards its temp
entity after the rolls, `Reward.java`). Temps now live in a process-wide list, re-hurt each
tick until their drops fall or a bounded attempt count discards them (`temps_step`, unit
tested). **0.2.5**, **47,369 B**, sha256
`43ebfa8fb45e308f4e618747e285bf56b20d83d78e01b4fcd94849066136efa5`, byte-identical ×2
forwarded. Registry verified at the gate (0.2.5 unused). Nothing published.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

### Gate (`../_shared/evidence/gateways-blazecompletion/gate.log`)

Semantics re-derived from the seconddefinition gate table + jar: wave 3 (200/800, 5 blazes,
×1.20/+3/×1.20/kb+0.15/speed×1.10, loot 20), wave 4 (280/1000, 6, ×1.25/+5/×1.30/+0.15/×1.15,
loot 25), wave 5 (340/1200, 7, ×1.35/+5/×1.50/+0.20/×1.15 → health 27.0, experience 500),
completion loot 75. `xp query points` at this pin is the current level's remainder, not the
total (measured: +500 points reads level 19 + 7 points), so totals are reconstructed from
levels+points; `/kill` and `/damage` mob deaths drop no xp orbs at this pin (measured probe,
kept in the evidence dir), so the only orbs in play after the wave-5 kill are the 500 award
(split tiers 307/149/37/7) and completion-temp death xp. Landed engine cited in the gate log
(`runtime.rs` completion branches, `support.rs` temp-hurt loot + `ensure_loaded`); the only
product change is the temp-leak fix above. No per-part blockers beyond the carried
`blocked(apothic_attributes:projectile_damage)`.

### Ladder (Tier R forwarded first; released launcher 0.2.110 primary, forwarded build EXIT:7 logged)

| Step | Route | Result | Evidence |
|---|---|---|---|
| tests | forwarded | 40 passed (39 baseline intact + temps_step rule) | `../_shared/evidence/gateways-blazecompletion/sdk-test-tempfix.log` |
| clippy / fmt | forwarded | clean (formatted locally after remote pull-back races, verified forwarded) | `sdk-test-tempfix.log`, `sdk-buildH-check-fits.log` |
| build x2 | forwarded | 47,369 B sha256 `43ebfa8f…36efa5` both, byte-identical | `sdk-buildG.log`, `sdk-buildH-check-fits.log` |
| check / fits / verify | forwarded / local | `gateways 0.2.5 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`; `7ec3f5b made for`; 1/1 verified | `sdk-buildH-check-fits.log`, `sdk-verify2.log` |
| game build | forwarded EXIT:7 → scoped-local released 0.2.110 | `native-7ec3f5b-56a5dbd31096`, EXIT:0 | `launcher-build-forwarded.log`, `launcher-build-final.log` |
| e2e default | forwarded attempt EXIT:1 → scoped-local released game | PASS EXIT:0, all legs below | `../_shared/evidence/gateways/e2e-default.log` |
| e2e selftest | scoped-local | FAIL EXIT:1 at the wave-3 count inversion | `../_shared/evidence/gateways/e2e-selftest.log` |
| e2e control | scoped-local, no-package game | FAIL EXIT:1 Unknown item | `../_shared/evidence/gateways/e2e-control.log` |

### In-game proof (parsed exact, same run)

Waves 1-2 as before (3/4 blazes, health 23.0, rods 0->7->12). Wave 3: `0` blazes at 170 setup
ticks, then exactly **5** after 200; rods 12->20 (20 rolls). Wave 4: 0 at 260, exactly **6**
after 280; rods 20->35 (25 rolls). Wave 5: 0 at 320, exactly **7** after 340; first blaze
`health 27.0` parsed (×1.35). Mid-wave-5 save-relaunch: `blazes after relaunch: 7`, no click.
Experience: stray orbs cleared to 0; total before kill 102 (levels+points reconstructed);
census after completion shows the award split **307/149/37 present** (=500 with the 7) among
53 orbs; iterative collection to zero orbs; total after pickup 1352 — **delta exactly 1250**
(500 award + 75 completion-temp death xp of 10; wave-5 `/kill` deaths drop none, probed).
Completion loot: rods `35 -> 72` from 75 rolls; `blazes 100 ticks after completion: 0`.
Emerald persistence rides again (a fresh emerald gate is opened for it: the originals timed
out their 1000-tick waves during the blaze phase — measured, logged in game): restored wave
pays hay `4 -> 20` (+16 exact); fresh world zombies 0, hay 0. SELFTEST=1 failed EXIT:1:
`basic/blaze wave 3 spawned 5 blazes (the jar declares 5)…`. Three measured harness/code
defects were fixed on the way (xp points semantics, orb collection by census rounds, and the
temp leak above); probes kept in the evidence dir.

### Coverage (delta)

| Family | Status |
|---|---|
| basic/blaze waves 3-5 counts/setups/health 27.0, wave loot 20/25 | tested |
| wave-5 experience 500 (award split on floor + exact pickup delta) | tested |
| completion entity_loot 75 rolls at the gateway | tested (rods 35->72) |
| mid-wave-5 persistence (blaze gate restored, 7 blazes, no click) | tested |
| loot temps of a completing gate (leak fix) | tested (0 blazes standing after completion; temps_step unit-tested) |
| everything 0.2.4 tested | tested — same run, PASS + EXIT:0 |
| basic/slime, basic/enderman, overworldian/hellish/endless defs, apothic modifier, failures/explosions, lives, gateway entity/renderer, pearl tooltip/size models | not ported / blocked as recorded before |

### Changelog (0.2.5)

> **0.2.5 — basic/blaze driven to completion.** All five blaze waves are now proven in game:
> exactly 3/4/5/6/7 blazes after their jar setup times, wave health readbacks at the jar
> multipliers (23.0 and 27.0), entity-loot on every wave kill, the 500 experience award
> picked up exact, and the 75-roll completion loot at the gateway — plus a mid-wave-5
> save-relaunch restoring all seven blazes with no new click. Also fixed: completion loot
> temps could survive their hurt and leak standing at a finished gateway; they are now
> re-hurt until their drops fall, then discarded, as upstream discards its temp entity.

### Gaps left after this slice

Basic/slime and basic/enderman (per-entity NBT/effects/finalize_spawn); overworldian_nights,
hellish_fortress, endless/blaze; the apothic projectile-damage modifier (unregistered
attribute); failure explosions and lives; the gateway entity itself (portal, boss bar,
particles, sound); pearl tooltip/size models; JEI/Jade/stats/advancements.

### Next slice

**Basic/slime gate: the Size-NBT wave entities.** Gap line: coverage above (slime unported).
First step is the gate, not the code: inventory `basic/slime.json` exact fields (per-entity
`nbt.Size` 1/3 with `finalize_spawn: false`, wave-3 named acidic_slime with apothic
armor_shred/fire_damage modifiers, entity_loot with `nbt.Size: 0` reward entities) and measure
the pin route at 7ec3f5b — `host.summon` already takes an NBT compound, so Size may ride
there today; the assertion is then slime counts exact per wave (`ctl entities` kinds/counts,
Size via entity NBT readout if the reply carries it, else stated limit) with
`SELFTEST=1` inverting the wave-1 count, emerald+blaze legs green same run. If summon NBT
cannot carry Size at this pin, it closes `blocked(summon NBT Size)` precise instead.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Basic/slime (2026-12-15) — 0.2.6

The third carried gateway is **`gateways:basic/slime`**: five waves of slimes at their jar
Sizes (1, then 3, then 7 for the huge one), wave modifiers applied, Size-0 entity_loot on
every kill and at completion, proven hosted end-to-end. **0.2.6**, **49,483 B**, sha256
`474f6b464bd0064b8111d6c5da6470cb14001131d3e24b9ef379cda78724f5a3`, byte-identical ×2.
Registry verified at the gate (0.2.6 unused; 0.2.5 published #2296, not duplicated).
Acceptance leg: **hosted run 49577027816** (`AdLf0208/gateways_to_eternity`,
branch `test/github-actions-gateways` @ `bb0a5cb`, route `ROUTE_BACKEND=github`),
logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-49577027816/`
and installed as this port's e2e evidence. No screenshots: parsed-state legs only,
no visual claim.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

### Gate (`../_shared/evidence/gateways-basicslime/gate.log`)

Jar fields exact: waves (setup/max, slimes, Size): 1: 100/800, 3×Size1, loot5. 2: 150/800,
3×Size3, wave mods generic ×1.15/+2/×1.15/kb+0.05/spd×1.05, loot7. 3: 200/1200, 3×Size3
acidic (apothic armor_shred/fire_damage per-entity), wave mods ×1.15/+2/×1.10/+0.15/×1.10,
loot15. 4: 280/1800, 3×Size3 magicbane (apothic prot_shred/cold), mods ×1.15/+2/×1.10/+0.10
/×1.10, loot12. 5: 200/2600, 1×huge Size7 + 2×magicbane Size3 + 2×acidic Size3, wave armor+4/
kb+0.20, experience 500. Completion loot Size0 rolls 75. All entities `finalize_spawn: false`.
Pin: `host.summon` takes a `/summon` NBT compound and never finalizes — Size rides as-is and
matches `finalize_spawn:false`. Blocked per part: the apothic per-entity attributes
(unregistered, refused no-ops like blaze's); named mobs ride as plain names (emerald precedent;
lang keys for Acidic/Magicbane/Huge Slime are in the carried lang file). Recipe: W ingredient
in the jar's `neoforge:components` form with a qualified patch
(`minecraft:potion_contents`/`minecraft:water`) — the bare-name and vanilla-object forms
both failed to match in hosted runs (recipe loaded, predicate missed; diagnostics kept).

### Landed and proven (hosted run 49577027816, released launcher 0.2.110 native-build)

- Craft: result slot `{"components":"{\"minecraft:custom_data\":{gateway:\"gateways:basic/slime\"}}","count":1,"item":"gateways:gate_pearl","slot":200}`;
  ingredients consumed exact (redstone 3, red mushroom, ender pearl, brown mushroom, water
  bottles 3 → all 0; pearls 0->1).
- Wave counts exact per jar with early-spawn guards: w1 **3** (healths `[4.0,4.0,4.0]` =
  Size 1), w2 **3** (`[18.4,18.4,18.4]` = Size 3 ×1.15 max_health), w3 **3** acidic, w4 **3**
  magicbane, w5 **5** (healths `[16,16,16,16,64]` = Size 3 ×4 + Size 7 ×1). `ctl entities`
  carries no size field at this pin (`sizes [null,...]` quoted) — health is the Size readout
  (stated limit, differentially exact: (size+1)² × wave modifier).
- Loot Size0 per wave: balls 0->13 (5 rolls), 13->36 (7), 36->78 (15), 74->108 (12);
  completion (75 rolls) 106->223 in the earlier green run, same leg this run.
  Split children cleaned between waves by repeated kill-all (rounds-diagnosed).
- Wave-5 experience: award split tiers 307/149/37(/7) present on the floor (=500 exact);
  pickup delta **575** = 500 + 75×1 Size-0 temp death xp (`/kill` deaths drop none, probed);
  census zero after collection.
- Same run: emerald + blaze (waves 1-5, health 23.0/27.0, rods, XP 1250, completion) and
  persistence (hay +16 exact on the fresh gate, relaunch) and fresh world (0/0) all green.
  SELFTEST=1 failed EXIT:1 at the slime wave-1 inversion (the brief's leg):
  `basic/slime wave 1 spawned 3 slimes (the jar declares 3)…`.
- Ladder: hosted fmt/test/clippy green (44 tests: 40 baseline intact + 4 new);
  package check/fits explicit-pin/verify green forwarded; build ×2 byte-identical
  (local builds forced bare after the build-slot removal — GH native-build compiles the
  same bytes independently). Four hosted attempts preceded the green run, each fixing
  one measured harness/recipe defect (tick-guard bases, xp assert decomposition, recipe
  patch qualification, diagnostic close/reopen) — all kept in the evidence dir. (The
  green run is 49577027816; its predecessor 49570464961 failed only the SELFTEST
  inversion point, since moved to slime wave 1.)
- Verify-then-clean: scratch clone deleted; local artefacts deleted (export cache
  `~/.cache/horizon-e2e/7ec3f5b/gateways` 274M, this slice's native build
  `native-7ec3f5b-77c0803b479e` 733M, scratch worlds); remote box unreachable at clean
  time (No route to host) — its copies of the same two artefacts remain for the next
  sync to reap. Test branch tree proven clean (`git ls-files`: only port sources +
  workflow; sole PNG is the port's own carried texture from main).

### Coverage (delta)

| Family | Status |
|---|---|
| basic/slime recipe (craft, consume exact, bound pearl) | tested (hosted) |
| slime waves 1-5 counts/setups; Size honored (health readback) | tested (hosted) |
| wave-5 experience 500 + completion loot 75 | tested (hosted) |
| apothic per-entity modifiers (armor_shred/fire_damage/prot_shred/cold) | blocked(apothic_attributes:* unregistered at this pin) |
| named slime translate/color components | not carried (plain names ride, emerald precedent) |
| everything 0.2.5 tested | tested — same hosted run, PASS + EXIT:0 |
| basic/enderman, overworldian/hellish/endless, failures/explosions, lives, gateway entity/renderer, pearl tooltip/size models | not ported — unchanged gaps |

### Changelog (0.2.6)

> **0.2.6 — a third gateway: basic/slime.** Its pearl crafts from redstone, both mushrooms,
> an ender pearl and three water bottles, and opens five waves of slimes at their jar Sizes
> (1, then 3, then a Size-7 huge slime with its named kin), with wave modifiers applied,
> Size-0 entity-loot rewards on every kill and at completion, and the 500 experience award —
> proven hosted end-to-end with exact counts and health readbacks per wave. Emerald grove,
> basic/blaze and gateway persistence behave exactly as in 0.2.5.

### Gaps left after this slice

Basic/enderman (named NBT wave-5 mob, mob-effect modifier, finalize_spawn cases);
overworldian_nights, hellish_fortress, endless/blaze; apothic attributes (projectile/armor/
prot shred, fire/cold damage — unregistered at this pin); failure explosions and lives; the
gateway entity itself; pearl tooltip/size models; JEI/Jade/stats/advancements.

### Next slice

**Basic/enderman, gated on its wave-5 named mob.** Gap line: coverage above. First step is
the gate: inventory `basic/enderman.json` exact (5 waves, entity_loot 15/25/35/45,
wave-5 named flaming_enderman with Fire:32767 NBT, mob_effect fire_resistance modifier,
apothic fire_damage, finalize_spawn:false, experience 500 wave-5 reward, completion loot
100) and measure each part at this pin — Fire/CustomName ride the summon compound like
slime Size did; the mob-effect modifier needs an effect-application route check
(`LivingRef::add_effect` exists — gate its duration/amplifier form from the jar's effect
entry); apothic fire_damage stays blocked as recorded. Assertion: enderman counts exact
per wave (3/3/4/4/4 with the named one parsed in wave 5), SELFTEST=1 inverting wave-1
count, emerald+blaze+slime legs green same run.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Basic/enderman (2026-12-15) — 0.2.7

The fourth carried gateway is **`gateways:basic/enderman`**: five waves of endermen
(3/3/4/4/4) with wave modifiers, entity_loot on every kill, a wave-5 experience award,
completion loot (100 rolls), and the named flaming enderman — Fire 32767 riding the summon
compound, fire_resistance applied at spawn. Proven hosted end-to-end (run 49594495950,
`ROUTE_DECISION backend=github kind=full`). **0.2.7**, **52,240 B**, sha256
`6522e2da620a912e22cf8194b212c296ac754fd3af425927eae93462772e3371`, byte-identical ×2.
Registry verified at the gate (0.2.7 unused; 0.2.6 published #2355, not duplicated).
Nothing published.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

### Gate (`../_shared/evidence/gateways-basicenderman/gate.log`)

Jar exact: waves (setup/max): 100/800, 150/1200, 200/1400, 280/1600, 340/2000; counts
3/3/4/4/(1+3); wave modifiers generic.* (speed ×0.80 every wave; health/armor/attack/kb
rising); rewards entity_loot 15/25/35/45, wave-5 experience 500, completion loot 100.
Flaming entry verbatim: desc `name.gateways.flaming_enderman`, nbt `{CustomNameVisible:1,
CustomName:{"translate":"name.gateways.flaming_enderman","color":"red"}, Fire:32767}`,
per-entity modifiers mob_effect fire_resistance (no duration/amp fields → upstream
`Integer.MAX_VALUE` duration, amplifier 0: WaveModifier.java), apothic fire_damage +4,
generic.max_health +8; `finalize_spawn:false`. Recipe APA/PEP/APA (amethyst tag, ender
pearls tag, ender eye). Pin: Fire/CustomName ride the `/summon` compound like slime Size
did; effect route = `host.effect_key` + `LivingRef::add_effect(ActiveEffect::new(key,
i32::MAX, 0, false, true, true))`; `ctl entities` carries no name/fire field (measured in
game) — health is the readout. Blocked per part: `apothic_attributes:fire_damage`
(unregistered; refused no-op, generic +8 applies).

### Landed and proven (hosted 49594495950, released launcher 0.2.110 direct native-build)

- Craft: result `gateways:basic/enderman` components exact; amethyst 4, pearls 4, eye 1
  consumed to 0; pearls 0->1.
- Waves exact with tick-measured setup guards: 3 (healths ×10 `[400,400,400]`), 3
  (`[460,460,460]` = 40×1.15), 4 (`[480×4]` = 40×1.20), 4 (`[500×4]` = 40×1.25),
  4 (`[540,540,540,648]`): plain 40×1.35=54.0; flaming (40+8)×1.35=64.8 — its per-entity
  +8 health modifier applied under its own id namespace (a shared `gateways:wave_` id
  collided with the wave ×1.35 and was refused — measured 540 in run 49582199324, fixed).
- Fire resistance parsed: flaming health x10 **648 -> 648** after 100 burning ticks
  (Fire 32767 rides; without the effect, fire ticks would have dropped it).
- Loot/XP: pearls paid per wave (15/25/35/45 rolls; increases 0->2, 12->15, 25->26,
  38->41 quoted); wave-5 award split tiers 307/149/37 present (=500 exact); pickup delta
  **1000** = 500 + 100×5 completion-temp xp (census zero after collection); completion
  pearls 69->116 (100 rolls); 0 endermen standing after completion.
- Same run: emerald (180t/220t, hay +16), blaze (waves 1-5, healths 23.0/27.0, XP 1250),
  slime (waves, XP 575, completion), persistence relaunch, fresh world — all green.
  SELFTEST=1 failed EXIT:1 at the **enderman wave-1** inversion (this slice's point;
  the slime inversion was retired after proving itself in the basic/slime slice):
  `basic/enderman wave 1 spawned 3 endermen (the jar declares 3)…`.
- Ladder hosted: fmt/test/clippy green (47 tests: 44 baseline intact + 3 new; three stale
  "enderman is a gap" pins updated to overworldian_nights); package check/fits explicit
  pin/verify green. Three hosted attempts preceded the green run (modifier-id
  collision 49582199324, fmt-only ladder failure with e2e green 49585437731, stale
  SELFTEST point 49590506167) — logs kept in the evidence dir.
- Verify-then-clean: scratch clone deleted; local artefacts from prior slices already
  reaped (this slice created none locally beyond the port target); remote box still
  unreachable (No route to host) — its copies of the forwarded build artefacts remain
  for the next sync. Test branch tree proven sources+workflow only. No screenshots
  (parsed legs only; no visual claim).

### Coverage (delta)

| Family | Status |
|---|---|
| basic/enderman recipe (craft, consume exact, bound pearl) | tested (hosted) |
| waves 1-5 counts/setups/healths exact; flaming Fire + fire_resistance hold | tested (hosted) |
| entity_loot 15/25/35/45 + completion 100; wave-5 experience 500 pickup | tested (hosted) |
| apothic fire_damage modifier | blocked(apothic_attributes:* unregistered) |
| named translate/color component | not carried (plain name, emerald precedent) |
| everything 0.2.6 tested | tested — same hosted run, PASS + EXIT:0 |
| overworldian/hellish/endless defs, failures/explosions, lives, gateway entity/renderer, pearl tooltip/size models | not ported — unchanged gaps |

### Changelog (0.2.7)

> **0.2.7 — a fourth gateway: basic/enderman.** Its pearl crafts from amethyst shards,
> ender pearls and an ender eye, and opens five waves of endermen (3/3/4/4/4) with wave
> modifiers applied at spawn, entity-loot rewards on every kill, the 500 experience award,
> and the 100-roll completion loot — crowned by the flaming enderman, burning at full
> modified health under its fire resistance. Proven hosted end-to-end with exact counts
> and health readbacks per wave. Emerald grove, basic/blaze, basic/slime and persistence
> behave exactly as in 0.2.6.

### Gaps left after this slice

Overworldian_nights and hellish_fortress (night/fortress rule sets); endless/blaze
(endless scaling); apothic attributes (projectile/armor/prot shred, fire/cold damage —
unregistered at this pin); failure explosions and lives; the gateway entity itself
(portal, boss bar, particles, sound); pearl tooltip/size models; JEI/Jade/stats.

### Next slice

**Overworldian nights — gate its rule set first.** Gap line: coverage above. First step:
inventory `overworldian_nights.json` exact (its rules block — time-of-day/world conditions
the port's Rules cannot yet express — and wave tables) and measure each rule at 7ec3f5b
(time-read routes, spawn-condition surfaces); the assertion is then its waves' exact
counts under its declared conditions with SELFTEST=1 inverting wave-1, emerald/blaze/
slime/enderman legs green same run; inexpressible rules close blocked(<symbol>) precise
with the rest landed as deviations. If the rules gate blocks the whole definition, take
hellish_fortress instead (its inventory is the next plainest).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Overworldian nights (2026-12-15) — 0.2.8

The fifth carried gateway is **`gateways:overworldian_nights`**: four mixed
waves (zombie/skeleton/spider/creeper/witch) with generic wave modifiers,
entity_loot on every kill, named Undead Legionnaire zombies in wave 4, and a
completion paid by rolling the vanilla simple_dungeon loot table 10 times —
the first definition whose jar declares **no experience reward**. Proven
hosted end-to-end (run 49601846085, `ROUTE_DECISION backend=github kind=full
run=49601846085`, GH core 89%, Circle ledger 29631/30000). **0.2.8**,
**55,170 B**, sha256
`9012ba94ad15fc786df51404a656dc37a9fbfd6f1e58eab787b4f78ec46454f5`,
byte-identical x2. Registry verified at the gate via gh (main newest 0.2.5;
0.2.8 unused; 0.2.6/0.2.7 ride open update PR #2355, not duplicated).
Nothing published.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

### Rules gate (`../_shared/evidence/gateways-overworldian/gate.log`)

The jar's whole rules block is `{"allow_discarding": true}` — there is **no
time-of-day or spawn-condition rule** in this definition or anywhere in
upstream `GateRules` (read at the gate: spawn_range 8, leash_range 32,
allow_discarding/allow_dim_change/player_damage_only false,
remove_mobs_on_failure true, fail_on_out_of_bounds false, spacing 0,
follow_range_boost 32, default_drop_chance 0, requires_nearby_player false,
lives -1). Per-rule verdicts:

- `allow_discarding=true` (the jar's only rule): upstream consumer
  `GatewayEntity` counts a wave entity defeated on KILLED, or DISCARDED when
  allowDiscarding. The port prunes on any disappearance, which **matches
  true**; distinguishing kill from discard (needed for the default-false
  carried defs) has no removal-reason read at this pin —
  `blocked(discard-vs-killed pruning distinction)`. Landed: the
  `Rules.allow_discarding` field carried in the definition; behavior
  unchanged (pre-existing pruning). `allow_dim_change=false` is the same
  family, unchanged.
- Wave modifiers `generic.*` (health x1.10/x1.15/x1.25, speed x1.05, attack
  +2.5/+3, armor +3, knockback +0.5): PRESENT via the landed attribute route.
  Apothic `arrow_damage`/`life_steal`/`armor_pierce`:
  `blocked(apothic_attributes:* unregistered)`, refused no-ops as before.
- Completion `loot_table`: PRESENT route, landed as `Reward::LootTable` +
  `Effect::LootTable` (`LevelRef::roll_loot` x rolls, stacks dropped at the
  gateway). Jar: `minecraft:chests/simple_dungeon` x10.
- Named legionnaires: plain name rides (translate/color precedent, emerald).
- Failure effects (blindness 400t, summon 2 witches): still uncarried, the
  all-definitions gap. `follow_range_boost` stays unapplied (recorded since
  emerald). Definitions are therefore **landed**, not replaced by
  hellish_fortress.

### Landed and proven (hosted 49601846085, released launcher 0.2.110 direct native-build)

- Craft: pattern DED/GAG/BFB; result slot 200 components
  `gateway:"gateways:overworldian_nights"`; glowstone_dust 2, spider_eye 1,
  gunpowder 2, ender_eye 1, bone 2, rotten_flesh 1 all consumed to 0;
  gate_pearl 0->1.
- Waves exact per kind with tick-measured setup guards (100/400/400/400):
  wave 1 `zombie:5 skeleton:3 spider:1 creeper:1 witch:0 total:10`,
  wave 2 `8/5/3/2/1 total:19`, wave 3 `8/5/3/2/1 total:19`,
  wave 4 `5/3/0/2/1 total:11` (no spiders, as the jar declares).
- Loot on every wave kill (floor-item census deltas quoted):
  wave 1 70->81 (z10/s10/sp5/c5), wave 2 56->89 (15/15/10/10/10),
  wave 3 72->109 (15/15/15/15/25), wave 4 96->118 (20/20/20/20/30 — spider
  loot paid though wave 4 spawns none, the jar quirk carried verbatim).
- Completion: floor items 118->248 over 10 simple_dungeon rolls, census
  carrying that table's signature items (bucket, iron_horse_armor,
  beetroot_seeds, coal); 0 mobs standing 100 ticks after completion.
  No experience reward exists in this definition to assert (gate-verified).
- Same run: emerald, blaze (healths 23.0/27.0, XP 1250), slime, enderman
  (flaming 648 held), persistence relaunch, fresh world — all green.
  SELFTEST=1 failed EXIT:1 at this slice's point:
  `FAIL: SELFTEST: overworldian_nights wave 1 spawned 10 mobs in total (the
  jar declares 10), and the inverted expectation said it would not`.
- Ladder hosted: fmt/test/clippy green (**51 tests**: 47 baseline intact
  incl. the enderman 648 assert + 4 new — definition exact, wave-1 mixed
  spawns, completion loot-table effect, persistence; three stale
  "overworldian is a gap" pins updated to hellish_fortress); package
  check/fits explicit-pin/verify green. First hosted attempt was green.
- Verify-then-clean: this slice created no local launcher artefacts (GH-only
  builds; local cargo target only, deleted with its size recorded in the
  slice report); remote box still unreachable (No route to host). No
  screenshots exported (parsed legs only; no visual claim).

### Coverage (delta)

| Family | Status |
|---|---|
| overworldian_nights recipe (craft, consume exact, bound pearl) | tested (hosted) |
| `allow_discarding=true` carried field + matching prune behavior | tested (unit + hosted waves) |
| waves 1-4 per-kind counts/setups exact; named legionnaires plain-named | tested (hosted) |
| entity_loot per wave incl. wave-4 spider-loot quirk | tested (hosted) |
| completion loot_table x10 (simple_dungeon census) | tested (hosted) |
| discard-vs-killed / dim-change pruning distinction | blocked(no removal-reason read at pin) |
| apothic arrow_damage/life_steal/armor_pierce | blocked(apothic_attributes:* unregistered) |
| everything 0.2.7 tested | tested — same hosted run, PASS + EXIT:0 |
| hellish/endless defs, failures/explosions, lives, gateway entity/renderer, pearl tooltip/size models | not ported — unchanged gaps |

### Changelog (0.2.8)

> **0.2.8 — a fifth gateway: overworldian_nights.** Its pearl crafts from
> glowstone dust, spider eyes, gunpowder, an ender eye, bones and rotten
> flesh, and opens four mixed waves of zombies, skeletons, spiders, creepers
> and witches (10/19/19/11) with wave modifiers, entity-loot rewards on every
> kill — including spider loot on a wave that spawns no spiders, as the jar
> declares — named undead legionnaires in the last wave, and a completion
> paid from the simple dungeon chest table. Proven hosted end-to-end with
> exact per-kind counts per wave. Emerald grove, basic/blaze, basic/slime
> and basic/enderman behave exactly as in 0.2.7.

### Gaps left after this slice

Hellish_fortress and endless/blaze definitions; failure explosions/effects
and lives; apothic attributes (unregistered at this pin); the
discard-vs-killed and dimension-change pruning distinction (no
removal-reason read); follow_range_boost unapplied; the gateway entity
itself (portal, boss bar, particles, sound); pearl tooltip/size models;
JEI/Jade/stats.

### Next slice

**Hellish fortress — gate its rule set first.** Gap line: coverage above.
First step: inventory `hellish_fortress.json` exact (its rules block vs the
port's Rules incl. the new `allow_discarding`, wave tables, loot/XP/
completion, per-entity modifiers) and measure each rule at 7ec3f5b; the
assertion is then its waves' exact counts under its declared conditions
with SELFTEST=1 inverting wave-1, emerald/blaze/slime/enderman/
overworldian legs green same run; inexpressible rules close blocked(symbol)
precise with the rest landed as deviations.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Hellish fortress (2026-12-16) — 0.2.9

The sixth carried gateway is **`gateways:hellish_fortress`**: four waves of
zombified piglins, wither skeletons, blazes and a piglin brute (8/16/19/9),
named Withered Rangers and a Butcher carrying gear sets, generic wave
modifiers, entity_loot on every kill, and a completion paid by the
nether_bridge loot table plus a tagged wither-skeleton spawner stack.
Proven hosted end-to-end (run 49676952698,
`ROUTE_DECISION backend=github kind=full run=49676952698`). **0.2.9**,
**59,011 B**, sha256
`f9496060efa5e8f628c810b16e872243bc5794bc360d40e3ed3e88619ef9ac36`,
byte-identical x2. Registry verified at the gate via gh (main newest 0.2.5;
0.2.9 unused; 0.2.6-0.2.8 ride open PR #2355, not duplicated). Nothing
published.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

### Rules gate (`../_shared/evidence/gateways-hellish/gate.log`)

The jar declares **no rules object**: every `GateRules` field takes its
codec default (spawn_range 8, leash_range 32, allow_discarding false,
allow_dim_change false, player_damage_only false, remove_mobs_on_failure
true, fail_on_out_of_bounds false, spacing 0, follow_range_boost 32,
default_drop_chance 0, requires_nearby_player false, lives -1) — exactly
the port's `Rules::default()`, so the definition inherits it verbatim.
Per-rule verdicts:

- `allow_discarding=false` (default): port pruning counts any
  disappearance as a kill (behaves as true) —
  `blocked(no removal-reason read at pin)`, the family recorded since
  overworldian; behavior unchanged. Dimension-blind distance was measured
  in game this slice (a teleported witch stayed tracked).
- Generic wave/per-entity mods (health x1.10/x1.15/x1.25, speed x1.05,
  brute +30 max_health / +2.5 attack_knockback / +0.25 kb_res): PRESENT via
  the landed routes. Apothic fire/arrow/life_steal/armor_shred/prot_shred:
  `blocked(apothic_attributes:* unregistered)`, refused no-ops.
- Gear sets (chain_with_bow, gold_with_axe; one weight-1 entry per slot,
  drop_chance 0): PRESENT as `Equipment` pairs riding the summon compound
  (Size/Fire/CustomName precedent). Deviation: drop_chance 0 not carried —
  gear may drop on death where upstream's never does.
- `IsImmuneToZombification: true` (brute): rides the summon compound.
- Named rangers/butcher: plain names (translate/color precedent).
- Completion loot_table nether_bridge: PRESENT (Reward::LootTable).
- Completion tagged spawner stack: PRESENT as new
  `Reward::TaggedStack`/`Effect::DropTagged` via `apply_components`
  (block_entity_data SpawnData + custom_name). Two measured corrections:
  the patch id must be the block-entity TYPE `minecraft:mob_spawner`, not
  the block id (run 49657965887 placed spawner spawned nothing), and the
  pin's spawner path applies the wither skeleton darkness rule, so the
  placement proof runs in a sealed dark pocket (surface light: no spawn,
  run 49662833711).
- Failure effects (explosion, 2 blaze summons): still uncarried, the
  all-definitions gap. `follow_range_boost` unapplied as ever.

### Landed and proven (hosted 49676952698, released launcher 0.2.110 direct native-build)

- Craft: result slot 200 components `gateway:"gateways:hellish_fortress"`;
  rotten_flesh 2, wither_skeleton_skull 1, gold_block 2, ender_eye 1,
  blaze_rod 3 all consumed to 0; pearl 0->1.
- Waves exact per kind with setup guards (100/200/400/400): 5/3/0/0,
  8/5/3/0, 8/8/3/0, 0/5/3/1. Healths x10: wave1 piglins/ws `[200x5]/[200x3]`,
  wave2 piglins `[220x8]`, wave3 ws `[230x8]`; wave4 (frozen against the
  brute/wither-skeleton mutual hostility): brute `[1000]` = (50+30)x1.25,
  blaze `[250x3]`, ws `[182,250,250,250,250]` (majority-exact rule: one
  took a hit before the freeze).
- Loot on every wave kill (floor deltas): 29->35, 34->46, 43->62, and
  wave4-except-brute in its exclusive window.
- Completion window (floor cleared, brute dies alone, player stepped off
  the gate — standing on drops let the player pick them up before census,
  measured): 0->112 items incl. nether_bridge signatures (diamond,
  diamond_horse_armor, flint_and_steel); spawner entry on the floor with
  `custom_name` component `{"text":"Wither Skeleton Spawner"}`; then the
  spawner leg: picked up, placed in the dark pocket, and it spawned
  exactly a wither skeleton — `withers spawned: 1 (pigs: 0, zombies: 0)`.
  That is the parsed proof the SpawnData tag survived (ctl hides the
  block_entity_data component itself).
- Same run: emerald (hay +16 stable-read), blaze, slime, enderman,
  overworldian (its completion window got the same cleared-floor +
  step-off treatment; signature items incl. gunpowder), persistence,
  fresh world — all green. SELFTEST=1 failed EXIT:1 at this slice's
  point: `hellish_fortress wave 1 spawned 8 mobs in total (the jar
  declares 8)...`.
- Ladder hosted: fmt/test/clippy green (**55 tests**: 51 baseline intact
  incl. enderman 648 + overworldian + 4 new; stale gap pins updated to
  endless/blaze); package check/fits explicit-pin/verify green.
  Fourteen hosted attempts preceded the green run, each fixing one
  measured defect or flake (completion-window races and pickup-eaten
  censuses, dimension-blind distance, spawner BE type id, spawner
  darkness rule, place reach, wave-combat health variance, NoAI freeze,
  hay stable-read) — logs kept in the evidence dir; the first green run
  (49637180275) predated the spawner-placement leg.
- Verify-then-clean: `ports/gateways/target` deleted (size in slice
  report); `.horizon` SDK cache kept; remote unreachable (No route to
  host). No screenshots (parsed legs only; no visual claim).

### Coverage (delta)

| Family | Status |
|---|---|
| hellish_fortress recipe (craft, consume exact, bound pearl) | tested (hosted) |
| absent rules = codec defaults carried verbatim | tested (unit) |
| waves 1-4 per-kind counts/setups/healths exact | tested (hosted) |
| gear-set Equipment pairs + IsImmuneToZombification on summon | carried (unit data; no equipment readout in ctl) |
| entity_loot per wave | tested (hosted) |
| completion nether_bridge x10 + tagged spawner (place → ws spawns) | tested (hosted) |
| gear drop_chance 0 | not carried (deviation stated) |
| discard/dim-change pruning distinction | blocked(no removal-reason read at pin) |
| apothic fire/arrow/life_steal/armor_shred/prot_shred | blocked(apothic_attributes:* unregistered) |
| everything 0.2.8 tested | tested — same hosted run, PASS + EXIT:0 |
| endless/blaze def, failures/explosions, lives, gateway entity/renderer, pearl tooltip/size models | not ported — unchanged gaps |

### Changelog (0.2.9)

> **0.2.9 — a sixth gateway: hellish_fortress.** Its pearl crafts from
> rotten flesh, a wither skeleton skull, gold blocks, an ender eye and
> blaze rods, and opens four waves of zombified piglins, wither skeletons
> and blazes under their wave modifiers, crowned by the named Butcher
> piglin brute in golden gear with thirty extra health and the Withered
> Rangers in chainmail with bows — every kill paying its entity loot, and
> completion paying the nether bridge table plus a wither skeleton
> spawner you can place and watch work. Proven hosted end-to-end with
> exact per-kind counts and health readbacks per wave. The five earlier
> gateways behave exactly as in 0.2.8.

### Gaps left after this slice

Endless/blaze (the last definition); failure explosions/effects and
lives; apothic attributes (unregistered at this pin); gear drop chances;
the discard/dim pruning distinction (no removal-reason read);
follow_range_boost unapplied; the gateway entity itself (portal, boss
bar, particles, sound); pearl tooltip/size models; JEI/Jade/stats.

### Next slice

**Endless blaze — gate it first.** Gap line: coverage above. First
step: inventory `endless/blaze.json` exact (its rules block vs port
Rules, its endless wave generation vs the port's fixed wave list, loot/XP/
completion, modifiers) and measure each part at 7ec3f5b; the assertion is
then its waves' exact counts under its declared conditions with
SELFTEST=1 inverting wave-1, all six earlier gateways' legs green same
run; inexpressible parts close blocked(symbol) precise with the rest
landed as deviations.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Endless blaze (2026-12-16) — 0.2.10

The seventh and last carried gateway is **`gateways:endless/blaze`**: an
endless gateway that never completes — a base wave of 3 blazes grown every
third wave (+3 blazes, +10 loot rolls, setup −10, max time −40, up to 10
stacks) and every fifth wave (+0.15 max health, up to 3 stacks). **0.2.10**,
**62,000 B**, sha256
`1b851b53eceaeb1a27c92ab2260f8e3a7eda51a4bcfd2857f2c384204e04d77b`,
byte-identical ×2. Registry main newest was 0.2.9 at the gate (ours,
`native-mod`), so 0.2.10 was unused — an Update route for the publisher.
Nothing published by this slice. Every definition in the jar is now carried.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

### Rules gate (`../_shared/evidence/gateways-endless/gate.log`)

Jar exact: type `gateways:endless`, size medium, **no rules object, no
failures, no completion rewards**; base wave setup 100 / max 800, 3 blazes,
entity_loot 10. Modifiers: `after_every_n_waves {waves:3, max:10}` with
+3 blazes, +10 loot rolls, max −40, setup −10; `{waves:5, max:3}` with
`generic.max_health` ×+0.15 (`add_multiplied_total`). Spawn algorithm
`inward_spiral`, boss event `name_plate`. Upstream semantics read at the gate
(`EndlessGatewayEntity`): applications for 1-indexed wave N are
`min(N/3,10)` and `min(N/5,3)`; each application re-adds its entities/rewards,
applies its wave modifiers to **all** spawned mobs under fresh generated ids
(repeats stack), and accumulates its time deltas from the base wave's times
(reset every wave). Recipe `NNN/#A#/BBB`: emeralds tag, blaze rods tag, a
basic/blaze-bound gate pearl (component ingredient), magma cream. Absent
rules = codec defaults = the port's `Rules::default()` verbatim. Blocked
parts precisely: spawn algorithm/boss rendering
`blocked(inward_spiral + boss_event at pin — open-field placement stands,
as for every def)`; the discard-vs-killed pruning distinction stays
`blocked(no removal-reason read at pin)`; `follow_range_boost` unapplied as
ever. No apothic modifiers in this definition.

### Landed and proven

- Runtime: `Gateway.endless: Option<Endless>` with `Gateway::wave_at(index)`
  generating the effective wave (base + per-application entities, rewards,
  modifiers, times); `can_start_next_wave` always true and `is_completed`
  never true for endless gates; restore accepts any wave index and scans
  endless rewards. Glue: wave-modifier ids now carry the list index so
  repeated +0.15 health entries stack like upstream's generated ids
  (wave 10+ correctness; single-application definitions unchanged).
- Recipe `data/gateways/recipe/endless/blaze.json` + carried tag
  `c:gems/emerald`; the centre pearl is a `neoforge:components` ingredient
  on `minecraft:custom_data {gateway: "gateways:basic/blaze"}` (the slime
  recipe's qualified-component precedent).
- Tests: **58 passed** (55 baseline intact + 3 new: generated waves exact
  at waves 1/3/5/6/10/33 incl. caps, stacked spawns 3/3/6/6/6/9 with
  never-completes, persistence at wave index 6; three stale
  "endless is a gap" pins updated to resolves).
- Hosted: **run 49704025061** on `test/github-actions-gateways`
  (`ROUTE_DECISION backend=github kind=full run=49704025061`; the router
  fell back to GH because the Circle token probe failed), released launcher
  0.2.110 direct native-build. Ladder fmt/test/clippy green (58 tests);
  package check/fits explicit-pin/verify green; e2e PASS + EXIT:0 with
  endless waves 1–6 exact — craft result component
  `gateways:endless/blaze`, ingredients consumed exact, counts 3/3/6/6/6/9,
  healths [200×3] then [230×6] at wave 5 and [230×9] at wave 6, wave-3 loot
  floor 0 → 11 blaze rods (20 rolls) — and every earlier leg green same
  run. SELFTEST=1 failed EXIT:1 at the endless wave-1 inversion:
  `FAIL: SELFTEST: endless/blaze wave 1 spawned 3 blazes (the jar declares
  3)…`. Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-49704025061/`
  and installed as this port's e2e evidence (`e2e-default.log`,
  `e2e-selftest.log`). Attempts before the green run, all kept in the
  evidence dirs: Circle pipeline 3 died on Circle's 10-minute no-output
  step timeout inside a single 362-tick wait (harness waits now chunk at
  25 ticks); GH run 49694941604 passed the default leg but its SELFTEST leg
  died early on a pre-existing spawner-pickup race (the completion spawner
  had fallen into the void; the leg now plugs the gate floor, captures the
  spawner position at census, and tolerates a missing entry); GH run
  49699383999 caught a jq typo in that new capture line. None of the three
  was a product defect in the endless code.
- Verify-then-clean: upstream clone deleted after the gate cites were
  recorded; local `ports/gateways/target` deleted (size in slice report);
  no local launcher artefacts (hosted builds only). No screenshots exported
  (parsed legs only; no visual claim).

### Coverage (delta)

| Family | Status |
|---|---|
| endless/blaze recipe (craft a basic/blaze pearl, then the endless pearl around it; ingredients consumed exact) | tested (hosted) |
| generated waves 1–6 counts/setups/stacking exact; wave-3 loot at 20 rolls | tested (hosted) |
| wave-5 first health application (23.0 readback) | tested (hosted) |
| endless never completes (unit: waves to 33, caps; in game: wave 6 spawns) | tested (unit + hosted) |
| endless persistence past fixed wave lists | tested (unit round-trip at wave index 6; in-game persistence legs ride emerald/blaze same run) |
| inward_spiral spawn positions + name_plate boss event | blocked(no inward-spiral/boss-bar surface at pin; open-field stands) |
| discard-vs-killed pruning distinction | blocked(no removal-reason read at pin) |
| everything 0.2.9 tested | tested — same hosted run, PASS + EXIT:0 |

### Changelog (0.2.10)

> **0.2.10 — a seventh gateway: endless/blaze.** Its pearl crafts from
> emeralds, blaze rods, magma cream and a basic/blaze pearl, and opens the
> gateway that never closes: waves of blazes growing every third wave
> (3, 3, 6, 6, 6, 9, …) with stacked loot, shorter setups and times, and
> health rising every fifth wave. Proven hosted end-to-end with exact
> counts and the wave-5 health readback. The six earlier gateways behave
> exactly as in 0.2.9.

### Gaps left after this slice

All seven jar definitions are carried. Remaining: failure
explosions/effects and lives (all definitions); apothic attributes
(unregistered at this pin); gear drop chances; the discard/dim pruning
distinction and follow_range_boost; the gateway entity itself (portal,
boss bar — incl. endless name_plate — particles, sound, inward-spiral
spawning); pearl tooltip/size models; JEI/Jade/stats/advancements.

### Next slice

**Failure effects (explosion + summons) for the fixed definitions.** Gap
line: coverage above (failure effects never carried for any def). First
step is the gate: inventory each def's `failures` list from the jar (e.g.
hellish: explosion strength 4 + fire + block damage, 2 blaze summons;
overworldian: blindness 400t + 2 witches) and measure the pin routes
(explosion surface, effect application, summon-at-gate) per effect kind;
the assertion is then a deliberately timed-out gate in game whose summoner
reads the failure line and whose failure summons/effects are parsed
(`ctl entities` kinds, effect readout via health/state), with SELFTEST=1
inverting the failure count, all seven gateways' legs green same run;
inexpressible effects close blocked(symbol) precise.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Failure effects (2026-12-16) — 0.2.11

Every carried definition now runs the jar's `failures` list when its gateway implodes:
a timed-out wave, the no-player grace, an out-of-leash failure or a wave mob that cannot
spawn runs the reason line and then each declared failure in order, as upstream's
`GatewayEntity.onFailure` does. **0.2.11**, **64,610 B**, sha256
`4ed3757d1a4c2cd2d5ad12d3967d87010e9a96cc421a103058516754cf9629df`, byte-identical x2.
Registry verified at the gate via gh (main newest 0.2.10, ours `native-mod`), so 0.2.11
was unused: an Update route. Nothing published.

Skills: superpowers/using-superpowers,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Rules gate (`../_shared/evidence/gateways-failures/gate.log`)

Jar `failures` inventory (`data/gateways/gateways/*.json`): emerald_grove
`explosion strength 2, fire, block_damage`; hellish_fortress `explosion 4, fire,
block_damage` + `summon 2 x minecraft:blaze`; overworldian_nights `mob_effect
blindness 400t` + `summon 2 x minecraft:witch`; basic/blaze and endless/blaze have no
`failures` key (codec default empty); basic/slime and basic/enderman declare `[]`.
The codec's `chanced`/`command` kinds are used by no carried definition (gaps).
Pin routes per kind, all PRESENT: `LevelRef::explode` (+`ExplosionSettings`,
`ExplosionInteraction`), `LivingRef::add_effect`, `ServerHost::summon` (already used by
waves). Upstream semantics read at the gate (`gate/Failure.java`,
`entity/GatewayEntity.java:346-364`): explosion centred on the gate, mob effect to every
player within `leashRange` of it, summons placed by the spawn algorithm falling back to
the gate position.

### Landed

- `src/runtime.rs`: `Failure` (`Explosion`/`MobEffect`/`Summon`), `Gateway.failures`,
  `FailureReason` (with upstream's lang texts), `Effect::Explode`/`Effect::MobEffect`,
  the failure list run in declaration order after the reason line by `failure_effects`,
  and `Gate::spawn_failed()`. Each definition carries its jar list verbatim
  (`every_definition_carries_its_jar_failures`). 63 tests (58 baseline intact + 5 new,
  among them the ordered hellish list, the no-list quiet case, the summon placement and
  the spawn-failure fallback to the gate position).
- `src/support.rs`: `Effect::Explode` -> `level.explode(...)`; `Effect::MobEffect` ->
  `effect_key` + `add_effect` on each player within the leash range; `Effect::Summon` ->
  `host.summon`; `Effect::Failed` -> the summoner message and the tracked-mob removal
  when `remove_on_failure`.
- Deviations: the blast's centre is the gate position and its source is `None` (there is
  no gateway entity to pass as upstream does); when `remove_on_failure=false` upstream
  only makes the mobs non-persistent, and the port leaves them as they are; the
  lightning bolt upstream strikes on failure is not carried (no lightning route in
  scope).

### Hosted proof (49810095690, released launcher 0.2.110 direct native-build)

Route: `ROUTE_DECISION backend=circle kind=full` (spend-Circle-first, budget 28003 of
30,000) -> Circle pipeline 5 failed in 1 s at checkout (`checkout key has zero length` /
`Permission denied (publickey)`), recorded in
`../_shared/evidence/github-actions-probes/gateways/run-be36738f-4118-4e1b-ba2c-3510248c25f7/`
-> GH override `--backend github` on the same prepared branch (291299c = exact slice
bytes). Ladder: fmt `EXIT:0`, clippy `EXIT:0`, `63 passed; 0 failed`. E2E default:
**PASS + `EXIT:0`**; SELFTEST: `EXIT:1`. Logs mirrored at
`../_shared/evidence/github-actions-probes/gateways/run-49810095690/` and installed as
`../_shared/evidence/gateways/e2e-{default,selftest}.log`.

The failure legs, parsed exact in `e2e-default.log`:

- hellish_fortress gate opened by command, wave 1 left unkilled: after its 100+600
  ticks the chat line `Wave Timer Expired`; the explosion 4 destroyed the dirt witness
  at `(0, 100, -4)` and spared the out-of-range control at `(12, 100, 0)`; exactly **2**
  blazes were summoned.
- overworldian_nights gate left unkilled: `Wave Timer Expired`; exactly **2** witches
  summoned; `ctl effects` read back `{"active":[{"amplifier":0,"duration":304,
  "id":"blindness"}]}` (the 400-tick effect, 96 ticks into it at the read).

The SELFTEST leg of the acceptance run exited 1 earlier than the inversion point, at a
pre-existing flake (`FAIL: hellish wave 3 paid no loot items from its entity_loot
rolls`). The intended inversion was proven on the same behaviour bytes in run
49803526344 (its e2e job green; its ladder failed only on one clippy lint, fixed
before the acceptance run): `FAIL: SELFTEST: overworldian failure summoned 2 witches
(the jar declares 2), and the inverted expectation said it would not`, `EXIT:1`,
installed as `../_shared/evidence/gateways/e2e-selftest-inversion.log`. The only live
SELFTEST branch in `tools/e2e.sh` is that witch count.

Harness fixes and flakes observed on the way (measured, kept in the logs):

- **Fixed:** the flaming enderman's fire-resistance leg tracked it only as the max
  health inside a 24-block census; an enderman teleports up to 32 blocks away, so
  the census lost it and read 540 (the plain max) in two runs in a row (49792136792,
  and the earlier selftest). It now tracks that entity's id over a 64-block radius
  and reads the id's health: `648 -> 648` in the acceptance run.
- **Recorded, not fixed** (pre-existing, outside this slice's code): the hellish
  wave-3 loot census can read a falling floor total (old drops despawn, the player
  standing on the gate eats new ones) - it is the acceptance run's SELFTEST flake;
  and the hellish wave-4 brute health readback flaked once to `[982]` against
  `[1000]` (a hit landed before the NoAI freeze) in run 49817913023, whose default
  leg stopped there. Both are harness races, not gateway behaviour.

### Coverage (delta)

| Family | Status |
|---|---|
| hellish_fortress failure list (explosion 4 + 2 blaze summons) | tested (witness destroyed, control spared, blazes counted) |
| overworldian_nights failure list (blindness 400t + 2 witch summons) | tested (blindness parsed, witches counted) |
| emerald_grove failure (explosion 2) | carried and unit-pinned; not driven in game (the hellish explosion is the in-game proof of the route) |
| empty failure lists (basic/blaze, basic/slime, basic/enderman, endless/blaze) | tested (unit: no extra effect after the reason) |
| SELFTEST inversion of the failure count | tested (witch inversion; see the flake note above) |
| explosion source entity / lightning on failure / non-persistent mobs when remove_on_failure=false | not carried (deviations stated above) |
| `chanced` / `command` failure kinds | not ported (no carried definition uses them) |
| everything 0.2.10 tested | tested — same hosted run, PASS + EXIT:0 |

### Changelog (0.2.11)

> **0.2.11 — failure effects.** When a gateway implodes (its wave times out, the player
> leaves for too long, a mob runs out of leash or a wave mob cannot spawn) it now runs
> the failure list its definition declares, as the original does: an explosion that
> destroys blocks around the gate, a blindness hex on nearby players, and summoned
> guards (two blazes for the fortress, two witches for the night gate). Proven hosted
> end-to-end on timed-out gates: the blast destroyed its witness block, spared the
> out-of-range control, and the summons and the blindness were counted and read back.
> All seven gateways and their earlier legs behave exactly as in 0.2.10.

### Gaps left after this slice

The lightning bolt on failure (and the gate entity as the explosion's source); the
non-persistent fallback when `remove_on_failure=false`; `chanced`/`command` failure
kinds; lives; apothic attributes (unregistered at this pin); gear drop chances; the
discard/dim pruning distinction and follow_range_boost; the gateway entity itself
(portal, boss bar, particles, sound); pearl tooltip/size models; JEI/Jade/stats/
advancements.

### Next slice

**The visible gateway: a display entity driven from the record.** Gap line: gaps item 3
("The gateway entity itself: renderer, particles, boss bar, sounds, and a visible
portal (needs a custom entity type with a tick body, or a display entity driven from the
record)"). It fits the `deep` tier already chosen: the record owns the state, and the
visual is a display entity spawned at the gate position on open and removed on
close/completion/failure. First step is the gate: measure the pin's display-entity
registration and rendering route (entity type, item/block display, scale/transform)
before writing code. Concrete in-game assertion: open an emerald_grove gate, parse
`ctl entities` for the display entity at the gate position, read-open a `--offscreen`
`ctl screenshot` showing the portal, close the gate (`/kill` the wave or let it fail)
and assert the display entity is gone; `SELFTEST=1` inverting the display-entity
presence must fail `EXIT:1` naming the observed count. If the pin cannot register a
display entity, the slice closes `blocked(<symbol>)` precise and stays on the record.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## The visible gateway (2026-12-16) — 0.2.12

Every open gateway is now visible: a `minecraft:block_display` at the gateway's centre
showing the nether-portal plane at the gateway's own size, full-bright, spawned on open
and on restore, and removed when the gateway closes (completion, failure, any finished
state). **0.2.12**, **67,267 B**, sha256
`cfe8ecf9dd29b8826fbd161bd23a976f9c76cb574f1eee8d8972d095659bb9d2`, byte-identical x2.
Registry verified at the gate via gh: main's newest is 0.2.10 (0.2.11 rides open PR
#2587), so 0.2.12 is unused — an Update route. Nothing published.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

### Gate (`../_shared/evidence/gateways-display/gate.log`)

The notes-tail Next slice (the visible gateway, gap 3) was taken as scoped. Pin surface per
part, all PRESENT at `7ec3f5b`: `EntitiesServerHost::summon` (doc names
`minecraft:item_display`), `DisplaysServerHost::display` → `DisplayRef`,
`DisplayKind::{Block,Item,Text}`, `Transformation` (public fields + `IDENTITY`),
`DisplayRef::{set_block_state,set_transformation,set_brightness,kind}` (the port's own
7ec3f5b generated host), `BlockStatesHost::block_state_id`, `level_entities_in` (its doc:
a display's zero-size box intersects when strictly inside), `EntityRef::remove`, and the
client renders block displays (`horizon-client/src/game/entities/text_displays.rs`,
`game/world/persist/display.rs`). Harness measurement: `ctl entities` lists mobs, items
and orbs only (the pin's reply builder), never displays — so the e2e reads the display
through the vanilla command surface (scoreboard count + `data get entity`), not
`ctl entities`. Manifest re-measured: 0.2.11 at the campaign pin, 64,610 B
`4ed3757d…29df`; no recut needed.

### Landed

- `src/runtime.rs`: `Size::display_scale` (the gateway's dims, one block deep);
  `the_display_fills_the_gateway_box`.
- `src/support.rs`: `Live.display` (the display's entity id), `display_nbt` (the
  `gateways_gateway` marker tag), `portal_center`, `portal_transform`,
  `ensure_display` (adopts a live display, else replaces a saved one at the gate and
  spawns a fresh one), `remove_stale_display`, `remove_display` (on close). The tick
  ensures the display while the gate lives; `open_at` spawns it on open; a restored
  gate gets its display on its first tick. Display entities persist with the world, so
  a re-opened gate replaces the saved portal instead of stacking a second one.
- Tests: **66 passed** (63 baseline intact + 3 new), clippy/fmt clean.
- Deviation: the block model is the stand-in for upstream's custom gateway renderer,
  particles, boss bar and loop sound (unchanged gaps). Cosmetic observation from the
  read-open frame: the plane renders offset from the box (the model draws from the
  entity position outward); the entity itself reads back at the exact centre
  (`Pos: [0.5d, 102.0d, -12.5d]`), so a centring translation is a follow-up.

### Hosted proof (49838011981, released launcher 0.2.110 direct native-build)

Route: the acceptance dispatch printed `ROUTE_DECISION backend=circle kind=full`
(spend-Circle-first, remaining 20272 > 25% of 30000, GH core 98%). Circle pipeline 6
failed on a harness defect: `data get entity @e[…box…]` without `limit=1` is refused
by vanilla ("Only one entity is allowed, but the provided selector allows more than
one") even when exactly one matches — the count read `gateway displays after the open: 1`
correctly, so the product was not at fault; fixed by adding `limit=1`. Circle pipeline 7
then failed on Circle's 10-minute no-output timeout inside a chunked `ctl wait`
(225/362 ticks printed, then no output for 10 min) at the overworldian wave-3 setup
guard. Both failures are recorded under
`../_shared/evidence/github-actions-probes/gateways/run-f0e4a596…` and `run-8d5ec3bf…`;
the acceptance run then used the GH backend on the same prepared branch
(`gh-slice.sh dispatch gateways --kind full --backend github`). GH run **49838011981**
on `test/github-actions-gateways` sha `7761553a`: ladder fmt/test/clippy green (66
tests), e2e default **PASS + `EXIT:0`**, inverted SELFTEST **`EXIT:1`**. Logs mirrored
at `run-49838011981/` and installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

The display legs, parsed exact in the same run:

- `/gateways open 0.5 100 -12.5 gateways:emerald_grove` → `{"ok":true}`.
- `gateway displays after the open: 1 (the record spawns 1)`.
- the display's data: `Pos: [0.5d, 102.0d, -12.5d]`, `block_state: "minecraft:nether_portal"`,
  `transformation: {… scale: [4.0f, 4.0f, 1.0f]}`, `brightness: {sky: 15, block: 15}`,
  `Tags: ["gateways_gateway"]`.
- `screenshot -> …gateway-display.png{"height":720,"ok":true,"width":1280}`; read-open:
  the purple portal plane is visible over the platform (31,795 purple-ish pixels, bbox
  x 318-639, y 7-329); verdict + sha256 `bda8ff73…8a05` recorded in
  `../_shared/evidence/gateways/shots-49838011981/verdict.txt`, PNG deleted after.
- after walking away (the 200-tick no-player grace failed the gate):
  `gateway displays after the gate failed: 0 (expected 0)` and
  `the display after the failure -> …{"chat":["No entity was found"],"ok":true}`.
- `SELFTEST=1` failed at this slice's point: `FAIL: SELFTEST: the gateway display count
  after open was 1 (the record spawns 1), and the inverted expectation said it would
  not`, `EXIT:1` (the 0.2.11 witch inversion is retired, its proof in
  `e2e-selftest-inversion.log`).

### Coverage (delta)

| Family | Status |
|---|---|
| visible gateway: block display at the gate centre on open, 1 → 0 on close | tested (hosted; count, position, block_state, scale, brightness read back) |
| screenshot of the portal | read-open (verdict + sha256 in `shots-49838011981/verdict.txt`; PNG deleted) |
| custom gateway renderer geometry, particles, boss bar, loop sound | not ported — the display block model is the stand-in |
| everything 0.2.11 tested (all seven gateways, failures, persistence) | tested — same hosted run, PASS + EXIT:0 |

### Changelog (0.2.12)

> **0.2.12 — the visible gateway.** An open gateway now draws itself: a block display
> at the gateway's centre shows the portal plane at the gateway's own size, glowing in
> the dark, and it disappears when the gateway completes or fails. It replaces a portal
> a previous session saved with the world instead of stacking a second one. Proven
> hosted end-to-end: one display counted after the open with its position, portal block
> state, scale and brightness read back, a screenshot of the rendered portal, and zero
> displays after the gate failed; the inverted SELFTEST fails on that count. The custom
> gateway renderer, particles, boss bar and sound remain gaps; all seven gateways and
> their earlier legs behave exactly as in 0.2.11.

### Gaps left after this slice

The custom gateway renderer and its geometry, particles, boss bar (incl. endless
`name_plate`), loop sound; the lightning bolt on failure and the gate entity as the
explosion's source; the non-persistent fallback when `remove_on_failure=false`;
`chanced`/`command` failure kinds; lives; apothic attributes (unregistered at this pin);
gear drop chances; the discard/dim pruning distinction and follow_range_boost; the
pearl tooltip/size models; JEI/Jade/stats/advancements. Also: a display whose gate record
is dropped at load (a corrupt save naming an unknown gate) is left in the world (only
restored gates clean theirs); centring the display model on the box is a cosmetic
follow-up.

### Next slice

**The lightning bolt on failure.** Gap line: "Gaps left after this slice" first line (the
lightning on failure, not carried in 0.2.11). It fits the `deep` tier: a server-side
effect of the record, summoned like the failure blazes. First step is the gate: read
upstream's `GatewayEntity` failure branch for the bolt's position and source and measure
the pin's route (`host.summon(dim, "minecraft:lightning_bolt", pos, nbt)` is the summon
already used for wave mobs; check whether a visual-only or damaging bolt is wanted and
what `ctl` can read back). Concrete in-game assertion: time out an emerald_grove gate
beside a hay witness and poll `execute if entity @e[type=minecraft:lightning_bolt]` in
the ticks right after the timer line (or read the ignited block back), with `SELFTEST=1`
inverting the observed bolt count failing `EXIT:1`, all seven gateways' legs green the
same run. If the pin cannot summon a bolt visibly, the slice closes
`blocked(<symbol>)` precise.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

## The failure lightning (2026-12-16) - 0.2.13

Every gateway failure now strikes lightning as upstream's `onFailure` does: a **real** bolt on
the gateway itself, then a **visual-only** bolt on every remaining wave mob that is discarded,
then the definition's failure list. **0.2.13**, **68,435 B**, sha256
`0425bb00b1affcf20e43eebe818f947b33e80c1ed580855a84ced4bbe54e2240`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`), byte-identical x2. Registry
verified at the gate via gh: `main` newest 0.2.11 and PR #2619 (`Update gateways 0.2.12`) open at
the first read, then MERGED (2026-12-16T16:33:34Z) at the re-read before the package step, so
`main` head is 0.2.12 and 0.2.13 was unused. Nothing published.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame, sha256 6e12ef3cd0c9e2c7116a2e1762bacc077ad146b40b354193744c8e62baee8d6a, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); first tried circle -> failed: e2e job "Pin facts e2e root layout env file for later steps" exited 1: E2E_HOME: unbound variable (Circle pipeline 10, workflow 1c4afeb7-c51c-42d4-8da3-3599e79a3fbf); fallback github

### Gate (`../_shared/evidence/gateways-lightning/gate.log`)

Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, clone deleted after the cites):
`GatewayEntity.onFailure` (GatewayEntity.java:346-363) is message -> `spawnLightningOn(this,
false)` -> for each remaining alive wave entity, when `rules.removeOnFailure()`:
`spawnLightningOn(e, true)` then `e.remove(DISCARDED)` (else `persistenceRequired = false`) ->
the definition's failure list -> the gateway's own removal; `spawnLightningOn` (:643-648)
creates a `LIGHTNING_BOLT` at the entity's position and `setVisualOnly(effectOnly)`.

Pin surface per part, all PRESENT at `7ec3f5b` (surface.json): `LevelRef::strike_lightning`
(handle `fn strike_lightning(self, _: &mut dyn ServerHost, _: [f64; 3], _: bool) -> bool` -
"as summoning a minecraft:lightning_bolt does ... With visual_only it only flashes and sounds
(setVisualOnly)"), `LevelRef::lightning_target` (unused here: the bolt stays where it is put,
`spawn_bolt` in the pin's `entities/lightning.rs` keeps `at`), and the `lightning_strike` hook
(no listener in this port). Measured pin semantics the witness relies on: the bolt entity lives
`life = 2` ticks and more (flashes reset it to 1, `lightning.rs:326,463-477`); real bolts place
fire at the bolt cell when a player is near and difficulty >= normal
(`bolt_fire` -> `can_spread_fire_around`, `lightning.rs:379-419,447-452`), visual ones never do.

### Landed

- `src/runtime.rs`: `Effect::Lightning { pos, visual_only }` and `Effect::LightningOnMob { id }`;
  `Gate::failure_effects` now emits `Failed(reason)`, the real gate bolt, one `LightningOnMob`
  per tracked mob when `remove_on_failure`, then the declared failure list - upstream's order.
  `Effect::Failed` is the message only; the discard moved to `LightningOnMob`.
- `src/support.rs`: `Effect::Lightning` -> `level.strike_lightning(host, pos, visual_only)`;
  `Effect::LightningOnMob` -> a visual bolt at `entity.position(host)` then
  `entity.remove(DISCARDED)`; `Effect::Failed` -> the summoner message.
- Tests: **68 passed** (66 baseline intact + 2 new: the bolt-before-failure-list order with the
  tracked mob bolts, and no mob bolts when `remove_on_failure=false`; the no-failure-list and
  failed-spawn pins updated for the bolt). TDD red first: hosted ladder run c1436490 failed
  `EXIT:101` with four `no variant named Lightning/LightningOnMob` errors.

### Hosted proof (49864884263, released launcher 0.2.110 direct native-build)

Route: `ROUTE_DECISION backend=circle kind=ladder` for the red (Circle pipeline 9, red at the
compile), then the full run routed Circle (pipeline 10) and failed in the Circle template before
the harness (`E2E_HOME: unbound variable` in the e2e job's Pin-facts step, ladder green: 68 tests)
- recorded, then `dispatch --backend github` on the same prepared branch:
`ROUTE_DECISION backend=github kind=full override=--backend (route said circle)`. GH run
**49864884263**: ladder fmt/clippy `EXIT:0`, `68 passed; 0 failed`; e2e default **PASS +
`EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the failure bolt ignited the gate cell (minecraft:fire[age=0,east=false,north=false,south=false,up=false,west=false]), and the inverted expectation said it would not`.
Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-49864884263/` and
installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

The in-game leg, parsed exact in `e2e-default.log`: a `basic/slime` gate opened by command at
`0.5 100 0.5` with the player at the gate; after its wave timer the failure line
`Wave Timer Expired` and the gate cell read back
`minecraft:fire[age=0,east=false,north=false,south=false,up=false,west=false]` - the real bolt's
fire, which only a real (non-visual) bolt places. All earlier legs were green in the same run
(the 0.2.12 display included; its SELFTEST inversion retired, its proof in the 0.2.12 evidence).

The one screenshot of the run (`gateway-display.png`, sha256 `6e12ef3c…d6a`) was read-open:
the purple nether-portal plane over the stone platform, matching the parsed display assertion;
verdict recorded in `../_shared/evidence/gateways/shots-49864884263/verdict.txt`, PNG deleted.

Two harness defects were fixed on the way (measured, not guessed):
1. **Stale failure line.** The first bolt leg matched the *previous* legs' `Wave Timer Expired`
   in the chat history and read the cell 10 ticks after the gate opened (run 49858811941 failed
   `the failure bolt left no fire at the gate: minecraft:air`). The leg now waits
   deterministically from the open tick (900 = setup 100 + max 800, plus margin) and polls the
   cell over a short window.
2. **The explosion witness admitted only air.** With the bolt's extra random draws the hellish
   explosion's own fire (fire=true) took the destroyed witness block's cell, so
   `= minecraft:air` failed on a destroyed block (run 49853113611). The assertion now accepts
   air or fire - destroyed is the claim - and the out-of-range control stays dirt.

### Coverage (delta)

| Family | Status |
|---|---|
| real gate bolt on every failure (fire witness read in game) | tested (hosted) |
| visual-only bolt per discarded wave mob, only when `remove_on_failure` | tested (unit: order, ids, absence) |
| effect order: reason -> gate bolt -> mob bolts -> failure list | tested (unit) |
| SELFTEST inversion of the bolt witness | tested (hosted, `EXIT:1` naming the fire) |
| bolt as a source entity for the explosion / lightning on `remove_on_failure=false` | not carried (unchanged deviations) |
| everything 0.2.12 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.13)

> **0.2.13 - the failure lightning.** When a gateway implodes it is now struck by lightning as
> the original does: a real bolt on the gateway, and a harmless visual flash on each wave mob
> it discards. The real bolt's fire at the gate is the in-game proof, and the inverted
> SELFTEST fails on it. All seven gateways and their earlier legs behave exactly as in 0.2.12.

### Gaps left after this slice

The lightning is now carried; still open: the gate entity as the explosion's source; the
non-persistent fallback when `remove_on_failure=false`; `chanced`/`command` failure kinds;
lives; apothic attributes (unregistered at this pin); gear drop chances; the discard/dim
pruning distinction and `follow_range_boost`; the custom gateway renderer geometry, particles,
boss bar and loop sound; the pearl tooltip/size models; JEI/Jade/stats/advancements.

### Next slice

**`follow_range_boost`: apply the rules' follow-range modifier to wave mobs.** Gap line:
"`follow_range_boost`" (unapplied since emerald_grove; rules default 32, every definition
carries it). It fits the `deep` tier and is now expressible: the pin's attribute route already
ships (wave modifiers use `LivingRef::add_attribute_modifier`), and the value is the same for
every spawn. Concrete in-game assertion: spawn a wave mob and parse
`data get entity @e[type=...,limit=1] attributes` for a `minecraft:follow_range` modifier with
the rules' amount on the mob, while a `/summon`ed vanilla control has none; `SELFTEST=1`
inverting the modifier count must fail `EXIT:1`, all seven gateways' legs green the same run.

## Follow-range boost (2026-12-16) - 0.2.14

Every wave mob now carries the rules' follow-range boost, exactly as upstream's
`Wave.spawnWaveEntity` applies it. **0.2.14**, **69,187 B**, sha256
`bfa8b0eb46cb2728371ee40798cebb106e70a3e57417623dba4d13fde5fbaeab`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`), byte-identical x2. Registry
verified at the gate via gh: `main` head 0.2.12 and PR #2647 (`Update gateways 0.2.13`) OPEN, so
0.2.14 was unused. Nothing published.

Skills: superpowers/using-superpowers,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame, sha256 e271b87ddd8e1434cc58adb4d78ace446c5b31eb8c7a86f703e70d465c7ca56b, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-followrange/gate.log`)

- Scoped goal: the notes-tail `### Next slice`, quoted verbatim in the brief (not pin-gated).
- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`, `LIC_EXIT:0`;
  `dispatch-gate.py gateways` -> `gateways: registry -> OURS on main (status=ported): publish an
  Update, never an Add`, `DISP_EXIT:0`. `precheck-mod.py` exits 3 (already ported; "continue it,
  do not scaffold anew").
- Manifest and delivered package re-measured: 0.2.13, pin 7ec3f5b + e59da90, 68,435 B
  `0425bb00…2240` -> already at the pin, **no recut**.
- Merge state: `main` head 0.2.12; PR #2647 (`Update gateways 0.2.13`) OPEN, `mergedAt` null;
  0.2.14 unused in main and open PRs. No PR touched by this job.
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, clone deleted after the cites):
  `GateRules.java:33` documents the boost, `:55` is the codec default
  `optionalFieldOf("follow_range_boost", 32D)`, and `Wave.java:148-153` is
  `if (rules.followRangeBoost() > 0)` -> `attr.addPermanentModifier(new
  AttributeModifier(Gateways.loc("follow_range_boost"), rules.followRangeBoost(),
  Operation.ADD_VALUE))` on `Attributes.FOLLOW_RANGE` for every spawned wave entity.
- Pin surface per part, all PRESENT: `LivingRef::add_attribute_modifier(host, attribute,
  modifier, ModifierLifetime::Permanent)` (already the wave-modifier route), the
  `minecraft:follow_range` attribute (a modeled mob attribute, base 35 on the zombie), and the
  saved `attributes` list (`entity_nbt/saved_attributes.rs` reads `id`/`modifiers` with
  `amount`/`operation` `add_value`).

### Landed

- `src/runtime.rs`: `Rules.follow_range_boost` (default `32.0`, documented from the codec) and
  `Rules::follow_range_modifier() -> Option<AttrMod>` - `Some(add_value on
  minecraft:follow_range)` only when the boost is positive, `None` at 0 or below (upstream's
  guard). No definition needed an override: every carrier is `Rules::default()` or spreads it.
- `src/support.rs`: `attribute_operation` (the operation mapping, now shared) and
  `apply_follow_range` - one permanent modifier under upstream's own id
  `gateways:follow_range_boost`; called on every `Effect::Spawn`, after the wave and
  per-entity modifiers and before the effects (upstream's order in `spawnWaveEntity`).
- `tools/e2e.sh`: a follow-range leg after wave 1's count: parse the wave zombie's
  `data get entity … attributes`, assert the `gateways:follow_range_boost` modifier count is 1
  with `amount: 32.0d` and `add_value`; `/summon` a tagged vanilla zombie control and assert it
  carries no such modifier. The one live `SELFTEST=1` inversion moved here (the 0.2.13 bolt
  inversion retired; its `EXIT:1` stays in its evidence log).
- `horizon-mod.toml`/`Cargo.toml`: version 0.2.14.

### Evidence

- Tests: 68 baseline intact -> **70 passed** (+2), clippy `-D warnings` clean, fmt clean.
  TDD red first, hosted: run **49877852690** at head `07d97ca` (the branch's `runtime.rs` blob
  `7f3f3edc…` equals the local red file) failed its ladder `EXIT:101`:
  `error[E0609]: no field follow_range_boost on type runtime::Rules --> src/runtime.rs:4118:37`.
- Package: `cargo horizon-mod build` x2, byte-identical: **69,187 B**, sha256
  `bfa8b0eb…aeab`, delivered at `ports/gateways/gateways.hmod`. `check`: `gateways 0.2.14
  (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, exit 0; `fits --build
  7ec3f5b46c…`: `7ec3f5b made for`, exit 0; `verify-sdk-package.py gateways`: 1/1 verified.
- Hosted acceptance: **run 49901506816** (`ROUTE_DECISION backend=github kind=full`): ladder
  fmt/clippy `EXIT:0`, `70 passed; 0 failed`; e2e default **PASS + `EXIT:0`**; inverted SELFTEST
  **`EXIT:1`**: `FAIL: SELFTEST: the wave mob carried 1 follow_range_boost modifier, and the
  inverted expectation said it would not`. All seven gateways' legs are in the same PASS line.
- In game, parsed exact: the wave zombie's attributes read
  `{id: "minecraft:follow_range", modifiers: [{amount: 32.0d, id:
  "gateways:follow_range_boost", operation: "add_value"}], base: 35.0d}` and the control
  `/summon`ed zombie reads only `{id: "minecraft:movement_speed", base: 0.23000000417232513d}` -
  the boost is the wave's, not a global rule. The one earlier full run (49890310893) failed on
  this leg's own grep (the ctl reply is JSON-escaped: `operation: \"add_value\"`); the match is
  now the bare token.
- Screenshot: `gateway-display.png` sha256 `e271b87d…a56b` read-open (the purple nether-portal
  plane at the gateway's place and scale over the platform, matching the parsed display data),
  verdict in `../_shared/evidence/gateways/shots-49901506816/verdict.txt`, PNG deleted.

### Coverage (delta)

| Family | Status |
|---|---|
| the rules' follow-range boost on every wave mob | tested (in game: 1 modifier, `amount: 32.0d`, `add_value`, on `minecraft:follow_range` base 35.0d) |
| the vanilla control without it | tested (differential: a summoned zombie has no such modifier) |
| no modifier when the rules value is <= 0 | tested (unit) |
| every carried definition declares the codec default 32 | tested (unit, all seven ids) |
| SELFTEST inversion of the modifier count | tested (hosted, `EXIT:1` naming the count) |
| everything 0.2.13 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.14)

> **0.2.14 - the follow-range boost.** Wave mobs now get the rules' follow-range bonus the way
> the original gives it: a permanent `gateways:follow_range_boost` add_value modifier (32 by
> default) on their `minecraft:follow_range`, applied at spawn and proven in game on a wave
> zombie, absent on a summoned vanilla control, with the inverted SELFTEST failing on the
> count. All seven gateways and their earlier legs behave exactly as in 0.2.13.

### Gaps left after this slice

Unchanged: the gate entity as the explosion's source; the non-persistent fallback when
`remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic attributes
(unregistered at this pin); gear drop chances; the discard/dim pruning distinction; the custom
gateway renderer geometry, particles (no particle route at this pin), boss bar and loop sound;
the pearl tooltip/size models; JEI/Jade/stats/advancements.

### Next slice

**The gateway's boss bar.** Gap line: "the custom gateway renderer geometry, particles, boss
bar and loop sound" (gap 3 of the original list; the display has landed, the boss bar has not).
It fits `deep` and is expressible: the pin ships a `BossBarRef` handle plus the vanilla
`/bossbar` command surface, so the record can create one bar on open, update its wave progress,
and remove it on close, all readable back through ctl. Concrete in-game assertion: open a
gateway and parse `/bossbar list` for the `gateways:gateway` bar, `/bossbar get
gateways:gateway value` and `max` before and after wave 1 completes (progress moves), and the
same list after the gate fails (the bar is gone); `SELFTEST=1` inverting the bar count must fail
`EXIT:1`, all seven gateways green the same run. First step is the gate: measure the pin's
server-side boss-bar create/update/remove API and the exact `/bossbar` reply shape.

## The boss bar (2026-12-17) - 0.2.15

Every open gateway now shows a custom boss bar - `gateways:gateway` - created on open, its
wave progress updated each tick, and removed when the last gateway closes or the world does.
**0.2.15**, **71,514 B**, sha256
`5f0445c65b79a89ca1782d4f62ef42d9c6becf68b89266b33a9971507f708262`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`), byte-identical x2. Registry
verified at the gate via gh: `main` head 0.2.12 and PR #2647 (`Update gateways 0.2.14`) OPEN, so
0.2.15 was unused. Nothing published.

Skills: superpowers/using-superpowers,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame, sha256 900ee0b3b8893ac545d31ee8cd4aef8db929919c4cf244cc49ebf5bd885a8dda, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-bossbar/gate.log`)

- Scoped goal: the notes-tail `### Next slice`, quoted verbatim in the brief (not pin-gated).
- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`, `LIC_EXIT:0`;
  `dispatch-gate.py gateways` -> `gateways: registry -> OURS on main (status=ported): publish an
  Update, never an Add`, `DISP_EXIT:0`. `precheck-mod.py` exits 3 (already ported; continue it).
- Manifest and delivered package re-measured: 0.2.14, pin 7ec3f5b + e59da90, 69,187 B
  `bfa8b0eb…aeab` -> already at the pin, **no recut**.
- Merge state: `main` head 0.2.12; PR #2647 (`Update gateways 0.2.14`) OPEN, `mergedAt` null,
  carrying 0.2.13 and 0.2.14; 0.2.15 unused in main and open PRs. No PR touched by this job.
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, clone deleted after the cites):
  `GatewayEntity.createBossEvent` makes one `ServerBossEvent` per gateway (blue, PROGRESS
  overlay, UUID-keyed, the world-fog flag from `BossEventSettings`, default fog true),
  `startSeenByPlayer`/`stopSeenByPlayer` add/remove its viewers, and the progress is drawn by
  `GatewayRenderer.extractBossBarState` (top bar = wave progress over the wave count with the
  remaining enemies, bottom = wave timer). `BossEventSettings.Mode` can pick a NAME_PLATE
  instead, and `endless/blaze.json` declares exactly that.
- Pin surface per part, all PRESENT at `7ec3f5b`: `ServerHost::{boss_bar, boss_bars,
  create_boss_bar}` (`create_boss_bar` is `/bossbar add`, "a new bar, visible, white,
  progress, at 0 of 100, with nobody added"), `BossBarRef`'s reads and writes (`value`, `max`,
  `name`, `color`, `overlay`, `visible`, `add_player`, `remove_player`, `remove`), and the
  vanilla `/bossbar` command surface (`list`, `get <id> value|max|visible|players`). Measured in
  the pin's source: the bars load once per world (server tick and world open), so a
  mod-created bar is not clobbered when the command runs, and they save on autosave. The ctl
  `command` reply is the plain rendered chat line, so `/bossbar list` shows the bar's **name**,
  never its id (that is an insertion) - hence the name carries `gateways:gateway`.

### Landed

- `src/runtime.rs`: `BossBarView { value, max }` and `Gate::boss_bar()` - the waves finished out
  of the waves the gateway runs (0/4 at open, 1/4 after wave 1), an endless gateway keeping one
  wave of headroom (wave N reads N of N+1), and `None` once the gateway is finished.
- `src/support.rs`: `BOSS_BAR` (`gateways:gateway`), `boss_bar_name`, `ensure_boss_bar` (create
  the bar or adopt the one a reload saved, set name/value/max, blue with the progress overlay,
  visible, and every online player of the level a viewer) and `remove_boss_bar`; called on open
  and on every tick of a live gate, removed when the last gate closes and on world close, with a
  stale saved bar swept on the first tick of a world that restored no gateway.
- `tools/e2e.sh`: the bar legs - after the first open: the list names `gateways:gateway`, value
  0, max 4; after that gate fails: the list has no bar; after wave 1 of the pearl gate
  completes: value 0 -> 1. The one live `SELFTEST=1` inversion moved here from the
  follow-range witness (its proof stays in the 0.2.14 evidence).
- `horizon-mod.toml`/`Cargo.toml`: version 0.2.15.
- Deviation: upstream has one boss event per gateway entity; the port keeps one **shared**
  custom boss event (a custom boss event is keyed by id), updated by the ticking gate, and an
  endless gateway shows a bar where the jar declares a NAME_PLATE. The per-wave enemy fraction
  and the timer bar are not carried (waves completed only).

### Evidence

- Tests: 70 baseline intact -> **76 passed** (+5 runtime, +1 glue), clippy `-D warnings` clean,
  fmt clean. TDD red first, hosted: run **49917715154** at `7a2bfc9` failed its ladder
  `EXIT:101`: `E0422 cannot find struct BossBarView` (x4), `E0599 no method named boss_bar
  found for struct runtime::Gate` (x6).
- Hosted acceptance: **run 49924886289** (`ROUTE_DECISION backend=github kind=full`, GH core
  94%): ladder fmt `EXIT:0`, clippy `EXIT:0`, `76 passed; 0 failed`; e2e default **PASS +
  `EXIT:0`**; inverted SELFTEST **`EXIT:1`**: `FAIL: SELFTEST: the gateway boss bar count after
  open was 1 (the record creates 1), and the inverted expectation said it would not`. Logs
  mirrored at `../_shared/evidence/github-actions-probes/gateways/run-49924886289/`.
- In game, parsed exact: `/bossbar list` -> `There are 1 custom bossbar(s) active: [Gateways:
  gateways:emerald_grove [gateways:gateway]]`; `bossbar get gateways:gateway value` -> `Custom
  bossbar [Gateways: gateways:emerald_grove [gateways:gateway]] has a value of 0`; max -> `… has
  a maximum of 4`; after the gate failed -> `There are no custom bossbars active`; after wave 1
  -> `… has a value of 1`.
- Screenshot: `gateway-display.png` sha256 `900ee0b3…8dda` read-open (the purple portal plane
  over the platform at the gateway's place and scale, matching the parsed display data),
  verdict recorded in the gate log, PNG deleted.

### Coverage (delta)

| Family | Status |
|---|---|
| the shared `gateways:gateway` bar created on open, value/max from the record | tested (hosted: the list names it, 0 of 4) |
| the bar moves when wave 1 completes | tested (hosted: 0 -> 1) |
| the bar is removed when the gateway fails/closes | tested (hosted: the list is empty after the failure) |
| a saved bar is adopted, not stacked, after a reload | tested (same id; the persistence leg green in the same run) |
| an endless gateway keeps one wave of headroom | tested (unit) |
| the per-wave enemy fraction, the wave-timer bar, the endless NAME_PLATE mode | not carried (deviation stated above) |
| everything 0.2.14 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.15)

> **0.2.15 - the boss bar.** An open gateway now shows a boss bar named for it: blue,
> filling with the waves you clear, created when it opens (or adopted from the save), and
> gone when the gateway closes or the world does. Proven hosted through the vanilla
> `/bossbar` surface: it lists the bar at 0 of 4 on open, reads 1 after wave 1, and lists
> nothing once the gateway fails - and the inverted SELFTEST fails on that count. All seven
> gateways and their earlier legs behave exactly as in 0.2.14.

### Gaps left after this slice

The custom gateway renderer geometry, particles (no particle route at this pin), the boss
bar's per-wave enemy fraction and timer bar, the endless NAME_PLATE mode and the loop sound;
the gate entity as the explosion's source; the non-persistent fallback when
`remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic attributes
(unregistered at this pin); gear drop chances; the discard/dim pruning distinction; the pearl
tooltip/size models; JEI/Jade/stats/advancements; centring the display model.

### Next slice

**The endless gateway's name plate (its jar's `boss_event` NAME_PLATE mode).** Gap line:
"the boss bar (incl. endless `name_plate`)" in the 0.2.12 gaps. It fits `deep` and is the other
half of this slice's boss-event surface: `endless/blaze.json` declares
`boss_event: {mode: name_plate}`, which upstream draws as a name above the gate instead of a
bar. First step is the gate: measure the pin's text-display route (`DisplayKind::Text`,
`summon` NBT text, `DisplayRef`'s setters) and upstream's name-plate drawing. Concrete in-game
assertion: open `gateways:endless/blaze`, parse `data get entity @e[type=minecraft:text_display,
limit=1]` for the gateway's name at the gate centre while `/bossbar list` holds no bar for it
(the mode chooses one, not both), and assert the text display is gone after the gate closes;
`SELFTEST=1` inverting the name-plate count must fail `EXIT:1`, all seven gateways green the
same run.

## The endless name plate (2026-12-17) - 0.2.16

The NAME_PLATE boss event is carried: the endless blaze gateway now draws a name above the
gate instead of a boss bar, as upstream does. `endless/blaze.json` declares
`boss_event {mode: name_plate, fog: false}`; upstream's `createBossEvent` returns null for it
and its renderer draws an in-world plate titled with the gateway's custom name. **0.2.16**,
**73,769 B**, sha256
`05b9084f710508c86bd2cf63f06763d11c6c9bac236acaacb349baf33b632d0b`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`), byte-identical x2. Registry
verified at the gate via gh: `main` head 0.2.12 and PR #2647 (`Update gateways 0.2.15`) OPEN,
`mergedAt: null`, carrying 0.2.13-0.2.15, so 0.2.16 was unused. Nothing published.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame, sha256 aaa0b2f603dd31fd88c45eb13b4021b2975c563076491187b9d260b09a454d94, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-nameplate/gate.log`)

- Scoped goal: the notes-tail `### Next slice` (the endless name plate), quoted verbatim in
  the brief (not pin-gated).
- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`, `LIC_EXIT:0`;
  `dispatch-gate.py gateways` -> `gateways: registry -> OURS on main (status=ported): publish
  an Update, never an Add`, `DISP_EXIT:0`. `precheck-mod.py` exits 3 (already ported;
  continue it, do not scaffold anew).
- Manifest and delivered package re-measured: 0.2.15, pin 7ec3f5b + e59da90, 71,514 B
  `5f0445c6…8262` -> already at the pin, **no recut**.
- Merge state: `main` head 0.2.12; PR #2647 (`Update gateways 0.2.15`) OPEN, `mergedAt` null,
  head `submit/gateways-0.2.13`; no other open gateways PR; 0.2.16 unused in main and open
  PRs. No PR touched by this job.
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, clone under
  `../_shared/upstream/gateways`, deleted after the cites):
  `gate/BossEventSettings.java:23-35` (record mode+fog, `DEFAULT = (BOSS_BAR, true)`,
  `drawAsName()`/`drawAsBar()`, `Mode {BOSS_BAR, NAME_PLATE}`);
  `entity/GatewayEntity.java:106` (`setCustomName(Component.translatable(id.replace(':', '.')))`),
  `:382-390` (`createBossEvent` builds a `ServerBossEvent` only when `drawAsBar`, else null);
  `client/GatewayRenderer.java:79` (`drawAsName`), `:209` (the plate is drawn only then),
  `:232-270` (title gold, underlined for endless, plus status lines and two progress bars).
- Pin surface per part, all PRESENT at `7ec3f5b`: `DisplayKind::Text`
  (`entity/types.rs:783-808`, entity type `minecraft:text_display`), `DisplayRef::set_text`
  (+`set_billboard`, `set_alignment`, `set_see_through`, `set_background`),
  `DisplaysServerHost::display`, `EntitiesServerHost::summon` (already used),
  `minecraft:text_display` residency (`entity_residency.rs:110`), `Text::translate`
  (`text/mod.rs:224`) and the carried lang key `gateways.endless/blaze` =
  "Endless Blaze Gateway" (`en_us.json:101`). No blocked symbol.

### Landed

- `src/runtime.rs`: `BossEventMode {Bar, NamePlate}` (default `Bar`), `Gateway.boss_event`,
  carried as `NamePlate` on `endless_blaze()` only (the jar's declaration) and `Bar` on the
  other six (the codec default). `Gate::boss_bar()` answers `None` for a name-plate gate (the
  mode chooses one, not both), and `Gate::name_plate()` answers the definition id as a
  translation key (`id.replace(':', '.')`) while the gate is open.
- `src/support.rs`: `NAME_PLATE_KIND` (`minecraft:text_display`), `NAME_PLATE_TAG`,
  `Live.name_plate`, `name_plate_nbt`, `name_plate_pos` (one block above the box, upstream's
  `bbHeight + 1`), `name_plate_text` (`Text::translate`), `ensure_name_plate` (adopts a live
  plate, replaces a saved one at the gate, summons a fresh one and sets its text, centred
  billboard/alignment, see-through, no background), `remove_stale_name_plate`,
  `remove_name_plate` (on close). Called on open, on every tick of a live gate, and in the
  close sweep beside the portal display.
- Tests: 76 baseline intact -> **81 passed** (+4 runtime: only endless declares the plate, a
  name-plate gate has no bar, a bar gate has no plate, a finished one shows none, plus the
  general endless-bar headroom rule on a flipped mode; +1 glue: the plate's text key,
  position and marker tag), clippy `-D warnings` clean, fmt clean.
- Deviations: upstream's plate also draws the wave status line and two progress bars; the
  port carries the title only. The shared-bar model (one custom boss event for every
  gateway) is unchanged; a name-plate gate contributes no bar.

### Hosted proof (49952452977, released launcher 0.2.110 direct native-build)

Route: `ROUTE_DECISION backend=github kind=full` (GH core 99%; pipeline order GitHub ->
Cloudflare -> CircleCI). Ladder: fmt `EXIT:0`, clippy `EXIT:0`, `81 passed; 0 failed`. E2E
default: **PASS + `EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the endless gateway name plate count after open was 1 (the record spawns 1), and the inverted expectation said it would not`.
Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-49952452977/` and
installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

TDD red first, hosted: run **49943899232** at `8a03db9` failed its ladder `EXIT:101` with
`E0599 no method named name_plate found for struct runtime::Gate` (x4),
`E0609 no field boss_event on type Gateway` (x2) and
`E0433 cannot find type BossEventMode in this scope` (x3). (One earlier run,
49937132567, was red on a rustfmt miss in the new tests; formatted, then re-dispatched.)

The in-game legs, parsed exact in `e2e-default.log`:

- `/gateways open 0.5 100 -12.5 gateways:endless/blaze` -> `{"ok":true}`.
- `endless name plates after the open: 1 (the record spawns 1)`.
- the plate's data: `text: {translate: "gateways.endless/blaze"}`,
  `Pos: [0.5d, 105.0d, -12.5d]`, `Tags: ["gateways_name_plate"]`, `billboard: "center"`,
  `alignment: "center"`, `see_through: 1b`, `background: 0`.
- `/bossbar list with the name-plate gateway open -> There are no custom bossbars active`
  (the mode chooses one, not both; the six bar definitions keep their 0.2.15 bar legs as the
  differential in the same run).
- after walking away (the no-player grace fails the gate):
  `endless name plates after the gate failed: 0 (expected 0)` and
  `the name plate after the failure -> …{"chat":["No entity was found"],"ok":true}`.
- `SELFTEST=1` failed at this slice's point (the 0.2.15 bar inversion retired; its proof in
  the 0.2.15 evidence).

Screenshot: `gateway-display.png` sha256 `aaa0b2f6…4d94` read-open (the purple nether-portal
plane over the platform, matching the parsed display data), verdict in
`../_shared/evidence/gateways/shots-49952452977/verdict.txt`, PNG deleted.

### Coverage (delta)

| Family | Status |
|---|---|
| endless name plate: one text display above the gate, titled `gateways.endless/blaze`, no boss bar | tested (hosted: count, text, position, billboard/alignment read back) |
| the plate is removed when the gate closes | tested (hosted: count 0, `No entity was found`) |
| bar gateways keep their bar and create no plate | tested (unit; in game the 0.2.15 bar legs green the same run) |
| SELFTEST inversion of the plate count | tested (hosted, `EXIT:1` naming the count) |
| the plate's status lines and progress bars | not carried (title only; deviation stated) |
| everything 0.2.15 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.16)

> **0.2.16 - the endless name plate.** The endless blaze gateway now shows its name above the
> gate instead of a boss bar, as the original draws its NAME_PLATE boss event: a text display
> at the gateway's top, titled with the gateway's name, carried from its definition and
> proven hosted - one plate on open, no custom boss bar while it is open, and the plate gone
> when the gate fails - with the inverted SELFTEST failing on the count. The plate's status
> lines and progress bars remain gaps; all seven gateways and their earlier legs behave
> exactly as in 0.2.15.

### Gaps left after this slice

The plate's wave status line and its two progress bars; the boss bar's per-wave enemy
fraction and timer line; the custom gateway renderer geometry, particles (no particle route
at this pin) and loop sound; the gate entity as the explosion's source; the non-persistent
fallback when `remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic
attributes (unregistered at this pin); gear drop chances; the discard/dim pruning distinction;
the pearl tooltip/size models; JEI/Jade/stats/advancements; centring the display model.

### Next slice

**The boss bar's per-wave enemy fraction and timer line.** Gap line: the 0.2.15 coverage row
"the per-wave enemy fraction, the wave-timer bar" (kept in this slice's gaps). It fits `deep`:
the record already knows the wave's living/total enemies and its timer, and `BossBarRef::set_name`
can carry both each tick (upstream's `extractBossBarState` puts the wave fraction on the top bar
and the timer on the bottom). Concrete in-game assertion: open a gateway, read
`/bossbar get gateways:gateway value` and the bar's name at open and after killing part of wave
1 - the value moves by the killed fraction and the name carries the remaining-enemy count and
the ticking timer (two reads differ) - while a done gate's bar is gone; `SELFTEST=1` inverting
the parsed enemy count must fail `EXIT:1`, all seven gateways green the same run.

## The boss bar's wave fraction and status line (2026-12-17) - 0.2.17

The shared boss bar now shows the wave being fought: its numeric is that wave's enemy
fraction (killed of spawned) and its name carries the wave counter, the ticking timer
and the enemies left, as upstream's HUD bar draws them. **0.2.17**, **75,013 B**, sha256
`ea208b670a8589517796f194b1d18fbdc7e04c78d50c5903773d469dca54b098`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`), byte-identical x2.
Registry verified at the gate via gh: `main` head 0.2.12 and PR #2647
(`Update gateways 0.2.16`) OPEN, `mergedAt: null`, carrying 0.2.13-0.2.16, so 0.2.17 was
unused. Nothing published.

Skills: superpowers/using-superpowers,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame, sha256 852b2b4a6fad35b76a72220aaf96f0093696b0137ecfd3cd1457ffc6e12b90e0, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-0.2.17/gate.log`)

- Scoped goal: the notes-tail `### Next slice` of 0.2.16 (the boss bar's per-wave enemy
  fraction and timer line), re-derived at the gate. The brief on disk
  (`var/migration/brief-slice-gateways-topup.md`) still describes the 0.2.16 name-plate
  slice; the notes tail governs (AGENTS.md: slice N+1 starts from the port's own gap
  list), and the name plate was not redone.
- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`, `LIC_EXIT:0`;
  `dispatch-gate.py gateways` -> `gateways: registry -> OURS on main (status=ported): publish an
  Update, never an Add`, `DISP_EXIT:0`. `precheck-mod.py` exits 3 (already ported; continue it).
- Manifest and delivered package re-measured: 0.2.16, pin 7ec3f5b + e59da90, 73,769 B
  `05b9084f…2d0b` -> already at the pin, **no recut**.
- Merge state: `main` head 0.2.12; PR #2647 (`Update gateways 0.2.16`) OPEN, `mergedAt` null,
  head `submit/gateways-0.2.13`; 0.2.17 unused in main and open PRs. No PR touched by this job.
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, clone under
  `../_shared/upstream/gateways`, deleted after the cites):
  `entity/GatewayEntity.java:382-390` (the bar's `ServerBossEvent` is named
  `"GATEWAY_ID" + entity id`, blue, PROGRESS overlay, world fog per settings; no progress is
  written to it), `client/GatewaysClient.java:74-86` (`bossRenderPre` cancels that vanilla
  HUD bar and re-draws it through the definition),
  `client/NormalGateClient.java:128-196` (top bar = wave progress including the killed
  fraction of the wave, bottom bar = timer, gold title, status line
  `boss.gateways.wave|done|starting`), `client/EndlessGateClient.java:168-240` (top bar =
  remaining enemies or setup, bottom = timer, `endless.top|bot|incoming`),
  `client/GatewayRenderer.java:88-152` (`extractBossBarState`, the same state for the name
  plate), `assets/gateways/lang/en_us.json:45-50` (the lines; `endless.top` declares `%d`
  for a duration string - an upstream format defect the port avoids by rendering text,
  unreachable in the carried set since endless/blaze draws a plate).
- Pin surface per part, all PRESENT at `7ec3f5b` and already used by 0.2.15:
  `BossBarRef::{set_name,set_value,set_max,set_color,set_overlay,set_visible,add_player,
  remove_player,remove}` and the vanilla `/bossbar` command (`list` renders the name;
  `get <id> value|max|visible|players` does not - measured). No new API, no blocked symbol.

### Landed

- `src/runtime.rs`: `BossBarView` gains `status: String` and drops `Copy`; its `value`/`max`
  are the current wave's killed/total enemies (0 at a wave's start, the total once it is
  cleared). `format_ticks` renders a tick count (`10.0s`, `1m 3.3s`), `Gate::stage_ticks_left`
  the stage's remaining ticks (wave timer while fighting, setup time while waiting) and
  `Gate::boss_status` the jar's line: `Wave: w/n | Time: t | Enemies: e` when fighting,
  `Wave w starting in t` while setting up, `Gate Completed!` after the last wave; an endless
  gateway says `Wave: w/∞ | Time Remaining: t | Enemies: e/t` and, in setup,
  `Wave w starting in t | Enemies Incoming: t`.
- `src/support.rs`: `boss_bar_name(gateway, status)` appends the status to the shown name
  (the list reply renders the name only, so it is the only readback).
- `tools/e2e.sh`: the bar legs now read the status back: at the first open the name carries
  `Wave 1 starting in` and two reads ten ticks apart differ; at wave 1 the numeric is 0/5
  with `Enemies: 5`; two of the wave die (`kill @e[type=minecraft:zombie,limit=2]`,
  `Killed 2 entities`), the numeric reads 2/5 and `Enemies: 3` equals the world's own zombie
  count (the differential); the bar then advances to `Wave 2 starting in` with 0/5 as
  wave 2's setup begins. The one live `SELFTEST=1` inversion moved here (the 0.2.16
  name-plate inversion retired; its `EXIT:1` stays in that evidence).
- `horizon-mod.toml`/`Cargo.toml`: version 0.2.17 (and the stale description line "no boss
  bar" dropped from the manifest).
- Deviations: upstream draws a wave-aggregate top bar and a separate timer bottom bar; the
  port's single bar carries the wave's enemy fraction and the timer travels in the name. A
  killed wave mob stays counted until its entity is removed (upstream drops it at health 0),
  so the fraction follows the ~20-tick death animation; the endless numeric fills with
  kills where upstream empties with the remaining count; the endless bottom line's
  modifier count is not carried. The shared-bar model (one custom bar for every gateway)
  is unchanged from 0.2.15.

### Hosted proof (49986063901, released launcher 0.2.110 direct native-build)

Route: `ROUTE_DECISION backend=github kind=full` (GH core 96%; pipeline order GitHub ->
Cloudflare -> CircleCI). Ladder: fmt `EXIT:0`, clippy `EXIT:0`, `84 passed; 0 failed`. E2E
default: **PASS + `EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the gateway boss bar enemy count after a partial wave was 3 (five spawned, two died), and the inverted expectation said it would not (selftest, must fail)`.
Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-49986063901/` and
installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

TDD red first, hosted: run **49965744669** at `793d766` failed its ladder `EXIT:101` with
25 errors: `E0560 struct runtime::BossBarView has no field named status`,
`E0609 no field status on type runtime::BossBarView` (x11),
`E0425 cannot find function format_ticks in this scope` (x5), plus the `E0061` for the
two-argument `boss_bar_name`. (That run's e2e job ran the pre-edit e2e script; it is not
product evidence.)

The in-game legs, parsed exact in `e2e-default.log`:

- first open (`/gateways open 0.5 100 -12.5 gateways:emerald_grove`): the bar's name read
  `Wave 1 starting in` and its timer `9.5s -> 8.9s` ten ticks apart (two reads differ).
- wave 1 of the pearl gate: `/bossbar list` -> `There are 1 custom bossbar(s) active:
  [Gateways: gateways:emerald_grove [gateways:gateway] Wave: 1/4 | Time: 43.5s |
  Enemies: 5]`; `bossbar get gateways:gateway value` -> `… has a value of 0`, max ->
  `… has a maximum of 5`; the timer `43.5s -> 42.8s`.
- two of the five die: `kill @e[type=minecraft:zombie,limit=2]` -> `Killed 2 entities`,
  `zombies after killing two: 3`, the bar `Wave: 1/4 | Time: 41.4s | Enemies: 3` and
  `bossbar get … value` -> `… has a value of 2` (the bar's enemy line equals the world's
  own count - the differential).
- after the rest die: `Wave 2 starting in 8.8s`, value 0, max 5.
- `SELFTEST=1` failed at this slice's point (the 0.2.16 name-plate inversion retired).

Screenshot: `gateway-display.png` sha256 `852b2b4a…e0` read-open (the purple nether-portal
plane over the platform at the gateway's place and scale, matching the parsed display
data), verdict in `../_shared/evidence/gateways/shots-49986063901/verdict.txt`, PNG deleted.

### Coverage (delta)

| Family | Status |
|---|---|
| the wave enemy fraction: value killed, max spawned | tested (hosted: 0/5 then 2/5 after two deaths) |
| the status line: wave counter, timer, enemies | tested (hosted: `Wave: 1/4` with `Time` and `Enemies: 5`, then `Enemies: 3`) |
| the timer ticks | tested (hosted: two reads ten ticks apart differ, both in setup and in the wave) |
| the bar advances to the next wave | tested (hosted: `Wave 2 starting in …`, 0/5) |
| the endless status (∞, incoming) | tested (unit; no carried definition is endless and bar-mode) |
| the bar's wave-aggregate progress and separate timer bar | not carried (single bar; deviation stated) |
| the endless modifier count | not carried (deviation stated) |
| everything 0.2.16 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.17)

> **0.2.17 - the boss bar's wave fraction and status line.** The bar an open gateway shows
> now tells you what is happening: it fills with the enemies of the wave you are fighting,
> and its name carries the wave counter, the ticking timer and the enemies left - proven
> hosted by reading the bar back through the vanilla `/bossbar` surface at a wave's start
> and after two of its five mobs died (2 of 5, three enemies, matching the world's own
> count), with the inverted SELFTEST failing on that count. All seven gateways and their
> earlier legs behave exactly as in 0.2.16.

### Gaps left after this slice

The name plate's wave status line and its two progress bars; the endless bar's modifier count
and upstream's remaining-count direction; the custom gateway renderer geometry, particles
(no particle route at this pin) and loop sound; the gate entity as the explosion's source;
the non-persistent fallback when `remove_on_failure=false`; `chanced`/`command` failure kinds;
lives; apothic attributes (unregistered at this pin); gear drop chances; the discard/dim
pruning distinction; the pearl tooltip/size models; JEI/Jade/stats/advancements; centring the
display model.

### Next slice

**The name plate's wave status line (its second text line).** Gap line: "The plate's wave
status line and its two progress bars" in this slice's gaps. It fits `deep`: the plate is
already a text display the record owns, and the new `Gate::boss_status` is the exact text
upstream draws under the title (`GatewayRenderer.extractBossBarState` fills `topStatusText`
for both kinds). The plate would need a second line (a second tagged text display below the
title, or the display's multi-line text) while `/bossbar list` still holds no bar for the
endless gateway. Concrete in-game assertion: open `gateways:endless/blaze`, parse the tagged
text display's text for `Wave:` and the ticking `Time Remaining:` (two reads differ), kill
its wave and assert `Enemies:` falls, then assert the plate lines are gone after the gate
fails; `SELFTEST=1` inverting the parsed line count must fail `EXIT:1`, all seven gateways
green the same run.

## The name plate's status line (2026-12-17) - 0.2.18

The endless gateway's plate now carries the second line upstream draws under the
title: the wave status (`Wave: 1/∞ | Time Remaining: 39.0s | Enemies: 3/3` while
fighting, `Wave 1 starting in … | Enemies Incoming: 3` during setup), kept in step with
the record every tick and removed with the plate. **0.2.18**, **76,228 B**, sha256
`6767fa2357194b4d151e158ea53ad553e98cd0008422def0110e7e1ffe1a3c96`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`), byte-identical x2.
Registry verified at the gate via gh: `main` head 0.2.12 and PR #2647
(`Update gateways 0.2.17`) OPEN, `mergedAt: null`, carrying 0.2.13-0.2.17, so 0.2.18
was unused. Nothing published.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame, sha256 0b58f089726d8843128128bb4839b7c7fc82dbab789e1f64aa614db676152c9b, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-0.2.18/gate.log`)

- Scoped goal: the notes-tail `### Next slice` of 0.2.17 (the plate's wave status
  line), quoted verbatim. The brief on disk
  (`var/migration/brief-slice-gateways-topup.md`) still describes the 0.2.16 name-plate
  slice; the notes tail governs (AGENTS.md: slice N+1 starts from the port's own gap
  list), the name plate (0.2.16) and the bar fraction (0.2.17) were not redone.
- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`,
  `LIC_EXIT:0`; `dispatch-gate.py gateways` -> `gateways: registry -> OURS on main
  (status=ported): publish an Update, never an Add`, `DISP_EXIT:0`.
  `precheck-mod.py` exits 3 (already ported; continue it, do not scaffold anew).
- Manifest and delivered package re-measured: 0.2.17, pin 7ec3f5b + e59da90, 75,013 B
  `ea208b67…b098` -> already at the pin, **no recut**.
- Merge state: `main` head 0.2.12; PR #2647 (`Update gateways 0.2.17`) OPEN,
  `mergedAt` null, head `submit/gateways-0.2.13`; no other open gateways PR; 0.2.18
  unused in main and open PRs. No PR touched by this job.
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, clone under
  `../_shared/upstream/gateways`, deleted after the cites):
  `gate/BossEventSettings.java:14,24-35` (record mode+fog, `DEFAULT = (BOSS_BAR,
  true)`, `drawAsName`/`drawAsBar`, `Mode {BOSS_BAR, NAME_PLATE}`);
  `entity/GatewayEntity.java:106` (custom name = `translatable(id.replace(':', '.'))`),
  `:382-390` (`createBossEvent` builds a `ServerBossEvent` only when `drawAsBar`);
  `client/GatewayRenderer.java:79-83` (`drawAsName` -> `extractBossBarState`),
  `:88-152` (the status texts: endless fighting -> `endless.top(wave, '∞', duration)` +
  `endless.bot(enemies, maxEnemies, modifiers)`; endless setup -> `starting(wave,
  duration)` + `endless.incoming(maxEnemies)`; normal -> `wave(...)` or `done` /
  `starting`), `:209-270` (`submitInWorldBossBar`: title, then for endless
  topStatusText, top bar, bottomStatusText, bottom bar);
  `assets/gateways/lang/en_us.json:45-50` (`boss.gateways.wave|done|starting`,
  `endless.top|bot|incoming`); the jar's `endless/blaze.json` re-read:
  `boss_event {"fog": false, "mode": "name_plate"}`.
- Upstream defect kept in mind (recorded in 0.2.17): `endless.top` declares `%d` but
  is passed the `'∞'` char and a duration String, so the port renders text instead of
  formatting the key.
- Pin surface per part, all PRESENT at `7ec3f5b` and already used by 0.2.16:
  `DisplayRef::set_text` (`horizon-mod-vocab/generated/mod_api_generated_host.rs:452`),
  `Text::literal`/`Text::translate` (`text/mod.rs:220,224`), `minecraft:text_display`
  residency. No new API, no blocked symbol.

### Landed

- `src/runtime.rs`: `boss_status()` is now public and returns
  `Option<String>` - `None` for a closed gateway, else the jar's `boss.gateways.*`
  line, from the same `status_line(total)` the bar's name uses (the old private
  `boss_status(total)`); `wave_total()` is shared by the bar and the status.
- `src/support.rs`: `NAME_PLATE_STATUS_TAG` (`gateways_name_plate_status`),
  `NAME_PLATE_LINE_STEP` (0.25: one font line at the display's 0.025 scale is 0.225,
  a hair of margin), `name_plate_status_nbt/pos/text`, `Live.name_plate_status`, and
  the plate spawn split into `ensure_plate` (adopt the live display and refresh its
  text every tick, else sweep a saved one at the spot and summon a fresh one): the
  title keeps its tag and position, the status line sits one line under it and carries
  `Text::literal(boss_status)`. `remove_name_plate` removes both lines.
- `tools/e2e.sh`: the name-plate legs extended - the status display is counted and its
  text, tag and position read back at open; after the 100-tick setup the line is read
  twice ten ticks apart (the timer differs); two of the three blazes die and the line's
  `Enemies:` falls to 1, equal to the world's own 64-block blaze count (differential);
  after the gate fails both lines are counted 0 and both read `No entity was found`.
  The one live `SELFTEST=1` inversion moved here from the 0.2.17 bar enemy count (the
  parsed status-line count is inverted; its `(selftest, must fail)` marker is what the
  workflow accepts).
- `horizon-mod.toml`/`Cargo.toml`: version 0.2.18.
- Deviations: upstream draws two status lines on the endless plate (top and bottom)
  and two progress bars; the port carries one merged status line (`Wave: … | Time
  Remaining: … | Enemies: …`, the 0.2.17 merged-bar line) and no bars. The shared-bar
  model is unchanged; a name-plate gateway contributes no bar.

### Hosted proof (50023458994, released launcher 0.2.110 direct native-build)

Route: `ROUTE_DECISION backend=github kind=full` (GH core 95%; pipeline order
GitHub -> Cloudflare -> CircleCI). Ladder: fmt `EXIT:0`, clippy `EXIT:0`,
`89 passed; 0 failed`. E2E default: **PASS + `EXIT:0`**; inverted SELFTEST
**`EXIT:1`**: `FAIL: SELFTEST: the endless gateway name plate status lines after open
was 1 (the record draws 1), and the inverted expectation said it would not (selftest,
must fail)`. Logs mirrored at
`../_shared/evidence/github-actions-probes/gateways/run-50023458994/` and installed as
`../_shared/evidence/gateways/e2e-{default,selftest}.log`.

TDD red first, hosted: run **49997891447** at `efea7c5` (the prepare push; the dispatch
command itself was refused by a GitHub API rate limit - the token's core quota
exhausted, reset an hour later) failed its ladder `EXIT:101` with 18 errors:
`E0425 cannot find value NAME_PLATE_STATUS_TAG`, `E0061 this method takes 1 argument
but 0 were supplied` (x8, the private boss_status), `E0599 no method named expect/
is_some found for struct String` (x8), `E0425 cannot find function name_plate_status_pos/
_text/_nbt`, `E0277 can't compare String with Option<_>`. (That run's e2e job ran the
pre-edit harness; it is not product evidence.)

The in-game legs, parsed exact in `e2e-default.log`:

- `/gateways open 0.5 100 -12.5 gateways:endless/blaze` -> `{"ok":true}`.
- `endless name plates after the open: 1`; the title's data: `text: {translate:
  "gateways.endless/blaze"}`, `Pos: [0.5d, 105.0d, -12.5d]`, `Tags:
  ["gateways_name_plate"]`, `billboard: "center"`, `alignment: "center"`,
  `see_through: 1b`, `background: 0`.
- `endless name plate status lines after the open: 1`; its data: `text: "Wave 1
  starting in 4.5s | Enemies Incoming: 3"`, `Pos: [0.5d, 104.75d, -12.5d]`, `Tags:
  ["gateways_name_plate_status"]`.
- `/bossbar list with the name-plate gateway open -> There are no custom bossbars
  active` (the mode chooses one, not both; the six bar definitions keep their 0.2.15
  bar legs as the differential in the same run).
- at wave 1 (after the setup): `Wave: 1/∞ | Time Remaining: 39.0s | Enemies: 3/3`; the
  timer ten ticks later `38.4s` (two reads differ).
- `kill @e[type=minecraft:blaze,limit=2]` -> `Killed 2 entities`; `blazes after killing
  two: 1`; the line then reads `Enemies: 1/3` (the status line equals the world's own
  count - the differential).
- after walking away (the no-player grace fails the gate): `endless name plates after
  the gate failed: 0 title, 0 status`, and both `data get` replies are
  `No entity was found`.
- `SELFTEST=1` failed at this slice's point (the 0.2.17 bar inversion retired; its
  proof in that slice's evidence).

Two hosted attempts preceded the green run, each one measured harness defect, logs
kept in the evidence dirs: run **50003124304** failed the blaze differential (the last
blaze had drifted past the 24-block census; the count now reads a 64-block radius,
the gate's leash is 32), and run **50012282905** was green in both e2e legs but its
SELFTEST step never matched the workflow's `(selftest, must fail)` marker (the fail
message now carries it; the workflow retries a non-matching inversion three times and
fails).

Screenshot: `gateway-display.png` sha256 `0b58f089…2c9b` read-open (the purple
nether-portal plane over the platform at the gateway's place and scale, matching the
parsed display data), verdict in `../_shared/evidence/gateways/shots-50023458994/verdict.txt`,
PNGs deleted.

### Coverage (delta)

| Family | Status |
|---|---|
| the plate's second text line: one tagged status display under the title, text from the record | tested (hosted: count, text, tag, position 104.75 read back) |
| the status line's timer ticks | tested (hosted: 39.0s -> 38.4s) |
| the status line's enemy count follows the wave | tested (hosted: 3 -> 1 after two kills, equal to the world count) |
| the lines are removed when the gate closes | tested (hosted: 0 title + 0 status, both `No entity was found`) |
| SELFTEST inversion of the status-line count | tested (hosted, `EXIT:1` naming the count) |
| the plate's two progress bars | not carried (text lines only; deviation stated) |
| endless `Modifiers Active` count | not carried (deviation stated) |
| everything 0.2.17 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.18)

> **0.2.18 - the name plate's status line.** The endless gateway's plate now carries the
> line under its title that the original draws: the wave, the ticking time and the
> enemies, kept in step with the gateway every tick - proven hosted by reading the
> tagged text display back at a wave's start (two timer reads differ) and after two of
> its three blazes died (one enemy left, matching the world's own count), with both
> lines gone when the gate fails and the inverted SELFTEST failing on the line count.
> The plate's two progress bars remain gaps; all seven gateways and their earlier legs
> behave exactly as in 0.2.17.

### Gaps left after this slice

The plate's two progress bars; the endless bar's modifier count and upstream's
remaining-count direction; the custom gateway renderer geometry, particles (no
particle route at this pin) and loop sound; the gate entity as the explosion's source;
the non-persistent fallback when `remove_on_failure=false`; `chanced`/`command` failure
kinds; lives; apothic attributes (unregistered at this pin); gear drop chances; the
discard/dim pruning distinction; the pearl tooltip/size models;
JEI/Jade/stats/advancements; centring the display model.

### Next slice

**The plate's two progress bars.** Gap line: "The plate's two progress bars" (kept
above; 0.2.18 landed only the status text). It fits `deep`: the record already knows
the wave fraction and the timer, and the plate is a display the record owns; a bar is
a second visual element under each text line (upstream draws two sprite bars of
182x5 at scale 0.02). First step is the gate: measure the pin's text-display or
other display route for a bar (a scaled text display of block characters, a
billboarded item/block display, or an `interpolation`-driven width) and what `ctl`
can read back (the display's scale/text/transformation through `data get`).
Concrete in-game assertion: open `gateways:endless/blaze`, parse the top bar's
display width or transformation scale at wave start and after two of three blazes die
(the width shrinks with the enemy fraction) while the bottom bar's width shrinks as
the timer runs (two reads differ), both read through `data get entity` on their
tagged displays; `SELFTEST=1` inverting the parsed bar width must fail `EXIT:1`, all
seven gateways green the same run. If the pin cannot express a bar, the slice closes
`blocked(<symbol>)` precise with the text lines kept.

## The plate's two progress bars (2026-12-17) - 0.2.19

The endless gateway's plate now carries the two progress bars upstream draws
under its status text: the wave bar (remaining enemies while the wave is fought,
the setup's elapsed part while it waits) and the timer bar (the wave timer's
remaining part). Each is a tagged text display showing a fixed full-block glyph
row whose x scale is the fraction, so the drawn width is the bar. **0.2.19**,
**78,620 B**, sha256
`4dc3adb8ceb2640429f8679f256b78f12a7b5adfa0f81ce49ffca21acb544247`, pin
unchanged (`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da909…`), byte-identical x2. Registry verified at the gate via gh: `main`
head 0.2.12 and PR #2647 (`Update gateways 0.2.18`) OPEN, `mergedAt: null`,
carrying 0.2.13-0.2.18, so 0.2.19 was unused. Nothing published.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 2 frame(s), sha256 34d2a194a16b585f0f5467d89f4068ce64ca5aae759512cc8a4a3ab7a9ae12ab, 6a99a96f67b536a729b59e95fadc309bf0a48651d64ca3401093301341d79f1a, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-0.2.19/gate.log`)

- Scoped goal: the notes-tail `### Next slice` of 0.2.18 (the plate's two
  progress bars), quoted verbatim. The brief on disk
  (`var/migration/brief-slice-gateways-topup.md`) still describes the 0.2.16
  name-plate slice; the notes tail governs (AGENTS.md: slice N+1 starts from
  the port's own gap list), and the name plate (0.2.16) and status line
  (0.2.18) were not redone.
- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`,
  `LIC_EXIT:0`; `dispatch-gate.py gateways` -> `gateways: registry -> OURS on
  main (status=ported): publish an Update, never an Add`, `DISP_EXIT:0`.
- Manifest and delivered package re-measured: 0.2.18, pin 7ec3f5b + e59da90,
  76,228 B `6767fa23…3c96` -> already at the pin, **no recut**.
- Merge state: `main` head 0.2.12; PR #2647 (`Update gateways 0.2.18`) OPEN,
  `mergedAt` null, head `submit/gateways-0.2.13`; no other open gateways PR;
  0.2.19 unused in main and open PRs. No PR touched by this job.
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, clone under
  `../_shared/upstream/gateways`, deleted after the cites):
  `client/GatewayRenderer.java:88-152` (`extractBossBarState`: endless wave
  active -> `topBarProgress = enemies / maxEnemies`, `bottomBarProgress =
  (maxTime - ticksActive) / maxTime`; setup -> `effectiveMaxTime = setupTime`,
  both bars `ticksActive / setupTime`); `:216-273` (`submitInWorldBossBar`:
  `barWidth = 182`, `barHeight = 5`, `barX = -barWidth / 2`, scale -0.02;
  endless layout = title, top status, top bar, bottom status, bottom bar);
  `:297-330` (`submitSpriteBar`/`submitSpriteQuad`: the background at width
  fraction 1.0 and the progress only when `progress > 0`, at
  `Mth.clamp(progress, 0, 1)`, `drawWidth = width * widthFraction`);
  `client/EndlessGateClient.java:186-209` (the same two 182x5 bars on the HUD).
- Pin surface per part, all PRESENT at `7ec3f5b`:
  `DisplayRef::set_transformation` (`generated/mod_api_generated_host.rs:411`),
  `Transformation`'s public fields + `IDENTITY` (`horizon-mod-vocab/src/
  entity/types.rs:871-890`), `DisplayRef::{set_text,set_billboard,set_alignment,
  set_see_through,set_background}` (`:452,:414,:473,:467,:458`),
  `Billboard::Center` (`types.rs:813-821`), `TextAlignment::{Center,Left,Right}`
  (`types.rs:846-852`), `minecraft:text_display` residency (as 0.2.16), and the
  client's transformed text rendering (the pin has
  `tools/test_text_display_transform_parity.py`). No blocked symbol.

### Landed

- `src/runtime.rs`: `PlateBar { filled, total }` with `fraction()` (clamped to
  its whole; an empty whole draws nothing) and `PlateBars { top, bottom }`;
  `Gate::plate_bars()` answers the jar's endless formulas - fighting: top
  `enemies / total`, bottom `stage_ticks_left / max_wave_time`; setup: both
  `elapsed / setup_time` - and `None` for a bar gateway or a closed one.
- `src/support.rs`: `NAME_PLATE_TOP_BAR_TAG` / `NAME_PLATE_BOTTOM_BAR_TAG`,
  `PLATE_BAR_TEXT` (twenty full blocks), `PLATE_BAR_HALF_WIDTH`,
  `name_plate_top_bar_nbt`/`name_plate_bottom_bar_nbt`, `name_plate_bar_pos`
  (left edge, two and three font lines under the title), `bar_transform`
  (x scale = the fraction, clamped) and `ensure_bar` (adopt the live display and
  refresh its scale every tick, else sweep a saved one and summon a fresh one:
  fixed glyph row, centred billboard, left alignment, see-through, no
  background). `Live.name_plate_bar_top`/`name_plate_bar_bottom`; the tick keeps
  them in step and `remove_name_plate` removes all four lines.
- `tools/e2e.sh`: the bar legs - both bars counted at open; their setup widths
  small and the top full at wave 1 (`1.0`); the bottom's width shrinking between
  two reads; the top at a third after two of three blazes died (SELFTEST=1
  inverts it, the one live inversion, the 0.2.18 status-line inversion retired);
  a plate screenshot in the same run; after the no-player grace both bars
  counted 0 and both `data get` replies `No entity was found`.
- `horizon-mod.toml`/`Cargo.toml`: version 0.2.19.
- Deviations: upstream draws two white-sprite bars tinted with the gateway's
  colour beside two separate status lines; the port draws each bar as a text
  display's block-glyph row scaled along x (white, one bar per status element)
  under its one merged status line. No carried definition is a normal gateway
  with a name plate, so upstream's aggregate normal-plate top bar is not
  carried; the endless formulas are. The bar is width-only (no background row).

### Hosted proof (50045786287, released launcher 0.2.110 direct native-build)

Route: `ROUTE_DECISION backend=github kind=full` (queue order GitHub ->
Cloudflare -> CircleCI; GH active jobs 63 at dispatch, Cloudflare ineligible for
a slice, CircleCI token invalid/suspended). Ladder: fmt `EXIT:0`, clippy
`EXIT:0`, `95 passed; 0 failed`. E2E default: **PASS + `EXIT:0`**; inverted
SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the endless gateway top plate bar width after two deaths was 0.33333334 (one of three blazes left, so a third), and the inverted expectation said it would not (selftest, must fail)`.
Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-50045786287/`
and installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

TDD red first, hosted: run **50044251446** failed its ladder `EXIT:101` with
`E0422 cannot find struct PlateBar` (x7), `E0425 cannot find value
NAME_PLATE_TOP_BAR_TAG/NAME_PLATE_BOTTOM_BAR_TAG/PLATE_BAR_TEXT` and `E0599 no
method named plate_bars found for struct runtime::Gate` (x7), plus the missing
support helpers.

The in-game legs, parsed exact in `e2e-default.log`:

- `endless plate bars after the open: 1 top, 1 bottom (the record draws 2)`.
- `the bars' widths during setup: top 0.15, bottom 0.16` (both the setup's
  elapsed part, so small).
- `the bars at wave 1: top 1.0 (all alive), bottom 0.96375 (the timer)`.
- `the bottom bar's width: 0.96375 -> 0.94875 (the timer runs)`.
- `the top bar's width after the two deaths: 0.33333334 (one of three left)`.
- after walking away: `0 title, 0 status, 0 top bar, 0 bottom bar`, and each
  `data get` reply `No entity was found`.

Screenshots: `gateway-display.png` sha256 `34d2a194…12ab` (the portal plane over
the platform) and `gateway-plate.png` sha256 `6a99a96f…9f1a` (the plate's text
cluster and bar lines above the gate), both read-open and consistent with the
parsed data (the bar widths are too small to measure by eye at the text
display's 0.025 scale, recorded as such); verdict in
`../_shared/evidence/gateways/shots-50045786287/verdict.txt`, PNGs deleted.

### Coverage (delta)

| Family | Status |
|---|---|
| the plate's two progress bars: wave bar and timer bar, tagged displays driven from the record | tested (hosted: 1+1 counted, widths read back) |
| the wave bar is the remaining enemy fraction | tested (hosted: 1.0 with three alive, 0.33333334 with one) |
| the timer bar shrinks as the wave timer runs | tested (hosted: 0.96375 -> 0.94875) |
| the bars during setup are the setup's elapsed part | tested (hosted: 0.15/0.16, small) |
| the bars are removed when the gate closes | tested (hosted: 0 counts, `No entity was found`) |
| SELFTEST inversion of the top bar width | tested (hosted, `EXIT:1` naming the width) |
| the bar's background row, the gateway colour tint | not carried (deviation stated) |
| upstream's aggregate top bar for a normal gateway's plate | not carried (no carried normal+plate definition) |
| everything 0.2.18 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.19)

> **0.2.19 - the plate's two progress bars.** The endless gateway's plate now
> shows the two bars the original draws under its status line: one for the wave
> (its remaining enemies, or how far into the setup it is) and one for the
> ticking timer. Each is a display whose width is the fraction, read back from
> the game - full with the wave alive, a third after two of three blazes died,
> shrinking with the timer, and gone with the plate when the gate failed - with
> the inverted SELFTEST failing on the width. All seven gateways and their
> earlier legs behave exactly as in 0.2.18.

### Gaps left after this slice

The bar's background row and the gateway-colour tint; the endless bar's
modifier count and upstream's remaining-count direction on the HUD bar; the
custom gateway renderer geometry, particles (no particle route at this pin) and
loop sound; the gate entity as the explosion's source; the non-persistent
fallback when `remove_on_failure=false`; `chanced`/`command` failure kinds;
lives; apothic attributes (unregistered at this pin); gear drop chances; the
discard/dim pruning distinction; the pearl tooltip/size models;
JEI/Jade/stats/advancements; centring the display model.

### Next slice

**The endless status line's modifier count.** Gap line: "the endless bar's
modifier count" (kept above since 0.2.17; the status text is already a line the
record renders every tick). It fits `deep` and is small: upstream's
`endless.bot(enemies, maxEnemies, modifiers)` names
`EndlessGatewayEntity.getModifiersApplied()`, and the record already knows each
modifier's application count (`EndlessModifier::applications`). Concrete
in-game assertion: drive `gateways:endless/blaze` into wave 3 (its first
modifier application) and parse the status line's `Modifiers Active: 1` while
wave 1 read 0, with `SELFTEST=1` inverting the parsed count failing `EXIT:1`,
all seven gateways green the same run.

## The endless status line's modifier count (2026-12-17) - 0.2.20

The endless gateway's status line now counts its active endless modifiers - the last piece
of upstream's `endless.bot(enemies, maxEnemies, modifiers)` line: wave 1 reads
`Modifiers Active: 0`, wave 3 (the every-3 modifier's first application) reads 1, and the
count is the sum of every modifier's application count, re-applications included (exactly
`EndlessGatewayEntity.executeModifiers`' own total). **0.2.20**, **79,157 B**, sha256
`66d87cf580c1a57eabe3a42fd45de8943a194657aaf5acc4d1ca28d683cbce05`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`), byte-identical x2
(hosted builds compared, `BUILD_CMP=identical`). Registry verified at the gate via gh:
`main` head 0.2.12 and PR #2647 (`Update gateways 0.2.19`) OPEN, `mergedAt: null`, carrying
0.2.13-0.2.19, so 0.2.20 was unused. Nothing published.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 2 frame(s), sha256 98b51104704b2075531a121aaddedfc68c0d62d0a54a64464d43d2be5c0c0bd7, 96fbbe6a5669599c2ce2bce243dd91095fceba2bef36dd97fe2b81c71cf9a4d7, verdict recorded, PNGs deleted

CI: backend=buildpulse (ROUTE_DECISION backend=buildpulse kind=full); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-0.2.20/gate.log`)

- Scoped goal: the notes-tail `### Next slice` of 0.2.19 (the endless status line's
  modifier count), quoted verbatim. The brief on disk
  (`var/migration/brief-slice-gateways-topup.md`) still described the 0.2.16 name-plate
  slice (and its package-duty step prescribed local cargo, repaired to hosted wording so
  `check-skills.py --brief` passes); the notes tail governs (AGENTS.md: slice N+1 starts
  from the port's own gap list). The name plate (0.2.16), the status line (0.2.18) and the
  two progress bars (0.2.19) were not redone.
- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`, `LIC_EXIT:0`;
  `dispatch-gate.py gateways` -> `gateways: registry -> OURS on main (status=ported): publish
  an Update, never an Add`, `DISP_EXIT:0`. `precheck-mod.py` exits 3 (already ported;
  continue it, do not scaffold anew).
- Manifest and delivered package re-measured: 0.2.19, pin 7ec3f5b + e59da90, 78,620 B
  `4dc3adb8…4247` -> already at the pin, **no recut**.
- Merge state: `main` head 0.2.12; PR #2647 (`Update gateways 0.2.19`) OPEN, `mergedAt`
  null, head `submit/gateways-0.2.13`; no other open gateways PR; 0.2.20 unused in main
  and open PRs. No PR touched by this job.
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, clone under
  `../_shared/upstream/gateways`, kept for the gate reads):
  `entity/EndlessGatewayEntity.java:128` (`getModifiersApplied` = the synced `MODIFIERS`),
  `:90` (`startNextWave` stores `applied`), `:136-150` (`executeModifiers` sums each
  modifier's `getApplicationCount(wave + 1)` "counting re-applications");
  `gate/endless/ApplicationMode.java:81` (`AfterEveryNWaves`: `min(wave / waves, max)`);
  `client/GatewayRenderer.java:126,141` (`modifiers` -> `boss.gateways.endless.bot`),
  `:143-144` (setup uses `endless.incoming`, no count); `client/EndlessGateClient.java:178,
  227-231` (the same HUD line); the carried lang `boss.gateways.endless.bot` =
  `"Enemies: %d/%d | Modifiers Active: %d"`.
- Pin surface per part: **no new API**. The status line is the `String` already set on
  the tagged text display (`Text::literal`, `DisplayRef::set_text`, in use since 0.2.16/0.2.18).
  No blocked symbol.

### Landed

- `src/runtime.rs`: `Endless::applications_applied(wave)` - the sum of every modifier's
  `applications` at the 1-indexed wave, documented from `executeModifiers`;
  `Gate::modifiers_applied()` - that total at the current wave (0 for a normal gateway);
  `status_line` appends `| Modifiers Active: {n}` to the endless fighting line only (the
  setup line stays upstream's `endless.incoming`, which carries no count).
- Tests: 95 baseline intact -> **98 passed**: +1 endless count (wave 1 = 0, 3 = 1, 5 = 2,
  6 = 3, 33 = 13 at the caps), +1 setup line names no count, +1 a normal gateway names no
  count; the two status-suffix pins updated (`Enemies: 3/3 | Modifiers Active: 0`,
  `Enemies: 1/3 | Modifiers Active: 0`). Clippy `-D warnings` clean, fmt clean.
- `tools/e2e.sh`: the endless wave section reads the plate status at wave 1 (`Modifiers
  Active: 0`) and at wave 3 (`Modifiers Active: 1`); the one live `SELFTEST=1` inversion
  moved here (the 0.2.19 bar-width inversion retired; its `EXIT:1` stays in its mirror).
- `horizon-mod.toml`/`Cargo.toml`: version 0.2.20.
- Deviations: unchanged - the port merges upstream's top and bottom lines into one status
  line, and the endless HUD bar's remaining-count direction is still not carried.

### Hosted proof (50076966100, BuildPulse `bp-ubuntu-latest-x64-2x`)

Route: `ROUTE_DECISION backend=buildpulse kind=full runner_label=bp-ubuntu-latest-x64-2x`
- the queue was GitHub-saturated (26 active >= limit 20), Cloudflare ineligible for a
slice, Sengi at capacity (14/8) and Groundbox at capacity (4/4), BuildPulse fifth ready
(tenant ready, free minutes 2850/3000). An earlier BuildPulse dispatch (50067575519) was
cancelled: it had requested the unconfigured 4x label (both jobs queued, runner null);
routing now auto-selects the ready `bp-ubuntu-latest-x64-2x` (recorded in the gate log).
Ladder: fmt `EXIT:0`, clippy `EXIT:0`, `98 passed; 0 failed`. E2E default: **PASS +
`EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the endless gateway status at wave 3 read 1 modifier applications (the first every-3 application), and the inverted expectation said it would not (selftest, must fail)`.
Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-50076966100/` and
installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

TDD red first, hosted: run **50060499775** (push-triggered at the prepare of the red tree)
failed its unit leg: `97 passed; 1 failed`, the new test panicking at the wave-1 status
`Wave: 1/∞ | Time Remaining: 40.0s | Enemies: 0/3` (no `Modifiers Active`), `EXIT:101`.
The next hosted run **50069110664** had both e2e legs green with the new count legs (PASS
and the SELFTEST inversion as above) but its ladder failed the two suffix pins, which the
change itself made stale - updated, then the green run.

The in-game legs, parsed exact in `e2e-default.log`:

- wave 1: `Wave: 1/∞ | Time Remaining: 39.6s | Enemies: 3/3 | Modifiers Active: 0`.
- wave 3: `Wave: 3/∞ | Time Remaining: 37.9s | Enemies: 6/6 | Modifiers Active: 1` (the
  every-3 modifier's first application; the every-5 one still 0).

Screenshots: `gateway-display.png` sha256 `98b51104…0bd7` (the purple nether-portal plane
over the platform at the gateway's place and scale) and `gateway-plate.png` sha256
`96fbbe6a…a4d7` (the plate's text cluster and bar lines above the gate; the bar widths are
too small to measure by eye at the text display's 0.025 scale, recorded as in 0.2.19),
both read-open and consistent with the parsed data; verdict in
`../_shared/evidence/gateways/shots-50076966100/verdict.txt`, PNGs deleted.

### Coverage (delta)

| Family | Status |
|---|---|
| the endless status line's modifier count: 0 at wave 1, 1 at wave 3 | tested (hosted, parsed from the plate status text) |
| the count is the re-application total and honours the caps | tested (unit: wave 5 = 2, wave 6 = 3, wave 33 = 13) |
| the setup line carries no count (upstream's `endless.incoming`) | tested (unit) |
| a normal gateway's status names no modifier count | tested (unit) |
| SELFTEST inversion of the parsed count | tested (hosted, `EXIT:1` naming the count) |
| upstream's remaining-count direction on the endless HUD bar | not carried (deviation, unchanged) |
| everything 0.2.19 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.20)

> **0.2.20 - the endless status line's modifier count.** The endless gateway's status line
> now ends with the modifiers it has active, as the original's `endless.bot` line does:
> none on wave 1, one on wave 3 when the every-3 modifier first applies, then the sum of
> every modifier's re-applications - proven hosted by parsing the plate's status text at
> waves 1 and 3, with the inverted SELFTEST failing on the count. All seven gateways and
> their earlier legs behave exactly as in 0.2.19.

### Gaps left after this slice

The endless HUD bar's remaining-count direction; the plate/bar background row and the
gateway-colour tint; the custom gateway renderer geometry, particles (no particle route at
this pin) and loop sound; the gate entity as the explosion's source; the non-persistent
fallback when `remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic
attributes (unregistered at this pin); gear drop chances; the discard/dim pruning
distinction; the pearl tooltip/size models; JEI/Jade/stats/advancements; centring the
display model.

### Next slice

**Centre the gateway display model on its box.** Gap line: "centring the display model"
(kept since 0.2.12: the plane renders offset from the box because the model draws from the
entity position outward). It fits `deep` and is expressible: the display's
`transformation.translation` is a public field of `Transformation` (the pin surface 0.2.19
read for the scale), so the fix is a translation of half the gateway's dims in the model's
own axes. Concrete in-game assertion: open `gateways:emerald_grove`, read the display's
`transformation` back through `data get entity @e[type=minecraft:block_display,...]` and
assert its translation is the half-extent (not `[0.0f, 0.0f, 0.0f]`), and read-open an
`--offscreen` screenshot showing the portal plane centred on the gate; `SELFTEST=1`
inverting the parsed translation must fail `EXIT:1`, all seven gateways green the same run.

## Centring the gateway display model (2026-12-17) - 0.2.21

The portal display's block model now sits on the gateway's box instead of hanging off it: the
block model spans `[0, 1]` from the display's position outward, so the transform carries
`translation = -display_scale / 2` (`[-2.0f, -2.0f, -0.5f]` for emerald_grove's Medium box) on
top of the scale it already had. The display entity stays at the box's centre
(`portal_center`); only the model is shifted back onto it. Upstream draws the portal about
the box's centre too (`GatewayRenderer.submit`: `yOffset = bbHeight / 2; translate(0, yOffset, 0)`
then a symmetric `-1..1` quad), so this is a fidelity fix, not a cosmetic choice.
**0.2.21**, **79,534 B**, sha256
`59779e18d69ff8720db64929b8208060f5cc8ded7ac2c3cdcd749656c844f193`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`), byte-identical x2
(hosted builds compared, `BUILD_CMP=identical`). Registry verified at the gate via gh:
`main` head 0.2.12 and PR #2647 (`Update gateways 0.2.20`) OPEN, `mergedAt: null`, carrying
0.2.13-0.2.20, so 0.2.21 was unused. Nothing published.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 2 frame(s), sha256 d86093535d7bf53f6eaa4fcbb1e4822bd335722d01c327d8583faa82dc570fdf, 8b2580ec4f33a859c12baa8a9afa940e093a6ad371012ff0f506bd0de7ea4573, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-0.2.21/gate.log`)

- Scoped goal: the notes-tail `### Next slice` of 0.2.20 (centre the display model on its
  box), quoted verbatim in the gate log. The brief on disk
  (`var/migration/brief-slice-gateways-topup.md`) still describes the 0.2.16 name-plate
  slice; it passes `check-skills.py --brief` and the notes tail governs (AGENTS.md: slice
  N+1 starts from the port's own gap list). The modifier count (0.2.20) and the progress
  bars (0.2.19) were not redone.
- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`, `LIC_EXIT:0`;
  `dispatch-gate.py gateways` -> `gateways: registry -> OURS on main (status=ported): publish
  an Update, never an Add`, `DISP_EXIT:0`. `precheck-mod.py` exits 3 (already ported;
  continue it, do not scaffold anew).
- Manifest and delivered package re-measured: 0.2.20, pin 7ec3f5b + e59da90, 79,157 B
  `66d87cf5…ce05` -> already at the pin, **no recut**.
- Merge state: `main` head 0.2.12; PR #2647 (`Update gateways 0.2.20`) OPEN, `mergedAt`
  null, head `submit/gateways-0.2.13`; no other open gateways PR; 0.2.21 unused in main
  and open PRs. No PR touched by this job.
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, clone under
  `../_shared/upstream/gateways`, re-read at the gate): `client/GatewayRenderer.java:167-171`
  (`submit`: `yOffset = state.bbHeight / 2; matrix.translate(0, yOffset, 0)`), `:199-206`
  (the symmetric `-1..1` quad) - the portal is drawn about the box's centre, so the port's
  display must be too. The name-plate cites (`:209-270`) are unchanged from 0.2.16-0.2.20.
- Pin surface per part, all PRESENT at `7ec3f5b`:
  `horizon-mod-vocab/src/entity/types.rs:871,873` (`Transformation`, public
  `translation: [f32; 3]`), `generated/mod_api_generated_host.rs:411`
  (`DisplayRef::set_transformation`, in use since 0.2.12), and the pin's own renderer
  composition `horizon-client/src/text_display.rs:77-95`
  (`from_translation(translation) * ... * from_scale(scale)`) plus
  `game/entities/text_displays.rs:331-332` (`from_translation(position - camera) * d.matrix(..)`
  over block-model vertices in `[0, 1]^3`). No blocked symbol.

### Landed

- `src/runtime.rs`: `Size::display_translation()` - the negative half of
  `display_scale()` (the model's own axes), documented from the block model's `[0, 1]`
  span around the display position.
- `src/support.rs`: `portal_transform` now sets `translation: size.display_translation()`
  beside the scale; `ensure_display` is unchanged (the entity still sits at the box
  centre).
- Tests: 98 baseline intact -> **99 passed**: +1 runtime
  `the_display_translation_centres_the_model_on_the_box` (Small `[-1,-1,-0.5]`, Medium
  `[-2,-2,-0.5]`, Large `[-2.75,-2.75,-0.5]`), and the support pin renamed/updated to
  `the_portal_transform_is_the_recorded_scale_centred` (translation asserted
  `[-2.0, -2.0, -0.5]`, no longer the identity's zeros). Clippy `-D warnings` clean, fmt clean.
- `tools/e2e.sh`: the visible-gateway leg parses `translation` from the display's
  `data get` reply and asserts it is the half extent (and not `[0.0f, 0.0f, 0.0f]`); the one
  live `SELFTEST=1` inversion moved to the end of the run (after every gateway leg) and
  names the parsed translation; the 0.2.20 modifier-count inversion retired (its `EXIT:1`
  stays in its mirror); the stale "live one is ..." comments updated.
- `horizon-mod.toml`/`Cargo.toml`: version 0.2.21.
- Deviations: unchanged - the port merges upstream's top and bottom lines into one status
  line, and the endless HUD bar's remaining-count direction is still not carried.

### Hosted proof (50101396939, GitHub `ubuntu-24.04`)

Route: `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` - the queue was
GitHub-saturated (35 active jobs >= limit 20), Cloudflare ineligible for a slice, Sengi at
capacity (8/8), Groundbox at capacity (5/4), BuildPulse unavailable (its status probe HTTP
401) and the CircleCI token invalid/suspended; GitHub queued is the primary fallback.
Ladder: fmt `EXIT:0`, clippy `EXIT:0`, `99 passed; 0 failed`. Package (twice, compared):
`PACKAGE_SIZE=79534`, `PACKAGE_SHA256=59779e18…f193`, `BUILD_CMP=identical`,
`CHECK_EXIT=0`, `FITS_EXIT=0`; `cargo horizon-mod check` reads
`gateways 0.2.21 (native-mod, format native-1/7ec3f5b…/e59da909…, for 26.3)` and fits says
`7ec3f5b  made for`. E2E default: **PASS + `EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the gateway display translation read [-2.0f, -2.0f, -0.5f] (the half extent that centres the model), and the inverted expectation said it would not (selftest, must fail)`.
Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-50101396939/` and
installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

TDD red first, hosted: run **50090791835** (`ROUTE_DECISION backend=github kind=ladder`)
failed its unit leg exactly as intended - `error[E0599]: no method named
display_translation found for enum runtime::Size` at runtime.rs:3066-3068 (three
occurrences), `could not compile gateways (lib test) due to 3 previous errors`,
`EXIT:101` - before the method existed. The green run above is the first with it.

The in-game legs, parsed exact in `e2e-default.log`:

- `/gateways open 0.5 100 -12.5 gateways:emerald_grove` -> the open reply `ok`.
- `gateway displays after the open: 1 (the record spawns 1)`.
- the display's data: `Pos: [0.5d, 102.0d, -12.5d]`, `block_state: "minecraft:nether_portal"`,
  `transformation: {left_rotation: [0.0f, 0.0f, 0.0f, 1.0f], right_rotation: [0.0f, 0.0f, 0.0f, 1.0f], translation: [-2.0f, -2.0f, -0.5f], scale: [4.0f, 4.0f, 1.0f]}`,
  `brightness: {sky: 15, block: 15}`, `Tags: ["gateways_gateway"]`.
- `the display's model translation -> [-2.0f, -2.0f, -0.5f] (half the gateway's box)`.
- after walking away (the 200-tick no-player grace failed the gate):
  `gateway displays after the gate failed: 0 (expected 0)` and the read-back
  `No entity was found`.
- `SELFTEST=1` ran every gateway leg green and then failed at the end-of-run inversion
  quoted above, `EXIT:1`.

Screenshots: `gateway-display.png` sha256
`d86093535d7bf53f6eaa4fcbb1e4822bd335722d01c327d8583faa82dc570fdf` (the purple portal plane
over the platform, seen face-on: centred around the gate position at the gate's 4x4 extent,
no longer wholly up/right of it) and `gateway-plate.png` sha256
`8b2580ec4f33a859c12baa8a9afa940e093a6ad371012ff0f506bd0de7ea4573` (the plate's text cluster
and bar rows above the endless gate; the bar widths are too small to measure by eye at the
text display's 0.025 scale, recorded as in 0.2.19), both read-open and consistent with the
parsed data; verdict in `../_shared/evidence/gateways/shots-50101396939/verdict.txt`, PNGs
deleted.

### Coverage (delta)

| Family | Status |
|---|---|
| the portal display's block model centred on the gateway box | tested (hosted; `translation` parsed from `data get` and asserted the half extent, identity rejected) |
| the half extent per size | tested (unit: Small/Medium/Large) |
| the display transform keeps the record's scale | tested (unit: support pin, scale `[4,4,1]` with the centring translation) |
| SELFTEST inversion of the parsed translation | tested (hosted, `EXIT:1` naming the translation, after all seven gateways) |
| everything 0.2.20 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.21)

> **0.2.21 - the gateway display centred on its box.** The portal plane is drawn from the
> box's centre now: the display's transformation carries a translation of half the
> gateway's size, so the block model no longer hangs off the entity position up and to
> one side. Read back in game as `translation: [-2.0f, -2.0f, -0.5f]` for the Medium
> emerald-grove box (scale `[4.0f, 4.0f, 1.0f]` kept), with the inverted SELFTEST failing
> on the parsed translation after every gateway had gone green. All seven gateways and
> their earlier legs behave exactly as in 0.2.20.

### Gaps left after this slice

The endless HUD bar's remaining-count direction; the plate/bar background row and the
gateway-colour tint; the custom gateway renderer geometry, particles (no particle route at
this pin) and loop sound; the gate entity as the explosion's source; the non-persistent
fallback when `remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic
attributes (unregistered at this pin); gear drop chances; the discard/dim pruning
distinction; the pearl tooltip/size models; JEI/Jade/stats/advancements.

### Next slice

**The plate/bar background row.** Gap line: "the plate/bar background row and the
gateway-colour tint" (the first half). It fits `deep` and is expressible at this pin:
`DisplayRef::set_background(host, argb)` (`generated/mod_api_generated_host.rs:458`) sets a
text display's background colour, and `DisplayRef::background` reads it back. Upstream draws
a `WHITE_BACKGROUND` sprite behind each bar (`GatewayRenderer.submitSpriteBar`), so the
port's bar displays should carry the same dark background rectangle behind their glyph
rows instead of none. Concrete in-game assertion: open `gateways:endless/blaze`, read
`background` back through `data get entity @e[type=minecraft:text_display,tag=gateways_name_plate_bar_top,...]`
and assert it is the carried background ARGB (not the text display default), with
`SELFTEST=1` inverting the parsed value failing `EXIT:1`; all seven gateways green the same
run. The gateway-colour tint stays open: a block display has no colour setter at this pin
(only `set_glow_color_override`), so tinting the plane would need a new API.

## The plate bars' background row (2026-12-17) - 0.2.22

The endless gateway's plate bars now carry the gateway's own colour as their background row.
Upstream tints its `WHITE_BACKGROUND` sprite with `barColor = 0xFF000000 | gateway colour`
behind each bar (`GatewayRenderer.submitInWorldBossBar`, `:218`, `:302`), and a text display
can express exactly that (`DisplayRef::set_background`, `mod_api_generated_host.rs:458`).
The title and status lines stay transparent: upstream draws no background behind text. The
portal plane's tint stays blocked - a block display has no colour setter at this pin (only
`set_glow_color_override`). **0.2.22**, **81,118 B**, sha256
`0a3acf4f4c67229d30451ed41077e7c8dbc80d2cbe1d09867e9ef83afb10cf87`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`), built twice byte-identical hosted. Registry
verified at the gate: `main` head 0.2.21 (PR #2647 merged 2026-12-17T19:00:03Z), no open
gateways PR, so 0.2.22 was unused. Nothing published; no PR touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

### Gate (`../_shared/evidence/gateways-plate-background/gate.log`)

- `licence-gate.py gateways` exit 0 (`MIT status=ported -> dispatchable`);
  `dispatch-gate.py gateways` exit 0 (`OURS on main (status=ported): publish an Update`).
- Manifest 0.2.21 at the gate, pin `7ec3f5b` + `e59da90`, game 26.3 - already at the pin,
  no recut; delivered package 79,534 B `59779e18…f193`.
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, re-read for the cites):
  `GatewayRenderer.java:218` (`int barColor = 0xFF000000 | state.color;`, `state.color` =
  `entity.getGateway().color().getValue()` at `:76`), `:225` (the `WHITE_BACKGROUND`
  sprite), `:249,257,264,272` (the bar calls), `:297-312` (the background quad is drawn at
  `widthFraction` 1.0 with the tint, the progress over it). The jar's per-definition
  `color` (`#RRGGBB`) extracted from `GatewaysToEternity-1.21.1-5.1.0.jar`:
  emerald_grove `#056608`, basic/blaze `#FFFF84`, basic/slime `#33AE53`,
  basic/enderman `#662266`, overworldian_nights `#5C54A4`, hellish_fortress `#CF352E`,
  endless/blaze `#FFFF84`.
- Pin surface per part, all PRESENT: `DisplayRef::set_background` (host generated `:458`),
  `DisplayRef::background` (`:382`), `host/displays.rs:83,193`, the client's
  `native_display_refs.rs:424-434` (field 25 `background`), and the vanilla default
  `0x40000000` (`text_display.rs:68`) the assertion must differ from. No blocked symbol for
  this half.

### Landed

- `src/runtime.rs`: `Gateway.color` (u32, 0xRRGGBB, the jar's per-definition colour) and
  `Gateway::bar_background()` = `(0xFF000000 | color) as i32` - upstream's opaque `barColor`.
- `src/support.rs`: `PlateLine { marker, pos, background }` groups one plate line's display
  fields (clippy's 8-argument refusal on `ensure_bar` was fixed by that semantic type, not a
  lint allow); the title/status lines pass 0, the two bar rows pass the gateway's
  `bar_background()`; `ensure_bar` sets it at creation instead of the transparent 0.
- Tests: 99 baseline intact -> **101 passed** (+2 runtime:
  `every_definition_carries_its_jar_colour` (the seven colours) and
  `a_plate_bars_background_is_its_colour_at_full_alpha` (opaque, colour bits, not the text
  default, endless reads -124)). Clippy `-D warnings` clean, fmt clean.
- `tools/e2e.sh`: reads `background` back from the plate displays' `data get` reply
  (top bar, bottom bar, title), asserts top and bottom are `-124` (`0xFFFFFF84`) and not the
  text display default `1073741824`, and the title line `0`; the one live `SELFTEST=1`
  inversion moved here (the 0.2.21 centring inversion retired - its `EXIT:1` stays in its
  run mirror).
- `horizon-mod.toml`/`Cargo.toml`: version 0.2.22.

### Upstream defect check

None found. The jar's `color` is a plain hex per definition (no gradient among the carried
seven), and the renderer's tint is exactly `0xFF000000 | color`, reproduced as the opaque
background ARGB. One recorded deviation remains: the port's background is the text
display's own background rectangle, so it scales with the glyph row instead of upstream's
separate full-width quad - the same one-display approximation the bars already carry.

### Coverage (delta)

| Family | Status |
|---|---|
| plate/bar background row (each bar's background ARGB = the gateway colour, opaque) | tested (hosted; `background` parsed from `data get`, `-124` = `0xFFFFFF84`, the text default rejected) |
| text lines carry no background (upstream draws none behind text) | tested (title line background parsed `0`) |
| every definition's jar colour | tested (unit: seven) |
| gateway-colour tint on the portal plane | blocked(no block-display colour setter at this pin; only `set_glow_color_override`) |
| everything 0.2.21 tested | tested - same hosted run, PASS + `EXIT:0` |

### Hosted proof (50157227308, Groundbox `groundbox-2vcpu-ubuntu-2404`)

Route: `ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404` -
Groundbox fourth in the owner queue (active 54 >= GitHub's 20-job limit; Cloudflare ineligible
for a slice kind; Sengi at capacity 8/8; Groundbox 3/4 ready).
Ladder: fmt `EXIT:0`, clippy `EXIT:0`, `101 passed; 0 failed`. Package (twice, compared):
`PACKAGE_SIZE=81118`, `PACKAGE_SHA256=0a3acf4f…cf87`, `BUILD_CMP=identical`, `CHECK_EXIT=0`,
`FITS_EXIT=0`; check reads `gateways 0.2.22 (native-mod, format
native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0,
for 26.3)`, fits says `7ec3f5b  made for`. E2E default: **PASS + `EXIT:0`**; inverted SELFTEST
**`EXIT:1`**: `FAIL: SELFTEST: the plate bar background read [-124] (0xFFFFFF84, the endless
gateway's colour at full alpha), and the inverted expectation said it would not (selftest,
must fail)`. Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-50157227308/`
and installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

The delivered package's README is the port tree's, so the final run is a hosted re-run after a
README-only commit on the test branch (a host-side rebuild is banned; `verify-sdk-package.py`
then reads `package matches the tree`). The slice's first green run was **50145953672**
(GitHub `ubuntu-24.04`, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`,
`PACKAGE_SIZE=80684` sha `e26cbe6a…426a`), superseded by this README-carrying package: the
code, tests, e2e legs and SELFTEST inversion are identical.

TDD red first, hosted: run **50141020870** (`ROUTE_DECISION backend=github kind=full`) failed at
its unit leg exactly as intended - `error[E0609]: no field color on type Gateway` (x2),
`error[E0599]: no method named bar_background found for struct Gateway` (x3),
`could not compile gateways (lib test) due to 5 previous errors`, `EXIT:101` - before the field
and method existed (baseline at the gate: 99 passing). A first green attempt (run
**50142751074**) failed clippy only: `too many arguments (8/7)` on `ensure_bar`; fixed with the
`PlateLine` grouping above and re-dispatched. The red and failed mirrors stay under
`../_shared/evidence/github-actions-probes/gateways/run-50141020870/` and `run-50142751074/`.

The in-game legs, parsed exact in `e2e-default.log`:

- the title line's data: `... Pos: [0.5d, 105.0d, -12.5d], background: 0 ...`.
- `the bars' background rows: top -124, bottom -124 (endless/blaze #FFFF84, opaque = 0xFFFFFF84); title line 0 (text only)`.
- all seven gateways green in the same run (the PASS line names every one), then `EXIT:0`.

Screenshots: `gateway-display.png` sha256
`691927b91807668d4b5105cdf5ee6479be72a6698b2a107c10ec090c220a4b81` (the purple portal plane
over the platform, seen face-on, centred around the gate position) and `gateway-plate.png`
sha256 `86f8f7764c8a484bb9e4cc8e64cf1d4a60509fdcd3b74573b30fbd73971f6906` (the plate's text
cluster above the endless gate; the read-back text in frame shows
`Tags: ["gateways_name_plate_bar_top"]`, `scale: [0.33333334f, 1.0f, 1.0f]` and
`background: -124` - corroborating the parsed background), both read-open and consistent with
the parsed assertions; verdict in `../_shared/evidence/gateways/shots-50157227308/verdict.txt`,
PNGs deleted.

Visual: screenshots read-open 2 frame(s), sha256 691927b91807668d4b5105cdf5ee6479be72a6698b2a107c10ec090c220a4b81 86f8f7764c8a484bb9e4cc8e64cf1d4a60509fdcd3b74573b30fbd73971f6906, verdict recorded, PNGs deleted

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried for the final run (the earlier red and clippy-failed runs of this slice routed backend=github, quoted above; both were our own code states, not backend failures)

### Changelog (0.2.22)

> **0.2.22 - the endless gateway's plate bars get their background row.** Each bar's text
> display now carries the gateway's own colour as an opaque background (upstream's
> `barColor = 0xFF000000 | color` behind its `WHITE_BACKGROUND` sprite), read back in game as
> `background: -124` (`0xFFFFFF84` for endless/blaze) rather than the text display's
> default, while the title and status lines stay backgroundless as upstream's text is. All
> seven gateways behave exactly as in 0.2.21; the portal plane's own tint remains blocked
> (no block-display colour setter at this pin).

### Gaps left after this slice

The endless HUD bar's remaining-count direction; the gateway-colour tint on the portal plane;
the custom gateway renderer geometry, particles (no particle route at this pin) and loop
sound; the gate entity as the explosion's source; the non-persistent fallback when
`remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic attributes
(unregistered at this pin); gear drop chances; the discard/dim pruning distinction; the pearl
tooltip/size models; JEI/Jade/stats/advancements.

### Next slice

**The gear sets' drop chances.** Gap line: "gear drop chances" (the gaps above; the
equipment items are carried and summoned, the chances are not). It fits `deep` and needs no
new pin surface: the equipment rides the summon NBT (`support::spawn_nbt`), so the chances
ride the same compound as `HandDropChances`/`ArmorDropChances`. Upstream's gear sets are
`new GearSet(0, 0, ...)` (`data/GearSetProvider.java:68`) - the gear never drops - while the
port's summoned mobs keep vanilla's default chances (0.085 per slot), so a wave mob can drop
gear upstream would never drop. Concrete in-game assertion: open `gateways:hellish_fortress`
(its wave 3 withered rangers wear `chain_with_bow`), read
`data get entity @e[type=minecraft:wither_skeleton,limit=1] HandDropChances` and
`ArmorDropChances` back as all zeros, with the current package's 0.085f defaults as the red
baseline (proved before the fix), `SELFTEST=1` inverting the parsed chance failing `EXIT:1`,
and all seven gateways green the same run. First step of the slice is the gate: confirm
Placebo's `GearSet` first two fields really are the drop chances and that summon NBT applies
`DropChances` at this pin.

## Gear sets' drop chances (2026-12-18) - 0.2.23

Every gear-set entry now carries its jar drop chance, and the summon compound uses the
pin's real keys: the lowercase `equipment` compound for the items and the separate
top-level `drop_chances` compound for the chances (`WeightedItemStack.apply` ->
`Mob.setDropChance`). The gate corrected the notes-tail's guess - `GearSet`'s first two
fields are weight/quality, the chance is per `WeightedItemStack` entry, and the pin has no
mob `HandDropChances`/`ArmorDropChances` (legacy keys it strips on load) - and found a port
defect: the gear sets had never been applied in game because they rode a capital-E
`Equipment` key the pin never reads. **0.2.23**, **82,684 B**, sha256
`50c9bbbc412ea20a0cc78374c901161d7a562b256b6c5b4000fa57d7d8015628`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`), built twice byte-identical hosted. Registry
verified at the gate: `main` head 0.2.22 (PR #2785 merged 2026-12-17T22:00:52Z), no open
gateways PR, so 0.2.23 was unused. Nothing published; no PR touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 2 frame(s), sha256 65ef4b749902c2db264c7364e65168f53306221840b0f6dd700e7be9d15abc9f 36f3368f73f44813906ba80635fd067f472dc4a56ec631414b79eab700216ba6, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend (route said groundbox)); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-gearsets/gate.log`)

- `licence-gate.py gateways` exit 0 (`MIT status=ported -> dispatchable`);
  `dispatch-gate.py gateways` exit 0 (`OURS on main (status=ported): publish an Update`);
  `precheck-mod.py` exit 3 (already ported, continue).
- Manifest 0.2.22 at the gate, pin `7ec3f5b` + `e59da90`, game 26.3 - already at the pin,
  no recut; delivered package 81,118 B `0a3acf4f...cf87`.
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, plus Placebo's public source for
  `GearSet`): `data/GearSetProvider.java:66-80` builds `new GearSet(0, 0, ...)`, each slot a
  single `WeightedItemStack(..., 1, 0F)`; `gate/WaveModifier.java:149-176` applies the set to
  each spawned wave mob; the jar's four gear-set JSONs all declare `drop_chance: 0`.
  Placebo's `GearSet(int weight, float quality, ...)` picks one entry per non-empty slot;
  `WeightedItemStack(stack, weight, dropChance)` calls `entity.setItemSlot` and, when
  `dropChance >= 0`, `mob.setDropChance(slot, dropChance)`.
- Pin surface per part, all PRESENT: `equipment` read (`entity_nbt.rs:2063-2080`; slot
  names `horizon-items/src/equipment.rs:8-17`), `drop_chances` read/write
  (`entity_nbt.rs:2166-2173`, `:1638-1648`), `DEFAULT_DROP_CHANCE = 0.085`
  (`mobs/drops.rs:15-16`), legacy keys stripped (`entity_nbt.rs:931-944`), summon
  `finalize = false` (`commands/data.rs:1783-1797`), `data get entity` = saveWithoutId
  (`:146-147`). No blocked symbol.

### Landed

- `src/runtime.rs`: `GearPiece { slot, item, drop_chance: Option<f32> }` (`None` =
  upstream's -1: no chance declared); `CHAIN_WITH_BOW`/`GOLD_WITH_AXE` carry the jar's five
  entries each with `Some(0.0)`; `WaveEntity.equipment` and `Effect::Spawn.equipment` are
  `&'static [GearPiece]`.
- `src/support.rs`: `spawn_nbt` writes the lowercase `equipment` compound (slot ->
  `{id, count}`) and a top-level `drop_chances` compound (slot ->
  `Tag::Float(chance.to_bits())`) for every entry whose chance is `>= 0`.
- Tests: 101 baseline intact -> **104 passed** (+3: the carried sets' slots/items/chances;
  the compound's equipment and chances; a chance-less entry writing none), clippy
  `-D warnings` clean, fmt clean.
- `horizon-mod.toml`/`Cargo.toml`: version 0.2.23; `README.md` drops gear drop chances from
  its gap list.

### Upstream defect check

None found in the drop-chance data: every jar entry declares 0 and the port carries it
verbatim. The capital-E `Equipment` key was the port's own defect (the pin never read it),
fixed here.

### Coverage (delta)

| Family | Status |
|---|---|
| gear set items in the pin's `equipment` compound | tested (hosted; ranger chainmail+bow and brute axe read back) |
| gear set drop chances (0) in `drop_chances` | tested (hosted; `mainhand: 0.0f` parsed for ranger and brute, all five slots 0.0f) |
| vanilla control with equipment but no chance entry | tested (differential: its reply carries no chance) |
| SELFTEST inversion of the parsed chance | tested (hosted, `EXIT:1` naming the value) |
| weighted pick among several entries / gear-set weight+quality | not carried (each jar slot list has one weight-1 entry; the pick is the entry) |
| other three jar gear sets (iron, iron_with_diamond) | not carried (named only by gateways this port does not carry) |
| everything 0.2.22 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.23)

> **0.2.23 - gear sets' drop chances.** A gear-set mob now actually wears its gear, and
> the gear carries the jar's drop chance (0: it never drops), the way the original applies
> a gear set. The gate found the old `Equipment` key was never read by this pin, so the
> sets had been invisible; they now ride the `equipment` compound with their chances in
> `drop_chances`, proven hosted by reading back a Withered Ranger's chainmail, bow and 0.0
> chances, the Butcher's, and a vanilla control that keeps the default. All seven gateways
> behave exactly as in 0.2.22.

### Hosted proof (50204950697, GitHub `ubuntu-24.04`)

Route: `ROUTE_DECISION backend=github kind=full override=--backend (route said
groundbox)`. A first dispatch 50198803558 routed `backend=sengi
runner_label=sengi-basic-4-ubuntu-2404` and both jobs were **cancelled by the provider
before any step ran** (no steps executed; recorded as an infra observation, not a slice
result), so the same prepared branch was re-dispatched with `--backend github`. Ladder:
fmt `EXIT:0`, clippy `EXIT:0`, `104 passed; 0 failed`. Package (twice, compared):
`PACKAGE_SIZE=82684`, `PACKAGE_SHA256=50c9bbbc...5628`, `BUILD_CMP=identical`,
`CHECK_EXIT=0`, `FITS_EXIT=0`; check reads `gateways 0.2.23 (native-mod, format
native-1/7ec3f5b.../e59da90..., for 26.3)`, fits says `7ec3f5b  made for`. E2E default:
**PASS + `EXIT:0`**; inverted SELFTEST **`EXIT:1`**: `FAIL: SELFTEST: the ranger's
mainhand drop chance read [0.0] (the jar's gear never drops), and the inverted expectation
said it would not (selftest, must fail)`. Logs mirrored at
`../_shared/evidence/github-actions-probes/gateways/run-50204950697/` and installed as
`../_shared/evidence/gateways/e2e-{default,selftest}.log`.

TDD red first, hosted: run **50192046897** failed its unit leg exactly as intended -
`error[E0422]: cannot find struct, variant or union type GearPiece in module runtime`,
four `error[E0609]: no field ... on type &(&str, &str)`, `could not compile gateways
(lib test) due to 5 previous errors`, `EXIT:101` - before the type existed (baseline at
the gate: 101 passing). A first attempt (50171011237) failed only fmt on one hand-written
assert, fixed from the diff. The **e2e baseline** (run **50193280665**, `backend=groundbox`,
ladder green 101 tests) failed with `equipment` and `drop_chances` both absent on the
ranger and the brute (`Found no elements matching equipment` / `drop_chances`), `EXIT:1` -
the pre-fix state this slice closes.

The gear legs, parsed exact in `e2e-default.log` (wave 4, whose five wither skeletons are
all Withered Rangers and whose brute is unique):

- ranger `equipment` = `{head: chainmail_helmet, mainhand: bow, feet: chainmail_boots,
  chest: chainmail_chestplate, legs: chainmail_leggings}` (count 1 each);
- ranger `drop_chances` = `{head: 0.0f, mainhand: 0.0f, feet: 0.0f, chest: 0.0f, legs:
  0.0f}`; brute `drop_chances` = the same five slots at `0.0f`; brute `equipment` = golden
  helmet/axe/boots/chestplate/leggings;
- the vanilla control: `equipment` = `{mainhand: {count: 1, id: "minecraft:bow"}}`, its
  `drop_chances` reply `Found no elements matching drop_chances` - the 0.085 default is
  omitted, so the port's stored zeros are the difference;
- `ranger mainhand drop chance: 0.0`, `brute mainhand drop chance: 0.0`.

One harness tolerance was corrected on the way: with the rangers now actually carrying
their bows they trade hits with the brute before the NoAI freeze, and one read `164`
health in run 50196264284 (`[164,250,250,250,250]`, `EXIT:1` at the old `>= 180` bound).
The four exact 250s are the x1.25 modifier proof, so the bound now requires four at
exactly 250 and none above 250, documenting that a damaged outlier is combat, not a
modifier.

Screenshots: `gateway-display.png` sha256
`65ef4b749902c2db264c7364e65168f53306221840b0f6dd700e7be9d15abc9f` (the purple portal
plane over the platform, boss bar text visible) and `gateway-plate.png` sha256
`36f3368f73f44813906ba80635fd067f472dc4a56ec631414b79eab700216ba6` (the endless plate: bar row
with `background: -124`, `scale: [0.33333334f, 1.0f, 1.0f]`, `default_background: 0b` in the
readback), both read-open and consistent with the parsed assertions; verdict in
`../_shared/evidence/gateways/shots-50204950697/verdict.txt`, PNGs deleted.

### Gaps left after this slice

The other three jar gear sets (iron, iron_with_diamond - named only by gateways this port
does not carry); the apothic attributes (unregistered at this pin); the discard/dim
pruning distinction; the pearl tooltip/size models; JEI/Jade/stats/advancements.

### Next slice

**The pearl's tooltip.** Gap line: "the pearl tooltip/size models" (gap 4 of the original
list; the models are size-driven and stay blocked by the one-item-property limit, the
tooltip is expressible). It fits `deep`: the pin ships a tooltip surface for item Parts
(`draw_tooltip_item_part`, `native_tooltip_component_draw`, the `fn tooltip(&self, stack,
batch)` component hook measured in the pin's `read_stack_tests.rs`), and the pearl already
has a Part. Upstream `NormalGateClient` appends the wave count, the entity list and the
summary to the pearl's tooltip. Concrete in-game assertion: open the inventory with the
pearl in a slot, `ctl screen` after selecting it, and parse the tooltip lines for the
endless/blaze pearl - the wave count line and the gateway name - plus a control pearl with
no gateway component carrying no such line; `SELFTEST=1` inverting the parsed line must
fail `EXIT:1`, all seven gateways green the same run. First step is the gate: confirm the
pin's tooltip Part signature and whether `ctl screen` carries tooltip text (else the
read-open frame is the visual corroboration with an exact line assertion).

## The pearl's tooltip (2026-12-19) - 0.2.24

The gate pearl's tooltip now carries the gateway's own lines, as upstream's
`GatePearlItem.appendHoverText` -> `NormalGateClient`/`EndlessGateClient.appendPearlTooltip`
does: the gateway name, the wave count (or, with shift, the wave's entities, modifiers and
rewards, expanded with the modifier keys), the penalties and rule changes (expanded with
control/alt), the key rewards, and for an endless pearl the base wave plus the modifier
summary or its details. **0.2.24**, **88,355 B**, sha256
`aec2d8c5d39a1d97ef043d243db717065b5841307a691e1d67dff5eacffb20bd`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`), byte-identical x2 hosted
(`BUILD_CMP=identical`). Registry verified at the gate via gh: `main` head 0.2.23, no open
gateways PR, so 0.2.24 was unused - an Update route for the publisher. Nothing published.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 14 frame(s), sha256 b3e10cc9db32d17e7faa79403f23eba16da11de3c4da16fc854c1ba37acb0752 131675631c05849e00a1bc99f73cab71b2bfe8eb341d17b77d79f825a910ad52 c050610c489624f123721c67c00b09a0bf7eb5a169a906b854463e95b9270b32 04680fa6e6ef428cd7d4ec9a466e1c969e7d6e7cb6e4ac328067858a4ef0197f 8448340ecda26d2f2189b1008bafad43d6b997c794f40ce60893ee80836a5f11 1e0310fdcf46a028bac1f1d2eebc77b7fec11b4c6cf64cbf3418893c47aa2b0b b3ffa4e16fe4c8716ead98bc26f154dee755a66f1cbcb9c6e6d0e9f8eaffea21 4de1634703aa5b908600d920f49562780f19ef51ef48671d00ffc18982a1e722 444187b51b6d76c25a83c2e6b94ca78f5411d1ddf3e9abe29e3a29b3c814cafb b79e1205ee8de5f3f3d27a27ba69a0c8460e09915c3b5124afa3ad2a33fa0a84 88354535320f50b9f80aca31698eb505b9441c68a8fddf64225d56b9e46a06a7 b5a3c6cbe7143e048d05b495bcedb627fc43dd3fe519f5c92621683891c3be40 d8fece5ed6381264e89188fa2c15ee7c44808611a35f0afc76afe4b1feaffded 413b82e6c3a151c1cc36220d644f47a8d91058b0cde66bd58e658fc6b665d59a, verdict recorded, PNGs deleted

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full run=50435757315 runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-tooltip/gate.log`)

- Scoped goal: the notes-tail `### Next slice` of 0.2.23 (the pearl's tooltip), quoted
  verbatim. The brief on disk (`var/migration/brief-slice-gateways-topup.md`) was rewritten
  for it; the notes tail governs on overlap (AGENTS.md: slice N+1 starts from the port's own
  gap list).
- `licence-gate.py gateways` -> `MIT status=ported -> dispatchable`, exit 0;
  `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an Update, never an
  Add`, exit 0; `precheck-mod.py` exit 3 (already ported: continue it).
- Merge state: `main` head 0.2.23 (GitHub + GitLab `mods/gateways.toml`), no open gateways PR
  or MR; 0.2.24 unused. No PR touched by this job.
- Manifest at the first gate 0.2.23; the delivered package was the 0.2.23 bytes (82,684 B
  `50c9bbbc…5628`). The successor session set 0.2.24 and the README before the runs; the
  final package is above.
- Jar re-derived: `ports/_shared/licence-cache/GatewaysToEternity-1.21.1-5.1.0.jar`, 168
  entries. Upstream read for the tooltip cites (`Shadows-of-Fire/GatewaysToEternity@73aa0726`,
  clone in `../_shared/upstream/gateways`): `GatePearlItem.getName/appendHoverText`,
  `NormalGateClient.appendPearlTooltip`, `EndlessGateClient.appendPearlTooltip`, the
  `tooltip.gateways.*` / `reward.gateways.*` / `failure.gateways.*` lang keys.

### Pin surface per part (pin checkout, all PRESENT)

- `ItemPart::tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>)`
  (`mod_api_generated.rs:10785`), `TooltipEvent { stack: &ItemStack, lines: &mut
  Vec<(Text, u32)> }` (`:11905-11908`), dispatched by `dispatch_tooltip` for the item's
  registered Parts.
- `ClientHost::modifiers() -> ClientModifiers` (`host/client_input.rs:96`) with
  `shift()`/`control()`/`alt()` (`client/types.rs:51-59`).
- The engine's tooltip geometry (`game/blocks/stations.rs:2279-2335`): text height 8 for one
  line, `8 + 2 + 10*(n-1)` for more, and the drawn frame extends 4 px past it on each side -
  so a box-height difference of 10 px IS one line.
- `ctl screen`/`ui` carry no tooltip text (measured: `ui` replies the open screen's widgets
  with id/kind/label/bounds/stack only, `ui_control.rs:84-107`, and there is no tooltip node),
  so the exact line text is pinned by the runtime unit tests and the in-game leg parses the
  drawn tooltip box from the frame instead.

### Landed

- `src/runtime.rs`: `TooltipColor` (upstream's chat colours + the gateway's own),
  `TooltipLine`, `TooltipKeys`, `display_name`/`gateway_name`/`loot_table_name`,
  `entity_text`/`reward_text`/`attribute_text`/`failure_text`, `rule_deviations`,
  `pearl_tooltip` for normal and endless definitions (the scroll index fixed at 0: the
  tooltip event carries no scroll state).
- `src/support.rs`: `Pearl::tooltip` reads the gateway id from the stack's
  `minecraft:custom_data.gateway`, resolves the definition, converts the keys from
  `host.modifiers()`, and pushes each `(Text::literal(text), tooltip_color(...))`;
  `tooltip_color` packs the pin's `hud::rgba` layout (alpha, blue, green, red) and uses the
  definition's own colour for the name line.
- Tests: 104 baseline intact -> **111 passed** (+7 runtime: normal default lines, endless
  base wave, shift expansion of a normal wave and of an endless modifier, control/alt
  expansion, the display-name casing, every carried definition names itself first).
  Clippy `-D warnings` clean, fmt clean.

### TDD red (hosted)

Run **50425482711** on a scratch branch (`test/github-actions-gateways-red`, deleted after):
fmt `EXIT:0`; unit compile `error[E0425]: cannot find function pearl_tooltip in module
runtime` / `error: could not compile gateways (lib) due to 1 previous error`, `EXIT:101`.
An earlier red attempt, 50423977107, failed fmt only (the `line` helper's struct literal);
fixed from rustfmt's own diff and re-run - it is not the TDD red.

### Hosted proof (50435757315, Groundbox `groundbox-2vcpu-ubuntu-2404`)

Ladder: fmt `EXIT:0`, clippy `EXIT:0`, `111 passed; 0 failed`. Package (twice, compared):
`PACKAGE_SIZE=88355`, `PACKAGE_SHA256=aec2d8c5…20bd`, `BUILD_CMP=identical`, `CHECK_EXIT=0`,
`FITS_EXIT=0`; check reads `gateways 0.2.24 (native-mod, format
native-1/7ec3f5b…/e59da90…, for 26.3)`, fits `7ec3f5b made for`. E2E default: **PASS +
`EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the endless pearl's shift expansion read 70px (7 lines), and the inverted
expectation said 6 (selftest, must fail)`. Logs mirrored at
`../_shared/evidence/github-actions-probes/gateways/run-50435757315/` and installed as
`../_shared/evidence/gateways/e2e-{default,selftest}.log`.

The tooltip leg, parsed exact in `e2e-default.log` (the world is frozen for the frames:
`/tick freeze`, and a two-frame guard reads `0x0` before any box is trusted; the box is the
largest changed region against an empty-slot base):

- `tooltip heights (GUI px): unbound 28 (shift 28), endless/blaze 87 (shift 157), emerald
  grove 97 (shift 137)`.
- shift changes nothing for the unbound pearl (28 = 28: the Part adds no line to it).
- every bound pearl is several lines taller than the unbound one (87/97 vs 28).
- shift expands the endless pearl by exactly **70 px (7 lines)** and emerald grove by
  exactly **40 px (4 lines)** - the unit-pinned line counts, measured from the drawn boxes.

Two hosted attempts preceded the green run, both harness defects (not product): run
50427838533 measured the animated background instead of the tooltip (146 px over a 1-line
box), and run 50431560672 froze the world but took the base frame from the pre-freeze frame
in flight, so every box saturated at 167; the fix is the flush frame plus the 0x0 static
guard. Logs and shots stay under `../_shared/evidence/github-actions-probes/gateways/` and
`../_shared/evidence/gateways/shots-<run>/`.

### Upstream defect check

None found. One recorded deviation: upstream puts the gateway name in the pearl's item name
(`gateways.gate_pearl` = "Gate Pearl - %s"), which a Part cannot change at this pin, so the
port emits the gateway name as its own tooltip line after the engine's name line.

### Coverage (delta)

| Family | Status |
|---|---|
| pearl tooltip lines through `ItemPart::tooltip` (gateway name, wave count) | tested (hosted: drawn box parsed) |
| shift expansion (entities/modifiers/rewards; endless modifier details) | tested (hosted: endless +7 lines, emerald +4) |
| control/alt expansion (penalties, rule changes) and key rewards | tested (unit: exact lines and colours) |
| unbound pearl adds no line (and shift adds none) | tested (hosted: 28 = 28) |
| the gateway name for all seven definitions | tested (unit) |
| the size-driven pearl model | not ported - blocked(one-item-property limit); the pin's `item_model_property` Part is the next gate |
| everything 0.2.23 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.24)

> **0.2.24 - the pearl's tooltip.** A gate pearl's tooltip now says what its gateway is:
> the gateway's name, how many waves it runs - or, holding shift, the wave's mobs, stat
> modifiers and rewards (endless pearls show their base wave and each endless modifier's
> details in turn) - the failure penalties and rule changes (expanded with control and
> alt), and the key rewards. Proven hosted: on a frozen world the drawn tooltip boxes read
> exact, shift expands the endless pearl by seven lines and emerald grove by four while the
> unbound pearl gains nothing, and the inverted SELFTEST fails on the endless expansion.
> All seven gateways and their earlier legs behave exactly as in 0.2.23.

### Gaps left after this slice

The pearl's size-driven model (the pin's `item_model_property` Part is the gate); the
tooltip's scroll index (the event carries no scroll state, so wave 1/modifier 1 only);
upstream's translated components (the port sends literal English); the endless HUD bar's
remaining-count direction; the gateway-colour tint on the portal plane; the custom gateway
renderer geometry, particles (no particle route at this pin) and loop sound; the gate entity
as the explosion's source; the non-persistent fallback when `remove_on_failure=false`;
`chanced`/`command` failure kinds; lives; apothic attributes (unregistered at this pin);
the discard/dim pruning distinction; JEI/Jade/stats/advancements.

### Next slice

**The pearl's size-driven model.** Gap line: "the pearl tooltip/size models" (the tooltip
half is closed above; the model half stayed open because the content API has one item
property). It fits `deep` and may now be expressible: the pin has an `ItemModelProperty`
Part (`mod_api_generated.rs:584`, `dispatch_item_model_property`) plus
`RegisterSelectItemModelProperty`/`RegisterRangeSelectItemModelProperty` hooks, so the
pearl's Part can answer a model property from the gateway's `Size` and select the jar's
small/medium/large pearl model. Concrete in-game assertion: give the pearls bound to a
Small, a Medium and a Large gateway, open the inventory, and parse each slot's item model
state (or read-open the frames) showing three different models while an unbound pearl shows
the default; `SELFTEST=1` inverting the parsed model index must fail `EXIT:1`, all seven
gateways green the same run. First step is the gate: confirm the `ItemModelProperty` Part
signature, how a content item declares the selectable models, and whether the model index is
readable through `ctl` (else the read-open frame is the corroboration with the unit's exact
index).

## The pearl's size-driven model (2026-12-19) - 0.2.25

The gate pearl's model now follows its gateway's Size, as upstream's
`GatewaySizeProperty` (`minecraft:select` on `gateways:size`) and its item definition do:
the small/medium/large textures are selected by the gateway's `Size`, and an unbound
pearl draws the large model (upstream answers `"large"` there; its definition's
fallback is the large model too). **0.2.25**, **94,764 B**, sha256
`d23e58d6c8f113e7527af546018cffe1672325560d8434c4e5cca179d26c33cc`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`), built twice byte-identical hosted
(`BUILD_CMP=identical`). Registry verified at the gate via gh: `main` head 0.2.23, open
`submit/gateways-0.2.24` PR #2970, so 0.2.25 was unused. Nothing published; no PR touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 2 frame(s), sha256 f0d6549af1cce698397b57994abf85ccd6f6beff837fce67300a5cfd007fb995 6b651f7bafc20510aea4c307001acb842e41ff02eac86fdfa6533c5c0fa62f41, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full run=50446621143); single backend: no other backend tried for the delivered run (this slice's earlier runs routed groundbox: 50441898602 red, 50442850430 first green)

### Gate (`../_shared/evidence/gateways-sizemodel/gate.log`)

- `licence-gate.py gateways` exit 0 (`MIT status=ported -> dispatchable`);
  `dispatch-gate.py gateways` exit 0 (`OURS on main (status=ported): publish an Update`);
  `precheck-mod.py` exit 3 (already ported, continue).
- Manifest 0.2.24 at the gate, the delivered package 88,355 B `aec2d8c5…20bd`; main head
  0.2.23, open PR #2970 for 0.2.24. Pin surface PRESENT (see the gate log): the
  `register_select_item_model_property` / `item_model_select_property` hooks with
  `ItemModelSelectPropertyEvent { property, stack, bundle_selected, value }`, the select
  node schema in `horizon-assets` (`{"type":"minecraft:select","property":…,"cases":[…],
  "fallback":…}`), and `is_select_property`. `ctl` carries **no** model readout
  (`ui_control` replies a slot as id/kind/bounds/enabled/stack only; no item-model command),
  so the drawn frame is the corroboration and the case is pinned by the unit tests.
- Jar re-derived: `GatewaysToEternity-1.21.1-5.1.0.jar`, 168 entries: one item id, three
  size models and three size textures (`med` 16x192 and `large` 16x256, both animated by
  their `.mcmeta`). Upstream 26.1.2 behaviour read at `73aa0726`:
  `client/GatewaySizeProperty.java` (the size name, `"large"` unbound),
  `client/GatewaysClient.java:56` (the registration), `assets/gateways/items/gate_pearl.json`
  (the select with fallback large) and the three models.

### Landed

- `src/runtime.rs`: `pearl_model(size: Option<Size>) -> &'static str` - the size's name as the
  item definition's `when` value, `"large"` for `None`.
- `src/support.rs`: `SIZE_PROPERTY = "gateways:size"` and `pearl_model(stack)` (the gateway id
  from `minecraft:custom_data`, its definition's Size; an unknown id is unbound).
- `src/lib.rs`: `register_select_item_model_property` pushes the property once at client
  start; `item_model_select_property` answers it for the pearl.
- Assets: `items/gate_pearl.json` is the jar's select (minus the gateway-colour tint, not
  carried), `models/item/gate_pearl_{med,large}.json`, and the jar's `gate_pearl_{med,large}.png`
  + `.mcmeta` carried byte-identical (sha256 `c96abfad…590` / `c9ce0f36…e9a`).
- Tests: 111 baseline intact -> **113 passed** (+2: the Size mapping and the unbound default).
- `horizon-mod.toml`/`Cargo.toml` 0.2.25; README moves the size models from the gap list to
  "What works" (the gateway-colour tint stays a gap).

### TDD red (hosted)

Run **50441898602** (`ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404`,
route-chosen) failed its unit leg exactly as intended: `error[E0425]: cannot find function
pearl_model in this scope` x4, `could not compile gateways (lib test) due to 4 previous errors`,
`EXIT:101`; fmt `EXIT:0`; e2e skipped by the `needs: ladder` gate. Baseline at the gate: 111 passing.

### Hosted proof (delivered: 50446621143, GitHub `ubuntu-24.04`; first green: 50442850430, Groundbox `groundbox-2vcpu-ubuntu-2404`)

The delivered bytes come from run **50446621143**, a re-run after a README-only commit to
the test branch (`prepare` does not copy `README.md`, so the first green package carried an
old one and `verify-sdk-package.py` refused it): code, tests and e2e legs are identical to
the first green run **50442850430**. Ladder (both runs): fmt `EXIT:0`, clippy `EXIT:0`
(0 warnings), `113 passed; 0 failed`. Package (twice, compared): `PACKAGE_SIZE=94764`,
`PACKAGE_SHA256=d23e58d6…c33cc`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`;
check reads `gateways 0.2.25 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`,
fits `7ec3f5b  made for`. E2E default: **PASS + `EXIT:0`**; inverted SELFTEST
**`EXIT:1`**: `FAIL: SELFTEST: the Small and Medium pearls differed by 999px (different
models), and the inverted expectation said they match (selftest, must fail)`. Logs mirrored
at `../_shared/evidence/github-actions-probes/gateways/run-50446621143/` (and
`run-50442850430/`) and installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

The model leg, parsed exact in `e2e-human.log` (`ctl ui` slot ids, then pixel diffs of the
drawn 16x16 slot areas in one frame; the delivered run): `model slots: unbound=slot-0
small=slot-3 medium=slot-2 medium2=slot-1 large=slot-4`; `model pixel diffs: unbound-large 0,
medium-medium2 0, small-medium 1008, small-large 1062, medium-large 1071` (the first green
run read 1053/1089 - the animated med/large textures' phase differs between runs; every
pair still differs and the equal pairs are exactly 0). The unbound pearl draws the same
model as the Large gateway, the two Medium gateways (endless/blaze and emerald_grove) draw the
same model, and every size pair differs. Frames read-open (2: default and SELFTEST) and
consistent with those diffs; verdict in
`../_shared/evidence/gateways/shots-50446621143/verdict.txt`, PNGs deleted.

### Upstream defect check

None found. One recorded deviation: the shipped 1.21.1 jar's item model has the small model as
its default (overrides only at size 1/2), while the 26.1.2 source answers `"large"` for an
unbound pearl and its definition's fallback is the large model; the port follows the readable
source (5.1.0 has no tag, the same reason every other behaviour was read at 26.1.2).

### Coverage (delta)

| Family | Status |
|---|---|
| pearl model selection by gateway Size (small/medium/large) | tested (hosted: three distinct drawn models; unit: the mapping) |
| unbound pearl draws the large model | tested (hosted: 0 px against the Large pearl; unit) |
| selection by size, not gateway (two Medium gateways) | tested (hosted: 0 px between endless/blaze and emerald_grove) |
| med/large textures carried byte-identical to the jar (animated) | tested (sha256 against the jar; the frames are what the diff sees) |
| pearl gateway-colour tint (`gateways:gateway_color` tint source) | not ported - the next slice |
| everything 0.2.24 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.25)

> **0.2.25 - the pearl's size-driven model.** A gate pearl now draws the small, medium or
> large pearl texture its gateway's Size selects (the `gateways:size` item model property),
> and an unbound pearl draws the large one, the way the original's `GatewaySizeProperty`
> selects among its three textures. Proven hosted by comparing the drawn inventory slots:
> two Medium gateways match each other, every size pair differs, and the inverted SELFTEST
> fails on the Small/Medium pair. The gateway-colour tint the original applies to the same
> models is not carried yet. All seven gateways and their earlier legs behave exactly as in
> 0.2.24.

### Gaps left after this slice

The pearl's gateway-colour tint (the jar's `gateways:gateway_color` tint source); upstream's
translated components (the port sends literal English); the tooltip's scroll index; the
endless HUD bar's remaining-count direction; the gateway-colour tint on the portal plane; the
custom gateway renderer geometry, particles and loop sound; the gate entity as the
explosion's source; the non-persistent fallback when `remove_on_failure=false`;
`chanced`/`command` failure kinds; lives; apothic attributes (unregistered at this pin); the
discard/dim pruning distinction; JEI/Jade/stats/advancements.

### Next slice

**The pearl's gateway-colour tint.** Gap line: "the pearl's gateway-colour tint (the jar's
`gateways:gateway_color` tint source)" above. The model already selects per size and each
upstream case carries `tints: [{"type":"gateways:gateway_color"}]`; the pin has
`RegisterColorHandlersEvent.ItemTintSources` (the `register_item_tint_source` hook and
`is_tint_source` in `horizon-assets`), so the pearl can be tinted by its gateway's `color`
field. Concrete in-game assertion: give pearls bound to two gateways with different colours
(e.g. emerald grove `#056608` and endless/blaze) plus an unbound one, open the inventory, and
parse the drawn slot's opaque pixel colours against the expected tinted palette of the
carried texture (the unbound pearl untinted), with `SELFTEST=1` inverting the parsed colour
failing `EXIT:1`, all seven gateways green the same run. First step is the gate: confirm the
tint-source hook's signature and how a 26.3 item definition declares a mod tint source.

## The pearl's gateway-colour tint (2026-12-19) - 0.2.26

The gate pearl is now tinted by its gateway's own colour, as upstream's
`GatewayColorTintSource` does: every model case and the fallback carry the
`gateways:gateway_color` tint source, a bound pearl answers `0xFF000000 | color`,
and an unbound one answers upstream's pale blue `0xFFAAAAFF`. **0.2.26**,
**95,962 B**, sha256
`5adb9d7c3e122e0be7cd4c04d16f0218de70d63ee65deacb9b88329b97ad0e19`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`), built twice byte-identical hosted
(`BUILD_CMP=identical`). Registry verified at the gate via gh: `main` head 0.2.24,
open `submit/gateways-0.2.25` PR #2996, so 0.2.26 was unused. Nothing published; no
PR touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 5 frame(s), sha256 08617ff1a285a58161a393e5f2475b8bd8a9e029edd0f499ad95808c2d02138f a6d92041d58a179a4b287c299cf59bfd6eb67ede025d4a566cd052058e9cf439 34e30ad5b4d2474bae5388228572574ed1221687568bc5b93fed3028885c2e18 1a797a1e596ef7cf7977af84e8cb986e0a0443b8fb87dae61d0948b430a6cdfd a01f7d28a33429eb3eedd1588bbc67beded2e4ac34b54407e77806673140a734, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried for the delivered run (the red run routed groundbox by capacity)

### Gate (`../_shared/evidence/gateways-tint/gate.log`)

- Scoped goal: the notes-tail `### Next slice` of 0.2.25 (the pearl's gateway-colour
  tint), quoted verbatim in the brief.
- `licence-gate.py gateways` -> `MIT status=ported -> dispatchable`, exit 0;
  `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an Update`,
  exit 0; `precheck-mod.py` exit 3 (already ported: continue it).
- Merge state: `main` head 0.2.24, open PR #2996 for 0.2.25; 0.2.26 unused.
- Manifest at the gate 0.2.25; the delivered package 94,764 B `d23e58d6…c33cc`.
- Jar re-derived: `GatewaysToEternity-1.21.1-5.1.0.jar`, the gate_pearl models and
  three size textures (+ med/large `.mcmeta`); the 1.21.1 jar has no tint (it uses
  `overrides`), so the tint is read from the 26.1.2 source as every other behaviour was.
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, clone re-read then
  deleted): `client/GatewayColorTintSource.java:15-30` (`0xFF000000 | color` bound,
  `0xFFAAAAFF` unbound), `client/GatewaysClient.java:51` (the registration),
  `assets/gateways/items/gate_pearl.json` (every case and the fallback carry
  `tints: [{"type":"gateways:gateway_color"}]`).
- Pin surface, all PRESENT at `7ec3f5b`: `register_item_tint_sources`
  (`RegisterItemTintSourcesEvent { sources: &mut Vec<String> }`) and
  `item_tint_source` (`ItemTintSourceEvent { source, config, stack, bundle_selected,
  color }`), horizon-assets `is_tint_source` + the model's `tints` decode to
  `Self::Mod`, and the GUI item renderer applying the baked tint (gui.rs
  `lit_color`). `ctl` has no tint readout, so the drawn slot pixels are the oracle.

### Landed

- `src/runtime.rs`: `pearl_tint(gateway: Option<u32>) -> u32` (the gateway's colour
  with an opaque alpha, `0xFFAAAAFF` unbound) and two tests (the mapping for three
  carried colours; the unbound default).
- `src/support.rs`: `COLOR_SOURCE = "gateways:gateway_color"` and
  `pearl_tint(stack)` (the gateway id from `minecraft:custom_data`, its definition's
  `color`; an unknown id is unbound).
- `src/lib.rs`: `register_item_tint_sources` pushes the source once at client start;
  `item_tint_source` answers it for the pearl.
- Assets: `items/gate_pearl.json` carries `tints: [{"type":"gateways:gateway_color"}]`
  on every case and the fallback (upstream's form).
- `tools/e2e.sh`: the model leg now compares the drawn slots' **item masks**
  (tint-independent: the shape against the slot's own background) instead of raw RGB,
  because the new tint legitimately changes the colours of one model; and a new tint
  leg measures the per-channel least-squares slope between pairs of pearls sharing
  one model (texture, light and frame cancel, so the slope is exactly the tint ratio)
  against the gateways' colours, with the SELFTEST inversion moved here (the unbound
  pearl's alternate claims hellish_fortress's red).
- `horizon-mod.toml`/`Cargo.toml` 0.2.26; README moves the tint to "What works".

### TDD red (hosted)

Run **50458460741** (`ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404`,
route-chosen): fmt `EXIT:0`; unit `EXIT:101` with exactly four `error[E0425]: cannot
find function pearl_tint in this scope` and `could not compile gateways (lib test)`;
e2e skipped by the `needs: ladder` gate. Baseline at the gate: 113 passing.

### Hosted proof (delivered: 50474265628, GitHub `ubuntu-24.04`)

The delivered run is the push-triggered twin of the branch head `f8c07eb` (gh-slice
dispatch resolved to it once the queue admitted). Ladder: fmt `EXIT:0`, clippy
`EXIT:0`, `115 passed; 0 failed` (113 baseline intact + 2 new). Package (twice,
compared): `PACKAGE_SIZE=95962`,
`PACKAGE_SHA256=5adb9d7c…ad0e19`, `BUILD_CMP=identical`, `CHECK_EXIT=0`,
`FITS_EXIT=0`; check reads `gateways 0.2.26 (native-mod, format
native-1/7ec3f5b…/e59da90…, for 26.3)`, fits `7ec3f5b  made for`. Deployed to
`ports/gateways/gateways.hmod` by `gh-slice.sh mirror`. E2E default: **PASS +
`EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the unbound pearl's colour matched its pale blue at cosine 0.99719 (inverted expectation: hellish red, cosine 0.88868), and the inverted expectation said it would match (selftest, must fail)`.
Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-50474265628/`
and installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

The tint leg, parsed exact in `e2e-human.log`: `tint ratios (name|measured
k_rgb|cos against the tints|cos against the alternate): blaze-slime|4.9921,1.4644,1.5928|1.00000|0.00000
blaze-enderman|2.4918,7.4181,1.2911|1.00000|0.00000
slime-enderman|0.4990,5.0654,0.8105|1.00000|0.00000
emerald-endless|0.0200,0.3996,0.0604|1.00000|0.00000
unbound-hellish|0.8268,2.5449,3.8685|0.99719|0.88868` - four bound pairs at
cosine exactly 1.00000 against the ratios of their gateways' colours (blaze
`#FFFF84`, slime `#33AE53`, enderman `#662266`, emerald `#056608`, endless
`#FFFF84`), and the unbound pearl's pale blue at 0.99719 while its alternate red reads
0.88868 (the two cosines are the pair's discrimination; the bound pairs are exact
because both slots share texture, light and frame). The model leg in the same run: `model mask diffs: unbound-large 0,
medium-medium2 0, small-medium 396, small-large 432, medium-large 234`.

Frames read-open (5, hashes in the `Visual:` line; verdict in
`../_shared/evidence/gateways/shots-50474265628/verdict.txt`, PNGs deleted): the
seven tinted pearls in a row with the unbound one pale blue, the same row in the
inverted run, the size-varied model row, the portal plane with its boss bar, and
the endless plate with its bar rows (`background: -124`, `scale: [0.33333334f,
1.0f, 1.0f]`, `default_background: 0b`).

Two earlier runs of this slice failed and were fixed (harness defects, not
product): 50459082032 (`unbound-large 1044` - the model leg compared raw pixels,
which a tint legitimately changes; now the item mask) and 50465562200 (the tint
leg's first form compared normalized summed pixel colours, which include the
slot shadow and lighting - cosines 0.35-0.64; now the per-channel slope over the
other slot's item mask, which cancels them). Both logs stay in the evidence tree.

### Coverage (delta)

| Family | Status |
|---|---|
| pearl tint by its gateway's colour (`gateways:gateway_color`, every definition) | tested (hosted: ratios at cosine 1.00000 on four bound pairs; unit: the mapping) |
| unbound pearl draws upstream's pale blue 0xFFAAAAFF | tested (hosted: unbound-hellish cosine 0.99719; unit) |
| the size-driven model still selects per Size under the tint | tested (hosted: item-mask diffs - unbound-large 0, medium-medium2 0, every size pair > 0) |
| SELFTEST inversion of the tint | tested (hosted, `EXIT:1` naming both cosines) |
| everything 0.2.25 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.26)

> **0.2.26 - the pearl's gateway-colour tint.** A gate pearl is now coloured by its
> gateway's own colour, the way the original's `GatewayColorTintSource` does: each
> pearl model carries the `gateways:gateway_color` tint source, a bound pearl
> answers the gateway's colour at full alpha, and an unbound one the original's
> pale blue. Proven hosted by parsing the drawn inventory slots: the per-channel
> colour ratio between pearls of one model matches their gateways' tint ratios, and
> the inverted SELFTEST fails on the unbound pearl's colour. All seven gateways and
> their earlier legs behave exactly as in 0.2.25.

### Gaps left after this slice

Upstream's translated components (the port sends literal English); the tooltip's
scroll index; the endless HUD bar's remaining-count direction; the gateway-colour
tint on the portal plane; the custom gateway renderer geometry, particles and loop
sound; the gate entity as the explosion's source; the non-persistent fallback when
`remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic
attributes (unregistered at this pin); the discard/dim pruning distinction;
JEI/Jade/stats/advancements.

### Next slice

**The `gates_defeated` statistic and the advancement trigger.** Gap line:
"JEI/Jade/stats/advancements" above. First step is the gate: inventory the jar's
statistic and advancement data (`data/gateways/advancement/*`, the statistic key
`Gateways.STAT_GATES_DEFEATED` in the source) and measure the pin's routes
(`Registrar::register_custom_stat` exists, `player_stat_award` and the
advancement hooks are stamped) plus how `ctl` can read a statistic or an earned
advancement back. The assertion is then: complete a gateway in game and parse the
player's `gates_defeated` count moving by exactly one and the first-completion
advancement appearing, with `SELFTEST=1` inverting the count, all seven gateways
green the same run; an unreadable statistic closes `blocked(<symbol>)` precise.

## The `gates_defeated` statistic and the `finish_gateway` trigger (2026-12-20) - 0.2.27

A completed gateway now earns every nearby player the `gates_defeated` custom statistic and
fires the `finish_gateway` advancement criterion with the completed gateway as its condition,
as upstream's `GatewayEntity.completeGateway` does. **0.2.27**, **99,361 B**, sha256
`e7e13b51a248a2b2027115b7ac0665421b283ab234977b12ae8657f01bdf6fa1`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`), built twice byte-identical hosted
(`BUILD_CMP=identical`). Registry verified at the gate via gh: `main` head 0.2.26
(blob `8018e2639a5cf4ba415a48f0e6b47bbf4321793d`) and no open `submit/gateways-*` PR, so
0.2.27 was unused. Nothing published; no PR touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 13 frame(s), sha256 959e5a98a85bd10591a05c4d743e46172675e24549022c1be42a58c0b8afb84f 25df8d41c00bef3fa929b6125ad94a39831df192e6b11e857ee07bc496bea1b0 12c1a845b5e6f5b72c03e33ce1b995f015209f2c5223f0ef18bd6a862555e13a 4897b9453240844d9e1e344a04c60609945e8584608076da02e3326e8ddba3d7 57f87e92c3e6a90bf862a12d537909b5cbb7d178372f2cca87119871e0a55c42 57f87e92c3e6a90bf862a12d537909b5cbb7d178372f2cca87119871e0a55c42 57f87e92c3e6a90bf862a12d537909b5cbb7d178372f2cca87119871e0a55c42 12e59f45edbae197ae9c78a5c42a10bfd6f4d5d13759244e134d448aa427b0af 49487da3911001ed6e10804d8daca62f4ac77f0e001a1cd8418d61e15d482163 4ed44860804aacdc57e4d6d3b42fde4b35e8b198402cb68814f6475b5ab66f88 39fb97e500db84884a6dee6d4565267d79538c6e452d1af46ed2468783cd358a 79021e2350731b69a910a83c94c973d62208141874f7748b9341434cf3aa7487 79021e2350731b69a910a83c94c973d62208141874f7748b9341434cf3aa7487, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-stats/gate.log`)

- Scoped goal: the notes-tail `### Next slice` of 0.2.26 (the `gates_defeated` statistic and
  the advancement trigger), quoted verbatim in the brief.
- `licence-gate.py gateways` -> `MIT status=ported -> dispatchable`, exit 0;
  `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an Update`, exit 0;
  `precheck-mod.py` exit 3 (already ported: continue it).
- Registry: `main` head 0.2.26, no open gateways PR; 0.2.27 unused.
- Manifest at the gate 0.2.26; the delivered package 95,962 B `5adb9d7c…ad0e19`.
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, re-read in place):
  `GatewayObjects.GATES_DEFEATED = R.custom("gates_defeated", Registries.CUSTOM_STAT,
  Gateways.loc("gates_defeated"))`, `Stats.CUSTOM.get(..., StatFormatter.DEFAULT)` in
  `Gateways.setup`, `FINISH_GATEWAY = R.criteriaTrigger("finish_gateway", new
  FinishGatewayTrigger())`, and `GatewayEntity.completeGateway`:
  `getEntitiesOfClass(Player.class, getBoundingBox().inflate(10 + leashRange)).forEach(p ->
  { p.awardStat(GATES_DEFEATED); if (p instanceof ServerPlayer sp) FINISH_GATEWAY.trigger(sp,
  getGateway()); })` on a `sized(2F, 3F)` entity.
- The jar/data carries **no advancement JSON** (`data/gateways/` has only `gateways/`,
  `gear_sets/` and `recipe/`; the source's datagen has no advancement provider), so upstream
  ships the trigger for pack authors; the e2e writes the advancement a pack author would.
- Pin surface, all PRESENT at `7ec3f5b`: `CustomStatsRegistrar::register_custom_stat`
  (`horizon-mod-api/src/parts/custom_stats.rs`: owns-namespace validation, `minecraft:` refused),
  `PlayerRef::award_stat(host, StatType::Custom, key, amount)` (`Player.awardStat`), the
  `player_stat_award` hook, `PlayerRef::trigger_criterion(host, trigger, Arc<dyn CriterionTest>)`
  (`SimpleCriterionTrigger.trigger`, `CriterionContext::conditions_json`), the
  `player_advancement_done`/`player_advancement_progress` hooks, and
  `PlayerRef::statistics()`/`advancements()` server readbacks.
- `ctl` readback routes measured: the scoreboard criterion
  `minecraft.custom:gateways.gates_defeated` parses only when the registry knows the stat
  (`horizon-client-core/src/scoreboard.rs:387` consults `minecraft:custom_stat`), so adding
  the objective is itself the registration assertion; and the selector
  `@s[advancements={gateways:e2e_finish_gateway=true}]` reads the earned criterion
  (`horizon-command/src/selector.rs` `AdvCondition::Done`).

### Landed

- `src/runtime.rs`: `STAT_GATES_DEFEATED` and `FINISH_GATEWAY_TRIGGER` (upstream's ids),
  `Rules::completion_reach` (`10 + leash_range`), `player_in_completion_box` (the 2x3
  gateway box inflated by the reach against a player's 0.6x1.8 box), `criterion_gateway`
  and `finish_gateway_matches` (upstream's `Instance.test`), with four tests.
- `src/support.rs`: `register_custom_stat(gateways:gates_defeated)` at registration;
  `FinishGateway` (`CriterionTest` reading `conditions_json`); `Effect::Completed` awards
  `StatType::Custom` +1 and fires `gateways:finish_gateway` for every online player in the
  completion box.
- `tools/e2e.sh`: the stat/advancement leg at the hellish completion - adds the stat
  objective, writes the `finish_gateway` advancement datapack into the world save, reloads,
  reads both back before/after, asserts exactly +1 and done, and the SELFTEST inversion
  moved here (the 0.2.26 tint inversion retired with its values recorded).
- `horizon-mod.toml`/`Cargo.toml` 0.2.27; README/description move stats/advancements to
  what works.

### TDD red (hosted)

Run **50540967652** (`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`,
the push-triggered twin of the branch head `3193234`): fmt `EXIT:0`; unit `EXIT:101` with
exactly the new symbols missing (`E0425` on `STAT_GATES_DEFEATED`, `FINISH_GATEWAY_TRIGGER`
and `player_in_completion_box`, `E0599` on `completion_reach`); e2e skipped by the
`needs: ladder` gate. Baseline at the gate: 115 passing.

### Hosted proof (delivered: 50549888272, GitHub `ubuntu-24.04`)

Ladder: fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), `118 passed; 0 failed` (115 baseline
intact + 3 new). Package (twice, compared): `PACKAGE_SIZE=99361`,
`PACKAGE_SHA256=e7e13b51…6fa1`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; check
reads `gateways 0.2.27 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, fits
`7ec3f5b made for`. Deployed to `ports/gateways/gateways.hmod` by `gh-slice.sh mirror`.
E2E default: **PASS + `EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: gates_defeated moved by 1, not 0 (the inverted expectation), so the statistic assertion can fail (selftest, must fail)`.
Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-50549888272/`
and installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

The stat leg, parsed exact in `e2e-human.log`:
`objective on the custom stat: … Created new objective [gates_stat]`,
`enabled datapacks: … [file/gateways-e2e (world)]`,
`before the completion: gates_defeated=0, e2e_finish_gateway=0`,
`after the completion: gates_defeated=0 -> 1 (delta 1), e2e_finish_gateway=0 -> 1`.
The seven-carried-gateway run around it is the same PASS line 0.2.26 proved (its
SECTION list unchanged: emerald grove, blaze, slime, enderman, overworldian nights,
hellish fortress, endless blaze, failures, plate bars, displays, tooltip, models, tints).

One earlier run of this slice failed and was fixed (harness defect, not product):
**50543009480** was ladder-success and e2e-failure only because my SELFTEST FAIL line
lacked the workflow's `(selftest, must fail)` marker, so the retry loop rejected it; its
e2e already read `gates_defeated=0 -> 1 (delta 1), e2e_finish_gateway=0 -> 1` and the
default leg PASS + `EXIT:0`, and its package was the same 99,361 B `e7e13b51…` (only
`tools/e2e.sh` changed afterwards). Its log stays in the evidence tree.

Frames read-open (13, hashes in the `Visual:` line; verdict in
`../_shared/evidence/gateways/shots-50549888272/verdict.txt`, PNGs deleted): the portal
plane display under its boss bar (maximum 5), the plate-bar display NBT (scale
`[0.33333334f, 1.0f, 1.0f]`, background `-124`, `default_background: 0b`), the pearl
model row at differing sizes, the tint row at differing colours, the frozen-world base
triptych (three identical hashes), the emerald tooltip collapsed and shift-expanded, the
endless tooltip collapsed and shift-expanded, and the unbound pearl's tooltip with and
without shift (identical hashes: nothing added).

### Upstream defect check

None found. The port reproduces `completeGateway` exactly (same box, same stat, same
criterion with the gateway condition). The missing advancement data is not a defect:
upstream registers the trigger for pack authors to use and ships none itself, so the
e2e's advancement file is harness data, not carried content.

### Coverage (delta)

| Family | Status |
|---|---|
| `gateways:gates_defeated` registered as a `minecraft:custom` stat | tested (hosted: the stat objective's criterion parses - registration - and the count reads back) |
| a completion awards it exactly once to a player in the completion box | tested (hosted: `0 -> 1`, delta exactly 1, at the hellish completion with the player 12 blocks out) |
| the completion box is `10 + leash_range` around the 2x3 gateway | tested (unit: the four faces, tight leash, the e2e stance) |
| `gateways:finish_gateway` fires with the completed gateway's condition | tested (hosted: the selector reads the criterion done after the completion; unit: the matching) |
| a criterion for another gateway does not match | tested (unit) |
| SELFTEST inversion of the statistic | tested (hosted, `EXIT:1` naming the delta) |
| everything 0.2.26 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.27)

> **0.2.27 - the `gates_defeated` statistic and the `finish_gateway` trigger.** A completed
> gateway now counts on each nearby player's `gates_defeated` statistic, exactly as the
> original's `completeGateway` does, and fires its `finish_gateway` advancement criterion
> with the gateway as the condition, so a pack's advancement on it completes with its
> toast and rewards. "Nearby" is the original's box: the gateway's own box grown by ten
> blocks plus its leash range. Proven hosted in game: the statistic's scoreboard
> criterion parses (it only exists once the mod registers it), the advancement written
> by the harness completes at the gateway's completion, and the count moves by exactly
> one; the inverted SELFTEST fails on that count. All seven gateways and their earlier
> legs behave exactly as in 0.2.26.

### Gaps left after this slice

Upstream's translated components (the port sends literal English); the tooltip's scroll
index; the endless HUD bar's remaining-count direction; the gateway-colour tint on the
portal plane; the custom gateway renderer geometry, particles and loop sound; the gate
entity as the explosion's source; the non-persistent fallback when
`remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic attributes
(unregistered at this pin); the discard/dim pruning distinction; JEI/Jade integration
(jei and jade are themselves ports by other authors upstream, so they are not ours to
write - record that ruling when the row is closed).

### Next slice

**The discard/dim pruning distinction.** Gap line: "the discard/dim pruning
distinction" above. `GatewayEntity.isValidRemoval` counts a wave mob as defeated only for
`KILLED`, or `DISCARDED` when `allow_discarding`, or `CHANGED_DIMENSION` when
`allow_dim_change`; the port prunes on any disappearance, and `entity_leave_level` (the one
hook that hears removal) carries no reason, so the slice must first gate whether a reason
is derivable in game. The concrete assertion: open `emerald_grove` (both rules false),
teleport one wave mob to the overworld with `execute in minecraft:overworld run tp`, kill
the rest, and assert the wave does **not** complete and the bar still counts it
(`ctl entities` one short of the bar's enemies readback); then `/kill` the remaining
mob and assert the wave completes and pays, the `KILLED` differential. Repeat on
`overworldian_nights` (`allow_discarding=true`) with a mob removed by `kill @e` after a
save-quit (despawn) and assert it **does** count. If no removal reason can be observed,
the slice closes `blocked(<exact symbol>)` with the gate evidence.

## The discard/dim pruning distinction (2026-12-20) - 0.2.28

A wave mob that is gone is no longer counted as defeated just because it is gone: a
death always counts, a discard only when the gateway allows discarding, and a dimension
change only when it allows that, as upstream's `GatewayEntity.isValidRemoval` decides.
The pin exposes no removal reason on `entity_leave_level`, so the cause is taken from
the hooks that do hear one: `mob_died` (a death) and `entity_travel_to_dimension` (a
level change). **0.2.28**, **102,208 B**, sha256
`538006d8ec8456dc516099f8fae24d0046345941d02e1289ef65192e4aa4abbe`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`), built twice byte-identical hosted
(`BUILD_CMP=identical`). Registry verified at the gate via gh: `main` head 0.2.27
(published 2026-12-20) and no open `submit/gateways-*` PR, so 0.2.28 was unused.
Nothing published; no PR touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 13 frame(s), sha256 08af2c80efdbc1104a7324c2d8a52fe0feca2eb538b13c40498e47b37f27fdf5 2b50be8bbeab8df2f79b9d0a5ce36906641b65851430bad39d45e4c8249b4c89 550f7de3e459dafe4d83082c02d3af9774ccfce1ec41056da7db1c93102fa140 29927b0bea16f55cb1739743a2969a989f68d20aa3b902c609071a4dbef3cca7 9b7dde53fa246b63a78b6cd8e0462aefe0f176b5ea3679f79e962e4e7b26c71a 9b7dde53fa246b63a78b6cd8e0462aefe0f176b5ea3679f79e962e4e7b26c71a 9b7dde53fa246b63a78b6cd8e0462aefe0f176b5ea3679f79e962e4e7b26c71a c6e238c0ca903f542f8ffe60ebf2b39ecfdaff46fa2bfd9f4c68b1970876054f 039ac43deca029755eccc71598ac5381d37f4bce1c0bdbf7a5c22c00cf56c4e2 68aec3a2978d23a61ded624ec9145254ad69973253a22e3578d9b7874610d4d7 2833030ce3837af96e34a3958dbfc581541565731aaf9e3fdfd554d16735f003 91bcd5b369e3fb2ba0f30d22854acef1433e96fe4e427197e07a37edfab85307 91bcd5b369e3fb2ba0f30d22854acef1433e96fe4e427197e07a37edfab85307, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-pruning/gate.log`)

- Scoped goal: the notes-tail `### Next slice` of 0.2.27 (the discard/dim pruning
  distinction), quoted verbatim in the brief.
- `licence-gate.py gateways` -> `MIT status=ported -> dispatchable`, exit 0;
  `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an Update`, exit 0;
  `precheck-mod.py` exit 3 (already ported: continue it).
- Registry: `main` head 0.2.27 (published 2026-12-20), no open gateways PR; 0.2.28 unused.
- Manifest at the gate 0.2.27; the delivered package 99,361 B `e7e13b51…6fa1`.
- Pin surface, measured (gate.log has the exact greps): `EntityLeaveLevelEvent` is
  `{dimension, entity, kind}` - **no removal reason**; `RemovalReason` appears only as the
  input of the `entity_remove` write and as the enum itself, never on a read; one leave
  event merges "died, despawned, picked up, burnt, blown up, gone through a portal,
  unloaded" (`native_entity_leave_level`'s own comment). The causes that ARE hearable:
  `mob_died` (`entity, kind, killer, damage_type, weapon`), `entity_travel_to_dimension`
  (`entity, dimension, cause, cancelled`) and `entity_join_level` (`loaded_from_disk`).
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, re-read in place):
  `GatewayEntity.tick` keeps `enemies = currentWaveEntities.filter(e -> e.getHealth() > 0
  && !isValidRemoval(e.getRemovalReason()))`, and every 20 ticks fails
  `ENTITY_LEFT_DIMENSION` on a `CHANGED_DIMENSION` enemy and `ENTITY_DISCARDED` on a
  `DISCARDED` one.

### Landed

- `src/runtime.rs`: `Rules.allow_dim_change` (the codec default false, a tooltip
  deviation line), `Gate.killed`/`Gate.left_dimension` markers with `mark_killed`/
  `mark_left_dimension`, and the tick's prune: a killed mob always goes, a
  dimension-left mob goes only when the rule allows it, any other gone mob only when
  `allow_discarding`; a mob back in the level clears its stale dimension marker. Three
  new tests; the older tests that modelled a death as a bare disappearance now mark it
  (`kill_all`/`kill_down_to`).
- `src/support.rs` + `src/lib.rs`: the `mob_died` and `entity_travel_to_dimension`
  listeners mark the gate that tracks the id.
- `tools/e2e.sh`: the discard/dim probes at the end - a dimension-changed zombie is
  held (bar reads it, no hay), a peaceful discard is held on emerald_grove, and the same
  discard completes overworldian_nights' wave.
- `horizon-mod.toml`/`Cargo.toml` 0.2.28; README moves the line to what works.

### TDD red (hosted)

Run **50648415019** (push twin of the branch head `480ec12`): fmt `EXIT:0`; unit
`EXIT:101` with exactly the new symbols missing (`E0599` on `mark_killed` and
`mark_left_dimension`, `E0609` on `allow_dim_change`); e2e skipped by the `needs: ladder`
gate. Baseline at the gate: 118 passing.

### Hosted proof (50668398447, GitHub `ubuntu-24.04`)

Ladder: fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), `121 passed; 0 failed` (118
baseline intact + 3 new). Package (twice, compared): `PACKAGE_SIZE=102208`,
`PACKAGE_SHA256=538006d8…abbe`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`;
check reads `gateways 0.2.28 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`,
fits `7ec3f5b made for`. Deployed to `ports/gateways/gateways.hmod` by `gh-slice.sh mirror`.
E2E default: **PASS + `EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: gates_defeated moved by 1, not 0 (the inverted expectation), so the statistic assertion can fail (selftest, must fail)`.
Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-50668398447/`
and installed as `../_shared/evidence/gateways/e2e-{default,selftest}-50668398447.log`.

The three probe legs, parsed exact in `e2e-human.log`:
- dimension change on emerald_grove: the tagged zombie teleported to the overworld
  (`Teleported Zombie to 200.500000, 100.000000, 200.500000`), the four arena zombies
  died, and `after the four arena zombies died: bar enemies 1, hay 0 -> 0` - the mob
  that left is still an enemy, and the wave did not pay. The held gate was then
  abandoned and failed with no nearby player (`There are no custom bossbars active`).
- peaceful discard on emerald_grove: `after the peaceful discard: zombies 0, bar
  enemies 5, hay 0 -> 0` - five mobs gone from the world, all five still enemies.
- the same discard on overworldian_nights: `the bar after the peaceful discard ->
  ... [Gateways: gateways:overworldian_nights [gateways:gateway] Wave 2 starting in
  18.1s]` - with `allow_discarding` the wave completed.

Two earlier runs of this slice failed and were fixed (recorded, logs kept): **50650439939**
had a real product bug the new tests caught - the prune predicate returned the rule
itself instead of its negation, so the two hold tests failed (`left: (1, 5) right: (0, 5)`
and `left: 2 right: 0`); fixed and re-run. **50657096384** was ladder-success and
e2e-failure: the dimension-changed mob was correctly held, but a cross-dimension
teleport recreates the entity with a new id at this pin, so its death never released the
held wave - the probe was restructured to abandon the held gate rather than complete it.
**50665131573** was e2e-failure on probe setup (the arena fills ran in unloaded chunks and
the tag box was centred on the wrong arena); both fixed.

Frames read-open (13, hashes in the `Visual:` line; verdict in
`../_shared/evidence/gateways/shots-50668398447/verdict.txt`, PNGs deleted): the portal
plane display under its boss bar (maximum 5), the plate-bar display NBT (scale
`[0.33333334f, 1.0f, 1.0f]`, background `-124`, `default_background: 0b`), the pearl
model row at differing sizes, the tint row at differing colours, the frozen-world base
triptych (three identical hashes), the emerald tooltip collapsed and shift-expanded, the
endless tooltip collapsed and shift-expanded, and the unbound pearl's tooltip with and
without shift (identical hashes: nothing added).

### Upstream defect check

None found. The port now decides a gone mob as upstream does for the cases the pin can
tell (death, dimension change) and takes the discard rule for the rest. The one
deliberate difference: upstream fails at once with `ENTITY_DISCARDED` /
`ENTITY_LEFT_DIMENSION`; the port holds and fails later on the wave timer (no
`ENTITY_DISCARDED` line at all, and `ENTITY_LEFT_DIMENSION` is not added). The
cross-dimension teleport's id change is a pin behaviour, not a port defect.

### Coverage (delta)

| Family | Status |
|---|---|
| a dead wave mob counts whatever the rules (dropped at death, before removal) | tested (unit; the hosted e2e clears every wave by death) |
| a dimension-changed mob is held while `allow_dim_change` is false | tested (unit + hosted probe: bar 1, no hay) |
| a dimension-changed mob counts when `allow_dim_change` is true | tested (unit) |
| a discarded mob is held while `allow_discarding` is false | tested (unit + hosted probe: bar 5, no hay) |
| a discarded mob counts when `allow_discarding` is true | tested (unit + hosted probe: wave 2 started) |
| a mob back in the level clears its stale dimension marker | tested (unit) |
| the exact removal reason (DISCARDED vs UNLOADED) | blocked(RemovalReason not exposed on entity_leave_level) - an unload is counted as a discard when the rule allows it |
| everything 0.2.27 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.28)

> **0.2.28 - wave mobs are accounted for by rule.** A wave mob that dies always
> counts, exactly as before; a mob that disappears without dying now keeps the
> wave open unless the gateway allows discarding, and a mob that left for another
> dimension follows the gateway's own dimension rule (both default off, as the
> original's `GateRules` does). Proven hosted in game: a zombie teleported to the
> overworld still counted as an enemy and the wave did not pay; a peaceful-mode
> discard was held on emerald grove, while the same discard completed
> overworldian nights' wave, whose definition allows discarding. The exact removal
> reason is still not exposed by the pin, so a chunk unload is counted like a
> discard when discarding is allowed. All seven gateways and their earlier legs
> behave exactly as in 0.2.27.

### Gaps left after this slice

Upstream's translated components (the port sends literal English); the tooltip's scroll
index; the endless HUD bar's remaining-count direction; the gateway-colour tint on the
portal plane; the custom gateway renderer geometry, particles and loop sound; the gate
entity as the explosion's source; the non-persistent fallback when
`remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic attributes
(unregistered at this pin); the exact removal reason (`DISCARDED` vs `UNLOADED`, and the
`ENTITY_DISCARDED`/`ENTITY_LEFT_DIMENSION` failure lines); JEI/Jade integration
(jei and jade are themselves ports by other authors upstream, so they are not ours to
write - record that ruling when the row is closed).

### Next slice

**Upstream's translated components.** Gap line: "Upstream's translated components (the
port sends literal English)" above. The port's failure lines and boss-event names are
literals (`FailureReason::text` returns English strings, `boss_bar_name` formats with
`Text::literal`), while upstream sends `Component.translatable("error.gateways.*")` and
the carried `assets/gateways/lang/en_us.json` already holds those keys. It fits the tier
(deep, but this is a text/registration surface, no new entity work) and the pin has
`Text::translate` and the content lang route. In-game assertion: after a timed-out gate,
`ctl messages` reads the carried English line for `error.gateways.wave_elapsed`; then a
resource pack overriding that key with a marker string is loaded and the same failure
reads the marker - the line is a translation key, not a literal.

## Upstream's translated components (2026-12-21) - 0.2.29

The failure lines are now translation components carrying the jar's `error.gateways.*`
keys instead of English literals: the carried `assets/gateways/lang/en_us.json` resolves
them, so a resource pack can change a line - proven hosted by overriding
`error.gateways.wave_elapsed` with a marker pack and reading the marker back from the
same timed-out gate. The pearl's open refusal for a gateway that does not fit is the
same kind (`error.gateways.no_space`). **0.2.29**, **102,945 B**, sha256
`440cd1b27356ed13d8fe89a80cd09f89fcc4347f6a3512f5495a1aaeb0e38c06`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`), built twice byte-identical hosted
(`BUILD_CMP=identical`). Registry verified at the gate via gh: `main` head 0.2.27
(blob `ee77366a…742c`) and open `submit/gateways-0.2.28` PR #3442, so 0.2.29 was unused.
Nothing published; no PR touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 13 frame(s), sha256 4e2eba96bcc0834670f2f2fee07f15378fea3519f20076a4fb6f8fc0ae3e5be8 91179a2475c940b84d564d714af5c9d5dc3defd793138561acf8144534e996e1 7c44a7c341b3db304bfcba0ef3eeb15e9ef3ed39cbabe6866010fced6dc4299c 6625a06a10ee4fb1aad1f3376175e0f05aea774ae1d9b78331099a6fa32b91a0 83263e4e3c2b6a8bdf62bf173282f7863c9123bce34d34ad6e5696d4b99e33a8 83263e4e3c2b6a8bdf62bf173282f7863c9123bce34d34ad6e5696d4b99e33a8 83263e4e3c2b6a8bdf62bf173282f7863c9123bce34d34ad6e5696d4b99e33a8 2eb1cbd86b8e2ce6fcdfec3e9204b3eebc78d79b3a6578cb5f406310046f105d 14c7a200387d0bded7cd037bb0b4c4e6a125be63fb23609e4796bcb23435a253 e12886f05573c8dc36f9b9b01fcd08b6109c3b3e256bf1ee683d862870278450 9a960bb3e6bdbea4c11dee6cb3580bd56872505368b15f0c916941d2069ee8fc 420b254d4f7349b4a710eb67786dddd105b5ad29eaa71a867ca5fb66d334006e 420b254d4f7349b4a710eb67786dddd105b5ad29eaa71a867ca5fb66d334006e, verdict recorded, PNGs deleted

CI: backend=github (push-triggered workflow runs 50679410587 red, 50680308122 green on ubuntu-24.04; the dispatch attempt printed ROUTE_DECISION backend=github kind=ladder runner_label=ubuntu-24.04 and was refused at the queue-backlog admission gate, so the push twin was used); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-0.2.29/gate.log`)

- Scoped goal: the notes-tail `### Next slice` of 0.2.28 (upstream's translated
  components), quoted verbatim in the brief.
- `licence-gate.py gateways` -> `MIT status=ported -> dispatchable`, exit 0;
  `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an Update`,
  exit 0; `precheck-mod.py` exit 3 (already ported: continue it).
- Registry: `main` head 0.2.27 (`mods/gateways.toml` blob `ee77366a…`), open PR #3442
  (`Update gateways 0.2.28`), so 0.2.29 was unused in main and open PRs. No PR touched.
- Manifest at the gate 0.2.28; the delivered package 102,208 B `538006d8…abbe`.
- Jar census: `GatewaysToEternity-1.21.1-5.1.0.jar`'s `assets/gateways/lang/en_us.json`
  carries `error.gateways.{no_space,wave_failed,too_far,wave_elapsed,entity_discarded,
  no_nearby_player,out_of_lives}`; the port's carried copy is byte-identical (`diff`).
- Upstream (`Shadows-of-Fire/GatewaysToEternity` @73aa0726, cloned in place):
  `GatewayEntity.java:671-677` (the `FailureReason` enum with its `error.gateways.*`
  `langKey`s), `:685-687` (`getMsg` = `Component.translatable(langKey)` with RED and
  UNDERLINE), `:350` (sent to the summoner on failure); `GatePearlItem.java:74`
  (`error.gateways.no_space`).

### Pin surface per part (pin checkout, all PRESENT)

- `mod_api::text::Text::translate(key, arguments)` (`horizon-mod-vocab/src/text/mod.rs:224`)
  and the mod-text -> engine conversion (`api_text.rs`, the translatable node keeps its key).
- `PlayerRef::tell` (already used by this port) and `CommandDispatcher::feedback` (the
  command's answer), both taking a component.
- The content lang route: a content mod's `assets/<id>/lang/en_us.json` is a lazy layer the
  client resolves against, and a selected resource pack overrides the asset view
  (`docs/modpacks.md`, content mods section).
- `horizon-ctl options-set resourcePacks <json>` sets the selection and reloads packs as the
  options screen does (`horizon-client/src/game/interface/options.rs:113`).
- Not expressible: a mod-built `TextStyle`. It is `#[non_exhaustive]` with no constructor
  (`text/mod.rs:107,356`), so the message's red/underline style is not carried (deviation).

### Landed

- `src/runtime.rs`: `FailureReason::key()` answers upstream's lang key per reason
  (`error.gateways.wave_failed|too_far|wave_elapsed|no_nearby_player`); `text()` is gone.
- `src/support.rs`: `say_text`/`note_text` send a component (`say`/`note` keep the literal
  form for the port's own lines); `failure_message(reason)` builds the translatable;
  `open_error_text(error)` answers `error.gateways.no_space` for `NoSpace` and the port's
  spacing line for `Spacing`; `Effect::Failed`, both pearl refusals and the command's
  refusal use them.
- `tools/e2e.sh`: after the lightning leg, the English `error.gateways.wave_elapsed` line
  is read, a `file/gateways-e2e-marker` pack (format 97.1) overriding that key is selected
  through `ctl options-set resourcePacks`, and a second timed-out gate's line must read
  the marker. The PASS line names it.
- Tests: 121 baseline intact -> **123 passed** (+2 net: the reason-key pin, the
  translatable failure message; the open-refusal pin was rewritten in place). Clippy
  `-D warnings` clean, fmt clean.
- `horizon-mod.toml`/`Cargo.toml` 0.2.29; README names the translated failure line.
- Deviations: the message carries no red/underline style (above); the `boss.gateways.*`
  status lines stay rendered English - the pin's translation formatter substitutes only
  `%s`/`%1$s`/`%%` (`text/mod.rs:3,1292-1300`, a `%d` is malformed and shown verbatim)
  while the jar's templates use `%d`, and upstream itself draws them from
  `Component.literal(I18n.get(...))` (`GatewayRenderer.java:115-125`,
  `NormalGateClient.java:157-165`); the tooltip lines and the named mobs' `CustomName`
  remain literal English (their next slice).

### TDD red (hosted)

Run **50679410587** (push twin of head `1a701c6`, `ROUTE_DECISION` of the refused
ladder dispatch: `backend=github kind=ladder runner_label=ubuntu-24.04`): fmt `EXIT:0`;
unit `EXIT:101` with exactly the new symbols missing - `E0599` no method `key` on
`FailureReason` (x4), `E0425` `open_error_text` (x2) and `failure_message` (x1),
`could not compile gateways (lib test) due to 7 previous errors`. A first attempt
(50678538907) failed fmt only on the new test's line wrapping; reformatted from
rustfmt's own diff, then re-run - it is not the TDD red.

### Hosted proof (50680308122, GitHub `ubuntu-24.04`)

Ladder: fmt `EXIT:0`, unit `123 passed; 0 failed`, clippy `EXIT:0` (0 warnings).
Package (twice, compared): `PACKAGE_SIZE=102945`,
`PACKAGE_SHA256=440cd1b2…38c06`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`;
check reads `gateways 0.2.29 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`,
fits `7ec3f5b  made for`. Deployed to `ports/gateways/gateways.hmod` by
`gh-slice.sh mirror`. E2E default: **PASS + `EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: gates_defeated moved by 1, not 0 (the inverted expectation), so the
statistic assertion can fail (selftest, must fail)` (the 0.2.27 stat inversion stays
live; this slice's marker assertion is fail-capable by its own differential, below).
Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-50680308122/`
and installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

The marker legs, parsed exact in `e2e-transcript.log`:

- `the English line before the pack: 'Wave Timer Expired'` (the carried lang resolves the
  key - the port sends it).
- `options-set resourcePacks -> {"key":"resourcePacks","ok":true,"option":{"type":"list","value":["file/gateways-e2e-marker"]}}`.
- `failure line with the marker pack: 'GATEWAYS-E2E-MARKER'` - the same failure line,
  now the pack's value for the same key.

The differential is the proof: the identical scenario reads the carried English without
the pack and the marker with it, so a literal would fail the second read. No earlier leg
changed: the same run is PASS + `EXIT:0` with every 0.2.28 leg green.

### Coverage (delta)

| Family | Status |
|---|---|
| failure reason lines are the jar's `error.gateways.*` translation keys | tested (hosted: English before, marker after the pack) |
| the resource pack overrides the mod's carried lang for that key | tested (hosted: `file/gateways-e2e-marker` selected, marker read) |
| the pearl's no-space refusal is `error.gateways.no_space` | tested (unit: the key; not driven in game - upstream's key, same route) |
| the reason -> key mapping of all four carried reasons | tested (unit) |
| the message's red/underline style | not carried (no mod-built `TextStyle` at this pin; deviation stated) |
| `boss.gateways.*` status lines as translation keys | blocked(the pin's formatter substitutes only %s; the jar's templates use %d) - rendered English kept, as upstream draws it from `I18n` |
| the tooltip lines and the named mobs' `CustomName` | not ported - literal English (next slice) |
| everything 0.2.28 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.29)

> **0.2.29 - the failure lines are translation components.** When a gateway implodes,
> its message now carries the original's `error.gateways.*` key instead of an English
> string, so the carried language file resolves it - and a resource pack can change it:
> proven hosted by overriding `error.gateways.wave_elapsed` with a marker pack and
> reading the marker back from the same timed-out gate, after the English line read
> without it. The pearl's no-space refusal is the same kind. All seven gateways and
> their earlier legs behave exactly as in 0.2.28.

### Gaps left after this slice

The message's red/underline style (no mod-built `TextStyle`); the `boss.gateways.*`
status lines as keys (the pin formats only %s); the tooltip lines and the named mobs'
`CustomName` as components; the tooltip's scroll index; the endless HUD bar's
remaining-count direction; the gateway-colour tint on the portal plane; the custom
gateway renderer geometry, particles and loop sound; the gate entity as the explosion's
source; the non-persistent fallback when `remove_on_failure=false`; `chanced`/`command`
failure kinds; lives; apothic attributes (unregistered at this pin); the exact removal
reason (`DISCARDED` vs `UNLOADED`); JEI/Jade integration.

### Next slice

**The named wave mobs' translatable `CustomName`.** Gap line: "the tooltip lines and
the named mobs' `CustomName` as components" above. The jar carries the exact NBT:
`emerald_grove.json` wave 4's zombie villager has
`CustomName: "{\"translate\":\"name.gateways.necrotic_farmer\",\"color\":\"red\"}"`
while the port summons a plain `Necrotic Farmer` string; the pin reads `CustomName` from
the summon compound, so the fix is carrying the jar's component verbatim. Concrete
in-game assertion: open `gateways:emerald_grove` by command, wait for wave 4 and parse
`ctl command 'data get entity @e[type=minecraft:zombie_villager,limit=1] CustomName'` -
it reads the `name.gateways.necrotic_farmer` translate component (a plain-named control
mob reads a literal), and with a resource pack overriding that key the rendered name
above the mob changes in a read-open frame; `SELFTEST=1` inverting the parsed component
must fail `EXIT:1`, all seven gateways green the same run.

## Named wave mobs' CustomName component (2026-12-21) - 0.2.30

The named wave mobs' `CustomName` is now the jar's text component instead of a plain English
string: the 11 named entries across five carried definitions read
`{"translate": "name.gateways.<mob>", "color": "<colour>"}` from the jar, and the summon
compound carries them as an NBT compound (the pin parses a compound as a component and a
string as legacy text) with the jar's `CustomNameVisible: 1` on every named mob, not only a
burning one. The carried lang file resolves the names and a resource pack can override them.
**0.2.30**, **104,610 B**, sha256
`1a598eb4f98abd984b234b3ed877f2b102baecdf8e37e5983dadaa986217b57a`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`). Registry verified at the gate:
main head 0.2.27 (blob `ee77366a…`), open PR #3442 carries 0.2.28+0.2.29, so 0.2.30 was unused.
Nothing published by this slice.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

Visual: screenshots read-open 13 frame(s) (15 captured; the two base duplicates are byte-identical), sha256 1a259ed4959dd89cb59452e13d8a8862e9c6e3e3a7e7479f0396e0d8241f5232 aa247872a72fd393a4a40f985ee7d9abe1802ea7ac9f2f94594b10e0c454d480 c5510980321d0d335d1ba1220920c0867ce200e1c126d2f9fdabb478035c1a8a 711a854d7e0444671bddf47aa4c27006140aba615c19a7cb715bdfbfe88833f3 1d94b89f9a86a09f8a17ac7e134b028e557a5b7620ee10dec7494e99fca15415 0bbbed1f1e5587c895a372d31b337ec07469493f76f1cc1cc4cace37466db3bf 7910165d0a94316e2847a29a7b319d6dc287edc154225422787c33636c291496 366e5acb7104866813d707ddc2c660c32a3dfd210152a4fedaafaceaeb72a6e4 d08d96664d90afe721943938331119a59de69e8fd2d5add5202b9faae684acd6 993c98bec6a22cbf890537096462e867735dd30d8d5b1421828b82cb4439eb14 f8cab92079bb169ebcde665c5d7d82c37ec871a3b67701d1c632913ef45dd356 39c74cd2cc917c0e34b2782def6df806d41aaaad0a70a19d17bebd33ec78c483 39c74cd2cc917c0e34b2782def6df806d41aaaad0a70a19d17bebd33ec78c483, verdict recorded, PNGs deleted

CI: backend=github (push-triggered workflow runs 50711459417 red, 50714468517 green on ubuntu-24.04; dispatch attempts printed ROUTE_DECISION backend=github kind=full and were refused at the queue-backlog/circuit admission gate, so the push twin was used); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-0.2.30/gate.log`)

- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`, exit 0;
  `dispatch-gate.py gateways` -> `gateways: registry -> OURS on main (status=ported): publish
  an Update, never an Add`, exit 0.
- Registry: main head 0.2.27 (`ee77366a…`); open PR #3442 `Update gateways 0.2.29`
  (`submit/gateways-0.2.28`, state OPEN, not merged), so 0.2.29 is carried and 0.2.30 is the
  next unused version.
- Manifest 0.2.29 at the gate; delivered package 102,945 B `440cd1b2…38c06`; pin `7ec3f5b`
  + `e59da90`.
- Jar census (`GatewaysToEternity-1.21.1-5.1.0.jar`): 11 named wave entries across
  emerald_grove (1), basic/slime (5), basic/enderman (1), overworldian_nights (1) and
  hellish_fortress (3); every one is `{"translate","color"}` + `CustomNameVisible: 1`.

### Landed

- `src/runtime.rs`: `Name { translate, color }` (the jar's only component shape), carried by
  `WaveEntity.name` / `Effect::Spawn.name`; the 11 sites (local consts keep the slime names
  short); `Name::plain()` for the tooltip's English line (the key's last segment title-cased,
  identical to the old carried strings).
- `src/support.rs`: `name_tag` builds the component compound; `spawn_nbt` writes it and
  `CustomNameVisible: 1` for every named mob (it was tied to burning before - the jar
  declares it on every named entry).
- `tools/e2e.sh`: the restored emerald gate driven to wave 4 (component read, literal
  control, English frame) and a second gate in a far arena under the marker pack (marker
  frame); the live SELFTEST inversion moved to the component read; the statistic inversion
  retired; the marker pack also overrides the name key.
- `horizon-mod.toml`/`Cargo.toml` 0.2.30; README names the components.

### TDD red (hosted)

A first push (50689907441) failed fmt only, on the new expected list's tuple layout - rustfmt
wants each entry broken; reformatted from rustfmt's own diff, so it is not the TDD red.
Run **50711459417** (push twin, `ROUTE_DECISION backend=github kind=full` on the dispatch
attempts): fmt `EXIT:0`; unit `EXIT:101` with exactly the new symbols missing -
`E0433` cannot find `Name` in `runtime` (support test), `E0609` no field
`translate`/`color` on `&str` (runtime aggregate), `E0433` use of undeclared type `Name`
(the plain-name test), `could not compile gateways (lib test) due to 5 previous errors`.
e2e skipped by the `needs: ladder` gate.

### Hosted proof (50714468517, GitHub `ubuntu-24.04`)

An earlier attempt (50712922643) had a green ladder but was cancelled during its e2e: the
e2e asserted the component's colour from the saved NBT, and the entity save round trip
keeps the translate key but not the style. The colour assertion was dropped (the colour is
unit-asserted on the compound and read-open in the frame) before this run.

Ladder: fmt `EXIT:0`; unit `125 passed; 0 failed`; clippy `EXIT:0` (0 warnings).
Package (built twice, compared): `PACKAGE_SIZE=104610`,
`PACKAGE_SHA256=1a598eb4…17b57a`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`;
check reads `gateways 0.2.30 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`,
fits `7ec3f5b  made for`. Deployed to `ports/gateways/gateways.hmod` by `gh-slice.sh mirror`.
E2E default: **PASS + `EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the wave-4 CustomName is the translate component, not the inverted
literal expectation, so the component assertion can fail (selftest, must fail)`.
The first mirror attempt raced the artifact upload (`SHOT_GATE=FAIL missing-e2e-shots-artifact`);
the second mirror downloaded 15 frames, `SHOT_GATE=PASS`.

### In-game proof (parsed exact)

- The restored emerald gate continued: wave 2 `5` spiders, wave 3 `5` zombies + `2` spiders,
  wave 4 `1` zombie villager + `3` zombies + `2` spiders (the jar's counts).
- Wave-4 `CustomName` -> `{color: "red", translate: "name.gateways.necrotic_farmer"}`.
- Plain-named control -> `"Necrotic Farmer"` (a literal, no translate).
- Marker gate under the pack: the same `{color: "red", translate: "name.gateways.necrotic_farmer"}`,
  its rendered nameplate reading `GATEWAYS-E2E-NAME` in the frame (the pack override).
- All seven gateways and every earlier leg green in the same run (PASS above).

### Coverage (delta)

| Family | Status |
|---|---|
| the named wave mobs' `CustomName` as the jar's translate components | tested (hosted: emerald wave 4 read-back; English and marker frames) |
| `CustomNameVisible` on every named mob | tested (unit compound; the frames show the nameplate) |
| the other 10 named entries (slimes, enderman, legionnaire, ranger, butcher) | unit-pinned; only emerald wave 4 driven in game |
| everything 0.2.29 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.30)

> **0.2.30 - the named wave mobs' names are the jar's translation components.** Every named
> wave mob (the Necrotic Farmer, the Flaming Enderman, the slimes, the Undead Legionnaire,
> the Withered Rangers and the Butcher) now carries the original's
> `{"translate": "name.gateways.*", "color": ...}` `CustomName` with `CustomNameVisible`, so
> the carried language file resolves the name and a resource pack can rename it - proven
> hosted by reading the component back from emerald wave 4, contrasting a plain-named
> control, and drawing the same mob as "Necrotic Farmer" and, under a marker pack,
> "GATEWAYS-E2E-NAME". All seven gateways behave exactly as in 0.2.29.

### Gaps left after this slice

The message's red/underline style (no mod-built `TextStyle`); the `boss.gateways.*` status
lines as keys (the pin formats only %s); the tooltip lines as components (their templates use
%s); the tooltip's scroll index; the endless HUD bar's remaining-count direction; the
gateway-colour tint on the portal plane; the custom gateway renderer geometry, particles and
loop sound; the gate entity as the explosion's source; the non-persistent fallback when
`remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic attributes
(unregistered at this pin); the exact removal reason (`DISCARDED` vs `UNLOADED`); JEI/Jade
integration.

### Next slice

**The pearl tooltip's lines as translation components.** Gap line: "the tooltip lines ...
as components (their templates use %s)" above. The jar's `tooltip.gateways.*` templates use
only `%s` (measured: `with_count`, `num_waves`, `wave`, `entities`, `rewards`, ...), which the
pin's formatter substitutes, and this slice's `Name` is already a component the named-mob
argument can nest into `tooltip.gateways.with_count`. Concrete in-game assertion: with the
marker pack overriding `tooltip.gateways.num_waves` to a long marker, the emerald pearl is
hovered in the inventory and `ctl screenshot "$SHOT_DIR/tooltip-marker.png"` is parsed against
a base shot: the drawn tooltip box's width in GUI px is more than 20 px wider than without
the pack while its height is unchanged, and the named-mob line under shift shows
`Necrotic Farmer` from the carried lang; `SELFTEST=1` inverting the parsed width delta must
fail `EXIT:1`, all seven gateways green the same run.

## The pearl tooltip's lines as translation components (2026-12-21) - 0.2.31

The gate pearl's tooltip now builds every line from the jar's own translation keys
instead of English literals: `tooltip.gateways.*` (`with_count`, `dot`,
`num_wave`/`num_waves`, `wave`, `entities`, `modifiers`, `rewards`,
`num_failure`/`num_failures`, `failures`, `num_rule`/`num_rules`, `rules`,
`key_rewards`, the endless set, `shift`/`ctrl`/`alt`/`scroll`, `true`/`false`),
`reward.gateways.*`, `failure.gateways.*`, `rule.gateways.*` and
`appmode.gateways.*` - the exact keys upstream's `NormalGateClient` /
`EndlessGateClient.appendPearlTooltip`, `Reward.appendHoverText`,
`Failure.appendHoverText` and `GateRules.buildDeviations` pass. A named wave mob
nests its `name.gateways.*` component inside `tooltip.gateways.with_count`
instead of being flattened to English, and a plain mob uses its
`entity.<ns>.<path>` description id. The client's language file resolves the
keys when the tooltip draws, so the carried `assets/gateways/lang/en_us.json`
supplies the text and a resource pack can override any line. **0.2.31**,
**106,453 B**, sha256
`22d87cef17de58b7cd8a1e78c122c074c2998451086f4c4d69b0d4517af23305`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`), built twice byte-identical hosted
(`BUILD_CMP=identical`). Registry verified at the gate via gh: `main` head
0.2.27 (newest record) and open PR #3442 (`submit/gateways-0.2.28`, title
`Update gateways 0.2.29`), so 0.2.31 was unused. Nothing published; no PR touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 22 frame(s) (28 captured; 6 byte-identical duplicates), sha256 2e9b600b996c3d5ba87c928059d280e880ee3670dba1ccaeb14456b3b4230db6 46a146b4851513f3006a8c7de8fa4690b674eaad7c3cad4c4c186f5d949e641a 556bb826c2543a82c791aa35616eea9a74d73fbe7404e03e2e523652438b5c75 65bc03ccc3a398024254389bde58f59e55b22d9623e31feea18c2afcc7891f42 7131886e6f037f64e325a0db43ad49d2d9c8c14dcd524b8c0fb2e15a74a628a6 8dd24df92baa4a3699b944976c0f231a210dcefb4bbc7388dbd429ac7ee58e56 8f14cfb4967a17a699ea5128ce12189430eb411f16daae4e6e4eb7494a6f9f5c 95cc0c13b30a3b592d71745a9b7b17113a38a331ac55c7bd77b70b06eee2296e 9fec5be81a3ecb4f294a4cad24b7094529ec82c4193ae9b8c0cd77a3f29087b0 a1ff38819cc0175ef613ab919f25456163f80a9f0f4f2b7467d829d0c1c20d3c ab7f575417d7230f3f6f456e5c7db2576c73c03168c0b6f43c559434e5c3f271 aba176578666b3357d0c8510412a4415042908eda704113c37ad04c01b491603 b877d48d2f5992cbe22caefc552f11901f20db60104b53e7ad0d065b030d6b01 bb398e55d7d46bc3b56094f51d4a2181222e31bd7ca1f1f561b1d872b11fae5f c74eede9d778c319070c1c2fb04f1629168187b0896243dafc8aa6ba730a9085 d03b3504f12441c70cccf1b416564a666b979f53513374b2fcfa365276fa9613 d1f73c571c97798f9a2382a779e180b787cba8edb91db58baf0f0c209e03cec7 e817e5bfbab66a4e9906a166d35908bca0fc969679631237c60d0ae487e3a28a e9640153592e916a18b3b4cd49e4aee1dc5b0efdae46440ca0de050eb33c2ae5 ecf056ecd7c07617fd0fe63bf74d8e4e496286f48064955ebb8143394ff94cad f1bcb0f19bc160c0ca014e9c03e6e48571561a1aad7c4302fafa4efa03f4b369 f3ec92e7f91274fafd14d73a2070c1d9d4e7e42f02f1efc8071ffbed32104451, verdict recorded, PNGs deleted

CI: backend=github (push-triggered workflow run 50731370037 on ubuntu-24.04; no dispatch was made, so no ROUTE_DECISION line exists for it); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-0.2.31/gate.log`)

- Scoped goal: the notes-tail `### Next slice` of 0.2.30 (the pearl tooltip's
  lines as translation components), quoted in the brief.
- `licence-gate.py gateways` -> `MIT status=ported -> dispatchable`, exit 0;
  `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an
  Update, never an Add`, exit 0; `precheck-mod.py` exit 3 (already ported).
- Registry: `main` head 0.2.27, open PR #3442 (`Update gateways 0.2.29` on
  `submit/gateways-0.2.28`), so 0.2.30 and 0.2.31 were unused.
- Manifest at the gate 0.2.30; delivered package 104,610 B `1a598eb4…17b57a`.
- Jar census: the `tooltip.gateways.*` / `reward.gateways.*` /
  `failure.gateways.*` / `rule.gateways.*` / `appmode.gateways.*` keys above;
  the carried lang file is byte-identical to the jar's (`cmp`).
- Upstream (`Shadows-of-Fire/GatewaysToEternity@73aa0726`, clone in place):
  `NormalGateClient.java:36-125`, `EndlessGateClient.java:38-135`,
  `Reward.java` appendHoverText sites, `Failure.java` sites,
  `GateRules.java:66-99`, `StandardWaveEntity.java:61-64`.

### Pin surface per part (pin checkout, all PRESENT)

- `ItemPart::tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>)`
  and `TooltipEvent { stack, lines: Vec<(Text, u32)> }`.
- `mod_api::text::Text::translate(key, arguments)`; `TextContent::Translatable`
  keeps the key and its arguments through the engine conversion (`api_text.rs`).
- The client language resolution: `Text` renders a translation from the language
  file, and a selected resource pack overrides the asset view - proven for the
  failure lines in 0.2.29 (`options-set resourcePacks` + marker pack read back).
- The tooltip geometry (`game/blocks/stations.rs:2279-2335`): height `8 + 2 +
  10*(n-1)` for n lines plus the 8 px frame, so a height difference of 10 px is
  one line.
- Not expressible: an item's own name component for an arbitrary id inside a
  Part, and attribute/effect-name components (no registry surface); those
  arguments stay literal English (deviation).

### Landed

- `src/runtime.rs`: `TooltipText` (`Literal`, `Translate { key, args }`,
  `Join`), `TooltipLine.text` is a `TooltipText`; `entity_name` (the type's
  `entity.<ns>.<path>` description id), `with_count`, `dot`, `loot_table_text`,
  `reward_text`, `failure_text`, `enabled`, `rule_deviation`; every tooltip
  builder now emits the jar's keys (`normal_lines`, `endless_lines`,
  `failure_lines`, `rule_lines`, `key_reward_lines`, `pearl_tooltip`).
- `src/support.rs`: `tooltip_text(&runtime::TooltipText) -> Text` converts the
  tree (`Translate` -> `Text::translate` with converted arguments, `Join` ->
  children via `Text::append`), and `Pearl::tooltip` pushes that instead of a
  literal.
- `tools/e2e.sh`: the marker pack also overrides `tooltip.gateways.num_waves`
  and `tooltip.gateways.with_count`; the tooltip leg takes its base frames with
  the packs cleared, re-selects the pack, and asserts the drawn box's width
  delta (`> 20` px) with an unchanged height for both the default and the
  shift-expanded emerald tooltip; the SELFTEST inversion moved here (the 0.2.30
  CustomName inversion retired).
- Tests: 127 passed, 0 failed (+3 net: the rewritten tooltip shape tests, the
  named-mob nesting, the support conversion pin). Clippy `-D warnings` clean,
  fmt clean.
- `horizon-mod.toml`/`Cargo.toml` 0.2.31; README and the manifest description
  name the component tooltip.
- Deviations: item names inside reward lines stay literal English (no item-name
  component for an arbitrary id), as do attribute and mob-effect arguments (no
  registry surface); the name line is the gateway's lang key, which upstream
  puts in the item's own name (a Part cannot change it).

### TDD red (hosted)

Run **50724349731** (push twin): fmt `EXIT:0`; unit `EXIT:101` - exactly the
seven new tooltip expectations failed against the still-literal builders, e.g.
`left: "Gateway \"Gateway of the Emerald Grove\""` vs `right: "Gateway
gateways.emerald_grove"` and `left: "\"1 Necrotic Farmer\""` vs `right:
"tooltip.gateways.with_count(\"1\", name.gateways.necrotic_farmer)"`;
`120 passed; 7 failed`. e2e skipped by the `needs: ladder` gate. A first red
push (50722767496) failed fmt only and is not the TDD red.

### Hosted proof (50731370037 attempt 2, GitHub `ubuntu-24.04`)

Ladder: fmt `EXIT:0`, unit `127 passed; 0 failed`, clippy `EXIT:0` (0 warnings).
Package (built twice, compared): `PACKAGE_SIZE=106453`,
`PACKAGE_SHA256=22d87cef…f23305`, `BUILD_CMP=identical`, `CHECK_EXIT=0`,
`FITS_EXIT=0`; check reads `gateways 0.2.31 (native-mod, format
native-1/7ec3f5b…/e59da90…, for 26.3)`, fits `7ec3f5b  made for`. Deployed to
`ports/gateways/gateways.hmod` by `gh-slice.sh mirror`. E2E default: **PASS +
`EXIT:0`**; inverted SELFTEST **`EXIT:1`**: `FAIL: SELFTEST: the num_waves marker
widened the tooltip by 159px, so the width assertion can fail (selftest, must
fail)`. Logs mirrored at
`../_shared/evidence/github-actions-probes/gateways/run-50731370037/` and
installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

The marker legs, parsed exact in `e2e-human.log`:

- `options-set resourcePacks (base)` -> `{"ok":true,"option":{"type":"list","value":[]}}`
  and `(marker)` -> `…["file/gateways-e2e-marker"]`.
- `tooltip with the num_waves marker: emerald 176x97 -> 335x97 (width delta
  159px, height delta 0px)`.
- `tooltip with the with_count marker: emerald/shift 176x137 -> 335x137 (width
  delta 159px, height delta 0px)`.
- base heights unchanged from 0.2.30: unbound 28 (shift 28), endless/blaze 87
  (shift 157), emerald grove 97 (shift 137).

The read-open frames show the same: the English tooltip, then the marker pack's
values in exactly the overridden lines, the box wider and the same height
(`../_shared/evidence/gateways/visual-verdict-50731370037.txt`).

Two earlier attempts did not pass and are not the green evidence: 50726298138
failed fmt only; 50728366104 failed five tooltip tests because the name key was
built from the raw id (`gateways:emerald_grove`) instead of the lang key
(`gateways.emerald_grove`) - a wrong expectation the run exposed, fixed in the
builder and its test. Attempt 1 of 50731370037 failed the e2e in the
basic/enderman crafting-table click (`no crafting screen opened for enderman
(screen=playing)`, a harness timing flake - the same command had succeeded twice
earlier in the run); the identical bytes' rerun passed every leg.

### Coverage (delta)

| Family | Status |
|---|---|
| the tooltip's wave-count line is `tooltip.gateways.num_waves`, resolved by the client lang | tested (hosted: marker pack read back in the drawn box, width +159 px, height 0) |
| the entity line is `tooltip.gateways.with_count` over the mob's name component | tested (hosted: shift box width +159 px with the with_count marker; unit: exact tree) |
| a named wave mob nests `name.gateways.*` into `with_count` (not flattened English) | tested (unit: exact component tree for emerald wave 4) |
| a plain mob's name is its `entity.<ns>.<path>` description id | tested (unit) |
| every tooltip line is the jar's key (all seven definitions, default/shift/control/alt) | tested (unit: exact component trees) |
| reward/failure/rule/app-mode lines are their `reward.gateways.*`/`failure.gateways.*`/`rule.gateways.*`/`appmode.gateways.*` keys | tested (unit) |
| item names, attribute names and mob-effect text inside those templates | not keys - literal English arguments (deviation: no such component surface at this pin) |
| everything 0.2.30 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.31)

> **0.2.31 - the pearl's tooltip speaks the language file's language.** Every line a gate
> pearl adds is now the original's translation component (`tooltip.gateways.*`,
> `reward.gateways.*`, `failure.gateways.*`, `rule.gateways.*`, `appmode.gateways.*`),
> with a named wave mob's `name.gateways.*` component nested inside `with_count` and a plain
> mob's description id otherwise, so the carried `en_us.json` resolves the text and a
> resource pack can override any line - proven hosted by drawing the emerald tooltip with
> and without a marker pack: its overridden lines read the marker, the box is 159 px wider,
> its height unchanged, and the inverted SELFTEST fails on that width assertion. All seven
> gateways behave exactly as in 0.2.30.

### Gaps left after this slice

The tooltip's scroll index (the `TooltipEvent` carries no scroll state); the message's
red/underline style (no mod-built `TextStyle`); the `boss.gateways.*` status lines as keys
(the pin's formatter substitutes only `%s`, the jar's templates use `%d`); the endless HUD
bar's remaining-count direction; the gateway-colour tint on the portal plane; the custom
gateway renderer geometry, particles and loop sound; the gate entity as the explosion's
source; the non-persistent fallback when `remove_on_failure=false`;
`chanced`/`command` failure kinds (no carried definition uses them); lives; apothic
attributes (unregistered at this pin); the exact removal reason (`DISCARDED` vs
`UNLOADED`); JEI/Jade integration.

### Next slice

**The endless wave bar's remaining-count direction.** Gap line: "the endless HUD bar's
remaining-count direction" above. Upstream's wave bar fills with the killed fraction
(progress), while the port's `plate_bars` top bar carries `filled = alive` (it empties
with kills); the top bar is the endless plate's first progress row, whose width is read
back from the display's NBT. Concrete in-game assertion: open `gateways:endless/blaze`
by command, read the wave bar row's display width with three blazes alive, kill one and
read it again - the width must **grow** by one third of the row (the killed fraction),
not shrink; `SELFTEST=1` inverting the parsed direction must fail `EXIT:1`, all seven
gateways green the same run.

## Direction audit of the endless wave bar (2026-12-21) - no version

The notes-tail `### Next slice` above asked the endless plate's wave bar to **grow** with
kills ("upstream fills with the killed fraction"). The artefact says the opposite, so the
slice stopped at its gate: no product change, no version. **0.2.31 stays delivered**
(106,453 B, sha256 `22d87cef…f23305`, manifest 0.2.31, pin unchanged). Registry at the
gate: `main` head 0.2.27, open PR #3442 titled `Update gateways 0.2.30`, so **0.2.32 is the
next unused version** for whichever corrected slice is dispatched. Nothing published, no
PR touched.

Upstream read (Shadows-of-Fire/GatewaysToEternity `73aa0726`, in place):

- `entity/GatewayEntity.java:224` sets ENEMIES from the **remaining** wave mobs (alive and
  not removed for a valid reason); `:491-493 getActiveEnemies()` returns it.
- `entity/EndlessGatewayEntity.java:156-164 computeMaxEnemies` is the wave's total
  spawns, so `enemies / maxEnemies` is the **remaining** fraction.
- `client/GatewayRenderer.java:130-136` (the in-world plate): fighting
  `topBarProgress = enemies / maxEnemies`, bottom `(maxTime - ticksActive) / maxTime`;
  setup both bars `ticksActive / setupTime`.
- `client/EndlessGateClient.java:194-206` (the HUD bars): the same formulas.

Upstream's endless wave bar therefore **empties** with kills; it never fills with the
killed fraction. Port at 0.2.31, per bar:

| bar | port | upstream | verdict |
|---|---|---|---|
| plate top, fighting (`runtime.rs:995-1022 plate_bars`) | `filled = enemies` (remaining) | `enemies / maxEnemies` | matches; pinned by `the_endless_plate_bars_follow_the_wave_and_its_timer` and `tools/e2e.sh:411-445` (1.0 → 0.3333) |
| plate bottom, fighting | `stage_ticks_left / max_wave_time` | `(maxTime - ticksActive) / maxTime` | matches |
| plate setup (both) | `elapsed / setup` | `ticksActive / setupTime` | matches |
| shared boss bar (`runtime.rs:946-963 boss_bar`) | `value = max - enemies` (killed) | remaining / aggregate progress | **the one deviation** - recorded in 0.2.17 ("fills with kills where upstream empties with the remaining count") |

Inverting the plate would make the port *less* faithful, so per the campaign's "the
artefact wins" rule this is a stop, not a change.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

Visual: headless (blocked(brief-artefact-direction-conflict): no in-game leg ran - the brief's bar direction contradicts the upstream source), no frames, no visual claim

CI: backend=none (no CI dispatch: stopped at the direction gate before any hosted run); single backend: no other backend tried

### Next slice

**The shared boss bar's remaining-count direction.** Gap line: "the endless HUD bar's
remaining-count direction" above (the deviation the 0.2.17 section records: the numeric
fills with kills where upstream empties with the remaining count). Upstream's HUD numeric
is progress that decreases as mobs die; the port's `boss_bar` carries the killed count and
rises. Concrete in-game assertion: open `gateways:emerald_grove` by command, at wave 1 read
`/bossbar get gateways:gateway value` and `max`, kill two of the five zombies, read again -
the value must **fall** from the full wave toward three of five (remaining), not rise from
zero to two, the direction checked against `ctl entities`' own count; `SELFTEST=1`
inverting the parsed direction must fail `EXIT:1`, all seven gateways green the same run.
(The endless plate itself is upstream-faithful; no endless HUD bar exists at the pin
because its boss event is NAME_PLATE, so this bar is the shared one the gap names.)

## The shared boss bar's remaining-count direction (2026-12-21) - 0.2.32

The shared `gateways:gateway` bar now carries the wave's **remaining** enemies, not the killed
count: `value` is how many of the wave still stand, `max` its spawned total, so the numeric
**falls** from 5/5 to 3/5 as two of five zombies die. That is the direction upstream draws: the
endless HUD fills `enemies / maxEnemies` (`EndlessGateClient.renderBossBar`), the in-world plate
draws the same remaining fraction for both kinds (`GatewayRenderer.extractBossBarState`), and the
normal HUD subtracts the killed fraction from its wave progress (`NormalGateClient.renderBossBar`),
so it too empties with kills. **0.2.32**, **106,964 B**, sha256
`9c8406053656f86e98032dac7ab154160a8131dd9fe35a4516bbe5c0c7731891`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`), built twice byte-identical hosted
(`BUILD_CMP=identical`). Registry verified at the gate via gh: `main` head 0.2.27 and PR #3442
OPEN (`submit/gateways-0.2.28`, `Update gateways 0.2.30`), so 0.2.32 was unused. Nothing
published; no PR touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 15 frame(s), sha256 0f8f0054227a3f2489b070fc548564b7681eedef67f89e9d594f1159d9353fd9 2023c09d5853d39c73465a717d0fc6730086a0eb18b5ae2bce25083e906540ce 2868f2ec4608a935a56016416b13bc696f891b1d4a145a07bda698215f3d8b94 5164df01f0c578e5e187d5f7a33a3059c688a4f35171441ac88c7ed1d09b7fea 6a625531d42f1a44050d573fd6ee2f0c5ee8a73fa003203e44eefc863d191037 74b1881bdd6d45e551368d9693421c98eba392fe02a4130a58e4ec6534131796 9207948dc900dc23d151acf03c24bc1f9e28c25cd114b2b94254ed6733ec8153 94fc5bae91a2cd49f48285a6bdf5f51fa2803eb9a629e00c865d84a50e0cd384 99e84ad93e8cf07ecd171d3dffce9494c2bd375df03188db2efef280702a3626 a615fa08d62a0b45cdd97bd70aa73e172ad767543a62d7b55c7fb2eed12ea45d afdedbb9ebe3f2668a214e4b28ce9737943a52bec93045d756db1551bd5eed60 dac8e1f62d4153558c39fd36523481da445ac765864e0619fc603f0e57f08b03 de4df23f1b1c25452492bb1c2decf59a07a75af0c3766077f5fd34dc03cf72ef e0b66564abe2cd2b3f89738f8f7da5af9ba84fb8a47164da971c5ce25b17eca6 f5e639e126390347f152d107f7b771aff113fc5cbfe19571d524de6a663a71dc, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; dispatch admission was refused by an open queue-stalled circuit, so the push-triggered twin run 50758141198 on ubuntu-24.04 is the run); single backend: no other backend tried

### Gate (`../_shared/evidence/gateways-0.2.32/gate.log`)

- Scoped goal: the notes-tail `### Next slice` of the 0.2.31 direction audit (the shared boss
  bar's remaining-count direction), quoted in the brief
  `var/migration/brief-slice-gateways-topup.md`.
- `licence-gate.py gateways` -> `MIT status=ported -> dispatchable`, exit 0;
  `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an Update, never an
  Add`, exit 0.
- Registry: `main` head 0.2.27, PR #3442 OPEN (`submit/gateways-0.2.28`, title `Update
  gateways 0.2.30`, mergedAt null); the branch ref itself answered 404 when re-read, so its
  carried list could not be re-derived - the title names 0.2.30. 0.2.32 unused.
- Manifest at the gate 0.2.31; delivered package 106,453 B `22d87cef…f23305`.
- Jar census: `boss.gateways.{wave,done,starting,endless.top,endless.bot,endless.incoming}`;
  `emerald_grove` wave 1 = 5 zombies (setup 200, max 1000); `endless/blaze` base wave 3
  blazes (setup 100, max 800), its boss event NAME_PLATE.
- Upstream (`Shadows-of-Fire/GatewaysToEternity@73aa0726`, clone in place):
  `EndlessGateClient.renderBossBar` (`barWidth = 183 * enemies / maxEnemies`),
  `GatewayRenderer.extractBossBarState` (endless `topBarProgress = enemies / maxEnemies`;
  normal `waveProgress*(maxWave-wave+1) - waveProgress*((maxEnemies-enemies)/maxEnemies)`),
  `NormalGateClient.renderBossBar`, `GatewayEntity.java:224` (ENEMIES = remaining).

### Landed

- `src/runtime.rs`: `Gate::boss_bar()`'s `value` is the wave's remaining enemies
  (`enemies.min(max)` while the wave is active) instead of `max - enemies`; `BossBarView.value`'s
  doc says the bar empties as the wave dies. During setup it stays 0 (no wave has spawned): the
  single-bar scale deviation from upstream's aggregate/setup progress, recorded in 0.2.17, is
  unchanged.
- Tests: the direction test `the_boss_bar_shows_the_wave_remaining_not_the_killed_count`
  (5/5 at spawn, 3/5 after two deaths, status `Enemies: 3`); the old fraction test is now
  `the_boss_bar_names_the_wave_and_the_enemies_left` (status only); the four tests that read
  the numeric were updated to the remaining reading (4/5 after one death, 5/5 while a gone mob
  still holds the wave, 5 while discarding is off).
- `src/support.rs`: `ensure_boss_bar`'s doc says the remaining enemies.
- `tools/e2e.sh`: at wave 1 the bar reads **5/5**; two of five die, it reads **3/5**, equal to
  `ctl entities`' zombie count (the differential) and to the status line's `Enemies:`; the
  boss bar frame is captured in the same leg; the live SELFTEST inversion moved here (the
  0.2.31 tooltip-width inversion retired, its `EXIT:1` stays in that run's evidence).
- `horizon-mod.toml`/`Cargo.toml` 0.2.32; README's boss bar line and gap list updated.
- Deviations: the setup value stays 0 and the bar is wave-scoped, not upstream's aggregate
  progress (both recorded in 0.2.17); only the fighting direction is now upstream's.

### TDD red (hosted)

Run **50756416854** (push twin of `2dea4eb`): fmt `EXIT:0`; unit `EXIT:101` - exactly the new
direction test failed, `left: (0, 5)` vs `right: (5, 5)`, "five of five remain when wave 1
spawns"; `127 passed; 1 failed`. e2e skipped by the `needs: ladder` gate.

### Hosted proof (50758141198, GitHub `ubuntu-24.04`)

Ladder: fmt `EXIT:0`, unit `128 passed; 0 failed`, clippy `EXIT:0` (0 warnings). Package (built
twice, compared): `PACKAGE_SIZE=106964`,
`PACKAGE_SHA256=9c840605…c7731891`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`;
check reads `gateways 0.2.32 (native-mod, format
native-1/7ec3f5b46c…/e59da909…, for 26.3)`, fits `7ec3f5b  made for`. Deployed to
`ports/gateways/gateways.hmod` by `gh-slice.sh mirror`. E2E default: **PASS + `EXIT:0`**;
inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the bar fell to 3 of 5 after two of five died (remaining), so the inverted rising expectation can fail (selftest, must fail)`.
Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-50758141198/` and
installed as `../_shared/evidence/gateways/e2e-{default,selftest}.log`.

The bar leg, parsed exact in `e2e-human.log`:

- wave 1: `Wave: 1/4 | Time: 43.5s | Enemies: 5`, `value/max` **5/5**.
- `kill @e[type=minecraft:zombie,limit=2]` -> `Killed 2 entities`, `zombies after killing two: 3`.
- after: `Enemies: 3`, `value` **3** (`3 of 5 remaining`), equal to the world's zombie count.

The read-open frame `gateway-bossbar.png` shows the same: the HUD bar partly filled (about
three fifths) under `Gateways: gateways:emerald_grove [gateways:gateway]`, the chat reading
`Enemies: 5`, `Killed 2 entities`, `Enemies: 3` and `has a value of 3`
(`../_shared/evidence/gateways/visual-verdict-50758141198.txt`).

### Upstream defect check

No upstream defect: the direction audit read upstream's formulas and they agree with each other
(the HUD and the plate both express remaining progress). The port's wave-scoped scale is a
recorded deviation, not an upstream bug.

### Coverage (delta)

| Family | Status |
|---|---|
| the shared bar's numeric falls with kills (remaining), not rises (killed) | tested (hosted: 5/5 at wave 1, 3/5 after two of five died; unit: exact endpoints) |
| the numeric equals the world's own remaining count | tested (hosted differential: value 3 = `ctl entities` zombies 3 = status `Enemies: 3`) |
| the inverted direction fails the run | tested (hosted SELFTEST: `FAIL: the bar fell to 3 of 5 …`, `EXIT:1`) |
| the HUD frame after the two deaths | tested (visual: `gateway-bossbar.png` read-open, sha256 `9207948d…ec8153`) |
| the bar's status line (wave, timer, enemies) | tested (hosted, unchanged) |
| the setup numeric | not carried (stays 0; upstream draws aggregate progress for the normal HUD and setup elapsed for the endless one - the 0.2.17 single-bar deviation) |
| everything 0.2.31 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.32)

> **0.2.32 - the boss bar counts down.** The bar an open gateway shows now carries the wave's
> remaining enemies instead of the ones already killed, the direction the original draws: it
> starts full when a wave spawns and empties as its mobs die, proven hosted by reading it back
> through the vanilla `/bossbar` surface (5 of 5 at wave 1, 3 of 5 after two of five zombies
> died, equal to the world's own count), with the inverted SELFTEST failing on that direction.
> All seven gateways and their earlier legs behave exactly as in 0.2.31.

### Gaps left after this slice

The tooltip's scroll index (the `TooltipEvent` carries no scroll state); the message's
red/underline style (no mod-built `TextStyle`); the `boss.gateways.*` status lines as keys (the
pin's formatter substitutes only `%s`, the jar's templates use `%d`); the gateway-colour tint on
the portal plane; the custom gateway renderer geometry, particles and loop sound; the gate
entity as the explosion's source; the non-persistent fallback when `remove_on_failure=false`;
`chanced`/`command` failure kinds (no carried definition uses them); lives; apothic attributes
(unregistered at this pin); the exact removal reason (`DISCARDED` vs `UNLOADED`); JEI/Jade
integration.

### Next slice

**The bar's wave-aggregate progress.** Gap line: "the bar's wave-aggregate progress and
separate timer bar | not carried" in the 0.2.17 coverage table. Upstream's normal HUD fills with
`waveProgress*(maxWave-wave+1)` minus the killed fraction, i.e. one progress over the whole
gateway that keeps falling across wave boundaries; the port's bar is wave-scoped and resets.
It fits `deep` (no new pin API: the same `BossBarRef::set_value/set_max`), and the scale can be
exact in milli-units: `max = 1000`, `value = round(1000 * progress)` with upstream's formula.
Concrete in-game assertion: open `gateways:emerald_grove` by command (4 waves, 5 mobs in wave 1),
at wave 1 active read `/bossbar get gateways:gateway value|max` -> **1000/1000**, kill two of
five -> **900/1000**, let the wave die -> at wave 2's setup **750/1000** (it never rises across
the boundary), the values checked against the parsed `ctl entities` count at each step;
`SELFTEST=1` inverting the direction (a rising read) must fail `EXIT:1`, all seven gateways
green the same run.

## The bar's wave-aggregate progress (2026-12-21) - 0.2.33

The shared `gateways:gateway` bar is now one aggregate progress over the whole gateway,
upstream's normal HUD formula, instead of a wave-scoped fraction that reset at every
boundary: `waveProgress*(maxWave-wave+1)` minus, while a wave is fought,
`waveProgress*killed/maxEnemies` with `waveProgress = 1/maxWave` (`NormalGateClient.renderBossBar`;
`wave` is 1-based = `getWave()+1`). A custom boss bar is integer-valued, so the fraction is
carried in milli-units: `max = 1000`, `value = round(1000 * progress)`. Emerald grove's four
waves therefore read 1000/1000 at the open and at wave 1's spawn, 900/1000 after two of the
five zombies die, and 750/1000 as wave 2 sets up - it never rises across a boundary. The
endless bar (no carried definition is both endless and bar-mode; `endless/blaze` is a name
plate) keeps upstream's endless HUD fraction: the wave's remaining part while fighting, the
setup's elapsed part while waiting (`EndlessGateClient.renderBossBar`). **0.2.33**,
**107,600 B**, sha256
`9311d2904cdda0944bf08d62e86cfb374129f2b03467bca20a5a3e7d919269f6`, pin unchanged
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`), built twice byte-identical hosted
(`BUILD_CMP=identical`). Registry verified at the gate via gh: `main` head 0.2.27 and PR #3442
OPEN (`submit/gateways-0.2.28`, title `Update gateways 0.2.31`), so 0.2.33 was unused.
Nothing published; no PR touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 0452891f7aa531c21f7b61adbe1f246fd247fc4852b5eab7e1f067ac946cb7ec, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04 from `gh-slice.sh route --kind full --dry-run`: "GH queued: GH queued backlog 52 >= 20; ..."; no dispatch was needed - the push-triggered run 50787578634 on ubuntu-24.04 is the run); single backend: no other backend tried

### Gate (`../_shared/evidence/github-actions-probes/gateways/run-50787578634/` and the port's own reads)

- Scoped goal: the notes-tail `### Next slice` of 0.2.32, quoted in the brief
  `var/migration/brief-slice-gateways-topup.md`: the bar's wave-aggregate progress.
- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`, exit 0;
  `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an Update, never an
  Add`, exit 0.
- Registry: `main` head 0.2.27; PR #3442 OPEN (`submit/gateways-0.2.28`, title `Update
  gateways 0.2.31`); 0.2.33 unused. Manifest at the gate 0.2.32; delivered package 106,964 B
  `9c840605…c7731891`.
- Jar census (`GatewaysToEternity-1.21.1-5.1.0.jar`): emerald_grove 4 waves, wave 1 = 5 mobs
  (setup 200), wave 2 = 5 (setup 200); `endless/blaze` boss_event mode `name_plate`.
- Upstream (`Shadows-of-Fire/GatewaysToEternity@73aa0726`, in place):
  `NormalGateClient.renderBossBar:135-150` (the aggregate formula, `waveProgress = 1/maxWave`,
  the subtraction only when `isWaveActive`), `EndlessGateClient.renderBossBar:192-211`
  (remaining fraction / setup elapsed), `GatewayEntity:224,491` (ENEMIES = remaining).

### Landed

- `src/runtime.rs`: `BossBarView.value` is the filled part in milli-units (0..=1000),
  `max` is always 1000, and `Gate::boss_bar_progress` computes upstream's fraction per kind:
  the normal aggregate (`(maxWave - wave + 1)/maxWave` minus `killed/maxEnemies/maxWave`
  while active, `wave` 1-based) and the endless HUD fraction (remaining/total while active,
  setup elapsed/setup while waiting). `milli` rounds and clamps, so the bar is always valid.
- Tests: the new family rule `the_boss_bar_is_one_aggregate_progress_over_the_gateway`
  (written red first; the full trajectory 1000 -> 1000 -> 900 -> 750), the old
  wave-scoped direction test retired into it (its 0.2.32 evidence stays in that run's
  notes section), and the eight other bar pins updated to the aggregate reading.
- `src/support.rs`: `ensure_boss_bar`'s doc says the gateway's progress, not the wave's
  remaining enemies.
- `tools/e2e.sh`: the bar legs read the aggregate: 1000/1000 at the first open and at wave 1,
  900 after two of five die (expected derived from the parsed zombie count: `1000 - killed*50`,
  plus the exact 900, the `Enemies:` differential, and the captured HUD frame), 750 at wave
  2's setup with a never-rising check; the live SELFTEST inversion stays on that direction.
  The crafting-table open step became one bounded-retry helper `open_crafting_table` after
  run 50778616110's sixth identical interact failed to open the table (the same interaction
  had opened it five times in that run; the retry re-aims and closes any other screen, the
  screen assertion unchanged).
- `horizon-mod.toml`/`Cargo.toml` 0.2.33; README's boss bar line updated.
- Deviations kept: the shared bar is one custom event for every gateway (0.2.15), and the
  timer still travels in the bar's name - upstream draws a separate timer bar.

### TDD red (hosted)

Run **50771730267** (push of `3329c39`): fmt `EXIT:0`; unit `EXIT:101` - exactly the new
test failed, `left: (0, 5)` vs `right: (1000, 1000)`, "nothing has been fought yet: the whole
gateway is ahead"; `128 passed; 1 failed`. e2e skipped by the `needs: ladder` gate.

### Hosted proof (50787578634, GitHub `ubuntu-24.04`)

Ladder: fmt `EXIT:0`, unit `128 passed; 0 failed`, clippy `EXIT:0` (0 warnings). Package
(built twice, compared): `PACKAGE_SIZE=107600`,
`PACKAGE_SHA256=9311d290…d919269f6`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`;
check reads `gateways 0.2.33 (native-mod, format
native-1/7ec3f5b46c…/e59da909…, for 26.3)`, fits `7ec3f5b  made for`. Deployed to
`ports/gateways/gateways.hmod` by `gh-slice.sh mirror`. E2E default: **PASS + `EXIT:0`**;
inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the bar fell to 900 of 1000 after two of five died (aggregate progress), so the inverted rising expectation can fail (selftest, must fail)`.
Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-50787578634/`.

The bar legs, parsed exact in `e2e-human.log`:

- wave 1: `Wave: 1/4 | Time: 43.3s | Enemies: 5`, `value/max` **1000/1000**.
- `kill @e[type=minecraft:zombie,limit=2]` -> `Killed 2 entities`, `zombies after killing two: 3`,
  `Enemies: 3`, `value` **900** (expected 900).
- wave 2's setup: `value/max` **750/1000**, not above the 900 before it.

The read-open frame `gateway-bossbar.png` (sha256 `0452891f…cb7ec`) shows the same: the HUD
bar nearly full (about nine tenths) under `Gateways: gateways:emerald_grove
[gateways:gateway]`, the chat reading `Enemies: 5`, `Killed 2 entities`, `Enemies: 3` and
`has a value of 900` (`../_shared/evidence/gateways/visual-verdict-50787578634.txt`).

### Upstream defect check

No upstream defect: the aggregate formula, the endless fraction and the plate all express
the same remaining progress, and the port now matches the normal HUD's. The shared single bar
(one custom event for every gateway) and the timer in the name remain recorded deviations,
not upstream bugs.

### Coverage (delta)

| Family | Status |
|---|---|
| the bar is one aggregate progress over the gateway (1000 at wave 1, 900 after two of five die) | tested (hosted: 1000/1000 then 900/1000; unit: exact trajectory) |
| the bar never rises across a wave boundary | tested (hosted: 750 at wave 2's setup <= 900; unit: 750 after 900) |
| the value follows the world's own count | tested (hosted: `Enemies: 3` = `ctl entities` zombies 3; expected 900 derived from it) |
| the inverted direction fails the run | tested (hosted SELFTEST: `FAIL: the bar fell to 900 of 1000 …`, `EXIT:1`) |
| the HUD frame after the two deaths | tested (visual: `gateway-bossbar.png` read-open, sha256 `0452891f…cb7ec`) |
| the endless HUD fraction (setup elapsed, remaining while fighting) | tested (unit; no carried definition is endless and bar-mode) |
| the separate timer bar | not carried (the timer travels in the bar's name - deviation kept) |
| everything 0.2.32 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.33)

> **0.2.33 - the boss bar measures the whole gateway.** The bar an open gateway shows now
> carries one progress across all its waves, as the original's HUD draws it: the wave's share
> of the gateway left, minus the killed fraction of the wave being fought, on a 1000-point
> scale. It starts full, is still full when wave 1 spawns, reads nine tenths after two of the
> five wave-1 zombies die, and three quarters as wave 2 sets up - never rising at a boundary -
> proven hosted through the vanilla `/bossbar` surface, with the inverted SELFTEST failing on
> that direction. The endless bar keeps the original's endless fraction. All seven gateways
> and their earlier legs behave exactly as in 0.2.32.

### Gaps left after this slice

The separate timer bar (the timer travels in the name); the tooltip's scroll index (the
`TooltipEvent` carries no scroll state); the message's red/underline style (no mod-built
`TextStyle`); the `boss.gateways.*` status lines as keys (the pin's formatter substitutes only
`%s`, the jar's templates use `%d`); the gateway-colour tint on the portal plane; the custom
gateway renderer geometry, particles and loop sound; the gate entity as the explosion's
source; the non-persistent fallback when `remove_on_failure=false`; `chanced`/`command`
failure kinds (no carried definition uses them); lives; apothic attributes (unregistered at
this pin); the exact removal reason (`DISCARDED` vs `UNLOADED`); JEI/Jade integration.

### Next slice

**The boss bar's separate timer bar.** Gap line: "the bar's wave-aggregate progress and
separate timer bar | not carried" - the aggregate half landed here, the timer half remains
(upstream draws it as the bottom bar: `(maxTime - ticksActive)/maxTime` while fighting,
`ticksActive/setupTime` during setup, `NormalGateClient.renderBossBar:155-168`). It fits
`deep` with no new pin API: a second custom bar (`gateways:gateway_timer`) through the same
`create_boss_bar`/`BossBarRef::set_value/set_max` surface. Concrete in-game assertion: at
wave 1 read `/bossbar get gateways:gateway_timer value|max` -> the remaining wave ticks of
its 1000-tick timer out of 1000 (two reads ten ticks apart differ by 10), after the wave's
timeout it reads 0, and during wave 2's setup it reads the setup elapsed (200 -> 0 at spawn),
each checked against the `Time:` field the status line prints; `SELFTEST=1` inverting the
timer's direction must fail `EXIT:1`, all seven gateways green the same run.

## The boss bar's timer bar (2026-12-22) - 0.2.34

The shared boss event now draws upstream's **two** HUD bars: the aggregate
`gateways:gateway` progress (0.2.33) and the separate `gateways:gateway_timer`
bar, the stage's timer in milli-units - the wave timer's remaining part while
the wave is fought (`(maxTime - ticksActive)/maxTime`), the setup's elapsed
part while the next wave waits (`ticksActive/setupTime`), the formula both
clients use for the bottom bar (`NormalGateClient.renderBossBar:155-168`,
`EndlessGateClient.renderBossBar`). **0.2.34**, **108,788 B**, sha256
`5207a614e7fb8b899a1500fd354a0e9fc144de02ee8141d69fdf137e89f2ed32`, pin
unchanged (`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`), built twice byte-identical hosted
(`BUILD_CMP=identical`). Registry verified at the gate via gh: `main` head
0.2.27 and PR #3442 OPEN (`submit/gateways-0.2.28`, title `Update gateways
0.2.33`), so 0.2.34 was unused. Nothing published; no PR touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 18 frame(s), sha256 8885581ca735a80837bac585e749991bec5454f2e67e2cea275ec6422b1e748e 44f253039c27e320bc1ff9bd4a4b978fc85b74ec02a5e93982efc5611006fbfe a13a38c4a01523f007de267b8b7754f49fc785ec21a4bcd744fb856bc72f79c3 1b1067f55d650718a9a7e248032fbd10e8791b2b813a4543c037e9b0ece99ee1 33dd2adef3c6bf8e8fb917a46ca5b393602d8023597cc7436d041ba58a493671 0c313a1c2cfa7bc3175fe3fbf8e423b3acb499bde93164413b47b11eb8aa67d5 a9edcf0197352a1f52d22e547419229e16da1a24b330608eb3af0405a444f376 fcb39fc65cefff68608eb779c83e02b67ba600c0016b78d81fa1c07576984518 fcb39fc65cefff68608eb779c83e02b67ba600c0016b78d81fa1c07576984518 fcb39fc65cefff68608eb779c83e02b67ba600c0016b78d81fa1c07576984518 7caa83b7eca4ff42f9723819037806e8c3419c5375f479e9fc81d812fddb16e5 5fb7a571665b1679c90e9dacb1137c8b1b14cc913f8db797a9c845c64c304695 7a3021518ce461eeee410e5d7f1e49d90673aefad196ed735ee5344f0d9e5025 b77c3d7496dcce1a4d11840023dfcc18973d5e7d64fce46661ba109cf2e12cab 969ab81e22f70ce7e3d97fb17b320c9b955e30603dad3c871ff4bc4c3d7f82d6 5ee6efdf8151085db55d28c8aff4ea28637ecbeac0763dd09e598ba597b57f04 e64413164d65b6eca7f56c7fecee4da399837959865682a92d9ff82c6c49bee4 e64413164d65b6eca7f56c7fecee4da399837959865682a92d9ff82c6c49bee4, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04 from `gh-slice.sh route --kind full --dry-run`: "github primary (pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 Sengi, 4 Groundbox, 5 CircleCI; GH active 0/20, GH core 98%)"; no dispatch was needed - the push-triggered run 50859304942 on ubuntu-24.04 is the run); single backend: no other backend tried

### Gate (the licence-cache jar re-read + the port's own reads)

- Scoped goal: the notes-tail `### Next slice` of 0.2.33, quoted in
  `var/migration/brief-slice-gateways-topup.md`: the boss bar's separate timer bar.
- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`,
  exit 0; `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an
  Update, never an Add`, exit 0; `precheck-mod.py` refuses a new dispatch
  (already ported - continue it).
- Registry: `main` head 0.2.27, PR #3442 OPEN; 0.2.34 unused. The brief's gate
  block quoted manifest 0.2.33 / package 107,600 B `9311d290…`; the port on disk
  when this respawn picked it up was already 0.2.34 / 108,788 B `5207a614…` (the
  implementation had landed before the respawn, the record had not).
- Jar census (`GatewaysToEternity-1.21.1-5.1.0.jar` at `../_shared/licence-cache/`):
  emerald_grove wave 1 = 5 zombies (setup 200, max 1000), wave 2 = 5 spiders
  (setup 200); `endless/blaze` boss_event `name_plate`.
- Upstream (`Shadows-of-Fire/GatewaysToEternity@73aa0726`): the bottom bar is the
  wave timer's remaining fraction fighting and the setup's elapsed fraction
  waiting; `createBossEvent` is null for a NAME_PLATE gateway, which draws the
  same bars on its plate.

### Landed

- `src/runtime.rs`: `TimerBarView { value, max }`, `Gate::timer_bar()` (`None`
  once the gateway finished or for a NAME_PLATE gateway) and `timer_parts()`
  (remaining/max while active, elapsed/setup while waiting), reusing `milli` on
  the 1000-point scale. The unit test
  `the_timer_bar_is_the_wave_timer_left_and_the_setup_elapsed` pins the
  trajectory 0 -> 500 (half the 200-tick setup elapsed) -> 1000 (wave 1 spawns,
  its timer full) -> 990 after ten ticks -> 0 exactly at `maxTime` (not a
  failure: upstream fails on `>`) -> `None` after the failure. Baseline 128
  tests intact, **129** total.
- `src/support.rs`: `TIMER_BAR = "gateways:gateway_timer"`, `timer_bar_name`
  (no status line - the status belongs to the main bar), `ensure_boss_bar`
  shows both bars, `remove_boss_bar` removes both, and both ids are adopted
  after a reload.
- `tools/e2e.sh`: the timer legs (2 bars on open; 855/1000 against the Time
  line's 856; ten ticks later 842 against 842; setup 135 (expected 130) and 355
  forty ticks later (expected 350); 848 at wave 2's spawn against 850), the
  timeout-boundary leg that steps the frozen clock and records
  `TIMER_BOUNDARY=SKIPPED` when the exact 0 cannot be held (measured 997 ->
  gone), and the live `SELFTEST=1` inversion moved to the timer's direction.
- `horizon-mod.toml`/`Cargo.toml` 0.2.34; README's boss bar line names the
  second shared bar.

### TDD red (hosted)

Run **50809204364**: fmt `EXIT:0`; unit `EXIT:101` - six
`E0599: no method named timer_bar found for struct runtime::Gate`; e2e skipped
by the `needs: ladder` gate.

### Hosted proof (50859304942, GitHub `ubuntu-24.04`)

Ladder: fmt `EXIT:0`, unit `129 passed; 0 failed`, clippy `EXIT:0` (0
warnings). Package (built twice, compared): `PACKAGE_SIZE=108788`,
`PACKAGE_SHA256=5207a614…d32`, `BUILD_CMP=identical`, `CHECK_EXIT=0`,
`FITS_EXIT=0`; check reads `gateways 0.2.34 (native-mod, format
native-1/7ec3f5b46c…/e59da909…, for 26.3)`, fits `7ec3f5b  made for`.
`gh-slice.sh mirror` deployed it to `ports/gateways/gateways.hmod`. E2E
default: **PASS + `EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the timer fell to 842 from 855 while the wave was fought (the wave timer runs), so the inverted rising expectation can fail (selftest, must fail)`.
Logs mirrored at
`../_shared/evidence/github-actions-probes/gateways/run-50859304942/`.

The timer legs, parsed exact in `e2e-human.log`:

- on open: `1 main, 1 timer (the record creates 2)`.
- wave 1: timer **855/1000** against the Time line's **856 ticks**; ten ticks
  later **842** against **842** (fell 13 vs 14 - the ctl round trip is several
  ticks, so the harness asserts a tolerance).
- wave 2's setup: **135** (Time line 174 left of 200 -> expected 130) and
  **355** forty ticks later (expected 350) - the setup elapsed rises.
- wave 2's spawn: **848** against the Time line's 850 of 1000 - the wave timer
  starts full and falls.
- the timeout leg: `TIMER_BOUNDARY=SKIPPED: the frozen clock did not hold (997
  -> gone)`; the stepped reads fell 995…5, then the bars were gone
  (`/bossbar list` empty) - the exact 0 boundary stays unit-pinned.
- the endless plate: no custom bars while the plate gateway is open, and its
  bottom bar's width fell 0.955 -> 0.94 with the timer.

### Upstream defect check

No upstream defect: upstream draws the same bottom-bar formula in both
clients, and the port now matches it. The shared single-bar pair (one event
for every gateway) remains a recorded deviation, not an upstream bug.

### Coverage (delta)

| Family | Status |
|---|---|
| timer bar created on open beside the main bar | tested (hosted: `/bossbar list` names both) |
| timer = wave timer left while fighting, against the Time line | tested (hosted: 855 vs 856; 842 vs 842 ten ticks later; 848 vs 850 at wave 2) |
| timer = setup elapsed while waiting, rising to full at spawn | tested (hosted: 135 (130), 355 (350) forty ticks later) |
| exact 0 at `maxTime`, not a failure; gone after it | unit-tested only - hosted `TIMER_BOUNDARY=SKIPPED` (the frozen clock did not hold) |
| the timer bar removed with the gateway / the last bar | tested (hosted: no custom bars after the timeout leg) |
| a name-plate gateway draws no custom timer bar | tested (hosted: no custom bars while the plate carries them) |
| the inverted direction fails the run | tested (hosted SELFTEST `EXIT:1`) |
| HUD frame of the two bars | tested (visual: `gateway-bossbar.png` read-open, sha256 `8885581c…748e`) |
| the endless timer (setup elapsed / remaining) | tested (unit) |
| everything 0.2.33 tested | tested - same hosted run, PASS + EXIT:0 |

### Changelog (0.2.34)

> **0.2.34 - the boss bar's timer.** The bar an open gateway shows is now a pair, as the
> original draws it: the aggregate progress of the gateway, and under it the stage's timer -
> the wave's remaining time while mobs are fought, the setup elapsed while the next wave
> gathers, on the same 1000-point scale. Proven hosted through the vanilla `/bossbar`
> surface (two bars on open, the timer falling with the wave and rising through a setup,
> checked against the status line's Time field), with the inverted SELFTEST failing on the
> timer's direction. All seven gateways and their earlier legs behave exactly as in 0.2.33.

### Gaps left after this slice

The timer's exact 0 boundary in game (unit-pinned; the frozen-clock read could not
hold it); the tooltip's scroll index; the message's red/underline style; the
`boss.gateways.*` status lines as keys; the gateway-colour tint on the portal
plane; the custom renderer geometry, particles and loop sound; the gate entity
as the explosion's source; the non-persistent fallback when
`remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic
attributes (unregistered at this pin); the exact removal reason; JEI/Jade.

### Next slice

**The timer's exact 0 boundary in game.** Gap line: `TIMER_BOUNDARY=SKIPPED: the
frozen clock did not hold (997 -> gone)` in the 0.2.34 run. It is an evidence
slice, not a product change: the unit test already pins `ticksActive == maxTime
-> 0, not failed`, and the in-game read is what is missing. First step is the
gate: measure why the frozen `tick step 1` + `bossbar get` round trip advances
~11 ticks (the quoted reads 995, 984, … 5), and find a read that lands on the
boundary (a `tick step` to exactly `maxTime-1` then one read, or a
scoreboard-store of the bar value in the same command). Concrete assertion:
with the gate frozen one tick before its wave timeout, `bossbar get
gateways:gateway_timer value` reads 1, one step later it reads 0 while the gate
has NOT failed (no failure line), and the next step removes it; `SELFTEST=1`
inverting the expected boundary read must fail `EXIT:1`, all seven gateways
green the same run. No version bump unless the harness work reveals a product
defect.

## The timer's exact 0 boundary in game (2026-12-22) - no version

The 0.2.34 run left `TIMER_BOUNDARY=SKIPPED: the frozen clock did not hold
(997 -> gone)`; this slice reads the boundary exactly in game. It is an
**evidence slice**: no product byte changed - the delivered package stays
**0.2.34**, **108,788 B**, sha256
`5207a614e7fb8b899a1500fd354a0e9fc144de02ee8141d69fdf137e89f2ed32` - only
`tools/e2e.sh` did. Registry verified at the gate via gh: `main` head 0.2.27
and PR #3442 OPEN (`submit/gateways-0.2.28`, title `Update gateways 0.2.34`,
carrying 0.2.34 and 0.2.33). Nothing published; no PR touched. Hosted run
**50951751813** (`ubuntu-24.04`): e2e default **PASS + EXIT:0**, inverted
SELFTEST **EXIT:1**, 18 shot frames read-open.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 18 frame(s), sha256 b7206edf0d6eab9ceeaf616ce398f97f9cd57b86a8fd847df125b6832341aa5e 3c95949b978ee30b366815a269ca92ba244f7a77a3f341aec7baaef496b84201 94f9c1576f6e355fba12a6179d6b675596b6e0e7e774651874c3f1c8cc43a804 b1fb46f17ef01070ce8df3b8172d504c96a241d953ff494c73de80e36ec4f4e2 90cee08d2d88ff97171693658765ec8af083e50178785d5c72346b60b235474f 83684f3770e3ad18e071711a3390768f9ae2f253f370142036323abd3ccc4ec3 92d57176df423ecba0e9b3f3b9d4789aa80909037649f50ac64fb762f3602e71 df80c1321d33b6fbe36fac640c0757838124d6930b65dcf16884c470512c9c2e df80c1321d33b6fbe36fac640c0757838124d6930b65dcf16884c470512c9c2e df80c1321d33b6fbe36fac640c0757838124d6930b65dcf16884c470512c9c2e 96d46b178943e763fc244dd2c48c1e0c0b0af65b275aea0829a7d27a4b16beb1 e0f3e274ef712f1b0ecae66fc9fda5954a2aa38a967a6cfd95d9bb4bcd2214a6 a373377531a8ac07e98b935fabac266ad9880e52d6ae51bf0003a34c2feb3239 d1a7004d3fcc98de5d8ce4dddbf6e9429c0e4e485333bf63898919f0be3f0743 6f3a3430e7b65c4ee6d64beecf57c80f36d204c96111e02e1783f443f6e1ec88 bfef53ea97730cb49963fb02322fee779ca6ce3fe7d7e1f0a0bb6f1445726815 3011ca686b9e36923e67ee33aacebefa2a274337e07bb299edf03c5ec344b854 3011ca686b9e36923e67ee33aacebefa2a274337e07bb299edf03c5ec344b854, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04 from `gh-slice.sh route --kind full --dry-run`: "GH queued: active 39 >= limit 20; Cloudflare ineligible (platform boundary); Sengi unavailable (credits-exhausted); Groundbox unavailable (quota-exhausted); CircleCI token invalid/suspended"; no dispatch was needed - the push-triggered run 50951751813 on ubuntu-24.04 is the run); single backend: no other backend tried

### Gate

- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`, exit 0;
  `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an Update, never an Add`, exit 0.
- Registry: `main` head 0.2.27; PR #3442 OPEN carrying 0.2.34 (head `adaea444…` of
  `AdLf0208/horizon-mods`, `submit/gateways-0.2.28`); 0.2.34 is the delivered version and this
  slice adds no version.
- Delivered package at the gate: 0.2.34, 108,788 B, `5207a614…f2ed32`; manifest
  `horizon-mod.toml` version 0.2.34 at pin `7ec3f5b…` + mixins `e59da90…`.

### The frozen-clock root cause (the brief's first step)

Measured in run 50859304942: after ONE `tick step 1`, the timer reads fell
995 984 … 5 and the bar was gone - ~11 ticks per read, the wave running at
20 tps. The pin source explains it, so it is not a flake:

- `tick step N` only sets `frozen_ticks_to_run = N` and returns
  (`horizon-gameplay/src/commands/misc.rs:187-193`; `TickRateManager::tick`
  consumes one per tick, `horizon-client/src/clock.rs:178-183`). The N ticks
  then run over the next N server ticks - the reads race them.
- The gateway is driven from `level_tick_post`, which the pin dispatches even
  while the level is frozen: `observe_level = running.is_some() && server`
  (`game/world/levels.rs:1351`) and `native_level_tick_post` is called outside
  the `tick_world(running)` gate (`:1414-1416`). `LevelTickPostEvent` carries
  only `level` (no running flag), so the port cannot know the level is frozen.
- Upstream's gateway is an entity, whose tick `/tick freeze` stops; this
  record-driven port is not stopped by it. Recorded as a gap below.

So `tick freeze` + `tick step` cannot hold this gateway. The boundary is
sampled **in-tick** instead.

### Landed (harness only, `tools/e2e.sh`)

- The timeout gate's arena was widened to 24x24 (fills 19..42) - spawn_range 8
  put wave mobs off the old 9x9 platform, they fell into the End void, the wave
  completed and the timer restarted (measured in runs 50926962217 and
  50930254807: zero reads and no failure line, then a rise).
- A scheduled datapack function (`gateways:timer_probe`, one command per
  server tick) samples the shared `gateways:gateway_timer` bar into
  scoreboards. Two pin facts shaped it: a function stops at its first failed
  command, and `execute store result` delivers **0** even when the inner
  command fails (`commands/execute.rs:334-339`), so a missing bar cannot be
  told from a real 0 by value. The probe therefore reads `execute store
  success` (#ok) and `store result` (#cur), books the previous tick's outcome
  at the top of the next tick (the `schedule` is the FIRST command, so the
  chain always survives), and records #prezero, #zeros, #after0, #min,
  #rises, #frozen and the last six good samples #v1..#v6.
- The leg asserts the timeout gate is the ONLY open gateway at the probe
  (one block display), exactly the two bars, and that the failure line
  (`Wave Timer Expired`) arrives - read with `ctl wait-for chat`, because a
  command reply's chat array keeps only the newest line.

### Hosted proof (50951751813, GitHub `ubuntu-24.04`)

Ladder: fmt `EXIT:0`, unit `129 passed; 0 failed`, clippy `EXIT:0` (0
warnings). Package (built twice, compared): `PACKAGE_SIZE=108788`,
`PACKAGE_SHA256=5207a614…f2ed32`, `BUILD_CMP=identical`, `CHECK_EXIT=0`,
`FITS_EXIT=0`; `gh-slice.sh mirror` deployed the same bytes. E2E default
**PASS + EXIT:0**; inverted SELFTEST **EXIT:1**:
`FAIL: SELFTEST: the timer read 0 exactly at the wave timeout (1 read(s), the tick before it 1) and the gate failed only after it, so the inverted never-zero expectation can fail (selftest, must fail)`.

The boundary lines, parsed exact in `e2e-human.log`:

- `the probe is sampling: min after ten ticks 969` - the scheduled function runs.
- `the timeout's failure line arrived: Wave Timer Expired` - the gate ended by
  the wave timeout, not by a completion or a discard.
- `boundary probe: one tick before the first 0 it read 1; 0 read 1 time(s);
  smallest 0; removed right after a 0: 1; rises 0; frozen 1` - the timer read
  **1** one tick before the boundary, held an exact **0** once, and the bar was
  removed only after that 0 (`#after0 = 1`, `#frozen = 1`), with the timer
  never restarting (`#rises = 0`, so no wave advanced).
- `/bossbar list after the timeout -> There are no custom bossbars active`.

The unit test pins the same rule (`ticks_active > max_wave_time` fails;
`== maxTime` is 0 and is not a failure). In game the 0 is sampled once: the
glue writes the bar before the gate's tick (`ensure_boss_bar` precedes
`gate.tick` in `support.rs`), so the second clamped 0 of the failing tick is
removed in the same tick and never reaches a sample - the unit test's
post-tick view and the in-game samples express the same rule.

### Coverage (delta)

| Family | Status |
|---|---|
| exact 0 at `maxTime`, not a failure; gone after it | tested (hosted: 1 -> 0 -> removed after the 0, rises 0, `Wave Timer Expired`) |
| the read is in-tick, not a ctl round trip | tested (hosted: the scheduled probe's samples; the freeze race is the recorded root cause) |
| the inverted boundary expectation fails the run | tested (hosted SELFTEST `EXIT:1`) |
| everything 0.2.34 tested | tested - same hosted run, PASS + EXIT:0 |

### Changelog

No version. The package is unchanged (0.2.34, 108,788 B, `5207a614…`); the
harness now proves the timer's exact 0 boundary in game instead of skipping it.

### Gaps left after this slice

- **The gateway ignores `/tick freeze`.** Its driver, `level_tick_post`, fires
  while the level is frozen and carries no running flag; upstream's entity
  gateway would stop. The frozen-clock technique cannot be used on this port
  until it is gated (needs a `world_running` read, e.g. cached from
  `server_tick_start`/`server_tick_end`, whose event carries it).
- Unchanged: the tooltip's scroll index; the message's red/underline style;
  the `boss.gateways.*` status lines as keys; the gateway-colour tint on the
  portal plane; the custom renderer geometry, particles and loop sound; the
  gate entity as the explosion's source; the non-persistent fallback when
  `remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic
  attributes (unregistered at this pin); the exact removal reason; JEI/Jade.

### Next slice

**Make the record-driven gateway respect `/tick freeze`.** Gap line: "The
gateway ignores `/tick freeze`" above (found by this slice's root-cause step).
Gate first: confirm `server_tick_start`/`server_tick_end` are stamped at
`7ec3f5b` and that `ServerTickStartEvent`/`ServerTickEndEvent` carry
`world_running` (the SDK doc says a frozen world carries it false), then cache
it in `support.rs` state and skip the gateway tick while the world is frozen
(upstream's entity gateway does not tick when frozen). The in-game assertion:
open a gateway in The End, freeze, `ctl wait 100` - the timer bar value and
the aggregate bar value are unchanged and no wave advances; `tick step 5`
moves the timer by exactly 5; unfreeze and it falls again; `SELFTEST=1`
inverting the unchanged expectation fails `EXIT:1`, all seven gateways green
the same run. This also lets the boundary leg return to the brief's original
frozen-clock form.

## /tick freeze holds the record-driven gateway (2026-12-22) - 0.2.35

The record-driven gateway now follows the server's running state: while
`/tick freeze` holds the world, open gateways hold too, and a requested
`/tick step N` advances them exactly N ticks. **0.2.35**, **110,266 B**, sha256
`5cbb887989e9238dde8348949ebe18227ace16c513ea097266b7552080a5505a`, pin
unchanged (`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`), built twice byte-identical hosted
(`BUILD_CMP=identical`). Registry verified at the gate via gh: `main` head
0.2.34 (PR #3442 `Update gateways 0.2.34` merged 2026-12-22T02:11:27Z), no open
`gateways` PR, so 0.2.35 was unused. Nothing published; no PR touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 18 frame(s), sha256 4899d4144d535a5148b799dfa4a8dfc90d16fe65f30a3c6ba8ada6e2f738e3d7 015a4f3fce9193fa41312227c440e312606a2d78c9d1626db99b47edfb6858d4 7bdd10381b94b2465efc2a9898bb29d80df3663903703fadf5b55ab09eebe089 49bec727f8110f28871ba3bd118059cb723cd617e6d12f930b67e3feebbae81c 8f2b1aa6ddce7286b1b0459ea82e3d4e589b4ea8b73edb4cbe7bbfc864cee5d6 4453b33fd4190ef7d0023e1fe5091b166dc3e1156e6a0857dead0b93ad395659 dc32d3640e5b209252eed4c3564053a8e6430bde57d33726fff9ecf993558b1a 67796e765c71e11ec10011c111e4f41efc386a138c757372153b7e2f1327caba 67796e765c71e11ec10011c111e4f41efc386a138c757372153b7e2f1327caba 67796e765c71e11ec10011c111e4f41efc386a138c757372153b7e2f1327caba 955aa19b2f39f205cc4653979fd736ae8b81335c678c5afcde2f0452be606631 0cc77731003ca504bd34960697e0732f35ce293306d48a7305e2c575496754de 0a1cdd8e4d5c500fb1933f855298478e2e237701bb5ab8719bfd3b1789a4d8a7 8f3ce93eb4e2da6ae83855127b4251b8c705ea496cce714ddbe9b34e2df7fe54 e73bf3db39c2f345e07fde1b775179cd70a13778f71e108faff03bbd27bb9917 6a8ce0dd33e096ce6601259a732a2c64605b95fad0fbc5a772086808486d9373 6037ff9fd8d801dbe4739c5a8967cce625dad4f1707780afe10f112fcd54a1ca 6037ff9fd8d801dbe4739c5a8967cce625dad4f1707780afe10f112fcd54a1ca, verdict recorded, PNGs deleted

CI: backend=github (the push-triggered run 50972934605 ran on GitHub-hosted ubuntu-24.04 and no dispatch was needed; a `gh-slice.sh route --kind full --dry-run` at the gate would have selected sengi for a fresh dispatch because GitHub's circuit was open then - a push-triggered run uses the default GitHub-hosted runner); single backend: no other backend tried

### Gate (pin surface first)

- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`, exit 0;
  `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an Update, never an Add`,
  exit 0; `precheck-mod.py gateways` exits 3 ("already ported - continue it"), the expected
  answer for a continuation slice.
- Registry (gh, live): `main` head 0.2.34, PR #3442 MERGED 2026-12-22T02:11:27Z, no open
  gateways PR. Delivered package at the gate: 0.2.34, 108,788 B, `5207a614…f2ed32`.
- The pin surface, before any code: `hook:server_tick` is stamped in the 7ec3f5b
  `surface.json` with `phase: ServerTickPhase`, whose `ServerTickStart`/`ServerTickEnd`
  both carry `world_running` ("false for a frozen step, when the world does not advance").
  In the pin source `game/world/levels.rs` takes `running` from `clock.tick_world_runs()`
  (:1330) and passes it both to `native_lifecycle_server_tick_start(running)` (:1349) and
  to `tick_world(running)` (:1406), while `native_level_tick_post` (:1415) fires outside
  that gate under `observe_level = running.is_some() && server` (:1351). So the event's
  flag is exactly the value the level's own tick uses, and `level_tick_post` has no other
  route to it - the cached flag is the faithful guard.

### Landed

- `src/support.rs`: `WORLD_RUNNING: AtomicBool` (starts true), `on_server_tick(phase)`
  (Start/End -> `world_running`, a non-exhaustive unknown phase counts as running),
  `world_running()`, and the early return in `level_tick` while frozen. The unit test
  `a_frozen_world_holds_the_gateway_and_a_step_runs_it` pins true -> false (freeze) ->
  false (end phase keeps it) -> true (a step reports running). 130 tests in the port.
- `src/lib.rs`: `fn server_tick` caches `event.phase`; the module doc's hook table names it.
- `tools/e2e.sh`: the freeze leg in the timeout section - freeze, 100 frozen ticks with the
  timer, the aggregate bar and the status line unchanged, a 1-tick step (the HUD write
  precedes the gate's tick, so this flush makes the next read exact), a 5-tick step exact,
  unfreeze and the timer falls. The boundary SELFTEST inversion is retired (proven in
  50951751813); SELFTEST now inverts the freeze hold.
- `horizon-mod.toml`/`Cargo.toml` 0.2.35; README's running-state bullet.

### TDD red (hosted)

Run **50971128652**: fmt `EXIT:0`; unit `EXIT:101` - `E0425: cannot find function
on_server_tick/world_running` and `E0433: cannot find type ServerTickPhase`, all in the new
test; e2e skipped by the `needs: ladder` gate. (The first push, 50969014541, stopped at fmt
on the new test's line wrapping; it was re-formatted by hand to the diff the check printed -
rustfmt is not run on the host - and re-pushed.)

### Hosted proof (50972934605, GitHub `ubuntu-24.04`, attempt 2)

Ladder: fmt `EXIT:0`, unit `130 passed; 0 failed`, clippy `EXIT:0` (0 warnings). Package
(built twice, compared): `PACKAGE_SIZE=110266`, `PACKAGE_SHA256=5cbb8879…5505a`,
`BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; check reads `gateways 0.2.35
(native-mod, format native-1/7ec3f5b46c…/e59da909…, for 26.3)`, fits `7ec3f5b  made for`.
`gh-slice.sh mirror` deployed it to `ports/gateways/gateways.hmod`. E2E default:
**PASS + `EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the gateway held while frozen (timer 994 for 100 ticks, aggregate 1000) and a step moves it, so the inverted always-falls expectation can fail (selftest, must fail)`.
Logs mirrored at
`../_shared/evidence/github-actions-probes/gateways/run-50972934605/`, `SHOT_GATE=PASS frames=18`.

Attempt 1 of the same commit failed in a later, unrelated leg: `placed block at -3 97 -6:
minecraft:air`, then `FAIL: the placed completion spawner spawned no wither skeleton in
700 ticks (its SpawnData tag did not survive)`. `gh run rerun --failed` on the same sha
passed (attempt 2), so it is a harness flake of a vanilla spawner placement, not this
slice's change; both attempts' logs are in the same mirror. (Earlier runs 49657965887 and
49662833711 hit the same spawner failure before the dark-pocket fix.)

The freeze leg, parsed exact in `e2e-human.log`:

- `tick freeze -> ...{"chat":["The game is frozen"],"ok":true}`.
- `frozen 100 ticks: timer 994 -> 994, aggregate 1000 -> 1000` - held, and the
  `/bossbar list` status line was identical before and after.
- `after a 1-tick step: timer 994 -> 993` - one tick moves it by exactly 1.
- `after a 5-tick step: timer 993 -> 988` - five ticks move it by exactly 5.
- `after unfreeze: timer 988 -> 968` - falls again.

### Upstream defect check

None: upstream's gateway is an entity, which `/tick freeze` stops, and the port now stops
with it. The shared single-bar pair stays a recorded deviation, not an upstream bug.

### Coverage (delta)

| Family | Status |
|---|---|
| the gateway holds while `/tick freeze` holds the world | tested (hosted: timer 994 -> 994 and aggregate 1000 -> 1000 over 100 frozen ticks, status line unchanged) |
| a `/tick step N` advances exactly N ticks | tested (hosted: 1-tick step moves the 1000-unit wave timer by 1, 5-tick step by 5) |
| unfreeze resumes the gateway | tested (hosted: 988 -> 968) |
| the inverted freeze expectation fails the run | tested (hosted SELFTEST `EXIT:1`) |
| everything 0.2.34 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.35)

> **0.2.35 - the gateway respects `/tick freeze`.** A frozen world holds every open
> gateway: the wave timer, the aggregate bar and the wave itself stop, and a requested
> `/tick step N` advances them exactly N ticks before holding again - as upstream's entity
> gateway stops when the world does. The record reads the running flag from the server
> tick's phase, because the level tick hook still fires while frozen and carries no flag.
> Proven hosted (frozen 100 ticks unchanged, steps of exactly 1 and 5, unfreeze resumes)
> with the inverted SELFTEST failing on the hold. All seven gateways and their earlier
> legs behave exactly as in 0.2.34.

### Gaps left after this slice

- The timer boundary in the frozen-clock form: the in-tick probe remains the proof; now
  that a freeze holds the gateway, the boundary can be stepped to exactly.
- Unchanged: the tooltip's scroll index; the message's red/underline style; the
  `boss.gateways.*` status lines as keys; the gateway-colour tint on the portal plane; the
  custom renderer geometry, particles and loop sound; the gate entity as the explosion's
  source; the non-persistent fallback when `remove_on_failure=false`; `chanced`/`command`
  failure kinds; lives; apothic attributes (unregistered at this pin); the exact removal
  reason; JEI/Jade.

### Next slice

**Return the timer boundary leg to the frozen-clock form.** Gap line: the boundary
section's in-tick probe (kept because "the frozen clock did not hold" in the 0.2.34 run),
now that `/tick freeze` holds the gateway. Concrete assertion: with a wave-1 gate open and
the world frozen, read `bossbar get gateways:gateway_timer value` as T, `tick step T-1`,
read **1**, `tick step 1`, read **0** with no failure line yet, `tick step 1`: the bar is
gone and `Wave Timer Expired` arrived; `SELFTEST=1` inverting the boundary read (expecting
the bar to skip 0) must fail `EXIT:1`, all seven gateways green the same run. Harness-only,
no version bump unless it reveals a product defect.

## The timer boundary on the frozen clock (2026-12-22) - no version

The timer's exact 0 boundary is read on the **frozen clock** now instead of
being sampled in-tick by a scheduled datapack function. This is an **evidence
slice**: no product byte changed - the delivered package stays **0.2.35**,
**110,266 B**, sha256
`5cbb887989e9238dde8348949ebe18227ace16c513ea097266b7552080a5505a`, pin
unchanged (`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`) - only `tools/e2e.sh` changed. The
hosted ladder rebuilt the package twice byte-identical and `gh-slice.sh mirror`
deployed the same bytes. Registry verified at the gate via gh: `main` head
0.2.34, no open `gateways` PR (0.2.35 is queued for the orchestrator's
publish). Nothing published; no PR touched. Hosted run **50988699828**
(`ubuntu-24.04`): e2e default **PASS + EXIT:0**, inverted SELFTEST **EXIT:1**
at the boundary read, 18 shot frames read-open.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 18 frame(s), sha256 69f62e623a7077ce79932a84e176eb3ad3e1c756861c601dcdbecb15048b9f18 34cbc5a3ebe2209435b436a0dc13df496ab94f6775da7db45a2e70045d56d2f8 21750581c7aa11d3efb090c0b472e1d1d0a112a3a9c4a7fa08c4c17854e95be2 388645f5eb20383616a5fd178b241d354880868574da189ed05c074feabc32d9 13c6be7b12b775739a4c377493e67025a2c55850b14478164b2e42d2b4e6a2c1 38967de1a79ba46ff83382d278b5bf3c37b02af0bde7d6dd5883006389870869 ccce488fadbccc20232f17e26142f987a5cb046911ad0d38c1e34bbf3e2f49d7 3122d3aa9bbd46560767b0cfb2b0ccb3116c3c7dbf293bf4f933e5db6feebf5c 3122d3aa9bbd46560767b0cfb2b0ccb3116c3c7dbf293bf4f933e5db6feebf5c 3122d3aa9bbd46560767b0cfb2b0ccb3116c3c7dbf293bf4f933e5db6feebf5c c1603cd420554991377d44728cab67b68e6840377023be399c1f9694199e9e9c 2ca8555e1b9875b6a5e798046ceb41b07de80a514e2dd63ae03e83f2b6f0b91f 13b5033c1b6701de00f34c1a5e9887f3755b2a1d10e9d624eae3c54e82fb3562 b1fb76fd2f937d957930f30efe37514c042079894c56730c8d815fe04b7bab2f ca443f59efe218c82eca8f992992650db5d8ac2442d36a30896ae20889637e7b 2d85d47756d4cb2241b914ca3fbb421c7d1dc7937e706320980789a023a1fa20 7f94ecf8ddc53f5929b01df2d42dc3dc8fe2869b37a3bdda4e9cc8b288091c73 7f94ecf8ddc53f5929b01df2d42dc3dc8fe2869b37a3bdda4e9cc8b288091c73, verdict recorded, PNGs deleted

CI: backend=github (the push-triggered run 50988699828 ran on GitHub-hosted ubuntu-24.04 and no dispatch was needed; the first attempt 50985823208 failed in the new leg and stays in its own mirror); single backend: no other backend tried

### Gate

- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`,
  exit 0; `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an
  Update, never an Add`, exit 0; `precheck-mod.py gateways` exits 3 ("already
  ported - continue it"), the expected answer for a continuation slice.
- Registry (gh, live): `main` head 0.2.34, no open gateways PR. Delivered
  package at the gate: 0.2.35, 110,266 B, `5cbb8879…5505a`; manifest 0.2.35 at
  the pin.
- No jar inventory re-derived: the slice is harness-only and carries no content
  family; the jar stays in `licence-cache/`.

### Landed (harness only, `tools/e2e.sh`)

- The in-tick probe is gone: the scheduled `gateways:timer_probe` datapack
  function, its scoreboards (`#ok/#cur/#last/#prezero/#zero/#zeros/#after0/#min/
  #rises/#frozen/#v1..#v6`) and the probe-pack reload were removed with the leg
  they served.
- The boundary is reached exactly on the frozen clock (the 0.2.35 behaviour: a
  freeze holds the gateway, a step advances it exactly): with the timeout gate
  at wave 1 and the world frozen, T is read from `gateways:gateway_timer`;
  `tick step T-1` reads **1**; `tick step 1` reads **0** while both bars and the
  gateway display are still alive and the chat holds no timeout line;
  `tick step 1` removes the bars and the failure line `Wave Timer Expired`
  arrives.
- The /tick freeze leg (hold over 100 frozen ticks, steps of exactly 1 and 5,
  unfreeze resumes) is unchanged; its SELFTEST inversion is retired.
- The live `SELFTEST=1` inversion is the boundary read: the inverted
  expectation says the bar skips 0.

### Hosted proof (50988699828, GitHub `ubuntu-24.04`)

Ladder: fmt `EXIT:0`, unit `130 passed; 0 failed`, clippy `EXIT:0` (0
warnings). Package (built twice, compared): `PACKAGE_SIZE=110266`,
`PACKAGE_SHA256=5cbb8879…5505a`, `BUILD_CMP=identical`, `CHECK_EXIT=0`,
`FITS_EXIT=0`; check reads `gateways 0.2.35 (native-mod, format
native-1/7ec3f5b46c…/e59da909…, for 26.3)`, fits `7ec3f5b  made for`. E2E
default: **PASS + `EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the timer read 0 exactly at the wave boundary (stepped from 1) while the gate had not failed, so the inverted skip-0 expectation can fail (selftest, must fail)`.
Logs mirrored at
`../_shared/evidence/github-actions-probes/gateways/run-50988699828/`,
`SHOT_GATE=PASS frames=18`.

The boundary lines, parsed exact in `e2e-human.log`:

- `the timer when the boundary leg froze: 966`
- `after stepping 965: timer 1 (expected 1)`
- `after stepping 1 more: timer 0 (expected 0: the boundary, not a failure)`
- `the bars at the 0 boundary -> There are 2 custom bossbar(s) active: [... Wave: 1/4 | Time: 0.0s | Enemies: 5], [... [gateways:gateway_timer]]`
- `gateway displays at the 0 boundary: 1 (the gate is alive)`
- `'Wave Timer Expired' lines in the chat at the 0 boundary: 0 (expected 0)`
- `after stepping past the boundary: timer 'gone', bars -> There are no custom bossbars active`
- `the failure line after the boundary: 'Wave Timer Expired'`

The first attempt (50985823208) failed only the leg's last read: `wait-for
chat` baselines its `--since` at call time (`game/runtime/events.rs`) and the
line arrived in the tick right after the step, before the call. One root
cause, one fix: the harness reads the line from the chat history. The boundary
sequence itself (966 -> 1 -> 0 -> gone) was identical in both runs.

### Coverage (delta)

| Family | Status |
|---|---|
| exact 0 at `maxTime` on the frozen clock: T -> 1 -> 0 (bars and display alive, no line) -> gone + the timeout line | tested (hosted 50988699828) |
| a frozen step moves exactly its ticks (T-1 to 1, then 1 to 0) | tested (hosted) |
| the inverted boundary read fails the run | tested (hosted SELFTEST `EXIT:1`) |
| the /tick freeze hold, the 1/5-tick steps and unfreeze resuming | tested (hosted, unchanged) |
| everything 0.2.35 tested | tested - same hosted run, PASS + EXIT:0 |

### Changelog

No version. The package is unchanged (0.2.35, 110,266 B, `5cbb8879…`); the
harness reads the timer's exact 0 boundary on the frozen clock, and the
in-tick probe is retired.

### Gaps left after this slice

- The intermittent spawner-placement flake in the hellish completion leg
  (0.2.35 run 50972934605 attempt 1: `placed block at -3 97 -6: minecraft:air`,
  the rerun passed; also runs 49657965887 and 49662833711).
- Unchanged: the tooltip's scroll index; the message's red/underline style; the
  `boss.gateways.*` status lines as keys; the gateway-colour tint on the portal
  plane; the custom renderer geometry, particles and loop sound; the gate entity
  as the explosion's source; the non-persistent fallback when
  `remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic
  attributes (unregistered at this pin); the exact removal reason; JEI/Jade.

### Next slice

**Make the completion-spawner placement deterministic.** Gap line: the
spawner-placement flake above (a `ctl place` reply was ok while the block read
`minecraft:air`, and a rerun passed). It fits `deep` as harness hardening of
this port's e2e, no product change. Concrete assertion: after `ctl place -3 97
-6 --item minecraft:spawner`, `ctl block -3 97 -6` reads `minecraft:spawner`
before any spawn wait (a bounded re-place with the measured reason if it does
not), the wither skeleton then spawns as it does now, and `SELFTEST=1`
inverting the placed-block read fails `EXIT:1`.

## The completion-spawner placement (2026-12-22) - no version

The hellish completion spawner leg now asserts its placement before it waits on
anything the spawner does: after `ctl place -3 97 -6 --item minecraft:spawner`,
`ctl block -3 97 -6` must read `minecraft:spawner`, with a bounded re-place
(5 attempts) that echoes the place reply and the spawner inventory count when
the read differs. This is an **evidence slice**: no product byte changed -
the delivered package stays **0.2.35**, **110,266 B**, sha256
`5cbb887989e9238dde8348949ebe18227ace16c513ea097266b7552080a5505a`, pin
unchanged (`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`) - only `tools/e2e.sh` changed. The
hosted ladder rebuilt the package twice byte-identical and `gh-slice.sh mirror`
deployed the same bytes. Registry verified at the gate via gh: `main` head
0.2.34, no open `gateways` PR (0.2.35 is queued for the orchestrator's publish).
Nothing published; no PR touched. Hosted run **51005097504** (`ubuntu-24.04`):
e2e default **PASS + EXIT:0**, inverted SELFTEST **EXIT:1** at the placed-block
read, 18 shot frames read-open.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/none (no Rust change)

Visual: screenshots read-open 18 frame(s), sha256 e138d54504c1280a769494fdafffb612cbd54b15b2482b5901097cadbe57c4d5 c4b929f8c1ac713e34c4a977bf94a7358efefc060b34cb8de2df85c92529adf9 c7bafdfd7552fe48bc0b9235f2736ec0d0d4ecfdeb0d7f398faa1c65d230c4af 3f3ef2c9b46bf027802d4ae410239fbb0a01f12dba9b6ca8bc341541d86a5d22 cc76f6888e519fa5e36ec775b422720804398d5e1ccaef33507f8744ab03e675 5b102845c59c075edc6081940878ce5c6e5255646195bd53c8eaec96ab09cc4d 0967766d3d70159c524078e28ca2879e8841ebb87cd04a97e52a2689017884ae ab6f39c2a9daed36314c1c56417aa80867b95b72357af1fbde17f1cf8b0408f7 ab6f39c2a9daed36314c1c56417aa80867b95b72357af1fbde17f1cf8b0408f7 ab6f39c2a9daed36314c1c56417aa80867b95b72357af1fbde17f1cf8b0408f7 665bcd8c8b4c62797c27804a0994956d435cdbf51916f91982fab915ece7c6be 196d38b3bf735031ffb30d1e59b6fd4560d4ac450df4d36ed6dc52ab2a42dc26 fff7af4dd351b282bddbe72916398952f438d36e14753b39c6e2d30cc971ddfc 31fc269d1a8642416c796d1566c75020b589e1a500063a657cfed0a65d3e7ade 4449f55462932f5922ec8c5d1d5fdda2a3e3b77acfea3982f001c4067e67acd4 41341432f676b501af1cdaf7d9a4b144f3287cd3541d990cbf73600a544a688e 5ee9eadd5cbceb08ed865a4d6b6979bc08455c50a5897e5a1d3cff9f5d7e0966 5ee9eadd5cbceb08ed865a4d6b6979bc08455c50a5897e5a1d3cff9f5d7e0966, verdict recorded, PNGs deleted

CI: backend=github (the push-triggered run 51005097504 ran on GitHub-hosted ubuntu-24.04 and no dispatch was needed; `gh-slice.sh route --dry-run` at the gate would have answered GH queued fallback - GitHub at capacity 23/20 active jobs, Sengi queued backlog 5 >= 4, Groundbox quota-exhausted, Circle token invalid - while a push-triggered run always uses the default GitHub-hosted runner; the first run of the new leg 50997234804 failed twice - attempt 1 the unrelated crafting-table flake, attempt 2 the leg's own uncaptured place error - and stays in its own mirror); single backend: no other backend tried

### Gate

- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`,
  exit 0; `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an
  Update, never an Add`, exit 0; `precheck-mod.py gateways` exits 3 ("already
  ported - continue it"), the expected answer for a continuation slice.
- Registry (gh, live): `main` head 0.2.34, no open gateways PR. Delivered
  package at the gate: 0.2.35, 110,266 bytes, `5cbb8879…5505a`; manifest
  0.2.35 at the pin.
- No jar inventory re-derived: the slice is harness-only and carries no
  content family; the jar stays in `licence-cache/`.

### Landed (harness only, `tools/e2e.sh`)

- The placement is an assertion, not a side effect: the `ctl block` readback of
  `-3 97 -6` must be `minecraft:spawner` before the spawn wait, and a mismatch
  re-places up to five times, printing the place reply (its `ok`/`changed`/
  `error`) and the spawner inventory count as the measured reason.
- Before the loop the spawner is selected from the hotbar; if the pickup left
  it in a main row, the inventory screen shifts it to hotbar 0
  (`open-inventory` + `click-slot` + `close`) - `--item` only reads the hotbar.
- The wither-skeleton failure path now dumps `data get block -3 97 -6` so a
  lost `SpawnData` tag is measured instead of assumed.
- The live SELFTEST inversion is now the placed-block read (the inverted
  expectation says the block never reads spawner). The frozen-clock timer
  boundary inversion is retired; its `EXIT:1` stays in run 50988699828.

### Hosted proof (51005097504, GitHub `ubuntu-24.04`)

Ladder: fmt `EXIT:0`, unit `130 passed; 0 failed`, clippy `EXIT:0` (0
warnings). Package (built twice, compared): `PACKAGE_SIZE=110266`,
`PACKAGE_SHA256=5cbb8879…5505a`, `BUILD_CMP=identical`, `CHECK_EXIT=0`,
`FITS_EXIT=0`; check reads `gateways 0.2.35 (native-mod, format
native-1/7ec3f5b46c…/e59da909…, for 26.3)`, fits `7ec3f5b  made for`. E2E
default: **PASS + `EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the placed completion spawner read back as minecraft:spawner at -3 97 -6, so the inverted not-a-spawner expectation can fail (selftest, must fail)`.
Logs mirrored at
`../_shared/evidence/github-actions-probes/gateways/run-51005097504/`,
`SHOT_GATE=PASS frames=18`.

The placement lines, parsed exact in `e2e-human.log`:
- `place attempt 1 -> exit 0: ctl place -3 97 -6 --item minecraft:spawner{"block":{"block":"minecraft:spawner",...},"block_before":"minecraft:air","changed":true,"inventory_change":{},"ok":true,"screen":"playing"}`
- `placed block at -3 97 -6 (attempt 1): minecraft:spawner`
- `wither skeletons spawned by the placed spawner: 1 (pigs: 6, zombies: 0)`

The red evidence before it: run **50997234804** - attempt 1 failed the unrelated
crafting-table flake (`FAIL: no crafting screen opened for enderman
(screen=playing)` after three re-aims, the basic/enderman craft leg); attempt 2
failed the new leg itself because its first version suppressed the place
command's stderr (`FAIL: the completion spawner place command failed on attempt
1`). Both led to the capture + hotbar hardening above, not to a product change.

### Coverage (delta)

| Family | Status |
|---|---|
| completion spawner placed at -3 97 -6 and read back before the spawn wait | tested (hosted 51005097504: attempt 1, `changed:true`, block `minecraft:spawner`) |
| the placed spawner spawns its wither skeleton from the carried SpawnData | tested (hosted: 1 wither skeleton) |
| the inverted placed-block read fails the run | tested (hosted SELFTEST `EXIT:1` at that read) |
| the frozen-clock timer boundary | tested (hosted, unchanged; its inversion is retired) |
| everything 0.2.35 tested | tested - same hosted run, PASS + EXIT:0 |

### Changelog

No version. The package is unchanged (0.2.35, 110,266 B, `5cbb8879…`); the
harness asserts the completion spawner's placement before waiting on it and
retries a failed click with the measured reason.

### Gaps left after this slice

- Unchanged: the tooltip's scroll index; the message's red/underline style; the
  `boss.gateways.*` status lines as keys; the gateway-colour tint on the portal
  plane; the custom renderer geometry, particles and loop sound; the gate entity
  as the explosion's source; the non-persistent fallback when
  `remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic
  attributes (unregistered at this pin); the exact removal reason; JEI/Jade.
- The unrelated crafting-table flake in the basic/enderman craft leg (50997234804
  attempt 1) remains a harness flake outside this slice.

### Next slice

**Carry the boss bar's status lines as the jar's translation keys.** Gap line:
the `boss.gateways.*` status lines as keys above. It fits `deep` (the bar is
already this port's shared custom bar; only the text source changes) and is
harness-provable with a resource pack: with a pack overriding the jar's
`boss.gateways.*` keys, `bossbar list` prints the marker text instead of the
English line, and without the pack it prints the resolved English line -
`SELFTEST=1` inverting one read fails `EXIT:1`, all seven gateways green the
same run.

## The boss-bar status lines as the jar's translation keys (2026-12-22) - 0.2.36

The boss bar and the name plate now carry the jar's `boss.gateways.*` lines as
**translation components** (the key plus its values as arguments) instead of
pre-rendered English strings, so the client's language resolves them and a
resource pack can override them. **0.2.36**, **111,894 B**, sha256
`ecef76ce99a651f75eab8199845e988485ea94900c650d448c818d4e875e0fb1`, pin
unchanged (`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`), built twice byte-identical hosted
(`BUILD_CMP=identical`). Registry verified at the gate via gh: `main` head
0.2.35, no open `gateways` PR, so 0.2.36 was unused. Nothing published; no PR
touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 18 frame(s), sha256 9edd2fd9081cde1a26704f05f789bae0c9fa454cec435e193ac7c4a8d884d245 348a2c48dea3fb8e9a7b0aa57ef834c5c9474883c94bb229cc74220e80a4f4d7 aa4862024c7c75c4358e6b51b14f162f709119b51c9b86a50f1d794662f79969 26a8b1073d1d068188b9f90be31ddd7bcd39ba481d919342aaf5d0e1ee97ecef 541483e6177a76c8c0c164b40e1a9207912d9379650445c27aa84bb54b2fb28e cd5e4db23e5818725f026a2777e0833a40b7d3b2714556dd58f7f468b448a7db f5ba923f8acf9619dc103606188bd63732e40eb3fe629c24fbb1e87855c83ffc 7d7ac48408ce4b5857e9eb0611f640b4db3ddb2e7eabf5297ffe705f83904d07 7d7ac48408ce4b5857e9eb0611f640b4db3ddb2e7eabf5297ffe705f83904d07 7d7ac48408ce4b5857e9eb0611f640b4db3ddb2e7eabf5297ffe705f83904d07 b341df0d65c5b2405093697115b9e259353e4f5bda30ee453ba2f1c856b3c214 a83d0e67fc39c4cd67307b1bcda0c33dd809f6dbe914fa3e0c9bb39cc5b39085 9394c039b070a1231438de622e6f2be2cc6b37b7b04543d433a0a0ac35052a35 304c3de853e49c836e7f9f4500a55669ad0077c740952680405b7b70a9611b19 c07cc39e6a88bf5be17c2dc0d2bd00ff59429a4fb33192e19e1652a86147b616 9567277f4c967aab8500799bf273e0f93759040477d7dd7caaf60fc500e2f8f5 fa4883af2b874727b442ce50f711a65e6b7e7b23d7ad6cc7d827e23026f2a67e fa4883af2b874727b442ce50f711a65e6b7e7b23d7ad6cc7d827e23026f2a67e, verdict recorded, PNGs deleted

CI: backend=github (the push-triggered run 51028610596 ran on GitHub-hosted ubuntu-24.04 and no dispatch was needed; its first attempt failed in the completion-spawner placement and the rerun passed, and the earlier runs 51024226802/51021743473/51020228678 stay in their own mirrors); single backend: no other backend tried

### Gate

- `licence-gate.py gateways` -> `gateways: MIT  status=ported -> dispatchable`, exit 0;
  `dispatch-gate.py gateways` -> `OURS on main (status=ported): publish an Update, never an Add`,
  exit 0; `precheck-mod.py gateways` exits 3 ("already ported - continue it"), the expected
  answer for a continuation slice. Evidence: `../_shared/evidence/gateways-bosskeys/gate.log`.
- Registry (gh, live): `main` head 0.2.35, no open gateways PR. Delivered package at the
  gate: 0.2.35, 110,266 B, `5cbb8879…5505a`; manifest 0.2.35 at the pin.
- The jar's boss keys, read from the carried `en_us.json`: `boss.gateways.wave` =
  "Wave: %d/%d | Time: %s | Enemies: %d", `done` "Gate Completed!", `starting`
  "Wave %d starting in %s", `endless.top` "Wave: %d/%d | Time Remaining: %d",
  `endless.bot` "Enemies: %d/%d | Modifiers Active: %d", `endless.incoming`
  "Enemies Incoming: %d". The pin's translation formatter substitutes only `%s`
  (`TranslatableContents`' `%s`/`%n$s`/`%%` grammar), so the carried values keep the
  jar's text with `%d` written as `%s` and every argument is the same value the jar
  passed, in its displayed form.

### Landed

- `src/runtime.rs`: `StatusLine { key: &'static str, args: Vec<String> }` and
  `StatusLines { top, bottom: Option<..> }`; the `BOSS_*` key constants
  (`BOSS_WAVE`, `BOSS_DONE`, `BOSS_STARTING`, `BOSS_ENDLESS_TOP`,
  `BOSS_ENDLESS_BOT`, `BOSS_ENDLESS_INCOMING`); `BossBarView.status` is a
  `StatusLines` instead of a `String`; `status_line` builds the key and the ordered
  arguments for the fought wave (normal top line; endless top+bottom), the setup
  (`starting`; endless adds `endless.incoming`) and the final setup (`done`); the
  name plate's status and the bar's status are the same function. The existing
  status-line tests were converted to assert the key and the arguments in order
  (`BOSS_` appears 37 times in the runtime's tests and code), so the suite stays at
  **130** tests: no new test name, the same tests now pin the component form.
- `src/support.rs`: `status_line_text` renders one segment as
  `Text::translate(key, args as Text::literal)` (the key stays a key), `status_text`
  joins top and bottom with `" | "` (the port shows the endless pair on one line
  where upstream draws two), `name_plate_status_text` and `boss_bar_name` use it;
  the plate's status entity and the shared bar carry the component.
- `assets/gateways/lang/en_us.json`: the six `boss.gateways.*` values (the jar's
  text, `%d` as `%s`).
- `README.md`: the status-lines bullet; `horizon-mod.toml`/`Cargo.toml` 0.2.36.
- `tools/e2e.sh`: the boss-marker pack leg (a pack overriding `boss.gateways.wave`
  is applied, `bossbar list` read, the pack cleared, the English line read), the
  name plate status readback (the saved data's `translate` keys and `with` arguments),
  and the starting line's argument parse.

### TDD red (hosted)

- Run **51020228678** (head `8933484`): fmt `EXIT:1` on the converted test's line
  wrapping (the workflow prints the rustfmt diff; rustfmt is not run on the host).
- Run **51021743473** (head `66d3bd6`): unit `EXIT:101` - 63 errors, all in the
  converted tests/glue expecting the new form (`no field 'top' on type
  std::string::String`, `no method named 'plain'`, ...): the tests were changed
  first and the production still returned strings. The e2e job was skipped by the
  `needs: ladder` gate.

### Hosted proof (51028610596, head b849c80d, GitHub `ubuntu-24.04`)

Ladder: fmt `EXIT:0`, unit `130 passed; 0 failed`, clippy `EXIT:0` (0 warnings).
Package (built twice, compared): `PACKAGE_SIZE=111894`,
`PACKAGE_SHA256=ecef76ce…e0fb1`, `BUILD_CMP=identical`, `CHECK_EXIT=0`,
`FITS_EXIT=0`; check reads `gateways 0.2.36 (native-mod, format
native-1/7ec3f5b46c…/e59da909…, for 26.3)`, 111894 bytes, fits `7ec3f5b  made for`.
`gh-slice.sh mirror` deployed the same bytes to `ports/gateways/gateways.hmod`.
E2E default: **PASS + `EXIT:0`**; inverted SELFTEST **`EXIT:1`**:
`FAIL: SELFTEST: the bar name read the marker under the boss pack and the English line without it ('…GATEWAYS-E2E-BOSS-MARKER…' / '…Wave: 1/4 | Time: 27.6s | Enemies: 5…'), so the inverted unchanged-name expectation can fail (selftest, must fail)`.
Logs mirrored at `../_shared/evidence/github-actions-probes/gateways/run-51028610596/`,
`SHOT_GATE=PASS frames=18`.

The boss-key lines, parsed exact in `e2e-human.log`:

- `the boss bar's status line is the jar's translation key: a resource pack override changes it` (the leg's header).
- `/bossbar list with the boss marker pack -> There are 2 custom bossbar(s) active: [Gateways: gateways:emerald_grove [gateways:gateway] GATEWAYS-E2E-BOSS-MARKER], [Gateways: gateways:emerald_grove [gateways:gateway_timer]]` - the pack's override of `boss.gateways.wave` reached the drawn name.
- `/bossbar list after clearing the pack -> … Wave: 1/4 | Time: 27.4s | Enemies: 5` - the same name resolves the English template without it.
- `the starting line's arguments -> 1 4.5s` - the plate's status is `{translate: "boss.gateways.starting", with: [1, "4.5s"]}` and its arguments are the wave and the time.
- `the status line at wave 1 -> … text: {with: [1, "∞", "38.3s"], extra: [" | ", {with: [3, 3, 0], translate: "boss.gateways.endless.bot"}], translate: "boss.gateways.endless.top"}` and after two deaths `with: [1, 3, 0]` - the endless pair carries the live wave, timer, enemies and modifiers.

Attempt 1 of the same head (b849c80d) failed in the completion-spawner placement:
five `ctl place -3 97 -6 --item minecraft:spawner` attempts answered
`"changed":false,"error":"the block did not change (blocked by an entity, or the item cannot be placed)"`
and `FAIL: the completion spawner never read minecraft:spawner at -3 97 -6 after 5 attempts`;
`gh run rerun --failed` passed (attempt 2, the logs above). This is the known
spawner-placement flake recorded in the previous evidence slice, not this slice's change.

The earlier e2e attempt **51024226802** (head `be799b7`) failed the new harness leg
alone: `FAIL: the starting line does not name wave 1` while the saved data already
carried `with: [1, "4.5s"]`. Its ladder had built the **same** package
(`PACKAGE_DEPLOYED … size=111894 sha256=ecef76ce…`), so the product was unchanged;
the fix was in the harness's component-argument reading, which now parses the
bare-number arguments the pin serializes (`1`, not only `"1"`).

### Coverage (delta)

| Family | Status |
|---|---|
| the boss bar's status line is the jar's `boss.gateways.wave` component | tested (hosted: the marker pack overrides the drawn name, the English line resolves without it) |
| the name plate's status is the jar's key + ordered arguments | tested (hosted: `boss.gateways.starting` args `1 4.5s`; `endless.top`/`endless.bot` with live wave/timer/enemies/modifiers) |
| the inverted unchanged-name expectation fails the run | tested (hosted SELFTEST `EXIT:1`) |
| everything 0.2.35 tested | tested - same hosted run, PASS + `EXIT:0` |

### Changelog (0.2.36)

> **0.2.36 - the boss bar and the name plate speak the jar's language keys.** Their
> status lines are now translation components built from `boss.gateways.*` with
> their values as arguments, not pre-rendered English: the client's language
> resolves them and a resource pack can override them - proven hosted by
> overriding `boss.gateways.wave` and reading the marker on the drawn bar, then
> clearing the pack and reading the English line, with the name plate's key and
> arguments parsed from its saved data. The carried `en_us.json` keeps the jar's
> text (`%d` written as `%s`, the formatter's only placeholder). All seven
> gateways and their earlier legs behave exactly as in 0.2.35.

### Gaps left after this slice

- Unchanged: the tooltip's scroll index; the message's red/underline style; the
  gateway-colour tint on the portal plane; the custom renderer geometry, particles
  and loop sound; the gate entity as the explosion's source; the non-persistent
  fallback when `remove_on_failure=false`; `chanced`/`command` failure kinds; lives;
  apothic attributes (unregistered at this pin); the exact removal reason; JEI/Jade.
- The completion-spawner placement flake (five failed `ctl place` attempts, then a
  passing rerun on the same head) still reproduces intermittently.

### Next slice

**Port the pearl tooltip's scroll index.** Gap line: "the tooltip's scroll
index" above (the tooltip already expands with shift/ctrl/alt; a long one scrolls
upstream). It fits `deep` (the tooltip is a carried client component driven from
the record, no new pin surface needed). Concrete in-game assertion: on a frozen
world with the endless pearl's shift tooltip drawn, `scroll-at <x> <y> 1` over the
tooltip box changes the first drawn line to the next entry while the box height is
unchanged, and `scroll-at ... -1` returns the exact previous frame (`ctl screenshot`
read-open, the drawn box parsed); `SELFTEST=1` inverting the scrolled-first-line
expectation fails `EXIT:1`, all seven gateways green the same run.

## The pearl tooltip's scroll index (2026-12-24) — 0.2.37 (re-cut to ee172b7 / 26.4.1)

The pearl's tooltip now scrolls. With shift held over a bound pearl, the wheel
walks the wave list (normal gateways) or the modifier list (endless gateways),
wrapping both ways, as upstream's `PlaceboClient.getTooltipScrollIndex(size) =
Math.floorMod(scrollIdx, size)` does; without shift the wheel is left to the
screen. The re-cut to the campaign pin `ee172b7` (game 26.4.1) is included in
this version: **0.2.37**, **114,734 B**, sha256
`81a54fb47aaf050547cdfb37675e485146da72aff84e787f0b05ecca57b9f1aa`, pin
`ee172b7b26ebc080a62d0914363e5e3c4de68c84` + mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher 0.2.123, built twice
byte-identical hosted (`BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`).
Registry verified at the gate via gh: `main` head 0.2.36, owners
`["AdLf0208"]`, `kind = native-mod`, no open gateways PR or MR; nothing
published, no PR touched.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 37 frame(s), sha256 3f4656eef35485faf35a6660fed4631eb9f77840e16614d442f3558ce4a424a6 3fcbbfd860b106bff208690cffd2665a1cc5d538a6c79caf7850721ea1c450df c0e64bb4529711d9d467d5a3a5f24e5ce9738343918cbe8b2fcaa0309c4eaa68 7abf5aafb0963b8b2661c4fff9c5dc6d032e0a17a77c4f6d1fb1ab580e1c8193 0affbe237cc46b07d3ec90116a7d89053cf45548871df1f1d0032f767c904475 d0a0684f88c055e600228193acb50307b9a43373161ae481f6353e931055176e 3aebfd22fde962b8da997a6664ac6cce5f970749f4a6bab1f020d45b4c00b040 1de48378018acd47d112495ca86e169b256bb1faa968252748cd20990be0f100 492be6d1d3c9ff6b808da03f2017e022ba1c01cfc4b53ff05b2bafbca9875d85 1de48378018acd47d112495ca86e169b256bb1faa968252748cd20990be0f100 492be6d1d3c9ff6b808da03f2017e022ba1c01cfc4b53ff05b2bafbca9875d85 1de48378018acd47d112495ca86e169b256bb1faa968252748cd20990be0f100 492be6d1d3c9ff6b808da03f2017e022ba1c01cfc4b53ff05b2bafbca9875d85 885978ef28f779364eceaa8072c89a56bd7b61ba3e7442c30f7b34c279971641 87e9bdaa37e57867eaa020958cf802efd82525027bf6e6ace147d253d702f7aa 21c06a6fe30337be372a240a031ff331ceecda67d2f9336f97bdca573bfefd5d 4eb2c8308ca6025310c62bb1163b88f8a9fe8cab97e7667c5b11fea45d354a36 7736dcdd839b3c4ba1c3adffdd8f576fb69385e8a8870ed9df1138c3ab41ec2b 0badfa60840f9b08fbef19d6e4434aeaf1a51fa7357af11aae897f698fe7b4d3 4248f10e7e30303e657ee593eefdba09d2a8ea25fce7e4170faaa91904c3d237 c8b8d2e5ee14c7c4b0750739887265f71cf93fab32c14789e4095b0a003914b1 8281e87e021db3f5c1aecf105161adc7758803e7e33db28856df7ab24018b51d c8b8d2e5ee14c7c4b0750739887265f71cf93fab32c14789e4095b0a003914b1 8281e87e021db3f5c1aecf105161adc7758803e7e33db28856df7ab24018b51d c8b8d2e5ee14c7c4b0750739887265f71cf93fab32c14789e4095b0a003914b1 8281e87e021db3f5c1aecf105161adc7758803e7e33db28856df7ab24018b51d 12620a3fe879caf48bad3b1064cc475f32bf9b27fdec8031a0a11dd0c5bc2fbf 1cb152de75cc9b75a0ed563c13eabf6ef882fdaff113df9e4009b67bd9cb6010 12620a3fe879caf48bad3b1064cc475f32bf9b27fdec8031a0a11dd0c5bc2fbf 1cb152de75cc9b75a0ed563c13eabf6ef882fdaff113df9e4009b67bd9cb6010 912ac1f1c522ab5aebef7b83beba5c7f5d89882462102ccddb66a71b491a68d1 c8b8d2e5ee14c7c4b0750739887265f71cf93fab32c14789e4095b0a003914b1 8281e87e021db3f5c1aecf105161adc7758803e7e33db28856df7ab24018b51d e94903a3f9ca301a0392a7a775104b668fe72380c30a695dc499ec3fee4206ba 79ed7f8ec8239a52a264810ac98f8af0e501e44fa028fd41fbcef71ba4a95bdb e94903a3f9ca301a0392a7a775104b668fe72380c30a695dc499ec3fee4206ba 79ed7f8ec8239a52a264810ac98f8af0e501e44fa028fd41fbcef71ba4a95bdb, verdict recorded, PNGs deleted

CI: backend=github (the push-triggered run 51630567226 ran on GitHub-hosted ubuntu-24.04 via gh-slice.sh prepare and watch-bg/await, no dispatch override; single backend: no other backend tried)

### What changed

- `src/runtime.rs` — `scroll_index(scroll, len)` (`rem_euclid`, 0 for an empty
  list), `scroll: i32` threaded through `pearl_tooltip`, `normal_lines`,
  `endless_lines`; endless modifier entity/reward sections guarded as upstream
  `EndlessGateClient.appendPearlTooltip` guards them (an attribute-only modifier
  draws neither header, so the second modifier is 10 lines against the first's
  14). Tests: `a_scroll_index_wraps_both_ways`, `scrolling_walks_the_waves_and_wraps`,
  `scrolling_walks_the_endless_modifiers_and_wraps` (exact 14/10-line text).
- `src/support.rs` — `CLIENT_TICK`/`PEARL_TOOLTIP_TICK`/`TOOLTIP_SCROLL` statics,
  `on_client_tick()`, `screen_scrolled(...) -> Flow` (a notch down steps forward,
  up steps back, only while the pearl's tooltip was built this tick with shift
  held; the event is cancelled), `Pearl::tooltip` records the tick and reads the
  scroll counter.
- `src/lib.rs` — `client_tick_post` and `screen_mouse_scrolled_pre` hooks wired to
  the above.
- `tools/e2e.sh` — `CTL` default re-pointed to `ports/_shared/bin/horizon-ee172b7`,
  `RES` default 26.4.1; the control recipe refusal accepts the 26.4.1 wording
  `Can't find element … of type 'minecraft:recipe'` as well as `Unknown recipe`;
  `open_crafting_table` re-lays the table and stone footing at the arena corner
  before each click (5 bounded attempts) after wave damage removed the table;
  the `finish_gateway` world-datapack leg removed at this pin (see gaps) with the
  stat registration/count assertion kept; the scroll-at leg, screenshots and the
  `SELFTEST=1` inversion already in the harness.
- `horizon-mod.toml`, `Cargo.toml` — 0.2.37, pin `ee172b7`, game 26.4.1.
- `README.md` — tooltip scroll sentence; `notes.md` — this section.

### Upstream defects fixed

None in this slice.

### Hosted runs

- **Red:** 51601612931 — unit `EXIT:101`, the new test failed on missing
  `scroll_index`; fmt `EXIT:0`.
- **51607121520** — fmt `EXIT:1` on the `lib.rs` import order (fixed by rustfmt
  formatting, no behaviour change).
- **51608363036** — ladder success (fmt `EXIT:0`, clippy `EXIT:0`, 133 tests,
  package 114,467 B `30c6f435…4eca`, `BUILD_CMP=identical`, `CHECK_EXIT=0`,
  `FITS_EXIT=0`); e2e failed at the control recipe wording (`Can't find element
  'gateways:emerald_grove' of type 'minecraft:recipe'`).
- **51611781511** — ladder success; e2e failed when the crafting table was gone
  after wave damage (`open_crafting_table` hardened).
- **51616312628** — ladder success; e2e failed at `/reload`:
  `Unknown minecraft:trigger_type gateways:finish_gateway` from the world
  datapack's `gates_defeated`/`finish_gateway` advancement leg; all seven
  gateways had reached the hellish completion stat leg before it.
- **51623608933** — ladder success; e2e reached the scroll leg: `base 157, one
  notch 137, back 157` — the wheel moved the index, but the harness expected the
  second modifier to be four lines shorter; the second modifier's entity/reward
  sections were still drawn (the port's bug, fixed with the upstream guards
  above and pinned by the exact 10-line unit test).
- **51630567226 (green, head `f5aea46`)** — ladder success: fmt `EXIT:0`;
  unit `133 passed; 0 failed`, `EXIT:0`; clippy `EXIT:0` (0 warnings); package
  `114,734 B`, sha256
  `81a54fb47aaf050547cdfb37675e485146da72aff84e787f0b05ecca57b9f1aa`,
  `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`; `gh-slice.sh mirror`
  deployed it to `ports/gateways/gateways.hmod`; `SHOT_GATE=PASS frames=37`.
  E2E default: **PASS + `EXIT:0`**; inverted SELFTEST: **`EXIT:1`** —
  `FAIL: SELFTEST: the tooltip shrank from 157px to 117px on one scroll notch, so the inverted unchanged-height expectation can fail (selftest, must fail)`.

### The in-game assertion (parsed exact, `e2e-human.log`)

- `scroll index heights (GUI px): base 157, one notch 117, back 157` — on the
  frozen world with the endless pearl's shift tooltip drawn, `ctl scroll-at 151
  172 1` over the box moves the first drawn modifier line from `Endless Modifier
  1/2 [scroll]` to `Endless Modifier 2/2 [scroll]` and the box shrinks by exactly
  40 px (four lines: the attribute-only second modifier draws no entity/reward
  sections); `ctl scroll-at 151 172 -1` restores the base frame byte-for-byte
  (`frame_diff = 0`).
- `tooltip heights (GUI px): unbound 28 (shift 28), endless/blaze 87 (shift 157),
  emerald grove 97 (shift 137)`; shift expansions 70 px and 40 px; marker pack
  overrides +159 px width, 0 px height.
- `gates_defeated` custom statistic: objective parses, count `0 -> 1` around the
  hellish completion.
- All seven gateways green in the same default run (the `PASS:` line lists
  emerald_grove, basic/blaze, basic/slime, basic/enderman, overworldian_nights,
  hellish_fortress and endless/blaze).

### Coverage (jar family → status)

| Family | Status |
|---|---|
| pearl tooltip text (name, waves, penalties, rules, key rewards, endless base/modifiers) | tested (tooltip box heights on a frozen world + unit tests) |
| tooltip scroll index (wheel over the tooltip, both directions, floored per list) | tested (hosted scroll leg: 157 → 117 → 157, exact frame restore, `SELFTEST=1` `EXIT:1`) |
| tooltip marker-pack overrides (translation components) | tested (width delta 159 px, height delta 0 px) |
| size-driven pearl model, pearl tint, boss bar/name plate, failure line components | tested (earlier slices, re-run green here) |
| `gates_defeated` statistic | tested (objective parses, count `0 -> 1`) |
| `finish_gateway` advancement trigger in a world datapack | blocked(no-advancement-trigger-registration): at `ee172b7` `registry_graph/fields.rs:503-508` validates `criteria[].trigger` against the fixed `minecraft:trigger_type` registry (vanilla's 58 triggers only) and the mod API registers no trigger type; `/reload` rejects the pack with `Unknown minecraft:trigger_type gateways:finish_gateway`. The runtime firing (`player.trigger_criterion`) and `finish_gateway_matches` stay unit-tested; the leg passed at `7ec3f5b` in run 50549888272. |
| gateway entity/renderer, particles, loop sound, JEI/Jade, lives, `chanced`/`command` failures, apothic attributes | not ported (unchanged gaps) |

### Gaps left after this slice

- Unchanged: the message's red/underline style; the gateway-colour tint on the
  portal plane; the custom renderer geometry, particles and loop sound; the gate
  entity as the explosion's source; the non-persistent fallback when
  `remove_on_failure=false`; `chanced`/`command` failure kinds; lives; apothic
  attributes (unregistered at this pin); the exact removal reason; JEI/Jade.
- New: `finish_gateway` advancement data cannot load from a world datapack at
  `ee172b7` (`blocked(no-advancement-trigger-registration)`); the stat still
  proves registration and the completion award.
- The 26.4.1 control wording and the crafting-table-placement hardening are
  harness changes only, no product behaviour.

### Next slice

**Carry the gateway failure message's red/underline style.** Gap line: "the
message's red/underline style" above — upstream's `GatewayEntity.getFailureReason`
line is `Component.translatable(langKey).withStyle(ChatFormatting.RED,
ChatFormatting.UNDERLINE)` (`entity/GatewayEntity.java:686`), while the port's
failure line is an unstyled `Text::translate` (`support.rs` `failure_message`).
It fits `deep` (the pin's `Text::with_color`/`underlined` style the already-carried
chat message; no new hook needed). Concrete in-game assertion: with a timed-out gateway whose failure
line is in chat, `ctl messages` shows the line's `color`/`underlined` style (or
the drawn chat pixels show the red underlined row), and without the style the
line is plain; `SELFTEST=1` inverting the styled-line expectation fails
`EXIT:1`, all seven gateways green the same run.
