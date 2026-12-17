//! x86-64 differential probe for glibc-bound std paths (compare stdout with a rustc build).
use std::process::Command;
fn main() {
    println!("canon / {:?}", std::fs::canonicalize("/").map_err(|e| e.kind()));
    println!("canon . ok {}", std::fs::canonicalize(".").is_ok());
    // available_parallelism uses sched_getaffinity (versioned 2.3.4 vs 2.3.3 ABI).
    let n = std::thread::available_parallelism().map(|n| n.get());
    println!("parallelism ok {}", n.is_ok());
    let affin = std::fs::read_to_string("/proc/self/status").ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("Cpus_allowed_list")).map(str::to_owned));
    println!("parallelism matches status {}", n.ok().zip(affin).map(|(n, a)| {
        let c: usize = a.split(':').nth(1).unwrap().trim().split(',').map(|r| {
            let mut it = r.split('-').map(|x| x.parse::<usize>().unwrap());
            let lo = it.next().unwrap(); it.next().map_or(1, |hi| hi - lo + 1) }).sum();
        c == n }).unwrap_or(false));
    // posix_spawnp path (Command with PATH lookup).
    let out = Command::new("printf").arg("spawn-%s").arg("ok").output();
    println!("spawnp {:?}", out.as_ref().map(|o| (o.status.success(), String::from_utf8_lossy(&o.stdout).into_owned())).map_err(|e| e.kind()));
    println!("spawn missing {:?}", Command::new("blaze-no-such-program-xyz").status().map_err(|e| e.kind()));
    let st = Command::new("sh").args(["-c", "exit 7"]).status().unwrap();
    println!("exit code {:?}", st.code());
    // fmod/fmodf (versioned 2.38).
    println!("fmod {} {} {}", 7.5f64 % 2.0, (-7.5f32) % 2.0, (1e300f64 % 3.0).to_bits());
    // threads, condvar, thread names.
    let (tx, rx) = std::sync::mpsc::channel();
    let hs: Vec<_> = (0..4).map(|i| { let tx = tx.clone(); std::thread::Builder::new().name(format!("w{i}")).spawn(move || tx.send(i * i).unwrap()).unwrap() }).collect();
    for h in hs { h.join().unwrap(); }
    drop(tx);
    let mut v: Vec<i32> = rx.iter().collect(); v.sort();
    println!("threads {v:?}");
    let pair = std::sync::Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new()));
    let p2 = pair.clone();
    std::thread::spawn(move || { *p2.0.lock().unwrap() = true; p2.1.notify_one(); });
    let mut g = pair.0.lock().unwrap(); while !*g { g = pair.1.wait(g).unwrap(); }
    println!("condvar ok");
    println!("time ok {}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() > 1_700_000_000);
}
