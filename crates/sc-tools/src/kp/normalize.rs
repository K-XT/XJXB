use crate::kp::rules::KEEP_SYMBOLS;

pub(crate) fn normalize(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut previous_space = false;
    for character in input.chars() {
        let character = fold_fullwidth(character)
            .to_lowercase()
            .next()
            .unwrap_or(character);
        if character.is_whitespace() {
            if !previous_space && !output.is_empty() {
                output.push(' ');
            }
            previous_space = true;
            continue;
        }
        previous_space = false;
        if character.is_ascii()
            && !character.is_ascii_alphanumeric()
            && !KEEP_SYMBOLS.contains(&character)
        {
            continue;
        }
        output.push(character);
    }
    output.trim().to_owned()
}

fn fold_fullwidth(character: char) -> char {
    match character {
        '\u{3000}' => ' ',
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(character as u32 - 0xFEE0).unwrap_or(character),
        _ => character,
    }
}

pub(crate) fn truncate_chars(input: &str, max_chars: usize) -> &str {
    if let Some((index, _)) = input.char_indices().nth(max_chars) {
        input.split_at(index).0
    } else {
        input
    }
}

pub(crate) fn clamp_detail(input: &str) -> Option<String> {
    let mut output = truncate_chars(input, 32).to_owned();
    if output.chars().count() < input.chars().count() {
        output.push('…');
    }
    Some(output)
}
