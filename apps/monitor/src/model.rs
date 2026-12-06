// SPDX-License-Identifier: AGPL-3.0-only
//! Monitor's data (TASK-062, FR-034, PRD § 8 *Monitor*), pure and
//! host-tested; `main.rs` fetches it and draws it.
//!
//! - **Processes:** every service with its description, state, memory, CPU %
//!   (from two samples a second apart; "—" until there are two) and
//!   restarts; sorted by any column, either way.
//! - **Boot:** each stage's time and its share of the boot, the firmware's
//!   own times apart from ours.
//! - **Faults:** newest first; one expands to its details.
//! - **Log:** filtered by service and level, kept to the last 2,000 lines.

use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proc {
    pub name: String,
    pub description: String,
    pub state: String,
    pub pid: u32,
    pub restarts: u32,
    pub mem_bytes: u64,
    /// CPU time so far, ns.
    pub cpu_ns: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Name,
    State,
    Memory,
    Cpu,
    Restarts,
}

/// One row as shown: the process and its CPU % (None until a second sample).
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub proc: Proc,
    pub cpu_pct: Option<f32>,
}

#[derive(Debug)]
pub struct Processes {
    last: Vec<Proc>,
    last_ns: u64,
    pub rows: Vec<Row>,
    pub sort: Column,
    pub descending: bool,
}

impl Default for Processes {
    fn default() -> Processes {
        Processes { last: Vec::new(), last_ns: 0, rows: Vec::new(), sort: Column::Cpu, descending: true }
    }
}

impl Processes {
    /// A new sample taken at `now_ns`.
    pub fn sample(&mut self, procs: Vec<Proc>, now_ns: u64) {
        let dt = now_ns.saturating_sub(self.last_ns);
        self.rows = procs
            .iter()
            .map(|p| {
                let before = self.last.iter().find(|q| q.name == p.name && q.pid == p.pid);
                let cpu_pct = before
                    .filter(|_| dt > 0 && self.last_ns != 0)
                    .map(|q| (p.cpu_ns.saturating_sub(q.cpu_ns) as f64 * 100.0 / dt as f64).min(100.0) as f32);
                Row { proc: p.clone(), cpu_pct }
            })
            .collect();
        self.last = procs;
        self.last_ns = now_ns;
        self.order();
    }

    /// Clicking a column's header: sort by it, or turn the order around.
    pub fn sort_by(&mut self, c: Column) {
        if self.sort == c {
            self.descending = !self.descending;
        } else {
            self.sort = c;
            self.descending = matches!(c, Column::Memory | Column::Cpu | Column::Restarts);
        }
        self.order();
    }

    fn order(&mut self) {
        let (c, desc) = (self.sort, self.descending);
        self.rows.sort_by(|a, b| {
            let o = match c {
                Column::Name => a.proc.name.cmp(&b.proc.name),
                Column::State => a.proc.state.cmp(&b.proc.state),
                Column::Memory => a.proc.mem_bytes.cmp(&b.proc.mem_bytes),
                Column::Cpu => a.cpu_pct.unwrap_or(-1.0).total_cmp(&b.cpu_pct.unwrap_or(-1.0)),
                Column::Restarts => a.proc.restarts.cmp(&b.proc.restarts),
            };
            let o = if desc { o.reverse() } else { o };
            o.then_with(|| a.proc.name.cmp(&b.proc.name))
        });
    }
}

/// "12.3 MiB", "640 KiB".
pub fn bytes(b: u64) -> String {
    if b >= 1 << 20 {
        alloc::format!("{:.1} MiB", b as f64 / (1u64 << 20) as f64)
    } else {
        alloc::format!("{} KiB", b.div_ceil(1024))
    }
}

/// One network's counts as Monitor shows them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NetRow {
    pub name: String,
    pub rx_frames: u64,
    pub rx_bytes: u64,
    pub rx_dropped: u64,
    pub tx_frames: u64,
    pub tx_bytes: u64,
    pub tx_dropped: u64,
}

impl NetRow {
    /// "eth0: in 1,234 packets, 1.2 MiB · out 567 packets, 89 KiB · dropped 0 in, 0 out".
    pub fn words(&self) -> String {
        alloc::format!(
            "{}: in {} packets, {} · out {} packets, {} · dropped {} in, {} out",
            self.name,
            self.rx_frames,
            bytes(self.rx_bytes),
            self.tx_frames,
            bytes(self.tx_bytes),
            self.rx_dropped,
            self.tx_dropped
        )
    }
}

