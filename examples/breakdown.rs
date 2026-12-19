//! Memory of the Sonnet plugin step by step: plugin runtime, Slovak plugin,
//! first word, English dictionary, and what malloc_trim gives back.
//! Usage: cargo run --release --example breakdown -- <dir with harper-sk.wasm>
//! ONLY_EN=1 measures English alone, MAPS=1 lists the largest mappings.
//! Build it with the same Harper as the plugin you compare it with: two
//! copies of harper-core in Cargo.lock (one pinned, one patched) measure
//! English from the wrong one.
use std::time::Instant;

use harper_core::spell::{Dictionary, FstDictionary};
use harper_plugin_api::LintRequest;
use harper_plugin_host::PluginHost;

fn mem() -> String {
    let s = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
    let get = |k: &str| {
        s.lines()
            .find(|l| l.starts_with(k))
            .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())
            .unwrap_or(0)
            / 1024
    };
    format!(
        "RSS {:>4} MB  PSS {:>4}  anon {:>4}  file {:>4}  shmem {:>4} MB",
        get("Rss:"),
        get("Pss:"),
        get("Pss_Anon:"),
        get("Pss_File:"),
        get("Pss_Shmem:")
    )
}

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_default());
    println!("{:<34} {}", "start", mem());
    if std::env::var_os("ONLY_EN").is_none() {
        slovak(&dir);
    }
    english();
    unsafe extern "C" {
        fn malloc_trim(pad: usize) -> i32;
    }
    let t = Instant::now();
    unsafe { malloc_trim(0) };
    println!("{:<34} {}  {:?}", "after malloc_trim(0)", mem(), t.elapsed());
    maps();
}

fn slovak(dir: &std::path::Path) {
    let t = Instant::now();
    let host = PluginHost::new().unwrap();
    println!("{:<34} {}  {:?}", "runtime (wasmtime engine)", mem(), t.elapsed());
    let t = Instant::now();
    let cache = harper_plugin_host::default_cache_dir().unwrap();
    let plugin = host.load_file_cached(dir.join("harper-sk.wasm"), cache).unwrap();
    println!("{:<34} {}  {:?}", "harper-sk loaded (instantiated)", mem(), t.elapsed());
    let t = Instant::now();
    let lints = plugin.lint(&LintRequest::plain("nezavisle")).unwrap();
    println!("{:<34} {}  {:?} ({} lints)", "first word", mem(), t.elapsed(), lints.len());
    let t = Instant::now();
    for w in ["kupili", "dobry", "stroj", "jabĺk", "hrad", "pes", "mačka", "vlakom"] {
        plugin.lint(&LintRequest::plain(w)).unwrap();
    }
    println!("{:<34} {}  {:?}", "8 more words", mem(), t.elapsed());
    // Keep the plugin alive for the rest of the run, as Sonnet does.
    std::mem::forget(plugin);
    std::mem::forget(host);
}

fn english() {
    let t = Instant::now();
    let en = FstDictionary::curated();
    let _ = en.contains_word(&['h', 'o', 'u', 's', 'e']);
    println!("{:<34} {}  {:?}", "English FstDictionary::curated", mem(), t.elapsed());
    let t = Instant::now();
    let _ = harper_core::spell::spelling_candidates(
        &"hous".chars().collect::<Vec<_>>(),
        en.as_ref(),
        harper_core::Dialect::American,
        30,
    );
    println!("{:<34} {}  {:?}", "English first suggestion", mem(), t.elapsed());
}

fn maps() {
    if std::env::var_os("MAPS").is_some() {
        // Largest mappings: header line, then its Rss / Anonymous / Shmem.
        let smaps = std::fs::read_to_string("/proc/self/smaps").unwrap_or_default();
        let mut head = String::new();
        let mut rows: Vec<(u64, String)> = Vec::new();
        let (mut rss, mut anon) = (0u64, 0u64);
        for line in smaps.lines() {
            let first = line.split_whitespace().next().unwrap_or("");
            if first.contains('-') && !first.ends_with(':') {
                head = line.to_string();
            } else if let Some(v) = line.strip_prefix("Rss:") {
                rss = v.split_whitespace().next().unwrap().parse().unwrap();
            } else if let Some(v) = line.strip_prefix("Anonymous:") {
                anon = v.split_whitespace().next().unwrap().parse().unwrap();
                rows.push((rss, format!("rss {:>6} kB anon {:>6} kB  {}", rss, anon, head)));
            }
        }
        rows.sort_by(|a, b| b.0.cmp(&a.0));
        for (_, r) in rows.iter().take(8) {
            println!("{r}");
        }
    }
}
