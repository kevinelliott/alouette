# Changelog

Alouette follows [Semantic Versioning](https://semver.org/). Changes are listed newest
first.

## Unreleased

- Windows: the C runtime is linked statically, so `alouette.exe` no longer needs the
  Visual C++ Redistributable (`VCRUNTIME140.dll`).
- `scripts/publish-crates.sh`: the dry run works before any crate is on crates.io.

## 1.0.0

The first release. A modern internet suite for the terminal, in the spirit of Minuet.

### The shell

- Three layouts over one set of windows: Desktop (overlapping windows, menus, shadows, a
  patterned desk), Tiled and Tabs. Switch at any time without losing anything.
- A command palette for commands, windows, themes, history and URLs; every URL opens in
  the right module.
- Background tasks with progress, cancel and retry.
- Keymaps (`cua`, `vim`, `emacs`), eight themes plus your own, and a TOML config that
  reloads as you save it.

### Modules

- **Mail**: IMAP and SMTP, JMAP, Gmail and Microsoft 365 with OAuth, IDLE push, filters
  and an optional offline cache.
- **News** (NNTP with threads) and **Feeds** (RSS, Atom, JSON Feed, podcasts).
- **Burrow**: Gopher, Gemini and Finger, with trust-on-first-use certificate pins.
- **Inquire**: one query across DNS, RDAP, WHOIS, BGP, certificate logs, WebFinger, OpenPGP
  WKD, DICT, library catalogues, Wikipedia, the Wayback Machine, Veronica-2 and Gemini search.
- **NetTools**: ping, traceroute, DNS, ports, TLS inspection and mDNS.
- **Terminal**: local shells, SSH (agent, keys, `known_hosts`, ProxyJump, forwarding,
  post-quantum key exchange), Telnet and Mosh.
- **Files**: two panes over local disks, SFTP, FTP and FTPS, WebDAV and S3.
- **Web**: a text browser over HTTP/1.1, HTTP/2 and HTTP/3, with reader mode and forms.
- **Social**: Mastodon and compatible servers.
- **Contacts** (CardDAV, LDAP) and **Calendar** (CalDAV, ICS, invitations).
- **Chat**: IRC with IRCv3 and SASL, and end-to-end encrypted Matrix.
- **Assistant**: opt-in AI through local CLIs, Ollama or API keys, with redaction, a
  preview of what is sent and a cost meter.

### Network

- Happy Eyeballs over IPv6 and IPv4, TLS 1.3 with hybrid post-quantum key exchange,
  Encrypted Client Hello, DNS over HTTPS, TLS and QUIC, SOCKS5 and HTTP proxies with
  per-host routes, and `.onion` names that never leak to DNS.

### Serve mode

- `alouette serve` shares one machine's Alouette with several people over SSH, each with
  their own settings and sealed secrets, with limits, guests and an admin console. A
  container image runs it with one volume.

### Nostalgia and accessibility

- Splash screen, Minuet names, desktop pattern, shadows, a synthesized modem handshake and
  new-mail chime, CRT scanlines, an 80x25 DOS box and retro commands, each a switch.
- Screen-reader mode, reduced motion, high-contrast and monochrome themes, and `NO_COLOR`.

### Not in 1.0

- PGP signing and encryption in Mail, Bluesky in Social, XMPP in Chat, and POP3 and
  Spartan URLs are planned for later releases.

### Quality

- Performance budgets checked in CI: start-up under 300 ms, under 60 MB with ten windows,
  under 1% CPU when idle, and a binary under 40 MiB.
- Every network parser is tested against hostile input on each build; see SECURITY.md for
  the review.
