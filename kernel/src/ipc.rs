// SPDX-License-Identifier: AGPL-3.0-only
//! Channels, events and waits (TASK-028).
//!
//! - A channel is two ends; each end reads what the other writes. A message is
//!   at most 65,536 bytes and 16 handles; handles are moved (they need TRANSFER).
//! - A read that's too small fails with `BufferTooSmall` and leaves the message.
//! - Closing an end tells the other (`PEER_CLOSED`); writing to a closed peer
//!   fails with `PeerClosed`.
//! - Waits block until a signal or a deadline; `channel_call` writes, then waits
//!   for the reply, waking the server first so it runs next.

use crate::obj::handles::Handle;
use crate::obj::{Header, signal};
use crate::sched;
use crate::sync::SpinLock;
use alloc::collections::VecDeque;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};
use fcore_abi::FErr;

pub const MAX_BYTES: usize = 65_536;
pub const MAX_HANDLES: usize = 16;
/// Messages waiting in one direction before writes fail with `Busy`.
pub const MAX_QUEUED: usize = 4096;

pub struct Message {
    pub bytes: Vec<u8>,
    pub handles: Vec<Handle>,
}

/// A message's bytes are wiped when it goes (delivered, or dropped with its
/// channel): what passes through the kernel (a home's key on its way to
/// ffs, a password on its way to accounts) isn't left in freed heap (FR-046).
impl Drop for Message {
    fn drop(&mut self) {
        for b in self.bytes.iter_mut() {
            // SAFETY: a valid byte of the message.
            unsafe { core::ptr::write_volatile(b, 0) };
        }
    }
}

struct Pair {
    /// `inbox[i]`: what end `i` reads.
    inbox: [SpinLock<VecDeque<Message>>; 2],
    headers: [Header; 2],
    closed: [AtomicBool; 2],
}

pub struct ChannelEnd {
    pair: Arc<Pair>,
    side: usize,
}

impl ChannelEnd {
    pub fn header(&self) -> &Header {
        &self.pair.headers[self.side]
    }
}

impl Drop for ChannelEnd {
    fn drop(&mut self) {
        self.pair.closed[self.side].store(true, Ordering::Release);
        self.pair.headers[1 - self.side].update(signal::WRITABLE, signal::PEER_CLOSED);
    }
}

pub fn channel_pair() -> (ChannelEnd, ChannelEnd) {
    let pair = Arc::new(Pair {
        inbox: [SpinLock::new(VecDeque::new()), SpinLock::new(VecDeque::new())],
        headers: [Header::new(), Header::new()],
        closed: [AtomicBool::new(false), AtomicBool::new(false)],
    });
    pair.headers[0].update(0, signal::WRITABLE);
    pair.headers[1].update(0, signal::WRITABLE);
    (ChannelEnd { pair: pair.clone(), side: 0 }, ChannelEnd { pair, side: 1 })
}

pub fn write(end: &ChannelEnd, msg: Message) -> Result<(), FErr> {
    if msg.bytes.len() > MAX_BYTES || msg.handles.len() > MAX_HANDLES {
        return Err(FErr::InvalidArgs);
    }
    let peer = 1 - end.side;
    if end.pair.closed[peer].load(Ordering::Acquire) {
        return Err(FErr::PeerClosed);
    }
    {
        let mut q = end.pair.inbox[peer].lock();
        if q.len() >= MAX_QUEUED {
            return Err(FErr::Busy);
        }
        q.push_back(msg);
    }
    end.pair.headers[peer].update(0, signal::READABLE);
    Ok(())
}

/// ktest builds only: how long `read` lingers between taking the last
/// message and saying the queue is empty, and how often it has: a test opens
/// the window a write can land in, and lands one there.
#[cfg(feature = "ktest")]
static READ_GAP_NS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
#[cfg(feature = "ktest")]
static READ_GAPS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// Reads one message if it fits `max_bytes` and `max_handles`; otherwise
/// `Err((BufferTooSmall, bytes, handles))` says what it needs.
pub fn read(end: &ChannelEnd, max_bytes: usize, max_handles: usize) -> Result<Message, (FErr, usize, usize)> {
    let mut q = end.pair.inbox[end.side].lock();
    let Some(m) = q.front() else {
        drop(q);
        // A write's READABLE can come after its message was taken (it sets
        // READABLE once it has let go of the queue): nothing here, so not
        // readable, or a waiter on it would never sleep.
        settle_readable(end);
        let peer_gone = end.pair.closed[1 - end.side].load(Ordering::Acquire);
        return Err((if peer_gone { FErr::PeerClosed } else { FErr::ShouldWait }, 0, 0));
    };
    if m.bytes.len() > max_bytes || m.handles.len() > max_handles {
        return Err((FErr::BufferTooSmall, m.bytes.len(), m.handles.len()));
    }
    let m = q.pop_front().expect("checked above");
    let empty = q.is_empty();
    drop(q);
    if empty {
        #[cfg(feature = "ktest")]
        {
            let gap = READ_GAP_NS.load(Ordering::Acquire);
            if gap != 0 {
                READ_GAPS.fetch_add(1, Ordering::AcqRel);
                let until = crate::arch::cpu::rdtsc() + crate::time::ns_to_ticks(gap);
                while crate::arch::cpu::rdtsc() < until {
                    core::hint::spin_loop();
                }
            }
        }
        settle_readable(end);
    }
    Ok(m)
}

