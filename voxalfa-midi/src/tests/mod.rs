use voxalfa_core::validation::Validator;

use crate::{Converter, tests::utils::run_snapshot};

mod utils;

#[test]
fn test_c_major_scale_alto() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={50} | voices={A}

---

[A] |d :r !m :f |s :l !t :d+1 ||"#;

    run_snapshot("test_c_major_scale_alto", source);
}

#[test]
fn test_timed_tempo() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={60} | voices={A}

---

[$] tempo={90:2, 130:4}

[A] |d :r !m :f |s :l !t :d+1 ||"#;

    run_snapshot("test_timed_tempo", source);
}

#[test]
fn test_progressive_tempo() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={60} | voices={A}

---

[$] tempo={rit}

[A] |d :r !m :f ||"#;

    run_snapshot("test_progressive_tempo", source);
}

#[test]
fn test_tempo_range() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={60} | voices={A}

---

[$] tempo={accel:1..3}

[A] |d :r !m :f |s :l !t :d+1 ||"#;

    run_snapshot("test_tempo_range", source);
}

#[test]
fn test_simple_loop() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={50} | voices={A}

---

[A] |d :r !m :f ||

--

[$] mark={S} | jump={DS}

[A] |s :l !t :d+1 ||"#;

    run_snapshot("test_simple_loop", source);
}

#[test]
fn test_mark_in_subsection() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={50} | voices={S,A}

---

[S] |d :r !m :f ||
[A] |d :r !m :f ||

--

[$] mark={S}

[S] |s :l !t :d+1 ||

++

[A] |- :- !- :- ||

--

[$] jump={DS}

[S] |m :- !- :- ||
[A] |m :- !- :- ||
"#;

    let mut validator = Validator::init().unwrap();
    let output = validator.analyze(source);

    assert!(!output.has_error(), "{:?}", output.diagnostics);
    Converter::new(&output).convert().unwrap();
}

#[test]
fn test_repeated_loop() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={50} | voices={A}

---

[$] jump={DC} | repeat={2}

[A] |d :r !m :f ||"#;

    run_snapshot("test_repeated_loop", source);
}

#[test]
fn test_dc_al_fine() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={50} | voices={A}

---

[$] mark={F}

[A] |d :r !m :f ||

--

[$] jump={DCF}

[A] |s :l !t :d+1 ||"#;

    run_snapshot("test_ds_al_fine", source);
}

#[test]
fn test_dc_al_coda() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={50} | voices={A}

---

[$] mark={TC}

[A] |d :r !m :f ||

--

[$] jump={DCC}

[A] |s :l !t :d+1 ||

--

[$] mark={C}

[A] |m :- !- :-  ||

"#;

    run_snapshot("test_dc_al_coda", source);
}

#[test]
fn test_inclusive_dynamic_range() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={50} | voices={A}

---

[$] dynamics={p:0, cresc:0.5..1}

[A] |d ,r .m ,f :s .l !d :r ||

--

[A] |d :r !m :f ||"#;

    run_snapshot("test_inclusive_dynamic_range", source);
}

#[test]
fn test_explicit_dynamic_target() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={50} | voices={A}

---

[$] dynamics={p:0, cresc:0.5..1, f:1}

[A] |d ,r .m ,f :s .l !d :r ||

--

[A] |d :r !m :f ||"#;

    run_snapshot("test_explicit_dynamic_target", source);
}

#[test]
fn test_adjacent_dynamic_ranges() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={50} | voices={A}

---

[$] dynamics={p:0, cresc:0..2, decresc:2..4}

[A] |d :r !m :f |s :l !t :d+1 ||"#;

    run_snapshot("test_adjacent_dynamic_ranges", source);
}

#[test]
fn test_section_voice_subset_rests() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S,A,T,B}
---

[$] voices={1,3}

[S] |d :r !m :f ||
[T] |d :r !m :f ||
"#;

    run_snapshot("test_section_voice_subset_rests", source);
}

#[test]
fn test_grouped_voices() {
    let source = r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S,A}

---

[+] |d :r !m :f ||
"#;

    run_snapshot("test_grouped_voices", source);
}
