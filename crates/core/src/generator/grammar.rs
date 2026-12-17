//! Grammar utilities: articles, capitalization, agreement, and clause
//! joining. Pure functions over plain strings so they are trivially
//! testable and usable without the vocabulary database.

/// The vowel set used for article selection. Words beginning with `u`
/// pronounced "yu" (universe, union) or silent `h` are handled by the
/// exceptions table below.
const VOWELS: [char; 5] = ['a', 'e', 'i', 'o', 'u'];

/// Words that begin with a vowel letter but take "a", or a consonant
/// letter but take "an".
///
/// The first matching prefix wins, so more specific prefixes come first.
const ARTICLE_EXCEPTIONS: &[(&str, &str)] = &[
    // "un" + i-/im-/id- words pronounced "un-" (before the general "uni").
    ("unin", "an"), // unintended, uninhabited
    ("unim", "an"), // unimaginable, unimportant
    ("unid", "an"), // unidentified
    // Vowel letter, but a "y" or "w" sound.
    ("uni", "a"), // universe, union, unity
    ("use", "a"), // useless, used, user
    ("usu", "a"), // usual, usurp
    ("uti", "a"), // utility
    ("uto", "a"), // utopia
    ("ute", "a"), // utensil, uterus
    ("ubi", "a"), // ubiquitous
    ("eu", "a"),  // eulogy, euphoria
    ("one", "a"), // one-eyed
    ("once", "a"),
    // Silent h.
    ("hour", "an"),
    ("heir", "an"),
    ("honest", "an"),
    ("honor", "an"),
    ("honour", "an"),
];

/// Chooses the indefinite article for a word: "a" or "an".
pub fn indefinite_article(word: &str) -> &'static str {
    let lower = word.trim().to_lowercase();
    for (prefix, article) in ARTICLE_EXCEPTIONS {
        if lower.starts_with(prefix) {
            return article;
        }
    }
    if lower.starts_with(VOWELS) { "an" } else { "a" }
}

/// Uppercases the first character of a string, leaving the rest intact.
pub fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// The correct form of "to be" for a grammatical person.
pub fn form_of_be(person: crate::vocabulary::categories::Person) -> &'static str {
    use crate::vocabulary::categories::Person;
    match person {
        Person::First => "am",
        Person::Second => "are",
        Person::Third => "is",
    }
}

/// Attaches a third-person-singular `-s` to an English verb, with a small
/// table for irregular and sibilant forms.
pub fn third_person_singular(verb: &str) -> String {
    let lower = verb.trim().to_lowercase();
    match lower.as_str() {
        "be" => return "is".into(),
        "have" => return "has".into(),
        "do" => return "does".into(),
        "go" => return "goes".into(),
        "acknowledge" => return "acknowledges".into(),
        _ => {}
    }

    if lower.ends_with("sh")
        || lower.ends_with("ch")
        || lower.ends_with("ss")
        || lower.ends_with("x")
    {
        format!("{verb}es")
    } else if lower.ends_with('y')
        && !lower.ends_with("ay")
        && !lower.ends_with("ey")
        && !lower.ends_with("oy")
    {
        format!("{}ies", &verb[..verb.len() - 1])
    } else {
        format!("{verb}s")
    }
}

/// Joins clause fragments into one sentence: fragments are trimmed,
/// joined with single spaces (commas are carried inside fragments),
/// interior doubled spaces are collapsed, the result is capitalized,
/// and a terminal period is ensured.
pub fn assemble_sentence(fragments: &[String]) -> String {
    let joined: String = fragments
        .iter()
        .map(|fragment| fragment.trim())
        .filter(|fragment| !fragment.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");

    let joined = capitalize(&joined);
    if joined.ends_with(['.', '!', '?']) {
        joined
    } else {
        format!("{joined}.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn articles_follow_vowel_sounds() {
        assert_eq!(indefinite_article("abyss"), "an");
        assert_eq!(indefinite_article("witness"), "a");
        assert_eq!(indefinite_article("Abyss"), "an");
        assert_eq!(indefinite_article("universe"), "a");
        assert_eq!(indefinite_article("unavoidable decree"), "an");
        assert_eq!(indefinite_article("unimaginable"), "an");
        assert_eq!(indefinite_article("uninhabited"), "an");
        assert_eq!(indefinite_article("unicorn"), "a");
        assert_eq!(indefinite_article("utmost"), "an");
        assert_eq!(indefinite_article("urn"), "an");
        assert_eq!(indefinite_article("euphoria"), "a");
        assert_eq!(indefinite_article("honest"), "an");
        assert_eq!(indefinite_article("hour"), "an");
    }

    #[test]
    fn capitalize_only_touches_the_first_letter() {
        assert_eq!(capitalize("the abyss"), "The abyss");
        assert_eq!(capitalize("already Capitalized"), "Already Capitalized");
        assert_eq!(capitalize(""), "");
    }

    #[test]
    fn third_person_forms_are_correct() {
        assert_eq!(third_person_singular("acknowledge"), "acknowledges");
        assert_eq!(third_person_singular("bend"), "bends");
        assert_eq!(third_person_singular("vanish"), "vanishes");
        assert_eq!(third_person_singular("carry"), "carries");
        assert_eq!(third_person_singular("have"), "has");
        assert_eq!(third_person_singular("be"), "is");
    }

    #[test]
    fn assembly_trims_joins_capitalizes_and_punctuates() {
        let sentence = assemble_sentence(&[
            "  beneath ".into(),
            "the indifferent heavens,  ".into(),
            "I remain  a transient creature".into(),
        ]);
        assert_eq!(
            sentence,
            "Beneath the indifferent heavens, I remain a transient creature."
        );

        let punctuated = assemble_sentence(&["this ends with a period.".into()]);
        assert_eq!(punctuated, "This ends with a period.");
    }
}
