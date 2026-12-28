# Working on game-mcp

## Where things go

| Folder | Holds | May use |
|---|---|---|
| `src/domain/` | the rules: what a script says, what was found. No files, no browser, no engine | itself, pure libraries |
| `src/port.rs` | `Game`: what an engine must do | `domain` |
| `src/usecase/` | what takes more than one call to a game, such as `sweep` | `domain`, `port` |
| `src/adapter/` | everything outside: `web/`, `unity/`, `files/`, apps | `domain`, `port` |
| `src/handler/` | the command line and MCP. They translate and decide nothing | everything |

`adapter/engine.rs` is the one place that knows every engine. A handler passes it to a use case as a function.
`tests/all/boundaries.rs` fails when a layer uses one further out.

What runs inside a game is not Rust: `src/adapter/web/page/*.js` in the browser, `unity/` in Unity. `examples/` are
small games, also used by the tests.

`kit/` is not part of the program. It is code for people to copy into their own game (`game-mcp guide <file> --copy-to`),
so that nobody writes a fair fight or a path finder from nothing. Its files stand alone:

| Folder | Language | For |
|---|---|---|
| `kit/web/` | JavaScript | three.js and other browser games |
| `kit/unity/` | C# | Unity; the same rules as the file of that name in `web/` |
| `kit/server/` | Rust, SQL | the server of a game |

`guide/` is what `game-mcp guide <topic>` prints. The folder is only for finding a page; the topic is the file's name:
`start/` (what to build, and how to lay it out), `look/` (pictures, 2D and 3D), `rules/` (how it plays), `check/` (tests
and speed), `release/` (online, money, stores).

## Words

- One word for one thing, the usual word of the field, and no new ones. Look for the word that is there first.
- What a person or an agent reads is plain: what is wrong, where, and what to do about it.
- A **fault** is almost surely a mistake and fails the script. A **note** is a place to look at.

## Commands and tools

Every feature is a command first. It becomes an MCP tool only when an agent needs it while a game is open, or
needs a picture back: the list of tools is sent with every conversation and has to stay under 8000 bytes. A guide
topic or a file of the kit stays under 7000. Shorten a text instead of raising a limit.

## Tests

- Rules are tested beside the code; everything that starts a browser is in `tests/all/`, one program, so all tests
  share one pool.
- A check needs a planted mistake that it finds, and a good example where it stays silent.
- No sleeping until something has probably happened: wait for the thing itself.
- `cargo test --test all web::` runs one group, `-- --test-threads=4` spares a busy computer.
- CI has to stay under three minutes. `.github/slow-tests.txt` lists the slow tests, slowest first, so that each part gets its share: add one that takes over five seconds there. Measure it alone (`RUSTC_BOOTSTRAP=1 cargo test -- -Zunstable-options --report-time --test-threads=1`): in the log of CI tests that run together slow each other down.

## Libraries and versions

Only libraries that are maintained and widely used, and none for what a few lines do. The version is raised in a
pull request of its own, never with a feature, and by the last number.
