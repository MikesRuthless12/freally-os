// SPDX-License-Identifier: AGPL-3.0-only
//! Processes: an address space, a handle table, threads, and the grants that
//! say what the process may ask the kernel for (TASK-024/027).

use crate::mm::aspace::AddressSpace;
use crate::obj::handles::{Handle, Table};
use crate::obj::{Header, Object, ObjectRef, signal};
use crate::sched::{self, ThreadRef};
use crate::sync::SpinLock;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU32, Ordering};
use fcore_abi::{FErr, rights, well_known};

pub struct Process {
    pub pid: u32,
    pub name: [u8; 32],
    pub header: Header,
    pub inner: SpinLock<Inner>,
    /// Port ranges `ioport_grant` opened (the scheduler reads them on every switch).
    pub io: SpinLock<Vec<(u16, u16)>>,
}

pub struct Inner {
    pub handles: Table,
    pub aspace: Arc<AddressSpace>,
    pub threads: Vec<ThreadRef>,
    pub exit_code: Option<i64>,
    pub grants: u32,
}

static NEXT_PID: AtomicU32 = AtomicU32::new(1);

impl Process {
    pub fn name(&self) -> &str {
        let n = self.name.iter().position(|&b| b == 0).unwrap_or(32);
        core::str::from_utf8(&self.name[..n]).unwrap_or("?")
    }
}

/// A new, empty process with its own address space; it holds handles to itself
/// and to its address space (well_known::SELF_PROCESS and SELF_ASPACE).
pub fn create(name: &str, grants: u32) -> Result<ObjectRef, FErr> {
    let aspace = AddressSpace::new()?;
    let mut n = [0u8; 32];
    n[..name.len().min(32)].copy_from_slice(&name.as_bytes()[..name.len().min(32)]);
    let p = Arc::new(Object::Process(Process {
        pid: NEXT_PID.fetch_add(1, Ordering::Relaxed),
        name: n,
        header: Header::new(),
        inner: SpinLock::new(Inner {
            handles: Table::new(),
            aspace: aspace.clone(),
            threads: Vec::new(),
            exit_code: None,
            grants,
        }),
        io: SpinLock::new(Vec::new()),
    }));
    let me = as_process(&p)?;
    let mut inner = me.inner.lock();
    // The process's handle to itself is weak in spirit: it can't keep itself alive
    // past exit, because exit clears every handle.
    inner.handles.add_at(
        well_known::SELF_PROCESS,
        Handle { object: p.clone(), rights: rights::READ | rights::MANAGE | rights::WAIT },
    )?;
    inner.handles.add_at(
        well_known::SELF_ASPACE,
        Handle { object: Arc::new(Object::AddressSpace(aspace)), rights: rights::MAP | rights::READ | rights::WRITE },
    )?;
    drop(inner);
    Ok(p)
}

pub fn as_process(o: &ObjectRef) -> Result<&Process, FErr> {
    match &**o {
        Object::Process(p) => Ok(p),
        _ => Err(FErr::WrongType),
    }
}

/// The address space a thread's process runs in.
pub fn aspace_of(o: &ObjectRef) -> Option<Arc<AddressSpace>> {
    as_process(o).ok().map(|p| p.inner.lock().aspace.clone())
}

/// The process the current thread belongs to.
pub fn current() -> Option<ObjectRef> {
    sched::current()?.process.lock().clone()
}

/// ktest builds only: lets a test pause `terminate` right after handles are
/// cleared and before `sched::kill`, exposing the window where a running
/// thread on another CPU could see its own handle table vanish while alive.
#[cfg(feature = "ktest")]
static TERMINATE_GAP_NS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
#[cfg(feature = "ktest")]
static TERMINATE_GAPS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// Ends a process: every handle closed and every thread killed. Its threads
/// unwind and end on their way back to user mode (the caller's included);
/// the last one out tells waiters (`thread_gone`), so "ended" means nothing
/// of it still runs.
pub fn terminate(o: &ObjectRef, code: i64) {
    let Ok(p) = as_process(o) else { return };
    let (threads, handles) = {
        let mut inner = p.inner.lock();
        if inner.exit_code.is_some() {
            return;
        }
        inner.exit_code = Some(code);
        for t in &inner.threads {
            t.mark_dying();
        }
        (inner.threads.clone(), core::mem::take(&mut inner.handles))
    };
    // Closed outside the lock: closing runs objects' own clean-up.
    drop(handles);
    #[cfg(feature = "ktest")]
    {
        let gap = TERMINATE_GAP_NS.load(Ordering::Acquire);
        if gap != 0 {
            TERMINATE_GAPS.fetch_add(1, Ordering::AcqRel);
            let until = crate::arch::cpu::rdtsc() + crate::time::ns_to_ticks(gap);
            while crate::arch::cpu::rdtsc() < until {
                core::hint::spin_loop();
            }
        }
    }
    if threads.is_empty() {
        p.header.update(0, signal::TERMINATED);
    }
    for t in &threads {
        sched::kill(t);
    }
}

