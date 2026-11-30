use std::fmt::Display;

use serde::Serialize;
use tree_sitter::Range;

use crate::{
    ast::{
        params::{SectionParams, SubSectionParams},
        symbols::{Field, SymbolTree},
    },
    data_types::TimedList,
    error::Error,
    ir::{BodyIr, SubSectionIr},
    output::FinalOutput,
    validation::Validator,
};

#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RangeDump {
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: usize,
    pub start_column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

impl From<Range> for RangeDump {
    fn from(range: Range) -> Self {
        Self {
            start_byte: range.start_byte,
            end_byte: range.end_byte,
            start_line: range.start_point.row,
            start_column: range.start_point.column,
            end_line: range.end_point.row,
            end_column: range.end_point.column,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BodyDump {
    pub sections: Vec<SectionDump>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SectionDump {
    pub index: usize,
    pub merge: bool,
    pub base_index: f32,
    pub range: RangeDump,
    pub time: Option<FieldDump>,
    pub ending: Option<FieldDump>,
    pub repeat: Option<FieldDump>,
    pub params: Vec<ParamDump>,
    pub sub_sections: Vec<SubSectionDump>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FieldDump {
    pub value: String,
    pub range: RangeDump,
    pub declaration_range: RangeDump,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SubSectionDump {
    pub index: usize,
    pub range: RangeDump,
    pub params: Vec<ParamDump>,
    pub notes: Vec<NoteDump>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ParamDump {
    pub key: String,
    pub line: usize,
    pub range: RangeDump,
    pub declaration_range: RangeDump,
    pub values: Vec<TimedParamDump>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TimedParamDump {
    pub value: String,
    pub start: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<f32>,
    pub implicit: bool,
    pub range: RangeDump,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NoteDump {
    pub voice: String,
    pub index: f32,
    pub pulse: usize,
    pub column: usize,
    pub range: RangeDump,
}

impl BodyDump {
    pub fn from_source(source: &str) -> Result<Self, Error> {
        let mut validator = Validator::init()?;
        let output = validator.analyze(source);

        Ok(Self::from_output(&output))
    }

    pub fn from_output(output: &FinalOutput) -> Self {
        Self::from_body(&output.body, &output.symbols)
    }

    pub fn from_body(body: &BodyIr, symbols: &SymbolTree) -> Self {
        let mut section_base = 0.0;

        Self {
            sections: body
                .sections
                .iter()
                .enumerate()
                .map(|(index, section)| {
                    if !section.merge {
                        section_base = 0.0;
                    }

                    let base_index = section_base;
                    let mut section_width: f32 = 0.0;

                    let sub_sections = section
                        .items
                        .iter()
                        .enumerate()
                        .map(|(index, sub_section)| {
                            section_width = section_width.max(sub_section_width(sub_section));
                            dump_sub_section(index, sub_section, symbols, base_index)
                        })
                        .collect();

                    section_base += section_width;

                    SectionDump {
                        index,
                        merge: section.merge,
                        base_index,
                        range: symbols.get_scope_range(section.sid).into(),
                        time: field_dump(&section.params.time, symbols, |time| {
                            format!("{}/{}", time.top, time.bottom)
                        }),
                        ending: field_dump(&section.params.ending, symbols, |ending| {
                            ending.to_string()
                        }),
                        repeat: field_dump(&section.params.repeat, symbols, |repeat| {
                            repeat.to_string()
                        }),
                        params: dump_section_params(&section.params, symbols),
                        sub_sections,
                    }
                })
                .collect(),
        }
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

fn dump_section_params(params: &SectionParams, symbols: &SymbolTree) -> Vec<ParamDump> {
    [
        timed_param("tempo", &params.tempo, symbols),
        timed_param("key", &params.key, symbols),
        timed_param("jump", &params.jump, symbols),
        timed_param("mark", &params.mark, symbols),
        timed_param("touches", &params.touches, symbols),
        timed_param("barline", &params.barline, symbols),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn field_dump<T>(
    field: &Field<T>,
    symbols: &SymbolTree,
    label: impl Fn(&T) -> String,
) -> Option<FieldDump> {
    let symbol = field.as_ref()?;
    let range = symbols.get_symbol_range(symbol.sid);
    let declaration_range = symbols.get_scope_range(symbols.get_symbol(symbol.sid).scope);

    Some(FieldDump {
        value: label(&symbol.value),
        range: range.into(),
        declaration_range: declaration_range.into(),
    })
}

fn dump_sub_section(
    index: usize,
    sub_section: &SubSectionIr,
    symbols: &SymbolTree,
    base: f32,
) -> SubSectionDump {
    SubSectionDump {
        index,
        range: symbols.get_scope_range(sub_section.sid).into(),
        params: dump_sub_section_params(&sub_section.params, symbols),
        notes: dump_notes(sub_section, symbols, base),
    }
}

fn sub_section_width(sub_section: &SubSectionIr) -> f32 {
    sub_section
        .views
        .iter()
        .flat_map(|view| {
            view.durations
                .iter()
                .map(|&duration| duration as f32 / view.factor.max(1) as f32)
        })
        .sum()
}

fn dump_sub_section_params(params: &SubSectionParams, symbols: &SymbolTree) -> Vec<ParamDump> {
    [timed_param("dynamics", &params.dynamics, symbols)]
        .into_iter()
        .flatten()
        .collect()
}

fn timed_param<T: Display>(
    key: &str,
    field: &Field<TimedList<T>>,
    symbols: &SymbolTree,
) -> Option<ParamDump> {
    let list = field.as_ref()?;
    let range = symbols.get_symbol_range(list.sid);
    let declaration_range = symbols.get_scope_range(symbols.get_symbol(list.sid).scope);

    Some(ParamDump {
        key: key.to_string(),
        line: range.start_point.row,
        range: range.into(),
        declaration_range: declaration_range.into(),
        values: list
            .value
            .iter()
            .map(|item| TimedParamDump {
                value: item.value.value.to_string(),
                start: item.value.start,
                end: item.value.end,
                implicit: item.value.implicit,
                range: symbols.get_symbol_range(item.sid).into(),
            })
            .collect(),
    })
}

fn dump_notes(sub_section: &SubSectionIr, symbols: &SymbolTree, base: f32) -> Vec<NoteDump> {
    let mut notes = Vec::new();
    let mut pulse_offsets = Vec::with_capacity(sub_section.views.len());
    let mut offset = 0.0;

    for view in &sub_section.views {
        pulse_offsets.push(offset);

        for &duration in &view.durations {
            offset += duration as f32 / view.factor.max(1) as f32;
        }
    }

    for line in &sub_section.solfa {
        for (pulse_id, pulse) in line.pulses.iter().enumerate() {
            let Some(view) = sub_section.views.get(pulse_id) else {
                continue;
            };

            let pulse_range = symbols.get_scope_range(pulse.sid);
            let mut relative_offset = 0.0;

            for (column_id, column) in pulse.columns.iter().enumerate() {
                let range = column
                    .sid
                    .map(|sid| symbols.get_symbol_range(sid))
                    .unwrap_or(pulse_range);

                notes.push(NoteDump {
                    voice: line.voice.to_string(),
                    index: base + pulse_offsets[pulse_id] + relative_offset,
                    pulse: pulse_id,
                    column: column_id,
                    range: range.into(),
                });

                relative_offset += view.durations.get(column_id).copied().unwrap_or(1) as f32
                    / view.factor.max(1) as f32;
            }
        }
    }

    notes
}

#[cfg(test)]
mod tests {
    use super::BodyDump;

    #[test]
    fn test_body_dump() {
        let source = r#"
[$] key={C} | time={4,4} | tempo={100} | voices={S}
[#] verses={1}

---

[$] dynamics={p:0, cresc:1..2} | touches={staccato:2}

[S] |d :r !m :f ||

[1] do re mi fa
"#;

        let dump = BodyDump::from_source(source).expect("failed to dump body");
        let section = &dump.sections[0];
        let sub_section = &section.sub_sections[0];

        assert_eq!(section.params.len(), 1);
        assert_eq!(section.params[0].key, "touches");
        assert_eq!(sub_section.params[0].key, "dynamics");
        assert_eq!(sub_section.params[0].values.len(), 2);
        assert_eq!(sub_section.params[0].values[1].value, "cresc");
        assert_eq!(sub_section.params[0].values[1].end, Some(2.0));
        assert_eq!(sub_section.notes.len(), 4);
        assert_eq!(sub_section.notes[1].index, 1.0);
        assert_eq!(sub_section.notes[1].range.start_line, 8);
    }

    #[test]
    fn test_body_dump_merged_section_indexes() {
        let source = r#"
[$] key={C} | time={4,4} | voices={S}
[#] verses={1}

---

[S] |d :r !m :f ||

<<

[$] key={Gb:0}
[S] |s :l !t :d+1 ||
"#;

        let dump = BodyDump::from_source(source).expect("failed to dump body");
        let merged = &dump.sections[1];

        assert!(merged.merge);
        assert_eq!(merged.base_index, 4.0);
        assert_eq!(merged.sub_sections[0].notes[0].index, 4.0);
        assert_eq!(merged.params[0].key, "key");
        assert_eq!(merged.params[0].values[0].start, 0.0);
    }
}
