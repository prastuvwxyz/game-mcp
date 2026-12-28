# Feel, and everyone can play

Tested code: `kit/web/feel.js`, `kit/web/move.js` (Unity: `kit/unity/Move.cs`). Numbers are starting points; use `set` and let someone play.

## Moving

- Full speed in about 0.1 s, stop a little faster. No acceleration feels stiff, too much feels like ice.
- Jump: choose height and time to the top, and compute gravity from them. Fall faster than you rise. Letting go early makes a small jump.
- Kindness: a jump still counts 0.1 s after the edge and 0.1 s before landing.
- Dash: 0.15 s, unhurt meanwhile, then a short wait. In the air once, until the feet touch the ground.
- A head that hits a corner by a quarter of a tile slips past it.
- `platformer` in `kit/web/move.js` does all this, and slopes and one-way floors: `solid(x, y)` answers `true`, `'oneway'`, or `[0, 1]` for a slope that rises to the right. Down and jump falls through a one-way floor.

## Camera

- Follow smoothly, by time and not by frame (`follow`). Look a little ahead in the direction of movement.
- Third person: a ray from the hero to the camera; when a wall is between, come closer at once, go back slowly.
- Shake is short, by the square of the hit, and can be switched off.

## A hit is felt when five things happen together

A flash, a freeze of 0.05 s, a push back, a sound with slightly changing pitch, sparks. Remove them one at a time to see which matter.

## Animation

- Blend over 0.1 to 0.2 s. Speed of the legs follows speed of the body, or the feet slide.
- The rules decide when a hit counts, not the picture. Keep windup, active and recovery times as data.
- Upper and lower body apart: shoot while running. Feet on slopes: inverse kinematics, last.

## Sound

How to make them, and what hits what: `guide sound`.

- Browsers and phones play nothing before the first touch: start the sound then.
- Three volumes: music, effects, speech. Music goes down while someone speaks.
- Three to five versions of a frequent sound. At most about eight of the same at once.

## Input

- Read actions ("jump"), not keys. Then keyboard, gamepad and touch come almost free, and players can change them: `kit/web/input.js`. In Unity the Input System does it.
- Gamepad: the browser never calls you, so ask in every step. It shows a gamepad only after its first button. A stick needs a dead middle of about 0.2. The lowest button confirms, start pauses, and every menu works without a mouse. Show "A" or "Space", whichever was used last.
- Check: `pad:start step:30 stick:left,1,0 step:60 expect:x>4 pad:a step:5`. `pad:rt,down` stays down until `pad:rt,up`; a stick stays where it is put.
- Touch: buttons of 48 px or more, a stick that starts where the thumb lands, nothing under the thumbs or behind the notch.
- Check: open with `touch`, `size:390x844 layout shot:upright size:844x390 layout shot:wide`, and two thumbs at once: `touch:1,90,700 touch:1,130,700 touch:2,330,760 step:30 lift:2 lift:1`. What is drawn inside the canvas, `layout` cannot see: look at the shot.

## Does it move well

Pictures of single moments hide what is wrong between them. Let a bot play and look at every step: `press:Enter watch bot:1800`.

- "jumps": moved without a way there. Come in from one side, fade, or hide it while it moves.
- "rushes": slides to a new place at a speed it never has, as after dying or from the server. Put it there at once.
- "same spot": two of a kind in one place look like one. Push them apart, or start them side by side.
- "feet slide": the legs walk slower or faster than the body goes. `action.timeScale = speed / speedOfTheClip`; the finding says both. Only for bones named foot or ankle; ice and conveyor belts are meant so.
- "blinks" for a step or two: made anew, or a wrong limit of a list. "trembles": two rules push it back and forth.
- Silence is no proof: small slips stay unseen, and a mistake must happen while you watch. Play long, and more than once.
- It knows things by their names and sizes: name what moves. Instances and what is painted inside a shader it cannot see.
- What jumps on purpose, leave out: `watch:-arrow`. With four players, everyone is watched on their own screen.

## Everyone can play

The whole list, and code: guide settings.

Remap controls; readable text by default; strong contrast; never colour alone; subtitles; separate volumes; settings remembered; a choice of speed or difficulty. (From gameaccessibilityguidelines.com, Basic.) The four most frequent complaints there: remapping, text size, colour blindness, subtitles.

## The first minutes

Play within ten seconds. Teach one thing at a time by a safe place to do it, not by text. Losing leads back into play within two seconds. Save by itself.
