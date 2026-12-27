# Ideas: many ways to play, not one in many pictures

Five activities invented in a row are most often one: wait, then tap. A boxing game was built like that: bag, rope, barbell and water, four pictures, one game. All tests were green and its player called it boring.

`ideas` knows how real games play 48 activities, from lifting to lock picking, in over 400 ways, what 31 genres do, and 150 ways for anything else. In a shell:

- `game-mcp ideas --part barbell`: **one activity, many games**, each in another genre. `--many 16` for more.
- `game-mcp ideas --part cooking --genre horror`: with the rules of that genre, what is worn out in it, and how to test that its point is there.
- `game-mcp ideas "a small gym" --part "heavy bag" --part "skipping" --part "the match"`: each part another way. Without a part: a whole game.
- Another `--seed`, other ideas. `--avoid timing` when there is enough of it.

These are to think with, not facts to quote: most pages were read as excerpts, some lines are from memory, and a way without `seen in` is an idea of our own.

**Choose the pressure first, then the activity.** Genres differ by where the pressure comes from: a clock, a wall of prices, a wrong belief, somebody who lies, or nothing at all.

## From a deal to a game

1. **Name the activities first**, then deal: three ways for each, a twist, and a plan from the first ones. Ways that need other people or a voice come only with `--together`.
2. **Fit them to the story.** "Chase it down" in a gym is a hen that got loose. Say in one sentence what the player does with the hands, and what there is to decide. An odd pair is worth a second look before you throw it away.
3. **Write ten, keep two.** The makers of WarioWare planned more than a thousand small games for about two hundred. Do not fall in love with the first.
4. **Compare the plan**: `game-mcp ideas --check plan.json`, or `plan` in the tool.

```json
{ "parts": [{ "name": "weights", "asks": "risk", "hands": "place", "does": "puts plates on the bar until it bends",
              "choice": "one more plate, or keep what I have", "gives": "strength for the match" }] }
```

5. **Build one, in grey boxes.** Let a person play it for a minute. Go on to the next only when they start again without being asked. Never build all at once.
6. **Does the choice matter?** `play --seeds 20 --choices fair,greedy --score coins` (guide: balance). In a trial each of four games had a choice that hardly changed the result.
7. **Play it without looking**: `sweep` with `win` (guide: balance) also has a hasty player who presses any key. When he wins, there is no game yet.

## The two things that make a game feel new

- **asks**: timing, rhythm, aim, steer, balance, stealth (body); memory, search, logic, space, plan (head); risk (daring); people, words, care, trade (people); express, craft (making)
- **hands**: tap, hold, swipe, drag, draw, two (at once), move, pick, place, type, speak, watch

Same `asks` and same `hands`: the same game, whatever the picture shows. A new enemy who can be beaten in the old way is no new challenge either.

## A choice in every one

If there is one right thing to do, and only the moment counts, it wears out in a minute. Good choices: now or later, safe or large, this or that but not both, what will the other one do. Ask: what does a clever player do differently from a quick one? A few games live from a feeling and need none, such as packing away what belonged to somebody; then do not fake one.

## Hands on a phone

- Not everything by one button in the middle: swipe over the thing itself, drag it, draw on it, use both thumbs.
- Every gesture has a second way (a button, a key), and is shown the first time. People do not find gestures by themselves.
- Pinching needs two hands. Speech and tilting need permission, and fail in a bus: never the only way.

## Bend one until it is yours

Take away the most usual move. Play the other side. Let time go only while the player moves. Make the tool the danger. Turn the rule around once in the middle. Let a mistake be a new situation and not the end. Each is a twist in the deal.

Teach it in four steps: a safe first case, a harder one, a surprise, and then all together.
