#!/bin/sh
# Draws again the pictures of things that `game-mcp hud` puts into a game with loot. After a change to a recipe here:
#   cargo build --release && sh examples/models/pictures.sh
cd "$(dirname "$0")/../.." || exit 1
to=src/adapter/files/thing
while read -r name turn; do
  for kind in "224 0.014 $to" "44 0.024 $to/pixel"; do
    # shellcheck disable=SC2086
    set -- $kind
    target/release/game-mcp model picture "examples/models/$name.json" "$3/$name.png" --turn="$turn" --size "$1" --line "$2" || exit 1
  done
done <<'THINGS'
sword 20,10,-45
axe -20,10,30
dagger 20,10,40
staff 15,10,-40
bow 25,10,-20
shield 28,8,0
helmet 32,14,0
mail 24,10,0
glove 18,6,-14
boot 58,16,0
ring 24,16,14
amulet 18,8,0
potion 24,12,10
slime 25,22,0
spider 25,28,0
golem 25,16,0
bat 25,16,0
conifer 20,20,0
bush 20,26,0
rock 20,30,0
lantern 25,16,0
barrel 25,24,0
THINGS
