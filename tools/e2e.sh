#!/usr/bin/env bash
# In-game check for Gateways to Eternity (SDK package 0.2.0): one gateway
# (gateways:emerald_grove), its first wave, and its first reward.
#
# Default run (headless, creative, The End with a built arena):
#   1. a gate pearl carrying `custom_data.gateway=gateways:emerald_grove` is used
#      on a block: the gateway opens on it (no visible entity in this slice);
#   2. CONTROL "setup": for the first 200 ticks no mob spawns (wave 1's
#      setup_time is 200 in the jar's emerald_grove.json);
#   3. wave 1 spawns the jar's five zombies;
#   4. CONTROL "second use": using a second pearl while the wave is active opens
#      nothing (upstream's spacing check) - no new mobs, no pearl spent;
#   5. CONTROL "unkilled wave": 100 ticks with the five zombies alive pay nothing
#      (no hay block anywhere);
#   6. the five zombies die: the wave completes and pays 16 hay blocks
#      (the jar's `gateways:stack` reward), split into stacks of four;
#   7. the wave list advances: after another 200-tick setup, wave 2's five
#      spiders spawn;
#   8. `/gateways list` names the carried gateway and `/gateways open` opens a
#      second one.
#   9. a world save is not a world close: the open gateway keeps running (the record
#      is bound to the world's epoch and cleared only on `world_lifecycle`'s close).
#  10. basic/blaze: its pearl is crafted at a crafting table from the jar
#      recipe (5 blaze rods, 1 ender pearl, 3 nether bricks), opened by
#      command, and its waves spawn the jar's exact blaze counts (wave 1: 3
#      after 100 setup ticks; wave 2: 4 after 150, modifiers applied), each
#      paying entity_loot rolls when killed.
#  11. persistence: `ctl save`, quit and relaunch the SAME world with no new
#      click: the gateways written to the save are restored, and killing the
#      restored second gateway's five zombies pays its wave reward (+16 hay)
#      - the payment, not the zombies' mere existence as saved entities, is
#      what proves the restore (a game that forgot the gates pays nothing).
#  11. a fresh world holds no gateway: no zombies spawn and no hay appears.
#
# SELFTEST=1 inverts the parsed pearl tint (the unbound pearl draws upstream's
# pale blue; the inverted expectation says it draws hellish_fortress's red), at
# the very end of the run, so the run MUST end `FAIL:` naming the observed value
# and exit non-zero after every gateway has gone green - the proof that the tint
# assertion can fail.
# (Each earlier slice's inversion was proven in its own slice's selftest run and
# retired in turn; the 0.2.25 size-model inversion stays recorded in its
# run mirror under evidence/github-actions-probes/gateways/, the 0.2.23 gear
# drop-chance inversion in its, the 0.2.22
# plate-background inversion in its, the 0.2.21
# centring inversion in its, the 0.2.20
# modifier-count inversion in its, the 0.2.19 bar-width
# inversion in its, the 0.2.18 status-line
# inversion in its, the 0.2.17 boss-bar inversion in
# evidence/gateways/e2e-selftest.log, the 0.2.16 name-plate inversion in that
# slice's evidence, the 0.2.15 boss-bar inversion in
# evidence/gateways/e2e-selftest.log, the 0.2.14 follow-range inversion in its
# own, the 0.2.13 bolt inversion in its own selftest log, the 0.2.12 display
# inversion in its own, the 0.2.11 witch inversion in
# evidence/gateways/e2e-selftest-inversion.log.)
# Later legs, in script order: basic/blaze to completion, persistence,
# basic/slime, basic/enderman, overworldian_nights (the only rule its jar
# declares is allow_discarding=true; four mixed waves, completion paid by the
# simple_dungeon loot table), then a fresh world.
#
# GAME must be a game the launcher built WITH this package: a native `.hmod`
# cannot load on an unmodified game, so the retired `.hnmod`/`--dev-mod` shape is
# gone. `horizon-launcher` is not installed in this environment, so this script
# has not been run since the migration (recorded as a gap in `notes.md`).
#
#   horizon-launcher native-build ports/gateways --instance <i> --trust-native-code
#   GAME=<that instance's horizon-client> tools/e2e.sh
#
# CONTROL_GAME (optional) is a game built WITHOUT this package: the same arena
# must then refuse the pearl and the recipe, which is what proves the content
# comes from this package rather than from the base game.
set -euo pipefail

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
# The control binary is shared at the campaign pin; the game is the package build.
CTL=${CTL:-$CLONE/ports/_shared/bin/horizon-7ec3f5b/horizon-ctl}
GAME=${GAME:-}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
E2E_TMP=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-${E2E_TMP:-/tmp/opencode}/gateways-e2e.sock}
LOG=${LOG:-${E2E_TMP:-/tmp/opencode}/gateways-e2e-transcript.log}
GAME_LOG=${GAME_LOG:-${E2E_TMP:-/tmp/opencode}/gateways-e2e.log}
SHOT_DIR=${SHOT_DIR:-${E2E_TMP:-/tmp/opencode}/gateways-shots}
SELFTEST=${SELFTEST:-0}
WORLD=Gateways
CONTROL_WORLD=GatewaysControl
# The pearl the recipe makes: `minecraft:custom_data` names the gateway.
PEARL='gateways:gate_pearl[minecraft:custom_data={gateway:"gateways:emerald_grove"}]'
HAY=minecraft:hay_block

mkdir -p "$E2E_TMP" "$(dirname "$LOG")"
exec > >(tee "$LOG") 2>&1

SCRATCH=$(mktemp -d "$E2E_TMP/gateways-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")"
rm -f "$SOCK"
cd "$SCRATCH"

ctl() {
    # Long waits are chunked so a slow runner's step never goes 10 minutes
    # without output (CircleCI's no-output timeout killed a run inside a
    # single 362-tick wait; tick semantics are identical).
    if [ "${1:-}" = "wait" ] && [ "${2:-0}" -gt 25 ] 2>/dev/null; then
        local total=$2 done_ticks=0 chunk
        while [ "$done_ticks" -lt "$total" ]; do
            chunk=$((total - done_ticks))
            [ "$chunk" -gt 25 ] && chunk=25
            printf 'ctl wait %s (chunked %s/%s)\n' "$chunk" "$done_ticks" "$total" >&2
            "$CTL" --socket "$SOCK" wait "$chunk" >/dev/null || return $?
            done_ticks=$((done_ticks + chunk))
        done
        return 0
    fi
    printf 'ctl %s\n' "$*" >&2; "$CTL" --socket "$SOCK" "$@"
}
fail() { echo "FAIL: $*" >&2; exit 1; }
mobs() { ctl entities 24 "$1" | jq '.entities | length'; }
# Reward on the floor plus reward already picked up: either alone is the wrong
# signal, so both are counted (the pearl is excluded from neither count: it is
# not hay).
hay_total() {
    local floor bag
    floor=$(ctl entities 24 minecraft:item         | jq --arg item "$HAY" '[.entities[] | select(.item.item == $item) | .item.count] | add // 0')
    bag=$(ctl inventory | jq --arg item "$HAY" '.counts[$item] // 0')
    echo $((floor + bag))
}
pearls() { ctl inventory | jq '.counts["gateways:gate_pearl"] // 0'; }
# The newest chat line of a command reply (recent_lines keeps five, newest
# first), so an earlier /bossbar line in the history can never be matched.
bossbar_line() { ctl command "$1" | jq -r '.chat[0] // ""'; }

launch() { # launch WORLD GAME
    local reply log
    if ! reply=$("$CTL" --socket "$SOCK" launch \
        --game "$2" --world "$1" --seed 20261105 --creative --offscreen --wait \
        --game-dir "$SCRATCH/game" --resources "$RES"); then
        echo "FAIL: the game did not launch ($1): $reply" >&2
        return 1
    fi
    printf '%s\n' "$reply"
    log=$(printf '%s' "$reply" | jq -r '.log // empty')
    [ -n "$log" ] && GAME_LOG=$log
    ctl wait-ready 120 >/dev/null
}

cleanup() {
    local status=$?
    timeout 15 "$CTL" --socket "$SOCK" quit >/dev/null 2>&1 || true
    sleep 1
    rm -rf "$SCRATCH" 2>/dev/null || true
    # Last line of every run: `check-e2e-logs.py` reads it as the verdict.
    echo "EXIT:$status"
}
trap cleanup EXIT

[ -n "$GAME" ] || fail "set GAME to a horizon-client the launcher built with this package (horizon-launcher native-build ports/gateways --instance <i> --trust-native-code)"
[ -x "$CTL" ] || fail "missing horizon-ctl: $CTL"
[ -x "$GAME" ] || fail "missing horizon-client: $GAME"
[ -d "$RES/assets" ] || fail "missing prepared resources: $RES"
command -v jq >/dev/null || fail "missing jq"

# The control: a game built WITHOUT this package. Its pearl id and its recipe must
# be unknown, which is what makes the default legs evidence about this package.
control_leg() {
    echo "== control: the same arena on a game built without this package =="
    launch "$CONTROL_WORLD" "$CONTROL_GAME"
    local reply
    reply=$(ctl command "give @s $PEARL 1" 2>&1 | tr -d '\n')
    echo "  give the pearl without the package: $reply"
    case "$reply" in
        *"Unknown item"* | *"Incorrect argument"* | *"unknown"*) ;;
        *) fail "the pearl exists on a game without this package: $reply" ;;
    esac
    [ "$(pearls)" -eq 0 ] || fail "the control game holds a pearl"
    reply=$(ctl command "recipe give @s gateways:emerald_grove" 2>&1 | tr -d '\n')
    echo "  the emerald-grove recipe without the package: $reply"
    case "$reply" in
        *"Unknown recipe"*) ;;
        *) fail "the recipe is known without this package: $reply" ;;
    esac
    ctl quit >/dev/null 2>&1 || true
    sleep 6
    rm -f "$SOCK"
}

if [ -n "$CONTROL_GAME" ]; then
    [ -x "$CONTROL_GAME" ] || fail "missing control horizon-client: $CONTROL_GAME"
    control_leg
fi

echo "== launch ($WORLD, the package the launcher built) =="
launch "$WORLD" "$GAME"

echo "== an arena in The End: a stone floor at y=99 and clean air above =="
# The player goes in first: a fill into a dimension nobody has entered applies to
# a chunk that is not loaded yet, and the chunk regenerates over it when the
# player arrives (measured: the floor read back as the End's bedrock). The End's
# exit platform at (0, 99) catches the player, so the teleport is safe.
run_cmd() { # run_cmd "line" - prints the reply, fails on an unknown/refused command
    local reply
    reply=$(ctl command "$1" 2>&1 | tr -d '\n')
    echo "  $1 -> $reply"
    case "$reply" in
        *"Unknown"* | *"Incorrect argument"* | *"No entity"*) fail "command refused: $1 ($reply)" ;;
    esac
}
run_cmd "time set noon"
run_cmd "difficulty normal"
run_cmd "gamerule spawn_monsters false"
run_cmd "gamerule spawn_mobs false"
run_cmd "execute in minecraft:the_end run forceload add -8 -8 8 8"
run_cmd "execute in minecraft:the_end run tp @s 0.5 100 2.5"
ctl wait 20
dimension=$(ctl state | jq -r '.dimension')
echo "  dimension after the teleport: $dimension"
[ "$dimension" = "minecraft:the_end" ] || fail "the player is in $dimension, not The End"
run_cmd "execute in minecraft:the_end run fill -8 99 -8 8 99 8 minecraft:stone"
run_cmd "execute in minecraft:the_end run fill -8 100 -8 8 110 8 minecraft:air"
run_cmd "tp @s 0.5 100 2.5"
ctl wait 20
[ "$(ctl block 0 99 0 | jq -r '.state // "unknown"')" = "minecraft:stone" ] \
    || fail "the arena floor is not there: $(ctl block 0 99 0)"
run_cmd "kill @e[type=!minecraft:player]"
ctl wait 10
ctl command "clear @s" >/dev/null
ctl wait 4
give_reply=$(ctl command "give @s $PEARL 2" 2>&1 | tr -d '\n')
echo "  give reply: $give_reply"
case "$give_reply" in
    *"Unknown item"* | *"Incorrect argument"*) fail "cannot give the gate pearl: $give_reply" ;;
esac
ctl wait 4
[ "$(pearls)" -eq 2 ] || fail "the pearl did not land: $(pearls)"
ctl select gateways:gate_pearl >/dev/null || fail "cannot select the pearl"
ctl state | jq -c '{dimension, position: .player.position}' || true
[ "$(mobs minecraft:zombie)" -eq 0 ] || fail "the arena is not clear of zombies"
echo "== the visible gateway: a block display driven from the record =="
# `ctl entities` lists mobs, dropped items and orbs only (measured from the
# pin's reply builder), never displays - so the display is read through the
# vanilla command surface: a box selector around the gate, counted through a
# scoreboard.
ctl command "scoreboard objectives add gateways dummy" >/dev/null
gw_displays() { # count the gateway displays in the box around the display gate
    ctl command "execute store result score #gw gateways run execute if entity @e[type=minecraft:block_display,tag=gateways_gateway,x=-2,y=100,z=-16,dx=5,dy=6,dz=5]" >/dev/null
    ctl command "scoreboard players get #gw gateways" | jq -r '.chat[0] // ""' | sed -n 's/.* has \([-0-9]*\).*/\1/p'
}
display_open_reply=$(ctl chat "/gateways open 0.5 100 -12.5 gateways:emerald_grove" 2>&1 | tr -d '\n')
echo "  /gateways open for the display gate -> $display_open_reply"
case "$display_open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "/gateways open for the display gate was refused: $display_open_reply" ;;
esac
ctl wait 5
displays_after_open=$(gw_displays)
echo "  gateway displays after the open: $displays_after_open (the record spawns 1)"
# No SELFTEST inversion here anymore: this slice's inverted leg is the name-plate
# count below (the display inversion proved itself in its own slice and is
# retired; its EXIT:1 stays in evidence/gateways/e2e-selftest.log).
[ "$displays_after_open" -eq 1 ] || fail "the open gateway spawned $displays_after_open display entities, expected 1"
display_data=$(ctl command "data get entity @e[type=minecraft:block_display,tag=gateways_gateway,limit=1,x=-2,y=100,z=-16,dx=5,dy=6,dz=5]" 2>&1 | tr -d '\n')
echo "  the display's saved data -> $display_data"
printf '%s' "$display_data" | grep -q "nether_portal" || fail "the display shows no portal block: $display_data"
printf '%s' "$display_data" | grep -q "4.0f, 4.0f, 1.0f" || fail "the display is not the gateway's scale: $display_data"
# The block model draws from the display's position outward, so the transform
# carries a translation of half the gateway's box (the box is centred on the
# gate position): read it back and assert the half extent, not the identity.
display_translation=$(printf '%s' "$display_data" | sed -n 's/.*translation: \[\([^]]*\)\].*/\1/p')
echo "  the display's model translation -> [$display_translation] (half the gateway's box)"
[ -n "$display_translation" ] || fail "the display has no transformation translation: $display_data"
[ "$display_translation" != "0.0f, 0.0f, 0.0f" ] || fail "the display model is not centred on the box: translation [$display_translation] is the identity"
[ "$display_translation" = "-2.0f, -2.0f, -0.5f" ] || fail "the display translation read [$display_translation], expected the half extent [-2.0f, -2.0f, -0.5f] (emerald_grove is Medium)"

echo "== the gateway's boss bar: created on open, removed with the gateway =="
# The custom boss event the record creates (`create_boss_bar`, vanilla's
# `/bossbar add`), read back through the pin's BossBarRef handle as the vanilla
# `/bossbar` command sees it. The list reply renders the bar's name, which
# carries the id.
bar_list=$(bossbar_line "bossbar list")
echo "  /bossbar list after the open -> $bar_list"
bar_count=$(printf '%s' "$bar_list" | grep -o 'gateways:gateway' | wc -l || true)
echo "  gateway boss bars after the open: $bar_count (the record creates 1)"
[ "$bar_count" -eq 1 ] || fail "the open gateway owned $bar_count boss bars, expected 1"
bar_value_line=$(bossbar_line "bossbar get gateways:gateway value")
bar_max_line=$(bossbar_line "bossbar get gateways:gateway max")
echo "  $bar_value_line"
echo "  $bar_max_line"
bar_value=$(printf '%s' "$bar_value_line" | sed -n 's/.* value of \([-0-9]*\).*/\1/p')
bar_max=$(printf '%s' "$bar_max_line" | sed -n 's/.* maximum of \([-0-9]*\).*/\1/p')
[ "$bar_value" = 0 ] || fail "the fresh gateway's bar reads $bar_value, expected 0 (no wave enemy dead)"
[ "$bar_max" = 5 ] || fail "emerald_grove's first wave is five zombies, the bar tops at $bar_max"
# The bar's name is its status line (`/bossbar get` cannot read it back; the
# list renders it): the wave counter and the ticking timer.
bar_name_1=$(bossbar_line "bossbar list")
echo "  the bar's name at the open -> $bar_name_1"
printf '%s' "$bar_name_1" | grep -q 'Wave 1 starting in ' || fail "the bar does not name the starting wave: $bar_name_1"
ctl wait 10
bar_name_2=$(bossbar_line "bossbar list")
time_1=$(printf '%s' "$bar_name_1" | sed -n 's/.*starting in \([0-9.]*s\).*/\1/p')
time_2=$(printf '%s' "$bar_name_2" | sed -n 's/.*starting in \([0-9.]*s\).*/\1/p')
echo "  the timer line: $time_1 -> $time_2"
{ [ -n "$time_1" ] && [ "$time_1" != "$time_2" ]; } || fail "the bar's timer did not tick between reads: $time_1 -> $time_2"
# The screenshot is part of this run (never a separate one): the portal plane,
# seen face-on from a few blocks south.
run_cmd "fill -2 99 -20 2 99 -8 minecraft:stone"
ctl command "tp @s 0.5 100 -18.5" >/dev/null
ctl look-at 0.5 102 -12.5 >/dev/null
ctl wait 5
mkdir -p "$SHOT_DIR"
shot_reply=$(ctl screenshot "$SHOT_DIR/gateway-display.png" 2>&1 | tr -d '\n')
echo "  screenshot -> $shot_reply"
# Walk away: the 200-tick no-player grace fails the gateway, which removes its
# display. Wait past the grace and the wave setup. (The away spot gets a floor
# so the player does not fall into the End's void while waiting.)
run_cmd "fill -2 99 -64 2 99 -56 minecraft:stone"
ctl command "tp @s 0.5 100 -60.5" >/dev/null
ctl wait 250
displays_after_failure=$(gw_displays)
echo "  gateway displays after the gate failed: $displays_after_failure (expected 0)"
[ "$displays_after_failure" -eq 0 ] || fail "the closed gateway left $displays_after_failure display entities"
display_after_data=$(ctl command "data get entity @e[type=minecraft:block_display,tag=gateways_gateway,limit=1,x=-2,y=100,z=-16,dx=5,dy=6,dz=5]" 2>&1 | tr -d '\n')
echo "  the display after the failure -> $display_after_data"
printf '%s' "$display_after_data" | grep -q "No entity was found" || fail "the display survived its gateway: $display_after_data"
bar_list_after=$(bossbar_line "bossbar list")
echo "  /bossbar list after the gate failed -> $bar_list_after"
bars_after_failure=$(printf '%s' "$bar_list_after" | grep -o 'gateways:gateway' | wc -l || true)
[ "$bars_after_failure" -eq 0 ] || fail "the failed gateway left $bars_after_failure boss bars"

echo "== the endless gateway's name plate: a title and a status line, and no bar =="
# `endless/blaze` declares boss_event {mode: name_plate}: upstream creates no
# ServerBossEvent for it and draws an in-world plate above the gate instead:
# the title line and, under it, the wave status line (upstream's topStatusText).
# Both are tagged text displays; `ctl entities` never lists displays, so they
# are counted through the command surface like the portal above.
plate_box="x=-2,y=100,z=-16,dx=5,dy=10,dz=5"
np_displays() { # count the name-plate title displays in the box above the display gate
    ctl command "execute store result score #np gateways run execute if entity @e[type=minecraft:text_display,tag=gateways_name_plate,$plate_box]" >/dev/null
    ctl command "scoreboard players get #np gateways" | jq -r '.chat[0] // ""' | sed -n 's/.* has \([-0-9]*\).*/\1/p'
}
np_status() { # count the plate's status-line displays in the same box
    ctl command "execute store result score #nps gateways run execute if entity @e[type=minecraft:text_display,tag=gateways_name_plate_status,$plate_box]" >/dev/null
    ctl command "scoreboard players get #nps gateways" | jq -r '.chat[0] // ""' | sed -n 's/.* has \([-0-9]*\).*/\1/p'
}
np_bar() { # count one of the plate's progress bars in the box (arg: its tag)
    ctl command "execute store result score #npb gateways run execute if entity @e[type=minecraft:text_display,tag=$1,$plate_box]" >/dev/null
    ctl command "scoreboard players get #npb gateways" | jq -r '.chat[0] // ""' | sed -n 's/.* has \([-0-9]*\).*/\1/p'
}
bar_scale() { # read a bar display's x scale: the drawn width, i.e. its fraction
    ctl command "data get entity @e[type=minecraft:text_display,tag=$1,limit=1,$plate_box]" 2>&1 | tr -d '\n' \
        | sed -n 's/.*scale: \[\([0-9.eE-]*\)f.*/\1/p'
}
bar_background() { # read a plate display's background ARGB (signed int)
    ctl command "data get entity @e[type=minecraft:text_display,tag=$1,limit=1,$plate_box]" 2>&1 | tr -d '\n' \
        | sed -n 's/.*background: \([-0-9]*\).*/\1/p'
}
plate_open_reply=$(ctl chat "/gateways open 0.5 100 -12.5 gateways:endless/blaze" 2>&1 | tr -d '\n')
echo "  /gateways open for the name plate -> $plate_open_reply"
case "$plate_open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "/gateways open for the name plate was refused: $plate_open_reply" ;;
esac
ctl wait 5
plates_after_open=$(np_displays)
echo "  endless name plates after the open: $plates_after_open (the record spawns 1)"
[ "$plates_after_open" -eq 1 ] || fail "the name-plate gateway spawned $plates_after_open title displays, expected 1"
plate_data=$(ctl command "data get entity @e[type=minecraft:text_display,tag=gateways_name_plate,limit=1,$plate_box]" 2>&1 | tr -d '\n')
echo "  the name plate's saved data -> $plate_data"
printf '%s' "$plate_data" | grep -q "gateways.endless/blaze" || fail "the name plate does not carry the gateway's name: $plate_data"
printf '%s' "$plate_data" | grep -q "Pos: \[0.5d, 105.0d, -12.5d\]" || fail "the name plate is not above the gate: $plate_data"
# The second line: the wave status upstream draws under the title, kept in
# step with the record every tick (its timer must tick, its enemies fall).
status_after_open=$(np_status)
echo "  endless name plate status lines after the open: $status_after_open (the record draws 1)"
[ "$status_after_open" -eq 1 ] || fail "the name-plate gateway spawned $status_after_open status displays, expected 1"
status_line_data=$(ctl command "data get entity @e[type=minecraft:text_display,tag=gateways_name_plate_status,limit=1,$plate_box]" 2>&1 | tr -d '\n')
echo "  the name plate status line's saved data -> $status_line_data"
printf '%s' "$status_line_data" | grep -q "Wave 1 starting in" || fail "the status line does not name the starting wave: $status_line_data"
printf '%s' "$status_line_data" | grep -q "Pos: \[0.5d, 104.75d, -12.5d\]" || fail "the status line is not one line under the title: $status_line_data"
# The two progress bars under the status line (upstream draws two 182x5 sprite
# bars): tagged text displays whose x scale is the filled width, so the
# fraction is read back exactly through `data get`.
bar_top_open=$(np_bar gateways_name_plate_bar_top)
bar_bottom_open=$(np_bar gateways_name_plate_bar_bottom)
echo "  endless plate bars after the open: $bar_top_open top, $bar_bottom_open bottom (the record draws 2)"
[ "$bar_top_open" -eq 1 ] || fail "the endless plate spawned $bar_top_open top bars, expected 1"
[ "$bar_bottom_open" -eq 1 ] || fail "the endless plate spawned $bar_bottom_open bottom bars, expected 1"
# The background row behind each bar: upstream tints its WHITE_BACKGROUND
# sprite with `barColor = 0xFF000000 | gateway colour`, so endless/blaze
# (#FFFF84) carries 0xFFFFFF84 - not the text display's default 0x40000000,
# and not the transparent 0 the title line keeps (upstream draws no background
# behind text). Read back through `data get`.
bar_top_bg=$(bar_background gateways_name_plate_bar_top)
bar_bottom_bg=$(bar_background gateways_name_plate_bar_bottom)
title_bg=$(bar_background gateways_name_plate)
echo "  the bars' background rows: top $bar_top_bg, bottom $bar_bottom_bg (endless/blaze #FFFF84, opaque = 0xFFFFFF84); title line $title_bg (text only)"
[ "$bar_top_bg" = "-124" ] || fail "the top bar's background is [$bar_top_bg], expected -124 (0xFFFFFF84, the gateway's colour at full alpha)"
[ "$bar_bottom_bg" = "-124" ] || fail "the bottom bar's background is [$bar_bottom_bg], expected -124 (0xFFFFFF84, the gateway's colour at full alpha)"
[ "$bar_top_bg" != "1073741824" ] || fail "the top bar kept the text display's default background (0x40000000)"
[ "$title_bg" = "0" ] || fail "the title line carries a background ([$title_bg]); upstream draws text only"
bar_top_setup=$(bar_scale gateways_name_plate_bar_top)
bar_bottom_setup=$(bar_scale gateways_name_plate_bar_bottom)
echo "  the bars' widths during setup: top $bar_top_setup, bottom $bar_bottom_setup (the setup's elapsed part, so small)"
for width in "$bar_top_setup" "$bar_bottom_setup"; do
    [ -n "$width" ] || fail "a plate bar carries no transformation scale"
    awk -v s="$width" 'BEGIN { exit !(s > 0 && s < 0.5) }' || fail "a plate bar is not a small setup fraction: $width"
