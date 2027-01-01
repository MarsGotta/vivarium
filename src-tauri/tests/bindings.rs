//! The types the interface builds against are a committed file that nothing writes by itself: a payload that changed and was
//! not exported would leave both ends compiling and disagreeing.

use std::error::Error;
use std::fs;
use std::path::Path;

#[test]
fn the_interface_has_the_types_the_engine_says() -> Result<(), Box<dyn Error>> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src/engine/bindings.ts");
    let committed = fs::read_to_string(file)?;
    let said = vivarium_engine::bindings();
    let first = committed
        .lines()
        .zip(said.lines())
        .find(|(old, new)| old != new);
    assert!(
        committed == said,
        "ui/src/engine/bindings.ts is not what the engine says: run `cargo run -p vivarium-app --example export_bindings` and commit it. First line that differs: {first:#?}"
    );
    Ok(())
}
