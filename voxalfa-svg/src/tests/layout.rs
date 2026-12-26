use super::{build_layout, marker};
use crate::{
    model::{MarkerGlyph, MarkerKind, TextAnchor},
    renderer::systems::{SystemRowKind, solfa_segments},
};
use voxalfa_core::data_types::Voice;

#[test]
fn test_marker_stack() {
    let (fonts, layouts) = build_layout(
        r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S}
---

[$] key={G} | dynamics={f}

[S] |d :r !m :f ||
"#,
    );

    let layout = &layouts[0];
    let key = marker(layout, MarkerKind::Key { style: None });
    let dynamic = marker(layout, MarkerKind::Dynamic);

    assert!(key.rect(&fonts).bottom <= dynamic.rect(&fonts).top);
}

#[test]
fn test_bridge_key_marker() {
    let (_, layouts) = build_layout(
        r#"
[$] key={C} | time={2,4} | tempo={100} | voices={S}

---

[$] bridge={G:1.5}

[S] |d .r :m .f ||

--

[$] key={G}

[S] |s :l ||
"#,
    );

    let keys = layouts
        .iter()
        .flat_map(|layout| &layout.markers)
        .filter(|marker| matches!(marker.kind, MarkerKind::Key { .. }))
        .collect::<Vec<_>>();

    assert_eq!(keys.len(), 1);
    assert_eq!(keys[0].pulse, 1);
    assert!((keys[0].unit - 0.5).abs() < 0.001);
}

#[test]
fn test_pulse_end_marker() {
    let (fonts, layouts) = build_layout(
        r#"
[$] key={C} | time={3,4} | tempo={100} | voices={S}

---

[$] mark={F}

[S] |d :r :  ||

--

[$] dynamics={p} | key={G}

[S] |d :r :m ||
"#,
    );

    let markers = layouts
        .iter()
        .flat_map(|layout| layout.markers.iter())
        .collect::<Vec<_>>();

    let fine = markers
        .iter()
        .find(|marker| matches!(&marker.glyph, MarkerGlyph::Text(text) if text == "Fine"))
        .unwrap();

    let dynamic = markers
        .iter()
        .find(|marker| {
            marker.kind == MarkerKind::Dynamic
                && matches!(&marker.glyph, MarkerGlyph::Text(text) if text == "p")
        })
        .unwrap();

    assert!(matches!(fine.anchor, TextAnchor::End));
    assert!(!fine.rect(&fonts).intersects(&dynamic.rect(&fonts)));
}

#[test]
fn test_segno_stack() {
    let (fonts, layouts) = build_layout(
        r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S}
---

[$] mark={S} | dynamics={f}

[S] |d :r !m :f ||
"#,
    );

    let layout = &layouts[0];
    let segno = marker(layout, MarkerKind::Mark);
    let dynamic = marker(layout, MarkerKind::Dynamic);

    assert!(!segno.rect(&fonts).intersects(&dynamic.rect(&fonts)));
}

#[test]
fn test_span_collision() {
    let (fonts, layouts) = build_layout(
        r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S}
---

[$] touches={fermata:2} | dynamics={cresc:0..3}

[S] |d :r !m :- ||
"#,
    );

    let layout = &layouts[0];
    let fermata = marker(layout, MarkerKind::Touch);
    let hairpin = &layout.spans[0];

    assert!(
        hairpin.center_y < fermata.rect(&fonts).top,
        "hairpin {} fermata {:?}",
        hairpin.center_y,
        fermata.rect(&fonts)
    );
}

#[test]
fn test_span_baseline() {
    let (_, layouts) = build_layout(
        r#"
[$] key={C} | time={3,4} | tempo={100} | voices={S}
---

[$] dynamics={cresc:0..1}

[S] |d :r :m ||

--

[$] dynamics={decresc:0..1}

[S] |s :l :t ||
"#,
    );

    let spans = &layouts[0].spans;

    assert_eq!(spans.len(), 2);
    assert!(spans[0].end_x <= spans[1].start_x || spans[1].end_x <= spans[0].start_x);
    assert!((spans[0].baseline - spans[1].baseline).abs() < 0.1);
}

