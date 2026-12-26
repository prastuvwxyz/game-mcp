# Online games

## Who decides

| Kind | How | Fits |
|---|---|---|
| Lockstep | everyone runs the same commands; as slow as the slowest player | strategy with many units |
| Server decides | clients send input, the server runs the rules and sends the result | nearly everything else, MMO included |
| Server decides, client predicts | the same, and your own character moves at once; the server corrects it | shooters, action |

(Source: gafferongames.com, What Every Programmer Needs To Know About Game Networking.)

Never trust the client: it says "I press fire", not "I hit for 90". Turn-based games need only HTTP and a database.

## The parts and their APIs

| Part | API | Where |
|---|---|---|
| Account | `POST /auth/login`, `POST /auth/refresh`; a short-lived token for the socket | HTTP |
| Profile, inventory, shop | `GET /me`, `GET /inventory`, `POST /shop/buy` with an idempotency key, so a retry does not pay twice | HTTP + SQL transaction |
| Matchmaking | `POST /match/join` gives a room address and a ticket | HTTP |
| Room | join, input, state, leave, reconnect | WebSocket; UDP (WebRTC, WebTransport, native) for fast shooters |
| Social | friends, party, chat with a rate limit, report and block | socket + SQL |
| Leaderboard, season | `POST` from the server only, `GET /leaderboard?around=me` | Redis sorted set or SQL |
| Live settings, version | `GET /config` at start; refuse a client that is too old | HTTP |
| Admin | ban, give, roll back, announce; every action logged | HTTP, separate login |

Room messages: client `{ seq, input }`; server `{ tick, ack, changed: [...] }`. `seq` and `ack` let the client replay what the server has not seen. Send what changed, not everything. Check size and rate of every message.

Ready-made rooms exist: Colyseus (web; sends state every 50 ms by default, with hooks for auth, join, drop, reconnect and leave) and Netcode for GameObjects or Entities (Unity). Use one before writing your own.

## Test it with game-mcp (web)

Run your server on localhost, open the game with `players: 2`, then:

- See each other: `until:players=2 player:2 hold:KeyD wait:1000 player:1 expect:others.0.x>0`
- Lag: `net:200 hold:KeyW wait:2000` for the own character: it must move at once and not jump back.
- Lost line: `net:offline wait:3000 net:online until:scene=play`. Is the character still there, once?
- Same item twice: both players take it, `expect` one has it.
- Traffic: `measure` reports messages and bytes.

- Through a login: `until:scene=name click:your+name type:Ann click:enter until:scene=play`
- Everyone fights at once: `players: 4`, a bot, `bot:1800,live`, then compare what each one sees.
- The server crashes while everyone plays: `game-mcp play http://localhost:8080/ --players 2 --server "./server 8080" until:scene=play restart:3000 until:scene=play`, then nobody may be there twice or have lost their things.
- A tab left alone: `away:5000 wait:500`, then the others must be where they are for everyone else.

Use `wait` and `until` with a server: `step` runs faster than the server does. `net` covers WebSocket and fetch, not WebRTC or WebTransport. In Unity, use Multiplayer Play Mode (up to four players in the Editor) and the Network Simulator of the Multiplayer Tools package.

## Load, for an MMO

Browsers do not scale to thousands. Write a bot that speaks your protocol without drawing, or use k6 for HTTP and WebSocket. Raise the number of bots until the server's tick takes longer than its time slot. Measure with everyone in one place: cost grows with who sees whom.

## Numbers to watch on the server

Tick time p95 and p99, players per room and zone, messages and bytes per player, round trip p95, drops and reconnects, errors, matchmaking wait, database time. For the game: players who come back after 1, 7 and 30 days, session length, where people quit, coins made and spent per day. Prometheus and Grafana are enough. Log each economy change with who, what, when and why.
