use super::*;
use crate::properties::{PropertyValue, read_properties};

fn claim(who: &str, know: Option<Know>, since: SinceAt) -> Claim {
    Claim {
        who: who.to_owned(),
        know,
        since,
        planned: None,
        believes: None,
    }
}

fn knows(who: &str, at: usize) -> Claim {
    claim(who, Some(Know::Knows), SinceAt::At(at))
}

fn planned(who: &str, know: Know, at: Option<usize>) -> Claim {
    let mut one = claim(who, None, SinceAt::Always);
    one.planned = Some(Ahead {
        know,
        at,
        was: None,
    });
    one
}

// Ten parts in first levels of two, the author writing part 6.
const PUBLISHED: [bool; 10] = [
    true, true, true, true, true, true, false, false, false, false,
];
const GROUPS: [usize; 10] = [0, 0, 1, 1, 2, 2, 3, 3, 4, 4];

fn telling(reader_only: bool) -> Telling<'static> {
    Telling {
        published: &PUBLISHED,
        group: &GROUPS,
        here: Some(6),
        reader_only,
    }
}

fn secret(claims: Vec<Claim>, named: &[usize]) -> Secret {
    Secret {
        claims,
        named: named.to_vec(),
    }
}

fn whens(told: &Discovered) -> Vec<(Due, Option<usize>)> {
    told.moments.iter().map(|one| (one.when, one.at)).collect()
}

#[test]
fn moments_fall_in_their_group_in_reading_order() {
    let told = telling(false).read(&[secret(
        vec![
            knows(READER, 1),
            knows("a", 6),
            planned("b", Know::Knows, Some(8)),
            planned("c", Know::Knows, None),
            claim("d", Some(Know::Knows), SinceAt::Always),
        ],
        &[],
    )]);
    assert_eq!(
        whens(&told),
        [
            (Due::Past, Some(1)),
            (Due::Now, Some(6)),
            (Due::Coming, Some(8)),
            (Due::Undecided, None),
        ]
    );
    assert!(told.looks.is_empty());
}

#[test]
fn what_happens_to_several_in_one_part_is_one_moment() {
    let told = telling(false).read(&[secret(vec![knows("a", 1), knows(READER, 1)], &[])]);
    assert_eq!(told.moments.len(), 1);
    assert_eq!(told.moments[0].who, ["a", READER]);
}

#[test]
fn a_bare_not_yet_waits_to_be_placed_unless_they_know() {
    let waiting = telling(false).read(&[secret(vec![claim("a", None, SinceAt::Always)], &[])]);
    assert_eq!(whens(&waiting), [(Due::Undecided, None)]);
    let knowing = telling(false).read(&[secret(
        vec![claim("a", None, SinceAt::Always), knows("a", 1)],
        &[],
    )]);
    assert_eq!(whens(&knowing), [(Due::Past, Some(1))]);
}

#[test]
fn e173_a_deleted_part_sends_the_moment_back_to_undecided() {
    let mut gone = planned("a", Know::Knows, None);
    gone.planned = Some(Ahead {
        know: Know::Knows,
        at: None,
        was: Some("10 (I)".to_owned()),
    });
    let told = telling(false).read(&[secret(
        vec![gone, claim("b", Some(Know::Knows), SinceAt::Gone)],
        &[],
    )]);
    assert_eq!(told.moments[0].was.as_deref(), Some("10 (I)"));
    assert!(told.moments.iter().all(|one| one.when == Due::Undecided));
}

#[test]
fn e173_a_published_part_with_something_planned_is_asked_about() {
    let told = telling(false).read(&[secret(vec![planned("a", Know::Knows, Some(2))], &[])]);
    assert!(told.moments.is_empty());
    assert_eq!(
        told.looks,
        [Look::Published {
            secret: 0,
            who: "a".to_owned(),
            know: Know::Knows,
            at: 2
        }]
    );
}

