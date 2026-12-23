//! The author quits Vivarium on the Mac while a phone syncs: whatever the Mac had done by then, nothing she wrote on either side is
//! lost or written twice, and the next sync goes on from there.

use super::*;

/// A Mac that does a step and quits before it can say so.
struct AnswersLate(Stalls);

impl SyncHost for AnswersLate {
    fn serve(&self, context: &SyncContext<'_>, call: Call) -> Reply {
        let this =
            (self.0.when)(&call) && self.0.seen.fetch_add(1, Ordering::SeqCst) == self.0.after;
        let reply = self.0.inner.serve(context, call);
        if this {
            std::thread::sleep(Duration::from_secs(2));
        }
        reply
    }
}

/// The step of a sync the Mac quits at: the one that comes `after` that many like it, before or after doing it.
struct Quits {
    when: fn(&Call) -> bool,
    after: usize,
    done: bool,
}

async fn world_that(quits: Quits) -> Result<World, Box<dyn Error>> {
    world_with(|engine| {
        let stalls = Stalls {
            inner: engine,
            when: quits.when,
            after: quits.after,
            seen: AtomicUsize::new(0),
            stalled: Arc::default(),
        };
        if quits.done {
            Arc::new(AnswersLate(stalls))
        } else {
            Arc::new(stalls)
        }
    })
    .await
}

/// Syncs, quits the Mac while it holds the step, and opens it again.
async fn sync_and_quit(world: World) -> Result<World, Box<dyn Error>> {
    let World {
        mac,
        phone,
        hub,
        me,
        mut target,
        _folder,
    } = world;
    let quitting = async {
        tokio::time::sleep(Duration::from_millis(700)).await;
        tokio::task::spawn_blocking(move || drop(hub)).await
    };
    let engine = &phone.engine;
    let sync = engine.sync_with_mac(&me, &target, "iPhone de prueba", &|_| {});
    let (cut, quit) = tokio::join!(sync, quitting);
    quit?;
    assert!(cut.is_err(), "the Mac quit in the middle: {cut:?}");
    let hub = open_hub(_folder.path(), Arc::new(mac.engine.clone()))?;
    target.port = hub.port().ok_or("not listening")?;
    Ok(World {
        mac,
        phone,
        hub,
        me,
        target,
        _folder,
    })
}

/// Each side writes in another paragraph of the part; says the Mac's text.
fn both_write(world: &World, hers: &str, on_the_mac: &str) -> Result<String, Box<dyn Error>> {
    world.type_in_phone(0, hers)?;
    let changed = TEXT.replace("Tercera frase, la del final.", on_the_mac);
    fs::write(world.mac.path("work/branches/part-1.md"), &changed)?;
    Ok(changed)
}

/// Both sides wrote in the part and the Mac quits in the middle of the sync: the next one leaves both texts on both sides, once.
async fn quit_at(quits: Quits) -> Test {
    const HERS: &str = "Lo que escribí en el tren.";
    const ON_THE_MAC: &str = "La del Mac.";
    let world = world_that(quits).await?;
    world.sync().await?;
    let changed = both_write(&world, HERS, ON_THE_MAC)?;
    let world = sync_and_quit(world).await?;
    world.sync().await?;
    world.sync().await?;
    let expected = changed.replace("Primera frase, con tilde: así.", HERS);
    assert_eq!(world.mac.text("work/branches/part-1.md")?, expected);
    assert_eq!(world.phone.text("work/branches/part-1.md")?, expected);
    assert!(world.phone.engine.sync_state()?.conflicts.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mac_that_quits_before_it_takes_what_she_wrote_gets_it_the_next_time() -> Test {
    // The first is one of the first copy.
    quit_at(Quits {
        when: |call| matches!(call, Call::Put { .. }),
        after: 1,
        done: false,
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mac_that_quits_while_it_joins_both_texts_loses_neither() -> Test {
    // The first is the first copy's; the second says what is missing, and the third joins the texts.
    quit_at(Quits {
        when: |call| matches!(call, Call::Sync { .. }),
        after: 2,
        done: false,
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mac_that_quits_before_it_can_say_it_joined_both_texts_does_not_join_them_twice() -> Test
{
    quit_at(Quits {
        when: |call| matches!(call, Call::Sync { .. }),
        after: 2,
        done: true,
    })
    .await
}
