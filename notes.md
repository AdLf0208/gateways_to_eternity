# Gateways to Eternity — port notes

> **Current state: the SDK package, version 0.2.5 (2026-12-15), at pin
> `7ec3f5b`.** 0.2.4 carried the second definition `gateways:basic/blaze`
> (recipe, waves 1-2 driven in game); 0.2.5 drives it to completion (waves
> 3-5, experience, completion loot, mid-wave persistence) and fixes loot
> temps leaking past a completed gate — see **"Blaze completion
> (2026-12-15) — 0.2.5"** at the end of this file. The retired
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

- **No gateway entity.** The gateway is a server-side record: no visible portal,
  no boss bar, no particles, no loop sound. The wave mobs and the rewards are the
  observable behaviour, and they are the slice.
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
