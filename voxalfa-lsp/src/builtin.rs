#[derive(Debug, Clone, Copy)]
pub struct BuiltinValueSpec {
    pub label: &'static str,
    pub detail: &'static str,
    pub doc: &'static str,
}

pub const VOICE_BUILTINS: &[BuiltinValueSpec] = &[
    BuiltinValueSpec {
        label: "S",
        detail: "Soprano",
        doc: "Highest female voice part.",
    },
    BuiltinValueSpec {
        label: "A",
        detail: "Alto",
        doc: "Lowest female voice part.",
    },
    BuiltinValueSpec {
        label: "T",
        detail: "Tenor",
        doc: "Highest male voice part.",
    },
    BuiltinValueSpec {
        label: "B",
        detail: "Bass",
        doc: "Lowest male voice part.",
    },
];

pub const METER_BUILTINS: &[BuiltinValueSpec] = &[
    BuiltinValueSpec {
        label: "SM",
        detail: "S.M.",
        doc: "Short meter (6.6.8.6).",
    },
    BuiltinValueSpec {
        label: "CM",
        detail: "C.M.",
        doc: "Common meter (8.6.8.6).",
    },
    BuiltinValueSpec {
        label: "LM",
        detail: "L.M.",
        doc: "Long meter (8.8.8.8).",
    },
    BuiltinValueSpec {
        label: "PM",
        detail: "P.M.",
        doc: "Peculiar or irregular meter.",
    },
    BuiltinValueSpec {
        label: "SMD",
        detail: "S.M.D.",
        doc: "Doubled short meter (6.6.8.6.D.).",
    },
    BuiltinValueSpec {
        label: "CMD",
        detail: "C.M.D.",
        doc: "Doubled common meter (8.6.8.6.D.).",
    },
    BuiltinValueSpec {
        label: "LMD",
        detail: "L.M.D.",
        doc: "Doubled long meter (8.8.8.8.D.).",
    },
    BuiltinValueSpec {
        label: "PMD",
        detail: "P.M.D.",
        doc: "Doubled peculiar or irregular meter.",
    },
];

pub const KEY_BUILTINS: &[BuiltinValueSpec] = &[
    BuiltinValueSpec {
        label: "C",
        detail: "C Major / A Minor",
        doc: "Key signature with 0 sharps/flats.",
    },
    BuiltinValueSpec {
        label: "G",
        detail: "G Major / E Minor",
        doc: "Key signature with 1 sharp (F#).",
    },
    BuiltinValueSpec {
        label: "D",
        detail: "D Major / B Minor",
        doc: "Key signature with 2 sharps (F#, C#).",
    },
    BuiltinValueSpec {
        label: "A",
        detail: "A Major / F# Minor",
        doc: "Key signature with 3 sharps (F#, C#, G#).",
    },
    BuiltinValueSpec {
        label: "E",
        detail: "E Major / C# Minor",
        doc: "Key signature with 4 sharps.",
    },
    BuiltinValueSpec {
        label: "B",
        detail: "B Major / G# Minor",
        doc: "Key signature with 5 sharps.",
    },
    BuiltinValueSpec {
        label: "F#",
        detail: "F# Major / D# Minor",
        doc: "Key signature with 6 sharps.",
    },
    BuiltinValueSpec {
        label: "F",
        detail: "F Major / D Minor",
        doc: "Key signature with 1 flat (Bb).",
    },
    BuiltinValueSpec {
        label: "Bb",
        detail: "Bb Major / G Minor",
        doc: "Key signature with 2 flats (Bb, Eb).",
    },
    BuiltinValueSpec {
        label: "Eb",
        detail: "Eb Major / C Minor",
        doc: "Key signature with 3 flats.",
    },
    BuiltinValueSpec {
        label: "Ab",
        detail: "Ab Major / F Minor",
        doc: "Key signature with 4 flats.",
    },
    BuiltinValueSpec {
        label: "Db",
        detail: "Db Major / Bb Minor",
        doc: "Key signature with 5 flats.",
    },
    BuiltinValueSpec {
        label: "Gb",
        detail: "Gb Major / Eb Minor",
        doc: "Key signature with 6 flats.",
    },
];

