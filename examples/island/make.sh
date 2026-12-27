#!/bin/sh
# Makes everything the game shows, into made/. Needs only game-mcp; GAME_MCP is the full path of another one.
set -eu
cd "$(dirname "$0")"
tool=${GAME_MCP:-game-mcp}
mkdir -p made/vendor/loaders made/vendor/utils made/kit
# 3 is a finding: so few triangles are far from the recipe, which is wanted for what is far away.
make() { "$tool" model make "$1" "made/$2.glb" $3 > /dev/null || [ $? = "${4:-0}" ]; }

all=""
"$tool" terrain ../terrains/island.json made/land > /dev/null
for name in slime golem chest barrel lantern; do make ../models/$name.json $name "" & all="$all $!"; done
for name in conifer tree bush rock; do
  make ../models/$name.json $name "" & all="$all $!"
  make ../models/$name.json $name.far "--triangles 240" 3 & all="$all $!"
done
for recipe in recipes/*.json; do make "$recipe" "$(basename "$recipe" .json)" "" & all="$all $!"; done
for one in $all; do wait "$one"; done

{ printf '{"hit":'; "$tool" effect hit made/hit.png --colours '#ffffff,#ffe45c,#ff7a1a'
  printf ',"dust":'; "$tool" effect dust made/dust.png
  printf ',"burst":'; "$tool" effect burst made/burst.png --colours '#ffffff,#ffe45c,#ffa81a'
  printf '}'; } > made/effects.json

cp ../../kit/web/terrain.js ../../kit/web/effects.js ../../kit/web/feel.js ../../kit/web/make.js made/kit/
cp ../world/vendor/three.module.js ../world/vendor/three.core.js ../world/vendor/LICENSE-three made/vendor/
cp ../forest/vendor/addons/loaders/GLTFLoader.js made/vendor/loaders/
cp ../forest/vendor/addons/utils/*.js made/vendor/utils/
echo "Made. Play it: $tool serve examples/island"
