# Alouette

A modern internet suite for the terminal, in the spirit of Minuet, the University of Minnesota's 1990s DOS suite. One small program for macOS, Linux and Windows gives you mail, news and feeds, Gopher and Gemini, search and lookups, file transfer, SSH and Telnet, a web reader, network tools, contacts, a calendar, chat, the fediverse and an optional AI assistant, all in one text-mode window manager.

Version @VERSION@. MIT licence. No telemetry.

## Install

- macOS and Linux with Homebrew: `brew install kevinelliott/tap/alouette`
- Windows: `scoop install alouette` or `winget install KevinElliott.Alouette`
- Arch Linux: `alouette` or `alouette-bin` from the AUR
- Nix: `nix run github:kevinelliott/alouette`
- With Rust 1.96 or newer: `cargo install alouette`
- In a container, for a shared server: `docker run -p 2222:2222 -v alouette:/data ghcr.io/kevinelliott/alouette`
- Or download a build for your platform from the [releases page](https://github.com/kevinelliott/alouette/releases).

Then run `alouette`. Press Ctrl+K for the command palette, F10 for the menus and F1 for the manual.

## What is in it

- Mail: IMAP and SMTP, JMAP, Gmail and Microsoft 365, with new mail pushed as it arrives.
- News and feeds: Usenet with threads, and RSS, Atom and JSON Feed.
- Burrow: Gopher, Gemini and Finger in one browser.
- Inquire: one box that asks DNS, RDAP, WHOIS, BGP, certificate logs, WebFinger, DICT, library catalogues, Veronica-2 and Gemini search at once.
- Terminal: local shells, SSH, Telnet and Mosh. Files: two panes over local disks, SFTP, FTP, WebDAV and S3.
- Web: a text browser with reader mode. Social: Mastodon and friends.
- Contacts and Calendar over CardDAV, CalDAV and LDAP, with meeting invitations answered from mail.
- Chat: IRC and end-to-end encrypted Matrix side by side.
- Assistant: opt-in AI through a local CLI, Ollama or your own API key, showing exactly what it will send.
- NetTools: ping, traceroute, DNS, port checks, TLS inspection and mDNS.

## Three layouts

Desktop is the Minuet look: overlapping windows, a menu bar, drop shadows and a patterned background. Tiled fills the screen like a tiling window manager. Tabs shows one window at a time. Switch any time without losing anything.

## Nostalgia, all of it optional

A splash screen, Minuet's module names, a synthesized modem handshake and new-mail chime, CRT scanlines, an 80x25 DOS box, and the old commands (archie, veronica, jughead) in the palette. Each is a switch, and one setting turns them all off.

## For everyone

Screen-reader mode gives a calm screen with plain borders, the cursor on the selected line and window changes announced. Reduced motion stops animation. High-contrast and monochrome themes are built in, and NO_COLOR is respected.

## For a group

`alouette serve` runs Alouette for several people over SSH, each with their own settings, mail and saved passwords, the way a campus host once offered Gopher and mail to anyone with a terminal.

## Security

Passwords stay in your system keychain, TLS is verified, and every network parser is tested against hostile input on each build. See the [security policy](https://github.com/kevinelliott/alouette/blob/main/SECURITY.md) to report a problem.