#[test]
fn test_subsection_span() {
    let (_, layouts) = build_layout(
        r#"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S,A}
---

[$] dynamics={f}

[S] |d :r !m :f ||

[1] do re mi fa

++

[$] dynamics={p, cresc:1..2, f:2}

[A] |d :r !m :f ||

[1] do re mi fa
"#,
    );

    let layout = &layouts[0];
    let hairpin = &layout.spans[0];

    let soprano = layout
        .rows
        .iter()
        .find(|row| matches!(&row.kind, SystemRowKind::Voice(voice) if voice.role == Voice::S))
        .unwrap();

    let alto = layout
        .rows
        .iter()
        .find(|row| matches!(&row.kind, SystemRowKind::Voice(voice) if voice.role == Voice::A))
        .unwrap();

    assert!(hairpin.center_y > soprano.y);
    assert!(hairpin.center_y < alto.y);
}

#[test]
fn test_cross_section_local_ranges() {
    let (_, layouts) = build_layout(
        r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S}
---

[S] |d :r !m :f ||

--

[$] tempo={rit:0..4}
[$] dynamics={cresc:0..4}

[S] |s :l !t :d+1 ||

--

[S] |d :r !m :f ||
"#,
    );

    assert_eq!(layouts[0].spans.len(), 2);
}

#[test]
fn test_span_endpoint() {
    let (fonts, layouts) = build_layout(
        r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S}
---

[$] dynamics={p, cresc:0..3, f:3}

[S] |d :r !m :f ||
"#,
    );

    let layout = &layouts[0];
    let hairpin = &layout.spans[0];

    let forte = layout
        .markers
        .iter()
        .find(|marker| marker.kind == MarkerKind::Dynamic && marker.pulse == 3)
        .unwrap();

    let expected_y = fonts.label.dynamic.line_center(forte.y);

    assert!((hairpin.center_y - expected_y).abs() < 0.1);
    assert!(hairpin.end_x <= forte.horizontal_bounds().0);
}

#[test]
fn test_rit_jump() {
    let (fonts, layouts) = build_layout(
        r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S}
---

[$] tempo={rit} | jump={DS}

[S] |d :r !m :f ||
"#,
    );

    let layout = &layouts[0];
    let rit = &layout.spans[0];
    let jump = layout
        .markers
        .iter()
        .find(|marker| marker.kind == MarkerKind::Jump)
        .unwrap();

    assert!(rit.end_x <= jump.horizontal_bounds().0);
    assert!((rit.center_y - fonts.label.dynamic.line_center(jump.y)).abs() < 0.1);
}

#[test]
fn test_volta_jump() {
    let (_, layouts) = build_layout(
        r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S}
---

[$] ending={1} | jump={DS}

[S] |d :r !m :f ||

--

[$] ending={2} | jump={DCF}

[S] |d :r !m :f ||
"#,
    );

    let layout = &layouts[0];
    let volta = &layout.voltas[0];

    let jump = layout
        .markers
        .iter()
        .find(|marker| marker.kind == MarkerKind::Jump)
        .unwrap();

    assert!((volta.label_baseline - jump.y).abs() < 0.1);
    assert!(volta.line_y < volta.label_baseline);
}

#[test]
fn test_multi_subsection_volta() {
    let (_, layouts) = build_layout(
        r#"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S,A}
---

[$] ending={1} | jump={DS}

[S] |d :r !m :f ||
[1] la la la la

++

[$] dynamics={p:2}

[A] |d :r !m :f ||
[1] la la la la
"#,
    );

    let layout = &layouts[0];
    let volta = &layout.voltas[0];

    let jump = layout
        .markers
        .iter()
        .find(|marker| marker.kind == MarkerKind::Jump)
        .unwrap();

    assert!((volta.label_baseline - jump.y).abs() < 0.1);
}

