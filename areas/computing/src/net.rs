//! Addresses in the internet, version 4 and 6, and the numbers of ports and answers.
use crate::{list, rule};
use quod_area::{Cx, No, Out, R, say};
use quod_expr::Expr;
use quod_num::Int;
use std::net::{Ipv4Addr, Ipv6Addr};

/// `192.168.1.7`: four numbers up to 255. A zero in front is refused, since some programs read it in base 8.
pub fn v4(t: &str) -> Option<u32> {
    t.trim().parse::<Ipv4Addr>().ok().map(u32::from)
}
fn dots(n: u32) -> String {
    Ipv4Addr::from(n).to_string()
}
fn mask(p: u32) -> u32 {
    if p == 0 { 0 } else { u32::MAX << (32 - p) }
}
/// `/24`, `24`, `255.255.255.0`.
fn prefix_of(t: &str) -> Option<u32> {
    let t = t.trim();
    if let Some(m) = v4(t) {
        return (m.leading_ones() + m.trailing_zeros() == 32 || m == u32::MAX).then(|| m.leading_ones());
    }
    let t = t.strip_prefix('/').or_else(|| t.strip_prefix("slash ")).unwrap_or(t);
    t.parse::<u32>().ok().filter(|p| *p <= 32 && !t.starts_with('+'))
}
pub fn address(t: &str) -> Option<Expr> {
    v4(t).map(|n| Expr::str(&dots(n)))
}
pub fn is_address(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| v4(t).is_some())
}
/// Address and length of the net: `192.168.1.7/24`, `10.0.0.0 255.0.0.0`, `10.0.0.1 mask 255.0.0.0`.
fn net(t: &str) -> Option<(u32, u32)> {
    let t = t.trim().to_lowercase();
    let (a, p) = t.split_once('/').or_else(|| t.split_once(' ').filter(|(_, p)| p.contains('.')))?;
    let p = ["with", "subnet", "netmask", "mask"].iter().fold(p.trim(), |p, w| p.strip_prefix(w).unwrap_or(p).trim());
    Some((v4(a)?, prefix_of(p)?))
}
pub fn network(t: &str) -> Option<Expr> {
    net(t).map(|(a, p)| Expr::str(&format!("{}/{p}", dots(a))))
}
pub fn is_network(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| net(t).is_some())
}
/// Bare in the question it has to have both parts, or it could be the number of a version.
pub fn bare(t: &str) -> Option<Expr> {
    let e = network(t).or_else(|| address(t)).or_else(|| t.contains("::").then(|| v6(t).map(|a| Expr::str(&a.to_string()))).flatten())?;
    Some(Expr::call("InternetAddress", vec![e]))
}
pub fn formed(e: &Expr) -> bool {
    e.args().len() == 1 && e.args()[0].as_str().is_some_and(|t| net(t).is_some() || v4(t).is_some() || v6(t).is_some())
}
pub fn prefix(t: &str) -> Option<Expr> {
    // More than 32 is understood, and refused with a sentence
    let long = || t.trim().strip_prefix('/')?.parse::<i64>().ok().filter(|p| (33..=128).contains(p));
    prefix_of(t).map(i64::from).or_else(long).map(Expr::from)
}
pub fn is_prefix(e: &Expr) -> bool {
    e.as_i64().is_some_and(|p| (0..=128).contains(&p))
}
fn hosts(p: u32) -> u64 {
    match p { 32 => 1, 31 => 2, _ => (1u64 << (32 - p)) - 2 }
}
fn part(e: &Expr) -> (u32, u32) {
    e.as_str().and_then(net).unwrap_or((0, 32))
}
fn how_few(cx: &mut Cx, p: u32) {
    match p {
        31 => cx.note("With 31 bits both addresses are used, for the two ends of one line (RFC 3021)"),
        32 => cx.note("With 32 bits the net is one single address"),
        _ => cx.note("The first address names the network and the last one reaches all of it, so two are not for devices. A router takes one more"),
    }
}
pub fn subnet(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, p) = part(&a[0]);
    let (first, last) = (n & mask(p), n | !mask(p));
    how_few(cx, p);
    let t = |n: u32| Expr::str(&dots(n));
    let (lo, hi) = if p >= 31 { (first, last) } else { (first + 1, last - 1) };
    let mut v = vec![rule("network", Expr::str(&format!("{}/{p}", dots(first)))), rule("mask", t(mask(p))), rule("first device", t(lo)), rule("last device", t(hi))];
    if p < 31 { v.push(rule("broadcast", t(last))) }
    v.extend([rule("addresses", Expr::from(1i64 << (32 - p))), rule("for devices", Expr::from(hosts(p) as i64))]);
    Ok(Out::Done(list(v)))
}
pub fn host_count(cx: &mut Cx, a: &[Expr]) -> R {
    let p = short(cx, &a[0])?;
    how_few(cx, p);
    Ok(Out::Done(Expr::from(hosts(p) as i64)))
}
pub fn address_count(cx: &mut Cx, a: &[Expr]) -> R {
    let p = short(cx, &a[0])?;
    if p < 31 { cx.note(say!("For devices there are {n}: the first address names the network and the last one reaches all of it", n = hosts(p).to_string())) }
    Ok(Out::Done(Expr::from(1i64 << (32 - p))))
}
/// A prefix of version 4.
fn short(cx: &Cx, e: &Expr) -> R<u32> {
    match e.as_i64() { Some(p @ 0..=32) => Ok(p as u32), _ => cx.refuse(No::Input, "An address of version 4 has 32 bits, so its networks end at /32. Networks of version 6 go to /128: ask with the address, as in 2001:db8::/48") }
}
pub fn mask_text(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::str(&dots(mask(short(cx, &a[0])?)))))
}
pub fn prefix_for(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64().filter(|n| *n >= 1) else { return cx.refuse(No::Input, "Say for how many devices, at least one") };
    let Some(p) = (0..=30).rev().find(|p| hosts(*p) as i64 >= n) else { return cx.refuse(No::Input, "There are not so many addresses in version 4 of the internet") };
    cx.note("The smallest net with room for so many devices. The router needs an address too: count it");
    Ok(Out::Done(list(vec![rule("prefix", Expr::str(&format!("/{p}"))), rule("mask", Expr::str(&dots(mask(p)))), rule("room for", Expr::from(hosts(p) as i64))])))
}
pub fn contains(cx: &mut Cx, a: &[Expr]) -> R {
    let ((n, p), x) = (part(&a[1]), a[0].as_str().and_then(v4).unwrap_or(0));
    cx.note(say!("The net goes from {a} to {b}", a = dots(n & mask(p)), b = dots(n | !mask(p))));
    Ok(Out::Done(Expr::sym(if n & mask(p) == x & mask(p) { "True" } else { "False" })))
}
pub fn split(cx: &mut Cx, a: &[Expr]) -> R {
    let ((n, p), k) = (part(&a[0]), short(cx, &a[1])?);
    if k <= p {
        return cx.refuse(No::Input, say!("The parts have to be smaller than the net: a number above {p}", p = p as i64));
    }
    if k - p > 10 {
        return cx.refuse(No::Unsupported, "These are more than 1024 parts. Ask for fewer");
    }
    Ok(Out::Done(list((0..1u32 << (k - p)).map(|i| Expr::str(&format!("{}/{k}", dots((n & mask(p)) + (((i as u64) << (32 - k)) as u32))))).collect())))
}
/// The nets with a purpose of their own, from the IANA registry of special-purpose addresses.
const SPECIAL: &[(&str, &str)] = &[
    ("255.255.255.255/32", "broadcast: reaches all devices of the net you are in"), ("0.0.0.0/8", "this network; 0.0.0.0 itself stands for no address or for every one"), ("10.0.0.0/8", "private: used inside homes and companies, not reachable from the internet"), ("172.16.0.0/12", "private: used inside homes and companies, not reachable from the internet"),
    ("192.168.0.0/16", "private: used inside homes and companies, not reachable from the internet"), ("127.0.0.0/8", "loopback: this computer itself"), ("169.254.0.0/16", "link-local: the device gave itself this address because nobody else did"), ("100.64.0.0/10", "shared: between an internet provider and its customers"),
    ("192.0.2.0/24", "for examples in texts"), ("198.51.100.0/24", "for examples in texts"), ("203.0.113.0/24", "for examples in texts"), ("198.18.0.0/15", "for measuring devices"), ("192.0.0.0/24", "for protocols"), ("224.0.0.0/4", "multicast: to all who listen"), ("240.0.0.0/4", "reserved"),
];
/// The blocks of the registry of version 6 that people meet, the narrow ones first.
const SPECIAL6: &[(&str, u32, &str)] = &[
    ("::1", 128, "loopback: this computer itself"), ("::", 128, "no address: stands for every one of this computer"), ("::ffff:0:0", 96, "an address of version 4, written as one of version 6"), ("64:ff9b::", 96, "for translation between version 4 and version 6"),
    ("2001:db8::", 32, "for examples in texts"), ("3fff::", 20, "for examples in texts"), ("fc00::", 7, "private (unique local): used inside homes and companies, not reachable from the internet"), ("fe80::", 10, "link-local: reaches only the devices on the same line, and every device gives itself one"),
    ("ff00::", 8, "multicast: to all who listen"), ("2000::", 3, "public: an address of the internet"),
];
pub fn long_sort_of(_: &mut Cx, a: &[Expr]) -> R {
    let x = a[0].as_str().and_then(v6).map_or(0, u128::from);
    let hit = SPECIAL6.iter().find(|s| v6(s.0).is_some_and(|n| (x ^ u128::from(n)).leading_zeros() >= s.1));
    Ok(Out::Done(Expr::str(hit.map_or("reserved: not given to anybody", |s| s.2))))
}
pub fn sort_of(_: &mut Cx, a: &[Expr]) -> R {
    let x = a[0].as_str().and_then(v4).unwrap_or(0);
    let hit = SPECIAL.iter().find(|s| net(s.0).is_some_and(|(n, p)| n & mask(p) == x & mask(p)));
    Ok(Out::Done(Expr::str(hit.map_or("public: an address of the internet", |s| s.1))))
}
pub fn as_number(cx: &mut Cx, a: &[Expr]) -> R {
    let x = a[0].as_str().and_then(v4).unwrap_or(0);
    cx.note("The four numbers are the digits of one number in base 256");
    Ok(Out::Done(list(vec![rule("number", Expr::from(x as i64)), rule("in base 16", Expr::str(&format!("{x:08X}"))), rule("in base 2", Expr::str(&x.to_be_bytes().map(|b| format!("{b:08b}")).join(".")))])))
}
pub fn from_number(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].as_i64().and_then(|n| u32::try_from(n).ok()) { Some(n) => Ok(Out::Done(Expr::str(&dots(n)))), None => cx.refuse(No::Input, "An address is a number from 0 to 4294967295") }
}

