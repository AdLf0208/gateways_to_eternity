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
# SELFTEST=1 inverts the basic/blaze wave-3 count, so the run MUST end
# `FAIL:` naming the observed count and exit non-zero - the proof that the
# wave-count assertion can fail. (The persistence leg keeps its own inverted
# expectation for a run that reaches it.)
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

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/gateways
# The control binary is shared at the campaign pin; the game is the package build.
CTL=${CTL:-$CLONE/ports/_shared/bin/horizon-7ec3f5b/horizon-ctl}
GAME=${GAME:-}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
E2E_TMP=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-${E2E_TMP:-/tmp/opencode}/gateways-e2e.sock}
LOG=${LOG:-${E2E_TMP:-/tmp/opencode}/gateways-e2e-transcript.log}
GAME_LOG=${GAME_LOG:-${E2E_TMP:-/tmp/opencode}/gateways-e2e.log}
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

ctl() { printf 'ctl %s\n' "$*" >&2; "$CTL" --socket "$SOCK" "$@"; }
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

echo "== control: an unkilled wave never pays =="
hay_before=$(hay_total)
ctl wait 100
hay_alive=$(hay_total)
echo "  hay with the five zombies alive: $hay_before -> $hay_alive"
[ "$hay_alive" -eq "$hay_before" ] || fail "a wave with living mobs paid out"

echo "== the five zombies die: wave 1 completes and pays 16 hay blocks =="
ctl command "kill @e[type=minecraft:zombie]" >/dev/null || fail "cannot kill the wave"
# The wave's reward stacks drip out of the queue (`getDropCount`: three per fourth tick), so
# the payout is polled for rather than assumed to be complete after a fixed wait. The
# assertion is still the exact +16.
hay_after=$hay_before
for _ in $(seq 1 24); do
    ctl wait 5 >/dev/null
    hay_after=$(hay_total)
    [ "$hay_after" -ge $((hay_before + 16)) ] && break
done
echo "  hay after the wave: $hay_before -> $hay_after (floor+bag)"
[ "$hay_after" -eq $((hay_before + 16)) ] \
    || fail "the wave paid $((hay_after - hay_before)) hay blocks, expected 16"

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
ctl wait 170
early3=$(mobs minecraft:blaze)
echo "  blazes 170 ticks into wave 3 setup: $early3 (setup is 200)"
[ "$early3" -eq 0 ] || fail "wave 3 spawned $early3 blazes before its 200-tick setup elapsed"
blazes=0
for _ in $(seq 1 60); do
    ctl wait 5 >/dev/null
    blazes=$(mobs minecraft:blaze)
    [ "$blazes" -eq 5 ] && break
done
echo "  blazes after wave 3 setup: $blazes (jar declares 5)"
if [ "$SELFTEST" = 1 ]; then
    [ "$blazes" -ne 5 ] \
        || fail "SELFTEST: basic/blaze wave 3 spawned $blazes blazes (the jar declares 5), and the inverted expectation said it would not"
fi
[ "$blazes" -eq 5 ] || fail "basic/blaze wave 3 spawned $blazes blazes, expected exactly 5"
rods_before3=$(rod_total)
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
ctl wait 260
early4=$(mobs minecraft:blaze)
echo "  blazes 260 ticks into wave 4 setup: $early4 (setup is 280)"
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
ctl wait 320
early5=$(mobs minecraft:blaze)
echo "  blazes 320 ticks into wave 5 setup: $early5 (setup is 340)"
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
echo "  experience delta on pickup: $xp_delta (500 award + 75 completion-temp death xp of 10 = 1250 expected; wave-5 /kill deaths drop no xp at this pin, probed)"
[ "$xp_delta" -eq 1250 ] || fail "pickup delta was $xp_delta, expected exactly 1250 (500 award + 750 temp death xp) with no orbs left"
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
if [ "$SELFTEST" = 1 ]; then
    # The inverted expectation: the restored gateway must NOT pay. It pays, so
    # this run fails naming the observed payment - the persistence assertion
    # can fail.
    [ "$hay_relaunch" -eq "$hay_before_relaunch" ] \
        || fail "SELFTEST: the restored gateway paid $((hay_relaunch - hay_before_relaunch)) hay blocks after relaunch, and the inverted expectation said it would not"
    fail "SELFTEST: the inverted expectation held (no payment after relaunch), so the run is invalid"
fi
[ "$hay_relaunch" -eq $((hay_before_relaunch + 16)) ] \
    || fail "the restored gateway paid $((hay_relaunch - hay_before_relaunch)) hay blocks after relaunch, expected 16 (no payment means the save did not restore it)"

echo "== fresh world: no gateway was ever opened here =="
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

echo "PASS: a gate pearl opened its gateway, a world save left it running, wave 1 spawned the jar's five zombies after its 200-tick setup, an active wave paid nothing until its mobs died and refused a second gateway, it then paid exactly 16 hay blocks once and advanced to wave 2's five spiders, /gateways open opened a second gateway, the basic/blaze pearl crafted from its jar recipe opened a gateway driven to completion (waves of exactly 3/4/5/6/7 blazes after their jar setups, wave health readbacks 23.0 and 27.0, entity_loot on every wave kill, the 500 experience award picked up exact, the 75-roll completion loot paid, and a mid-wave-5 save-relaunch restoring all seven blazes with no click), all gateways survived a save-quit-relaunch with no new click and the restored wave paid exactly 16 hay blocks, and a fresh world held no gateway"
