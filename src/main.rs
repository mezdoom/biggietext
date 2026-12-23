use std::process::exit;

use crate::bt::Biggietext;
use ratatui::run;

mod bt;
mod btmain;

fn main() {
    if let Err(err) = run(|term| Biggietext::default().run(term)) {
        eprintln!("!! Terminal error: {}", err);
        exit(1);
    }
}
