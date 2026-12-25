//! Writes the privacy policy's web pages into a folder (#593), once no blank
//! is left in the policy; until then it writes nothing. `--draft` writes them
//! anyway, to look at.
//!
//! cargo run -p emberbound_domain --example privacy -- target/privacy --draft

use emberbound_domain::{lexicon::Lang, privacy};

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = std::path::Path::new(args.first().expect("the folder to write into"));
    if !privacy::READY && !args.iter().any(|arg| arg == "--draft") {
        println!("privacy policy: still has blanks, so its page is left out");
        return Ok(());
    }
    std::fs::create_dir_all(dir)?;
    for lang in Lang::ALL {
        std::fs::write(dir.join(privacy::file(lang)), privacy::page(lang))?;
    }
    println!("privacy policy: pages written to {}", dir.display());
    Ok(())
}
