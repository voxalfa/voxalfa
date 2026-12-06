use voxalfa_core::data_types::{Jump, Key, KeyAccidental};

pub fn key_label(key: Key) -> String {
    let mut text = key.to_string();

    match key.accidental {
        KeyAccidental::Neutral => {}
        KeyAccidental::Flat => {
            text.pop();
            text.push('♭');
        }
        KeyAccidental::Sharp => {
            text.pop();
            text.push('♯');
        }
    }

    text
}

pub fn jump_label(jump: Jump, repeat: Option<usize>) -> String {
    let label = match jump {
        Jump::DS => "D.S.",
        Jump::DC => "D.C.",
        Jump::DSC => "D.S. al Coda",
        Jump::DSF => "D.S. al Fine",
        Jump::DCC => "D.C. al Coda",
        Jump::DCF => "D.C. al Fine",
    };

    match repeat {
        Some(count) => format!("{label} x {count}"),
        None => label.to_string(),
    }
}
