//! Gateways to Eternity for Horizon — the one `impl Hooks` at the crate root.
//!
//! Ported from Gateways to Eternity 5.1.0 (`Shadows-of-Fire/GatewaysToEternity`, MIT).
//! [`runtime`] is the pure truth — the wave state machine, the carried
//! `gateways:emerald_grove` table, the spawn placement and the reward split, with its
//! tests — and is byte-identical to the retired `.hnmod` port's file. [`support`] is
//! the glue: the open gateways, the level tick, the pearl's item Part and
//! `/gateways`. This file is the one `impl Hooks`.
//!
//! # Where the retired container's hooks went
//!
//! The 2026-11-17 mod-API merge (#16941, launcher ≥ 0.2.70) retired `.hnmod`: the plan,
//! the injection points and the per-hook helper files are gone. A hook is a typed
//! method here, and a moment that belongs to one item is a **Part** attached to it.
//!
//! | `.hnmod` hook (API) | here |
//! |---|---|
//! | the `content_root` injection (AE2 pattern) | gone: one flat `.hmod` carries `assets/` and `data/` itself |
//! | `use_item_on` (13) | `support::Pearl` (`ItemPart::use_on`), attached to `gateways:gate_pearl` |
//! | `level_tick_post` (23) | [`Mod::level_tick_post`] → `support::level_tick` |
//! | `server_tick` (the tick phases) | [`Mod::server_tick`] → `support::on_server_tick`: caches the phase's `world_running`, so a frozen world holds the gateway |
//! | `register_commands` (8) | [`Mod::register_commands`] → `support::declare_commands` |
//! | `perform_command` (8) | [`Mod::run_mod_command`] (typed arguments, not a raw line) |
//! | `commands` (8, the client chat tree) | gone: `register_commands` gives every player's chat box the same completion |
//! | `register` (none) | [`Mod::register`]: the pearl's Part |
//! | the pearl's size model (none at 0.1.0; the pin had no mod item property) | [`Mod::register_select_item_model_property`] + [`Mod::item_model_select_property`]: the gateway's `Size` answers `gateways:size`, which the carried item definition selects the small/medium/large model by |
//! | the pearl's gateway-colour tint (none before 0.2.26) | [`Mod::register_item_tint_sources`] + [`Mod::item_tint_source`]: the gateway's `color` answers `gateways:gateway_color`, which every case's `tints` entry names (upstream `GatewayColorTintSource`) |

pub mod runtime;
pub mod support;

use mod_api::{
    self, ClientHost, ClientTickPostEvent, Flow, Hooks, HostSide, ItemModelSelectPropertyEvent,
    ItemTintSourceEvent, LevelTickPostEvent, RegisterCommandsEvent, RegisterItemTintSourcesEvent,
    RegisterSelectItemModelPropertyEvent, Registrar, RegistrationContext, RunModCommandEvent,
    ScreenMouseScrolledPreEvent, ServerHost, ServerTickEvent, WorldLifecycleEvent, WorldSavedEvent,
};

/// The mod keeps no state of its own: the open gateways live in `support`'s list, so
/// one record serves every dimension.
#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Attach the pearl's Part: its click is the item's moment, not a global hook.
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        support::declare(r);
    }

    /// Declare the pearl's model property (`gateways:size`) once at client start,
    /// before resources load, so the carried item definition's `minecraft:select`
    /// decodes it as this mod's own instead of a foreign one.
    fn register_select_item_model_property(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterSelectItemModelPropertyEvent<'_>,
    ) {
        event.properties.push(support::SIZE_PROPERTY.to_string());
    }

    /// Answer the pearl's model property from its gateway's size: the small,
    /// medium or large pearl model, the large one for an unbound pearl
    /// (upstream `GatewaySizeProperty`).
    fn item_model_select_property(
        &self,
        _host: &dyn ClientHost,
        event: &mut ItemModelSelectPropertyEvent<'_>,
    ) {
        if event.property == support::SIZE_PROPERTY {
            *event.value = Some(support::pearl_model(event.stack).to_string());
        }
    }

    /// Declare the pearl's tint source (`gateways:gateway_color`) once at
    /// client start, before resources load, so the carried item definition's
    /// `tints` decode it as this mod's own instead of a foreign one.
    fn register_item_tint_sources(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterItemTintSourcesEvent<'_>,
    ) {
        event.sources.push(support::COLOR_SOURCE.to_string());
    }

    /// Answer the pearl's tint from its gateway's colour (upstream
    /// `GatewayColorTintSource.calculate`).
    fn item_tint_source(&self, _host: &dyn ClientHost, event: &mut ItemTintSourceEvent<'_>) {
        if event.source == support::COLOR_SOURCE {
            event.color = support::pearl_tint(event.stack);
        }
    }

    /// Count client ticks so the tooltip's wheel hook only moves a tooltip built
    /// this tick (upstream `PlaceboClient.tick` / `tooltipTick`).
    fn client_tick_post(&self, _host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        support::on_client_tick();
    }

    /// The wheel over the open screen: while a gate pearl's tooltip is drawn this
    /// tick with shift held, walk its wave/modifier list and take the scroll so
    /// nothing behind the tooltip scrolls (upstream `PlaceboClient.scroll` /
    /// `scroll2`).
    fn screen_mouse_scrolled_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        support::screen_scrolled(event)
    }

    /// `/gateways open <x> <y> <z> <type>` and `/gateways list`, at level 2
    /// (`GAMEMASTERS`, upstream's `/open_gateway`).
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        support::declare_commands(event.commands);
    }

    /// Run one of the commands above and take it.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        support::run_command(host, event)
    }

    /// The tick's phase carries whether the world runs: level ticks still fire
    /// while `/tick freeze` holds the level and carry no such flag, so the
    /// gateway's tick reads this cached one (a requested `/tick step` reports
    /// running and advances it).
    fn server_tick(&self, _host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        support::on_server_tick(event.phase);
    }

    /// After a level's tick: advance every gateway open in that level (the level is in
    /// place, which the spawn, teleport and removal helpers need).
    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        support::level_tick(host, event);
    }

    /// A mob died: a wave mob's death is a valid defeat whatever the rules
    /// say (upstream keeps an enemy only while `getHealth() > 0`).
    fn mob_died(&self, host: &mut dyn ServerHost, event: &mut mod_api::MobDiedEvent<'_>) {
        support::mob_died(host, event);
    }

    /// A mob is about to change dimension: a tracked wave mob's removal is
    /// then a dimension change, judged by the rules' `allow_dim_change`.
    fn entity_travel_to_dimension(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::EntityTravelToDimensionEvent<'_>,
    ) -> Flow {
        support::entity_travel_to_dimension(host, event)
    }

    /// A world closed: forget every open gateway, so no entity handle it recorded is
    /// ever resolved in the next world's epoch.
    fn world_lifecycle(&self, host: &mut dyn ServerHost, event: &mut WorldLifecycleEvent<'_>) {
        support::world_lifecycle(host, event);
    }

    /// The world was saved: write the open gateways into the save, so a reload
    /// restores them (their wave mobs by UUID).
    fn world_saved(&self, host: &mut dyn ServerHost, _event: &mut WorldSavedEvent) {
        support::world_saved(host);
    }
}
