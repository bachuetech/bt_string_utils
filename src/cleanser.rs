/// Remove Location for remove_char function
pub enum RemoveLocationEnum {
    Begin,
    End,
}

/// Removes the first or last character of a string if it matches the given target character.
///
/// # Arguments
///
/// * `begin` - A boolean indicating whether to remove the first (`true`) or last (`false`) character.
/// * `input` - A `String` to process.
/// * `target` - The character to remove.
///
/// # Returns
///
/// Returns a new `String` with the character removed if it matched.
///
/// # Examples
///
/// ```
/// use bt_string_utils::cleanser::{remove_char, RemoveLocationEnum};
/// let modified = remove_char(RemoveLocationEnum::Begin, &"hello".to_string(), 'h');
/// assert_eq!(modified, "ello");
///
/// let modified = remove_char(RemoveLocationEnum::End, &"world!".to_string(), '!');
/// assert_eq!(modified, "world");
/// ```
///
/// If the character doesn't match, the original string is returned:
///
/// ```
/// use bt_string_utils::cleanser::{remove_char, RemoveLocationEnum};
/// let modified = remove_char(RemoveLocationEnum::Begin, &"rust".to_string(), 'x');
/// assert_eq!(modified, "rust");
/// ```
pub fn remove_char(remove_from: RemoveLocationEnum, input: &String, target: char) -> String {
    match remove_from{
        RemoveLocationEnum::Begin => if input.starts_with(target) {
                                        return input.chars().skip(1).collect();
                                     },
        RemoveLocationEnum::End => if input.ends_with(target) {
                                        return input.chars().take(input.len() - 1).collect();
                                    },
    }
    /*if begin {
        if input.starts_with(target) {
            return input.chars().skip(1).collect();
        }
    } else {
        if input.ends_with(target) {
            return input.chars().take(input.len() - 1).collect();
        }
    }*/
    input.to_string() // Return unchanged if no removal occurs
}

/// The remove_first_n function removes the first n characters from a string slice, 
/// returning a new string slice that starts from the character after the nth character. 
/// This function properly handles Unicode characters by working with character indices rather than byte indices, 
/// ensuring that multi-byte UTF-8 characters are correctly handled.
/// 
/// # Parameters
///    s: &str - A string slice from which characters will be removed
///    n: usize - The number of characters to remove from the beginning of the string
/// 
/// # Returns
///    &str - A string slice containing the original string with the first n characters removed
/// 
/// # Examples
/// ```
/// use bt_string_utils::cleanser::remove_first_n_characters;
/// ```
/// Remove first 3 characters
/// ```
/// use bt_string_utils::cleanser::remove_first_n_characters;
/// let result = remove_first_n_characters("Hello, World!", 3);
/// assert_eq!(result, "lo, World!");  // 'Hel' removed
/// ```
/// Remove more characters than exist
/// ```
/// use bt_string_utils::cleanser::remove_first_n_characters;
/// let result = remove_first_n_characters("Hi", 5);
/// assert_eq!(result, "");  // Empty string returned
/// ```
/// Handle Unicode characters
/// ```
/// use bt_string_utils::cleanser::remove_first_n_characters;
/// let result = remove_first_n_characters("🌟Hello", 1);
/// assert_eq!(result, "Hello");  // The emoji (2 bytes) is properly skipped
/// ```
pub fn remove_first_n_characters(s: &str, n: usize) -> &str {
    let byte_index = s.char_indices().nth(n).map(|(i, _)| i).unwrap_or(s.len());
    &s[byte_index..]
}