/// A thread of a process ended (from `sched::exit_current`). The last one
/// out ends the process: exit code 0 if nothing set one, every handle closed,
/// waiters told.
pub fn thread_gone(t: &ThreadRef) {
    let Some(o) = t.process.lock().clone() else { return };
    let Ok(p) = as_process(&o) else { return };
    let handles = {
        let mut inner = p.inner.lock();
        inner.threads.retain(|x| !Arc::ptr_eq(x, t));
        if !inner.threads.is_empty() {
            return;
        }
        inner.exit_code.get_or_insert(0);
        core::mem::take(&mut inner.handles)
    };
    drop(handles);
    p.header.update(0, signal::TERMINATED);
}

crate::ktest!(proc_terminate_marks_threads_dying_before_clearing_handles, {
    use core::sync::atomic::{AtomicBool, AtomicU64};
    static READY: AtomicBool = AtomicBool::new(false);
    static DONE: AtomicBool = AtomicBool::new(false);
    static SAW_STRIPPED_ALIVE: AtomicBool = AtomicBool::new(false);
    static BEFORE_GAPS: AtomicU64 = AtomicU64::new(0);

    extern "C" fn worker(arg: u64) {
        // SAFETY: Box::into_raw of a cloned ObjectRef passed by this ktest.
        let p = unsafe { *alloc::boxed::Box::from_raw(arg as *mut ObjectRef) };
        READY.store(true, Ordering::Release);
        let give_up = crate::arch::cpu::rdtsc() + crate::time::ns_to_ticks(2_000_000_000);
        let before = BEFORE_GAPS.load(Ordering::Acquire);
        while TERMINATE_GAPS.load(Ordering::Acquire) == before && crate::arch::cpu::rdtsc() < give_up {
            core::hint::spin_loop();
        }
        let has_aspace = as_process(&p)
            .ok()
            .is_some_and(|pr| pr.inner.lock().handles.get(well_known::SELF_ASPACE, rights::MAP).is_ok());
        if !has_aspace && !sched::dying() {
            SAW_STRIPPED_ALIVE.store(true, Ordering::SeqCst);
        }
        drop(p);
        DONE.store(true, Ordering::Release);
    }

    let n = crate::smp::online();
    if n < 2 {
        crate::klog!("    skipped: one CPU (this test needs -smp 2 or more)");
        return Ok(());
    }
    let here = {
        let _irq = crate::arch::cpu::IrqOff::new();
        crate::smp::this().index as usize
    };
    let p = create("term-race", 0)?;
    let arg = alloc::boxed::Box::into_raw(alloc::boxed::Box::new(p.clone())) as u64;
    let t = sched::create("term-worker", sched::Class::Normal, worker, arg, false)?;
    *t.process.lock() = Some(p.clone());
    as_process(&p)?.inner.lock().threads.push(t.clone());
    READY.store(false, Ordering::SeqCst);
    DONE.store(false, Ordering::SeqCst);
    SAW_STRIPPED_ALIVE.store(false, Ordering::SeqCst);
    BEFORE_GAPS.store(TERMINATE_GAPS.load(Ordering::Acquire), Ordering::Release);
    TERMINATE_GAP_NS.store(5_000_000, Ordering::Release);
    sched::pin(&t, (here + 1) % n);
    sched::start(&t);
    let give_up = crate::arch::cpu::rdtsc() + crate::time::ns_to_ticks(2_000_000_000);
    while !READY.load(Ordering::Acquire) && crate::arch::cpu::rdtsc() < give_up {
        sched::sleep_ns(100_000);
    }
    terminate(&p, -9);
    TERMINATE_GAP_NS.store(0, Ordering::Release);
    let give_up = crate::arch::cpu::rdtsc() + crate::time::ns_to_ticks(2_000_000_000);
    while (!DONE.load(Ordering::Acquire) || !t.is_dead()) && crate::arch::cpu::rdtsc() < give_up {
        sched::sleep_ns(1_000_000);
    }
    if !DONE.load(Ordering::Acquire) {
        Err("term-worker never finished")
    } else if SAW_STRIPPED_ALIVE.load(Ordering::SeqCst) {
        Err("a terminated process's thread saw SELF_ASPACE gone while still alive (not dying)")
    } else {
        Ok(())
    }
});
