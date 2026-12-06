// SPDX-License-Identifier: AGPL-3.0-only
//! `cargo xtask showcase [tour]`: films the real OS. Every feature is shown in
//! Freally OS itself, never a mock-up (the fleet's rule).
//!
//! A tour (`showcase/tours/*.ron`) boots its flavour headless and runs steps:
//! `Record(ms: N)` films N ms, `Key(code: "KeyA")` presses a key (or a chord,
//! `"MetaLeft+KeyM"`, pressed in order and let go in reverse), `Type(text:
//! "ps\n")` types, filming each key as it lands, and `Wait(ms: N)` waits
//! without filming; `Swap(service: "desktop")` swaps that service's other
//! build in through the Brain (dev images; built before the VM starts, so the
//! film doesn't stall). `gpt: true` gives the VM Freally OS's own disk
//! (Welcome, accounts), fresh each time. `stopwatch: true` burns a stopwatch from power on into the
//! film (a measurement on the real footage, in Noto Sans Mono). Frames are QMP screendumps on a 30 fps clock (a slow
//! dump repeats the last frame, so the clock stays true); `ffmpeg` (a host tool)
//! makes the MP4 in `target/showcase/`. From Phase 3 the fleet cursor is drawn
//! by the OS, so it's in every frame.

use crate::run::VmOptions;
use crate::{build, pack, util};
use cdp_proto::qmp::{self, Qmp};
use fjson::Value;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

const FPS: u32 = 30;

#[derive(Debug, PartialEq)]
pub enum Step {
    Record(u64),
    Wait(u64),
    Key(String),
    Type(String),
    /// A service, and the build feature its swapped-in build is made with.
    Swap(String, Option<String>),
}

#[derive(Debug, PartialEq)]
pub struct Tour {
    pub name: String,
    pub flavour: String,
    pub steps: Vec<Step>,
    pub stopwatch: bool,
    pub gpt: bool,
}

/// Parses the small RON subset tours use: `Tour(name: "…", flavour: "…", steps: [Step(key: value), …])`.
pub fn parse(text: &str) -> Result<Tour, String> {
    let src: String = text.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n");
    let mut t = Tokens { s: src.as_bytes(), i: 0 };
    t.word("Tour")?;
    t.punct(b'(')?;
    let (mut name, mut flavour, mut steps, mut stopwatch, mut gpt) = (None, None, Vec::new(), false, false);
    while !t.peek(b')') {
        let key = t.ident()?;
        t.punct(b':')?;
        match key.as_str() {
            "name" => name = Some(t.string()?),
            "flavour" => flavour = Some(t.string()?),
            "stopwatch" => stopwatch = t.ident()? == "true",
            "gpt" => gpt = t.ident()? == "true",
            "steps" => {
                t.punct(b'[')?;
                while !t.peek(b']') {
                    let kind = t.ident()?;
                    t.punct(b'(')?;
                    let field = t.ident()?;
                    t.punct(b':')?;
                    let step = match (kind.as_str(), field.as_str()) {
                        ("Record", "ms") => Step::Record(t.number()?),
                        ("Wait", "ms") => Step::Wait(t.number()?),
                        ("Key", "code") => Step::Key(t.string()?),
                        ("Type", "text") => Step::Type(t.string()?),
                        ("Swap", "service") => {
                            let service = t.string()?;
                            let feature = if t.peek(b',') {
                                t.comma();
                                if t.ident()? != "feature" {
                                    return Err(String::from("Swap takes service and feature"));
                                }
                                t.punct(b':')?;
                                Some(t.string()?)
                            } else {
                                None
                            };
                            Step::Swap(service, feature)
                        }
                        _ => return Err(format!("unknown step {kind}({field}: …)")),
                    };
                    t.punct(b')')?;
                    steps.push(step);
                    t.comma();
                }
                t.punct(b']')?;
            }
            other => return Err(format!("unknown tour field {other:?}")),
        }
        t.comma();
    }
    t.punct(b')')?;
    Ok(Tour {
        name: name.ok_or("a tour needs a name")?,
        flavour: flavour.unwrap_or_else(|| "dev".into()),
        steps,
        stopwatch,
        gpt,
    })
}

struct Tokens<'a> {
    s: &'a [u8],
    i: usize,
}

