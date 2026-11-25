//! 字符级归一与后推：全半角、小写、空白折叠、符号白名单、长度限制。
const KEEP: [char; 7] = ['+', '#', '.', '_', '-', '/', '&'];
pub fn normalize(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut space = false;
    for character in input.chars() {
        let character = fold(character).to_lowercase().next().unwrap_or(character);
        if character.is_whitespace() {
            if !space && !output.is_empty() {
                output.push(' ');
            }
            space = true;
            continue;
        }
        space = false;
        if character.is_ascii() && !character.is_ascii_alphanumeric() && !KEEP.contains(&character)
        {
            continue;
        }
        output.push(character);
    }
    output.trim().to_owned()
}
fn fold(character: char) -> char {
    match character {
        '\u{3000}' => ' ',
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(character as u32 - 0xFEE0).unwrap_or(character),
        _ => character,
    }
}
pub fn truncate_chars(input: &str, max_chars: usize) -> &str {
    if let Some((index, _)) = input.char_indices().nth(max_chars) {
        input.split_at(index).0
    } else {
        input
    }
}