/// READABLE as the queue now is: cleared, then set again if a message is
/// there. A write can land between a read's look and the clear, and its
/// READABLE would go with ours, its message sitting unsignalled until another
/// came; a write after the second look sets READABLE itself. No lock is held
/// across a signal.
fn settle_readable(end: &ChannelEnd) {
    end.pair.headers[end.side].update(signal::READABLE, 0);
    if !end.pair.inbox[end.side].lock().is_empty() {
        end.pair.headers[end.side].update(0, signal::READABLE);
    }
}

/// Waits for any of `signals` on `h`; returns what was observed, or `TimedOut`
/// when `deadline` (TSC ticks; u64::MAX is forever) passes first.
pub fn wait_one(h: &Header, signals: u32, deadline: u64) -> Result<u32, FErr> {
    loop {
        let me = sched::current().ok_or(FErr::BadState)?;
        h.waiters.lock().push(me.clone());
        // Blocked before the check: a signal set after it wakes us (TASK-036).
        sched::prepare_wait();
        let now = h.get();
        if now & signals != 0 {
            sched::cancel_wait();
            h.waiters.lock().retain(|t| !Arc::ptr_eq(t, &me));
            return Ok(now);
        }
        if deadline != u64::MAX && crate::arch::cpu::rdtsc() >= deadline {
            sched::cancel_wait();
            h.waiters.lock().retain(|t| !Arc::ptr_eq(t, &me));
            return Err(FErr::TimedOut);
        }
        sched::wait(deadline);
        h.waiters.lock().retain(|t| !Arc::ptr_eq(t, &me));
        // Killed: unwind (the thread ends on its way back to user mode).
        if sched::dying() {
            return Err(FErr::BadState);
        }
    }
}

/// Waits on several headers; returns the index of the first satisfied.
pub fn wait_many(items: &[(&Header, u32)], deadline: u64) -> Result<usize, FErr> {
    loop {
        let me = sched::current().ok_or(FErr::BadState)?;
        for (h, _) in items {
            h.waiters.lock().push(me.clone());
        }
        sched::prepare_wait();
        let hit = items.iter().position(|(h, s)| h.get() & s != 0);
        let timed_out = deadline != u64::MAX && crate::arch::cpu::rdtsc() >= deadline;
        if hit.is_none() && !timed_out {
            sched::wait(deadline);
        } else {
            sched::cancel_wait();
        }
        for (h, _) in items {
            h.waiters.lock().retain(|t| !Arc::ptr_eq(t, &me));
        }
        if let Some(i) = hit.or_else(|| items.iter().position(|(h, s)| h.get() & s != 0)) {
            return Ok(i);
        }
        if sched::dying() {
            return Err(FErr::BadState);
        }
        if deadline != u64::MAX && crate::arch::cpu::rdtsc() >= deadline {
            return Err(FErr::TimedOut);
        }
    }
}

/// Writes `msg`, then waits for and returns the reply.
pub fn call(
    end: &ChannelEnd,
    msg: Message,
    max_bytes: usize,
    max_handles: usize,
    deadline: u64,
) -> Result<Message, (FErr, usize, usize)> {
    // A handoff: the server, woken by the write, runs as soon as we yield,
    // with no timer forced to preempt us; then wait for its reply.
    sched::handoff(|| write(end, msg)).map_err(|e| (e, 0, 0))?;
    sched::yield_now();
    loop {
        match read(end, max_bytes, max_handles) {
            Err((FErr::ShouldWait, _, _)) => {
                wait_one(end.header(), signal::READABLE | signal::PEER_CLOSED, deadline).map_err(|e| (e, 0, 0))?;
            }
            other => return other,
        }
    }
}