impl Tokens<'_> {
    fn ws(&mut self) {
        while self.s.get(self.i).is_some_and(|c| c.is_ascii_whitespace()) {
            self.i += 1;
        }
    }
    fn peek(&mut self, c: u8) -> bool {
        self.ws();
        self.s.get(self.i) == Some(&c)
    }
    fn punct(&mut self, c: u8) -> Result<(), String> {
        if self.peek(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("expected {:?} at byte {}", c as char, self.i))
        }
    }
    fn comma(&mut self) {
        if self.peek(b',') {
            self.i += 1;
        }
    }
    fn ident(&mut self) -> Result<String, String> {
        self.ws();
        let start = self.i;
        while self.s.get(self.i).is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_') {
            self.i += 1;
        }
        if start == self.i {
            return Err(format!("expected a name at byte {start}"));
        }
        Ok(String::from_utf8_lossy(&self.s[start..self.i]).into_owned())
    }
    fn word(&mut self, w: &str) -> Result<(), String> {
        let got = self.ident()?;
        if got == w { Ok(()) } else { Err(format!("expected {w}, found {got}")) }
    }
    fn string(&mut self) -> Result<String, String> {
        self.punct(b'"')?;
        let start = self.i;
        while self.s.get(self.i).is_some_and(|&c| c != b'"') {
            self.i += 1;
        }
        // `\n` is Enter (a `Type` step's).
        let v = String::from_utf8_lossy(&self.s[start..self.i]).replace("\\n", "\n");
        self.punct(b'"')?;
        Ok(v)
    }
    fn number(&mut self) -> Result<u64, String> {
        self.ws();
        let start = self.i;
        while self.s.get(self.i).is_some_and(u8::is_ascii_digit) {
            self.i += 1;
        }
        std::str::from_utf8(&self.s[start..self.i])
            .ok()
            .and_then(|n| n.parse().ok())
            .ok_or_else(|| format!("expected a number at byte {start}"))
    }
}

/// One key event, down or up.
fn key_event(q: &mut Qmp, qcode: &str, down: bool) -> Result<(), String> {
    let ev = Value::obj([
        ("type", "key".into()),
        (
            "data",
            Value::obj([
                ("down", down.into()),
                ("key", Value::obj([("type", "qcode".into()), ("data", qcode.into())])),
            ]),
        ),
    ]);
    q.execute("input-send-event", Some(Value::obj([("events", Value::Arr(vec![ev]))]))).map(|_| ())
}

/// A key, or a chord (`"MetaLeft+KeyM"`): pressed in order, let go in reverse.
fn chord(q: &mut Qmp, spec: &str) -> Result<(), String> {
    let codes =
        spec.split('+').map(|c| qmp::qcode(c).ok_or_else(|| format!("no key {c}"))).collect::<Result<Vec<_>, _>>()?;
    for c in &codes {
        key_event(q, c, true)?;
    }
    for c in codes.iter().rev() {
        key_event(q, c, false)?;
    }
    Ok(())
}

/// The keys that type `c` on the US layout (shifted where it needs Shift).
fn keys_for(c: char) -> Option<String> {
    let plain = |k: &str| Some(k.to_string());
    let shifted = |k: &str| Some(format!("ShiftLeft+{k}"));
    match c {
        'a'..='z' => plain(&format!("Key{}", c.to_ascii_uppercase())),
        'A'..='Z' => shifted(&format!("Key{c}")),
        '0'..='9' => plain(&format!("Digit{c}")),
        ' ' => plain("Space"),
        '\n' => plain("Enter"),
        '-' => plain("Minus"),
        '_' => shifted("Minus"),
        '.' => plain("Period"),
        '/' => plain("Slash"),
        '=' => plain("Equal"),
        ',' => plain("Comma"),
        ';' => plain("Semicolon"),
        ':' => shifted("Semicolon"),
        _ => None,
    }
}

/// Films `ms` milliseconds into `frames/`, numbering from `next`.
fn record(q: &mut Qmp, frames: &Path, next: &mut u32, ms: u64) -> Result<(), String> {
    let start = Instant::now();
    let tick = Duration::from_secs_f64(1.0 / FPS as f64);
    let ticks = (ms * FPS as u64 / 1000) as u32;
    let first = *next;
    while *next < first + ticks {
        let path = frames.join(format!("{:05}.ppm", *next));
        q.execute("screendump", Some(Value::obj([("filename", path.display().to_string().into())])))?;
        *next += 1;
        // A dump slower than a tick fills the missed ticks with this frame.
        let due = ((start.elapsed().as_secs_f64() / tick.as_secs_f64()) as u32).min(ticks);
        while *next < first + due {
            std::fs::hard_link(&path, frames.join(format!("{:05}.ppm", *next))).map_err(|e| e.to_string())?;
            *next += 1;
        }
        let target = tick * (*next - first);
        if let Some(wait) = target.checked_sub(start.elapsed()) {
            std::thread::sleep(wait);
        }
    }
    Ok(())
}

