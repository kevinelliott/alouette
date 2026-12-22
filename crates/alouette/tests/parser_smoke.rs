//! Feeds every wire-format parser hostile input: random bytes, and real samples cut,
//! spliced and corrupted. A parser may reject the input, but must never panic, hang or
//! blow up. This is a cheap, deterministic stand-in for a fuzzer that runs on every CI
//! build; set `ALOUETTE_SMOKE_ROUNDS` for a longer run.

use std::time::{Duration, Instant};

/// xorshift64*: deterministic, so a failure names a seed that reproduces it.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next() % n as u64) as usize }
    }
}

const SPICE: &[&[u8]] = &[
    b"\r\n",
    b"\n",
    b"\t",
    b"\0",
    b"\x1b[2J",
    b"\x1b]52;c;AAAA\x07",
    b"\xff\xfd\x18",
    b"\xff\xff",
    b"<",
    b">",
    b"</",
    b"<![CDATA[",
    b"]]>",
    b"&#x110000;",
    b"&amp",
    b"=?utf-8?b?",
    b"?=",
    b"=\r\n",
    b"--",
    b"BEGIN:",
    b"END:",
    b"{99999999999}\r\n",
    b"(",
    b")",
    b"\"",
    b"\\",
    b":",
    b";",
    b"=",
    b"%",
    b"\xc3",
    b"\xf0\x9f",
    b"\xe2\x80\xae",
    b"\xed\xa0\x80",
    b" ",
];

fn mutate(rng: &mut Rng, seeds: &[&[u8]]) -> Vec<u8> {
    let mut v: Vec<u8> = match rng.below(4) {
        0 => (0..rng.below(512)).map(|_| rng.next() as u8).collect(),
        _ => seeds[rng.below(seeds.len())].to_vec(),
    };
    for _ in 0..=rng.below(8) {
        let at = rng.below(v.len() + 1);
        match rng.below(6) {
            0 => v.truncate(at),
            1 => {
                let s = SPICE[rng.below(SPICE.len())];
                v.splice(at..at, s.iter().copied());
            }
            2 if at < v.len() => v[at] = rng.next() as u8,
            3 if at < v.len() => {
                let end = (at + rng.below(64)).min(v.len());
                v.drain(at..end);
            }
            4 => {
                // Splice in a slice of another seed, mixing formats.
                let other = seeds[rng.below(seeds.len())];
                let a = rng.below(other.len() + 1);
                let b = (a + rng.below(128)).min(other.len());
                v.splice(at..at, other[a..b].iter().copied());
            }
            _ => {
                // Repeat a chunk to probe quadratic behaviour and deep nesting.
                let end = (at + 1 + rng.below(16)).min(v.len());
                let chunk = v[at.min(end)..end].to_vec();
                for _ in 0..rng.below(200) {
                    v.splice(at..at, chunk.iter().copied());
                }
            }
        }
    }
    v
}

fn rounds() -> u64 {
    std::env::var("ALOUETTE_SMOKE_ROUNDS").ok().and_then(|s| s.parse().ok()).unwrap_or(400)
}

