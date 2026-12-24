# Gateways to Eternity for Horizon

A Horizon port of **Gateways to Eternity** by Brennan Ward (`Shadows_of_Fire`), MIT.
One gate pearl opens a gateway, the gateway runs its wave list, and each wave pays
out when its mobs die.

It ships as one flat SDK package (`gateways.hmod`) carrying the code and the content:
`api = "0.2"`, `src/lib.rs` is the one `impl mod_api::Hooks`, `src/support.rs` is the
glue and `src/runtime.rs` is the pure state machine with its tests.

## What works

- `gateways:gate_pearl`, carrying its gateway in `minecraft:custom_data`, made by each
  definition's carried recipe (emerald-grove's eight flowers around an ender eye,
  basic/blaze, basic/slime, basic/enderman, overworldian_nights, hellish_fortress and
  endless/blaze from their jar ingredients).
- Using a pearl on a block opens the gateway there with upstream's placement lift, and a
  second gateway in the same box is refused.
- All seven gateway definitions the jar carries run their complete wave lists - the jar's
  exact per-kind counts and sizes, setup/max wave times, the 200-tick no-player grace,
  dead-mob accounting, out-of-leash re-placement, wave/entity modifiers (attributes,
  effects, gear worn with the jar's drop chances, so a gear-set mob's equipment never
  drops), entity loot and experience, wave rewards split into stacks of four, and
  the completion rewards (summons and loot tables).
- Failure lists run on a timed-out gate (explosion, mob effects, summons), the failure
  lightning is struck, and wave mobs are accounted for by the rules as upstream's
  `isValidRemoval` does: a death always counts, a discard only when the gateway allows
  discarding, and a dimension change only when it allows that; anything else keeps the
  wave open until it returns or the gate fails. Gates are pruned by `remove_on_failure`
  and out-of-bounds rules.
- Failure lines are translation components carrying the jar's `error.gateways.*` keys
  (the carried `en_us.json` resolves them, so a resource pack can override a line), and
  the boss-bar and name-plate status lines are components too: the jar's
  `boss.gateways.*` keys with their values as arguments, so the client's language
  resolves them and a resource pack can override them.
- The named wave mobs carry the jar's `CustomName` text components
  (`{"translate": "name.gateways.*", "color": ...}`, with `CustomNameVisible` as the
  jar declares), so a name resolves through the carried language file and a resource
  pack can rename it.
- Every open gateway is visible: a `minecraft:block_display` at the box's centre showing
  the portal plane at the gateway's size, its block model centred on the box, full-bright,
  spawned on open/restore and removed when the gateway closes.
- A shared boss bar carries one progress over the whole gateway for bar gateways
  (upstream's normal HUD: the wave's share of the gateway left, minus the killed fraction
  of the wave, in milli-units of a 1000-point scale), and a second shared bar carries the
  stage's timer (the wave timer left while it is fought, the setup elapsed while it waits,
  upstream's bottom bar); the endless gate draws an
  in-world name plate instead (title, status line, two progress-bar rows), as the jar's
  `boss_event` mode says. The bar rows carry the gateway's own colour as their background
  (opaque, as upstream tints its background sprite), while the text lines stay backgroundless.
- The record follows the server's running state: while `/tick freeze` holds the world,
  open gateways hold with it (no wave advances, the timers and bars stop), and a
  requested `/tick step N` advances them exactly N ticks - upstream's entity gateway
  stops when the world does.
- A bound pearl's tooltip names its gateway and counts its waves (or lists the wave's
  entities and rewards with shift held, the penalties and rule changes expanded with
  control/alt, the key rewards), as upstream's pearl tooltip does. With shift held the
  wheel walks the wave or endless-modifier list, wrapping both ways, as upstream's
  `PlaceboClient.getTooltipScrollIndex` does. Every line is a translation component
  built from the jar's `tooltip.gateways.*` / `reward.gateways.*` / `failure.gateways.*`
  / `rule.gateways.*` keys, so the carried `en_us.json` resolves it and a resource pack
  can override it.
- The pearl's own model follows its gateway's Size (small/medium/large textures through
  the `gateways:size` item model property), as upstream's `GatewaySizeProperty` does.
- The pearl's colour follows its gateway too: the gateway's colour multiplies the model
  through the `gateways:gateway_color` tint source, and an unbound pearl draws upstream's
  pale blue (`0xAAAAFF`).
- A completed gateway earns its nearby players the `gates_defeated` custom statistic
  (`gateways:gates_defeated`) and fires the `gateways:finish_gateway` advancement
  criterion with the completed gateway as its condition, for every player in the
  gateway's box inflated by `10 + leash_range`, as upstream's `completeGateway` does.
- `/gateways list` and `/gateways open <x> <y> <z> <type>` (level 2), upstream's
  `/open_gateway`.
- Open gateways survive a world save/reload: the save carries them, and a restored wave
  pays exactly as before.

## What it does not do (yet)

- Not the custom gateway renderer: the block display is the stand-in (no particles -
  the pin has no particle route - and no loop sound).
- The gateway-colour tint on the portal plane (a block display has no colour setter at this pin).
- The gate entity as the explosion's source; the non-persistent fallback when
  `remove_on_failure=false`; `chanced`/`command` failure kinds; lives.
- Apothic attributes (unregistered at this pin), the exact removal reason: a
  discarded mob and a chunk-unloaded one are the same leave event at this pin,
  so when a gateway allows discarding an unload is counted like a discard
  (a mob that left a dimension is told apart and follows its own rule), JEI/Jade.

`notes.md` has the full list, the deviations and every trap this port learned.

## Building

The SDK is fetched into `.horizon/sdk/` by the tool (gitignored, never packed):

```sh
cargo test                                   # the pure logic and glue tests
cargo clippy --all-targets -- -D warnings     # 0 warnings
cargo fmt --check                            # not --all: that checks the fetched SDK
cargo horizon-mod build                      # -> target/horizon-mod/gateways.hmod
cargo horizon-mod check gateways.hmod        # the registry's own check
cargo horizon-mod fits gateways.hmod --build ee172b7
```

The slice pipeline is hosted (GitHub Actions on `test/github-actions-gateways`): the
workflow runs the ladder, builds the package twice and compares, runs check/fits and the
full in-game e2e with an inverted SELFTEST leg. A local build is only a fallback leg.

## Licence

MIT (see `LICENSE`, and `LICENSE-NOTICE.md` for where it was read and what
travels from upstream).
