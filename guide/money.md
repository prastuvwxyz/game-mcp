# Earning money

First a game that people play again on the next day. Money comes after: a shop in a game nobody returns to earns nothing. Numbers here were looked up in December 2026; look again before you decide.

## Which way fits

| Genre | First | Second | Not at the start |
|---|---|---|---|
| Arcade, .io, puzzle | ads for a reward, on a web portal | one purchase "no ads" | a shop |
| Idle, simulator | ads for a reward (double the income for 5 minutes) | small packs | paid random things |
| Platformer, racing | web portal, itch.io | looks (hats, cars) | a price at the door |
| RPG alone, cards, story | a price once, on Steam or itch.io | an expansion | ads: they break the mood |
| Online RPG, MMO | looks that others see | a small membership | selling strength |
| Horror | a price once, short, good to watch | | ads |

- One way at a time. Two currencies at most; players on the web dislike even the second.
- **Ads pay by country.** 1000 views of a rewarded ad paid about $1.6 in Southeast Asia and about $9 in Europe and North America (TopOn, first half of 2025, casual games on Android). `players a day x ads each x price / 1000 x 30` is the month: 1000 players with 3 ads each make about $150 there, $800 here.
- **Steam does not allow games that live by ads.** The median new game there earns less than $2000 (estimates from review counts).
- Web portals bring players from everywhere and need no store account. Read about exclusivity first: Poki asks for five years on the web.

## Ads that do no harm

- Only when the player asked for it, with the reward written on the button. "No thanks" is as large and as easy to see.
- Never in the middle of play, never needed to finish a level, never on the first minute.
- Pause and mute, and give both back afterwards. No ad there, or blocked: the game goes on. Closed early: no reward.
- A limit for each day, kept by the server or with the save.
- **Not beside a button.** People press it by mistake, and ad networks ban accounts for that. `layout` finds ads that cover a button or lie less than 24 px from one; mark your own ad frame with `data-ad`.
- On a portal use only the portal's own SDK.

## A shop that is fair

- Price in the player's own money, before the purchase. A larger pack is never worse for each coin.
- A discount had the old price for real, and ends when it says.
- Who pays gets further in looks and comfort, not in strength against others. `economy` plays the free player too: nobody reaches the end without paying is a finding (guide: balance).
- **No paid random things.** Odds have to be shown in both stores, PEGI rates them 16 and up since June 2026, some countries forbid them for minors. It is more work than a small game earns.
- A way to get help when a purchase does not arrive, with the number of the order on the screen.

How the purchase itself is kept safe: guide wallet. What stores and countries ask for: guide stores.

## Count from the first day

`load_done`, `first_input`, `level_start`, `level_complete`, `session_end`, `ad_offer_shown`, `ad_completed`, `ad_failed`, `shop_open`, `purchase_start`, `purchase_verified`, `refund`, `error`. Who comes back after 1 and 7 days says more than income. The middle mobile game keeps about 22 % after a day and 4 % after a week (GameAnalytics); on web portals about 7 % after a day is usual (CrazyGames). Do not compare the two.
