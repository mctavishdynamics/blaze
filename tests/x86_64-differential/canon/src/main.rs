use std::path::{Path, PathBuf};
#[inline(never)]
fn probe(p: &Path) -> String {
    match std::fs::canonicalize(p) { Ok(r) => format!("ok {}", r.display()), Err(e) => format!("err {:?} {}", e.kind(), e) }
}
fn main() {
    let cwd = std::env::current_dir().unwrap();
    println!("cwd {}", cwd.display());
    for p in [".", "/", "/tmp", "src", "./src/../src"] { println!("{p:>14}: {}", probe(Path::new(p))); }
    let long: PathBuf = std::iter::repeat("a").take(200).collect::<Vec<_>>().join("/").into();
    println!("{:>14}: {}", "long", probe(&long));
    let c = std::ffi::CString::new("/tmp").unwrap();
    println!("cstr {:?}", c);
    println!("exists . {}", Path::new(".").exists());
}