done
bar_list_plate=$(bossbar_line "bossbar list")
echo "  /bossbar list with the name-plate gateway open -> $bar_list_plate"
plate_bars=$(printf '%s' "$bar_list_plate" | grep -o 'gateways:gateway' | wc -l || true)
[ "$plate_bars" -eq 0 ] || fail "the name-plate gateway also created $plate_bars boss bars (the mode chooses one, not both)"
# The wave is fought after its 100-tick setup: the status names the endless
# wave, the ticking timer and the living enemies.
ctl wait 110
status_fighting_1=$(ctl command "data get entity @e[type=minecraft:text_display,tag=gateways_name_plate_status,limit=1,$plate_box]" 2>&1 | tr -d '\n')
echo "  the status line at wave 1 -> $status_fighting_1"
printf '%s' "$status_fighting_1" | grep -q "Wave: 1/" || fail "the status line does not name the endless wave: $status_fighting_1"
printf '%s' "$status_fighting_1" | grep -q "Time Remaining: " || fail "the status line has no timer: $status_fighting_1"
enemies_plate=$(printf '%s' "$status_fighting_1" | sed -n 's/.*Enemies: \([0-9]*\)\/.*/\1/p')
echo "  enemies in the status line: $enemies_plate (three spawned)"
[ "$enemies_plate" = 3 ] || fail "the status line reads $enemies_plate enemies, expected the three spawned"
# The top bar is the wave's remaining fraction: all three alive is the whole.
bar_top_wave=$(bar_scale gateways_name_plate_bar_top)
bar_bottom_1=$(bar_scale gateways_name_plate_bar_bottom)
echo "  the bars at wave 1: top $bar_top_wave (all alive), bottom $bar_bottom_1 (the timer)"
awk -v s="$bar_top_wave" 'BEGIN { exit !(s > 0.99 && s <= 1.0) }' || fail "the top bar is not full with the whole wave alive: $bar_top_wave"
time_plate_1=$(printf '%s' "$status_fighting_1" | sed -n 's/.*Time Remaining: \([0-9a-z. ]*\) | Enemies.*/\1/p')
ctl wait 10
status_fighting_2=$(ctl command "data get entity @e[type=minecraft:text_display,tag=gateways_name_plate_status,limit=1,$plate_box]" 2>&1 | tr -d '\n')
time_plate_2=$(printf '%s' "$status_fighting_2" | sed -n 's/.*Time Remaining: \([0-9a-z. ]*\) | Enemies.*/\1/p')
echo "  the status line's timer: $time_plate_1 -> $time_plate_2"
{ [ -n "$time_plate_1" ] && [ "$time_plate_1" != "$time_plate_2" ]; } || fail "the status line's timer did not tick: $time_plate_1 -> $time_plate_2"
bar_bottom_2=$(bar_scale gateways_name_plate_bar_bottom)
echo "  the bottom bar's width: $bar_bottom_1 -> $bar_bottom_2 (the timer runs)"
{ [ -n "$bar_bottom_1" ] && [ -n "$bar_bottom_2" ]; } || fail "a bottom-bar read was empty"
awk -v a="$bar_bottom_1" -v b="$bar_bottom_2" 'BEGIN { exit !(b < a) }' || fail "the bottom bar did not shrink: $bar_bottom_1 -> $bar_bottom_2"
# Two of the three blazes die: the status line's enemy count falls and agrees
# with the world's own count (the differential; the ~20-tick death animation
# is waited out, as the record counts a mob until its entity is removed).
run_cmd "kill @e[type=minecraft:blaze,limit=2]"
ctl wait 25
# The last blaze can drift past a 24-block census; the gate's leash is 32, so
# a 64-block radius around the player always covers the wave.
blazes_left=$(ctl entities 64 minecraft:blaze | jq '.entities | length')
echo "  blazes after killing two: $blazes_left"
status_fighting_3=$(ctl command "data get entity @e[type=minecraft:text_display,tag=gateways_name_plate_status,limit=1,$plate_box]" 2>&1 | tr -d '\n')
echo "  the status line after the two deaths -> $status_fighting_3"
enemies_plate_after=$(printf '%s' "$status_fighting_3" | sed -n 's/.*Enemies: \([0-9]*\)\/.*/\1/p')
echo "  enemies in the status line after the two deaths: $enemies_plate_after"
[ "$enemies_plate_after" -lt "$enemies_plate" ] || fail "the status line's enemy count did not fall: $enemies_plate -> $enemies_plate_after"
[ "$enemies_plate_after" = "$blazes_left" ] || fail "the status line says $enemies_plate_after enemies while the world has $blazes_left (differential)"
# The top bar follows the same fraction (upstream fills it with the remaining
# enemies): one of three left is a third of the row. SELFTEST=1 inverts it.
bar_top_after=$(bar_scale gateways_name_plate_bar_top)
echo "  the top bar's width after the two deaths: $bar_top_after (one of three left)"
awk -v s="$bar_top_after" 'BEGIN { exit !(s > 0.32 && s < 0.35) }' || fail "the top bar does not show a third after the two deaths: $bar_top_after"
# No SELFTEST inversion here anymore: the live one is the endless pearl's
# tooltip height at the tooltip leg (this slice's point); the bar-width inversion proved
# itself in the 0.2.19 evidence.
# The plate with its bars, read-open from the exported frame (same run).
ctl command "tp @s 0.5 100 -18.5" >/dev/null
ctl look-at 0.5 105 -12.5 >/dev/null
ctl wait 5
plate_shot_reply=$(ctl screenshot "$SHOT_DIR/gateway-plate.png" 2>&1 | tr -d '\n')
echo "  plate screenshot -> $plate_shot_reply"
# Walk away: the no-player grace fails the endless gate too, and both plate lines go.
ctl command "tp @s 0.5 100 -60.5" >/dev/null
ctl wait 250
plates_after_failure=$(np_displays)
statuses_after_failure=$(np_status)
bars_top_after_failure=$(np_bar gateways_name_plate_bar_top)
bars_bottom_after_failure=$(np_bar gateways_name_plate_bar_bottom)
echo "  endless name plates after the gate failed: $plates_after_failure title, $statuses_after_failure status, $bars_top_after_failure top bar, $bars_bottom_after_failure bottom bar (expected 0, 0, 0, 0)"
[ "$plates_after_failure" -eq 0 ] || fail "the closed name-plate gateway left $plates_after_failure title displays"
[ "$statuses_after_failure" -eq 0 ] || fail "the closed name-plate gateway left $statuses_after_failure status displays"
[ "$bars_top_after_failure" -eq 0 ] || fail "the closed name-plate gateway left $bars_top_after_failure top bars"
[ "$bars_bottom_after_failure" -eq 0 ] || fail "the closed name-plate gateway left $bars_bottom_after_failure bottom bars"
plate_after_data=$(ctl command "data get entity @e[type=minecraft:text_display,tag=gateways_name_plate,limit=1,$plate_box]" 2>&1 | tr -d '\n')
echo "  the name plate after the failure -> $plate_after_data"
printf '%s' "$plate_after_data" | grep -q "No entity was found" || fail "the name plate survived its gateway: $plate_after_data"
status_after_data=$(ctl command "data get entity @e[type=minecraft:text_display,tag=gateways_name_plate_status,limit=1,$plate_box]" 2>&1 | tr -d '\n')
echo "  the status line after the failure -> $status_after_data"
printf '%s' "$status_after_data" | grep -q "No entity was found" || fail "the status line survived its gateway: $status_after_data"
top_bar_after_data=$(ctl command "data get entity @e[type=minecraft:text_display,tag=gateways_name_plate_bar_top,limit=1,$plate_box]" 2>&1 | tr -d '\n')
echo "  the top bar after the failure -> $top_bar_after_data"
printf '%s' "$top_bar_after_data" | grep -q "No entity was found" || fail "the top bar survived its gateway: $top_bar_after_data"
bottom_bar_after_data=$(ctl command "data get entity @e[type=minecraft:text_display,tag=gateways_name_plate_bar_bottom,limit=1,$plate_box]" 2>&1 | tr -d '\n')
echo "  the bottom bar after the failure -> $bottom_bar_after_data"
printf '%s' "$bottom_bar_after_data" | grep -q "No entity was found" || fail "the bottom bar survived its gateway: $bottom_bar_after_data"
# Back to the arena for the gateway legs below.
ctl command "tp @s 0.5 100 2.5" >/dev/null
ctl wait 5


echo "== the content half: the jar's emerald-grove recipe is registered =="
recipe_reply=$(ctl command "recipe give @s gateways:emerald_grove" 2>&1 | tr -d '\n')
echo "  recipe reply: $recipe_reply"
case "$recipe_reply" in
    *"Unknown recipe"*) fail "the emerald-grove recipe did not load: $recipe_reply" ;;
    *Unlocked*) ;;
    *) fail "the recipe probe answered nothing recognisable: $recipe_reply" ;;
esac

echo "== a gate pearl opens its gateway on the clicked block =="
# `ctl interact` aims at the block and clicks it (a bare `use-item` after
# `look-at block` left the crosshair off the block at this pin: `state.target`
# came back null and nothing was used).
# The wave's 200-tick setup counts from the moment the gateway opened, which is the tick the
# click lands in (the interact's own round trip is several ticks, so the counter is read
# *before* it). Every later wait is measured against this tick, and with a margin: an added
# step can then never silently move an assertion past the moment it is about.
open_tick=$(ctl state | jq -r '.ticks')
ctl interact 0 99 0 up >/dev/null || fail "the pearl click failed"
echo "  gateway opened at about server tick $open_tick"
ctl wait 2
echo "  pearl count after the use: $(pearls) (creative keeps it, as upstream's useOn does)"
[ "$(pearls)" -eq 2 ] || fail "a creative player's pearl was spent: $(pearls)"

echo "== control: a second use while the gateway is open opens nothing =="
# Done before the first wave exists, so a mob cannot stand in the crosshair and
# take the click: any second gateway would show as ten zombies two lines down.
second=$(ctl interact 0 99 0 up 2>&1 | tr -d '\n') || true
echo "  second click: $second"

echo "== control: a world save does not close the open gateway =="
# The gateway record is now bound to the open of the world it was opened in and is cleared
# only when that world closes (`world_lifecycle`). A save is not a close, so the gateway must
# still be running: the wave-1 assertion below would see no zombies if the save dropped it.
save_reply=$(ctl save 2>&1 | tr -d '\n')
echo "  save: $save_reply"
ctl wait 10

echo "== control: the first 200 ticks are wave 1's setup time (no mobs) =="
elapsed=$(($(ctl state | jq -r '.ticks') - open_tick))
[ "$elapsed" -lt 180 ] && ctl wait $((180 - elapsed)) >/dev/null
elapsed=$(($(ctl state | jq -r '.ticks') - open_tick))
setup_mobs=$(mobs minecraft:zombie)
echo "  zombies after $elapsed ticks: $setup_mobs"
[ "$setup_mobs" -eq 0 ] || fail "a wave spawned before its setup time"

echo "== wave 1: the jar's five zombies, and only one gateway =="
elapsed=$(($(ctl state | jq -r '.ticks') - open_tick))
[ "$elapsed" -lt 220 ] && ctl wait $((220 - elapsed)) >/dev/null
elapsed=$(($(ctl state | jq -r '.ticks') - open_tick))
zombies=$(mobs minecraft:zombie)
echo "  zombies after $elapsed ticks: $zombies"
[ "$zombies" -eq 5 ] || fail "wave 1 spawned $zombies zombies, expected 5 (ten would mean the second use opened a gateway)"

echo "== follow-range boost: the rules' modifier rides every wave mob =="
# `Wave.spawnWaveEntity`: a positive `rules.follow_range_boost` is one
# permanent `gateways:follow_range_boost` add_value modifier on
# `minecraft:follow_range`. The five wave-1 zombies are alive here.
wave_attrs=$(ctl command "data get entity @e[type=minecraft:zombie,limit=1] attributes" 2>&1 | tr -d '\n')
echo "  wave zombie attributes -> $wave_attrs"
printf '%s' "$wave_attrs" | grep -q 'minecraft:follow_range' \
    || fail "the wave mob has no follow_range attribute: $wave_attrs"
wave_modifier_count=$(printf '%s' "$wave_attrs" | grep -c 'gateways:follow_range_boost' || true)
echo "  wave mob follow_range_boost modifiers: $wave_modifier_count"
[ "$wave_modifier_count" -eq 1 ] \
    || fail "the wave mob carried $wave_modifier_count follow_range_boost modifiers, expected 1"
printf '%s' "$wave_attrs" | grep -q 'amount: 32.0d' \
    || fail "the follow-range boost is not the rules' 32: $wave_attrs"
# The reply is JSON-escaped (`operation: \"add_value\"`), so match the bare
# token; the id and amount above already pin which modifier it belongs to.
printf '%s' "$wave_attrs" | grep -q 'add_value' \
    || fail "the follow-range boost is not add_value: $wave_attrs"
# Differential: a vanilla zombie summoned beside them has the attribute, but
# no such modifier.
run_cmd "summon minecraft:zombie 4.5 100 0.5 {Tags:[\"follow_control\"]}"
ctl wait 1
control_attrs=$(ctl command "data get entity @e[type=minecraft:zombie,tag=follow_control,limit=1] attributes" 2>&1 | tr -d '\n')
echo "  vanilla control attributes -> $control_attrs"
control_modifier_count=$(printf '%s' "$control_attrs" | grep -c 'gateways:follow_range_boost' || true)
[ "$control_modifier_count" -eq 0 ] \
    || fail "the vanilla control carried $control_modifier_count follow_range_boost modifier(s): $control_attrs"
ctl command "kill @e[type=minecraft:zombie,tag=follow_control]" >/dev/null

echo "== control: an unkilled wave never pays =="
hay_before=$(hay_total)
ctl wait 100
hay_alive=$(hay_total)
echo "  hay with the five zombies alive: $hay_before -> $hay_alive"
[ "$hay_alive" -eq "$hay_before" ] || fail "a wave with living mobs paid out"

echo "== the boss bar's per-wave fraction and timer line =="
# The shared bar carries the current wave's enemy fraction (value = wave
# enemies dead, max = the wave's spawned total) and a status name with the
# wave counter, the ticking timer and the enemies left (upstream's
# NormalGateClient.renderBossBar draws exactly these on the HUD bar).
bar_at_wave=$(bossbar_line "bossbar list")
echo "  the bar at wave 1 -> $bar_at_wave"
printf '%s' "$bar_at_wave" | grep -q 'Wave: 1/4 | Time: ' || fail "the bar does not name the wave and its timer: $bar_at_wave"
enemies_before=$(printf '%s' "$bar_at_wave" | sed -n 's/.*Enemies: \([0-9]*\).*/\1/p')
echo "  enemies in the bar: $enemies_before (five spawned)"
[ "$enemies_before" = 5 ] || fail "the bar reads $enemies_before enemies, expected the five spawned"
bar_value=$(printf '%s' "$(bossbar_line 'bossbar get gateways:gateway value')" | sed -n 's/.* value of \([-0-9]*\).*/\1/p')
bar_max=$(printf '%s' "$(bossbar_line 'bossbar get gateways:gateway max')" | sed -n 's/.* maximum of \([-0-9]*\).*/\1/p')
echo "  the bar's value/max at wave 1: $bar_value/$bar_max"
[ "$bar_value" = 0 ] || fail "the wave's bar reads $bar_value with all five alive"
[ "$bar_max" = 5 ] || fail "the wave's bar tops at $bar_max, expected the five spawned"
ctl wait 10
bar_timer_2=$(bossbar_line "bossbar list")
t1=$(printf '%s' "$bar_at_wave" | sed -n 's/.*Time: \([0-9.]*s\).*/\1/p')
t2=$(printf '%s' "$bar_timer_2" | sed -n 's/.*Time: \([0-9.]*s\).*/\1/p')
echo "  the timer line: $t1 -> $t2"
{ [ -n "$t1" ] && [ "$t1" != "$t2" ]; } || fail "the bar's timer did not tick: $t1 -> $t2"
# Two of the five die: the bar's fraction and its enemy line must follow, and
# the line must agree with the world's own count (the differential). A killed
# mob stays an entity through its ~20-tick death animation, and the record
# counts a wave mob until its entity is removed (upstream drops it at health 0),
# so the wait is past the animation.
run_cmd "kill @e[type=minecraft:zombie,limit=2]"
ctl wait 25
zombies_left=$(mobs minecraft:zombie)
echo "  zombies after killing two: $zombies_left"
[ "$zombies_left" -eq 3 ] || fail "killing two left $zombies_left zombies, expected 3"
bar_partial=$(bossbar_line "bossbar list")
echo "  the bar after the two deaths -> $bar_partial"
enemies_after=$(printf '%s' "$bar_partial" | sed -n 's/.*Enemies: \([0-9]*\).*/\1/p')
bar_value=$(printf '%s' "$(bossbar_line 'bossbar get gateways:gateway value')" | sed -n 's/.* value of \([-0-9]*\).*/\1/p')
echo "  the bar's value after the two deaths: $bar_value (2 of 5)"
[ "$bar_value" = 2 ] || fail "the bar reads $bar_value after two of five died, expected 2"
[ "$enemies_after" = "$zombies_left" ] || fail "the bar says $enemies_after enemies while the world has $zombies_left (differential)"
# No SELFTEST inversion here anymore: the live one is the endless pearl's
# tooltip height at the tooltip leg (the 0.2.17 bar inversion proved itself and is
# retired; its EXIT:1 stays in evidence/gateways/e2e-selftest.log).

echo "== the rest of the wave dies: wave 1 completes and pays 16 hay blocks =="
ctl command "kill @e[type=minecraft:zombie]" >/dev/null || fail "cannot kill the wave"
# The wave's reward stacks drip out of the queue (`getDropCount`: three per fourth tick), so
# the payout is polled for rather than assumed to be complete after a fixed wait. The
# assertion is still the exact +16.
hay_after=$hay_before
hay_prev=-1
for _ in $(seq 1 40); do
    ctl wait 5 >/dev/null
    hay_after=$(hay_total)
    # Stable read, not first crossing: the drip can step the count by
    # 12 hay between polls, and a first-crossing read once showed 24
    # mid-payout (run 49661676119). The exact +16 assertion below stands.
    if [ "$hay_after" -eq "$hay_prev" ] && [ "$hay_after" -ge $((hay_before + 16)) ]; then
        break
    fi
    hay_prev=$hay_after
done
echo "  hay after the wave: $hay_before -> $hay_after (floor+bag)"
[ "$hay_after" -eq $((hay_before + 16)) ] \
    || fail "the wave paid $((hay_after - hay_before)) hay blocks, expected 16"
ctl wait 2
bar_wave2=$(bossbar_line "bossbar list")
echo "  the bar after wave 1 -> $bar_wave2 (the next wave's setup)"
printf '%s' "$bar_wave2" | grep -q 'Wave 2 starting in ' || fail "the bar did not advance to wave 2: $bar_wave2"
bar_value=$(printf '%s' "$(bossbar_line 'bossbar get gateways:gateway value')" | sed -n 's/.* value of \([-0-9]*\).*/\1/p')
bar_max=$(printf '%s' "$(bossbar_line 'bossbar get gateways:gateway max')" | sed -n 's/.* maximum of \([-0-9]*\).*/\1/p')
echo "  the next wave's bar value/max: $bar_value/$bar_max"
[ "$bar_value" = 0 ] || fail "the next wave's bar reads $bar_value, expected 0 (none dead yet)"
[ "$bar_max" = 5 ] || fail "wave 2's five spiders should top the bar, it reads $bar_max"

echo "== the reward is granted once =="
ctl wait 60
hay_later=$(hay_total)
echo "  hay 60 ticks later: $hay_later"
[ "$hay_later" -eq "$hay_after" ] || fail "the same wave paid again: $hay_after -> $hay_later"

echo "== the wave list advances: wave 2's five spiders after its setup time =="
ctl wait 210
spiders=$(mobs minecraft:spider)
echo "  spiders after the next setup: $spiders"
[ "$spiders" -eq 5 ] || fail "wave 2 spawned $spiders spiders, expected 5"

echo "== the command surface: /gateways list and /gateways open =="
# The player's chat path: the tree the server registered, then `run_mod_command`.
# `ctl chat` runs the player path; the answer is a feedback line, which lands in the
# player's chat (like `native_feedback`), not in the chat command's own reply.
ctl chat "/gateways list" >/dev/null
list_line=""
for _ in $(seq 1 40); do
    list_line=$(ctl messages 8 | jq -r '.chat[]?' | grep -m1 -- "gateways:emerald_grove" || true)
    [ -n "$list_line" ] && break
    ctl wait 2 >/dev/null
done
echo "  /gateways list -> $list_line"
[ -n "$list_line" ] || fail "/gateways list did not name the carried gateway: $(ctl messages 8 | jq -c '.chat')"
open_reply=$(ctl chat "/gateways open 0.5 100 6.5 gateways:emerald_grove" 2>&1 | tr -d '\n')
echo "  /gateways open -> $open_reply"
case "$open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "/gateways open was refused: $open_reply" ;;
esac
ctl wait 210
echo "  zombies after the command's setup: $(mobs minecraft:zombie), spiders: $(mobs minecraft:spider)"
[ "$(mobs minecraft:zombie)" -eq 5 ] || fail "/gateways open did not open a gateway (zombies: $(mobs minecraft:zombie))"
[ "$(mobs minecraft:spider)" -eq 5 ] || fail "the first gateway's wave 2 was disturbed"