// ---------- version 6 ----------

pub fn v6(t: &str) -> Option<Ipv6Addr> {
    t.trim().trim_start_matches('[').trim_end_matches(']').parse().ok()
}
pub fn long_address(t: &str) -> Option<Expr> {
    v6(t).map(|a| Expr::str(&a.to_string()))
}
pub fn is_long(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| v6(t).is_some())
}
fn full(a: Ipv6Addr) -> String {
    a.segments().map(|s| format!("{s:04x}")).join(":")
}
pub fn expand(_: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::str(&full(a[0].as_str().and_then(v6).unwrap_or(Ipv6Addr::UNSPECIFIED)))))
}
pub fn shorten(_: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::str(&a[0].as_str().and_then(v6).unwrap_or(Ipv6Addr::UNSPECIFIED).to_string())))
}
fn net6(t: &str) -> Option<(Ipv6Addr, u32)> {
    let (a, p) = t.trim().split_once('/')?;
    Some((v6(a)?, p.trim().parse().ok().filter(|p| *p <= 128)?))
}
pub fn long_network(t: &str) -> Option<Expr> {
    net6(t).map(|(a, p)| Expr::str(&format!("{a}/{p}")))
}
pub fn is_long_network(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| net6(t).is_some())
}
pub fn long_subnet(_: &mut Cx, a: &[Expr]) -> R {
    let (n, p) = a[0].as_str().and_then(net6).unwrap_or((Ipv6Addr::UNSPECIFIED, 128));
    let (n, m) = (u128::from(n), if p == 0 { 0 } else { u128::MAX << (128 - p) });
    let t = |n: u128| Expr::str(&Ipv6Addr::from(n).to_string());
    Ok(Out::Done(list(vec![rule("network", Expr::str(&format!("{}/{p}", Ipv6Addr::from(n & m)))), rule("first address", t(n & m)), rule("last address", t(n | !m)), rule("addresses", Expr::int(Int::from(2).pow(u64::from(128 - p))))])))
}

