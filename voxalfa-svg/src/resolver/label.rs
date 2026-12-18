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
        Jump::DS(0) => "D.S.".to_string(),
        Jump::DS(index) => format!("D.S. {index}"),
        Jump::DC => "D.C.".to_string(),
        Jump::DSC => "D.S. al Coda".to_string(),
        Jump::DSF => "D.S. al Fine".to_string(),
        Jump::DCC => "D.C. al Coda".to_string(),
        Jump::DCF => "D.C. al Fine".to_string(),
    };

    match repeat {
        Some(count) => format!("{label} x {count}"),
        None => label,
    }
}
