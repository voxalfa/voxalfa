pub mod builder;
pub mod lyrics;
pub mod solfa;
pub mod utils;

use self::utils::gcd;
use lyrics::LyricLineIr;
use solfa::SolfaLineIr;

use crate::{
    ast::{
        directives::SectionDirective,
        params::{SectionParams, SubSectionParams},
        solfa::PulseAccent,
        symbols::ScopeId,
    },
    data_types::Voice,
    ir::solfa::{PulseColumn, PulseIr},
    output::event::{EndingEvent, Event, EventKind, get_note_ticks},
};

#[derive(Debug, Default)]
pub struct BodyIr {
    pub sections: Vec<SectionIr>,
}

#[derive(Debug, Default)]
pub struct SectionIr {
    pub sid: ScopeId,
    pub items: Vec<SubSectionIr>,
    pub params: SectionParams,
    pub directives: SectionDirective,
}

impl SectionIr {
    pub fn get_verses(&self, voice: &Voice) -> Option<&[LyricLineIr]> {
        self.items.iter().find_map(|s| {
            s.solfa
                .iter()
                .any(|s| s.voice == *voice)
                .then_some(s.lyrics.as_slice())
        })
    }

    pub fn get_repeat(&self) -> Option<usize> {
        self.params.repeat.as_ref().map(|r| r.value)
    }

    pub fn start_events(&self) -> Vec<Event> {
        let mut result = Vec::new();
        let params = &self.params;

        if let Some(time) = &self.params.time {
            result.push(Event::with(time.value));
        }

        if let Some(ending) = &params.ending {
            result.push(Event::start(EventKind::Ending(EndingEvent {
                id: ending.value as u8,
                is_last: false,
            })));
        }

        result
    }

    pub fn end_events(&self) -> Vec<Event> {
        let mut result = Vec::new();
        let params = &self.params;

        if let Some(ending) = &params.ending {
            result.push(Event::end(EventKind::Ending(EndingEvent {
                id: ending.value as u8,
                is_last: false,
            })));
        }

        result
    }
}

#[derive(Debug, Default)]
pub struct SubSectionIr {
    pub sid: ScopeId,
    pub params: SubSectionParams,
    pub views: Vec<PulseView>,
    pub solfa: Vec<SolfaLineIr>,
    pub lyrics: Vec<LyricLineIr>,
}

impl SubSectionIr {
    pub fn width(&self) -> usize {
        self.views.iter().map(|v| v.durations.len()).sum()
    }

    pub fn get_ticks(&self) -> usize {
        get_note_ticks(self.views.len() as u8, 1)
    }
}

#[derive(Debug, Clone)]
pub struct PulseView {
    pub accent: PulseAccent,
    pub durations: Vec<u8>,
    pub factor: u8,
}

impl PulseView {
    pub fn new(pulse: &PulseIr) -> Self {
        Self {
            accent: pulse.accent,
            durations: pulse.columns.iter().map(|c| c.duration).collect(),
            factor: pulse.factor,
        }
    }

    pub fn add(&mut self, pulse: &PulseIr) {
        let current_factor = self.factor as u16;
        let next_factor = pulse.factor as u16;

        let mut next_durations = Vec::with_capacity(pulse.columns.len());
        let mut end = 0;

        for column in &pulse.columns {
            end += column.duration as u16;
            next_durations.push(end);
        }

        let mut durations = Vec::new();
        let mut position = 0;
        let mut span = 0;

        for &duration in &self.durations {
            position += duration as u16;
            span += duration as u16;

            let intersection = next_durations
                .iter()
                .any(|&boundary| boundary * current_factor == position * next_factor);

            if intersection {
                durations.push(span);
                span = 0;
            }
        }

        if span > 0 {
            durations.push(span);
        }

        let divisor = durations
            .iter()
            .map(|&duration| duration as u8)
            .fold(0, gcd)
            .max(1);

        self.durations = durations
            .iter()
            .map(|&duration| (duration / divisor as u16) as u8)
            .collect();

        self.factor = (self.factor / divisor).max(1);
    }

    pub fn slot_count(&self) -> usize {
        self.durations.len()
    }

    pub fn get_column<'a>(
        &'a self,
        slot: usize,
        pulse: &'a PulseIr,
    ) -> impl Iterator<Item = &'a PulseColumn> + 'a {
        let slot_start = self
            .durations
            .iter()
            .take(slot)
            .map(|&duration| duration)
            .sum::<u8>();

        let slot_duration = self.durations.get(slot).copied();
        let slot_end = slot_start + slot_duration.unwrap_or(0);

        let mut start = 0;

        pulse.columns.iter().filter(move |column| {
            let column_start = start;
            let column_end = start + column.duration;

            start = column_end;

            slot_duration.is_some()
                && column_end * self.factor > slot_start * pulse.factor
                && column_start * self.factor < slot_end * pulse.factor
        })
    }

    pub fn resolve_widths(&self, col_width: usize, col_factor: usize) -> Vec<usize> {
        self.durations
            .iter()
            .map(|&d| (col_width * d as usize * col_factor) / self.factor as usize)
            .collect()
    }
}