echo "== basic/blaze: craft its pearl from the jar recipe at a crafting table =="
run_cmd "execute in minecraft:the_end run setblock 6 100 -6 minecraft:crafting_table"
ctl wait 10
count_of() { ctl inventory | jq --arg item "$1" '.counts[$item] // 0'; }
# Open the table with an empty hand: with the emerald pearl selected, the
# click is used on the table by the pearl instead of opening it (measured:
# screen stayed inventory). Ingredients are given while the menu is open.
# The run is --offscreen (not --headless): a container screen does not open
# without the renderer (measured; the botanypots craft_check pattern).
ctl command "clear @s" >/dev/null
ctl wait 4
run_cmd "tp @s 5.5 100 -5.5"
ctl wait 10
ctl interact 6 100 -6 >/dev/null || fail "the crafting table click failed"
ctl wait 10
# The crafting screen's kind here is "inventory" (craft_size 3, grid slots
# 100-108 in `ctl screen`); it is slow to answer the first time.
[ "$(ctl state | jq -r '.screen // ""')" = "inventory" ] \
    || fail "no crafting screen opened (screen=$(ctl state | jq -r '.screen // ""'))"
ctl command "give @s minecraft:blaze_rod 5" >/dev/null
ctl command "give @s minecraft:ender_pearl 1" >/dev/null
ctl command "give @s minecraft:nether_bricks 3" >/dev/null
ctl wait 4
echo "  ingredients given: blaze_rod $(count_of minecraft:blaze_rod), ender_pearl $(count_of minecraft:ender_pearl), nether_bricks $(count_of minecraft:nether_bricks), gate_pearl $(count_of gateways:gate_pearl)"
[ "$(count_of minecraft:blaze_rod)" -eq 5 ] || fail "blaze rods did not land"
[ "$(count_of minecraft:ender_pearl)" -eq 1 ] || fail "the ender pearl did not land"
[ "$(count_of minecraft:nether_bricks)" -eq 3 ] || fail "the nether bricks did not land"
pearls_before_craft=$(count_of gateways:gate_pearl)
slot_with() { ctl screen | jq -r --arg item "$1" '[.slots[] | select(.item == $item) | .slot][0] // ""'; }
put_one() { # item grid-slot
    local from
    from=$(slot_with "$1")
    [ -n "$from" ] || fail "no $1 in the inventory to put in slot $2"
    ctl click-slot "$from" >/dev/null || fail "cannot pick up $1"
    ctl wait 2
    ctl click-slot "$2" right >/dev/null || fail "cannot put $1 in slot $2"
    ctl wait 2
    ctl click-slot "$from" >/dev/null || fail "cannot put the rest of $1 back"
    ctl wait 3
}
# The jar pattern ###/#A#/### in the screen's grid slots (100-108 row-major,
# result 200): rods at 100,101,102,103,105; the ender pearl centre 104; bricks 106,107,108.
put_one minecraft:blaze_rod 100
put_one minecraft:blaze_rod 101
put_one minecraft:blaze_rod 102
put_one minecraft:blaze_rod 103
put_one minecraft:blaze_rod 105
put_one minecraft:ender_pearl 104
put_one minecraft:nether_bricks 106
put_one minecraft:nether_bricks 107
put_one minecraft:nether_bricks 108
ctl wait 10
result_slot=$(ctl screen | jq -c '[.slots[] | select(.slot == 200)][0]')
echo "  crafting result slot 200: $result_slot"
echo "$result_slot" | jq -e '.item == "gateways:gate_pearl"' >/dev/null \
    || fail "the blaze recipe produced no gate pearl: $result_slot"
ctl click-slot 200 shift >/dev/null || fail "cannot take the crafted pearl"
ctl wait 5
ctl close >/dev/null 2>&1 || true
ctl wait 5
echo "  after crafting: blaze_rod $(count_of minecraft:blaze_rod), ender_pearl $(count_of minecraft:ender_pearl), nether_bricks $(count_of minecraft:nether_bricks), gate_pearl $(count_of gateways:gate_pearl) (was $pearls_before_craft)"
[ "$(count_of minecraft:blaze_rod)" -eq 0 ] || fail "blaze rods were not all consumed by the recipe"
[ "$(count_of minecraft:ender_pearl)" -eq 0 ] || fail "the ender pearl was not consumed by the recipe"
[ "$(count_of minecraft:nether_bricks)" -eq 0 ] || fail "nether bricks were not all consumed by the recipe"
[ "$(count_of gateways:gate_pearl)" -eq $((pearls_before_craft + 1)) ] || fail "the crafted pearl did not land in the inventory"

echo "== basic/blaze: open by command; wave 1 is the jar's three blazes after 100 setup ticks =="
blaze_open_reply=$(ctl chat "/gateways open -6.5 100 -6.5 gateways:basic/blaze" 2>&1 | tr -d '\n')
echo "  /gateways open basic/blaze -> $blaze_open_reply"
case "$blaze_open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "/gateways open basic/blaze was refused: $blaze_open_reply" ;;
esac
blazes=0
for _ in $(seq 1 60); do
    ctl wait 5 >/dev/null
    blazes=$(mobs minecraft:blaze)
    [ "$blazes" -ge 3 ] && break
done
echo "  blazes after wave 1 setup: $blazes (jar declares 3)"
[ "$blazes" -eq 3 ] || fail "basic/blaze wave 1 spawned $blazes blazes, expected exactly 3"
rod_total() {
    local floor bag
    floor=$(ctl entities 24 minecraft:item | jq --arg item "minecraft:blaze_rod" '[.entities[] | select(.item.item == $item) | .item.count] | add // 0')
    bag=$(count_of minecraft:blaze_rod)
    echo $((floor + bag))
}
rods_before=$(rod_total)
ctl command "kill @e[type=minecraft:blaze]" >/dev/null || fail "cannot kill wave 1"
rods_after=$rods_before
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    rods_after=$(rod_total)
    [ "$rods_after" -gt "$rods_before" ] && break
done
echo "  blaze rods after wave 1 entity_loot (10 rolls): $rods_before -> $rods_after"
[ "$rods_after" -gt "$rods_before" ] || fail "wave 1 paid no blaze rods from its 10 entity_loot rolls"

echo "== basic/blaze wave 2: exactly four blazes after 150 setup ticks, modifiers applied =="
blazes=0
for _ in $(seq 1 80); do
    ctl wait 5 >/dev/null
    blazes=$(mobs minecraft:blaze)
    [ "$blazes" -eq 4 ] && break
done
echo "  blazes after wave 2 setup: $blazes (jar declares 4)"
[ "$blazes" -eq 4 ] || fail "basic/blaze wave 2 spawned $blazes blazes, expected exactly 4"
blaze0=$(ctl entities 24 minecraft:blaze | jq -c '.entities[0] // {}')
echo "  first wave-2 blaze entity: $blaze0"
blaze_health=$(echo "$blaze0" | jq -r '.health // empty')
if [ -n "$blaze_health" ]; then
    echo "  wave-2 blaze health readback: $blaze_health (jar max_health x1.15 of 20 = 23)"
    echo "$blaze0" | jq -e '.health == 23' >/dev/null \
        || fail "a wave-2 blaze reads health $blaze_health, expected 23 with its +15% max_health modifier"
else
    echo "  MODIFIER_READOUT_LIMIT: ctl entities carries no health field for a blaze; modifiers are applied in the glue and unit-tested, not read back here"
fi
rods_before2=$(rod_total)
wave3_tick=$(ctl state | jq -r '.ticks')
ctl command "kill @e[type=minecraft:blaze]" >/dev/null || fail "cannot kill wave 2"
rods_after2=$rods_before2
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    rods_after2=$(rod_total)
    [ "$rods_after2" -gt "$rods_before2" ] && break
done
echo "  blaze rods after wave 2 entity_loot (15 rolls): $rods_before2 -> $rods_after2"
[ "$rods_after2" -gt "$rods_before2" ] || fail "wave 2 paid no blaze rods from its 15 entity_loot rolls"

echo "== basic/blaze wave 3: exactly five blazes after its 200-tick setup =="
elapsed3=$(( $(ctl state | jq -r '.ticks') - wave3_tick ))
[ "$elapsed3" -lt 175 ] && ctl wait $((175 - elapsed3)) >/dev/null
early3=$(mobs minecraft:blaze)
elapsed3=$(( $(ctl state | jq -r '.ticks') - wave3_tick ))
echo "  blazes $elapsed3 ticks into wave 3 setup: $early3 (setup is 200)"
[ "$early3" -eq 0 ] || fail "wave 3 spawned $early3 blazes before its 200-tick setup elapsed"
blazes=0
for _ in $(seq 1 60); do
    ctl wait 5 >/dev/null
    blazes=$(mobs minecraft:blaze)
    [ "$blazes" -eq 5 ] && break
done
echo "  blazes after wave 3 setup: $blazes (jar declares 5)"
[ "$blazes" -eq 5 ] || fail "basic/blaze wave 3 spawned $blazes blazes, expected exactly 5"
rods_before3=$(rod_total)
wave4_tick=$(ctl state | jq -r '.ticks')
ctl command "kill @e[type=minecraft:blaze]" >/dev/null || fail "cannot kill wave 3"
rods_after3=$rods_before3
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    rods_after3=$(rod_total)
    [ "$rods_after3" -gt "$rods_before3" ] && break
done
echo "  blaze rods after wave 3 entity_loot (20 rolls): $rods_before3 -> $rods_after3"
[ "$rods_after3" -gt "$rods_before3" ] || fail "wave 3 paid no blaze rods from its 20 entity_loot rolls"

echo "== basic/blaze wave 4: exactly six blazes after its 280-tick setup =="
elapsed4=$(( $(ctl state | jq -r '.ticks') - wave4_tick ))
[ "$elapsed4" -lt 255 ] && ctl wait $((255 - elapsed4)) >/dev/null
early4=$(mobs minecraft:blaze)
elapsed4=$(( $(ctl state | jq -r '.ticks') - wave4_tick ))
echo "  blazes $elapsed4 ticks into wave 4 setup: $early4 (setup is 280)"
[ "$early4" -eq 0 ] || fail "wave 4 spawned $early4 blazes before its 280-tick setup elapsed"
blazes=0
for _ in $(seq 1 60); do
    ctl wait 5 >/dev/null
    blazes=$(mobs minecraft:blaze)
    [ "$blazes" -eq 6 ] && break
done
echo "  blazes after wave 4 setup: $blazes (jar declares 6)"
[ "$blazes" -eq 6 ] || fail "basic/blaze wave 4 spawned $blazes blazes, expected exactly 6"
rods_before4=$(rod_total)
wave4_tick=$(ctl state | jq -r '.ticks')
ctl command "kill @e[type=minecraft:blaze]" >/dev/null || fail "cannot kill wave 4"
rods_after4=$rods_before4
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    rods_after4=$(rod_total)
    [ "$rods_after4" -gt "$rods_before4" ] && break
done
echo "  blaze rods after wave 4 entity_loot (25 rolls): $rods_before4 -> $rods_after4"
[ "$rods_after4" -gt "$rods_before4" ] || fail "wave 4 paid no blaze rods from its 25 entity_loot rolls"

echo "== basic/blaze wave 5: exactly seven blazes after its 340-tick setup, health 27.0 =="
elapsed5=$(( $(ctl state | jq -r '.ticks') - wave4_tick ))
[ "$elapsed5" -lt 315 ] && ctl wait $((315 - elapsed5)) >/dev/null
early5=$(mobs minecraft:blaze)
elapsed5=$(( $(ctl state | jq -r '.ticks') - wave4_tick ))
echo "  blazes $elapsed5 ticks into wave 5 setup: $early5 (setup is 340)"
[ "$early5" -eq 0 ] || fail "wave 5 spawned $early5 blazes before its 340-tick setup elapsed"
blazes=0
for _ in $(seq 1 60); do
    ctl wait 5 >/dev/null
    blazes=$(mobs minecraft:blaze)
    [ "$blazes" -eq 7 ] && break
done
echo "  blazes after wave 5 setup: $blazes (jar declares 7)"
[ "$blazes" -eq 7 ] || fail "basic/blaze wave 5 spawned $blazes blazes, expected exactly 7"
blaze5_0=$(ctl entities 24 minecraft:blaze | jq -c '.entities[0] // {}')
echo "  first wave-5 blaze entity: $blaze5_0"
echo "$blaze5_0" | jq -e '.health == 27' >/dev/null \
    || fail "a wave-5 blaze reads health $(echo "$blaze5_0" | jq -r '.health // "none"'), expected 27 with its x1.35 max_health modifier"

echo "== basic/blaze wave 5 persistence: save and relaunch mid-wave, no new click =="
save_reply=$(ctl save 2>&1 | tr -d '\n')
echo "  save before blaze relaunch: $save_reply"
ctl quit >/dev/null 2>&1 || true
sleep 6
rm -f "$SOCK"
launch "$WORLD" "$GAME"
ctl wait 20
dimension=$(ctl state | jq -r '.dimension')
echo "  dimension after blaze relaunch: $dimension"
[ "$dimension" = "minecraft:the_end" ] || fail "the player relaunched in $dimension, not The End"
run_cmd "tp @s -6.5 100 -6.5"
ctl wait 40
blazes=$(mobs minecraft:blaze)
echo "  blazes after relaunch (restored wave 5, no click): $blazes (jar declares 7)"
[ "$blazes" -eq 7 ] || fail "the restored wave 5 holds $blazes blazes, expected exactly 7"

echo "== basic/blaze wave 5 completion: experience 500 on pickup, then 75-roll completion loot =="
# `xp query points` is the current level's remainder, not the total (measured:
# +500 points reads level 19 + 7 points), so totals are reconstructed from
# levels+points with the vanilla curve. Mob deaths by /kill or /damage drop
# no xp orbs at this pin (measured probe); only orbs the gate itself awards
# (and any hurt-kill temp drops) can appear below.
xp_total() {
    local levels points k total=0
    levels=$(ctl command "xp query @s levels" 2>&1 | tr -d '\n' | grep -oE '[0-9]+ experience levels' | grep -oE '^[0-9]+' || true)
    points=$(ctl command "xp query @s points" 2>&1 | tr -d '\n' | grep -oE '[0-9]+ experience points' | grep -oE '^[0-9]+' || true)
    if [ -z "$levels" ] || [ -z "$points" ]; then echo ""; return; fi
    k=0
    while [ "$k" -lt "$levels" ]; do
        if [ "$k" -lt 16 ]; then total=$((total + 2*k + 7));
        elif [ "$k" -lt 31 ]; then total=$((total + 5*k - 38));
        else total=$((total + 9*k - 158)); fi
        k=$((k + 1))
    done
    echo $((total + points))
}
ctl command "kill @e[type=minecraft:experience_orb]" >/dev/null
ctl wait 10
stray_orbs=$(ctl entities 64 minecraft:experience_orb | jq -r '.entities | length')
echo "  stray orbs after the clear: $stray_orbs"
[ "$stray_orbs" -eq 0 ] || fail "stray experience orbs survived the clear ($stray_orbs), so the pickup delta could not be isolated"
xp_before=$(xp_total)
echo "  total experience before wave-5 kill: $xp_before"
[ -n "$xp_before" ] || fail "xp query gave no balance before the kill"
rods_before_completion=$(rod_total)
ctl command "kill @e[type=minecraft:blaze]" >/dev/null || fail "cannot kill wave 5"
run_cmd "tp @s 5.5 100 -5.5"
ctl wait 120
orb_reply=$(ctl entities 64 minecraft:experience_orb)
orb_count=$(echo "$orb_reply" | jq -r '.entities | length')
orb_sum=$(echo "$orb_reply" | jq -r '[.entities[] | (.value // 0) * (.count // 1)] | add // 0')
orb_values=$(echo "$orb_reply" | jq -c '[.entities[].value] | sort')
orb_counts=$(echo "$orb_reply" | jq -c '[.entities[] | (.count // 1)] | sort')
xp_at_census=$(xp_total)
echo "  experience orbs after completion: count $orb_count, value*count sum $orb_sum, values $orb_values, counts $orb_counts"
echo "  total experience at census: $xp_before -> $xp_at_census"
xp_so_far=$((xp_at_census - xp_before))
echo "  experience collected before census: $xp_so_far (player stood clear of the gate)"
echo "$orb_values" | jq -e 'index(307) and index(149) and index(37)' >/dev/null \
    || fail "the 500 award split tiers 307/149/37 are not all on the floor (values $orb_values)"
echo "  award split present: 307+149+37+7 = 500; remaining orbs are completion-temp death xp (merged counts hide in the census sum $orb_sum)"
# Collect every orb by teleporting onto its recorded position and dwelling,
# re-censusing each round (orbs move while being collected), so the pickup
# delta is exact instead of radius-dependent.
for round in 1 2 3 4; do
    orb_now=$(ctl entities 64 minecraft:experience_orb)
    orb_n=$(echo "$orb_now" | jq -r '.entities | length')
    echo "  collection round $round: $orb_n orbs on the floor"
    [ "$orb_n" -eq 0 ] && break
    echo "$orb_now" | jq -r '.entities[] | "\(.pos[0]) \(.pos[1]) \(.pos[2])"' \
        | while read -r ox oy oz; do
            ctl command "tp @s $ox $oy $oz" >/dev/null 2>&1 || true
            ctl wait 15 >/dev/null
        done
    run_cmd "tp @s -6.5 100 -6.5"
    ctl wait 30
done
orb_left=$(ctl entities 64 minecraft:experience_orb | jq -r '.entities | length')
echo "  orbs left after collection: $orb_left"
[ "$orb_left" -eq 0 ] || fail "$orb_left experience orbs remained after collection, so the pickup delta cannot be exact"
xp_after=$(xp_total)
echo "  total experience after pickup: $xp_before -> $xp_after"
[ -n "$xp_after" ] || fail "xp query gave no balance after pickup"
xp_delta=$((xp_after - xp_before))
temp_xp=$((xp_delta - 500))
echo "  experience delta on pickup: $xp_delta = 500 award (split tiers above) + $temp_xp completion-temp death xp (75 temps; per-temp xp rolls vary at this pin, measured 750-751 across runs; wave-5 /kill deaths drop no xp, probed)"
[ "$temp_xp" -ge 700 ] && [ "$temp_xp" -le 800 ] \
    || fail "temp death xp component was $temp_xp, expected ~750 (75 temps) on top of the exact 500 award, with no orbs left"
rods_after_completion=$rods_before_completion
for _ in $(seq 1 40); do
    ctl wait 5 >/dev/null
    rods_after_completion=$(rod_total)
    [ "$rods_after_completion" -gt "$rods_before_completion" ] && break
done
echo "  blaze rods after completion entity_loot (75 rolls): $rods_before_completion -> $rods_after_completion"
[ "$rods_after_completion" -gt "$rods_before_completion" ] || fail "completion paid no blaze rods from its 75 entity_loot rolls"
ctl wait 100
blazes_done=$(mobs minecraft:blaze)
echo "  blazes 100 ticks after completion: $blazes_done (gate complete, nothing new spawns)"
[ "$blazes_done" -eq 0 ] || fail "the completed blaze gate left $blazes_done blazes standing"

echo "== emerald gate for the persistence leg (the earlier gates timed out during the blaze waves) =="
# Both emerald gates opened before the blaze phase exceed their 1000-tick wave
# maximum during waves 3-5 and implode (measured: 0 zombies/spiders after the
# relaunch). Open a fresh one so the persistence leg below still proves the
# restore-and-pay path on a live gate.
open_reply=$(ctl chat "/gateways open 0.5 100 6.5 gateways:emerald_grove" 2>&1 | tr -d '\n')
echo "  /gateways open emerald_grove (fresh) -> $open_reply"
case "$open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "re-opening emerald_grove was refused: $open_reply" ;;
esac
zombies=0
for _ in $(seq 1 60); do
    ctl wait 5 >/dev/null
    zombies=$(mobs minecraft:zombie)
    [ "$zombies" -eq 5 ] && break
done
echo "  zombies from the fresh emerald gate: $zombies (jar wave 1 declares 5)"
[ "$zombies" -eq 5 ] || fail "the fresh emerald gate spawned $zombies zombies, expected exactly 5"

echo "== persistence: save, quit and relaunch the same world with no new click =="
# Both gateways are written to the save (world_saved + the close). After the
# relaunch there is no gate in memory until the port restores them; the
# zombies and spiders below exist as saved entities either way, so existence
# proves nothing - the restored second gateway PAYING its wave reward when
# its zombies die is the assertion (a game that forgot the gates pays 0).
hay_before_relaunch=$(hay_total)
echo "  hay before the save: $hay_before_relaunch"
save_reply=$(ctl save 2>&1 | tr -d '\n')
echo "  save before relaunch: $save_reply"
case "$save_reply" in
    *"ok"*) ;;
    *) echo "  (save reply carried no ok; continuing to quit, which saves on close)" ;;
esac
ctl quit >/dev/null 2>&1 || true
sleep 6
rm -f "$SOCK"
launch "$WORLD" "$GAME"
ctl wait 20
dimension=$(ctl state | jq -r '.dimension')
echo "  dimension after relaunch: $dimension"
[ "$dimension" = "minecraft:the_end" ] || fail "the player relaunched in $dimension, not The End"
run_cmd "tp @s 0.5 100 2.5"
ctl wait 40
echo "  zombies after relaunch (saved entities): $(mobs minecraft:zombie), spiders: $(mobs minecraft:spider)"
# The baseline is the pre-save total: a restored gate whose mobs did not
# resolve completes its wave on the first ticks and pays before any
# post-relaunch reading could serve as a baseline.
ctl command "kill @e[type=minecraft:zombie]" >/dev/null || fail "cannot kill the restored wave"
hay_relaunch=$hay_before_relaunch
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    hay_relaunch=$(hay_total)
    [ "$hay_relaunch" -ge $((hay_before_relaunch + 16)) ] && break
done
echo "  hay after the restored wave: $hay_before_relaunch -> $hay_relaunch (floor+bag)"
# NOTE: no SELFTEST inversion here anymore — the live one is the gear drop
# chance at the hellish wave-4 leg. The persistence payment itself was
# inverted in the 0.2.3 slice's selftest.
[ "$hay_relaunch" -eq $((hay_before_relaunch + 16)) ] \
    || fail "the restored gateway paid $((hay_relaunch - hay_before_relaunch)) hay blocks after relaunch, expected 16 (no payment means the save did not restore it)"

echo "== basic/slime: craft its pearl from the jar recipe at the crafting table =="
ctl command "clear @s" >/dev/null
ctl wait 4
run_cmd "tp @s 5.5 100 -5.5"
ctl wait 10
ctl interact 6 100 -6 >/dev/null || fail "the crafting table click failed"
ctl wait 10
[ "$(ctl state | jq -r '.screen // ""')" = "inventory" ] \
    || fail "no crafting screen opened for slime (screen=$(ctl state | jq -r '.screen // ""'))"