// ---------- what numbers stand for ----------

static STATUS: &str = include_str!("../data/status.txt");
static PORTS: &str = include_str!("../data/ports.txt");
fn rows(t: &'static str) -> impl Iterator<Item = (i64, &'static str, &'static str)> {
    t.lines().filter_map(|l| { let mut c = l.split('\t'); Some((c.next()?.parse().ok()?, c.next()?, c.next()?)) })
}
pub fn status(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].as_i64().unwrap_or(0);
    if n == 418 {
        return cx.refuse(No::Unsupported, "418 has no meaning: the registry of IANA keeps it unused, because of a joke of the 1st of April 1998 (RFC 2324), where a teapot that is asked for coffee answers I'm a teapot");
    }
    let Some((_, name, says)) = rows(STATUS).find(|r| r.0 == n) else { return cx.refuse(No::Unsupported, say!("{n} is no answer of a web server that the registry of IANA lists", n)) };
    let sort = ["about the way there", "it went well", "look somewhere else", "a fault in the question", "a fault of the server"][((n / 100 - 1).clamp(0, 4)) as usize];
    Ok(Out::Done(Expr::str(&if says.is_empty() { format!("{n} {name}: {sort}") } else { format!("{n} {name}: {says}") })))
}
pub fn port(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].as_i64().unwrap_or(-1);
    if !(0..=65535).contains(&n) {
        return cx.refuse(No::Input, "A port is a number from 0 to 65535");
    }
    let Some((_, _, says)) = rows(PORTS).find(|r| r.0 == n) else { return cx.refuse(No::Unsupported, say!("Port {n} is not among the usual ones that are kept here", n)) };
    cx.note("What the port is meant for. A program may use any other one");
    Ok(Out::Done(Expr::str(says)))
}
fn service_row(t: &str) -> Option<(i64, &'static str, &'static str)> {
    let low = t.trim().to_lowercase();
    rows(PORTS).find(|r| r.1.split(',').any(|n| n == low))
}
pub fn service(t: &str) -> Option<Expr> {
    service_row(t).map(|_| Expr::str(&t.trim().to_lowercase()))
}
pub fn is_service(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| service_row(t).is_some())
}
pub fn port_of(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((n, _, says)) = a[0].as_str().and_then(service_row) else { return cx.refuse(No::Unsupported, "This service is not among the usual ones that are kept here") };
    cx.note(says);
    Ok(Out::Done(Expr::from(n)))
}
/// The mask with every bit turned round.
pub fn wildcard(cx: &mut Cx, a: &[Expr]) -> R {
    let p = short(cx, &a[0])?;
    Ok(Out::Done(Expr::str(&Ipv4Addr::from(u32::MAX.checked_shr(p).unwrap_or(0)).to_string())))
}
pub fn valid(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("").trim();
    let good = v4(t).is_some() || v6(t).is_some();
    if !good {
        cx.note("An address has four numbers from 0 to 255 with points between, such as 192.168.1.7, or up to eight groups of hexadecimal digits with colons, such as 2001:db8::1");
    }
    Ok(Out::Done(Expr::bool(good)))
}