#[test]
fn planned_before_she_writes_and_not_written_yet_is_still_to_come() {
    let told = Telling {
        published: &[false; 10],
        ..telling(false)
    }
    .read(&[secret(vec![planned("a", Know::Knows, Some(2))], &[])]);
    assert_eq!(whens(&told), [(Due::Coming, Some(2))]);
}

#[test]
fn e174_knowing_before_suspecting_is_looked_at_and_goes_when_corrected() {
    let mut claims = vec![knows("a", 7), planned("a", Know::Suspects, Some(8))];
    let told = telling(false).read(&[secret(claims.clone(), &[])]);
    assert_eq!(
        told.looks,
        [Look::KnowsFirst {
            secret: 0,
            who: "a".to_owned(),
            knows: 7,
            suspects: 8
        }]
    );
    claims[1] = planned("a", Know::Suspects, Some(6));
    assert!(telling(false).read(&[secret(claims, &[])]).looks.is_empty());
}

#[test]
fn e160_naming_before_explaining_is_looked_at_only_where_there_is_only_who_reads() {
    let compost = secret(vec![knows(READER, 3)], &[1, 3]);
    let told = telling(true).read(std::slice::from_ref(&compost));
    assert_eq!(
        told.looks,
        [Look::NamedFirst {
            secret: 0,
            named: 1,
            explained: 3
        }]
    );
    assert!(telling(false).read(&[compost]).looks.is_empty());
}

#[test]
fn a_thing_never_explained_is_undecided_and_not_something_to_look_at() {
    let told = telling(true).read(&[secret(vec![claim(READER, None, SinceAt::Always)], &[2])]);
    assert!(told.looks.is_empty());
    assert_eq!(whens(&told), [(Due::Undecided, None)]);
}

#[test]
fn not_named_since_a_whole_first_level_went_by() {
    let open = vec![planned("a", Know::Knows, None)];
    let at = |named: &[usize]| telling(false).read(&[secret(open.clone(), named)]).unnamed;
    assert_eq!(at(&[1]), [Some(1)]);
    // Named in the level before hers: no whole one has gone by.
    assert_eq!(at(&[4]), [None]);
    assert_eq!(at(&[]), [None]);
    let closed = telling(false).read(&[secret(vec![knows("a", 1)], &[1])]);
    assert_eq!(closed.unnamed, [None]);
}

const FRONT: &str = "---\ntype: Secret\ntitle: Las cartas\nx-vivarium-properties:\n  - name: Quién lo sabe\n    holds: who-knows\n    values:\n      - { who: reader, value: knows, since: ../a.md }\n      - { who: ./iris.md, value: not-yet, believes: no hay cartas }\n---\n";
const NAME: &str = "Quién lo sabe";

fn said(front: &str) -> Vec<PropertyValue> {
    read_properties(front).remove(0).values
}

/// The word and the branch of what is planned.
type Pending = Option<(String, Option<String>)>;
/// A value: its word, since when, and what is planned.
type Said = (String, Option<String>, Pending);

fn of(front: &str, who: &str) -> Vec<Said> {
    said(front)
        .into_iter()
        .filter(|value| value.who.as_deref() == Some(who))
        .map(|value| {
            (
                value.words().join(""),
                value.since,
                value.planned.map(|one| (one.value, one.within)),
            )
        })
        .collect()
}

fn word(know: &str, within: Option<&str>) -> Pending {
    Some((know.to_owned(), within.map(str::to_owned)))
}

fn not_yet(within: Option<&str>) -> Said {
    ("not-yet".to_owned(), None, word("knows", within))
}

#[test]
fn e169_placing_writes_where_it_is_planned_and_only_that_person_changes() {
    let placed = place(FRONT, NAME, "./iris.md", Know::Knows, Some("../b.md")).unwrap_or_default();
    assert_eq!(of(&placed, "./iris.md"), [not_yet(Some("../b.md"))]);
    assert_eq!(said(&placed)[1].believes.as_deref(), Some("no hay cartas"));
    assert!(placed.contains("{ who: reader, value: knows, since: ../a.md }"));
    let back = place(&placed, NAME, "./iris.md", Know::Knows, None).unwrap_or_default();
    assert_eq!(of(&back, "./iris.md"), [not_yet(None)]);
}