ctl command 'give @s minecraft:redstone 3' >/dev/null
ctl command "give @s minecraft:red_mushroom 1" >/dev/null
ctl command "give @s minecraft:ender_pearl 1" >/dev/null
ctl command "give @s minecraft:brown_mushroom 1" >/dev/null
ctl command 'give @s minecraft:potion[minecraft:potion_contents={potion:"minecraft:water"}] 3' >/dev/null
ctl wait 4
echo "  ingredients given: redstone $(count_of minecraft:redstone), red_mushroom $(count_of minecraft:red_mushroom), ender_pearl $(count_of minecraft:ender_pearl), brown_mushroom $(count_of minecraft:brown_mushroom), potion $(count_of minecraft:potion), gate_pearl $(count_of gateways:gate_pearl)"
[ "$(count_of minecraft:redstone)" -eq 3 ] || fail "redstone did not land"
[ "$(count_of minecraft:red_mushroom)" -eq 1 ] || fail "the red mushroom did not land"
[ "$(count_of minecraft:ender_pearl)" -eq 1 ] || fail "the ender pearl did not land"
[ "$(count_of minecraft:brown_mushroom)" -eq 1 ] || fail "the brown mushroom did not land"
[ "$(count_of minecraft:potion)" -eq 3 ] || fail "water bottles did not land"
pearls_before_slime=$(count_of gateways:gate_pearl)
# The jar pattern RRR/MAB/WWW in screen grid slots 100-108, result 200.
put_one minecraft:redstone 100
put_one minecraft:redstone 101
put_one minecraft:redstone 102
put_one minecraft:red_mushroom 103
put_one minecraft:ender_pearl 104
put_one minecraft:brown_mushroom 105
put_one minecraft:potion 106
put_one minecraft:potion 107
put_one minecraft:potion 108
ctl wait 10
grid_now=$(ctl screen | jq -c '[.slots[] | select(.slot >= 100 and .slot <= 108) | {slot, item, components}]')
echo "  grid after placements: $grid_now"
recipe_probe=$(ctl command "recipe give @s gateways:basic/slime" 2>&1 | tr -d '\n')
echo "  recipe probe gateways:basic/slime -> $recipe_probe"
result_slot=$(ctl screen | jq -c '[.slots[] | select(.slot == 200)][0]')
echo "  crafting result slot 200: $result_slot"
echo "$result_slot" | jq -e '.item == "gateways:gate_pearl"' >/dev/null \
    || fail "the slime recipe produced no gate pearl: $result_slot"
echo "$result_slot" | jq -e '.components | contains("gateways:basic/slime")' >/dev/null \
    || fail "the crafted pearl does not name basic/slime: $result_slot"
ctl click-slot 200 shift >/dev/null || fail "cannot take the crafted slime pearl"
ctl wait 5
ctl close >/dev/null 2>&1 || true
ctl wait 5
echo "  after crafting: redstone $(count_of minecraft:redstone), red_mushroom $(count_of minecraft:red_mushroom), ender_pearl $(count_of minecraft:ender_pearl), brown_mushroom $(count_of minecraft:brown_mushroom), potion $(count_of minecraft:potion), gate_pearl $(count_of gateways:gate_pearl) (was $pearls_before_slime)"
[ "$(count_of minecraft:redstone)" -eq 0 ] || fail "redstone was not all consumed"
[ "$(count_of minecraft:red_mushroom)" -eq 0 ] || fail "the red mushroom was not consumed"
[ "$(count_of minecraft:ender_pearl)" -eq 0 ] || fail "the ender pearl was not consumed"
[ "$(count_of minecraft:brown_mushroom)" -eq 0 ] || fail "the brown mushroom was not consumed"
[ "$(count_of minecraft:potion)" -eq 0 ] || fail "water bottles were not all consumed"
[ "$(count_of gateways:gate_pearl)" -eq $((pearls_before_slime + 1)) ] || fail "the crafted slime pearl did not land"

echo "== basic/slime: open by command; waves spawn the jar's exact slime counts =="
slime_open_tick=$(ctl state | jq -r '.ticks')
slime_open_reply=$(ctl chat "/gateways open -6.5 100 -6.5 gateways:basic/slime" 2>&1 | tr -d '\n')
echo "  /gateways open basic/slime -> $slime_open_reply"
case "$slime_open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "/gateways open basic/slime was refused: $slime_open_reply" ;;
esac
kill_slimes_clear() {
    local n=0 i reply
    for i in 1 2 3 4 5 6 7 8; do
        reply=$(ctl command "kill @e[type=minecraft:slime]" 2>&1 | tr -d '\n')
        ctl wait 20 >/dev/null
        n=$(mobs minecraft:slime)
        echo "  cleanup round $i: kill -> $reply; slimes now $n" >&2
        [ "$n" -eq 0 ] && break
    done
    echo "$n"
}
ball_total() {
    local floor bag
    floor=$(ctl entities 24 minecraft:item | jq --arg item "minecraft:slime_ball" '[.entities[] | select(.item.item == $item) | .item.count] | add // 0')
    bag=$(count_of minecraft:slime_ball)
    echo $((floor + bag))
}
slime_sizes() { ctl entities 24 minecraft:slime | jq -c '[.entities[].size] | sort'; }
slime_healths() { ctl entities 24 minecraft:slime | jq -c '[.entities[].health] | sort'; }
slime_first() { ctl entities 24 minecraft:slime | jq -c '.entities[0] // {}'; }
wait_slimes() { # exact-count poll: $1 = expected, $2 = max polls of 5 ticks
    local n=0 i
    for i in $(seq 1 "$2"); do
        ctl wait 5 >/dev/null
        n=$(mobs minecraft:slime)
        [ "$n" -eq "$1" ] && break
    done
    echo "$n"
}
elapsed_s1=$(( $(ctl state | jq -r '.ticks') - slime_open_tick ))
[ "$elapsed_s1" -lt 75 ] && ctl wait $((75 - elapsed_s1)) >/dev/null
early1=$(mobs minecraft:slime)
elapsed_s1=$(( $(ctl state | jq -r '.ticks') - slime_open_tick ))
echo "  slimes $elapsed_s1 ticks into wave 1 setup: $early1 (setup is 100)"
[ "$early1" -eq 0 ] || fail "slime wave 1 spawned $early1 slimes before its 100-tick setup elapsed"
slimes=$(wait_slimes 3 60)
echo "  slimes after wave 1 setup: $slimes (jar declares 3 of Size 1); sizes $(slime_sizes), healths $(slime_healths)"
echo "  first wave-1 slime: $(slime_first)"
# No SELFTEST inversion here anymore — this slice's inverted leg is the
# basic/enderman wave-1 count below (slime's own inversion was proven in the
# basic/slime slice's selftest runs).
[ "$slimes" -eq 3 ] || fail "basic/slime wave 1 spawned $slimes slimes, expected exactly 3"
balls_before=$(ball_total)
slime_wave2_tick=$(ctl state | jq -r '.ticks')
kill_slimes_clear >/dev/null
[ "$(mobs minecraft:slime)" -eq 0 ] || fail "split slime children survived the wave-1 cleanup"
balls_after=$balls_before
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    balls_after=$(ball_total)
    [ "$balls_after" -gt "$balls_before" ] && break
done
echo "  slime balls after wave 1 entity_loot Size0 (5 rolls): $balls_before -> $balls_after"
[ "$balls_after" -gt "$balls_before" ] || fail "wave 1 paid no slime balls from its 5 entity_loot rolls"

elapsed_s2=$(( $(ctl state | jq -r '.ticks') - slime_wave2_tick ))
[ "$elapsed_s2" -lt 125 ] && ctl wait $((125 - elapsed_s2)) >/dev/null
early2=$(mobs minecraft:slime)
elapsed_s2=$(( $(ctl state | jq -r '.ticks') - slime_wave2_tick ))
echo "  slimes $elapsed_s2 ticks into wave 2 setup: $early2 (setup is 150)"
[ "$early2" -eq 0 ] || fail "slime wave 2 spawned $early2 slimes before its 150-tick setup elapsed"
slimes=$(wait_slimes 3 60)
echo "  slimes after wave 2 setup: $slimes (jar declares 3 of Size 3); sizes $(slime_sizes), healths $(slime_healths)"
[ "$slimes" -eq 3 ] || fail "basic/slime wave 2 spawned $slimes slimes, expected exactly 3"
balls_before=$(ball_total)
slime_wave3_tick=$(ctl state | jq -r '.ticks')
kill_slimes_clear >/dev/null
[ "$(mobs minecraft:slime)" -eq 0 ] || fail "split slime children survived the wave-2 cleanup"
balls_after=$balls_before
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    balls_after=$(ball_total)
    [ "$balls_after" -gt "$balls_before" ] && break
done
echo "  slime balls after wave 2 entity_loot Size0 (7 rolls): $balls_before -> $balls_after"
[ "$balls_after" -gt "$balls_before" ] || fail "wave 2 paid no slime balls from its 7 entity_loot rolls"

elapsed_s3=$(( $(ctl state | jq -r '.ticks') - slime_wave3_tick ))
[ "$elapsed_s3" -lt 175 ] && ctl wait $((175 - elapsed_s3)) >/dev/null
early3=$(mobs minecraft:slime)
elapsed_s3=$(( $(ctl state | jq -r '.ticks') - slime_wave3_tick ))
echo "  slimes $elapsed_s3 ticks into wave 3 setup: $early3 (setup is 200)"
[ "$early3" -eq 0 ] || fail "slime wave 3 spawned $early3 slimes before its 200-tick setup elapsed"
slimes=$(wait_slimes 3 60)
echo "  slimes after wave 3 setup: $slimes (jar declares 3 acidic Size 3); sizes $(slime_sizes), healths $(slime_healths), first $(slime_first)"
[ "$slimes" -eq 3 ] || fail "basic/slime wave 3 spawned $slimes slimes, expected exactly 3"
balls_before=$(ball_total)
slime_wave4_tick=$(ctl state | jq -r '.ticks')
kill_slimes_clear >/dev/null
[ "$(mobs minecraft:slime)" -eq 0 ] || fail "split slime children survived the wave-3 cleanup"
balls_after=$balls_before
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    balls_after=$(ball_total)
    [ "$balls_after" -gt "$balls_before" ] && break
done
echo "  slime balls after wave 3 entity_loot Size0 (15 rolls): $balls_before -> $balls_after"
[ "$balls_after" -gt "$balls_before" ] || fail "wave 3 paid no slime balls from its 15 entity_loot rolls"

elapsed_s4=$(( $(ctl state | jq -r '.ticks') - slime_wave4_tick ))
[ "$elapsed_s4" -lt 255 ] && ctl wait $((255 - elapsed_s4)) >/dev/null
early4=$(mobs minecraft:slime)
elapsed_s4=$(( $(ctl state | jq -r '.ticks') - slime_wave4_tick ))
echo "  slimes $elapsed_s4 ticks into wave 4 setup: $early4 (setup is 280)"
[ "$early4" -eq 0 ] || fail "slime wave 4 spawned $early4 slimes before its 280-tick setup elapsed"
slimes=$(wait_slimes 3 60)
echo "  slimes after wave 4 setup: $slimes (jar declares 3 magicbane Size 3); sizes $(slime_sizes), healths $(slime_healths), first $(slime_first)"
[ "$slimes" -eq 3 ] || fail "basic/slime wave 4 spawned $slimes slimes, expected exactly 3"
balls_before=$(ball_total)
slime_wave5_tick=$(ctl state | jq -r '.ticks')
kill_slimes_clear >/dev/null
[ "$(mobs minecraft:slime)" -eq 0 ] || fail "split slime children survived the wave-4 cleanup"
balls_after=$balls_before
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    balls_after=$(ball_total)
    [ "$balls_after" -gt "$balls_before" ] && break
done
echo "  slime balls after wave 4 entity_loot Size0 (12 rolls): $balls_before -> $balls_after"
[ "$balls_after" -gt "$balls_before" ] || fail "wave 4 paid no slime balls from its 12 entity_loot rolls"

echo "== basic/slime wave 5: exactly five slimes (huge Size 7 + magicbane/acidic Size 3) =="
elapsed_s5=$(( $(ctl state | jq -r '.ticks') - slime_wave5_tick ))
[ "$elapsed_s5" -lt 175 ] && ctl wait $((175 - elapsed_s5)) >/dev/null
early5=$(mobs minecraft:slime)
elapsed_s5=$(( $(ctl state | jq -r '.ticks') - slime_wave5_tick ))
echo "  slimes $elapsed_s5 ticks into wave 5 setup: $early5 (setup is 200)"
[ "$early5" -eq 0 ] || fail "slime wave 5 spawned $early5 slimes before its 200-tick setup elapsed"
slimes=$(wait_slimes 5 60)
echo "  slimes after wave 5 setup: $slimes (jar declares 5); sizes $(slime_sizes), healths $(slime_healths), first $(slime_first)"
[ "$slimes" -eq 5 ] || fail "basic/slime wave 5 spawned $slimes slimes, expected exactly 5"

echo "== basic/slime wave 5 completion: experience 500 on pickup, then 75-roll completion loot =="
ctl command "kill @e[type=minecraft:experience_orb]" >/dev/null
ctl wait 10
stray_orbs=$(ctl entities 64 minecraft:experience_orb | jq -r '.entities | length')
echo "  stray orbs after the clear: $stray_orbs"
[ "$stray_orbs" -eq 0 ] || fail "stray experience orbs survived the clear ($stray_orbs)"
xp_before=$(xp_total)
echo "  total experience before wave-5 kill: $xp_before"
[ -n "$xp_before" ] || fail "xp query gave no balance before the kill"
balls_before_completion=$(ball_total)
kill_slimes_clear >/dev/null
[ "$(mobs minecraft:slime)" -eq 0 ] || fail "slime split children survived the wave-5 cleanup"
run_cmd "tp @s 5.5 100 -5.5"
ctl wait 120
orb_reply=$(ctl entities 64 minecraft:experience_orb)
orb_count=$(echo "$orb_reply" | jq -r '.entities | length')
orb_sum=$(echo "$orb_reply" | jq -r '[.entities[] | (.value // 0) * (.count // 1)] | add // 0')
orb_values=$(echo "$orb_reply" | jq -c '[.entities[].value] | sort')
xp_at_census=$(xp_total)
echo "  experience orbs after completion: count $orb_count, value*count sum $orb_sum, values $orb_values"
echo "  total experience at census: $xp_before -> $xp_at_census"
echo "$orb_values" | jq -e 'index(307) and index(149) and index(37)' >/dev/null \
    || fail "the 500 award split tiers 307/149/37 are not all on the floor (values $orb_values)"
echo "  award split present: 307+149+37+7 = 500"
for round in 1 2 3 4; do
    orb_now=$(ctl entities 64 minecraft:experience_orb)
    orb_n=$(echo "$orb_now" | jq -r '.entities | length')
    echo "  collection round $round: $orb_n orbs on the floor"
    [ "$orb_n" -eq 0 ] && break
    echo "$orb_now" | jq -r '.entities[] | "\(.pos[0]) \(.pos[1]) \(.pos[2])"' \
        | while read -r ox oy oz; do
            ctl command "tp @s $ox $oy $oz" >/dev/null 2>&1 || true
            ctl wait 15 >/dev/null
        done
    run_cmd "tp @s -6.5 100 -6.5"
    ctl wait 30
done
orb_left=$(ctl entities 64 minecraft:experience_orb | jq -r '.entities | length')
echo "  orbs left after collection: $orb_left"
[ "$orb_left" -eq 0 ] || fail "$orb_left experience orbs remained after collection"
xp_after=$(xp_total)
echo "  total experience after pickup: $xp_before -> $xp_after"
[ -n "$xp_after" ] || fail "xp query gave no balance after pickup"
xp_delta=$((xp_after - xp_before))
temp_xp=$((xp_delta - 500))
echo "  experience delta on pickup: $xp_delta = 500 award (split tiers above) + $temp_xp completion-temp death xp (75 Size-0 temps; /kill deaths contribute none, probed)"
[ "$temp_xp" -ge 50 ] && [ "$temp_xp" -le 100 ] \
    || fail "temp death xp component was $temp_xp, expected ~75 (75 Size-0 temps) on top of the exact 500 award, with no orbs left"
balls_after_completion=$balls_before_completion
for _ in $(seq 1 40); do
    ctl wait 5 >/dev/null
    balls_after_completion=$(ball_total)
    [ "$balls_after_completion" -gt "$balls_before_completion" ] && break
done
echo "  slime balls after completion entity_loot Size0 (75 rolls): $balls_before_completion -> $balls_after_completion"
[ "$balls_after_completion" -gt "$balls_before_completion" ] || fail "completion paid no slime balls from its 75 entity_loot rolls"
ctl wait 100
slimes_done=$(mobs minecraft:slime)
echo "  slimes 100 ticks after completion: $slimes_done (gate complete, nothing new spawns)"
[ "$slimes_done" -eq 0 ] || fail "the completed slime gate left $slimes_done slimes standing"

echo "== basic/enderman: craft its pearl from the jar recipe at the crafting table =="
ctl command "clear @s" >/dev/null
ctl wait 4
run_cmd "tp @s 5.5 100 -5.5"
ctl wait 10
ctl interact 6 100 -6 >/dev/null || fail "the crafting table click failed"
ctl wait 10
[ "$(ctl state | jq -r '.screen // ""')" = "inventory" ] \
    || fail "no crafting screen opened for enderman (screen=$(ctl state | jq -r '.screen // ""'))"
ctl command "give @s minecraft:amethyst_shard 4" >/dev/null
ctl command "give @s minecraft:ender_pearl 4" >/dev/null
ctl command "give @s minecraft:ender_eye 1" >/dev/null
ctl wait 4
echo "  ingredients given: amethyst_shard $(count_of minecraft:amethyst_shard), ender_pearl $(count_of minecraft:ender_pearl), ender_eye $(count_of minecraft:ender_eye), gate_pearl $(count_of gateways:gate_pearl)"
[ "$(count_of minecraft:amethyst_shard)" -eq 4 ] || fail "amethyst shards did not land"
[ "$(count_of minecraft:ender_pearl)" -eq 4 ] || fail "ender pearls did not land"
[ "$(count_of minecraft:ender_eye)" -eq 1 ] || fail "the ender eye did not land"
pearls_before_enderman=$(count_of gateways:gate_pearl)
# The jar pattern APA/PEP/APA in screen grid slots 100-108, result 200.
put_one minecraft:amethyst_shard 100
put_one minecraft:ender_pearl 101
put_one minecraft:amethyst_shard 102
put_one minecraft:ender_pearl 103
put_one minecraft:ender_eye 104
put_one minecraft:ender_pearl 105
put_one minecraft:amethyst_shard 106
put_one minecraft:ender_pearl 107
put_one minecraft:amethyst_shard 108
ctl wait 10
result_slot=$(ctl screen | jq -c '[.slots[] | select(.slot == 200)][0]')
echo "  crafting result slot 200: $result_slot"
echo "$result_slot" | jq -e '.item == "gateways:gate_pearl"' >/dev/null \
    || fail "the enderman recipe produced no gate pearl: $result_slot"
echo "$result_slot" | jq -e '.components | contains("gateways:basic/enderman")' >/dev/null \
    || fail "the crafted pearl does not name basic/enderman: $result_slot"
ctl click-slot 200 shift >/dev/null || fail "cannot take the crafted enderman pearl"
ctl wait 5
ctl close >/dev/null 2>&1 || true
ctl wait 5
echo "  after crafting: amethyst_shard $(count_of minecraft:amethyst_shard), ender_pearl $(count_of minecraft:ender_pearl), ender_eye $(count_of minecraft:ender_eye), gate_pearl $(count_of gateways:gate_pearl) (was $pearls_before_enderman)"
[ "$(count_of minecraft:amethyst_shard)" -eq 0 ] || fail "amethyst shards were not all consumed"
[ "$(count_of minecraft:ender_pearl)" -eq 0 ] || fail "ender pearls were not all consumed"
[ "$(count_of minecraft:ender_eye)" -eq 0 ] || fail "the ender eye was not consumed"
[ "$(count_of gateways:gate_pearl)" -eq $((pearls_before_enderman + 1)) ] || fail "the crafted enderman pearl did not land"

echo "== basic/enderman: open by command; waves spawn the jar's exact enderman counts =="
run_cmd "tp @s -6.5 100 -6.5"
ctl wait 5
enderman_task() { # exact-count poll like wait_slimes but for endermen
    local n=0 i
    for i in $(seq 1 60); do
        ctl wait 5 >/dev/null
        n=$(mobs minecraft:enderman)
        [ "$n" -eq "$1" ] && break
    done
    echo "$n"
}
pearl_total() {
    local floor bag
    floor=$(ctl entities 24 minecraft:item | jq --arg item "minecraft:ender_pearl" '[.entities[] | select(.item.item == $item) | .item.count] | add // 0')
    bag=$(count_of minecraft:ender_pearl)
    echo $((floor + bag))
}
enderman_healths() { ctl entities 24 minecraft:enderman | jq -c '[.entities[].health * 10 | round] | sort'; }
enderman_open_tick=$(ctl state | jq -r '.ticks')
enderman_open_reply=$(ctl chat "/gateways open -6.5 100 -6.5 gateways:basic/enderman" 2>&1 | tr -d '\n')
echo "  /gateways open basic/enderman -> $enderman_open_reply"
case "$enderman_open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "/gateways open basic/enderman was refused: $enderman_open_reply" ;;
esac
elapsed_e1=$(( $(ctl state | jq -r '.ticks') - enderman_open_tick ))
[ "$elapsed_e1" -lt 75 ] && ctl wait $((75 - elapsed_e1)) >/dev/null
early_e1=$(mobs minecraft:enderman)
elapsed_e1=$(( $(ctl state | jq -r '.ticks') - enderman_open_tick ))
echo "  endermen $elapsed_e1 ticks into wave 1 setup: $early_e1 (setup is 100)"
[ "$early_e1" -eq 0 ] || fail "enderman wave 1 spawned $early_e1 endermen before its 100-tick setup elapsed"
enders=$(enderman_task 3)
echo "  endermen after wave 1 setup: $enders (jar declares 3); healths(x10) $(enderman_healths)"
# No SELFTEST inversion here anymore — this slice's inverted leg is the
# overworldian_nights wave-1 count below (enderman's own inversion was proven
# in the basic/enderman slice's selftest runs).
[ "$enders" -eq 3 ] || fail "basic/enderman wave 1 spawned $enders endermen, expected exactly 3"
pearls_before_e1=$(pearl_total)
enderman_kill_tick=$(ctl state | jq -r '.ticks')
ctl command "kill @e[type=minecraft:enderman]" >/dev/null || fail "cannot kill enderman wave 1"
pearls_after_e1=$pearls_before_e1
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    pearls_after_e1=$(pearl_total)
    [ "$pearls_after_e1" -gt "$pearls_before_e1" ] && break
done
echo "  ender pearls after wave 1 entity_loot (15 rolls): $pearls_before_e1 -> $pearls_after_e1"
[ "$pearls_after_e1" -gt "$pearls_before_e1" ] || fail "wave 1 paid no ender pearls from its 15 entity_loot rolls"

elapsed_e2=$(( $(ctl state | jq -r '.ticks') - enderman_kill_tick ))
[ "$elapsed_e2" -lt 125 ] && ctl wait $((125 - elapsed_e2)) >/dev/null
early_e2=$(mobs minecraft:enderman)
elapsed_e2=$(( $(ctl state | jq -r '.ticks') - enderman_kill_tick ))
echo "  endermen $elapsed_e2 ticks into wave 2 setup: $early_e2 (setup is 150)"
[ "$early_e2" -eq 0 ] || fail "enderman wave 2 spawned $early_e2 endermen before its 150-tick setup elapsed"
enders=$(enderman_task 3)
echo "  endermen after wave 2 setup: $enders (jar declares 3); healths(x10) $(enderman_healths) (40x1.15=46.0 expected)"
[ "$enders" -eq 3 ] || fail "basic/enderman wave 2 spawned $enders endermen, expected exactly 3"
[ "$(enderman_healths)" = "[460,460,460]" ] || fail "wave-2 enderman healths are $(enderman_healths), expected [460,460,460] (40 x1.15)"
pearls_before_e2=$(pearl_total)
enderman_kill_tick=$(ctl state | jq -r '.ticks')
ctl command "kill @e[type=minecraft:enderman]" >/dev/null || fail "cannot kill enderman wave 2"
pearls_after_e2=$pearls_before_e2
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    pearls_after_e2=$(pearl_total)
    [ "$pearls_after_e2" -gt "$pearls_before_e2" ] && break
done
echo "  ender pearls after wave 2 entity_loot (25 rolls): $pearls_before_e2 -> $pearls_after_e2"
[ "$pearls_after_e2" -gt "$pearls_before_e2" ] || fail "wave 2 paid no ender pearls from its 25 entity_loot rolls"