ktest!(ipc_messages_arrive_and_peer_closed_is_reported, {
    let (a, b) = channel_pair();
    write(&a, Message { bytes: alloc::vec![1, 2, 3], handles: Vec::new() })?;
    if b.header().get() & signal::READABLE == 0 {
        return Err("the reader wasn't signalled");
    }
    match read(&b, 2, 0) {
        Err((FErr::BufferTooSmall, 3, 0)) => {}
        _ => return Err("a too-small read didn't say what it needs"),
    }
    let m = read(&b, 64, 0).map_err(|_| "read")?;
    if m.bytes != [1, 2, 3] {
        return Err("the bytes changed in flight");
    }
    if read(&b, 64, 0).err().map(|e| e.0) != Some(FErr::ShouldWait) {
        return Err("an empty channel didn't say ShouldWait");
    }
    drop(a);
    if b.header().get() & signal::PEER_CLOSED == 0 {
        return Err("closing an end didn't signal PEER_CLOSED");
    }
    if write(&b, Message { bytes: Vec::new(), handles: Vec::new() }).err() != Some(FErr::PeerClosed) {
        return Err("writing to a closed peer didn't fail with PeerClosed");
    }
    Ok(())
});

ktest!(ipc_limits_are_enforced, {
    let (a, _b) = channel_pair();
    let big = Message { bytes: alloc::vec![0; MAX_BYTES + 1], handles: Vec::new() };
    if write(&a, big).err() != Some(FErr::InvalidArgs) {
        return Err("a message over 64 KiB was accepted");
    }
    let ev: crate::obj::ObjectRef = Arc::new(crate::obj::Object::Event(Header::new()));
    let many = (0..=MAX_HANDLES).map(|_| Handle { object: ev.clone(), rights: 0 }).collect();
    if write(&a, Message { bytes: Vec::new(), handles: many }).err() != Some(FErr::InvalidArgs) {
        return Err("a message with more than 16 handles was accepted");
    }
    if Arc::strong_count(&ev) != 1 {
        return Err("a refused message kept its handles");
    }
    for _ in 0..MAX_QUEUED {
        write(&a, Message { bytes: alloc::vec![0], handles: Vec::new() })?;
    }
    if write(&a, Message { bytes: alloc::vec![0], handles: Vec::new() }).err() != Some(FErr::Busy) {
        return Err("a full channel took another message");
    }
    Ok(())
});

ktest!(ipc_handles_move_with_their_message, {
    let (a, b) = channel_pair();
    let ev: crate::obj::ObjectRef = Arc::new(crate::obj::Object::Event(Header::new()));
    let h = Handle { object: ev.clone(), rights: fcore_abi::rights::WAIT | fcore_abi::rights::TRANSFER };
    write(&a, Message { bytes: alloc::vec![1], handles: alloc::vec![h] })?;
    if Arc::strong_count(&ev) != 2 {
        return Err("the message doesn't hold the handle it carries");
    }
    // A reader with no room for the handle is told what it needs; the message stays.
    if read(&b, 64, 0).err() != Some((FErr::BufferTooSmall, 1, 1)) {
        return Err("a reader with no room for a handle wasn't told");
    }
    let m = read(&b, 64, 1).map_err(|_| "the message was lost")?;
    if m.handles.len() != 1 || !Arc::ptr_eq(&m.handles[0].object, &ev) {
        return Err("the handle didn't arrive as the same object");
    }
    if m.handles[0].rights != fcore_abi::rights::WAIT | fcore_abi::rights::TRANSFER {
        return Err("the handle's rights changed in transit");
    }
    drop(m);
    if Arc::strong_count(&ev) != 1 {
        return Err("a read message left a reference behind");
    }
    Ok(())
});