#[test]
fn suspecting_and_knowing_are_two_moments_each_in_its_part() {
    let one = place(FRONT, NAME, "./iris.md", Know::Knows, Some("../d.md")).unwrap_or_default();
    let two = place(&one, NAME, "./iris.md", Know::Suspects, Some("../c.md")).unwrap_or_default();
    assert_eq!(of(&two, "./iris.md").len(), 2);
    let turned = stage(
        &one,
        NAME,
        "./iris.md",
        Stage {
            from: Know::Knows,
            to: Know::Suspects,
        },
    )
    .unwrap_or_default();
    assert_eq!(
        of(&turned, "./iris.md")[0].2,
        word("suspects", Some("../d.md"))
    );
}

#[test]
fn taking_someone_out_keeps_what_they_already_know() {
    let suspecting =
        happened(FRONT, NAME, "./iris.md", Know::Suspects, "../b.md").unwrap_or_default();
    let planned =
        place(&suspecting, NAME, "./iris.md", Know::Knows, Some("../d.md")).unwrap_or_default();
    let out = remove_pending(&planned, NAME, "./iris.md").unwrap_or_default();
    assert_eq!(
        of(&out, "./iris.md"),
        [("suspects".to_owned(), Some("../b.md".to_owned()), None)]
    );
}

#[test]
fn e172_knowing_ends_the_wait_and_suspecting_keeps_what_is_planned() {
    let planned = place(FRONT, NAME, "./iris.md", Know::Knows, Some("../d.md")).unwrap_or_default();
    let suspects =
        happened(&planned, NAME, "./iris.md", Know::Suspects, "../b.md").unwrap_or_default();
    assert!(of(&suspects, "./iris.md").contains(&not_yet(Some("../d.md"))));
    let knows = happened(&suspects, NAME, "./iris.md", Know::Knows, "../c.md").unwrap_or_default();
    assert_eq!(
        of(&knows, "./iris.md"),
        [
            ("suspects".to_owned(), Some("../b.md".to_owned()), None),
            ("knows".to_owned(), Some("../c.md".to_owned()), None),
        ]
    );
}

#[test]
fn e173_forgetting_a_deleted_part_says_where_it_was() {
    let planned = place(FRONT, NAME, "./iris.md", Know::Knows, Some("../d.md")).unwrap_or_default();
    let gone = |path: &str| (path != "reader").then(|| format!("was {path}"));
    let forgot = forget(&planned, NAME, gone).unwrap_or_default();
    let values = said(&forgot);
    assert_eq!(
        values[1]
            .planned
            .as_ref()
            .and_then(|one| one.was.clone())
            .as_deref(),
        Some("was ../d.md")
    );
    assert_eq!(values[0].words(), ["not-yet"]);
    assert_eq!(
        values[0]
            .planned
            .as_ref()
            .and_then(|one| one.was.clone())
            .as_deref(),
        Some("was ../a.md")
    );
}

#[test]
fn what_one_thinks_until_then_is_said_and_taken_back() {
    let said_one = believes(FRONT, NAME, "./iris.md", " que es un recibo ").unwrap_or_default();
    assert_eq!(
        said(&said_one)[1].believes.as_deref(),
        Some("que es un recibo")
    );
    let taken = believes(&said_one, NAME, "./iris.md", "").unwrap_or_default();
    assert_eq!(said(&taken)[1].believes, None);
}

#[test]
fn a_new_one_has_something_to_find_out_and_a_moved_moment_keeps_the_rest() {
    let added = add_pending(FRONT, NAME, "./theo.md").unwrap_or_default();
    assert_eq!(of(&added, "./theo.md"), [not_yet(None)]);
    let moved = move_to(FRONT, NAME, "reader", "../a.md", "../b.md").unwrap_or_default();
    assert!(moved.contains("since: ../b.md"));
}