elapsed_e3=$(( $(ctl state | jq -r '.ticks') - enderman_kill_tick ))
[ "$elapsed_e3" -lt 175 ] && ctl wait $((175 - elapsed_e3)) >/dev/null
early_e3=$(mobs minecraft:enderman)
elapsed_e3=$(( $(ctl state | jq -r '.ticks') - enderman_kill_tick ))
echo "  endermen $elapsed_e3 ticks into wave 3 setup: $early_e3 (setup is 200)"
[ "$early_e3" -eq 0 ] || fail "enderman wave 3 spawned $early_e3 endermen before its 200-tick setup elapsed"
enders=$(enderman_task 4)
echo "  endermen after wave 3 setup: $enders (jar declares 4); healths(x10) $(enderman_healths)"
[ "$enders" -eq 4 ] || fail "basic/enderman wave 3 spawned $enders endermen, expected exactly 4"
pearls_before_e3=$(pearl_total)
enderman_kill_tick=$(ctl state | jq -r '.ticks')
ctl command "kill @e[type=minecraft:enderman]" >/dev/null || fail "cannot kill enderman wave 3"
pearls_after_e3=$pearls_before_e3
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    pearls_after_e3=$(pearl_total)
    [ "$pearls_after_e3" -gt "$pearls_before_e3" ] && break
done
echo "  ender pearls after wave 3 entity_loot (35 rolls): $pearls_before_e3 -> $pearls_after_e3"
[ "$pearls_after_e3" -gt "$pearls_before_e3" ] || fail "wave 3 paid no ender pearls from its 35 entity_loot rolls"

elapsed_e4=$(( $(ctl state | jq -r '.ticks') - enderman_kill_tick ))
[ "$elapsed_e4" -lt 255 ] && ctl wait $((255 - elapsed_e4)) >/dev/null
early_e4=$(mobs minecraft:enderman)
elapsed_e4=$(( $(ctl state | jq -r '.ticks') - enderman_kill_tick ))
echo "  endermen $elapsed_e4 ticks into wave 4 setup: $early_e4 (setup is 280)"
[ "$early_e4" -eq 0 ] || fail "enderman wave 4 spawned $early_e4 endermen before its 280-tick setup elapsed"
enders=$(enderman_task 4)
echo "  endermen after wave 4 setup: $enders (jar declares 4); healths(x10) $(enderman_healths)"
[ "$enders" -eq 4 ] || fail "basic/enderman wave 4 spawned $enders endermen, expected exactly 4"
pearls_before_e4=$(pearl_total)
enderman_kill_tick=$(ctl state | jq -r '.ticks')
ctl command "kill @e[type=minecraft:enderman]" >/dev/null || fail "cannot kill enderman wave 4"
pearls_after_e4=$pearls_before_e4
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    pearls_after_e4=$(pearl_total)
    [ "$pearls_after_e4" -gt "$pearls_before_e4" ] && break
done
echo "  ender pearls after wave 4 entity_loot (45 rolls): $pearls_before_e4 -> $pearls_after_e4"
[ "$pearls_after_e4" -gt "$pearls_before_e4" ] || fail "wave 4 paid no ender pearls from its 45 entity_loot rolls"

echo "== basic/enderman wave 5: flaming enderman (Fire 32767, fire_resistance) + 3 plain =="
elapsed_e5=$(( $(ctl state | jq -r '.ticks') - enderman_kill_tick ))
[ "$elapsed_e5" -lt 315 ] && ctl wait $((315 - elapsed_e5)) >/dev/null
early_e5=$(mobs minecraft:enderman)
elapsed_e5=$(( $(ctl state | jq -r '.ticks') - enderman_kill_tick ))
echo "  endermen $elapsed_e5 ticks into wave 5 setup: $early_e5 (setup is 340)"
[ "$early_e5" -eq 0 ] || fail "enderman wave 5 spawned $early_e5 endermen before its 340-tick setup elapsed"
enders=$(enderman_task 4)
echo "  endermen after wave 5 setup: $enders (jar declares 1 flaming + 3); healths(x10) $(enderman_healths)"
[ "$enders" -eq 4 ] || fail "basic/enderman wave 5 spawned $enders endermen, expected exactly 4"
[ "$(enderman_healths)" = "[540,540,540,648]" ] \
    || fail "wave-5 enderman healths are $(enderman_healths), expected [540,540,540,648] (plain 40x1.35; flaming (40+8)x1.35)"
wave5_entities=$(ctl entities 24 minecraft:enderman)
echo "  wave-5 enderman entities: $(echo "$wave5_entities" | jq -c '.entities')"
# Track the flaming enderman by its id: an enderman teleports up to 32 blocks
# away, so a max-health read over a 24-block census can silently lose it (it
# read 540 = the plain max). The id read over 64 blocks follows the same
# entity; a missing id still fails the assertion.
flaming_id=$(echo "$wave5_entities" | jq -r '.entities | max_by(.health) | .id')
flaming_health_before=$(echo "$wave5_entities" | jq -r --argjson id "$flaming_id" '.entities[] | select(.id == $id) | .health * 10 | round')
ctl wait 100
flaming_health_after=$(ctl entities 64 minecraft:enderman | jq -r --argjson id "$flaming_id" '[.entities[] | select(.id == $id) | .health * 10 | round][0] // "gone"')
echo "  flaming health before/after 100 burning ticks: $flaming_health_before -> $flaming_health_after (fire_resistance holds it at 648)"
[ "$flaming_health_after" = "648" ] \
    || fail "the flaming enderman (id $flaming_id) reads health x10 $flaming_health_after after 100 burning ticks, expected 648 unchanged (fire_resistance from its mob_effect modifier)"

echo "== basic/enderman wave 5 completion: experience 500 on pickup, then 100-roll completion loot =="
ctl command "kill @e[type=minecraft:experience_orb]" >/dev/null
ctl wait 10
stray_orbs=$(ctl entities 64 minecraft:experience_orb | jq -r '.entities | length')
echo "  stray orbs after the clear: $stray_orbs"
[ "$stray_orbs" -eq 0 ] || fail "stray experience orbs survived the clear ($stray_orbs)"
xp_before_e=$(xp_total)
echo "  total experience before wave-5 kill: $xp_before_e"
[ -n "$xp_before_e" ] || fail "xp query gave no balance before the kill"
pearls_before_completion=$(pearl_total)
ctl command "kill @e[type=minecraft:enderman]" >/dev/null || fail "cannot kill enderman wave 5"
run_cmd "tp @s 5.5 100 -5.5"
ctl wait 120
orb_reply=$(ctl entities 64 minecraft:experience_orb)
orb_count=$(echo "$orb_reply" | jq -r '.entities | length')
orb_values=$(echo "$orb_reply" | jq -c '[.entities[].value] | sort')
xp_at_census_e=$(xp_total)
echo "  experience orbs after completion: count $orb_count, values $orb_values"
echo "  total experience at census: $xp_before_e -> $xp_at_census_e"
echo "$orb_values" | jq -e 'index(307) and index(149) and index(37)' >/dev/null \
    || fail "the 500 award split tiers 307/149/37 are not all on the floor (values $orb_values)"
echo "  award split present: 307+149+37+7 = 500"
for round in 1 2 3 4; do
    orb_now=$(ctl entities 64 minecraft:experience_orb)
    orb_n=$(echo "$orb_now" | jq -r '.entities | length')
    echo "  collection round $round: $orb_n orbs on the floor"
    [ "$orb_n" -eq 0 ] && break
    echo "$orb_now" | jq -r '.entities[] | "\(.pos[0]) \(.pos[1]) \(.pos[2])"' \
        | while read -r ox oy oz; do
            ctl command "tp @s $ox $oy $oz" >/dev/null 2>&1 || true
            ctl wait 15 >/dev/null
        done
    run_cmd "tp @s -6.5 100 -6.5"
    ctl wait 30
done
orb_left=$(ctl entities 64 minecraft:experience_orb | jq -r '.entities | length')
echo "  orbs left after collection: $orb_left"
[ "$orb_left" -eq 0 ] || fail "$orb_left experience orbs remained after collection"
xp_after_e=$(xp_total)
echo "  total experience after pickup: $xp_before_e -> $xp_after_e"
[ -n "$xp_after_e" ] || fail "xp query gave no balance after pickup"
xp_delta_e=$((xp_after_e - xp_before_e))
temp_xp_e=$((xp_delta_e - 500))
echo "  experience delta on pickup: $xp_delta_e = 500 award (split tiers above) + $temp_xp_e completion-temp death xp (100 temps)"
[ "$temp_xp_e" -ge 300 ] && [ "$temp_xp_e" -le 700 ] \
    || fail "temp death xp component was $temp_xp_e, expected ~500 (100 enderman temps) on top of the exact 500 award, with no orbs left"
pearls_after_completion=$pearls_before_completion
for _ in $(seq 1 40); do
    ctl wait 5 >/dev/null
    pearls_after_completion=$(pearl_total)
    [ "$pearls_after_completion" -gt "$pearls_before_completion" ] && break
done
echo "  ender pearls after completion entity_loot (100 rolls): $pearls_before_completion -> $pearls_after_completion"
[ "$pearls_after_completion" -gt "$pearls_before_completion" ] || fail "completion paid no ender pearls from its 100 entity_loot rolls"
ctl wait 100
enders_done=$(mobs minecraft:enderman)
echo "  endermen 100 ticks after completion: $enders_done (gate complete, nothing new spawns)"
[ "$enders_done" -eq 0 ] || fail "the completed enderman gate left $enders_done endermen standing"
echo "== overworldian_nights: craft its pearl from the jar recipe at the crafting table =="
ctl command "clear @s" >/dev/null
ctl wait 4
run_cmd "tp @s 5.5 100 -5.5"
ctl wait 10
ctl interact 6 100 -6 >/dev/null || fail "the crafting table click failed"
ctl wait 10
[ "$(ctl state | jq -r '.screen // ""')" = "inventory" ] \
    || fail "no crafting screen opened for overworldian (screen=$(ctl state | jq -r '.screen // ""'))"
ctl command "give @s minecraft:glowstone_dust 2" >/dev/null
ctl command "give @s minecraft:spider_eye 1" >/dev/null
ctl command "give @s minecraft:gunpowder 2" >/dev/null
ctl command "give @s minecraft:ender_eye 1" >/dev/null
ctl command "give @s minecraft:bone 2" >/dev/null
ctl command "give @s minecraft:rotten_flesh 1" >/dev/null
ctl wait 4
echo "  ingredients given: glowstone_dust $(count_of minecraft:glowstone_dust), spider_eye $(count_of minecraft:spider_eye), gunpowder $(count_of minecraft:gunpowder), ender_eye $(count_of minecraft:ender_eye), bone $(count_of minecraft:bone), rotten_flesh $(count_of minecraft:rotten_flesh), gate_pearl $(count_of gateways:gate_pearl)"
[ "$(count_of minecraft:glowstone_dust)" -eq 2 ] || fail "glowstone dust did not land"
[ "$(count_of minecraft:spider_eye)" -eq 1 ] || fail "the spider eye did not land"
[ "$(count_of minecraft:gunpowder)" -eq 2 ] || fail "gunpowder did not land"
[ "$(count_of minecraft:ender_eye)" -eq 1 ] || fail "the ender eye did not land"
[ "$(count_of minecraft:bone)" -eq 2 ] || fail "bones did not land"
[ "$(count_of minecraft:rotten_flesh)" -eq 1 ] || fail "rotten flesh did not land"
pearls_before_nights=$(count_of gateways:gate_pearl)
# The jar pattern DED/GAG/BFB in screen grid slots 100-108, result 200.
put_one minecraft:glowstone_dust 100
put_one minecraft:spider_eye 101
put_one minecraft:glowstone_dust 102
put_one minecraft:gunpowder 103
put_one minecraft:ender_eye 104
put_one minecraft:gunpowder 105
put_one minecraft:bone 106
put_one minecraft:rotten_flesh 107
put_one minecraft:bone 108
ctl wait 10
result_slot=$(ctl screen | jq -c '[.slots[] | select(.slot == 200)][0]')
echo "  crafting result slot 200: $result_slot"
echo "$result_slot" | jq -e '.item == "gateways:gate_pearl"' >/dev/null \
    || fail "the overworldian recipe produced no gate pearl: $result_slot"
echo "$result_slot" | jq -e '.components | contains("gateways:overworldian_nights")' >/dev/null \
    || fail "the crafted pearl does not name overworldian_nights: $result_slot"
ctl click-slot 200 shift >/dev/null || fail "cannot take the crafted nights pearl"
ctl wait 5
ctl close >/dev/null 2>&1 || true
ctl wait 5
echo "  after crafting: glowstone_dust $(count_of minecraft:glowstone_dust), spider_eye $(count_of minecraft:spider_eye), gunpowder $(count_of minecraft:gunpowder), ender_eye $(count_of minecraft:ender_eye), bone $(count_of minecraft:bone), rotten_flesh $(count_of minecraft:rotten_flesh), gate_pearl $(count_of gateways:gate_pearl) (was $pearls_before_nights)"
[ "$(count_of minecraft:glowstone_dust)" -eq 0 ] || fail "glowstone dust was not all consumed"
[ "$(count_of minecraft:spider_eye)" -eq 0 ] || fail "the spider eye was not consumed"
[ "$(count_of minecraft:gunpowder)" -eq 0 ] || fail "gunpowder was not all consumed"
[ "$(count_of minecraft:ender_eye)" -eq 0 ] || fail "the ender eye was not consumed"
[ "$(count_of minecraft:bone)" -eq 0 ] || fail "bones were not all consumed"
[ "$(count_of minecraft:rotten_flesh)" -eq 0 ] || fail "rotten flesh was not consumed"
[ "$(count_of gateways:gate_pearl)" -eq $((pearls_before_nights + 1)) ] || fail "the crafted nights pearl did not land"

echo "== overworldian_nights: open by command; waves spawn the jar's mixed counts =="
run_cmd "tp @s -6.5 100 -6.5"
ctl wait 5
floor_items() { ctl entities 24 minecraft:item | jq '[.entities[].item.count] | add // 0'; }
floor_census() { ctl entities 24 minecraft:item | jq -c '[.entities[] | .item.item] | group_by(.) | map({(.[0]): length}) | add // {}'; }
kill_wave_mobs() {
    local kind
    for kind in zombie skeleton spider creeper witch; do
        ctl command "kill @e[type=minecraft:$kind]" >/dev/null
    done
}
wait_wave_total() { # expected total across the five kinds
    local total=0 z s sp c w i
    for i in $(seq 1 80); do
        ctl wait 5 >/dev/null
        z=$(mobs minecraft:zombie); s=$(mobs minecraft:skeleton)
        sp=$(mobs minecraft:spider); c=$(mobs minecraft:creeper); w=$(mobs minecraft:witch)
        total=$((z + s + sp + c + w))
        [ "$total" -eq "$1" ] && break
    done
    echo "$z $s $sp $c $w $total"
}
nights_open_tick=$(ctl state | jq -r '.ticks')
nights_open_reply=$(ctl chat "/gateways open -6.5 100 -6.5 gateways:overworldian_nights" 2>&1 | tr -d '\n')
echo "  /gateways open overworldian_nights -> $nights_open_reply"
case "$nights_open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "/gateways open overworldian_nights was refused: $nights_open_reply" ;;
esac
elapsed_n1=$(( $(ctl state | jq -r '.ticks') - nights_open_tick ))
[ "$elapsed_n1" -lt 75 ] && ctl wait $((75 - elapsed_n1)) >/dev/null
early_n1=$(mobs minecraft:zombie)
elapsed_n1=$(( $(ctl state | jq -r '.ticks') - nights_open_tick ))
echo "  zombies $elapsed_n1 ticks into wave 1 setup: $early_n1 (setup is 100)"
[ "$early_n1" -eq 0 ] || fail "overworldian wave 1 spawned zombies before its 100-tick setup elapsed"
read -r nz ns nsp nc nw ntot <<< "$(wait_wave_total 10)"
echo "  wave 1 census zombie:$nz skeleton:$ns spider:$nsp creeper:$nc witch:$nw total:$ntot (jar declares 5/3/1/1/0)"
# No SELFTEST inversion here anymore — this slice's inverted leg is the
# hellish_fortress wave-1 count below (overworldian's own inversion was proven
# in the overworldian_nights slice's selftest runs).
[ "$nz" -eq 5 ] && [ "$ns" -eq 3 ] && [ "$nsp" -eq 1 ] && [ "$nc" -eq 1 ] && [ "$nw" -eq 0 ] \
    || fail "overworldian wave 1 census was z$nz s$ns sp$nsp c$nc w$nw, expected 5/3/1/1/0"
items_before_n1=$(floor_items)
nights_kill_tick=$(ctl state | jq -r '.ticks')
kill_wave_mobs
items_after_n1=$items_before_n1
for _ in $(seq 1 30); do
    ctl wait 5 >/dev/null
    items_after_n1=$(floor_items)
    [ "$items_after_n1" -gt "$items_before_n1" ] && break
done
echo "  floor items after wave 1 entity_loot (z10/s10/sp5/c5 rolls): $items_before_n1 -> $items_after_n1; census $(floor_census)"
[ "$items_after_n1" -gt "$items_before_n1" ] || fail "wave 1 paid no loot items from its entity_loot rolls"

elapsed_n2=$(( $(ctl state | jq -r '.ticks') - nights_kill_tick ))
[ "$elapsed_n2" -lt 375 ] && ctl wait $((375 - elapsed_n2)) >/dev/null
early_n2=$(mobs minecraft:zombie)
elapsed_n2=$(( $(ctl state | jq -r '.ticks') - nights_kill_tick ))
echo "  zombies $elapsed_n2 ticks into wave 2 setup: $early_n2 (setup is 400)"
[ "$early_n2" -eq 0 ] || fail "overworldian wave 2 spawned zombies before its 400-tick setup elapsed"
read -r nz ns nsp nc nw ntot <<< "$(wait_wave_total 19)"
echo "  wave 2 census zombie:$nz skeleton:$ns spider:$nsp creeper:$nc witch:$nw total:$ntot (jar declares 8/5/3/2/1)"
[ "$nz" -eq 8 ] && [ "$ns" -eq 5 ] && [ "$nsp" -eq 3 ] && [ "$nc" -eq 2 ] && [ "$nw" -eq 1 ] \
    || fail "overworldian wave 2 census was z$nz s$ns sp$nsp c$nc w$nw, expected 8/5/3/2/1"
items_before_n2=$(floor_items)
nights_kill_tick=$(ctl state | jq -r '.ticks')
kill_wave_mobs
items_after_n2=$items_before_n2
for _ in $(seq 1 30); do
    ctl wait 5 >/dev/null
    items_after_n2=$(floor_items)
    [ "$items_after_n2" -gt "$items_before_n2" ] && break
done
echo "  floor items after wave 2 entity_loot (15/15/10/10/10 rolls): $items_before_n2 -> $items_after_n2; census $(floor_census)"
[ "$items_after_n2" -gt "$items_before_n2" ] || fail "wave 2 paid no loot items from its entity_loot rolls"

elapsed_n3=$(( $(ctl state | jq -r '.ticks') - nights_kill_tick ))
[ "$elapsed_n3" -lt 375 ] && ctl wait $((375 - elapsed_n3)) >/dev/null
early_n3=$(mobs minecraft:zombie)
elapsed_n3=$(( $(ctl state | jq -r '.ticks') - nights_kill_tick ))
echo "  zombies $elapsed_n3 ticks into wave 3 setup: $early_n3 (setup is 400)"
[ "$early_n3" -eq 0 ] || fail "overworldian wave 3 spawned zombies before its 400-tick setup elapsed"
read -r nz ns nsp nc nw ntot <<< "$(wait_wave_total 19)"
echo "  wave 3 census zombie:$nz skeleton:$ns spider:$nsp creeper:$nc witch:$nw total:$ntot (jar declares 8/5/3/2/1)"
[ "$nz" -eq 8 ] && [ "$ns" -eq 5 ] && [ "$nsp" -eq 3 ] && [ "$nc" -eq 2 ] && [ "$nw" -eq 1 ] \
    || fail "overworldian wave 3 census was z$nz s$ns sp$nsp c$nc w$nw, expected 8/5/3/2/1"
items_before_n3=$(floor_items)
nights_kill_tick=$(ctl state | jq -r '.ticks')
kill_wave_mobs
items_after_n3=$items_before_n3
for _ in $(seq 1 30); do
    ctl wait 5 >/dev/null
    items_after_n3=$(floor_items)
    [ "$items_after_n3" -gt "$items_before_n3" ] && break
done
echo "  floor items after wave 3 entity_loot (15/15/15/15/25 rolls): $items_before_n3 -> $items_after_n3; census $(floor_census)"
[ "$items_after_n3" -gt "$items_before_n3" ] || fail "wave 3 paid no loot items from its entity_loot rolls"

elapsed_n4=$(( $(ctl state | jq -r '.ticks') - nights_kill_tick ))
[ "$elapsed_n4" -lt 375 ] && ctl wait $((375 - elapsed_n4)) >/dev/null
early_n4=$(mobs minecraft:zombie)
elapsed_n4=$(( $(ctl state | jq -r '.ticks') - nights_kill_tick ))
echo "  zombies $elapsed_n4 ticks into wave 4 setup: $early_n4 (setup is 400)"
[ "$early_n4" -eq 0 ] || fail "overworldian wave 4 spawned zombies before its 400-tick setup elapsed"
read -r nz ns nsp nc nw ntot <<< "$(wait_wave_total 11)"
echo "  wave 4 census zombie:$nz skeleton:$ns spider:$nsp creeper:$nc witch:$nw total:$ntot (jar declares 5/3/0/2/1)"
[ "$nz" -eq 5 ] && [ "$ns" -eq 3 ] && [ "$nsp" -eq 0 ] && [ "$nc" -eq 2 ] && [ "$nw" -eq 1 ] \
    || fail "overworldian wave 4 census was z$nz s$ns sp$nsp c$nc w$nw, expected 5/3/0/2/1"
items_before_n4=$(floor_items)
# Kill wave 4 except its witch: her death loot (30 rolls) would land in the
# same ticks as the completion table and contaminate its window (measured:
# the completion delta read 139 -> 98 as old piles despawned). She dies alone in the
# completion window below, after the floor is cleared.
for kind in zombie skeleton creeper; do
    ctl command "kill @e[type=minecraft:$kind]" >/dev/null
done
items_after_n4=$items_before_n4
for _ in $(seq 1 30); do
    ctl wait 5 >/dev/null
    items_after_n4=$(floor_items)
    [ "$items_after_n4" -gt "$items_before_n4" ] && break
done
echo "  floor items after wave 4 entity_loot except the witch (20/20/20 rolls): $items_before_n4 -> $items_after_n4; census $(floor_census)"
[ "$items_after_n4" -gt "$items_before_n4" ] || fail "wave 4 paid no loot items from its entity_loot rolls"
ctl command "kill @e[type=minecraft:item]" >/dev/null
ctl wait 10
echo "  floor cleared before completion; the witch dies alone in the completion window"

echo "== overworldian_nights completion: simple_dungeon loot table (10 rolls) =="
items_before_completion=$(floor_items)
# Step off the gate: completion drops land at its feet and the standing
# player picks them up before the census (measured: window read 0 -> 10
# with only redstone/stick left on the floor).
run_cmd "tp @s 5.5 100 -6.5"
ctl wait 5
ctl command "kill @e[type=minecraft:witch]" >/dev/null
ctl wait 60
items_after_completion=$items_before_completion
for _ in $(seq 1 30); do
    ctl wait 5 >/dev/null
    items_after_completion=$(floor_items)
    [ "$items_after_completion" -gt "$items_before_completion" ] && break