/// `cargo xtask bench ipc`: kernel threads ping-pong over a channel pair.
pub fn bench() -> u64 {
    use core::sync::atomic::AtomicU64;
    static RTT: AtomicU64 = AtomicU64::new(0);
    static ENDS: core::sync::atomic::AtomicPtr<(ChannelEnd, ChannelEnd)> =
        core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());
    extern "C" fn server(_: u64) {
        // SAFETY: set (to a leaked pair) before this thread starts.
        let (_, b) = unsafe { &*ENDS.load(Ordering::Acquire) };
        loop {
            match read(b, 64, 0) {
                Ok(m) => {
                    let _ = write(b, m);
                }
                Err((FErr::ShouldWait, _, _)) => {
                    let _ = wait_one(b.header(), signal::READABLE | signal::PEER_CLOSED, u64::MAX);
                }
                Err(_) => return,
            }
        }
    }
    ENDS.store(alloc::boxed::Box::leak(alloc::boxed::Box::new(channel_pair())), Ordering::Release);
    // Both on this CPU: the bench is the handoff's round trip, not an IPI's.
    let _ = sched::pin_current(0);
    if let Ok(t) = sched::create("bench-server", sched::Class::Interactive, server, 0, false) {
        sched::pin(&t, 0);
        sched::start(&t);
    }
    // SAFETY: as above.
    let (a, _) = unsafe { &*ENDS.load(Ordering::Acquire) };
    let mut samples = alloc::vec![0u64; 10_000];
    crate::arch::cpu::interrupts_on();
    for s in samples.iter_mut() {
        let t0 = crate::arch::cpu::rdtsc();
        let _ = call(a, Message { bytes: alloc::vec![7; 16], handles: Vec::new() }, 64, 0, u64::MAX);
        *s = crate::arch::cpu::rdtsc() - t0;
    }
    crate::arch::cpu::interrupts_off();
    samples.sort_unstable();
    let median = crate::time::ticks_to_ns(samples[samples.len() / 2]);
    RTT.store(median, Ordering::Relaxed);
    median
}

ktest!(ipc_a_message_written_as_the_last_is_read_stays_readable, {
    use core::sync::atomic::{AtomicPtr, AtomicU64};
    // The reader takes one message per wake, as the logger takes its new
    // clients. A writer on another CPU sends one, then a second exactly
    // while `read` is between taking the first and saying the queue is
    // empty (its ktest gap, 50 µs here). `read` once cleared READABLE there
    // on the empty queue it had seen, and the second sat unsignalled until
    // another came (the crash test's logger, 93 s). Fails after a second.
    const ROUNDS: u64 = 50;
    static ENDS: AtomicPtr<(ChannelEnd, ChannelEnd)> = AtomicPtr::new(core::ptr::null_mut());
    static READ: AtomicU64 = AtomicU64::new(0);
    static DONE: AtomicBool = AtomicBool::new(false);
    fn after(ns: u64) -> u64 {
        crate::arch::cpu::rdtsc() + crate::time::ns_to_ticks(ns)
    }
    extern "C" fn writer(_: u64) {
        // SAFETY: set (to a leaked pair) before this thread starts.
        let (a, _) = unsafe { &*ENDS.load(Ordering::Acquire) };
        for i in 0..ROUNDS {
            let gaps = READ_GAPS.load(Ordering::Acquire);
            let _ = write(a, Message { bytes: alloc::vec![1], handles: Vec::new() });
            // The reader is in the gap of its read of the first: the second now.
            let give_up = after(1_000_000_000);
            while READ_GAPS.load(Ordering::Acquire) == gaps && crate::arch::cpu::rdtsc() < give_up {
                core::hint::spin_loop();
            }
            let _ = write(a, Message { bytes: alloc::vec![2], handles: Vec::new() });
            let give_up = after(2_000_000_000);
            while READ.load(Ordering::Acquire) < 2 * (i + 1) && crate::arch::cpu::rdtsc() < give_up {
                core::hint::spin_loop();
            }
            if READ.load(Ordering::Acquire) < 2 * (i + 1) {
                break;
            }
        }
        DONE.store(true, Ordering::Release);
    }
    let n = crate::smp::online();
    if n < 2 {
        klog!("    skipped: one CPU (this test needs -smp 2 or more)");
        return Ok(());
    }
    let here = {
        let _irq = crate::arch::cpu::IrqOff::new();
        crate::smp::this().index as usize
    };
    let ends: &'static (ChannelEnd, ChannelEnd) = alloc::boxed::Box::leak(alloc::boxed::Box::new(channel_pair()));
    ENDS.store(ends as *const _ as *mut _, Ordering::Release);
    READ.store(0, Ordering::SeqCst);
    DONE.store(false, Ordering::SeqCst);
    READ_GAP_NS.store(50_000, Ordering::Release);
    let t = sched::create("writer", sched::Class::Normal, writer, 0, false)?;
    sched::pin(&t, (here + 1) % n);
    sched::start(&t);
    let (_, b) = ends;
    let mut unsignalled = false;
    for _ in 0..2 * ROUNDS {
        if wait_one(b.header(), signal::READABLE | signal::PEER_CLOSED, after(1_000_000_000)).is_err() {
            // A second with no READABLE: was a message there all along?
            unsignalled = read(b, 8, 0).is_ok();
            break;
        }
        if read(b, 8, 0).is_ok() {
            READ.fetch_add(1, Ordering::Release);
        }
    }
    READ_GAP_NS.store(0, Ordering::Release);
    while !DONE.load(Ordering::Acquire) {
        sched::sleep_ns(1_000_000);
    }
    if unsignalled {
        Err("a message written as the last was read sat with READABLE clear (a second, unsignalled)")
    } else if READ.load(Ordering::SeqCst) != 2 * ROUNDS {
        Err("the reader waited a second with no message")
    } else {
        Ok(())
    }
});

