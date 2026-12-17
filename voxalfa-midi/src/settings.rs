use voxalfa_core::ast::directives::MidiDirective;

const DEFAULT_STACCATO: f32 = 0.5;
const DEFAULT_FERMATA: f32 = 0.0;
const DEFAULT_MARCATO: f32 = 20.0;
const DEFAULT_VELOCITIES: [u8; 8] = [16, 32, 48, 64, 80, 96, 112, 127];

#[derive(Debug, Clone, Copy)]
pub struct MidiSettings {
    pub staccato: f32,
    pub fermata: f32,
    pub marcato: f32,
    pub ppp: u8,
    pub pp: u8,
    pub p: u8,
    pub mp: u8,
    pub mf: u8,
    pub f: u8,
    pub ff: u8,
    pub fff: u8,
}

impl Default for MidiSettings {
    fn default() -> Self {
        Self {
            staccato: DEFAULT_STACCATO,
            fermata: DEFAULT_FERMATA,
            marcato: DEFAULT_MARCATO,
            ppp: DEFAULT_VELOCITIES[0],
            pp: DEFAULT_VELOCITIES[1],
            p: DEFAULT_VELOCITIES[2],
            mp: DEFAULT_VELOCITIES[3],
            mf: DEFAULT_VELOCITIES[4],
            f: DEFAULT_VELOCITIES[5],
            ff: DEFAULT_VELOCITIES[6],
            fff: DEFAULT_VELOCITIES[7],
        }
    }
}

impl MidiSettings {
    pub fn from_directive(directive: Option<&MidiDirective>) -> Self {
        let mut settings = Self::default();

        let Some(directive) = directive else {
            return settings;
        };

        if let Some(value) = directive.staccato {
            settings.staccato = value.clamp(0.0, 1.0);
        }

        if let Some(value) = directive.fermata {
            settings.fermata = value;
        }

        if let Some(value) = directive.marcato {
            settings.marcato = value;
        }

        settings.ppp = velocity(directive.ppp, settings.ppp);
        settings.pp = velocity(directive.pp, settings.pp);
        settings.p = velocity(directive.p, settings.p);
        settings.mp = velocity(directive.mp, settings.mp);
        settings.mf = velocity(directive.mf, settings.mf);
        settings.f = velocity(directive.f, settings.f);
        settings.ff = velocity(directive.ff, settings.ff);
        settings.fff = velocity(directive.fff, settings.fff);

        settings
    }
}

fn velocity(value: Option<f32>, default: u8) -> u8 {
    value
        .map(|value| value.round().clamp(0.0, 127.0) as u8)
        .unwrap_or(default)
}