done
echo "  floor items after completion loot_table (10 rolls): $items_before_completion -> $items_after_completion; census $(floor_census)"
[ "$items_after_completion" -gt "$items_before_completion" ] || fail "completion paid no items from its 10 simple_dungeon rolls"
# The witch's own loot shares this window; the completion table's signature
# items prove the table itself rolled. Gunpowder counts here: she is the
# only other source in this window and her table has none (the creeper,
# whose table does, died in the earlier window and the floor was cleared).
completion_signature=$(ctl entities 24 minecraft:item | jq -c '[.entities[].item.item] | map(select(. == "minecraft:gunpowder" or . == "minecraft:bucket" or . == "minecraft:bread" or . == "minecraft:wheat" or . == "minecraft:coal" or . == "minecraft:book" or . == "minecraft:leather" or . == "minecraft:name_tag" or . == "minecraft:beetroot_seeds" or . == "minecraft:melon_seeds" or . == "minecraft:pumpkin_seeds" or . == "minecraft:gold_ingot" or . == "minecraft:golden_apple" or . == "minecraft:enchanted_golden_apple" or (. | endswith("_horse_armor")) or (. | startswith("minecraft:music_disc_")))) | unique')
echo "  completion signature items in window: $completion_signature"
[ "$completion_signature" != "[]" ] || fail "no simple_dungeon signature item in the completion window (witch loot alone cannot explain the window)"
ctl wait 100
read -r dz ds dsp dc dw dtot <<< "$(wait_wave_total 0)"
echo "  mobs 100 ticks after completion: zombie:$dz skeleton:$ds spider:$dsp creeper:$dc witch:$dw total:$dtot (gate complete)"
[ "$dtot" -eq 0 ] || fail "the completed nights gate left $dtot mobs standing"

echo "== hellish_fortress: craft its pearl from the jar recipe at the crafting table =="
ctl command "clear @s" >/dev/null
ctl wait 4
run_cmd "tp @s 5.5 100 -5.5"
ctl wait 10
ctl interact 6 100 -6 >/dev/null || fail "the crafting table click failed"
ctl wait 10
[ "$(ctl state | jq -r '.screen // ""')" = "inventory" ] \
    || fail "no crafting screen opened for hellish (screen=$(ctl state | jq -r '.screen // ""'))"
ctl command "give @s minecraft:rotten_flesh 2" >/dev/null
ctl command "give @s minecraft:wither_skeleton_skull 1" >/dev/null
ctl command "give @s minecraft:gold_block 2" >/dev/null
ctl command "give @s minecraft:ender_eye 1" >/dev/null
ctl command "give @s minecraft:blaze_rod 3" >/dev/null
ctl wait 4
echo "  ingredients given: rotten_flesh $(count_of minecraft:rotten_flesh), wither_skeleton_skull $(count_of minecraft:wither_skeleton_skull), gold_block $(count_of minecraft:gold_block), ender_eye $(count_of minecraft:ender_eye), blaze_rod $(count_of minecraft:blaze_rod), gate_pearl $(count_of gateways:gate_pearl)"
[ "$(count_of minecraft:rotten_flesh)" -eq 2 ] || fail "rotten flesh did not land"
[ "$(count_of minecraft:wither_skeleton_skull)" -eq 1 ] || fail "the wither skull did not land"
[ "$(count_of minecraft:gold_block)" -eq 2 ] || fail "gold blocks did not land"
[ "$(count_of minecraft:ender_eye)" -eq 1 ] || fail "the ender eye did not land"
[ "$(count_of minecraft:blaze_rod)" -eq 3 ] || fail "blaze rods did not land"
pearls_before_hellish=$(count_of gateways:gate_pearl)
# The jar pattern DED/GAG/BBB in screen grid slots 100-108, result 200.
put_one minecraft:rotten_flesh 100
put_one minecraft:wither_skeleton_skull 101
put_one minecraft:rotten_flesh 102
put_one minecraft:gold_block 103
put_one minecraft:ender_eye 104
put_one minecraft:gold_block 105
put_one minecraft:blaze_rod 106
put_one minecraft:blaze_rod 107
put_one minecraft:blaze_rod 108
ctl wait 10
result_slot=$(ctl screen | jq -c '[.slots[] | select(.slot == 200)][0]')
echo "  crafting result slot 200: $result_slot"
echo "$result_slot" | jq -e '.item == "gateways:gate_pearl"' >/dev/null \
    || fail "the hellish recipe produced no gate pearl: $result_slot"
echo "$result_slot" | jq -e '.components | contains("gateways:hellish_fortress")' >/dev/null \
    || fail "the crafted pearl does not name hellish_fortress: $result_slot"
ctl click-slot 200 shift >/dev/null || fail "cannot take the crafted hellish pearl"
ctl wait 5
ctl close >/dev/null 2>&1 || true
ctl wait 5
echo "  after crafting: rotten_flesh $(count_of minecraft:rotten_flesh), wither_skeleton_skull $(count_of minecraft:wither_skeleton_skull), gold_block $(count_of minecraft:gold_block), ender_eye $(count_of minecraft:ender_eye), blaze_rod $(count_of minecraft:blaze_rod), gate_pearl $(count_of gateways:gate_pearl) (was $pearls_before_hellish)"
[ "$(count_of minecraft:rotten_flesh)" -eq 0 ] || fail "rotten flesh was not all consumed"
[ "$(count_of minecraft:wither_skeleton_skull)" -eq 0 ] || fail "the wither skull was not consumed"
[ "$(count_of minecraft:gold_block)" -eq 0 ] || fail "gold blocks were not all consumed"
[ "$(count_of minecraft:ender_eye)" -eq 0 ] || fail "the ender eye was not consumed"
[ "$(count_of minecraft:blaze_rod)" -eq 0 ] || fail "blaze rods were not all consumed"
[ "$(count_of gateways:gate_pearl)" -eq $((pearls_before_hellish + 1)) ] || fail "the crafted hellish pearl did not land"

echo "== hellish_fortress: open by command; waves spawn the jar's mixed counts =="
run_cmd "tp @s -6.5 100 -6.5"
ctl wait 5
kill_hellish_mobs() {
    local kind
    for kind in zombified_piglin wither_skeleton blaze piglin_brute; do
        ctl command "kill @e[type=minecraft:$kind]" >/dev/null
    done
}
wait_hellish_total() { # expected total across the four kinds
    local zp=0 ws=0 b=0 pb=0 total=0 i
    for i in $(seq 1 80); do
        ctl wait 5 >/dev/null
        zp=$(mobs minecraft:zombified_piglin); ws=$(mobs minecraft:wither_skeleton)
        b=$(mobs minecraft:blaze); pb=$(mobs minecraft:piglin_brute)
        total=$((zp + ws + b + pb))
        [ "$total" -eq "$1" ] && break
    done
    echo "$zp $ws $b $pb $total"
}
hellish_healths() { # kind -> sorted healths x10
    ctl entities 24 "minecraft:$1" | jq -c '[.entities[].health] | map((.*10) | round) | sort'
}
hellish_open_tick=$(ctl state | jq -r '.ticks')
hellish_open_reply=$(ctl chat "/gateways open -6.5 100 -6.5 gateways:hellish_fortress" 2>&1 | tr -d '\n')
echo "  /gateways open hellish_fortress -> $hellish_open_reply"
case "$hellish_open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "/gateways open hellish_fortress was refused: $hellish_open_reply" ;;
esac
elapsed_h1=$(( $(ctl state | jq -r '.ticks') - hellish_open_tick ))
[ "$elapsed_h1" -lt 75 ] && ctl wait $((75 - elapsed_h1)) >/dev/null
early_h1=$(mobs minecraft:zombified_piglin)
elapsed_h1=$(( $(ctl state | jq -r '.ticks') - hellish_open_tick ))
echo "  zombified piglins $elapsed_h1 ticks into wave 1 setup: $early_h1 (setup is 100)"
[ "$early_h1" -eq 0 ] || fail "hellish wave 1 spawned piglins before its 100-tick setup elapsed"
read -r hzp hws hb hpb htot <<< "$(wait_hellish_total 8)"
echo "  wave 1 census piglin:$hzp wither_skeleton:$hws blaze:$hb brute:$hpb total:$htot (jar declares 5/3/0/0); healths(x10) piglin $(hellish_healths zombified_piglin) ws $(hellish_healths wither_skeleton)"
# No SELFTEST inversion here anymore — this slice's inverted leg is the
# endless/blaze wave-1 count (below), the first SELFTEST failure this run hits.
[ "$hzp" -eq 5 ] && [ "$hws" -eq 3 ] && [ "$hb" -eq 0 ] && [ "$hpb" -eq 0 ] \
    || fail "hellish wave 1 census was zp$hzp ws$hws b$hb pb$hpb, expected 5/3/0/0"
[ "$(hellish_healths zombified_piglin)" = "[200,200,200,200,200]" ] \
    || fail "hellish wave 1 piglin healths were $(hellish_healths zombified_piglin), expected [200x5]"
items_before_h1=$(floor_items)
hellish_kill_tick=$(ctl state | jq -r '.ticks')
kill_hellish_mobs
items_after_h1=$items_before_h1
for _ in $(seq 1 30); do
    ctl wait 5 >/dev/null
    items_after_h1=$(floor_items)
    [ "$items_after_h1" -gt "$items_before_h1" ] && break
done
echo "  floor items after wave 1 entity_loot (piglin10/ws10 rolls): $items_before_h1 -> $items_after_h1; census $(floor_census)"
[ "$items_after_h1" -gt "$items_before_h1" ] || fail "hellish wave 1 paid no loot items from its entity_loot rolls"

elapsed_h2=$(( $(ctl state | jq -r '.ticks') - hellish_kill_tick ))
[ "$elapsed_h2" -lt 175 ] && ctl wait $((175 - elapsed_h2)) >/dev/null
early_h2=$(mobs minecraft:zombified_piglin)
elapsed_h2=$(( $(ctl state | jq -r '.ticks') - hellish_kill_tick ))
echo "  zombified piglins $elapsed_h2 ticks into wave 2 setup: $early_h2 (setup is 200)"
[ "$early_h2" -eq 0 ] || fail "hellish wave 2 spawned piglins before its 200-tick setup elapsed"
read -r hzp hws hb hpb htot <<< "$(wait_hellish_total 16)"
echo "  wave 2 census piglin:$hzp wither_skeleton:$hws blaze:$hb brute:$hpb total:$htot (jar declares 8/5/3/0); healths(x10) piglin $(hellish_healths zombified_piglin)"
[ "$hzp" -eq 8 ] && [ "$hws" -eq 5 ] && [ "$hb" -eq 3 ] && [ "$hpb" -eq 0 ] \
    || fail "hellish wave 2 census was zp$hzp ws$hws b$hb pb$hpb, expected 8/5/3/0"
items_before_h2=$(floor_items)
hellish_kill_tick=$(ctl state | jq -r '.ticks')
kill_hellish_mobs
items_after_h2=$items_before_h2
for _ in $(seq 1 30); do
    ctl wait 5 >/dev/null
    items_after_h2=$(floor_items)
    [ "$items_after_h2" -gt "$items_before_h2" ] && break
done
echo "  floor items after wave 2 entity_loot (15/15/10 rolls): $items_before_h2 -> $items_after_h2; census $(floor_census)"
[ "$items_after_h2" -gt "$items_before_h2" ] || fail "hellish wave 2 paid no loot items from its entity_loot rolls"

elapsed_h3=$(( $(ctl state | jq -r '.ticks') - hellish_kill_tick ))
[ "$elapsed_h3" -lt 375 ] && ctl wait $((375 - elapsed_h3)) >/dev/null
early_h3=$(mobs minecraft:zombified_piglin)
elapsed_h3=$(( $(ctl state | jq -r '.ticks') - hellish_kill_tick ))
echo "  zombified piglins $elapsed_h3 ticks into wave 3 setup: $early_h3 (setup is 400)"
[ "$early_h3" -eq 0 ] || fail "hellish wave 3 spawned piglins before its 400-tick setup elapsed"
read -r hzp hws hb hpb htot <<< "$(wait_hellish_total 19)"
echo "  wave 3 census piglin:$hzp wither_skeleton:$hws blaze:$hb brute:$hpb total:$htot (jar declares 8/8/3/0); healths(x10) ws $(hellish_healths wither_skeleton)"
[ "$hzp" -eq 8 ] && [ "$hws" -eq 8 ] && [ "$hb" -eq 3 ] && [ "$hpb" -eq 0 ] \
    || fail "hellish wave 3 census was zp$hzp ws$hws b$hb pb$hpb, expected 8/8/3/0"
items_before_h3=$(floor_items)
hellish_kill_tick=$(ctl state | jq -r '.ticks')
kill_hellish_mobs
items_after_h3=$items_before_h3
for _ in $(seq 1 30); do
    ctl wait 5 >/dev/null
    items_after_h3=$(floor_items)
    [ "$items_after_h3" -gt "$items_before_h3" ] && break
done
echo "  floor items after wave 3 entity_loot (15/30/15 rolls): $items_before_h3 -> $items_after_h3; census $(floor_census)"
[ "$items_after_h3" -gt "$items_before_h3" ] || fail "hellish wave 3 paid no loot items from its entity_loot rolls"

elapsed_h4=$(( $(ctl state | jq -r '.ticks') - hellish_kill_tick ))
[ "$elapsed_h4" -lt 375 ] && ctl wait $((375 - elapsed_h4)) >/dev/null
early_h4=$(mobs minecraft:zombified_piglin)
elapsed_h4=$(( $(ctl state | jq -r '.ticks') - hellish_kill_tick ))
echo "  zombified piglins $elapsed_h4 ticks into wave 4 setup: $early_h4 (setup is 400)"
[ "$early_h4" -eq 0 ] || fail "hellish wave 4 spawned piglins before its 400-tick setup elapsed"
read -r hzp hws hb hpb htot <<< "$(wait_hellish_total 9)"
echo "  wave 4 census piglin:$hzp wither_skeleton:$hws blaze:$hb brute:$hpb total:$htot (jar declares 0/5/3/1)"
[ "$hzp" -eq 0 ] && [ "$hws" -eq 5 ] && [ "$hb" -eq 3 ] && [ "$hpb" -eq 1 ] \
    || fail "hellish wave 4 census was zp$hzp ws$hws b$hb pb$hpb, expected 0/5/3/1"
# Freeze the wave before reading healths: the brute and the wither skeletons
# are mutually hostile and trade hits within ticks of spawning (measured
# brute 982 and ws 182 x10 unfrozen). NoAI holds them still for the readback;
# they still die to /kill below.
for kind in piglin_brute wither_skeleton blaze; do
    ctl command "execute as @e[type=minecraft:$kind] run data merge entity @s {NoAI:1b}" >/dev/null
done
ctl wait 5
echo "  wave 4 healths(x10) brute $(hellish_healths piglin_brute) ws $(hellish_healths wither_skeleton) blaze $(hellish_healths blaze)"
[ "$(hellish_healths piglin_brute)" = "[1000]" ] \
    || fail "hellish wave 4 brute healths were $(hellish_healths piglin_brute), expected [1000] ((50+30)x1.25)"
# Majority-exact for the skeletons: the rangers carry their jar bows now, so
# one may trade hits with the brute before the NoAI freeze lands (measured
# [164,250,250,250,250]). Four at exactly 250 are the x1.25 wave-modifier
# proof, and none may exceed 250 (a damaged outlier is combat, not a modifier).
ws_healths=$(hellish_healths wither_skeleton)
ws_250=$(echo "$ws_healths" | jq '[.[] | select(. == 250)] | length')
ws_max=$(echo "$ws_healths" | jq '.[-1] // 0')
[ "$ws_250" -ge 4 ] && [ "$ws_max" -le 250 ] \
    || fail "hellish wave 4 ws healths were $ws_healths, expected at least four at exactly 250 (x1.25) and none above 250"
[ "$(hellish_healths blaze)" = "[250,250,250]" ] \
    || fail "hellish wave 4 blaze healths were $(hellish_healths blaze), expected [250,250,250]"
# Gear sets (Placebo GearSet.apply): the slot gets its item, and when the jar
# declares a drop_chance, Mob.setDropChance stores it. Every jar entry declares
# 0, so a Withered Ranger's chainmail and bow can never drop; the pin keeps
# that in the top-level `drop_chances` compound (the legacy
# HandDropChances/ArmorDropChances keys are stripped on load). Every wave-4
# wither skeleton is a ranger, and the brute is unique.
ranger_equipment=$(ctl command "data get entity @e[type=minecraft:wither_skeleton,limit=1] equipment" 2>&1 | tr -d '\n' || true)
ranger_drop=$(ctl command "data get entity @e[type=minecraft:wither_skeleton,limit=1] drop_chances" 2>&1 | tr -d '\n' || true)
brute_equipment=$(ctl command "data get entity @e[type=minecraft:piglin_brute,limit=1] equipment" 2>&1 | tr -d '\n' || true)
brute_drop=$(ctl command "data get entity @e[type=minecraft:piglin_brute,limit=1] drop_chances" 2>&1 | tr -d '\n' || true)
echo "  wave-4 ranger equipment -> $ranger_equipment"
echo "  wave-4 ranger drop_chances -> $ranger_drop"
echo "  wave-4 brute equipment -> $brute_equipment"
echo "  wave-4 brute drop_chances -> $brute_drop"
printf '%s' "$ranger_equipment" | grep -q 'minecraft:chainmail_helmet' \
    || fail "the withered ranger wears no chainmail helmet (the gear set was not applied): $ranger_equipment"
printf '%s' "$ranger_equipment" | grep -q 'minecraft:bow' \
    || fail "the withered ranger holds no bow: $ranger_equipment"
ranger_main_drop=$(printf '%s' "$ranger_drop" | grep -o 'mainhand: [0-9.]*f' | head -1 | grep -o '[0-9.]*' || true)
echo "  ranger mainhand drop chance: ${ranger_main_drop:-<absent>} (the jar declares 0: the gear never drops)"
[ "${ranger_main_drop:-}" = "0.0" ] \
    || fail "the ranger's mainhand drop chance is ${ranger_main_drop:-<absent>}, expected 0.0 (the jar's gear never drops)"
brute_main_drop=$(printf '%s' "$brute_drop" | grep -o 'mainhand: [0-9.]*f' | head -1 | grep -o '[0-9.]*' || true)
echo "  brute mainhand drop chance: ${brute_main_drop:-<absent>} (the jar declares 0)"
[ "${brute_main_drop:-}" = "0.0" ] \
    || fail "the brute's mainhand drop chance is ${brute_main_drop:-<absent>}, expected 0.0"
# Differential: a vanilla wither skeleton given one equipment entry keeps the
# 0.085 default chance, which the save omits - its reply carries no drop entry.
run_cmd "summon minecraft:wither_skeleton 4.5 100 2.5 {Tags:[\"gear_control\"],NoAI:1b,equipment:{mainhand:{id:\"minecraft:bow\",count:1}}}"
ctl wait 2
control_equipment=$(ctl command "data get entity @e[type=minecraft:wither_skeleton,tag=gear_control,limit=1] equipment" 2>&1 | tr -d '\n' || true)
control_drop=$(ctl command "data get entity @e[type=minecraft:wither_skeleton,tag=gear_control,limit=1] drop_chances" 2>&1 | tr -d '\n' || true)
echo "  vanilla control equipment -> $control_equipment"
echo "  vanilla control drop_chances -> $control_drop"
printf '%s' "$control_equipment" | grep -q 'minecraft:bow' \
    || fail "the vanilla control did not receive its equipment: $control_equipment"
if printf '%s' "$control_drop" | grep -q 'mainhand:'; then
    fail "the vanilla control stored a drop chance (the default must be omitted): $control_drop"
fi
ctl command "kill @e[type=minecraft:wither_skeleton,tag=gear_control]" >/dev/null
ctl wait 2
items_before_h4=$(floor_items)
# Kill wave 4 except the brute: his death loot (20 rolls) would land in the
# same ticks as the completion table and contaminate its window. He dies alone in the
# completion window below, after the floor is cleared.
for kind in wither_skeleton blaze; do
    ctl command "kill @e[type=minecraft:$kind]" >/dev/null
done
items_after_h4=$items_before_h4
for _ in $(seq 1 30); do
    ctl wait 5 >/dev/null
    items_after_h4=$(floor_items)
    [ "$items_after_h4" -gt "$items_before_h4" ] && break
done
echo "  floor items after wave 4 entity_loot except the brute (ws40/blaze40 rolls): $items_before_h4 -> $items_after_h4; census $(floor_census)"
[ "$items_after_h4" -gt "$items_before_h4" ] || fail "hellish wave 4 paid no loot items from its entity_loot rolls"
ctl command "kill @e[type=minecraft:item]" >/dev/null
ctl wait 10
echo "  floor cleared before completion; the brute dies alone in the completion window (his loot shares it; the spawner is completion-only)"

echo "== hellish_fortress completion: nether_bridge loot table (10 rolls) + tagged spawner =="
items_before_completion=$(floor_items)
# Plug any hole under the gate: a completion drop that scatters over a hole
# falls into the void and despawns before the pickup leg (measured in a
# SELFTEST run: the spawner was seen falling at y=83 and gone by pickup).
run_cmd "execute in minecraft:the_end run fill -12 99 -12 -1 99 -1 minecraft:stone"
run_cmd "tp @s 5.5 100 -6.5"
ctl wait 5
ctl command "kill @e[type=minecraft:piglin_brute]" >/dev/null
ctl wait 60
items_after_completion=$items_before_completion
for _ in $(seq 1 30); do
    ctl wait 5 >/dev/null
    items_after_completion=$(floor_items)
    [ "$items_after_completion" -gt "$items_before_completion" ] && break
done
echo "  floor items after completion (nether_bridge x10 + spawner): $items_before_completion -> $items_after_completion; census $(floor_census)"
[ "$items_after_completion" -gt "$items_before_completion" ] || fail "hellish completion paid no items"
spawner_entries=$(ctl entities 24 minecraft:item | jq -c '[.entities[] | select(.item.item == "minecraft:spawner")]')
echo "  spawner entries on floor: $spawner_entries"
echo "$spawner_entries" | jq -e 'length >= 1' >/dev/null \
    || fail "hellish completion paid no spawner stack: $spawner_entries"
spawner_pos_early=$(echo "$spawner_entries" | jq -r '.[0] | "\(.pos[0] | floor) \(.pos[1] | floor) \(.pos[2] | floor)"')
echo "  spawner captured at: $spawner_pos_early"
ctl wait 100
read -r hzp hws hb hpb htot <<< "$(wait_hellish_total 0)"
echo "  mobs 100 ticks after completion: piglin:$hzp ws:$hws blaze:$hb brute:$hpb total:$htot (gate complete)"
[ "$htot" -eq 0 ] || fail "the completed hellish gate left $htot mobs standing"

echo "== hellish spawner leg: place the completion spawner; it must spawn a wither skeleton =="
# The floor entry above shows the custom_name component; the block_entity_data
# SpawnData patch rides the same apply_components call but is not shown by
# ctl. Placing the spawner and watching what it spawns is the parsed proof.
ctl command "clear @s" >/dev/null
ctl wait 5
spawner_pos=$(ctl entities 24 minecraft:item | jq -r '([.entities[] | select(.item.item == "minecraft:spawner")] | first) as $s | if $s then "\($s.pos[0] | floor) \($s.pos[1] | floor) \($s.pos[2] | floor)" else empty end')
[ -n "$spawner_pos" ] || spawner_pos=$spawner_pos_early
echo "  spawner at floor pos: $spawner_pos"
read -r spx spy spz <<< "$spawner_pos"
run_cmd "tp @s $spx $spy $spz"
ctl wait 10
echo "  spawners in inventory after pickup: $(count_of minecraft:spawner)"
[ "$(count_of minecraft:spawner)" -ge 1 ] || fail "the completion spawner could not be picked up"
# A sealed dark pocket under the arena floor: wither skeletons may only
# spawn in darkness (the pin's spawner path applies the species' light rule;
# measured: no spawn at surface light 15, run 49662833711).
run_cmd "execute in minecraft:the_end run fill -4 97 -7 -2 99 -5 minecraft:air"
run_cmd "execute in minecraft:the_end run fill -4 96 -7 -2 96 -5 minecraft:stone"
run_cmd "tp @s -3.5 97 -6.5"
ctl wait 5
ctl place -3 97 -6 --item minecraft:spawner >/dev/null || fail "cannot place the completion spawner"
placed=$(ctl block -3 97 -6 | jq -r '.block // .type // ""')
echo "  placed block at -3 97 -6: $placed"
run_cmd "gamerule spawn_monsters true"
run_cmd "gamerule spawn_mobs true"
spawned_ws=0
for _ in $(seq 1 140); do
    ctl wait 5 >/dev/null
    spawned_ws=$(mobs minecraft:wither_skeleton)
    [ "$spawned_ws" -ge 1 ] && break