/// The Network tab (TASK-186): each network's counts, and the bytes a
/// second in and out over the last minute (every network together), sampled
/// only while the tab is shown.
#[derive(Clone, Debug, Default)]
pub struct Net {
    pub rows: Vec<NetRow>,
    /// (in, out) bytes a second, oldest first, at most `NET_HISTORY`.
    pub history: Vec<(f64, f64)>,
    last: Option<(u64, u64, u64)>,
}

/// How many samples the Network graph holds (a second each).
pub const NET_HISTORY: usize = 60;

impl Net {
    /// A new reading at `now_ns`: the rows, and the rate since the last.
    pub fn sample(&mut self, rows: Vec<NetRow>, now_ns: u64) {
        let rx: u64 = rows.iter().map(|r| r.rx_bytes).sum();
        let tx: u64 = rows.iter().map(|r| r.tx_bytes).sum();
        if let Some((t, r0, t0)) = self.last
            && now_ns > t
        {
            let secs = (now_ns - t) as f64 / 1e9;
            if self.history.len() == NET_HISTORY {
                self.history.remove(0);
            }
            self.history.push((rx.saturating_sub(r0) as f64 / secs, tx.saturating_sub(t0) as f64 / secs));
        }
        self.last = Some((now_ns, rx, tx));
        self.rows = rows;
    }

    /// Hidden: the next showing starts its graph again (nothing is sampled
    /// while it isn't seen).
    pub fn forget(&mut self) {
        *self = Net::default();
    }
}

/// "3.2 %", or "—" before the second sample.
pub fn cpu(p: Option<f32>) -> String {
    p.map_or(String::from("—"), |v| alloc::format!("{v:.1} %"))
}

/// The boot, stage by stage.
#[derive(Clone, Debug, PartialEq)]
pub struct Boot {
    /// Our stages: name, ms from B0, and the span before it (ms).
    pub stages: Vec<(String, f64, f64)>,
    pub total_ms: f64,
    /// The firmware's own times (F0 reset end, F1 loader start), when the FPDT has them.
    pub firmware: Option<(f64, f64)>,
    /// The firmware's vendor ("HP"), when the bootloader passed it on.
    pub vendor: String,
}

impl Boot {
    /// From (stage, ms) pairs as conductor's timeline gives them.
    pub fn of(stages: &[(String, f64)]) -> Boot {
        let f = |n: &str| stages.iter().find(|(s, _)| s == n).map(|(_, ms)| *ms);
        let firmware = f("F0").zip(f("F1"));
        let mut ours: Vec<(String, f64, f64)> = Vec::new();
        let mut last = 0.0;
        for (name, ms) in stages.iter().filter(|(n, _)| !n.starts_with('F')) {
            ours.push((name.clone(), *ms, (ms - last).max(0.0)));
            last = *ms;
        }
        let total_ms = ours.last().map_or(0.0, |s| s.1);
        Boot { stages: ours, total_ms, firmware, vendor: String::new() }
    }

    /// The same, naming the firmware's maker.
    pub fn with_vendor(mut self, vendor: &str) -> Boot {
        self.vendor = String::from(vendor);
        self
    }

    /// A stage's span as a share of the whole boot (0..=1): its meter.
    pub fn share(&self, i: usize) -> f32 {
        if self.total_ms <= 0.0 { 0.0 } else { (self.stages[i].2 / self.total_ms) as f32 }
    }

    /// "Firmware (HP) 4.1 s · Freally OS 1.2 s" when the firmware's times are
    /// known (TASK-073), its maker in brackets when the bootloader said.
    pub fn summary(&self) -> String {
        let secs = |ms: f64| alloc::format!("{:.1} s", ms / 1000.0);
        let maker = if self.vendor.is_empty() { String::new() } else { alloc::format!(" ({})", self.vendor) };
        match self.firmware {
            Some((_, f1)) => alloc::format!("Firmware{maker} {} · Freally OS {}", secs(f1), secs(self.total_ms)),
            None if self.vendor.is_empty() => {
                alloc::format!("Freally OS {} (this firmware doesn't report its own time)", secs(self.total_ms))
            }
            None => alloc::format!(
                "Freally OS {} (the {} firmware doesn't report its own time)",
                secs(self.total_ms),
                self.vendor
            ),
        }
    }
}