pub fn film(tour: &Tour) -> Result<std::path::PathBuf, String> {
    let flavour = pack::parse_flavour(&tour.flavour)?;
    let out = util::target_dir().join("showcase");
    let frames = out.join(format!("{}-frames", tour.name));
    let _ = std::fs::remove_dir_all(&frames);
    std::fs::create_dir_all(&frames).map_err(|e| e.to_string())?;
    let built = build::build(flavour)?;
    // Each swap's build, made before the VM starts.
    let mut swaps = Vec::new();
    for step in &tour.steps {
        if let Step::Swap(service, feature) = step {
            swaps.push((service.clone(), crate::brain_swap::arguments(service, feature.as_deref())?));
        }
    }
    let mut o = VmOptions::new(flavour, &format!("showcase-{}", tour.name));
    o.headless = true;
    o.port_offset = 400;
    o.gpt = tour.gpt;
    let mut vm = if tour.gpt { crate::run::start_booted(&o, &built)? } else { crate::run::start_built(&o, &built)? };
    let result = (|| {
        let mut q = Qmp::connect(&o.qmp_socket(), Duration::from_secs(20))?;
        let mut next = 0u32;
        for step in &tour.steps {
            match step {
                Step::Record(ms) => record(&mut q, &frames, &mut next, *ms)?,
                Step::Wait(ms) => std::thread::sleep(Duration::from_millis(*ms)),
                Step::Key(code) => chord(&mut q, code)?,
                Step::Swap(service, _) => {
                    let args =
                        swaps.iter().find(|(s, _)| s == service).map(|(_, a)| a.clone()).ok_or("no swap built")?;
                    crate::brain_swap::send(service, args, o.port(2))?;
                }
                Step::Type(text) => {
                    for c in text.chars() {
                        chord(&mut q, &keys_for(c).ok_or_else(|| format!("can't type {c:?}"))?)?;
                        // A typist's pace, on film.
                        record(&mut q, &frames, &mut next, 110)?;
                    }
                }
            }
        }
        Ok::<u32, String>(next)
    })();
    let _ = vm.kill();
    let _ = vm.wait();
    let n = result?;
    let film = out.join(format!("{}.{FILM}", tour.name));
    encode(&frames, &film, n, tour.stopwatch)?;
    println!("showcase: {} → {} ({n} frames, {:.1} s at {FPS} fps)", tour.name, film.display(), n as f64 / FPS as f64);
    Ok(film)
}

/// `n` frames from `frames/` into `film`, then the frames removed.
fn encode(frames: &Path, film: &Path, n: u32, stopwatch: bool) -> Result<(), String> {
    // The firmware starts at a smaller mode: size the film to the last frame (the
    // OS's own mode) and fit earlier frames inside it, aspect kept.
    let last = std::fs::read(frames.join(format!("{:05}.ppm", n.saturating_sub(1)))).map_err(|e| e.to_string())?;
    let (w, h, _) = fimage::ppm::parse(&last)?;
    let mut fit = format!(
        "scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=0x{:06X}",
        fscreen::colours::BACKGROUND
    );
    if stopwatch {
        // Seconds since power on (the first frame), to the millisecond.
        let font = util::repo_root().join("assets/fonts/noto/NotoSansMono-Regular.ttf");
        fit.push_str(&format!(
            ",drawtext=fontfile='{}':text='%{{eif\\:t\\:d}}.%{{eif\\:mod(t*1000\\,1000)\\:d\\:3}} s since power on':x=w-tw-32:y=32:fontsize=36:fontcolor=white:box=1:boxcolor=0x000000AA:boxborderw=12",
            font.display()
        ));
    }
    util::run_ok(
        Command::new("ffmpeg")
            .args(["-loglevel", "error", "-y", "-framerate", &FPS.to_string(), "-i"])
            .arg(frames.join("%05d.ppm"))
            .args(["-vf", &fit])
            .args(ENCODE)
            .arg(film),
    )?;
    let _ = std::fs::remove_dir_all(frames);
    Ok(())
}

/// A VM filmed through its own QMP socket until told to stop: the CDP leg's
/// `--film` (TASK-187), so a spec's whole run, with its real test network
/// and update host, is the film.
pub struct Filmer {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    thread: std::thread::JoinHandle<u32>,
    frames: std::path::PathBuf,
}