ktest!(ipc_a_read_that_finds_nothing_clears_a_late_readable, {
    // `write` sets READABLE after it lets go of the queue: a reader on another
    // CPU can take its message and clear READABLE in between, and the write's
    // READABLE then lands on an empty queue. A waiter woken by it reads
    // nothing (ShouldWait) and waits again; were READABLE still set, that wait
    // would return at once, every time (fstd's `recv` spinning a CPU until the
    // next message came). The late READABLE set here by hand.
    let (a, b) = channel_pair();
    write(&a, Message { bytes: alloc::vec![1], handles: Vec::new() }).map_err(|_| "the write failed")?;
    read(&b, 8, 0).map_err(|_| "the read failed")?;
    b.header().update(0, signal::READABLE);
    if !matches!(read(&b, 8, 0), Err((FErr::ShouldWait, _, _))) {
        return Err("an empty channel gave something other than ShouldWait");
    }
    if b.header().get() & signal::READABLE != 0 {
        return Err("a read that found nothing left READABLE set: a waiter on it would never sleep");
    }
    Ok(())
});

ktest!(ipc_no_wake_is_lost_between_cpus, {
    use core::sync::atomic::{AtomicPtr, AtomicU64};
    // Two threads on two CPUs bat a signal back and forth: a wake that comes
    // between a waiter's check and its sleep, if lost, leaves one waiting
    // for a second (then the test fails, instead of hanging).
    const ROUNDS: u64 = 20_000;
    static PAIR: AtomicPtr<(Header, Header)> = AtomicPtr::new(core::ptr::null_mut());
    static LOST: AtomicU64 = AtomicU64::new(0);
    static DONE: AtomicBool = AtomicBool::new(false);
    fn second() -> u64 {
        crate::arch::cpu::rdtsc() + crate::time::ns_to_ticks(1_000_000_000)
    }
    extern "C" fn ponger(_: u64) {
        // SAFETY: set (to a leaked pair) before this thread starts.
        let (ping, pong) = unsafe { &*PAIR.load(Ordering::Acquire) };
        for _ in 0..ROUNDS {
            if wait_one(ping, signal::SIGNALED, second()).is_err() {
                LOST.fetch_add(1, Ordering::SeqCst);
                break;
            }
            ping.update(signal::SIGNALED, 0);
            pong.update(0, signal::SIGNALED);
        }
        DONE.store(true, Ordering::Release);
    }
    let n = crate::smp::online();
    if n < 2 {
        klog!("    skipped: one CPU (this test needs -smp 2 or more)");
        return Ok(());
    }
    let here = {
        let _irq = crate::arch::cpu::IrqOff::new();
        crate::smp::this().index as usize
    };
    let pair: &'static (Header, Header) =
        alloc::boxed::Box::leak(alloc::boxed::Box::new((Header::new(), Header::new())));
    PAIR.store(pair as *const _ as *mut _, Ordering::Release);
    LOST.store(0, Ordering::SeqCst);
    DONE.store(false, Ordering::SeqCst);
    let t = sched::create("ponger", sched::Class::Normal, ponger, 0, false)?;
    sched::pin(&t, (here + 1) % n);
    sched::start(&t);
    let (ping, pong) = pair;
    let start = crate::arch::cpu::rdtsc();
    for _ in 0..ROUNDS {
        ping.update(0, signal::SIGNALED);
        if wait_one(pong, signal::SIGNALED, second()).is_err() {
            LOST.fetch_add(1, Ordering::SeqCst);
            break;
        }
        pong.update(signal::SIGNALED, 0);
    }
    let ns = crate::time::ticks_to_ns(crate::arch::cpu::rdtsc() - start);
    while !DONE.load(Ordering::Acquire) {
        sched::sleep_ns(1_000_000);
    }
    klog!("    {} round trips between CPU {} and CPU {}: {} µs each", ROUNDS, here, (here + 1) % n, ns / ROUNDS / 1000);
    if LOST.load(Ordering::SeqCst) != 0 {
        Err("a wake between CPUs was lost (a wait sat out its full second)")
    } else {
        Ok(())
    }
});
