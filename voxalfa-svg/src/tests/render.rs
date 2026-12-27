use crate::{
    RenderOptions,
    fonts::{FontFace, FontFaces},
    render_pages, render_pages_with, render_pages_with_fonts,
};
use voxalfa_core::{output::FinalOutput, validation::Validator};

fn render(output: &FinalOutput) -> crate::Result<String> {
    render_pages(output).map(|pages| pages.join("\n"))
}

fn render_with(output: &FinalOutput, options: RenderOptions) -> crate::Result<String> {
    render_pages_with(output, options).map(|pages| pages.join("\n"))
}

fn analyze(source: &str) -> FinalOutput {
    let mut validator = Validator::init().unwrap();
    let output = validator.analyze(source);

    assert!(
        !output.has_error(),
        "unexpected diagnostics: {:#?}",
        output.diagnostics
    );

    output
}

#[test]
fn test_notes_and_lyrics() {
    let output = analyze(
        r#"

[#] title="Render test"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S,A}

---

[S] |d :r !m :f ||
[A] |m :f !s :l ||

[1] do re mi fa

"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains("<svg"));
    assert!(svg.contains("class=\"note-text\" data-note="));
    assert!(svg.contains("data-section=\"0\""));
    assert!(svg.contains(">d</text>"));
    assert!(svg.contains("class=\"lyrics-text\">do</text>"));
}

#[test]
fn test_verses_filter() {
    let output = analyze(
        r#"
;; @verses include={2}

[#] verses={2}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
[2] so la ti da
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="lyrics-text">so</text>"#));
    assert!(!svg.contains(r#"class="lyrics-text">do</text>"#));
}

#[test]
fn test_wildcard_lyrics() {
    let output = analyze(
        r#"

[#] title="Wildcard lyrics"
[#] verses={2}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa @@
[2] do2 re2 mi2 fa2 @@

--

[S] |s :l !t :d+1 ||

[*] so la ti do
"#,
    );

    let svg = render(&output).unwrap();

    assert_eq!(svg.matches(r#"class="lyrics-text">so</text>"#).count(), 1);
}

#[test]
fn test_per_voice_wildcard_lyrics() {
    let output = analyze(
        r#"

[#] title="Per-voice wildcard"
[#] verses={2}

[$] key={C} | time={4,4} | tempo={100} | voices={S,A}

---

[S] |d :r !m :f ||
[*] sun moon star sky

++

[A] |d :r !m :f ||
[*] red green blue gold
"#,
    );

    let svg = render(&output).unwrap();

    assert_eq!(svg.matches(r#"class="lyrics-text">sun</text>"#).count(), 1);
    assert_eq!(svg.matches(r#"class="lyrics-text">red</text>"#).count(), 1);
}

#[test]
fn test_lyric_hyphen() {
    let output = analyze(
        r#"

[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m ||

[1] har_ mo_ ny.
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="lyrics-text">har-</text>"#));
    assert!(svg.contains(r#"class="lyrics-text">mo-</text>"#));
    assert!(svg.contains(r#"class="lyrics-text">ny.</text>"#));
}
#[test]
fn test_header_layout() {
    let output = analyze(
        r#"

[#] title="Header layout"
[#] author={"Alice"}
[#] composer={"Bob"}
[#] language="fr"
[#] meter="8.8.8.8"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"text-anchor="middle" class="title-text">Header layout</text>"#));
    assert!(svg.contains(r#"text-anchor="start" class="author-text">Alice</text>"#));
    assert!(svg.contains(r#"text-anchor="end" class="composer-text">Bob</text>"#));
    assert!(svg.contains(r#"text-anchor="start" class="key-text">Do est C</text>"#));
    assert!(svg.contains(r#"text-anchor="start" class="time-text">4/4</text>"#));
    assert!(svg.contains(r#"text-anchor="start" class="bpm-label">M. 100.</text>"#));
    assert!(svg.contains(r#"text-anchor="middle" class="meter-text">8.8.8.8.</text>"#));
}

#[test]
fn test_custom_header_rows() {
    let output = analyze(
        r#"
;; @header-row center="{{title}}" | center-style="title-text"
;; @header-row left={"Author: ", "{{author}}"} | left-style={"header-text", "author-text"} | right={"Music: ", "{{composer}}"} | right-style={"header-text", "composer-text"}
;; @header-row left={"Do: {{key}}", "{{time}}", "{{tempo}}"} | left-style={"key-text", "time-text", "tempo-label"}

;; @tempo value={130} | text="allegro."

[#] title="Custom header"
[#] author={"Alice"}
[#] composer={"Bob"}
[#] language="en"
[#] meter="4.4"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={130} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="title-text">Custom header</text>"#));
    assert!(svg.contains(r#"class="header-text">Author: </text>"#));
    assert!(svg.contains(r#"class="author-text">Alice</text>"#));
    assert!(svg.contains(r#"class="composer-text">Bob</text>"#));
    assert!(svg.contains(r#"class="key-text">Do: C</text>"#));
    assert!(svg.contains(r#"class="time-text">4/4</text>"#));
    assert!(svg.contains(r#"class="tempo-label">130</text>"#));
    assert!(!svg.contains(r#"class="meter-text""#));
}

#[test]
fn test_rows_with_indexed_fields() {
    let output = analyze(
        r#"
;; @header-row left="{{author:2}}" | left-style="author-text" | right="{{composer:1}}" | right-style="composer-text"
;; @header-row center="{{arranger:3}}" | center-style="arranger-text"

[#] title="Indexed header"
[#] author={"Alice", "Bob"}
[#] composer={"Carol"}
[#] arranger={"Dan", "Eve", "Frank"}
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="author-text">Bob</text>"#));
    assert!(svg.contains(r#"class="composer-text">Carol</text>"#));
    assert!(svg.contains(r#"class="arranger-text">Frank</text>"#));
    assert!(!svg.contains("Alice"));
}

#[test]
fn test_style_merges_with_defaults() {
    let output = analyze(
        r#"
;; @style name="key-text" | color="red"

[#] title="Merged style"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#,
    );
    let mut options = RenderOptions::default();
    options.apply_directives(&output.header.directives);

    assert_eq!(options.elements.key.color.as_deref(), Some("red"));
    assert_eq!(
        options.elements.key.box_style.margin.right,
        crate::renderer::constants::HEADER_KEY_RIGHT_MARGIN
    );
}

#[test]
fn test_system_columns() {
    let output = analyze(
        r#"
;; @system margin-bottom={10} | pulse-padding={4}

[#] title="System columns"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#,
    );
    let mut options = RenderOptions::default();
    options.apply_directives(&output.header.directives);

    assert_eq!(options.system_layout.block.box_style.margin.bottom, 10.0);
    assert_eq!(options.system_layout.pulse_padding, 4.0);
}

#[test]
fn test_custom_style() {
    let output = analyze(
        r#"
;; @style name="credit" | font-size={10} | color="red"
;; @header-row left="Author: {{author}}" | left-style="credit"

[#] title="Custom style"
[#] author={"Alice"}
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(".credit {"));
    assert!(svg.contains(r#"class="credit">Author: Alice</text>"#));
}

#[test]
fn test_custom_header_literal_braces() {
    let output = analyze(
        r#"
;; @header-row left={"{{author}}", " {literal}"} | left-style={"author-text", "header-text"}

[#] title="Braces"
[#] author={"Alice"}
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="author-text">Alice</text>"#));
    assert!(svg.contains("{literal}</text>"));
}

#[test]
fn test_header_row_style_spacing() {
    let output = analyze(
        r#"
;; @style name="row-gap" | margin-bottom={40}
;; @header-row left="First" | style="row-gap"
;; @header-row left="Second"

[#] title="Spacing"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#,
    );

    let svg = render(&output).unwrap();
    let y_of = |text: &str| {
        svg.lines()
            .find(|line| line.contains(text))
            .and_then(|line| line.split("y=\"").nth(1))
            .and_then(|value| value.split('"').next())
            .and_then(|value| value.parse::<f32>().ok())
            .expect("header text y position")
    };

    assert!(y_of("First") + 40.0 <= y_of("Second"));
}

#[test]
fn test_custom_header_wraps() {
    let output = analyze(
        r#"
;; @page width={220} | height={800} | margin={20}
;; @header-row left="A very long left header that must wrap" | right="Right side"

[#] title="Wrapping"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#,
    );

    let svg = render(&output).unwrap();

    let header = svg
        .split("<text x=")
        .filter(|part| part.contains(r#"class="header-text""#))
        .count();

    assert!(header >= 3, "expected the long header cell to wrap");
}

#[test]
fn test_time_and_jumps() {
    let output = analyze(
        r#"

[#] title="Markers"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

--

[$] time={3,4} | jump={DS} | mark={S}

[S] |d :r :m ||

--

[$] jump={DSC} | mark={F} | repeat={2}

[S] |d :r :m ||

--

[$] mark={C}

[S] |d :r :m ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="time-label">3/4</text>"#));
    assert!(svg.contains(r#"class="jump-label">D.S.</text>"#));
    assert!(svg.contains(r#"class="jump-label">D.S. al Coda x 2</text>"#));
    assert!(svg.contains(r#"class="mark-label">Fine</text>"#));
    assert!(svg.contains(r#"class="mark-label">Coda</text>"#));
    assert!(svg.contains(r#"class="marker marker-segno""#));
}

#[test]
fn test_accidentals() {
    let output = analyze(
        r#"

[#] title="Accidental keys"
[#] language="en"

[$] key={Bb} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

--

[$] key={Ab}

[S] |d :r !m :f ||

--

[$] key={F#}

[S] |d :r !m :f ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="key-text">Do is B♭</text>"#));
    assert!(svg.contains(r#"class="key-label">Do is A♭</text>"#));
    assert!(svg.contains(r#"class="key-label">Do is F♯</text>"#));
}

#[test]
fn test_bridge_key_label() {
    let output = analyze(
        r#"

[#] title="Bridge"

[$] key={C} | time={2,4} | tempo={100} | voices={S,A}

---

[$] bridge={G:1.5}

[S] |d .r :m .f ||

++

[A] |d :r ||

--

[$] key={G}

[S] |s :l ||
[A] |s :l ||
"#,
    );

    let svg = render(&output).unwrap();

    assert_eq!(
        svg.matches(r#"class="key-label">Do is G</text>"#).count(),
        1
    );
}

#[test]
fn test_bridge_tone() {
    let output = analyze(
        r#"

[#] title="Bridge tone"

[$] key={C} | time={2,4} | tempo={100} | voices={S}

---

[$] key={G}

[S] |d+2 :r+2 ||
"#,
    );

    let svg = render(&output).unwrap();
    let bridge = svg
        .lines()
        .find(|line| line.contains(r#"class="bridge-text""#))
        .expect("bridge tone should be rendered");

    assert!(bridge.contains(">s</text>"));
    assert_eq!(svg.matches(r#"class="bridge-text""#).count(), 1);
    assert_eq!(
        svg.lines()
            .filter(
                |line| line.contains(r#"class="bridge-octave-text""#) && line.contains(">1</text>")
            )
            .count(),
        1
    );
}

#[test]
fn test_bridge_tone_uses_bridge_param() {
    let output = analyze(
        r#"

[#] title="Bridge tone"

[$] key={C} | time={2,4} | tempo={100} | voices={S,A}

---

[$] bridge={G:1.5}

[S] |d .r :m .f ||

++

[A] |d :r ||

--

[$] key={G}

[S] |s :l ||

++

[A] |s :l ||
"#,
    );

    let svg = render(&output).unwrap();
    let bridges = svg
        .lines()
        .filter(|line| line.contains(r#"class="bridge-text""#))
        .collect::<Vec<_>>();

    assert_eq!(bridges.len(), 2);
    assert!(bridges.iter().any(|line| line.contains(">d</text>")));
    assert!(bridges.iter().any(|line| line.contains(">r</text>")));
    assert_eq!(
        svg.matches(r#"class="key-label">Do is G</text>"#).count(),
        1
    );
}

#[test]
fn test_bridge_tone_disabled() {
    let output = analyze(
        r#"

;; @key bridge-tone={false}

[#] title="Bridge tone"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[$] key={G}

[S] |s :l !t :d+1 ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(!svg.contains(r#"class="bridge-text""#));
}

#[test]
fn test_labels() {
    let output = analyze(
        r#"

[#] title="Labels"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

;; @label text="Intro" | index={0}

[S] |d :r !m :f ||

--

;; @label text="Chorus" | index={2} | align="center"

[S] |s :l !t :d+1 ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="mark-label">Intro</text>"#));
    assert!(svg.contains(r#"class="mark-label">Chorus</text>"#));
}

#[test]
fn test_touches() {
    let output = analyze(
        r#"

[#] title="Touches"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

--

[$] touches={fermata:0, staccato:1, marcato:2}

[S] |d :r !m :f ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="touch-fermata""#));
    assert!(svg.contains(r#"class="touch-fill touch-staccato""#));
    assert!(svg.contains(r#"class="touch-marcato""#));
}

#[test]
fn test_hairpin_across_sections() {
    let output = analyze(
        r#"

[#] title="Merged hairpin"

[$] key={C} | time={3,4} | tempo={100} | voices={S}

---

[$] dynamics={cresc:0..5}

[S] |d :- .d :d ||

--

[S] |m :- .m :m ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="dynamic-hairpin""#));
    assert!(!svg.contains(r#"class="span-dash""#));
}

#[test]
fn test_cross_section_point_index() {
    let output = analyze(
        r#"

[#] title="Cross-section index"
[#] language="en"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[$] key={D:4} | touches={fermata:4}

[S] |d :r !m :f ||

--

[S] |s :l !t :d+1 ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="key-label">Do is D</text>"#));
    assert!(svg.contains(r#"class="touch-fermata""#));
}

#[test]
fn test_hairpin_continuation() {
    let output = analyze(
        r#"

;; @page width={300} | height={1000}

[#] title="Split hairpin"

[$] key={C} | time={3,4} | tempo={100} | voices={S}

---

[$] dynamics={cresc:0..5}

[S] |d :- .d :d ||

--

[S] |m :- .m :m ||
"#,
    );

    let svg = render(&output).unwrap();

    assert_eq!(
        svg.matches(r#"class="dynamic-label">cresc.</text>"#)
            .count(),
        1
    );
    assert_eq!(svg.matches(r#"class="span-dash""#).count(), 2);
}

#[test]
fn test_key_tempo_dynamics() {
    let output = analyze(
        r#"

[#] title="Labels"
[#] language="en"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

;; @tempo value={130} | text="allegro."

---

[S] |d :r !m :f ||

--

[$] key={D} | tempo={130}
[$] dynamics={p:0, mf:2, cresc:1..2}

[S] |d :r !m :f ||

--

[$] tempo={120}

[S] |d :r !m :f ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="key-label">Do is D</text>"#));
    assert!(svg.contains(r#"class="tempo-label">allegro.</text>"#));
    assert!(svg.contains(r#"class="bpm-label">M. 120.</text>"#));
    assert!(svg.contains(
        ".bpm-label {\n      font-family: 'Libre Caslon Text', serif;\n      font-size: 12.00px;\n      font-weight: 400;\n      font-style: normal;"
    ));
    assert!(svg.contains(r#"class="dynamic-label">p</text>"#));
    assert!(svg.contains(r#"class="dynamic-label">mf</text>"#));
    assert!(!svg.contains(r#"class="dynamic-label">cresc</text>"#));
}

#[test]
fn test_volta_endings() {
    let output = analyze(
        r#"

[#] title="Volta"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

--

[$] ending={1} | jump={DS}

[S] |d :r !m :f ||

--

[$] ending={2}

[S] |d :r !m :f ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="volta""#));
    assert!(svg.contains(r#"class="volta-label">1.</text>"#));
    assert!(svg.contains(r#"class="volta-label">2.</text>"#));
}

#[test]
fn test_multi_voice_lyrics() {
    let output = analyze(
        r#"

[#] title="Multi lyric"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S,A,T,B}

---

[S] |d :r !m :f ||
[A] |m :f !s :l ||

[1] do re mi fa

++

[T] |d :r !m :f ||
[B] |m :f !s :l ||

[1] la ti do re

"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(">do<"));
    assert!(svg.contains(">la<"));
}

#[test]
fn test_virtual_columns() {
    let output = analyze(
        r#"

[#] title="Expanded pulses"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S,A}

---

[S] |d.r :m ||
[A] | :m ||

[1] do re mi
"#,
    );

    let svg = render(&output).unwrap();

    // The second voice's first pulse is expanded from the first voice's
    // subdivision. Its virtual columns must not render dividers.
    assert_eq!(svg.matches(r#"class="divider-text">.</text>"#).count(), 1);
}

#[test]
fn test_element_fonts() {
    let output = analyze(
        r#"
;; @style name="note-text" | font-family={"Custom Note"} | font-size={18}
;; @style name="lyrics-text" | font-size={9}
;; @style name="jump-label" | font-size={15}

[#] title="Directives"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#,
    );

    let mut options = RenderOptions::default();
    options.apply_directives(&output.header.directives);

    assert_eq!(
        options.elements.note.font_family.as_deref(),
        Some("Custom Note")
    );
    assert_eq!(options.elements.note.font_size, Some(18.0));
    assert_eq!(options.elements.lyrics.font_size, Some(9.0));
    assert_eq!(options.elements.jump.font_size, Some(15.0));

    let svg = render_with(&output, options).unwrap();

    assert!(svg.contains("font-family: 'Custom Note'"));
    assert!(svg.contains("font-family: 'Custom Note', serif;"));
    assert!(svg.contains("font-size: 18.00px;"));
    assert!(svg.contains(".lyrics-text {"));
    assert!(svg.contains("font-size: 9.00px;"));
}

#[test]
fn test_underline_thickness() {
    let output = analyze(
        r#"
;; @style name="note-text" | underline-stroke={3}
;; @style name="lyrics-text" | underline-stroke={4}

[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |`d :r !m :f` ||

[1] `do re mi fa`
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="underline" stroke-width="3.00""#));
    assert!(svg.contains(r#"class="underline" stroke-width="4.00""#));
}

#[test]
fn test_text_underline() {
    let output = analyze(
        r#"
;; @style name="title-text" | underline-stroke={2}
;; @style name="key-label" | underline-stroke={3}

[#] title="Underlined"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

--

[$] key={G}

[S] |d :r !m :f ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="title-text">Underlined</text>"#));
    assert!(svg.contains(r#"class="underline" stroke-width="2.00""#));
    assert!(svg.contains(r#"class="key-label">"#));
    assert!(svg.contains(r#"class="underline" stroke-width="3.00""#));
}

#[test]
fn test_custom_key_label_prefix() {
    let output = analyze(
        r#"
;; @key prefix="Do: " | label-style="do-text"
;; @style name="do-text" | font-size={12} | underline-stroke={1}

[#] title="Custom key"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

--

[$] key={G}

[S] |d :r !m :f ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="do-text">Do: G</text>"#));
    assert!(!svg.contains("Do:  G"));
    assert!(svg.contains(r#"class="underline" stroke-width="1.00""#));
}

#[test]
fn test_system_stroke_styles() {
    let output = analyze(
        r#"
;; @system barline-stroke={4} | brace-stroke={6}

[#] title="Strokes"

[$] key={C} | time={4,4} | tempo={100} | voices={S,A}

---

[S] |d :r !m :f ||
[A] |m :f !s :l ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(".barline {\n      stroke: #000000;\n      stroke-width: 4;"));
    assert!(
        svg.contains(".brace {\n      fill: none;\n      stroke: #000000;\n      stroke-width: 6;")
    );
}

#[test]
fn test_element_colors() {
    let output = analyze(
        r##"
;; @style name="title-text" | color={"#ff0000"}
;; @style name="time-text" | color={"rebeccapurple"}

[#] title="Colored"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"##,
    );

    let mut options = RenderOptions::default();
    options.apply_directives(&output.header.directives);

    assert_eq!(options.elements.title.color.as_deref(), Some("#ff0000"));
    assert_eq!(
        options.elements.time.color.as_deref(),
        Some("rebeccapurple")
    );

    let svg = render_with(&output, options).unwrap();

    assert!(svg.contains(".title-text {"));
    assert!(svg.contains("      fill: #ff0000;"));
    assert!(svg.contains("      fill: rebeccapurple;"));
    assert!(svg.contains(".footer-text {"));
    assert!(svg.contains("      fill: black;"));
    assert!(svg.contains(".note-text {"));
    assert!(svg.contains(
        ".note-text {\n      font-family: 'Libre Caslon Text', serif;\n      font-size: 13.00px;\n      font-weight: 700;\n      font-style: normal;\n      fill: black;"
    ));
}

#[test]
fn test_font_weight_style() {
    let output = analyze(
        r#"
;; @style name="title-text" | font-weight={"normal"}
;; @style name="tempo-label" | font-style={"normal"}
;; @style name="bpm-label" | font-style={"italic"}

[#] title="Font styles"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(
        ".title-text {\n      font-family: 'Libre Caslon Text', serif;\n      font-size: 18.00px;\n      font-weight: 400;\n      font-style: normal;"
    ));
    assert!(svg.contains(
        ".tempo-label {\n      font-family: 'Libre Caslon Text', serif;\n      font-size: 12.00px;\n      font-weight: 400;\n      font-style: normal;"
    ));
    assert!(svg.contains(
        ".bpm-label {\n      font-family: 'Libre Caslon Text', serif;\n      font-size: 12.00px;\n      font-weight: 400;\n      font-style: italic;"
    ));
    assert!(svg.contains(
        ".mark-label {\n      font-family: 'Libre Caslon Text', serif;\n      font-size: 12.00px;\n      font-weight: 400;\n      font-style: italic;"
    ));
    assert!(svg.contains(
        ".note-text {\n      font-family: 'Libre Caslon Text', serif;\n      font-size: 13.00px;\n      font-weight: 700;\n      font-style: normal;"
    ));
}

#[test]
fn test_face_set_fonts() {
    const CUSTOM_FONT: &[u8] = include_bytes!("../../fonts/LibreCaslonText-Regular.ttf");

    let output = analyze(
        r#"
;; @style name="note-text" | font-family={"Custom Note"} | font-weight={"normal"} | font-style={"italic"}

[#] title="Custom faces"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#,
    );

    let faces = FontFaces::default().with(FontFace::new("Custom Note", CUSTOM_FONT));
    let svg = render_pages_with_fonts(&output, &RenderOptions::default(), &faces)
        .unwrap()
        .join("\n");

    assert!(svg.contains("font-family: 'Custom Note', serif;"));
    assert!(svg.contains(
        ".note-text {\n      font-family: 'Custom Note', serif;\n      font-size: 13.00px;\n      font-weight: 400;\n      font-style: italic;"
    ));
    assert!(svg.contains(
        "@font-face {\n      font-family: 'Custom Note';\n      src: url('data:font/ttf;base64,"
    ));
}

#[test]
fn test_header_box() {
    let output = analyze(
        r#"
;; @page width={800} | height={1000} | margin-x={30} | margin-y={40}
;; @style name="title-text" | margin-top={10} | padding-x={4}
;; @style name="author-text" | margin-bottom={3}

[#] title="Boxed header"
[#] author={"Alice"}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||
"#,
    );

    let mut options = RenderOptions::default();

    options.apply_directives(&output.header.directives);

    assert_eq!(options.page.width, 800.0);
    assert_eq!(options.page.height, 1000.0);
    assert_eq!(options.page_margin.left, 30.0);
    assert_eq!(options.page_margin.right, 30.0);
    assert_eq!(options.page_margin.top, 40.0);
    assert_eq!(options.page_margin.bottom, 40.0);
    assert_eq!(options.elements.title.box_style.margin.top, 10.0);
    assert_eq!(options.elements.title.box_style.padding.left, 4.0);
    assert_eq!(options.elements.title.box_style.padding.right, 4.0);
    assert_eq!(options.elements.author.box_style.margin.bottom, 3.0);

    let svg = render_with(&output, options).unwrap();

    assert!(svg.contains(r#"viewBox="0 0 800.00 1000.00""#));
    assert!(svg.contains("class=\"title-text\""));
    assert!(svg.contains("class=\"author-text\""));
}

#[test]
fn test_font_stretch() {
    let output = analyze(
        r#"
;; @style name="note-text" | font-stretch={"condensed"}

[#] title="Stretch"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] do re mi fa
"#,
    );

    let mut options = RenderOptions::default();
    options.apply_directives(&output.header.directives);

    assert_eq!(
        options.elements.note.font_stretch,
        Some(voxalfa_core::ast::directives::FontStretch::Condensed)
    );

    let svg = render_with(&output, options).unwrap();

    assert!(svg.contains("font-stretch: condensed;"));
}

#[test]
fn test_printable_width() {
    let output = analyze(
        r#"
;; @page width={800} | height={1000} | margin-x={30} | margin-y={40}

[#] title="Brace bounds"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S,A}

---

[S] |d :r !m :f ||
[A] |m :f !s :l ||

[1] do re mi fa
"#,
    );

    let svg = render(&output).unwrap();

    for path in svg.split("<path d=\"").skip(1).filter_map(|chunk| {
        chunk
            .split_once("\" class=\"brace\"/>")
            .map(|(path, _)| path)
    }) {
        let numbers = path
            .split_whitespace()
            .filter_map(|token| token.parse::<f32>().ok())
            .collect::<Vec<_>>();

        for x in numbers.iter().step_by(2) {
            assert!(
                (30.0..=770.0).contains(x),
                "brace coordinate {x} escaped the printable width in {path}"
            );
        }
    }
}

#[test]
fn test_footer_hidden_on_single_page() {
    let output = analyze(
        r#"
;; @page width={300} | height={300} | margin={30}

[#] title="Footer"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(!svg.contains(r#"class="footer-text">1</text>"#));
}

#[test]
fn test_custom_footer_row() {
    let output = analyze(
        r#"
;; @page width={300} | height={300} | margin={30}
;; @footer-row right="Page {{page}}" | right-style="footer-text"

[#] title="Footer"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"class="footer-text">Page 1</text>"#));
}

#[test]
fn test_extra_rows() {
    let output = analyze(
        r#"
;; @page width={300} | height={180} | margin={20}
;; @header-row left="Header"
;; @style name="extra-gap" | margin-top={30}
;; @extra-row left="Extra text"
;; @extra-row left="Second extra text" | style="extra-gap"

[#] title="Extra row"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||
"#,
    );

    let pages = crate::render_pages(&output).unwrap();

    assert_eq!(pages.len(), 2);
    assert!(pages[0].contains(">Extra text</text>"));
    assert!(pages[0].contains(r#"class="note-text""#));
    assert!(!pages[0].contains("Second extra text"));
    assert!(pages[1].contains(">Second extra text</text>"));

    let system = pages[0].find(r#"class="note-text""#).unwrap();
    let extra = pages[0].find(">Extra text</text>").unwrap();

    assert!(extra > system);
}

#[test]
fn test_extra_row_lyrics() {
    let output = analyze(
        r#"
;; @verses include={1}
;; @extra-row left="2. {{verse:2}}"
;; @extra-row left="Refrain: {{refrain:1}}"

[#] verses={2}

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

[1] a b c d @@
[2] e f g h @@

--

[S] |d :r !m :f ||

[*] i j k l
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(">2. e f g h</text>"));
    assert!(svg.contains(">Refrain: i j k l</text>"));
}

#[test]
fn test_footer_page_number() {
    let output = analyze(
        r#"

;; @page width={200} | height={200} | margin-x={30} | margin-y={30}
;; @style name="footer-text" | font-size={30}

[#] title="Footer"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||

--

[S] |d :r !m :f ||

--

[S] |d :r !m :f ||

--

[S] |d :r !m :f ||

--

[S] |d :r !m :f ||

--

[S] |d :r !m :f ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(".footer-text {"));
    assert!(svg.contains("font-size: 30.00px"));
    assert!(svg.contains(r#"class="footer-text">1</text>"#));
    assert!(svg.contains(r#"class="footer-text">2</text>"#));
    assert!(!svg.contains(r#"class="footer-text">1 /"#));
}

#[test]
fn test_single_voice_curly() {
    let output = analyze(
        r#"

[#] title="Single voice braces"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||
"#,
    );

    let svg = render(&output).unwrap();

    assert_eq!(svg.matches(r#"class="brace"/>"#).count(), 1);
}

#[test]
fn test_layout_style_merge() {
    let output = analyze(
        r#"
;; @page width={600}
;; @system margin-top={30}

[#] title="Merge defaults"

[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||
"#,
    );

    let mut options = RenderOptions::default();

    options.apply_directives(&output.header.directives);

    assert_eq!(options.page.width, 600.0);
    assert_eq!(options.page_margin.top, 56.7);
    assert_eq!(options.page_margin.right, 56.7);
    assert_eq!(options.page_margin.bottom, 56.7);
    assert_eq!(options.page_margin.left, 56.7);
    assert_eq!(options.system_layout.block.box_style.margin.top, 30.0);
    assert_eq!(options.system_layout.block.box_style.margin.bottom, 10.0);
}

#[test]
fn test_borders() {
    let output = analyze(
        r##"
;; @page width={300} | height={400} | margin={20}
;; @style name="boxed-row" | border={2} | border-color="#ff0000" | padding={4}
;; @header-row left="Boxed" | style="boxed-row"
;; @header margin-top={4} | padding={3} | border-top={1} | border-bottom={2} | border-color="#112233"
;; @footer padding={2} | border-top={1} | border-color="red"
;; @footer-row center="Page {{page}}" | center-style="footer-text"

[#] title="Borders"
[$] key={C} | time={4,4} | tempo={100} | voices={S}

---

[S] |d :r !m :f ||
"##,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(
        r##"<path d="M20.00 24.00h260.00v1.00h-260.00zM20.00 73.99h260.00v2.00h-260.00z" fill="#112233" class="border"/>"##
    ));
    assert!(svg.contains(
        r##"<path d="M23.00 28.00h254.00v2.00h-254.00zM23.00 68.99h254.00v2.00h-254.00zM23.00 30.00v38.99h2.00v-38.99zM275.00 30.00v38.99h2.00v-38.99z" fill="#ff0000" class="border"/>"##
    ));
    assert_eq!(svg.matches(r##"fill="red" class="border""##).count(), 1);
}

#[test]
fn test_section_voice_subset() {
    let output = analyze(
        r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S,A,T,B}
---

[$] voices={1,3}

[S] |d :r !m :f ||
[T] |d :r !m :f ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"data-note="v0:"#));
    assert!(svg.contains(r#"data-note="v2:"#));
    assert!(!svg.contains(r#"data-note="v1:"#));
    assert!(!svg.contains(r#"data-note="v3:"#));
}

#[test]
fn test_voice_labels() {
    let output = analyze(
        r#"
;; @system voice-label="always"

[$] key={C} | time={4,4} | tempo={100} | voices={S,A,T,B}

---

[$] unison={1,2}
[+] |d :r !m :f ||
[T] |d :r !m :f ||
[B] |s :l !t :d ||
"#,
    );

    let svg = render(&output).unwrap();
    let labels = svg
        .lines()
        .filter(|line| line.contains(r#"class="voice-label""#))
        .collect::<Vec<_>>();

    assert_eq!(labels.len(), 3);
    assert!(labels.iter().any(|line| line.contains(">S, A</text>")));
    assert!(labels.iter().any(|line| line.contains(">T</text>")));
    assert!(labels.iter().any(|line| line.contains(">B</text>")));
    assert!(
        labels
            .iter()
            .all(|line| line.contains(r#"text-anchor="end""#))
    );
    assert!(svg.contains(
        ".voice-label {\n      font-family: 'Libre Caslon Text', serif;\n      font-size: 11.00px;\n      font-weight: 400;"
    ));
}

#[test]
fn test_voice_include() {
    let output = analyze(
        r#"
;; @voice include={1,3}
;; @system voice-label="always"

[$] key={C} | time={4,4} | tempo={100} | voices={S,A,T}

---

[S] |d :r !m :f ||
[A] |s :l !t :d ||
[T] |d :r !m :f ||
"#,
    );

    let svg = render(&output).unwrap();

    assert!(svg.contains(r#"data-note="v0:"#));
    assert!(svg.contains(r#"data-note="v2:"#));
    assert!(!svg.contains(r#"data-note="v1:"#));
    assert!(svg.contains(">S</text>"));
    assert!(svg.contains(">T</text>"));
    assert!(!svg.contains(">A</text>"));
    assert_eq!(svg.matches(r#"class="voice-label""#).count(), 2);
}

#[test]
fn test_unison_grouping() {
    let output = analyze(
        r#"
[#] verses={1}

[$] key={C} | time={4,4} | tempo={100} | voices={S,A,T,B}
---

[$] unison={1,2}
[+] |d :r !m :f ||
[1] do re mi fa

++

[$] unison={3,4}
[+] |d :r !m :f ||
[1] do re mi fa
"#,
    );

    let svg = render(&output).unwrap();

    assert_eq!(svg.matches(r#"class="note-text""#).count(), 8);
    assert_eq!(svg.matches(r#"class="lyrics-text""#).count(), 4);
    assert!(svg.contains(r#"data-note="v0:"#));
    assert!(svg.contains(r#"data-note="v2:"#));
    assert!(!svg.contains(r#"data-note="v1:"#));
    assert!(!svg.contains(r#"data-note="v3:"#));
}
