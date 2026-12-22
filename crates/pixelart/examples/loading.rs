//! Writes the loading screen's art into the web page:
//!
//! `cargo run -p emberbound_pixelart --example loading -- index.html`

use emberbound_pixelart::with_loading_art;

fn main() {
    let path = std::env::args().nth(1).expect("the page to write into, index.html");
    let page = std::fs::read_to_string(&path).expect("a page to read");
    let fresh = with_loading_art(&page).expect("the page has no <loading-art> lines");
    std::fs::write(&path, fresh).expect("a page to write");
}
