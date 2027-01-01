//! E162 · dates that are not a day: what the core understands, and what it keeps as text.

use vivarium_core::{DateWords, Dating, Grain, When, read_date};

fn words() -> DateWords {
    let list = |text: &str| text.split_whitespace().map(str::to_owned).collect();
    DateWords {
        months: list(
            "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre",
        ),
        about: list("hacia circa"),
        from: list("de desde"),
        to: list("a hasta"),
        century: list("siglo"),
        before_era: list("ac"),
        in_era: list("dc"),
        fillers: list("de del el en"),
    }
}

fn read(text: &str) -> Option<Dating> {
    read_date(text, &words())
}

fn at(year: Option<i32>, month: Option<u8>, day: Option<u8>) -> When {
    When { year, month, day }
}

#[test]
fn e162_days_months_years_eras_and_centuries() {
    let grain = |text| read(text).map(|moment| (moment.from, moment.grain));
    assert_eq!(
        grain("12 de marzo de 1920"),
        Some((at(Some(1920), Some(3), Some(12)), Grain::Day))
    );
    assert_eq!(
        grain("Marzo de 1920"),
        Some((at(Some(1920), Some(3), None), Grain::Month))
    );
    assert_eq!(
        grain("1920"),
        Some((at(Some(1920), None, None), Grain::Year))
    );
    assert_eq!(
        grain("400 a. C."),
        Some((at(Some(-400), None, None), Grain::Year))
    );
    let century = read("siglo XIX");
    assert_eq!(
        century.map(|moment| (moment.from.year, moment.to.year, moment.grain)),
        Some((Some(1801), Some(1900), Grain::Century))
    );
}

#[test]
fn a_century_past_all_reckoning_is_no_date() {
    assert_eq!(read("siglo 30000000"), None);
}

#[test]
fn e162_about_is_approximate_and_a_span_has_two_ends() {
    let about = read("hacia 1920");
    assert_eq!(
        about.map(|moment| (moment.from.year, moment.approximate)),
        Some((Some(1920), true))
    );
    let span = read("de febrero a abril");
    assert_eq!(
        span.map(|moment| (moment.from.month, moment.to.month)),
        Some((Some(2), Some(4)))
    );
    let dated = read("de febrero a abril de 1920");
    assert_eq!(
        dated.map(|moment| (moment.from.year, moment.to.year)),
        Some((Some(1920), Some(1920)))
    );
    assert_eq!(
        read("1920-1925").map(|moment| moment.to.year),
        Some(Some(1925))
    );
}

#[test]
fn e162_what_is_not_understood_is_no_date() {
    for text in [
        "cuando llovía",
        "hacia el final del verano",
        "12",
        "desde 1920",
        "de 20 de marzo a 10 de marzo",
        "de diciembre a enero de 1920",
        "marzo de Nora",
        "",
    ] {
        assert_eq!(read(text), None, "{text}");
    }
}

#[test]
fn e162_months_of_every_year_may_run_over_the_new_year() {
    let span = read("de noviembre a febrero");
    assert_eq!(
        span.map(|moment| (moment.from.month, moment.to.month, moment.from.year)),
        Some((Some(11), Some(2), None))
    );
}

#[test]
fn e162_a_date_written_with_figures_is_understood() {
    let grain = |text| read(text).map(|moment| (moment.from, moment.grain));
    assert_eq!(
        grain("2026-11-03"),
        Some((at(Some(2026), Some(11), Some(3)), Grain::Day))
    );
    assert_eq!(
        grain("2026-11."),
        Some((at(Some(2026), Some(11), None), Grain::Month))
    );
    let span = read("de 2026-11-03 a 2026-11-05");
    assert_eq!(span.map(|moment| moment.to.day), Some(Some(5)));
    for text in ["2026-13-01", "2026-11-40", "2026-1-3", "2026-11-03-04"] {
        assert_eq!(read(text), None, "{text}");
    }
}
