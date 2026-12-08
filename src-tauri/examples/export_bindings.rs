//! Writes `ui/src/engine/bindings.ts` from the engine's payload types.
//!
//! Run it from the repository root: `cargo run -p vivarium-app --example export_bindings`.

use std::path::Path;

fn main() -> std::io::Result<()> {
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src/engine/bindings.ts");
    std::fs::write(target, vivarium_engine::bindings())
}
