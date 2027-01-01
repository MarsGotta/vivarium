//! What a work is made of besides its parts and roots (its species, its templates and its material)
//! goes there and back with nothing lost, and a root turned on either side keeps its version on the Mac.

use super::lossy::assert_quiet;
use super::*;

const BOTH: [&str; 3] = [
    "work/species.md",
    "work/templates/lighthouse.md",
    "work/material/tide-table.md",
];
const FIRST: &str =
    "---\nfirst: one\n# hers\nx-other: {a: 1}\nmiddle: two\nlast: three\n---\n\nThe tide turns.\n";

fn put(side: &Side, path: &str, text: &str) -> Test {
    let file = side.path(path);
    fs::create_dir_all(file.parent().ok_or("no folder")?)?;
    Ok(fs::write(file, text)?)
}

async fn both_hold(world: &World, path: &str, text: &str) -> Test {
    assert_eq!(world.sync().await?.conflicts, 0, "{path}");
    assert_eq!(world.mac.text(path)?, text, "{path} on the Mac");
    assert_eq!(world.phone.text(path)?, text, "{path} on the phone");
    Ok(())
}

/// Created on one side, changed on the other, changed on both and deleted.
async fn round_trip(path: &str, phone_first: bool) -> Test {
    let world = world_synced().await?;
    let (here, there) = if phone_first {
        (&world.phone, &world.mac)
    } else {
        (&world.mac, &world.phone)
    };
    put(here, path, FIRST)?;
    both_hold(&world, path, FIRST).await?;
    let changed = FIRST.replace("last: three", "last: four");
    put(there, path, &changed)?;
    both_hold(&world, path, &changed).await?;
    put(here, path, &changed.replace("first: one", "first: uno"))?;
    put(
        there,
        path,
        &changed.replace("The tide turns.", "The tide holds."),
    )?;
    let joined = changed
        .replace("first: one", "first: uno")
        .replace("The tide turns.", "The tide holds.");
    both_hold(&world, path, &joined).await?;
    deleted(&world, there, path).await
}

async fn deleted(world: &World, there: &Side, path: &str) -> Test {
    fs::remove_file(there.path(path))?;
    world.sync().await?;
    assert!(!world.mac.path(path).exists(), "{path} stays on the Mac");
    assert!(
        !world.phone.path(path).exists(),
        "{path} stays on the phone"
    );
    assert_quiet(world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn species_templates_and_material_go_there_and_back_from_the_mac() -> Test {
    for path in BOTH {
        round_trip(path, false).await?;
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn species_templates_and_material_go_there_and_back_from_the_phone() -> Test {
    for path in BOTH {
        round_trip(path, true).await?;
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_line_changed_on_both_sides_waits_and_neither_is_thrown_away() -> Test {
    for path in BOTH {
        let world = world_synced().await?;
        put(&world.mac, path, FIRST)?;
        both_hold(&world, path, FIRST).await?;
        let mine = FIRST.replace("The tide turns.", "The tide rises.");
        let macs = FIRST.replace("The tide turns.", "The tide falls.");
        put(&world.phone, path, &mine)?;
        put(&world.mac, path, &macs)?;
        assert_eq!(world.sync().await?.conflicts, 1, "{path}");
        assert_eq!(world.phone.text(path)?, mine);
        assert_eq!(world.mac.text(path)?, macs);
    }
    Ok(())
}

const ROOT: &str = "work/roots/characters/nora.md";
const OLD: &str = "---\ntype: Character\ntitle: Nora\nx-vivarium-role: Vigía\nx-other: {a: 1}\nx-vivarium-desire: Irse\n---\n\nNora mira el agua.\n\nUn final.\n";
const TURNED: &str = "---\ntype: Character\ntitle: Nora\nx-other: {a: 1}\nx-vivarium-properties:\n  - name: Papel\n    holds: text\n    values:\n      - value: Vigía\n  - name: Qué quiere\n    holds: text\n    values:\n      - value: Irse\n---\n\nNora mira el agua.\n\nUn final.\n";

fn versions_before(side: &Side) -> Result<Vec<String>, Box<dyn Error>> {
    let named = git(side.root.path(), &["log", "--all", "--format=%H %s"])?;
    let before = named
        .lines()
        .filter(|line| line.ends_with("Antes de convertir al formato nuevo"));
    Ok(before
        .filter_map(|line| line.split(' ').next().map(str::to_owned))
        .collect())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_root_turned_on_the_phone_keeps_its_version_on_the_mac_before_it_lands() -> Test {
    let world = world_synced().await?;
    put(&world.mac, ROOT, OLD)?;
    both_hold(&world, ROOT, OLD).await?;
    put(&world.phone, ROOT, TURNED)?;
    both_hold(&world, ROOT, TURNED).await?;
    let kept = versions_before(&world.mac)?;
    let commit = kept.first().ok_or("no version before")?;
    let held = git(
        world.mac.root.path(),
        &["show", &format!("{commit}:{ROOT}")],
    )?;
    assert_eq!(held, OLD.trim_end());
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_root_turned_on_one_side_and_written_in_the_old_format_on_the_other_loses_neither() -> Test
{
    for phone_turns in [false, true] {
        let world = world_synced().await?;
        put(&world.mac, ROOT, OLD)?;
        both_hold(&world, ROOT, OLD).await?;
        let (turns, writes) = if phone_turns {
            (&world.phone, &world.mac)
        } else {
            (&world.mac, &world.phone)
        };
        put(turns, ROOT, TURNED)?;
        put(writes, ROOT, &OLD.replace("Irse", "Quedarse"))?;
        let joined = TURNED.replace("value: Irse", "value: Quedarse");
        both_hold(&world, ROOT, &joined).await?;
        // Turned on the Mac, its own engine keeps the version; here it is turned by hand.
        assert_eq!(versions_before(&world.mac)?.is_empty(), !phone_turns);
    }
    Ok(())
}
