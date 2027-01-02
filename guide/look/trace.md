# Trace: a picture becomes shapes

`game-mcp trace hero.png hero.svg`, in a shell, turns a drawn picture into shapes with smooth edges and soft fills, and takes the background away. It takes a few seconds. An .svg stays sharp at any size; `hero.png` as the second file gives pixels, `--height 2048` larger than the picture was.

Use it when a **design is there and agreed on**: a sketch somebody drew, concept art, a sheet. Do not redraw such a picture by hand from points: that takes hours and never comes close. Without a picture draw a figure from pieces: **guide figure**.

Only trace what you may use: your own, or with a licence that allows it. Tracing does not make the picture of somebody else yours.

| Option | For |
|---|---|
| `--crop 1360,95,980,1400` | one figure of a sheet with more: left, top, width, height in pixels. Leave some background on all four sides |
| `--without 1880,1424` | a place that is not of the figure: its shadow on the floor, a gap that was not found. As often as you need; places are those of the whole picture |
| `--keep 1740,475` | the other way round: a place that has to stay, as white hair on a white ground |
| `--detail 8` | 1 to 10, 6 as it is. More keeps small engravings, fewer gives broad, flat areas |
| `--height 2048` | of a .png |
| `--background` | keep everything |

## Look at it

1. Put it on a **strong colour**, not on white: rests of the background are seen only there.
2. Look at the gaps: between arm and body, between legs, holes in a cape. A light one that stayed: `--without` with a place in it.
3. Look at white cloth and bright metal: a hole there means they had the colour of the background: `--keep` with a place in it. A picture on a plain ground of another colour than the figure traces best.
4. The face, three times larger. Lines broken: more `--detail`, or a larger picture.

A traced picture is one drawing. To let it breathe, with its cape in the wind: **guide puppet**. One from the side walks and strikes: **guide puppet-side**.