/// Runs `f` over mutated inputs. Each input must finish quickly; a slow one is reported
/// with its seed, since super-linear parsing of attacker input is a denial of service.
fn smoke(name: &str, seeds: &[&[u8]], mut f: impl FnMut(&[u8])) {
    let mut worst = Duration::ZERO;
    for round in 0..rounds() {
        let seed = 0x9e37_79b9_7f4a_7c15 ^ (round + 1).wrapping_mul(0x1000_0000_01b3);
        let mut rng = Rng(seed);
        let input = mutate(&mut rng, seeds);
        let start = Instant::now();
        f(&input);
        let took = start.elapsed();
        worst = worst.max(took);
        assert!(took < Duration::from_secs(2), "{name}: round {round} took {took:?} on {} bytes", input.len());
    }
    eprintln!("{name}: {} rounds, slowest {worst:?}", rounds());
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

#[test]
fn feeds_and_opml() {
    let seeds: &[&[u8]] = &[
        br#"<?xml version="1.0"?><rss version="2.0"><channel><title>T</title><item><title>A &amp; B</title><link>http://x/1</link><pubDate>Mon, 02 Jan 2006 15:04:05 GMT</pubDate><description><![CDATA[<p>hi</p>]]></description></item></channel></rss>"#,
        br#"<feed xmlns="http://www.w3.org/2005/Atom"><title type="html">x</title><entry><id>1</id><updated>2024-01-01T00:00:00Z</updated><link rel="alternate" href="/a"/><content type="xhtml"><div>y</div></content></entry></feed>"#,
        br#"{"version":"https://jsonfeed.org/version/1.1","title":"j","items":[{"id":"1","content_html":"<b>x</b>"}]}"#,
        br#"<opml version="2.0"><body><outline text="a"><outline type="rss" xmlUrl="http://x/f"/></outline></body></opml>"#,
    ];
    let base = url::Url::parse("http://example.org/").unwrap();
    smoke("feeds", seeds, |b| {
        let _ = alouette_feeds::parse(b, Some(&base));
        let t = text(b);
        let _ = alouette_feeds::parse_opml(&t);
        let _ = alouette_feeds::parse_date(&t);
        let _ = alouette_feeds::xml::parse(&t);
    });
}

#[test]
fn html() {
    let seeds: &[&[u8]] = &[
        b"<!doctype html><html><head><base href='/b/'><title>t</title></head><body><article><h1>H</h1><p>Some <a href='x'>link</a> &amp; <img src='i.png' alt='a'></p><table><tr><td>1<td>2</table><pre>\tcode</pre><ul><li>one<ol><li>two</ol></ul></article></body></html>",
        b"<div><div><div><blockquote><blockquote><p>deep</p></blockquote></blockquote></div></div></div><script>alert(1)</script><style>p{}</style>",
    ];
    smoke("html", seeds, |b| {
        let t = text(b);
        let _ = alouette_html::Page::parse(&t, "https://example.org/a/");
        let _ = alouette_html::Page::parse_reader(&t, "not a url");
    });
}

#[test]
fn mail_messages() {
    let seeds: &[&[u8]] = &[
        b"From: =?utf-8?q?J=C3=B6rg?= <j@x.org>\r\nTo: a@b, \"C, D\" <c@d>\r\nSubject: =?utf-8?b?aGVsbG8=?=\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"XX\"\r\n\r\n--XX\r\nContent-Type: text/plain; charset=iso-8859-1\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\ncaf=E9=\r\n soft\r\n--XX\r\nContent-Type: text/html\r\nContent-Transfer-Encoding: base64\r\n\r\nPGI+aGk8L2I+\r\n--XX\r\nContent-Type: application/pdf; name=a.pdf\r\nContent-Disposition: attachment\r\n\r\nJVBERg==\r\n--XX--\r\n",
        b"Subject: plain\n\nbody\n",
    ];
    smoke("mail", seeds, |b| {
        let _ = alouette_mail::message::parse(b);
        let _ = alouette_mail::message::parse_addresses(&text(b));
        let _ = proto_imap::parse::tokens(b);
        let _ = proto_imap::parse::literal_len(b);
        let _ = proto_imap::decode_mutf7(&text(b));
    });
}

#[test]
fn imap_responses() {
    let seeds: &[&[u8]] = &[
        b"* 12 FETCH (UID 7 FLAGS (\\Seen $Junk) INTERNALDATE \"17-Jul-1996 02:44:25 -0700\" RFC822.SIZE 4286 ENVELOPE (NIL \"subj\" ((\"N\" NIL \"a\" \"b.c\")) NIL NIL NIL NIL NIL NIL \"<id@x>\") BODY[] {5}\r\nhello)\r\n",
        b"* LIST (\\HasNoChildren \\Sent) \"/\" \"&AMk-l&AOk-ments envoy&AOk-s\"\r\n",
        b"A1 OK [CAPABILITY IMAP4rev1 IDLE] done\r\n",
    ];
    smoke("imap", seeds, |b| {
        let _ = proto_imap::parse::tokens(b);
    });
}

#[test]
fn calendars_and_contacts() {
    let seeds: &[&[u8]] = &[
        b"BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Paris\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:1\r\nDTSTART;TZID=Europe/Paris:20240101T090000\r\nDURATION:PT1H30M\r\nRRULE:FREQ=WEEKLY;BYDAY=MO,WE;COUNT=10\r\nEXDATE:20240108T090000\r\nSUMMARY:Stand\\, up\r\n long line folded\r\nATTENDEE;CN=\"A\";PARTSTAT=NEEDS-ACTION:mailto:a@b\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
        b"BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ada Lovelace\r\nN:Lovelace;Ada;;;\r\nEMAIL;TYPE=work:ada@x.org\r\nTEL:+1 555\r\nADR:;;1 Road;Town;;;UK\r\nPHOTO;ENCODING=b:AAAA\r\nEND:VCARD\r\n",
        br#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:response><d:href>/cal/1.ics</d:href><d:propstat><d:prop><d:getetag>"e"</d:getetag><c:calendar-data>BEGIN:VCALENDAR</c:calendar-data></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"#,
    ];
    smoke("pim", seeds, |b| {
        let t = text(b);
        let cal = alouette_pim::event::Calendar::parse(&t);
        // Expanding a hostile RRULE must stay bounded too.
        for ev in cal.events.iter().take(4) {
            let _ = format!("{ev:?}");
        }
        let _ = alouette_pim::Contact::parse_all(&t);
        let _ = alouette_pim::dav::parse_multistatus(&t);
        for line in t.lines().take(8) {
            if let Some(r) = alouette_pim::rrule::RRule::parse(line.trim_start_matches("RRULE:")) {
                let start = jiff::civil::date(2026, 1, 5).at(9, 0, 0, 0);
                let _ = r.expand(start, None, jiff::civil::date(2036, 1, 1).at(0, 0, 0, 0));
            }
        }
        let _ = alouette_pim::event::parse_datetime(&t);
        let _ = alouette_pim::event::parse_duration(&t);
        for line in t.lines().take(50) {
            let _ = alouette_pim::line::parse_line(line);
        }
    });
}

#[test]
fn chat_news_and_small_protocols() {
    let seeds: &[&[u8]] = &[
        b"@time=2024-01-01T00:00:00Z;msgid=a\\sb :nick!user@host PRIVMSG #chan :\x02bold\x02 \x0304,12colour\x03 \x01ACTION waves\x01\r\n",
        b":irc.x 005 me CHANTYPES=# PREFIX=(ov)@+ NETWORK=X :are supported\r\n",
        b"3000\tRe: subject\t\"A\" <a@b>\tMon, 02 Jan 2006 15:04:05 +0000\t<m@x>\t<r@x>\t1234\t20\tXref: x\r\n",
        b"iWelcome\tfake\t(NULL)\t0\r\n1Docs\t/docs\tgopher.example\t70\r\n7Search\t/s\tg.example\t70\r\n.\r\n",
        b"# Gem\n=> gemini://x/ link\n* item\n> quote\n```alt\npre\n```\n",
        b"20 text/gemini; charset=utf-8\r\n",
        b"type=file;size=12;modify=20240101000000; a.txt\r\n",
        b"-rw-r--r--   1 owner group        1234 Jan  1 12:00 file name.txt\r\n",
        b"227 Entering Passive Mode (127,0,0,1,4,1)\r\n229 Entering Extended Passive Mode (|||6446|)\r\n",
        b"15169 | 8.8.8.0/24 | US | arin | 2023-12-28 | GOOGLE, US\nReferralServer: whois://whois.ripe.net\n",
        b"\xff\xfb\x01\xff\xfa\x18\x01\xff\xf0hello\xff\xfd\x1f\r\n",
    ];
    smoke("irc", seeds, |b| {
        let t = text(b);
        for line in t.split('\n').take(64) {
            let _ = proto_irc::Message::parse(line);
            let _ = proto_nntp::Overview::parse(line);
            let _ = proto_gemini::Header::parse(line);
            let _ = proto_ftp::parse_mlsd(line);
            let _ = proto_ftp::parse_list(line);
            let _ = proto_ftp::parse_pasv(line);
            let _ = proto_ftp::parse_epsv(line);
        }
        let _ = proto_irc::client::decode(b);
        let _ = proto_gopher::parse_menu(&t);
        let _ = proto_gopher::GopherUrl::parse(&t);
        let _ = proto_gemini::gemtext::parse(&t);
        let _ = proto_gemini::parse_url(&t);
        let _ = proto_whois::parse_cymru(&t);
        let _ = proto_whois::referral(&t);
        let mut telnet = proto_telnet::Telnet::new("xterm", 80, 24);
        let _ = telnet.receive(b);
    });
}

#[test]
fn serve_input() {
    let seeds: &[&[u8]] = &[
        b"\x1b[A\x1b[1;5C\x1b[200~pasted\x1b[201~\x1bOP\x1b[<0;10;5M\x1b[<0;10;5m\x1b[M !!\x03\x7fa\xc3\xa9",
        b"\x1b[15~\x1b[3;2~\x1b\x1b[Z\r\n\t",
    ];
    let mut parser = alouette_serve::input::Parser::new();
    smoke("serve-input", seeds, |b| {
        // Feed in random-sized pieces: a key's bytes can straddle SSH packets.
        let mut rest = b;
        while !rest.is_empty() {
            let n = (rest[0] as usize % 7 + 1).min(rest.len());
            let _ = parser.feed(&rest[..n]);
            rest = &rest[n..];
        }
    });
}