/// Removes all `<custom> ... </custom>` sections from the input string,
/// returning a new `String` with the tags and their contents removed.
/// # Parameters
///
/// * `s: &str`  
///   The input string to process.  
///   This may contain zero, one, or multiple `<custom> ... </custom>`
///   tag pairs. The function treats tags literally and does not interpret
///   nested or malformed markup.
/// * `open_tag: &str` The open tag (e.g. <custom>).  `<custom> ... </custom>`
/// 
/// * `close_tag: &str` The close tag (e.g. </custom>). `<custom> ... </custom>`
/// 
/// # Behavior
/// - Every occurrence of `<custom>` starts a removal region.
/// - The function removes everything from `<custom>` up to and including
///   the next `</custom>` tag.
/// - If a `<custom>` tag appears **without** a matching `</custom>`,
///   the function removes the `<custom>` tag and **drops the remainder**
///   of the string.
/// - Text outside of `<custom> ... </custom>` is preserved exactly,
///   including whitespace and UTF‑8 characters.
/// - The first closing tag always ends the removal region.
///
/// # Returns
///
/// A new `String` containing the original text with all `<custom>`
/// sections removed.
///
/// # Performance
///
/// # Examples
///
/// ## Basic removal
/// ```
/// use bt_string_utils::cleanser::remove_tags;
/// let result = remove_tags("Hello <custom>secret</custom> world", "<custom>","</custom>");
/// assert_eq!(result, "Hello  world");
/// ```
///
/// ## Multiple tags
/// ```
/// use bt_string_utils::cleanser::remove_tags;
/// let result = remove_tags("1 <custom>a</custom> 2 <custom>b</custom> 3", "<custom>","</custom>");
/// assert_eq!(result, "1  2  3");
/// ```
///
/// ## Missing closing tag
/// ```
/// use bt_string_utils::cleanser::remove_tags;
/// let result = remove_tags("before <custom>unfinished", "<custom>","</custom>");
/// assert_eq!(result, "before ");
/// ```
///
/// ## UTF‑8 characters preserved
/// ```
/// use bt_string_utils::cleanser::remove_tags;
/// let result = remove_tags("héllo <custom>x</custom> wørld 🌍", "<custom>","</custom>");
/// assert_eq!(result, "héllo  wørld 🌍");
/// ```
///
/// ## No tags present
/// ```
/// use bt_string_utils::cleanser::remove_tags;
/// let result = remove_tags("nothing to remove", "<custom>","</custom>");
/// assert_eq!(result, "nothing to remove");
/// ```
pub fn remove_tags(text: &str, open_tag: &str, close_tag: &str) -> String {
    //const OPEN: &str = "<custom>";
    //const CLOSE: &str = "</custom>";

    let mut out = String::with_capacity(text.len());
    let text_bytes = text.as_bytes();
    let mut i = 0;

    while i < text_bytes.len() {
        // Check for opening tag
        if text_bytes[i..].starts_with(open_tag.as_bytes()) {
            // Found an opening tag
            i += open_tag.len();

            // We are inside a removal region; support nesting
            let mut depth = 1;
            while i < text_bytes.len() && depth > 0 {
                if text_bytes[i..].starts_with(open_tag.as_bytes()) {
                    depth += 1;
                    i += open_tag.len();
                } else if text_bytes[i..].starts_with(close_tag.as_bytes()) {
                    depth -= 1;
                    i += close_tag.len();
                } else {
                    // Just advance by one byte inside the removed region
                    i += 1;
                }
            }

            // If depth > 0 here, there was no matching closing tag:
            // we just drop the remainder.
            if depth > 0 {
                break;
            }

        } else {
            // Copy one UTF‑8 character safely
            let ch = text[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }

    }
    out
}

/// Replaces all Unicode whitespace characters in the given string slice
/// with the specified replacement character.
///
/// This function treats any character for which `char::is_whitespace()`
/// returns `true` as whitespace. That includes spaces, tabs, newlines,
/// and a variety of Unicode whitespace characters.
///
/// # Arguments
///
/// * `input` - The string slice to process.
/// * `replacement` - The character that will replace each whitespace character.
///
/// # Returns
///
/// A new `String` where every whitespace character has been replaced
/// by the provided `replacement` character.
///
/// # Examples
///
/// ```
/// use bt_string_utils::cleanser::replace_whitespace;
/// let result = replace_whitespace("Hello   world\nRust!", '_');
/// assert_eq!(result, "Hello___world_Rust!");
/// ```
pub fn replace_whitespace(input: &str, replacement: char) -> String {
    input
        .chars()
        .map(|c| if c.is_whitespace() { replacement } else { c })
        .collect()
}

///Removed any no visible UTF-8 character from string
pub fn remove_whitespace(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    out.extend(input.chars().filter(|c| { 
        if c.is_whitespace() || c.is_control() {return false}

        let u = *c as u32;
        // Remove zero-width characters
        if matches!(u,
            0x200B | // zero-width space
            0x200C | // zero-width non-joiner
            0x200D | // zero-width joiner
            0xFEFF   // zero-width no-break space (BOM)
        ) { return false }

        // Remove soft hyphen
        if u == 0x00AD { return false;  }

        // Remove Private Use Area characters
        if (0xE000..=0xF8FF).contains(&u)
            || (0xF0000..=0xFFFFD).contains(&u)
            || (0x100000..=0x10FFFD).contains(&u)
        { return false;  }

        true
    })); 
    out
}

/// Normalize a string by removing all non-alphanumeric characters and converting to lowercase.
/// Preserves Unicode letters and digits, such as ö, é, and 中
///
/// This function performs the following transformations:
/// 1. Removes all whitespace characters (spaces, tabs, newlines)
/// 2. Filters out all non-alphanumeric characters
///     - Punctuation: .,!?;:'"-()
///     - Symbols: ©, ™, €, +, =, emojis
///     - Invisible characters: zero-width spaces and other non-alphanumeric Unicode characters
/// 3. Converts all remaining characters to lowercase
///
/// # Arguments
/// * `input` - The string to normalize
///
/// # Returns
/// A new String containing only lowercase alphanumeric characters
///
/// # Examples
/// ```
/// use bt_string_utils::cleanser::normalize;
///
/// assert_eq!(normalize("Hello, World!"), "helloworld");
/// assert_eq!(normalize("  123  456  "), "123456");
/// assert_eq!(normalize("MiXeD CaSe"), "mixedcase");
/// assert_eq!(normalize(""), "");
/// ```
pub fn normalize(input: &str) -> String {
    remove_whitespace(input)
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

// ... existing code ...

/// Collapses runs of consecutive whitespace characters into a single space.
///
/// This function iterates over the input characters and appends only one space
/// whenever it encounters one or more consecutive whitespace characters.
/// Leading and trailing whitespace is trimmed.
///
/// # Arguments
///
/// * `input` - The string to process.
///
/// # Returns
///
/// A new `String` with consecutive whitespace collapsed into single spaces and
/// no leading/trailing whitespace.
///
/// # Examples
///
/// ```
/// use bt_string_utils::cleanser::remove_repetitive_whitespaces;
/// assert_eq!(remove_repetitive_whitespaces("  hello    world  "), "hello world");
/// assert_eq!(remove_repetitive_whitespaces("a\t\tb\n\nc"), "a b c");
/// ```
pub fn remove_repetitive_whitespaces(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut in_whitespace = false;

    for c in input.chars() {
        if c.is_whitespace() {
            in_whitespace = true;
        } else {
            if in_whitespace && !result.is_empty() {
                result.push(' ');
            }
            result.push(c);
            in_whitespace = false;
        }
    }

    result
}

// ... existing code ...

/// Cleans a string by removing redundant whitespace.
///
/// This function processes the input line by line. For each line, it removes
/// whitespace via [`remove_whitespace`], then reconstructs the string by
/// joining the cleaned lines with newline characters. Empty lines (after
/// cleaning) are skipped entirely.
///
/// # Arguments
///
/// * `input` - The input string to be cleaned.
///
/// # Returns
///
/// A new `String` containing the cleaned lines joined by `\n`. If all lines
/// are empty after cleaning, the returned string will be empty.
///
/// # Examples
///
/// ```
/// use bt_string_utils::cleanser::clean_string;
/// let result = clean_string("  hello  \n\n  world  ");
/// assert_eq!(result, "hello\nworld");
/// ```
///
/// # Notes
///
/// - The output does not contain a trailing newline.
/// - Input line endings (`\n` or `\r\n`) are normalized to `\n` in the output,
///   since the reconstruction always joins with `'\n'`.
pub fn clean_string(input: &str) -> String {
    let mut new_str = String::with_capacity(input.len());
    let lines = input.lines();
    for line in lines {
        let c = remove_repetitive_whitespaces(replace_whitespace(line, ' ').trim());
        if ! c.is_empty() {
            if ! new_str.is_empty() {
                new_str.push('\n');
            }
            new_str.push_str(&c);
        }
    }

    new_str
}

//************** */
//Unit Test      */
//************** */

#[cfg(test)]
mod cleanser_tests_by_line {
    use super::*;

    #[test]
    fn removes_leading_and_trailing_whitespace_per_line() {
        assert_eq!(clean_string("  hello  \n  world  "), "hello\nworld");
    }

    #[test]
    fn skips_empty_lines() {
        assert_eq!(clean_string("hello\n\n\nworld"), "hello\nworld");
    }

    #[test]
    fn skips_whitespace_only_lines() {
        assert_eq!(clean_string("hello\n   \n\t\nworld"), "hello\nworld");
    }

    #[test]
    fn returns_empty_string_for_empty_input() {
        assert_eq!(clean_string(""), "");
    }

    #[test]
    fn returns_empty_string_when_only_whitespace() {
        assert_eq!(clean_string("   \n\t\n  "), "");
    }

    #[test]
    fn no_trailing_newline() {
        let result = clean_string("hello\nworld\n");
        assert!(!result.ends_with('\n'));
        assert_eq!(result, "hello\nworld");
    }

    #[test]
    fn normalizes_crlf_line_endings() {
        // `lines()` strips `\r`, and we rejoin with `\n`.
        assert_eq!(clean_string("hello\r\nworld"), "hello\nworld");
    }

    #[test]
    fn collapses_internal_whitespace_within_lines() {
        // Depends on `remove_whitespace`; adjust expectations to match its behavior.
        let result = clean_string("hello    world");
        assert_eq!(result, "hello world"); // adjust if `remove_whitespace` differs
    }

    #[test]
    fn single_line_no_whitespace_is_unchanged() {
        assert_eq!(clean_string("hello"), "hello");
    }

    #[test]
    fn preserves_line_order() {
        assert_eq!(
            clean_string("  first  \n  second  \n  third  "),
            "first\nsecond\nthird"
        );
    }

    #[test]
    fn handles_mixed_empty_and_content_lines() {
        assert_eq!(
            clean_string("\n  a  \n\n  b  \n\n  c  \n"),
            "a\nb\nc"
        );
    }
    
}

#[cfg(test)]
mod cleanser_tests {
    use super::*;


    #[test]
    fn collapses_multiple_spaces() {
        assert_eq!(remove_repetitive_whitespaces("hello    world"), "hello world");
    }

    #[test]
    fn collapses_mixed_whitespace() {
        assert_eq!(remove_repetitive_whitespaces("a\t\tb\n\nc\r\rd"), "a b c d");
    }

    #[test]
    fn trims_leading_whitespace() {
        assert_eq!(remove_repetitive_whitespaces("   hello"), "hello");
    }

    #[test]
    fn trims_trailing_whitespace() {
        assert_eq!(remove_repetitive_whitespaces("hello   "), "hello");
    }

    #[test]
    fn trims_leading_and_trailing_whitespace() {
        assert_eq!(remove_repetitive_whitespaces("  hello  world  "), "hello world");
    }

    #[test]
    fn returns_empty_string_for_empty_input() {
        assert_eq!(remove_repetitive_whitespaces(""), "");
    }

    #[test]
    fn returns_empty_string_for_whitespace_only() {
        assert_eq!(remove_repetitive_whitespaces("   \t\n  "), "");
    }

    #[test]
    fn single_word_is_unchanged() {
        assert_eq!(remove_repetitive_whitespaces("hello"), "hello");
    }

    #[test]
    fn preserves_single_spaces() {
        assert_eq!(remove_repetitive_whitespaces("hello world"), "hello world");
    }

    #[test]
    fn handles_leading_trailing_and_internal_whitespace() {
        assert_eq!(
            remove_repetitive_whitespaces("   a   b   c   "),
            "a b c"
        );
    }


    #[test]
    fn test_lowercase() {
        assert_eq!(normalize("HELLO World"), "helloworld");
    }

    #[test]
    fn test_removes_punctuation() {
        assert_eq!(normalize("Hello, World! How's it going?"), "helloworldhowsitgoing");
    }

    #[test]
    fn test_removes_symbols() {
        assert_eq!(normalize("Rust™ + C++ = ❤️"), "rustc");
    }

    #[test]
    fn test_removes_whitespace() {
        assert_eq!(normalize(" hello \t world\n rust "), "helloworldrust");
    }

    #[test]
    fn test_removes_invisible_characters() {
        // Includes zero-width space (U+200B) and zero-width joiner (U+200D).
        assert_eq!(normalize("he\u{200B}llo\u{200D}world"), "helloworld");
    }

    #[test]
    fn test_removes_private_characters() {
        assert_eq!(normalize("he\u{E92F}llo\u{E92F}world"), "helloworld");
    }    

    #[test]
    fn test_preserves_unicode_letters() {
        assert_eq!(normalize("HÉLLO WÖRLD"), "héllowörld");
        assert_eq!(normalize("ПрИвЕт Мир"), "приветмир");
        assert_eq!(normalize("你好 世界"), "你好世界");
    }

    #[test]
    fn test_preserves_digits() {
        assert_eq!(normalize("Rust 2026! Version 1.2.3"), "rust2026version123");
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(normalize(""), "");
    }

    #[test]
    fn test_only_punctuation_symbols_and_whitespace() {
        assert_eq!(normalize("!@#$%^&*() \t\n🚀™"), "");
    }

    #[test]
    fn test_mixed_content() {
        assert_eq!(
            normalize("  RüSt-lang_123! \u{200B}"),
            "rüstlang123"
        );
    }
}