pub const TEMPO_BUILTINS: &[BuiltinValueSpec] = &[
    BuiltinValueSpec {
        label: "grave",
        detail: "Grave",
        doc: "Extremely slow tempo (~40 BPM).",
    },
    BuiltinValueSpec {
        label: "largo",
        detail: "Largo",
        doc: "Broad, slow tempo (~50 BPM).",
    },
    BuiltinValueSpec {
        label: "adagio",
        detail: "Adagio",
        doc: "Slow tempo with expression (~70 BPM).",
    },
    BuiltinValueSpec {
        label: "andante",
        detail: "Andante",
        doc: "Walking tempo (~90 BPM).",
    },
    BuiltinValueSpec {
        label: "moderato",
        detail: "Moderato",
        doc: "Moderate speed (~110 BPM).",
    },
    BuiltinValueSpec {
        label: "allegro",
        detail: "Allegro",
        doc: "Fast, lively tempo (~130 BPM).",
    },
    BuiltinValueSpec {
        label: "vivace",
        detail: "Vivace",
        doc: "Brisk, lively tempo (~160 BPM).",
    },
    BuiltinValueSpec {
        label: "presto",
        detail: "Presto",
        doc: "Very fast tempo (~180 BPM).",
    },
    BuiltinValueSpec {
        label: "rit",
        detail: "Ritardando",
        doc: "Gradually slow down.",
    },
    BuiltinValueSpec {
        label: "rall",
        detail: "Rallentando",
        doc: "Gradually slow down.",
    },
    BuiltinValueSpec {
        label: "accel",
        detail: "Accelerando",
        doc: "Gradually speed up.",
    },
];

pub const MARK_BUILTINS: &[BuiltinValueSpec] = &[
    BuiltinValueSpec {
        label: "S",
        detail: "Segno",
        doc: "Section sign marker used for navigation repeats.",
    },
    BuiltinValueSpec {
        label: "C",
        detail: "Coda",
        doc: "Coda section marker indicating the concluding passage.",
    },
    BuiltinValueSpec {
        label: "TC",
        detail: "To Coda",
        doc: "Directive marking the jump-off point to the Coda.",
    },
    BuiltinValueSpec {
        label: "F",
        detail: "Fine",
        doc: "Marks the formal end of the piece.",
    },
];

pub const TOUCHES_BUILTINS: &[BuiltinValueSpec] = &[
    BuiltinValueSpec {
        label: "staccato",
        detail: "Staccato",
        doc: "Short, detached note articulation.",
    },
    BuiltinValueSpec {
        label: "fermata",
        detail: "Fermata",
        doc: "Sustain / hold note beyond standard duration.",
    },
    BuiltinValueSpec {
        label: "marcato",
        detail: "Marcato",
        doc: "Strongly accented note articulation.",
    },
];

pub const DYNAMICS_BUILTINS: &[BuiltinValueSpec] = &[
    BuiltinValueSpec {
        label: "ppp",
        detail: "Pianississimo",
        doc: "Extremely soft dynamic mark.",
    },
    BuiltinValueSpec {
        label: "pp",
        detail: "Pianissimo",
        doc: "Very soft dynamic mark.",
    },
    BuiltinValueSpec {
        label: "p",
        detail: "Piano",
        doc: "Soft dynamic mark.",
    },
    BuiltinValueSpec {
        label: "mp",
        detail: "Mezzo-piano",
        doc: "Moderately soft dynamic mark.",
    },
    BuiltinValueSpec {
        label: "mf",
        detail: "Mezzo-forte",
        doc: "Moderately loud dynamic mark.",
    },
    BuiltinValueSpec {
        label: "f",
        detail: "Forte",
        doc: "Loud dynamic mark.",
    },
    BuiltinValueSpec {
        label: "ff",
        detail: "Fortissimo",
        doc: "Very loud dynamic mark.",
    },
    BuiltinValueSpec {
        label: "fff",
        detail: "Fortississimo",
        doc: "Extremely loud dynamic mark.",
    },
    BuiltinValueSpec {
        label: "cresc",
        detail: "Crescendo",
        doc: "Gradually grow louder.",
    },
    BuiltinValueSpec {
        label: "decresc",
        detail: "Decrescendo",
        doc: "Gradually grow softer (same as dim).",
    },
    BuiltinValueSpec {
        label: "dim",
        detail: "Diminuendo",
        doc: "Gradually grow softer (same as decresc).",
    },
];

pub const JUMP_BUILTINS: &[BuiltinValueSpec] = &[
    BuiltinValueSpec {
        label: "DS",
        detail: "Dal Segno",
        doc: "Repeat playback starting from the Segno mark [S].",
    },
    BuiltinValueSpec {
        label: "DC",
        detail: "Da Capo",
        doc: "Repeat playback from the very beginning.",
    },
    BuiltinValueSpec {
        label: "DSC",
        detail: "Dal Segno al Coda",
        doc: "Repeat from Segno [S], then jump to Coda [C] at To Coda [TC].",
    },
    BuiltinValueSpec {
        label: "DSF",
        detail: "Dal Segno al Fine",
        doc: "Repeat from Segno [S] and end at Fine [F].",
    },
    BuiltinValueSpec {
        label: "DCC",
        detail: "Da Capo al Coda",
        doc: "Repeat from start, then jump to Coda [C] at To Coda [TC].",
    },
    BuiltinValueSpec {
        label: "DCF",
        detail: "Da Capo al Fine",
        doc: "Repeat from start and end at Fine [F].",
    },
];

pub const BARLINE_BUILTINS: &[BuiltinValueSpec] = &[BuiltinValueSpec {
    label: "double",
    detail: "Double barline",
    doc: "Draws a double barline, usually to mark the start of a major section.",
}];
