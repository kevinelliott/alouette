# Security

Alouette talks to a lot of servers that it does not control. It parses mail, news, feeds,
web pages, calendars and a dozen line protocols. In serve mode it lets strangers in over
SSH. This page explains how to report a problem and what the 1.0 security review checked.

## Reporting a vulnerability

Please report security problems privately, through
[GitHub's private vulnerability reporting](https://github.com/kevinelliott/alouette/security/advisories/new).
Do not open a public issue. Include the version (`alouette --version`), the platform, and a
way to reproduce the problem if you have one.

You can expect a first reply within a week. A fix ships in a patch release, with an
advisory that credits you unless you would rather not be named.

Supported versions: the latest release. Fixes are not backported to older ones.

## What Alouette promises

- **Secrets stay in the keychain.** Passwords, OAuth tokens and API keys go to the
  operating system's keychain (macOS Keychain, Windows Credential Manager, the Linux kernel
  keyring). They are never written to the config file, the SQLite cache or the logs. Where
  no keychain works, an in-memory store is used and Settings says so.
- **TLS is verified by default.** HTTPS, IMAPS, SMTPS, NNTPS, LDAPS, CalDAV and the rest
  use the platform's certificate verifier. Gemini uses trust on first use, as the protocol
  expects: certificates are pinned per host, and a changed certificate is shown as a
  warning and is not silently accepted.
- **The terminal cannot be hijacked by content.** Text from servers is drawn through the
  UI toolkit, which drops control characters. The terminal window also scrubs control
  characters from cells, and a remote program's window title and clipboard requests
  (OSC 0/2/52) never reach the real terminal.
- **Sign-ins are bound to the request that started them.** OAuth uses PKCE and a random
  `state`, with a loopback listener on 127.0.0.1 only. The listener ignores requests
  without the matching `state`, so another local program can neither finish nor cancel
  a sign-in, and a connection that sends nothing is dropped after 5 seconds.
- **AI is off until you turn it on.** No message, page or file is sent to a model unless
  you have enabled AI and chosen a provider.

## Serve mode

`alouette serve` runs Alouette for other people over SSH. Each session runs restricted:

- Users sign in with public keys from their own `authorized_keys`. Guest access (no
  authentication) is off by default, and guests get a throwaway home that is deleted
  when they leave.
- Modules can be allowed or denied per server (`[serve] modules` and `deny`). Nothing
  runs as the server's own account: local shells, local files, sound players, "open
  with", local AI command-line tools and environment-variable API keys are all refused.
- Connections to private and loopback addresses are refused unless the operator sets
  `allow_private`, so visitors cannot use the server to reach its internal network.
- Each user's secrets are sealed with ChaCha20-Poly1305 under a per-server master key,
  stored with mode 0600. The system keychain is not used, since every user would share it.
- Failed authentication is slowed down. Sessions are capped in total (32) and per user
  (3), and idle and guest sessions are disconnected after a set time.

## The 1.0 review

Before 1.0 every parser that reads data from the network, and every sign-in and serve
mode path, was reviewed. Parsers were exercised with
[`crates/alouette/tests/parser_smoke.rs`](crates/alouette/tests/parser_smoke.rs), which
runs on every CI build. It feeds each parser random bytes, and real samples that have been
cut, spliced and corrupted, and fails on any panic or on any input that takes more than
two seconds. For a longer run, set `ALOUETTE_SMOKE_ROUNDS=100000`. There are also
coverage-guided targets for `cargo fuzz` in [`fuzz/`](fuzz/).

The review found and fixed:

| Area | Problem | Fix |
|---|---|---|
| IMAP | A stray `)` from the server made the tokenizer loop forever, allocating until the process ran out of memory | Reject it as an error; nesting is capped at 64; literal lengths are checked for overflow |
| HTML | 100,000 nested elements overflowed the stack | Elements deeper than 96 keep only their text |
| HTML | html5ever's time grows with the square of the nesting depth (20,000 levels took 4 s) | Tags past depth 512 are dropped before parsing (4 s became 10 ms) |
| Calendar | A non-ASCII character in a date, BYDAY or ATTENDEE value panicked on a string slice | Slices are checked |
| Calendar | An hour above 23 in a date-time panicked | Times are built fallibly |
| IMAP, NNTP, SMTP, FTP, DICT, IRC, HTTP proxy | A server that never sent a newline could fill memory with one line | Every line read is capped (16 KB for IRC, 64 KB for replies, 1 MB for IMAP lines) |
| IRC | When a send timer fired mid-line, the part of the line read so far was lost | The buffer is kept until a whole line is in |
| Terminal | Control characters in a terminal cell could reach the real terminal | Replaced with a space |
| Matrix | The Matrix SDK had six advisories against verification, cross-signing and room encryption (RUSTSEC-2026-0699 to 0704) | Upgraded to matrix-sdk 0.21 |
| Dependencies | New advisories in url, serde_json, curve25519-dalek and p521 | Updated |
| OAuth | Any local process could cancel a sign-in by sending `error=` to the loopback port; a silent connection blocked it | `error` needs the matching `state`; a 5 s read timeout per connection |

Already sound and kept as they were:

- Decompression is capped. gzip, deflate and Brotli bodies are cut off at the response limit.
- SSH host keys are checked against `known_hosts`, and a changed key is refused.
- Mail HTML is rendered as text. Remote images are not fetched unless you ask.
- `cargo deny` checks every dependency for advisories, licences and duplicate sources on
  each CI run.