#[test]
fn test_volta_with_span() {
    let (_, layouts) = build_layout(
        r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S}
---

[$] ending={1} | tempo={rall:0..3}

[S] |d :r !m :f ||
"#,
    );

    let layout = &layouts[0];
    let volta = &layout.voltas[0];
    let span = &layout.spans[0];

    assert!(volta.label_baseline < span.baseline);
}

#[test]
fn test_wildcard_mixed_verses() {
    let (_, layouts) = build_layout(
        r#"
[#] verses={2}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[*] wild words here now @@

--

[S] |d :r !m :f ||

[1] first line number one
[2] second line number two
"#,
    );

    let rows = layouts
        .iter()
        .flat_map(|layout| &layout.rows)
        .filter_map(|row| match &row.kind {
            SystemRowKind::Lyric { segments } => Some(
                segments
                    .iter()
                    .map(|segment| segment.text.clone())
                    .collect::<Vec<_>>(),
            ),
            _ => None,
        })
        .collect::<Vec<_>>();

    assert_eq!(rows.len(), 2);
    assert!(rows[0].iter().any(|text| text == "wild"));
    assert!(rows[0].iter().any(|text| text == "first"));
    assert!(!rows[1].iter().any(|text| text == "wild"));
    assert!(rows[1].iter().any(|text| text == "second"));
}

#[test]
fn test_solfa_segments() {
    let (fonts, layouts) = build_layout(
        r#"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S,A,T,B}

---

[S] |d :r !m :f ||
[A] |m :f !s :l ||

[1] mi fa so la

++

[T] |m :f !s :l ||
[B] |d :r !m :f ||

[1] do re mi fa
"#,
    );

    let rows = &layouts[0].rows;
    let note = &fonts.text.note;

    let bounds = |role| {
        let row = rows
            .iter()
            .find(|row| matches!(&row.kind, SystemRowKind::Voice(voice) if voice.role == role))
            .unwrap();
        let baseline = note.centered_baseline(row.y, row.height);

        (baseline - note.ascent(), baseline + note.descent())
    };

    let segments = solfa_segments(rows, &fonts, 0.0);
    let soprano = bounds(Voice::S);
    let alto = bounds(Voice::A);
    let tenor = bounds(Voice::T);
    let bass = bounds(Voice::B);

    let lyric = rows
        .iter()
        .find(|row| matches!(&row.kind, SystemRowKind::Lyric { .. }))
        .unwrap();

    assert_eq!(segments.len(), 2);
    assert!((segments[0].0 - soprano.0).abs() < 0.001);
    assert!((segments[0].1 - alto.1).abs() < 0.001);
    assert!(segments[0].1 < lyric.y);
    assert!((segments[1].0 - tenor.0).abs() < 0.001);
    assert!((segments[1].1 - bass.1).abs() < 0.001);
    assert!(segments[1].0 > lyric.y + lyric.height);
}

#[test]
fn test_silent_voice_lyrics_merge() {
    let (_, layouts) = build_layout(
        r#"
[#] verses={1}

[$] key={C} | time={2,4} | tempo={100} | voices={S,A,T,B}
---

[S] |d :r ||
[A] |d :r ||
[T] |d :r ||
[B] | : ||

[1] do re
"#,
    );

    let rows = &layouts[0].rows;

    let tenor = rows
        .iter()
        .position(|row| matches!(&row.kind, SystemRowKind::Voice(voice) if voice.role == Voice::T))
        .unwrap();

    let bass = rows
        .iter()
        .position(|row| matches!(&row.kind, SystemRowKind::Voice(voice) if voice.role == Voice::B))
        .unwrap();

    let lyric = rows
        .iter()
        .position(|row| matches!(&row.kind, SystemRowKind::Lyric { .. }))
        .unwrap();

    assert!(tenor < lyric && lyric < bass);
}
