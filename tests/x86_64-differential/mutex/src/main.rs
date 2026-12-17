//! Mutex/atomics lowering (x86-64 wrong-code regression). Single-threaded unless noted.
use std::sync::{Mutex, Arc, Condvar};
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicU8, AtomicBool, AtomicUsize, Ordering::*};
use std::hint::black_box as bb;
struct D<'a>(&'a AtomicU32);
impl Drop for D<'_> { fn drop(&mut self) { self.0.fetch_add(1, SeqCst); } }
fn mk(c: &AtomicU32) -> D<'_> { D(c) }
#[inline(never)] fn temp_drop(m: &Mutex<bool>) { *m.lock().unwrap() = true; }
#[inline(never)] fn temp_drop2(c: &AtomicU32) -> u32 { let _ = mk(c); mk(c).0.load(SeqCst) }
fn main() {
    let a = AtomicU32::new(5);
    println!("swap {} now {}", a.swap(bb(0), Release), a.load(SeqCst));
    println!("cas ok {:?} now {}", a.compare_exchange(bb(0), bb(1), Acquire, Relaxed), a.load(SeqCst));
    println!("cas fail {:?} now {}", a.compare_exchange(bb(0), bb(9), Acquire, Relaxed), a.load(SeqCst));
    println!("cas weak {:?}", (0..3).map(|_| a.compare_exchange_weak(1, 1, SeqCst, Relaxed)).collect::<Vec<_>>());
    println!("fetch_add {} {} fetch_sub {} fetch_or {} fetch_and {} fetch_xor {} fetch_max {} fetch_min {} now {}",
        a.fetch_add(bb(3), Relaxed), a.fetch_add(1, SeqCst), a.fetch_sub(2, AcqRel), a.fetch_or(0x10, SeqCst), a.fetch_and(0x1f, SeqCst), a.fetch_xor(0xff, SeqCst), a.fetch_max(1000, SeqCst), a.fetch_min(3, SeqCst), a.load(SeqCst));
    let a64 = AtomicU64::new(u64::MAX - 1); println!("u64 swap {} cas {:?} add {} now {}", a64.swap(7, SeqCst), a64.compare_exchange(7, 1 << 40, SeqCst, SeqCst), a64.fetch_add(1, SeqCst), a64.load(SeqCst));
    let a8 = AtomicU8::new(250); println!("u8 add {} swap {} cas {:?} now {}", a8.fetch_add(10, SeqCst), a8.swap(3, SeqCst), a8.compare_exchange(3, 4, SeqCst, SeqCst), a8.load(SeqCst));
    let ab = AtomicBool::new(false); println!("bool swap {} cas {:?} or {} now {}", ab.swap(true, SeqCst), ab.compare_exchange(true, false, SeqCst, SeqCst), ab.fetch_or(true, SeqCst), ab.load(SeqCst));
    let au = AtomicUsize::new(1); println!("usize upd {:?} now {}", au.fetch_update(SeqCst, SeqCst, |x| Some(x * 10)), au.load(SeqCst));
    let c = AtomicU32::new(0); let v = temp_drop2(&c); println!("temp drops loaded {v} total {}", c.load(SeqCst));
    let m = Mutex::new(false);
    temp_drop(&m); let ok = m.try_lock().is_ok(); let val = *m.lock().unwrap(); println!("after temp guard: try_lock ok {ok} val {val}");
    { let g = m.lock().unwrap(); println!("held: try_lock ok {}", m.try_lock().is_ok()); drop(g); }
    println!("released: try_lock ok {}", m.try_lock().is_ok());
    for i in 0..3 { *m.lock().unwrap() = i % 2 == 0; } println!("loop guards: try_lock ok {}", m.try_lock().is_ok());
    // threaded: guard dropped in another thread
    let m2 = Arc::new(Mutex::new(0u32)); let mm = m2.clone();
    std::thread::spawn(move || { *mm.lock().unwrap() += 1; }).join().unwrap();
    let ok = m2.try_lock().is_ok(); let val = *m2.lock().unwrap(); println!("thread temp guard: try_lock ok {ok} val {val}");
    let pair = Arc::new((Mutex::new(false), Condvar::new())); let p2 = pair.clone();
    let h = std::thread::spawn(move || { *p2.0.lock().unwrap() = true; p2.1.notify_one(); });
    h.join().unwrap();
    println!("after notify thread: try_lock ok {}", pair.0.try_lock().is_ok());

    // contended path: worker blocks on a mutex main holds for 50 ms
    let m3 = Arc::new(Mutex::new(0u32)); let mm3 = m3.clone();
    let g = m3.lock().unwrap();
    let h = std::thread::spawn(move || { *mm3.lock().unwrap() += 5; });
    std::thread::sleep(std::time::Duration::from_millis(50));
    drop(g);
    h.join().unwrap();
    let ok = m3.try_lock().is_ok(); println!("contended: try_lock ok {ok} val {}", *m3.lock().unwrap());
    // condvar wait while worker contends (libcabi shape), with a watchdog
    std::thread::spawn(|| { std::thread::sleep(std::time::Duration::from_secs(3)); println!("WATCHDOG: hung"); std::process::exit(3); });
    let pair = Arc::new((Mutex::new(false), Condvar::new())); let p2 = pair.clone();
    let mut g = pair.0.lock().unwrap();
    std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(20)); *p2.0.lock().unwrap() = true; p2.1.notify_one(); });
    while !*g { g = pair.1.wait(g).unwrap(); }
    drop(g);
    println!("condvar contended ok");
}
