use crate::tests::utils::assert_diagnostic_snapshot;

mod utils;

#[test]
fn test_syntax_error() {
    let source = r#"
[#] title="foo"
[#] author "bar"

---
"#;

    assert_diagnostic_snapshot("syntax_error", source);
}

#[test]
fn test_missing_error() {
    let source = r#"
[#] title="foo 

---
"#;

    assert_diagnostic_snapshot("missing_error", source);
}

#[test]
fn test_key_reassignment_error() {
    let source = r#"
[#] title="foo"
[#] title="bar"

---
"#;

    assert_diagnostic_snapshot("key_reassignment_error", source);
}

#[test]
fn test_unknown_metadata_error() {
    let source = r#"
[#] invalid="foo"

---
"#;

    assert_diagnostic_snapshot("unknown_metadata_error", source);
}

#[test]
fn test_unknown_parameter_error() {
    let source = r#"
[$] invalid="foo"

---
"#;

    assert_diagnostic_snapshot("unknown_parameter_error", source);
}

#[test]
fn test_type_exception_error() {
    let source = r#"
[#] title={1}

---
"#;

    assert_diagnostic_snapshot("type_exception_error", source);
}

#[test]
fn test_invalid_type_error() {
    let source = r#"
[$] key={Z}

---
"#;

    assert_diagnostic_snapshot("invalid_type_error", source);
}

#[test]
fn test_invalid_time_singature_error() {
    let source = r#"
[$] time={3,3,3}

---
"#;

    assert_diagnostic_snapshot("invalid_time_singature_error", source);
}

#[test]
fn test_timestamp_range_exception_error() {
    let source = r#"
[$] time={4,4} | voices={A}
---

[$] dynamics={cresc:1}

[A] |d :r !m :f ||

"#;

    assert_diagnostic_snapshot("timestamp_range_exception_error", source);
}

#[test]
fn test_range_not_allowed_error() {
    let source = r#"
[$] time={4,4} | voices={A}
---

[$] dynamics={f:0..3}

[A] |d :r !m :f ||

"#;

    assert_diagnostic_snapshot("range_not_allowed_error", source);
}

#[test]
fn test_range_out_of_bounds_error() {
    let source = r#"
[$] key={C} | time={3,4} | tempo={70} | voices={A}
---

[$] dynamics={cresc:0..6}

[A] |d :- .d :d ||

--

[A] |r :- .r :r ||

"#;

    assert_diagnostic_snapshot("inclusive_range_out_of_bounds_error", source);
}

#[test]
fn test_invalid_voice_error() {
    let source = r#"
[$] time={4,4} | voices={A}
---

[E] |d :r !m :f ||

"#;

    assert_diagnostic_snapshot("invalid_voice_error", source);
}

#[test]
fn test_invalid_note_distribution_error() {
    let source = r#"
[$] time={4,4} | voices={S}
---

[S] |d.d.r :r !m :f ||

"#;

    assert_diagnostic_snapshot("invalid_note_distribution_error", source);
}

#[test]
fn test_pulse_mismatch_error() {
    let source = r#"
[$] time={4,4} | voices={S,T}
---

[S] |d :r !m :f |s :l !t :d+1 ||
[T] |d :r !m :f ||

"#;

    assert_diagnostic_snapshot("pulse_mismatch_error", source);
}

#[test]
fn test_voice_mismatch_error() {
    let source = r#"
[$] time={4,4} | voices={S,T}
---

[S] |d :r !m :f |s :l !t :d+1 ||

"#;

    assert_diagnostic_snapshot("voice_mismatch_error", source);
}

#[test]
fn test_unmatched_underline_error() {
    let source = r#"
[$] time={4,4} | voices={S}
---

[S] |`d :r !m :f |s :l !t :d+1 ||

"#;

    assert_diagnostic_snapshot("unmatched_underline_error", source);
}

#[test]
fn test_mismatched_verse_warning() {
    let source = r#"
[#] verses={1}

[$] time={4,4} | voices={S}
---

[S] |d :r !m :f ||
[2] do re mi fa

"#;

    assert_diagnostic_snapshot("mismatched_verse_warning", source);
}

#[test]
fn test_missing_lyrics_anchor_error() {
    let source = r#"
[#] verses={1}

[$] time={4,4} | voices={S}
---

[S] |d :r !m :f ||
[1] do re mi fa\

--

[S] |d :r !m :f ||
[1] do re mi fa

"#;

    assert_diagnostic_snapshot("missing_lyrics_anchor_error", source);
}

#[test]
fn test_invalid_prolongation_error() {
    let source = r#"
[$] time={4,4} | voices={S}
---

[S] |- :r !m :f ||
"#;

    assert_diagnostic_snapshot("invalid_prolongation_error", source);
}

#[test]
fn test_pulse_accent_mismatch_error() {
    let source = r#"
[$] time={4,4} | voices={S}
---

[S] |d :r !m |f ||
"#;

    assert_diagnostic_snapshot("pulse_accent_mismatch_error", source);
}

#[test]
fn test_trailing_lyric_error() {
    let source = r#"
[#] verses={1}

[$] time={4,4} | voices={S}
---

[S] |d :r !m :f ||
[1] do re mi fa so
"#;

    assert_diagnostic_snapshot("trailing_lyric_error", source);
}

#[test]
fn test_verse_count_error() {
    let source = r#"
[#] verses={2}

[$] time={4,4} | voices={S}
---

[S] |d :r !m :f ||
[1] do re mi fa
"#;

    assert_diagnostic_snapshot("verse_count_error", source);
}

#[test]
fn test_mixed_wildcard_and_numbered_lyrics_error() {
    let source = r#"
[#] verses={2}

[$] time={4,4} | voices={S}
---

[S] |d :r !m :f ||
[*] do re mi fa
[1] so la ti do

"#;

    assert_diagnostic_snapshot("mixed_wildcard_and_numbered_lyrics_error", source);
}

#[test]
fn test_undefined_verse_metdata_error() {
    let source = r#"
[$] time={4,4} | voices={S}
---

[S] |d :r !m :f ||
[1] do re mi fa
"#;

    assert_diagnostic_snapshot("undefined_verse_metdata_error", source);
}

#[test]
fn test_undefined_voice_parameter_error() {
    let source = r#"
[$] time={4,4}
---

[S] |d :r !m :f ||
"#;

    assert_diagnostic_snapshot("undefined_voice_parameter_error", source);
}

#[test]
fn test_undefined_time_parameter_error() {
    let source = r#"
[$] voices={S}
---

[S] |d :r !m :f ||
"#;

    assert_diagnostic_snapshot("undefined_time_parameter_error", source);
}

#[test]
fn test_non_top_level_override_error() {
    let source = r#"
[$] time={4,4} | voices={S,T}
---

[S] |d :r !m :f ||

++

[$] key={C}

[T] |d :r !m :f ||
"#;

    assert_diagnostic_snapshot("non_top_level_override_error", source);
}

#[test]
fn test_unused_lyrics_join_error() {
    let source = r#"
[#] verses={1}

[$] time={4,4} | voices={S}
---

[S] |d :r !m :f ||
[1] do re mi fa\ @@

"#;

    assert_diagnostic_snapshot("unused_lyrics_join_error", source);
}

#[test]
fn test_section_relative_params() {
    let source = r#"
[$] key={C} | time={4,4} | voices={S}

---

[$] dynamics={p}

[S] |d :r !m :f ||

--

[$] key={Gb:0}
[$] dynamics={cresc:0..4}

[S] |s :l !t :d+1 ||

--

[S] |d :r !m :f ||
"#;

    assert_diagnostic_snapshot("section_relative_params", source);
}

#[test]
fn test_section_cross_boundary_index() {
    let source = r#"
[$] key={C} | time={4,4} | voices={S}

---

[$] dynamics={p, cresc:1..5, f:5}

[S] |d :r !m :f ||

--

[S] |s :l !t :d+1 ||
"#;

    assert_diagnostic_snapshot("section_cross_boundary_index", source);
}

#[test]
fn test_unmatched_timestamp_error() {
    let source = r#"
[$] time={4,4} | voices={S}
---

[$] dynamics={f:6}

[S] |d :r !m :f ||
"#;

    assert_diagnostic_snapshot("unmatched_timestamp_error", source);
}

#[test]
fn test_unmatched_mark_timestamp() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S}
---

[$] mark={S:1}

[S] :         .s-1      ||
"#;

    assert_diagnostic_snapshot("unmatched_mark_timestamp", source);
}

#[test]
fn test_unknown_directive_error() {
    let source = r#"
;; @invalid foo="bar"
[$] time={4,4} | voices={S}
---
[S] |d :r !m :f ||
"#;

    assert_diagnostic_snapshot("unknown_directive_error", source);
}

#[test]
fn test_file_directive_toolchain() {
    let source = r#"
;; @file toolchain="0.1.0-beta.2"

[#] title="foo"
[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||
"#;

    assert_diagnostic_snapshot("file_directive_toolchain", source);
}

#[test]
fn test_unsupported_toolchain_error() {
    let source = r#"
;; @file toolchain="0.1.0-alpha"

[#] title="foo"
[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||
"#;

    assert_diagnostic_snapshot("unsupported_toolchain_error", source);
}

#[test]
fn test_invalid_directive_value_error() {
    let source = r#"
;; @style name="note-text" | font-style={"invalid"} | font-size={0}

[#] title="Invalid directive"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#;

    assert_diagnostic_snapshot("invalid_directive_value_error", source);
}

#[test]
fn test_section_voice_selection_error() {
    let source = r#"
[$] key={C} | time={4,4} | voices={S,A,T,B}
---

[$] voices={5}

[S] |d :r !m :f ||

--

[$] voices={3,1}

[T] |d :r !m :f ||
[S] |d :r !m :f ||

--

[$] voices={1,3}

[S] |d :r !m :f ||
[A] |d :r !m :f ||
"#;

    assert_diagnostic_snapshot("section_voice_selection_error", source);
}

#[test]
fn test_group_voices() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S,A,T,B}

---

[+] |d :r !m :f ||

--

[$] unison={1,2}
[+] |d :r !m :f ||

++

[$] unison={3,4}
[+] |d :r !m :f ||

--

[S] |d :r !m :f ||
[+] |s :l !t :d+1 ||
"#;

    assert_diagnostic_snapshot("group_voices", source);
}

#[test]
fn test_group_invalid_reference_error() {
    let source = r#"
[$] key={C} | time={4,4} | voices={S,A}

---

[$] unison={1,3}
[+] |d :r !m :f ||
"#;

    assert_diagnostic_snapshot("group_invalid_reference_error", source);
}

#[test]
fn test_group_unselected_voice_error() {
    let source = r#"
[$] key={C} | time={4,4} | voices={S,A,T,B}

---

[$] voices={1,2}
[$] unison={2,3}
[+] |d :r !m :f ||
"#;

    assert_diagnostic_snapshot("group_unselected_voice_error", source);
}

#[test]
fn test_group_mismatch_error() {
    let source = r#"
[$] key={C} | time={4,4} | voices={S,A,T,B}

---

[$] unison={1,2}
[S] |d :r !m :f ||
[+] |d :r !m :f ||
[B] |d :r !m :f ||
"#;

    assert_diagnostic_snapshot("group_mismatch_error", source);
}

#[test]
fn test_group_empty_error() {
    let source = r#"
[$] key={C} | time={4,4} | voices={S,A,T,B}

---

[S] |d :r !m :f ||
[A] |d :r !m :f ||
[T] |d :r !m :f ||
[B] |d :r !m :f ||
[+] |d :r !m :f ||
"#;

    assert_diagnostic_snapshot("group_empty_error", source);
}
