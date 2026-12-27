//! Switches keyboard layouts.

use no_core::{Command, Context, RuleDef};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("switch_lang", 1000, true, true, matches, corrections);

const QWERTY: &str = "qwertyuiop[]asdfghjkl;'zxcvbnm,./QWERTYUIOP{}ASDFGHJKL:\"ZXCVBNM<>?";
// Normalizing the Persian combining marks would reorder keyboard positions.
#[allow(clippy::unicode_not_nfc)]
const LAYOUTS: &[&str] = &[
    "йцукенгшщзхъфывапролджэячсмитьбю.ЙЦУКЕНГШЩЗХЪФЫВАПРОЛДЖЭЯЧСМИТЬБЮ,",
    "йцукенгшщзхїфівапролджєячсмитьбю.ЙЦУКЕНГШЩЗХЇФІВАПРОЛДЖЄЯЧСМИТЬБЮ,",
    "ضصثقفغعهخحجچشسیبلاتنمکگظطزرذدپو./ًٌٍَُِّْ][}{ؤئيإأآة»«:؛كٓژٰ‌ٔء><؟",
    "/'קראטוןםפ][שדגכעיחלךף,זסבהנמצתץ.QWERTYUIOP{}ASDFGHJKL:\"ZXCVBNM<>?",
    ";ςερτυθιοπ[]ασδφγηξκλ΄ζχψωβνμ,./:΅ΕΡΤΥΘΙΟΠ{}ΑΣΔΦΓΗΞΚΛ¨\"ΖΧΨΩΒΝΜ<>?",
    "ㅂㅈㄷㄱㅅㅛㅕㅑㅐㅔ[]ㅁㄴㅇㄹㅎㅗㅓㅏㅣ;'ㅋㅌㅊㅍㅠㅜㅡ,./ㅃㅉㄸㄲㅆㅛㅕㅑㅒㅖ{}ㅁㄴㅇㄹㅎㅗㅓㅏㅣ:\"ㅋㅌㅊㅍㅠㅜㅡ<>?",
];
const GREEK_KEYS: &str = "qwertyuiop[]asdfghjkl'zxcvbnm,./QWERTYUIOP{}ASDFGHJKL:\"ZXCVBNM<>?";

fn is_korean(ch: char) -> bool {
    matches!(ch, 'ㄱ'..='ㅎ' | 'ㅏ'..='ㅣ' | '가'..='힣')
}

fn decompose_korean(script: &str) -> String {
    const HEAD: &str = "ㄱㄲㄴㄷㄸㄹㅁㅂㅃㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎ";
    const BODY: &str = "ㅏㅐㅑㅒㅓㅔㅕㅖㅗㅘㅙㅚㅛㅜㅝㅞㅟㅠㅡㅢㅣ";
    const TAIL: &str = " ㄱㄲㄳㄴㄵㄶㄷㄹㄺㄻㄼㄽㄾㄿㅀㅁㅂㅄㅅㅆㅇㅈㅊㅋㅌㅍㅎ";
    const COMPOUND: &str = "ㅘㅙㅚㅝㅞㅟㅢㄳㄵㄶㄺㄻㄼㄽㄾㅀㅄ";
    const KEYS: &[&str] = &[
        "ㅗㅏ", "ㅗㅐ", "ㅗㅣ", "ㅜㅓ", "ㅜㅔ", "ㅜㅣ", "ㅡㅣ", "ㄱㅅ", "ㄴㅈ", "ㄴㅎ", "ㄹㄱ",
        "ㄹㅁ", "ㄹㅂ", "ㄹㅅ", "ㄹㅌ", "ㄹㅎ", "ㅂㅅ",
    ];

    let mut decomposed = String::new();
    let mut push_key = |ch| match COMPOUND.chars().position(|compound| compound == ch) {
        Some(index) => decomposed.push_str(KEYS[index]),
        None => decomposed.push(ch),
    };
    for ch in script.chars() {
        if ('가'..='힣').contains(&ch) {
            // Hangul syllables are ordered by initial, vowel, then final jamo.
            let index = ch as usize - '가' as usize;
            push_key(HEAD.chars().nth(index / 588).unwrap());
            push_key(BODY.chars().nth(index / 28 % 21).unwrap());
            if index % 28 != 0 {
                push_key(TAIL.chars().nth(index % 28).unwrap());
            }
        } else {
            push_key(ch);
        }
    }
    decomposed
}

fn switched(script: &str) -> Option<String> {
    let (index, layout) = LAYOUTS.iter().enumerate().find(|(_, layout)| {
        script
            .chars()
            .all(|ch| matches!(ch, ' ' | '-' | '_') || layout.contains(ch))
    })?;
    let target = if index == 4 { GREEK_KEYS } else { QWERTY };
    let corrected: String = script
        .chars()
        .map(|ch| {
            layout
                .chars()
                .position(|key| key == ch)
                .and_then(|position| target.chars().nth(position))
                .unwrap_or(ch)
        })
        .collect();
    (corrected != script).then_some(corrected)
}

fn matches(command: &Command, context: &Context) -> bool {
    command
        .output
        .as_deref()
        .is_some_and(|output| output.contains("not found"))
        && corrections(command, context)
            .first()
            .is_some_and(|script| !matches!(script.as_str(), "no" | "fuck"))
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    let script = if command.script.chars().any(is_korean) {
        decompose_korean(&command.script)
    } else {
        command.script.clone()
    };
    switched(&script).into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::corrections;
    use crate::test_support::{command, with_context};

    #[test]
    fn converts_composed_hangul() {
        with_context(|context| {
            assert_eq!(corrections(&command("녀애 ㅣㄴ", ""), context), ["sudo ls"]);
        });
    }
}