done
echo "  wither skeletons spawned by the placed spawner: $spawned_ws (pigs: $(mobs minecraft:pig), zombies: $(mobs minecraft:zombie))"
[ "$spawned_ws" -ge 1 ] || fail "the placed completion spawner spawned no wither skeleton in 700 ticks (its SpawnData tag did not survive)"
run_cmd "gamerule spawn_monsters false"
run_cmd "gamerule spawn_mobs false"
ctl command "kill @e[type=minecraft:wither_skeleton]" >/dev/null

echo "== endless/blaze: craft a basic/blaze pearl, then the endless pearl bound to it =="
# The jar recipe (NNN/#A#/BBB): N emeralds, # blaze rods, A a gate pearl whose
# gateway component is gateways:basic/blaze, B magma cream. Craft that pearl
# first (the blaze recipe), take it, then fill the endless pattern around it.
ctl command "clear @s" >/dev/null
ctl wait 4
run_cmd "tp @s 5.5 100 -5.5"
ctl wait 10
ctl interact 6 100 -6 >/dev/null || fail "the crafting table click failed"
ctl wait 10
[ "$(ctl state | jq -r '.screen // ""')" = "inventory" ] \
    || fail "no crafting screen opened for endless (screen=$(ctl state | jq -r '.screen // ""'))"
ctl command "give @s minecraft:blaze_rod 7" >/dev/null
ctl command "give @s minecraft:ender_pearl 1" >/dev/null
ctl command "give @s minecraft:nether_bricks 3" >/dev/null
ctl wait 4
put_one minecraft:blaze_rod 100
put_one minecraft:blaze_rod 101
put_one minecraft:blaze_rod 102
put_one minecraft:blaze_rod 103
put_one minecraft:ender_pearl 104
put_one minecraft:blaze_rod 105
put_one minecraft:nether_bricks 106
put_one minecraft:nether_bricks 107
put_one minecraft:nether_bricks 108
ctl wait 10
result_slot=$(ctl screen | jq -c '[.slots[] | select(.slot == 200)][0]')
echo "  blaze-pearl crafting result slot 200: $result_slot"
echo "$result_slot" | jq -e '.components | contains("gateways:basic/blaze")' >/dev/null \
    || fail "the blaze pearl for the endless recipe does not name basic/blaze: $result_slot"
ctl click-slot 200 shift >/dev/null || fail "cannot take the crafted blaze pearl"
ctl wait 5
[ "$(count_of gateways:gate_pearl)" -eq 1 ] || fail "the crafted blaze pearl did not land"
ctl command "give @s minecraft:emerald 3" >/dev/null
ctl command "give @s minecraft:magma_cream 3" >/dev/null
ctl wait 4
put_one minecraft:emerald 100
put_one minecraft:emerald 101
put_one minecraft:emerald 102
put_one minecraft:blaze_rod 103
put_one gateways:gate_pearl 104
put_one minecraft:blaze_rod 105
put_one minecraft:magma_cream 106
put_one minecraft:magma_cream 107
put_one minecraft:magma_cream 108
ctl wait 10
result_slot=$(ctl screen | jq -c '[.slots[] | select(.slot == 200)][0]')
echo "  endless crafting result slot 200: $result_slot"
echo "$result_slot" | jq -e '.item == "gateways:gate_pearl"' >/dev/null \
    || fail "the endless recipe produced no gate pearl: $result_slot"
echo "$result_slot" | jq -e '.components | contains("gateways:endless/blaze")' >/dev/null \
    || fail "the crafted pearl does not name endless/blaze: $result_slot"
ctl click-slot 200 shift >/dev/null || fail "cannot take the crafted endless pearl"
ctl wait 5
ctl close >/dev/null 2>&1 || true
ctl wait 5
echo "  after endless crafting: emerald $(count_of minecraft:emerald), blaze_rod $(count_of minecraft:blaze_rod), magma_cream $(count_of minecraft:magma_cream), gate_pearl $(count_of gateways:gate_pearl)"
[ "$(count_of minecraft:emerald)" -eq 0 ] || fail "emeralds were not all consumed"
[ "$(count_of minecraft:blaze_rod)" -eq 0 ] || fail "blaze rods were not all consumed"
[ "$(count_of minecraft:magma_cream)" -eq 0 ] || fail "magma cream was not all consumed"
# The blaze-bound pearl was consumed as the centre ingredient and the endless
# pearl took its place: still exactly one pearl.
[ "$(count_of gateways:gate_pearl)" -eq 1 ] || fail "the endless pearl did not land (or the blaze pearl was not consumed)"

echo "== endless/blaze: open by command; generated waves stack every third wave =="
run_cmd "tp @s -6.5 100 -6.5"
ctl wait 5
ctl command "kill @e[type=minecraft:blaze]" >/dev/null
ctl wait 5
wait_blazes() { # expected blaze count; echoes observed
    local n=0 i
    for i in $(seq 1 100); do
        ctl wait 5 >/dev/null
        n=$(mobs minecraft:blaze)
        [ "$n" -eq "$1" ] && break
    done
    echo "$n"
}
blaze_healths() { ctl entities 24 "minecraft:blaze" | jq -c '[.entities[].health] | map((.*10) | round) | sort'; }
endless_box="x=-9,y=100,z=-9,dx=6,dy=10,dz=6"
endless_status() { # the endless plate's status line for the gate at -6.5 -6.5
    ctl command "data get entity @e[type=minecraft:text_display,tag=gateways_name_plate_status,limit=1,$endless_box]" 2>&1 | tr -d '\n'
}
active_modifiers() { # parse `Modifiers Active: N` from a status-line reply
    printf '%s' "$1" | sed -n 's/.*Modifiers Active: \([0-9]*\).*/\1/p'
}
endless_open_tick=$(ctl state | jq -r '.ticks')
endless_open_reply=$(ctl chat "/gateways open -6.5 100 -6.5 gateways:endless/blaze" 2>&1 | tr -d '\n')
echo "  /gateways open endless/blaze -> $endless_open_reply"
case "$endless_open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "/gateways open endless/blaze was refused: $endless_open_reply" ;;
esac
elapsed_e1=$(( $(ctl state | jq -r '.ticks') - endless_open_tick ))
[ "$elapsed_e1" -lt 75 ] && ctl wait $((75 - elapsed_e1)) >/dev/null
early_e1=$(mobs minecraft:blaze)
elapsed_e1=$(( $(ctl state | jq -r '.ticks') - endless_open_tick ))
echo "  blazes $elapsed_e1 ticks into wave 1 setup: $early_e1 (setup is 100)"
[ "$early_e1" -eq 0 ] || fail "endless wave 1 spawned blazes before its 100-tick setup elapsed"
e1=$(wait_blazes 3)
echo "  wave 1 census blazes:$e1 (jar base wave declares 3); healths(x10) $(blaze_healths)"
# No SELFTEST inversion here: this slice's inverted leg is the failure witch
# count at the end of the run (the endless inversion proved itself in its own
# slice and is retired).
[ "$e1" -eq 3 ] || fail "endless wave 1 spawned $e1 blazes, expected 3"
[ "$(blaze_healths)" = "[200,200,200]" ] \
    || fail "endless wave 1 blaze healths were $(blaze_healths), expected [200,200,200]"
# The status line names the active endless modifiers (upstream's
# endless.bot(enemies, maxEnemies, modifiers)): none applied at wave 1.
status_e1=$(endless_status)
mods_e1=$(active_modifiers "$status_e1")
echo "  the endless status at wave 1 -> $status_e1"
[ "$mods_e1" = 0 ] || fail "the endless status at wave 1 read '$mods_e1' modifier applications, expected 0"
endless_kill_tick=$(ctl state | jq -r '.ticks')
ctl command "kill @e[type=minecraft:blaze]" >/dev/null
ctl wait 20
echo "== endless/blaze wave 2 (still the plain base wave: 3) =="
e2=$(wait_blazes 3)
echo "  wave 2 census blazes:$e2 (jar declares 3; first stacking is wave 3)"
[ "$e2" -eq 3 ] || fail "endless wave 2 spawned $e2 blazes, expected 3"
endless_kill_tick=$(ctl state | jq -r '.ticks')
items_before_e3=$(floor_items)
ctl command "kill @e[type=minecraft:blaze]" >/dev/null
ctl wait 10
elapsed_e3=$(( $(ctl state | jq -r '.ticks') - endless_kill_tick ))
[ "$elapsed_e3" -lt 65 ] && ctl wait $((65 - elapsed_e3)) >/dev/null
early_e3=$(mobs minecraft:blaze)
echo "  blazes $elapsed_e3 ticks into wave 3 setup: $early_e3 (setup is 90 = 100-10)"
[ "$early_e3" -eq 0 ] || fail "endless wave 3 spawned blazes before its 90-tick setup elapsed"
echo "== endless/blaze wave 3 (first stacking: 6 blazes, 20 loot rolls) =="
e3=$(wait_blazes 6)
echo "  wave 3 census blazes:$e3 (jar declares 3 base + 3 from the every-3 modifier)"
[ "$e3" -eq 6 ] || fail "endless wave 3 spawned $e3 blazes, expected 6"
# Wave 3 is the every-3 modifier's first application: the status counts it.
status_e3=$(endless_status)
mods_e3=$(active_modifiers "$status_e3")
echo "  the endless status at wave 3 -> $status_e3 (the first modifier application)"
[ "$mods_e3" = 1 ] || fail "the endless status at wave 3 read '$mods_e3' modifier applications, expected 1"
# No SELFTEST inversion here anymore: the live one is the endless pearl's
# tooltip height at the tooltip leg; this count's inversion proved itself in the 0.2.20
# evidence.
ctl command "kill @e[type=minecraft:blaze]" >/dev/null
items_after_e3=$items_before_e3
for _ in $(seq 1 30); do
    ctl wait 5 >/dev/null
    items_after_e3=$(floor_items)
    [ "$items_after_e3" -gt "$items_before_e3" ] && break
done
echo "  floor items after wave 3 entity_loot (20 rolls): $items_before_e3 -> $items_after_e3; census $(floor_census)"
[ "$items_after_e3" -gt "$items_before_e3" ] || fail "endless wave 3 paid no loot items from its 20 entity_loot rolls"
echo "== endless/blaze waves 4-5 (6 blazes; wave 5 carries the first +0.15 health) =="
e4=$(wait_blazes 6)
echo "  wave 4 census blazes:$e4 (jar declares 6)"
[ "$e4" -eq 6 ] || fail "endless wave 4 spawned $e4 blazes, expected 6"
ctl command "kill @e[type=minecraft:blaze]" >/dev/null
ctl wait 20
e5=$(wait_blazes 6)
echo "  wave 5 census blazes:$e5 (jar declares 6); healths(x10) $(blaze_healths)"
[ "$e5" -eq 6 ] || fail "endless wave 5 spawned $e5 blazes, expected 6"
[ "$(blaze_healths)" = "[230,230,230,230,230,230]" ] \
    || fail "endless wave 5 blaze healths were $(blaze_healths), expected [230x6] (20 x 1.15, the first every-5 health application)"
echo "== endless/blaze wave 6 (second stacking: 9 blazes — the gate does not complete) =="
ctl command "kill @e[type=minecraft:blaze]" >/dev/null
ctl wait 20
e6=$(wait_blazes 9)
echo "  wave 6 census blazes:$e6 (jar declares 3 base + 2x3 stacked); healths(x10) $(blaze_healths)"
[ "$e6" -eq 9 ] || fail "endless wave 6 spawned $e6 blazes, expected 9"
[ "$(blaze_healths)" = "[230,230,230,230,230,230,230,230,230]" ] \
    || fail "endless wave 6 blaze healths were $(blaze_healths), expected [230x9] (health applications still 1 at wave 6)"
ctl command "kill @e[type=minecraft:blaze]" >/dev/null
ctl wait 10

ctl quit >/dev/null 2>&1 || true
sleep 6
rm -f "$SOCK"
launch "GatewaysFresh" "$GAME"
run_cmd "gamerule spawn_monsters false"
run_cmd "gamerule spawn_mobs false"
run_cmd "kill @e[type=!minecraft:player]"
ctl wait 10
ctl command "clear @s" >/dev/null
ctl wait 250
fresh_zombies=$(mobs minecraft:zombie)
fresh_hay=$(hay_total)
echo "  fresh world after 250 ticks: zombies $fresh_zombies, hay $fresh_hay"
[ "$fresh_zombies" -eq 0 ] || fail "a fresh world spawned $fresh_zombies zombies (a gateway leaked into it)"
[ "$fresh_hay" -eq 0 ] || fail "a fresh world holds $fresh_hay hay blocks"

echo "== failures: a timed-out hellish_fortress gate explodes and summons two blazes =="
run_cmd "fill -6 95 -6 6 99 6 minecraft:stone"
run_cmd "fill -6 100 -6 6 112 6 minecraft:air"
run_cmd "tp @s 0.5 100 0.5"
ctl wait 10
ctl command "kill @e[type=!minecraft:player]" >/dev/null
ctl wait 5
run_cmd "setblock 0 100 -4 minecraft:dirt"
run_cmd "setblock 0 101 -4 minecraft:dirt"
run_cmd "setblock 12 100 0 minecraft:dirt"
ctl wait 4
[ "$(ctl block 0 100 -4 | jq -r '.state // "unknown"')" = "minecraft:dirt" ] \
    || fail "the explosion witness block did not place: $(ctl block 0 100 -4)"
echo "  box contents before the open: $(ctl blocks -3 100 -3 3 106 3 | jq -c '.')"
hellish_open_reply=$(ctl chat "/gateways open 0.5 100 0.5 gateways:hellish_fortress" 2>&1 | tr -d '\n')
echo "  /gateways open hellish_fortress -> $hellish_open_reply"
case "$hellish_open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "/gateways open hellish_fortress was refused: $hellish_open_reply" ;;
esac
# Wave 1: setup 100 + max 600 ticks, plus margin.
ctl wait 760
hellish_fail_line=$(ctl messages 40 | jq -r '.chat[]?' | grep -m1 -E "Wave Timer Expired|imploded" || true)
echo "  hellish failure line: $hellish_fail_line"
[ -n "$hellish_fail_line" ] || fail "the timed-out hellish gate said nothing: $(ctl messages 40 | jq -c '.chat')"
hellish_blazes=$(mobs minecraft:blaze)
echo "  blazes summoned by the failure: $hellish_blazes (the jar declares 2)"
[ "$hellish_blazes" -eq 2 ] || fail "the hellish failure summoned $hellish_blazes blazes, expected 2"
witness_after=$(ctl block 0 100 -4 | jq -r '.state // "unknown"')
echo "  the explosion witness after the failure: $witness_after"
# Destroyed is the assertion: the blast's own fire (fire=true) may take the
# block's place, so air or fire both prove the dirt is gone.
case "$witness_after" in
    minecraft:air* | minecraft:fire*) ;;
    *) fail "the explosion did not destroy the witness block: $witness_after" ;;
esac
[ "$(ctl block 12 100 0 | jq -r '.state // "unknown"')" = "minecraft:dirt" ] \
    || fail "the explosion destroyed the out-of-range control block"

echo "== failures: a timed-out overworldian_nights gate blinds the player and summons two witches =="
run_cmd "fill -6 95 -6 6 99 6 minecraft:stone"
run_cmd "fill -6 100 -6 6 112 6 minecraft:air"
run_cmd "tp @s 0.5 100 0.5"
ctl wait 5
ctl command "kill @e[type=minecraft:witch]" >/dev/null
overworldian_open_reply=$(ctl chat "/gateways open 0.5 100 0.5 gateways:overworldian_nights" 2>&1 | tr -d '\n')
echo "  /gateways open overworldian_nights -> $overworldian_open_reply"
case "$overworldian_open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "/gateways open overworldian_nights was refused: $overworldian_open_reply" ;;
esac
# Wave 1: setup 100 + max 1000 ticks, plus margin (the 400-tick blindness is
# applied at failure, so it is still active when read).
ctl wait 1160
overworldian_fail_line=$(ctl messages 40 | jq -r '.chat[]?' | grep -m1 -E "Wave Timer Expired|imploded" || true)
echo "  overworldian failure line: $overworldian_fail_line"
[ -n "$overworldian_fail_line" ] || fail "the timed-out overworldian gate said nothing: $(ctl messages 40 | jq -c '.chat')"
witches=$(mobs minecraft:witch)
echo "  witches summoned by the failure: $witches (the jar declares 2)"
effects_reply=$(ctl effects)
echo "  effects after the failure: $effects_reply"
printf '%s' "$effects_reply" | grep -q blindness \
    || fail "the blindness failure did not apply: $effects_reply"
# No SELFTEST inversion here: the live one is the endless pearl's tooltip
# height at the tooltip leg.
[ "$witches" -eq 2 ] || fail "the overworldian failure summoned $witches witches, expected 2"

echo "== the lightning bolt on failure: a timed-out gate is struck =="
# Upstream's onFailure strikes a real bolt on the gateway (spawnLightningOn(this,
# false)) and a visual-only one on every remaining wave mob it discards. The
# real bolt places fire at the gate cell when a player is near (the pin's
# bolt_fire needs ServerLevel.canSpreadFireAround and difficulty >= normal), so
# the ignited cell is the witness read back here. basic/slime is used because it
# declares no failure list and none of its mobs place fire.
run_cmd "fill -6 95 -6 6 99 6 minecraft:stone"
run_cmd "fill -6 100 -6 6 112 6 minecraft:air"
run_cmd "tp @s 0.5 100 0.5"
# The bolt only places fire at difficulty normal or harder (the pin's
# `bolt_fire`), and this leg runs in the fresh world.
run_cmd "difficulty normal"
ctl wait 5
ctl command "kill @e[type=!minecraft:player]" >/dev/null
ctl wait 5
bolt_open_reply=$(ctl chat "/gateways open 0.5 100 0.5 gateways:basic/slime" 2>&1 | tr -d '\n')
echo "  /gateways open basic/slime -> $bolt_open_reply"
case "$bolt_open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "/gateways open basic/slime was refused: $bolt_open_reply" ;;
esac
# Wave 1: its setup plus its max time (the wave timer is the failure). The chat
# history still holds the earlier legs' failure lines, so the wait is
# deterministic from the open tick instead of matching the line: 100 setup +
# 800 max, plus a margin.
bolt_open_tick=$(ctl state | jq -r '.ticks')
bolt_open_reply=$(ctl chat "/gateways open 0.5 100 0.5 gateways:basic/slime" 2>&1 | tr -d '\n')
echo "  /gateways open basic/slime -> $bolt_open_reply"
case "$bolt_open_reply" in
    *"Unknown"* | *"Incorrect argument"* | *"permission"*) fail "/gateways open basic/slime was refused: $bolt_open_reply" ;;
esac
elapsed_bolt=$(( $(ctl state | jq -r '.ticks') - bolt_open_tick ))
[ "$elapsed_bolt" -lt 920 ] && ctl wait $((920 - elapsed_bolt)) >/dev/null
# The bolt places fire at the gate cell on its first tick (a player is near and
# the difficulty is normal); poll a short window so the read lands right after
# the strike, not minutes later.
bolt_cell=""
for _ in $(seq 1 30); do
    ctl wait 5 >/dev/null
    bolt_cell=$(ctl block 0 100 0 | jq -r '.state // "unknown"')
    case "$bolt_cell" in
        minecraft:fire*) break ;;
    esac
done
bolt_fail_line=$(ctl messages 40 | jq -r '.chat[]?' | grep -E "Wave Timer Expired|imploded" | tail -1 || true)
echo "  failure line: $bolt_fail_line"
[ -n "$bolt_fail_line" ] || fail "the timed-out gate said nothing: $(ctl messages 40 | jq -c '.chat')"
echo "  the gate cell after the failure: $bolt_cell (the bolt's fire is the witness)"
case "$bolt_cell" in
    minecraft:fire*) ;;
    *) fail "the failure bolt left no fire at the gate: $bolt_cell" ;;
esac

echo "== the pearl's tooltip: the gateway name, its wave count and its base wave =="
# `ctl screen`/`ui` carry no tooltip text (measured at 7ec3f5b: screen_value
# replies buttons and slots only, and ui_command has no tooltip node), so the
# exact line text is pinned by the runtime unit tests (pearl_tooltip_*) and this
# leg parses the tooltip box the frame draws. Its height is exact: 8 px for one
# text line, 10 per further line, plus the box's 8 px frame (tooltip_geometry +
# tooltip_box in the pin's stations.rs) - so a height difference IS a line count.
# The world is frozen (`/tick freeze`) while the frames are taken: the animated
# background otherwise changes more pixels than the tooltip and the largest
# changed region stops being the box (measured: a 146 px blob over a 1-line box).
SHOT_SUFFIX=""
[ "$SELFTEST" = 0 ] || SHOT_SUFFIX="-selftest"
ENDLESS_PEARL='gateways:gate_pearl[minecraft:custom_data={gateway:"gateways:endless/blaze"}]'
EMERALD_PEARL='gateways:gate_pearl[minecraft:custom_data={gateway:"gateways:emerald_grove"}]'
ctl command "clear @s" >/dev/null
ctl command "give @s gateways:gate_pearl 1" >/dev/null
ctl command "give @s $ENDLESS_PEARL 1" >/dev/null
ctl command "give @s $EMERALD_PEARL 1" >/dev/null
ctl wait 3
ctl open-inventory >/dev/null
ctl wait 5
UI=$(ctl ui)
GW=$(jq -r '.gui_size[0] | floor' <<<"$UI")
GH=$(jq -r '.gui_size[1] | floor' <<<"$UI")
[ -n "$GW" ] && [ "$GW" != "null" ] || fail "no GUI size for the tooltip leg: $UI"
echo "  ui gui_size: ${GW}x${GH}"
slot_containing() {
    jq -r --arg c "$1" '[.widgets[] | select(.kind == "slot" and ((.stack.components // "") | contains($c)))] | first | .id // empty' <<<"$UI"
}
slot_unbound() {
    jq -r '[.widgets[] | select(.kind == "slot" and .stack.item == "gateways:gate_pearl" and (((.stack.components // "") | contains("gateway")) | not))] | first | .id // empty' <<<"$UI"
}
slot_empty() {
    jq -r '[.widgets[] | select(.kind == "slot" and (.stack.item? == null))] | last | .id // empty' <<<"$UI"
}
ENDLESS_SLOT=$(slot_containing "gateways:endless/blaze")
EMERALD_SLOT=$(slot_containing "gateways:emerald_grove")
PLAIN_SLOT=$(slot_unbound)
EMPTY_SLOT=$(slot_empty)
echo "  slots: endless=$ENDLESS_SLOT emerald=$EMERALD_SLOT unbound=$PLAIN_SLOT empty=$EMPTY_SLOT"
for s in "$ENDLESS_SLOT" "$EMERALD_SLOT" "$PLAIN_SLOT" "$EMPTY_SLOT"; do
    [ -n "$s" ] || fail "a tooltip slot was not found (slots: $(jq -c '[.widgets[] | select(.kind == "slot") | {id, item: .stack.item}]' <<<"$UI"))"