impl Filmer {
    pub fn start(socket: &Path, frames: &Path) -> Result<Filmer, String> {
        let _ = std::fs::remove_dir_all(frames);
        std::fs::create_dir_all(frames).map_err(|e| e.to_string())?;
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (socket, dir, stopped) = (socket.to_path_buf(), frames.to_path_buf(), stop.clone());
        let thread = std::thread::spawn(move || {
            let mut next = 0u32;
            let Ok(mut q) = Qmp::connect(&socket, Duration::from_secs(20)) else { return 0 };
            // A second at a time, until stopped; a VM gone ends the film there.
            while !stopped.load(std::sync::atomic::Ordering::Relaxed) {
                if record(&mut q, &dir, &mut next, 1000).is_err() {
                    break;
                }
            }
            next
        });
        Ok(Filmer { stop, thread, frames: frames.to_path_buf() })
    }

    /// Stops filming and encodes what was filmed into `film`.
    pub fn finish(self, film: &Path) -> Result<u32, String> {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        let n = self.thread.join().map_err(|_| "the filmer stopped with a panic")?;
        if n == 0 {
            return Err(String::from("the filmer got no frame (no film socket?)"));
        }
        encode(&self.frames, film, n, false)?;
        Ok(n)
    }
}

/// How a film is encoded (the owner's choice, decisions-2026-12-05 § 4.13):
/// VP9, royalty-free to everyone under Google's VP9 patent licence, at a
/// quality that keeps text crisp (constant quality 24, no bitrate cap).
const ENCODE: &[&str] = &["-c:v", "libvpx-vp9", "-crf", "24", "-b:v", "0", "-row-mt", "1", "-pix_fmt", "yuv420p"];
/// The film's container: WebM, which every browser and Windows' own player plays.
pub const FILM: &str = "webm";

pub fn showcase_cmd(args: &[String]) -> Result<(), String> {
    let dir = util::repo_root().join("showcase/tours");
    let mut tours = Vec::new();
    for e in std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten() {
        if e.path().extension().is_some_and(|x| x == "ron") {
            let text = std::fs::read_to_string(e.path()).map_err(|e| e.to_string())?;
            tours.push(parse(&text).map_err(|err| format!("{}: {err}", e.path().display()))?);
        }
    }
    tours.sort_by(|a, b| a.name.cmp(&b.name));
    let wanted: Vec<&Tour> = tours.iter().filter(|t| args.first().is_none_or(|w| *w == t.name)).collect();
    if wanted.is_empty() {
        return Err(format!("no tour named {:?}", args.first()));
    }
    for t in wanted {
        film(t)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_tour() {
        let t = parse(
            "// a comment\nTour(\n  name: \"demo\",\n  flavour: \"e2e\",\n  steps: [Record(ms: 500), Key(code: \"KeyM\"), Wait(ms: 10),],\n)\n",
        )
        .unwrap();
        assert_eq!(t.name, "demo");
        assert_eq!(t.flavour, "e2e");
        assert_eq!(t.steps, vec![Step::Record(500), Step::Key("KeyM".into()), Step::Wait(10)]);
    }

    #[test]
    fn parses_chords_typing_and_the_stopwatch() {
        let t =
            parse("Tour(name: \"t\", stopwatch: true, steps: [Key(code: \"MetaLeft+KeyM\"), Type(text: \"ps\\n\")])")
                .unwrap();
        assert!(t.stopwatch);
        assert_eq!(t.steps, vec![Step::Key("MetaLeft+KeyM".into()), Step::Type("ps\n".into())]);
        assert_eq!(keys_for('A').as_deref(), Some("ShiftLeft+KeyA"));
        assert_eq!(keys_for('\n').as_deref(), Some("Enter"));
        assert!(keys_for('€').is_none());
        // Every tour in the repo parses, and types only what it can.
        for e in std::fs::read_dir(util::repo_root().join("showcase/tours")).unwrap().flatten() {
            let t = parse(&std::fs::read_to_string(e.path()).unwrap()).unwrap();
            for s in &t.steps {
                if let Step::Type(text) = s {
                    assert!(text.chars().all(|c| keys_for(c).is_some()), "{}: {text:?}", t.name);
                }
            }
        }
    }

    #[test]
    fn refuses_unknown_steps() {
        assert!(parse("Tour(name: \"x\", steps: [Dance(ms: 1)])").is_err());
    }
}

#[cfg(test)]
mod film_tests {
    /// The films are royalty-free (decisions-2026-12-05 § 4.13): VP9 in WebM,
    /// never H.264 or HEVC, whose patent pools charge.
    #[test]
    fn the_films_are_vp9_in_webm_never_a_pooled_codec() {
        let args = super::ENCODE.join(" ");
        assert!(args.contains("libvpx-vp9"), "{args}");
        for pooled in ["264", "265", "hevc", "avc"] {
            assert!(!args.contains(pooled), "{pooled} in {args}");
        }
        assert_eq!(super::FILM, "webm");
    }
}