/// The log, as Monitor keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub ms: f64,
    pub service: String,
    pub level: u8,
    pub msg: String,
}

pub const LOG_KEEP: usize = 2000;

#[derive(Debug, Default)]
pub struct Log {
    pub lines: Vec<Line>,
    /// Only this service, if any.
    pub service: Option<String>,
    /// Only this level and above.
    pub min_level: u8,
}

impl Log {
    pub fn push(&mut self, l: Line) {
        if self.lines.len() == LOG_KEEP {
            self.lines.remove(0);
        }
        self.lines.push(l);
    }

    /// The lines the filter lets through, oldest first.
    pub fn shown(&self) -> Vec<&Line> {
        self.lines
            .iter()
            .filter(|l| l.level >= self.min_level && self.service.as_ref().is_none_or(|s| *s == l.service))
            .collect()
    }

    /// The services seen, for the filter's choices.
    pub fn services(&self) -> Vec<String> {
        let mut s: Vec<String> = self.lines.iter().map(|l| l.service.clone()).collect();
        s.sort();
        s.dedup();
        s
    }
}

/// One row of Devices (TASK-075): where the device is, what it is, and the
/// driver that took it ("—" when none has yet).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceRow {
    pub at: String,
    pub what: String,
    pub driver: String,
}

/// Devices, as Monitor shows them: first what isn't on PCI (the firmware's
/// framebuffer, the PS/2 controller, the serial ports), then every PCI
/// function by address. `bound` is devmgr's (device, driver) list; `pci` is
/// each function's address and what it is.
pub fn device_rows(pci: &[(String, String)], bound: &[(String, String)]) -> Vec<DeviceRow> {
    let driver = |at: &str| bound.iter().find(|(d, _)| d == at).map_or(String::from("—"), |(_, dr)| dr.clone());
    let platform = |d: &str| match d {
        "framebuffer" => "The screen the firmware set up",
        "PS/2 controller" => "Keyboard and mouse controller (8042)",
        d if d.starts_with("COM") => "Serial port",
        _ => "Device",
    };
    let mut rows: Vec<DeviceRow> = bound
        .iter()
        .filter(|(d, _)| !pci.iter().any(|(at, _)| at == d))
        .map(|(d, dr)| DeviceRow { at: d.clone(), what: String::from(platform(d)), driver: dr.clone() })
        .collect();
    rows.extend(pci.iter().map(|(at, what)| DeviceRow { at: at.clone(), what: what.clone(), driver: driver(at) }));
    rows
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaultRow {
    pub seq: u64,
    pub service: String,
    pub kind: String,
    pub message: String,
    pub rip: u64,
    pub addr: u64,
    pub frames: Vec<u64>,
    /// Filed at boot from the last-panic page: the last boot stopped here (TASK-074).
    pub last_boot: bool,
}

/// What a fault row says expanded.
pub fn fault_details(f: &FaultRow) -> Vec<String> {
    let mut out = alloc::vec![
        if f.last_boot {
            alloc::format!("{} in {} (#{}): the last boot stopped here", f.kind, f.service, f.seq)
        } else {
            alloc::format!("{} in {} (#{})", f.kind, f.service, f.seq)
        },
        f.message.clone(),
        alloc::format!("at {:#x}, touching {:#x}", f.rip, f.addr),
    ];
    for (i, a) in f.frames.iter().enumerate() {
        out.push(alloc::format!("  {i:>2}  {a:#018x}"));
    }
    out
}

/// The bytes of lines the test door's state may carry: a message holds
/// 64 KiB, and the rest of the state rides with them.
pub const STATE_LINES_BYTES: usize = 48 * 1024;

/// The newest of `lines` whose wire form (each with its 4-byte length) fits
/// in `max` bytes, oldest first: a long log's state still fits a message.
pub fn newest_that_fit(lines: &[String], max: usize) -> &[String] {
    let mut size = 0;
    let mut from = lines.len();
    while from > 0 && size + lines[from - 1].len() + 4 <= max {
        from -= 1;
        size += lines[from].len() + 4;
    }
    &lines[from..]
}

#[cfg(test)]
mod tests;
