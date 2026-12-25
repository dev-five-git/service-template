//! `include_dir!` needs the directory of the built screens, also before the first build of them.

use std::{env, fs, path::Path};

fn main() {
    let root = env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let screens = Path::new(&root).join(".yeollin/app/out");
    fs::create_dir_all(&screens).expect("create the directory of the screens");

    // Cargo does not see what is embedded, so new screens have to ask for a new build.
    println!("cargo:rerun-if-changed={}", screens.display());
}
