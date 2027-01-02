#!/bin/sh
# Free recordings of instruments for `game-mcp music`, all CC0: sh instruments.sh <folder> harp marimba kit-kick ...
# Without a name it lists all. Each gets its own folder. Needs git; takes only what was asked, 1 to 400 MB each.
set -eu
list() {
  cat <<'END'
agogo|VCSL|Idiophones/Struck Idiophones/Agogo Bells
anvil|VCSL|Idiophones/Struck Idiophones/Anvil
bass-drum|VCSL|Membranophones/Struck Membranophones/Bass Drum 1
bass-drum-large|VCSL|Membranophones/Struck Membranophones/Bass Drum 2
bassoon-short|VSCO|Woodwinds/Bassoon/stac
brake-drum|VCSL|Idiophones/Struck Idiophones/Brake Drum
cajon|VCSL|Idiophones/Struck Idiophones/Cajon
cellos|VSCO|Strings/Cello Section/susvib
cellos-pizz|VSCO|Strings/Cello Section/pizzT
cellos-short|VSCO|Strings/Cello Section/spic
cellos-trem|VSCO|Strings/Cello Section/trem
claps|VCSL|Idiophones/Struck Idiophones/Claps
clarinet|VSCO|Woodwinds/Clarinet/susLong
clarinet-short|VSCO|Woodwinds/Clarinet/stac
conga|VCSL|Membranophones/Struck Membranophones/Conga
contrabass|VSCO|Strings/Solo Contrabass/SusVib
contrabass-pizz|VSCO|Strings/Solo Contrabass/Pizz
contrabass-plain|VSCO|Strings/Solo Contrabass/SusNV
contrabass-short|VSCO|Strings/Solo Contrabass/Spic
cymbal|VCSL|Idiophones/Struck Idiophones/Suspended Cymbal 1
dan-tranh|VCSL|Chordophones/Zithers/Dan Tranh/Normal
electric-bass|ERGO|ergo/pizz
flute|VSCO|Woodwinds/Flute/susvib
flute-short|VSCO|Woodwinds/Flute/stac
fm-piano|VCSL|Electrophones/TX81Z/FM Piano
frame-drum|VCSL|Membranophones/Struck Membranophones/Frame Drum
glockenspiel|VCSL|Idiophones/Struck Idiophones/Glockenspiel
gong|VCSL|Idiophones/Struck Idiophones/Gong 1
harmonica|VCSL|Aerophones/Free Aerophones/Harmonica-Hohner-Super64/Sustains/Normal
harp|VSCO|Strings/Harp
harpsichord|VCSL|Chordophones/Zithers/Harpsichord, French/Sustains
horn|VSCO|Brass/F Horn/sus
kalimba|VCSL|Idiophones/Plucked Idiophones/Kalimba, Kenya
kit-hh|DRUMS|Samples/mid/hh
kit-kick|DRUMS|Samples/mid/kick
kit-ride|DRUMS|Samples/mid/ride
kit-snare|DRUMS|Samples/mid/snare
kit-snareoff|DRUMS|Samples/mid/snareoff
marimba|VCSL|Idiophones/Struck Idiophones/Marimba
organ-quiet|VCSL|Aerophones/Edge-blown Aerophones/Pipe Organ/Quiet
piano|VCSL|Chordophones/Zithers/Upright Piano, Knight/Sustains
recorder|VCSL|Aerophones/Edge-blown Aerophones/Baroque Alto Recorder/Sustain
sax-short|VCSL|Aerophones/Reed Aerophones/Tenor Saxophone/Staccato
shaker|VCSL|Idiophones/Struck Idiophones/Shaker, Small
snare-rope|VCSL|Membranophones/Struck Membranophones/Snare Drum, Rope Tension/Low
strumstick|VCSL|Chordophones/Composite Chordophones/Strumstick/Finger
tambourine|VCSL|Idiophones/Struck Idiophones/Tambourine 1
timpani|VCSL|Membranophones/Struck Membranophones/Timpani 1/Hit
tom-high|VCSL|Membranophones/Struck Membranophones/Tom 1/Mallet
tom-low|VCSL|Membranophones/Struck Membranophones/Tom 2/Mallet
trombone|VSCO|Brass/Tenor Trombone/sus
trumpet|VSCO|Brass/Trumpet/sus
trumpet-mute|VSCO|Brass/Trumpet/harmonM-sus
trumpet-short|VSCO|Brass/Trumpet/stac
tuba|VSCO|Brass/Tuba/sus
tuba-short|VSCO|Brass/Tuba/stac
vibraphone|VCSL|Idiophones/Struck Idiophones/Vibraphone/Soft Mallets
violas|VSCO|Strings/Viola Section/susvib
violin|VSCO|Strings/Solo Violin/Arco Vib
violins-pizz|VSCO|Strings/Violin Section/Pizz
violins-short|VSCO|Strings/Violin Section/Spic
violins-trem|VSCO|Strings/Violin Section/Trem
woodblock|VCSL|Idiophones/Struck Idiophones/Woodblock
END
}
if [ $# -lt 2 ]; then
  list | cut -d'|' -f1 | tr '\n' ' '
  exit
fi
mkdir -p "$1"
into=$(cd "$1" && pwd)
shift
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for name in "$@"; do
  row=$(list | grep "^$name|") || { echo "there is no $name" >&2; exit 1; }
  if [ -d "$into/$name" ]; then continue; fi
  pack=$(echo "$row" | cut -d'|' -f2)
  from=$(echo "$row" | cut -d'|' -f3)
  case $pack in
    VCSL) url=sgossner/VCSL ;;
    VSCO) url=sgossner/VSCO-2-CE ;;
    DRUMS) url=sfzinstruments/virtuosity_drums ;;
    ERGO) url=sfzinstruments/karoryfer.ergo ;;
  esac
  if [ ! -d "$work/$pack" ]; then
    git clone -q --depth 1 --filter=blob:none --no-checkout "https://github.com/$url" "$work/$pack"
    git -C "$work/$pack" sparse-checkout init --cone
  fi
  git -C "$work/$pack" sparse-checkout set "$from"
  git -C "$work/$pack" checkout -q
  mkdir "$work/$name"
  find "$work/$pack/$from" -maxdepth 1 -type f \( -iname '*.wav' -o -iname '*.flac' \) -exec cp {} "$work/$name/" \;
  mv "$work/$name" "$into/$name"
  echo "$name: $(ls "$into/$name" | wc -l | tr -d ' ') recordings"
done
