//! The game must not discover at startup that one of its files is missing.

use std::collections::HashSet;
use std::path::Path;

use dino_odyssey::files::all_files;

#[test]
fn every_file_of_the_game_exists() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let missing: Vec<String> = all_files().into_iter().filter(|file| !root.join(file).is_file()).collect();
    assert!(missing.is_empty(), "missing: {missing:?}");
}

#[test]
fn no_file_is_listed_twice() {
    let files = all_files();
    assert_eq!(files.iter().collect::<HashSet<_>>().len(), files.len());
}