done
slot_rect() {
    jq -r --arg id "$1" '.widgets[] | select(.id == $id) | .bounds | @csv' <<<"$UI" | tr -d '"'
}
park() { # park SLOT_ID -> centre the cursor on the slot; no wait (the world may be frozen)
    local rect cx cy
    rect=$(slot_rect "$1")
    cx=$(awk -F, '{printf "%d", $1 + $3 / 2}' <<<"$rect")
    cy=$(awk -F, '{printf "%d", $2 + $4 / 2}' <<<"$rect")
    ctl scroll-at "$cx" "$cy" 0 >/dev/null || fail "hover of $1 at $cx,$cy failed"
}
shot() { # shot NAME -> prints the path
    local path="$SHOT_DIR/pearl-tooltip-$1$SHOT_SUFFIX.png"
    ctl screenshot "$path" >/dev/null || fail "tooltip screenshot $1 failed"
    echo "$path"
}
tooltip_box() { # tooltip_box BASE SHOT -> WxH of the drawn tooltip in GUI px
    python3 - "$1" "$2" "$GW" <<'PY'
import sys
from collections import deque

from PIL import Image

base = Image.open(sys.argv[1]).convert("RGB")
shot = Image.open(sys.argv[2]).convert("RGB")
gui_w = int(sys.argv[3])
scale = shot.width / gui_w
bp, sp = base.load(), shot.load()
w, h = shot.size
changed = bytearray(w * h)
for y in range(h):
    for x in range(w):
        if sp[x, y] != bp[x, y]:
            changed[y * w + x] = 1
# The tooltip is the largest connected changed region: the slot highlight is
# tiny, and anything else that moved is a separate island.
best = (0, 0, 0, 0)
seen = bytearray(w * h)
for start in range(w * h):
    if not changed[start] or seen[start]:
        continue
    seen[start] = 1
    queue = deque([start])
    x0 = x1 = start % w
    y0 = y1 = start // w
    while queue:
        at = queue.popleft()
        x, y = at % w, at // w
        x0, x1, y0, y1 = min(x0, x), max(x1, x), min(y0, y), max(y1, y)
        for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1), (x - 1, y - 1), (x + 1, y - 1), (x - 1, y + 1), (x + 1, y + 1)):
            if 0 <= nx < w and 0 <= ny < h and changed[ny * w + nx] and not seen[ny * w + nx]:
                seen[ny * w + nx] = 1
                queue.append(ny * w + nx)
    if (x1 - x0 + 1) * (y1 - y0 + 1) > (best[1] - best[0] + 1) * (best[3] - best[2] + 1):
        best = (x0, x1, y0, y1)
print(f"{round((best[1] - best[0] + 1) / scale)}x{round((best[3] - best[2] + 1) / scale)}")
PY
}

mkdir -p "$SHOT_DIR"
park "$EMPTY_SLOT"
ctl wait 5
# Freeze the world BEFORE the base frame: every later frame then differs from
# it only in the tooltip (and the tiny slot highlight), never in the animated
# background. The chat keeps fading for a few seconds after the freeze message
# (client-side), and the frame in flight at the command may still be the
# pre-freeze one, so settle, flush one frame, and then prove the world is
# static before trusting any box.
ctl command "tick freeze" >/dev/null || fail "tick freeze refused"
sleep 12
shot base-flush >/dev/null
BASE_SHOT=$(shot base)
STILL=$(tooltip_box "$BASE_SHOT" "$(shot base-check)")
echo "  frozen-world check between two frames: $STILL (0x0 means nothing moves)"
[ "$STILL" = "0x0" ] || fail "the world still changes after tick freeze ($STILL): the tooltip box would not be the largest region"
# One tooltip per state, all diffed against the same empty-slot base, so each
# printed number is that tooltip's drawn height. The unit tests pin the exact
# text and the line counts: unbound 0 added lines, endless default 7 and with
# shift 14, emerald grove default 8 and with shift 12.
height() { local box; box=$1; echo "${box#*x}"; }
park "$PLAIN_SLOT"
PLAIN_H=$(height "$(tooltip_box "$BASE_SHOT" "$(shot plain)")")
park "$ENDLESS_SLOT"
ENDLESS_H=$(height "$(tooltip_box "$BASE_SHOT" "$(shot endless)")")
park "$EMERALD_SLOT"
EMERALD_H=$(height "$(tooltip_box "$BASE_SHOT" "$(shot emerald)")")
# The shift shots follow a park on a DIFFERENT slot each time, so the cursor
# really moves and the tooltip is rebuilt with the modifier held.
ctl key shift down >/dev/null
park "$PLAIN_SLOT"
PLAIN_SHIFT_H=$(height "$(tooltip_box "$BASE_SHOT" "$(shot plain-shift)")")
park "$ENDLESS_SLOT"
ENDLESS_SHIFT_H=$(height "$(tooltip_box "$BASE_SHOT" "$(shot endless-shift)")")
park "$EMERALD_SLOT"
EMERALD_SHIFT_H=$(height "$(tooltip_box "$BASE_SHOT" "$(shot emerald-shift)")")
ctl key shift up >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2
ctl close >/dev/null 2>&1 || true
echo "  tooltip heights (GUI px): unbound $PLAIN_H (shift $PLAIN_SHIFT_H), endless/blaze $ENDLESS_H (shift $ENDLESS_SHIFT_H), emerald grove $EMERALD_H (shift $EMERALD_SHIFT_H)"
# Shift alone adds no line to the unbound pearl (0 tooltip lines).
[ "$PLAIN_SHIFT_H" = "$PLAIN_H" ] || fail "the unbound pearl's tooltip changed height with shift: $PLAIN_H -> $PLAIN_SHIFT_H"
# The Part is what adds lines: a bound pearl is several lines taller than the
# unbound one even before shift (the endless default adds 7, emerald 8).
[ $((ENDLESS_H - PLAIN_H)) -ge 50 ] || fail "the endless/blaze pearl's tooltip is only $((ENDLESS_H - PLAIN_H))px taller than the unbound one: the Part added no lines"
# Shift expands exactly the unit-tested 7 endless lines, 4 emerald lines: the
# same item on both sides, so the engine's own lines cancel.
ENDLESS_DELTA=$((ENDLESS_SHIFT_H - ENDLESS_H))
EMERALD_DELTA=$((EMERALD_SHIFT_H - EMERALD_H))
[ "$ENDLESS_DELTA" = 70 ] || fail "the endless/blaze shift expansion is ${ENDLESS_DELTA}px, expected 70 (7 lines)"
[ "$EMERALD_DELTA" = 40 ] || fail "the emerald grove shift expansion is ${EMERALD_DELTA}px, expected 40 (4 lines)"

echo "== the pearl's size-driven model: the gateway's Size selects the texture =="
# Upstream `client/GatewaySizeProperty` answers the gateway's size name and the
# item definition selects gate_pearl(_med|_large) by it; an unbound pearl answers
# "large" (its definition's fallback is the large model too). `ctl ui` carries no
# model field (measured at 7ec3f5b: slot widgets carry only their stack's id and
# components), so the selected model is parsed from the drawn slot pixels: the
# same model draws the same item mask, two different models cannot (the mask is
# tint-independent, so the gateway-colour tint below cannot mask a model change).
SMALL_PEARL='gateways:gate_pearl[minecraft:custom_data={gateway:"gateways:basic/blaze"}]'
LARGE_PEARL='gateways:gate_pearl[minecraft:custom_data={gateway:"gateways:hellish_fortress"}]'
ctl command "give @s $SMALL_PEARL 1" >/dev/null
ctl command "give @s $LARGE_PEARL 1" >/dev/null
ctl wait 3
ctl open-inventory >/dev/null
ctl wait 5
UI=$(ctl ui)
GW=$(jq -r '.gui_size[0] | floor' <<<"$UI")
[ -n "$GW" ] && [ "$GW" != "null" ] || fail "no GUI size for the model leg: $UI"
MODEL_UNBOUND=$(slot_unbound)
MODEL_SMALL=$(slot_containing "gateways:basic/blaze")
MODEL_MEDIUM=$(slot_containing "gateways:emerald_grove")
MODEL_MEDIUM2=$(slot_containing "gateways:endless/blaze")
MODEL_LARGE=$(slot_containing "gateways:hellish_fortress")
MODEL_EMPTY=$(slot_empty)
echo "  model slots: unbound=$MODEL_UNBOUND small=$MODEL_SMALL medium=$MODEL_MEDIUM medium2=$MODEL_MEDIUM2 large=$MODEL_LARGE"
for s in "$MODEL_UNBOUND" "$MODEL_SMALL" "$MODEL_MEDIUM" "$MODEL_MEDIUM2" "$MODEL_LARGE" "$MODEL_EMPTY"; do
    [ -n "$s" ] || fail "a model slot was not found (slots: $(jq -c '[.widgets[] | select(.kind == "slot") | {id, item: .stack.item}]' <<<"$UI"))"
done
MODEL_SHOT="$SHOT_DIR/pearl-models$SHOT_SUFFIX.png"
mkdir -p "$SHOT_DIR"
park "$MODEL_EMPTY"
ctl wait 3
ctl screenshot "$MODEL_SHOT" >/dev/null || fail "model screenshot failed"
slot_diff() { # slot_diff RECT_A RECT_B -> differing pixels of the two drawn slots' item masks
    python3 - "$MODEL_SHOT" "$GW" "$1" "$2" <<'PY'
import sys
from collections import Counter

from PIL import Image

shot = Image.open(sys.argv[1]).convert("RGB")
scale = shot.width / int(sys.argv[2])


def crop(rect):
    x, y, w, h = (float(v) for v in rect.split(","))
    return shot.crop(
        (
            round(x * scale),
            round(y * scale),
            round((x + w) * scale),
            round((y + h) * scale),
        )
    )


def mask(img):
    # The item's shape, independent of its tint: every pixel that is not the
    # slot's own background (its most common colour, which the item covers
    # less than half of). Two draws of one model share it; two models cannot.
    bg = Counter(img.getdata()).most_common(1)[0][0]
    w, h = img.size
    px = img.load()
    return {(x, y) for y in range(h) for x in range(w) if px[x, y] != bg}


print(len(mask(crop(sys.argv[3])) ^ mask(crop(sys.argv[4]))))
PY
}
UNBOUND_LARGE=$(slot_diff "$(slot_rect "$MODEL_UNBOUND")" "$(slot_rect "$MODEL_LARGE")")
MEDIUM_MEDIUM2=$(slot_diff "$(slot_rect "$MODEL_MEDIUM")" "$(slot_rect "$MODEL_MEDIUM2")")
SMALL_MEDIUM=$(slot_diff "$(slot_rect "$MODEL_SMALL")" "$(slot_rect "$MODEL_MEDIUM")")
SMALL_LARGE=$(slot_diff "$(slot_rect "$MODEL_SMALL")" "$(slot_rect "$MODEL_LARGE")")
MEDIUM_LARGE=$(slot_diff "$(slot_rect "$MODEL_MEDIUM")" "$(slot_rect "$MODEL_LARGE")")
ctl close >/dev/null 2>&1 || true
echo "  model mask diffs: unbound-large $UNBOUND_LARGE, medium-medium2 $MEDIUM_MEDIUM2, small-medium $SMALL_MEDIUM, small-large $SMALL_LARGE, medium-large $MEDIUM_LARGE"
# The unbound pearl draws the large model (upstream answers "large", fallback large).
[ "$UNBOUND_LARGE" -eq 0 ] || fail "the unbound pearl does not draw the large model: $UNBOUND_LARGE px differ"
# The selection is by Size, not by gateway: two Medium gateways draw the same model.
[ "$MEDIUM_MEDIUM2" -eq 0 ] || fail "two Medium gateways draw different models: $MEDIUM_MEDIUM2 px differ"
# Three sizes, three models: any pair that matches is a model that never changed.
[ "$SMALL_MEDIUM" -gt 0 ] || fail "the Small and Medium pearls draw the same model"
[ "$SMALL_LARGE" -gt 0 ] || fail "the Small and Large pearls draw the same model"
[ "$MEDIUM_LARGE" -gt 0 ] || fail "the Medium and Large pearls draw the same model"

echo "== the pearl's gateway-colour tint: the gateway's colour multiplies the model =="
# Upstream `GatewayColorTintSource.calculate` answers `0xFF000000 | gateway
# colour` for a bound pearl and `0xFFAAAAFF` for an unbound one; it is
# registered as `gateways:gateway_color` (`GatewaysClient`) and every model
# node's `tints` names it. `ctl ui` carries no tint field (measured at 7ec3f5b,
# as for the model), so the drawn slot pixels are parsed: two pearls of one
# model share texture, light and animation frame, so the per-channel slope
# between their drawn colours is exactly the ratio of their tints.
ctl command "clear @s" >/dev/null
for p in \
    'gateways:gate_pearl[minecraft:custom_data={gateway:"gateways:basic/blaze"}]' \
    'gateways:gate_pearl[minecraft:custom_data={gateway:"gateways:basic/slime"}]' \
    'gateways:gate_pearl[minecraft:custom_data={gateway:"gateways:basic/enderman"}]' \
    'gateways:gate_pearl[minecraft:custom_data={gateway:"gateways:emerald_grove"}]' \
    'gateways:gate_pearl[minecraft:custom_data={gateway:"gateways:endless/blaze"}]' \
    'gateways:gate_pearl[minecraft:custom_data={gateway:"gateways:hellish_fortress"}]' \
    'gateways:gate_pearl'
do
    ctl command "give @s $p 1" >/dev/null
done
ctl wait 3
ctl open-inventory >/dev/null
ctl wait 5
UI=$(ctl ui)
GW=$(jq -r '.gui_size[0] | floor' <<<"$UI")
[ -n "$GW" ] && [ "$GW" != "null" ] || fail "no GUI size for the tint leg: $UI"
TINT_EMPTY=$(slot_empty)
TINT_BLAZE=$(slot_containing "gateways:basic/blaze")
TINT_SLIME=$(slot_containing "gateways:basic/slime")
TINT_ENDERMAN=$(slot_containing "gateways:basic/enderman")
TINT_EMERALD=$(slot_containing "gateways:emerald_grove")
TINT_ENDLESS=$(slot_containing "gateways:endless/blaze")
TINT_HELLISH=$(slot_containing "gateways:hellish_fortress")
TINT_UNBOUND=$(slot_unbound)
echo "  tint slots: unbound=$TINT_UNBOUND blaze=$TINT_BLAZE slime=$TINT_SLIME enderman=$TINT_ENDERMAN emerald=$TINT_EMERALD endless=$TINT_ENDLESS hellish=$TINT_HELLISH empty=$TINT_EMPTY"
for s in "$TINT_UNBOUND" "$TINT_BLAZE" "$TINT_SLIME" "$TINT_ENDERMAN" "$TINT_EMERALD" "$TINT_ENDLESS" "$TINT_HELLISH" "$TINT_EMPTY"; do
    [ -n "$s" ] || fail "a tint slot was not found (slots: $(jq -c '[.widgets[] | select(.kind == "slot") | {id, item: .stack.item}]' <<<"$UI"))"
done
TINT_SHOT="$SHOT_DIR/pearl-tints$SHOT_SUFFIX.png"
# The cursor goes off every slot so no slot draws its hover highlight: the
# empty slot is then the plain background every pearl is drawn over.
ctl scroll-at 2 2 0 >/dev/null || fail "cannot move the cursor off the slots"
ctl wait 3
ctl screenshot "$TINT_SHOT" >/dev/null || fail "tint screenshot failed"
tint_ratios() { # tint_ratios SHOT GW NAME|A_RECT|B_RECT|TINT_A|TINT_B[|ALT_A] -> NAME|k_rgb|cos|alt_cos
    python3 - "$@" <<'PY'
import sys
from collections import Counter

from PIL import Image

shot = Image.open(sys.argv[1]).convert("RGB")
scale = shot.width / int(float(sys.argv[2]))


def crop(rect):
    x, y, w, h = (float(v) for v in rect.split(","))
    return shot.crop((round(x * scale), round(y * scale), round((x + w) * scale), round((y + h) * scale)))


def channels(hex_colour):
    return [int(hex_colour[i:i + 2], 16) for i in (0, 2, 4)]


for entry in sys.argv[3:]:
    fields = entry.split("|")
    name, a_rect, b_rect, tint_a, tint_b = fields[:5]
    alt_a = fields[5] if len(fields) > 5 else ""
    a, b = crop(a_rect), crop(b_rect)
    assert a.size == b.size, (name, a.size, b.size)
    # B's item mask: its pixels that are not the slot's own background (its
    # most common colour, which the item covers less than half of).
    bg = Counter(b.getdata()).most_common(1)[0][0]
    ap, xp = a.load(), b.load()
    # Least-squares slope per channel over those pixels: with the same
    # texture, light and animation frame, drawn = tint * one scalar, so the
    # slope is exactly tint_a / tint_b and the texture cancels.
    ab, bb = [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]
    for y in range(b.size[1]):
        for x in range(b.size[0]):
            if xp[x, y] == bg:
                continue
            pa, pb = ap[x, y], xp[x, y]
            for c in range(3):
                ab[c] += pa[c] * pb[c]
                bb[c] += pb[c] * pb[c]
    k = [ab[c] / bb[c] if bb[c] else 0.0 for c in range(3)]

    def cos(want_a, want_b):
        ta, tb = channels(want_a), channels(want_b)
        want = [ta[c] / tb[c] if tb[c] else 0.0 for c in range(3)]
        wn = sum(w * w for w in want) ** 0.5
        kn = sum(v * v for v in k) ** 0.5
        if not wn or not kn:
            return 0.0
        return sum(v * w for v, w in zip(k, want)) / (kn * wn)

    alt = cos(alt_a, tint_b) if alt_a else 0.0
    print(f"{name}|{k[0]:.4f},{k[1]:.4f},{k[2]:.4f}|{cos(tint_a, tint_b):.5f}|{alt:.5f}")
PY
}
# Every pair shares one model, so its two slots share texture, light and frame:
# the slope between them is the tint ratio exactly. The unbound pearl's
# alternate claims hellish_fortress's red instead of upstream's pale blue.
TINT_ROWS=$(tint_ratios "$TINT_SHOT" "$GW" \
    "blaze-slime|$(slot_rect "$TINT_BLAZE")|$(slot_rect "$TINT_SLIME")|ffff84|33ae53" \
    "blaze-enderman|$(slot_rect "$TINT_BLAZE")|$(slot_rect "$TINT_ENDERMAN")|ffff84|662266" \
    "slime-enderman|$(slot_rect "$TINT_SLIME")|$(slot_rect "$TINT_ENDERMAN")|33ae53|662266" \
    "emerald-endless|$(slot_rect "$TINT_EMERALD")|$(slot_rect "$TINT_ENDLESS")|056608|ffff84" \
    "unbound-hellish|$(slot_rect "$TINT_UNBOUND")|$(slot_rect "$TINT_HELLISH")|aaaaff|cf352e|cf352e")
ctl close >/dev/null 2>&1 || true
echo "  tint ratios (name|measured k_rgb|cos against the tints|cos against the alternate): $(echo "$TINT_ROWS" | tr '\n' ' ')"
while IFS='|' read -r name k main alt; do
    awk -v v="$main" 'BEGIN{exit !(v >= 0.995)}' \
        || fail "the $name pearl pair's drawn colour ratio is not its gateways' tint ratio (k=$k cosine $main)"
done <<<"$TINT_ROWS"
UNBOUND_MAIN=$(awk -F'|' '$1 == "unbound-hellish" {print $3}' <<<"$TINT_ROWS")
UNBOUND_ALT=$(awk -F'|' '$1 == "unbound-hellish" {print $4}' <<<"$TINT_ROWS")

# This slice's one live inversion: the tint parsed above. Every gateway has run
# green by now, so a SELFTEST run must abort here - proof the parsed tint
# assertion can fail. The inverted expectation says the unbound pearl (pale
# blue) draws hellish_fortress's red; its cosine is far below the bound.
if [ "$SELFTEST" != 0 ]; then
    awk -v v="$UNBOUND_ALT" 'BEGIN{exit !(v >= 0.995)}' \
        && fail "SELFTEST: the unbound pearl matched the hellish red, matching the inverted expectation (selftest, must fail)"
    fail "SELFTEST: the unbound pearl's colour matched its pale blue at cosine $UNBOUND_MAIN (inverted expectation: hellish red, cosine $UNBOUND_ALT), and the inverted expectation said it would match (selftest, must fail)"
fi
echo "PASS: a gate pearl opened its gateway, a world save left it running, wave 1 spawned the jar's five zombies after its 200-tick setup, each carrying the rules' follow-range boost (a minecraft:follow_range add_value modifier of 32, read back, absent on a summoned vanilla control), an active wave paid nothing until its mobs died and refused a second gateway, it then paid exactly 16 hay blocks once and advanced to wave 2's five spiders, /gateways open opened a second gateway, the basic/blaze pearl crafted from its jar recipe opened a gateway driven to completion (waves of exactly 3/4/5/6/7 blazes after their jar setups, wave health readbacks 23.0 and 27.0, entity_loot on every wave kill, the 500 experience award picked up exact, the 75-roll completion loot paid, and a mid-wave-5 save-relaunch restoring all seven blazes with no click), the basic/slime pearl crafted from its jar recipe opened a gateway whose waves spawned the jar's exact slime counts at their declared Sizes and paid Size-0 entity_loot on every kill through completion, the basic/enderman pearl crafted from its jar recipe opened a gateway driven to completion (waves of exactly 3/3/4/4/4 endermen after their jar setups, the flaming enderman burning at full modified health under fire_resistance, entity_loot and the 500 experience award exact on pickup, the 100-roll completion loot paid), the overworldian_nights pearl crafted from its jar recipe opened a gateway whose four waves spawned the jar's exact mixed counts per kind after their jar setups (5/3/1/1, 8/5/3/2/1, 8/5/3/2/1, 5/3/0/2/1) and paid entity_loot on every wave kill through completion, the 10-roll simple_dungeon completion loot table paid, the hellish_fortress pearl crafted from its jar recipe opened a gateway whose four waves spawned the jar's exact per-kind counts after their jar setups (5/3/0/0, 8/5/3/0, 8/8/3/0, 0/5/3/1 with the butcher brute at full modified health), entity_loot paid on every wave kill, the 10-roll nether_bridge completion table and the tagged wither-skeleton spawner paid, the endless/blaze pearl crafted from its jar recipe (around a basic/blaze pearl) opened a gateway that never completes: generated waves of exactly 3/3/6/6/6/9 blazes after their stacked setups (100/100/90), wave-5 health readbacks 23.0 at the first health application, and wave-3 loot paid at 20 rolls, all gateways survived a save-quit-relaunch with no new click and the restored wave paid exactly 16 hay blocks, a fresh world held no gateway, a timed-out hellish_fortress gateway ran its failure list (explosion 4 destroyed its witness block and spared the out-of-range control, two blazes summoned), and a timed-out overworldian_nights gateway ran its failure list (the nearby player blinded for 400 ticks, two witches summoned), a timed-out gateway was struck by lightning (its gate cell ignited, read back as a fire block), the endless gateway's name plate carried its two progress bars (their display widths read back: full with the wave alive, a third after two of three blazes died, shrinking with the timer, and gone with the plate when the gate failed; their background rows read back as the gateway's colour at full alpha, 0xFFFFFF84, not the text display default), a gateway's block display appeared at the open gate and was removed when the gate failed (read back through the command surface), and the portal display's model was centred on the gateway's box (its transformation translation read back as the half extent [-2.0f, -2.0f, -0.5f], not the identity), and the pearl's tooltip named its gateway and counted its waves (the drawn boxes parsed exact on a frozen world: shift expands the endless pearl by 7 lines and emerald grove by 4, the unbound pearl not at all, and every bound pearl is several lines over the unbound one), and the pearl's size-driven model drew a different texture for each gateway Size (parsed from the drawn slots: unbound matched the Large pearl, two Medium gateways matched each other, and every size pair differed), and the pearl's tint followed its gateway's colour (parsed from the drawn slots: the per-channel colour ratio between pearls of one model matched their gateways' tint ratios, the unbound pearl upstream's pale blue 0xAAAAFF)"
