# Alouette

A modern internet suite for the terminal, in the spirit of
[Minuet](https://en.wikipedia.org/wiki/Minnesota_Internet_Users_Essential_Tool), the University
of Minnesota's 1990s DOS suite. One small binary for macOS, Linux and Windows gives you mail,
news and feeds, Gopher and Gemini, search and lookups, file transfer, SSH and Telnet, a web reader,
network tools, contacts, a calendar, chat, the fediverse and an optional AI assistant, all in one
window manager.

> **Status: 1.0.** Fourteen modules: **Mail**, **News**, **Feeds**, **Burrow** (Gopher, Gemini,
> Finger), **Inquire** (one box that asks DNS, RDAP, WHOIS, BGP, certificate logs, WebFinger,
> OpenPGP WKD, DICT, Veronica-2 and Gemini search at once), **NetTools**, **Terminal** (shells,
> SSH, Telnet, Mosh), **Files** (local, SFTP, FTP, WebDAV, S3), **Web**, **Social**,
> **Contacts**, **Calendar**, **Chat** (IRC and encrypted Matrix) and the opt-in **Assistant**.
> `alouette serve` shares one machine's Alouette with several people over SSH. See the
> [changelog](CHANGELOG.md) and the [security policy](SECURITY.md).

## Install

| Where | How |
| --- | --- |
| macOS, Linux (Homebrew) | `brew install kevinelliott/tap/alouette` |
| Windows | `scoop install alouette` or `winget install KevinElliott.Alouette` |
| Arch Linux | `alouette` or `alouette-bin` from the AUR |
| Nix | `nix run github:kevinelliott/alouette` |
| Rust 1.96 or newer | `cargo install alouette` |
| Container (serve mode) | `docker run -p 2222:2222 -v alouette:/data ghcr.io/kevinelliott/alouette` |
| Anything else | a build from the [releases page](https://github.com/kevinelliott/alouette/releases) |

## Try it

```sh
cargo run --release
cargo run --release -- --layout tiled about:tasks demo:jobs
cargo run --release -- --dump-screen 100x30      # render one frame as text, no terminal needed
```

Open **Modules > Demo > Background jobs** (or type `demo:jobs` after pressing F3) to start fake
downloads and watch them in the Tasks window, where you can cancel and retry them.

## Modules

| Module | Try | Does |
| --- | --- | --- |
| Burrow | `gopher://gopher.floodgap.com/`, `gemini://geminiprotocol.net/`, `finger://graph.no/oslo` | Gopher (and `gophers://`), Gemini and Finger in one browser. Searches, Gemini input, redirects, back and forward, bookmarks, downloads through Tasks, and trust-on-first-use certificate pins that warn when a certificate changes. |
| Inquire | `inquire:umn.edu`, `inquire:AS13335`, `inquire:@user@host`, `inquire:minuet` | Works out what you typed and asks every source that applies at once: DNS, RDAP, WHOIS, certificate logs, the Wayback Machine, Wikipedia, arXiv, Crossref, library catalogues over SRU, SearXNG, OpenSearch, DICT, Veronica-2 and Gemini search. Results stream in as they arrive. Anything typed into the command palette can be sent to Inquire. |
| NetTools | `net:ping/example.org`, `net:dns/MX/umn.edu`, `net:tls/example.org` | A small command line: `ping`, `trace`, `dns`, `whois`, `rdap`, `asn`, `ports`, `tls` and `mdns`. |
| Terminal | `term:`, `ssh:`, `ssh://me@host`, `telnet://telehack.com` | A VT220/xterm terminal for local shells, SSH, Telnet and Mosh. SSH reads `~/.ssh/config`, uses your agent and keys, checks `known_hosts`, hops through `ProxyJump` hosts and forwards ports, with post-quantum key exchange first. Ctrl+] then a key gives that key to Alouette. |
| Files | `files:`, `sftp://me@host/`, `ftp://ftp.gnu.org/gnu/`, `davs://host/dav/`, `s3://bucket/` | Two panes, each on a local folder or a server. Copy whole folders either way in the background, make folders, rename and delete. A folder's README is shown as you arrive. FTPS (explicit and implicit), WebDAV (Nextcloud and friends) and S3 (AWS, MinIO, R2) with SigV4. |
| Mail | `mail:`, `mail:setup`, `mailto:someone@example.org` | Folders, a message list and a reader in one window, and a separate window for writing. Reply, reply all, forward, star, archive, move, delete to Trash and filter. New mail arrives through IMAP IDLE. IMAP and SMTP with passwords, JMAP (Fastmail, Stalwart), and Gmail and Microsoft 365 signed in with OAuth using your own app's client ID. Passwords and tokens go to the system keychain. An offline copy is off unless you turn on `mail.offline_cache`. |
| News | `news:`, `nntps://news.example.org/comp.lang.rust` | Usenet the way Minuet read it, with threads. Lists every group on the server to pick from, keeps track of what you have read, pages with Space through unread articles, posts and follows up, and replies by mail. NNTPS or STARTTLS, and AUTHINFO sign-in with the password in your keychain. |
| Feeds | `feeds:`, `feed:https://blog.rust-lang.org/feed.xml` | RSS, Atom and JSON Feed, with podcast enclosures. Type a site's address and Alouette finds its feed. Refreshes in the background and remembers what you have read. |
| Social | `social:`, `social:@you@mastodon.social` | Mastodon and servers that speak its API (GoToSocial, Pleroma, Akkoma). Home, notifications, local and federated timelines; threads, posting with content warnings and visibility, favourites and boosts. Signs in with a pasted token or through your browser. |
| Contacts | `contacts:`, `contacts:Ada` | An address book kept as vCard files and synced with CardDAV (Nextcloud, iCloud, Fastmail, Radicale). Each card links to mail, the fediverse, SSH hosts and chat; LDAP directories can be searched and their people saved. Mail shows when a sender is in your contacts, and + adds one. |
| Calendar | `calendar:`, `calendar:month`, `webcal://host/cal.ics` | Agenda, week and month views over local, CalDAV and followed ICS calendars, with repeating events, time zones and reminders. Invitations in mail are answered with Y, N or T: the event lands in your calendar and the organiser gets your answer. |
| Chat | `chat:`, `ircs://irc.libera.chat/#alouette`, `matrix:r/room:matrix.org` | IRC networks and Matrix accounts side by side in one window, with a buffer list, nick list, completion and input history. IRC speaks IRCv3 (SASL PLAIN and EXTERNAL with a client certificate, server time, echo, chathistory) and reconnects by itself. Matrix rooms are end-to-end encrypted, with emoji verification of sessions and key backup recovery. Mentions raise notifications; logs are kept only if you turn them on. |
| Assistant | F2 in any window, `ai:` | Off until you pick a provider: the claude, codex or gemini CLI, a local Ollama, any command, or the Anthropic, OpenAI-compatible or Gemini API. Summarizes, drafts replies, triages mailboxes, explains terminal output and answers questions, including over your cached mail. Shows exactly what will be sent with personal details redacted, asks per module, and keeps a monthly cost meter and budget. |
| Web | `web:`, `https://en.wikipedia.org/` | A text web browser over HTTP/2 and HTTP/1.1. Reader mode, link hints, forms, cookies, history, bookmarks, downloads and save as Markdown. Pages that need JavaScript open in your own browser with one key. HTML mail uses the same renderer. |

## Alouette for a group: `alouette serve`

One machine can run Alouette for several people, the way a campus host once offered Gopher and
mail to anyone with a terminal. People sign in over SSH with their keys and each get their own
settings, mail, bookmarks and saved passwords; nobody sees anyone else's.

```sh
alouette serve add-user ann --github ann-on-github   # or --key ann.pub
alouette serve                                        # listens on 127.0.0.1:2222
ssh -p 2222 ann@host
```

Or in a container, with everything kept in one volume:

```sh
docker build -t alouette .
docker run -d --name alouette -p 2222:2222 -v alouette:/data alouette
docker exec alouette alouette serve add-user ann --github ann-on-github
```

The `[serve]` settings choose who may come in (`guest = true` lets anyone in as `guest` with a
fresh profile that is thrown away afterwards), which modules each may open, and the limits:
sessions in all, sessions per user, guests, windows per session, idle and guest time, and a
storage quota. Admins listed in `serve.admins` get `serve:`, a console of who is connected that
can end a session. On a shared server Alouette never offers the server's own shell, files,
programs, browser, API keys or private network to the people using it. See the manual for
details.

## Three layouts, one set of windows

| Layout | What it looks like |
| --- | --- |
| **Desktop** | Overlapping windows with a menu bar, shadows and a patterned background, like Minuet and Turbo Vision. Drag titles to move, drag the corner to resize, double-click to zoom. |
| **Tiled** | A master window and a stack, like a tiling window manager. |
| **Tabs** | One window at a time with a tab bar. |

Switch at any time with Ctrl-F6, the Window menu or the palette. No window loses its state.

## Keys

The default keymap (`cua`) follows Minuet and Turbo Vision. `vim` and `emacs` presets are built
in, and any binding can be changed in the `[keys]` section of the config.

| Key | Does |
| --- | --- |
| Ctrl-K | Command palette: commands, windows, themes, history and URLs |
| F10 or Alt+letter | Menu bar |
| F3 | Open a URL |
| F6 / Shift-F6 | Next / previous window |
| Ctrl-F6 | Next layout |
| F5 | Zoom |
| Ctrl-F5 | Move and resize with the arrow keys |
| Ctrl-W | Close the window |
| Ctrl-T | Tasks |
| F12 | Next theme |
| F1 | Help |
| Ctrl-Q | Exit |

`alouette keys vim` prints every binding of a preset.

## Configuration

The config file is TOML and reloads as soon as you save it. `alouette config path` shows where it
lives, `alouette config default` prints every option with comments, and `alouette config check`
validates it. Set `ALOUETTE_HOME` to keep everything (config, data, cache, logs) in one folder.

Themes: `minuet`, `turbo`, `amber`, `green`, `modern-dark`, `modern-light`, `high-contrast` and
`mono`. Drop a `*.toml` file into the themes folder to add your own; it can inherit from a
built-in one and override any color.

Every nostalgia touch (splash screen, desktop pattern, shadows, Minuet module names, tips, a
synthesized modem handshake and new-mail chime, CRT scanlines, an 80x25 DOS box and retro
commands such as `archie`, `veronica` and `modem` in the palette) can be switched on and off one by
one in Settings, or all at once with `nostalgia.enabled = false`.

## Accessibility

`accessibility.screen_reader = true` gives screen readers a calm screen: one window at a time,
ASCII borders, no effects, the terminal cursor on the selected line and the focused window
announced in the terminal title. `accessibility.reduced_motion = true` stops animation on its own.
The `high-contrast` and `mono` themes and `NO_COLOR` are there for low vision and monochrome
terminals.

## Network

Every module connects through one layer, configured in `[network]`:

- IPv6 and IPv4 raced with Happy Eyeballs (RFC 8305).
- TLS 1.3 offering the hybrid post-quantum X25519MLKEM768 key exchange first. TLS 1.2 stays
  available for older servers unless `tls_min = "1.3"`. Certificates are checked against the
  operating system's trust store; Gemini-style trust on first use is available to modules.
- Encrypted DNS: `dns = "doh"`, `"dot"` or `"doq"` with Cloudflare, Quad9, Google or your own server.
- SOCKS5 (with remote DNS for Tor) and HTTP CONNECT proxies, globally or per host. `.onion`
  names never leak to DNS: without a Tor route they are refused.

`alouette probe example.org:443` shows how a connection was made, for example:

```text
via      direct
peer     [2001:db8::443]:443
tls      TLS 1.3 · TLS13_AES_256_GCM_SHA384 · X25519MLKEM768
pq       yes (hybrid ML-KEM)
badge    IPv6 · TLS 1.3 · PQ
```

## How it was built

Every milestone of the plan is done. A few pieces of the original plan moved to later releases:
PGP in mail, Bluesky in Social, XMPP in Chat, and POP3 and Spartan URLs.

| Milestone | Brings |
| --- | --- |
| **M0** | Foundation: shell, layouts, palette, themes, keymaps, tasks, config, storage, network layer |
| **M1** | Burrow (Gopher, Gemini, Finger), Inquire (search and lookups), NetTools |
| **M2** | Terminal (SSH, Telnet, Mosh) and Files (SFTP, FTP, WebDAV, S3) |
| **M3** | Mail (IMAP, JMAP, Gmail, Microsoft 365, SMTP) |
| **M4** | News (NNTP, RSS, Atom, JSON Feed) and Social (Mastodon) |
| **M5** | Web reader |
| **M6** | Contacts (CardDAV, LDAP) and Calendar (CalDAV) |
| **M7** | Chat (IRC, Matrix) |
| **M8** | Assistant (opt-in AI: local CLIs, local network or cloud) |
| **M9** | `alouette serve`: Alouette over SSH |
| **M10** | Polish, accessibility, packaging, 1.0 |

## Building

Rust 1.96 or newer. `cargo build --profile dist` makes the release binary;
`scripts/perf-budget.py target/dist/alouette` checks it against the performance budgets. `cargo test --workspace` runs every test, including screen snapshots
(`cargo insta review` updates them after an intended change).

| Crate | Role |
| --- | --- |
| `alouette` | The binary and command line |
| `alouette-core` | Events, background tasks, URL routing, config, paths |
| `alouette-store` | SQLite state (history, bookmarks) and the OS keychain |
| `alouette-net` | Happy Eyeballs, TLS 1.3 with post-quantum key exchange, DoH/DoT/DoQ, SOCKS5 and HTTP proxies, routing rules |
| `alouette-ui` | Window manager, layouts, menus, palette, themes, keymaps, built-in pages |
| `alouette-nostalgia` | Splash art, tips and Minuet history |
| `alouette-lookup` | Lookups shared by Inquire and NetTools |
| `proto-gopher`, `proto-gemini`, `proto-finger`, `proto-whois`, `proto-dict` | Protocol clients that work over any async stream |
| `alouette-pim` | vCard, iCalendar with recurrence, iTIP, CardDAV and CalDAV sync, LDAP |
| `proto-irc` | IRC messages with IRCv3 tags, capability negotiation, SASL, formatting and a client state machine |
| `alouette-matrix` | Matrix through the Matrix Rust SDK: sync, end-to-end encryption, verification, recovery |
| `alouette-serve` | `alouette serve`: the SSH server, terminal input over SSH, per-user folders and sealed secrets, limits and the admin console |
| `alouette-ai` | AI providers (CLIs, Ollama, OpenAI-compatible, Anthropic, Gemini), redaction, cost meter, cache search |
| `mod-burrow`, `mod-inquire`, `mod-nettools`, `mod-contacts`, `mod-calendar`, `mod-chat` and the other `mod-` crates | The modules (published as `alouette-mod-*`, like the `proto-` crates as `alouette-proto-*`) |
| `mod-demo` | A small example module |

## License

MIT. See [LICENSE](LICENSE).
