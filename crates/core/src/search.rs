//! Ranking for Start and Alt+Tab: accent-blind, forgiving, and fast enough to run on every key.

pub fn fold(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    match c.to_lowercase().next().unwrap_or(c) {
        'ą' | 'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ă' | 'ả' | 'ạ' => 'a',
        'ằ' | 'ẳ' | 'ẵ' | 'ắ' | 'ặ' | 'ầ' | 'ẩ' | 'ẫ' | 'ấ' | 'ậ' => 'a',
        'ć' | 'ç' | 'č' => 'c',
        'ď' | 'đ' => 'd',
        'ę' | 'é' | 'è' | 'ê' | 'ë' | 'ě' | 'ẻ' | 'ẽ' | 'ẹ' | 'ề' | 'ể' | 'ễ' | 'ế' | 'ệ' => 'e',
        'ğ' => 'g',
        'í' | 'ì' | 'î' | 'ï' | 'ı' | 'ỉ' | 'ĩ' | 'ị' => 'i',
        'ł' | 'ľ' | 'ĺ' => 'l',
        'ń' | 'ñ' | 'ň' => 'n',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ő' | 'ỏ' | 'ọ' => 'o',
        'ồ' | 'ổ' | 'ỗ' | 'ố' | 'ộ' | 'ơ' | 'ờ' | 'ở' | 'ỡ' | 'ớ' | 'ợ' => 'o',
        'ř' | 'ŕ' => 'r',
        'ś' | 'š' | 'ß' | 'ș' | 'ş' => 's',
        'ť' | 'ț' | 'ţ' => 't',
        'ú' | 'ù' | 'û' | 'ü' | 'ů' | 'ű' | 'ủ' | 'ũ' | 'ụ' => 'u',
        'ư' | 'ừ' | 'ử' | 'ữ' | 'ứ' | 'ự' => 'u',
        'ź' | 'ż' | 'ž' => 'z',
        'ý' | 'ÿ' | 'ỳ' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
        'ё' => 'е',
        c => c,
    }
}

/// Letters that stand for two are written out: `Straße` has the ones of `Strasse`.
fn both(c: char) -> Option<[char; 2]> {
    Some(match c {
        'ß' | 'ẞ' => ['s', 's'],
        'æ' => ['a', 'e'],
        'Æ' => ['A', 'e'],
        'œ' => ['o', 'e'],
        'Œ' => ['O', 'e'],
        _ => return None,
    })
}
/// Some keyboards write an accent behind its letter, as a character of its own.
fn accent(c: &char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}')
}
fn letters(text: &str) -> Vec<char> {
    let mut out = Vec::with_capacity(text.len());
    for c in text.chars().filter(|c| !accent(c)) {
        match both(c) {
            Some(two) => out.extend(two),
            None => out.push(c),
        }
    }
    out
}
/// A text the way it is compared: small letters without accents.
pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().filter(|c| !accent(c)) {
        match both(c) {
            _ if c.is_ascii() => out.push(c.to_ascii_lowercase()),
            Some(two) => out.extend(two.map(fold)),
            None => out.push(fold(c)),
        }
    }
    out
}

/// The same keys on the other layout, English for Russian and Russian for English: `вшысщкв` is `discord`.
pub fn other_layout(query: &str) -> Option<String> {
    const EN: &str = "`qwertyuiop[]asdfghjkl;',.zxcvbnm~QWERTYUIOP{}ASDFGHJKL:\"<>ZXCVBNM";
    const RU: &str = "ёйцукенгшщзхъфывапролджэбюячсмитьЁЙЦУКЕНГШЩЗХЪФЫВАПРОЛДЖЭБЮЯЧСМИТЬ";
    let mut typed = query.chars().filter(|c| c.is_alphabetic());
    let latin = typed.next()?.is_ascii();
    // Leave paths, addresses and dotted names alone without interpreting them as links.
    let dotted = query.split_once('.').is_some_and(|(a, b)| !a.is_empty() && !b.is_empty());
    if typed.next().is_none() || query.contains(['/', '\\', '@', ':']) || dotted {
        return None;
    }
    let (from, to) = if latin { (EN, RU) } else { (RU, EN) };
    let same = |c: char| c.is_whitespace() || c.is_ascii_digit() || "-_!%*()=+".contains(c);
    query.chars().map(|c| if same(c) { Some(c) } else { from.chars().zip(to.chars()).find(|x| x.0 == c).map(|x| x.1) }).collect()
}

/// Higher is better; `None` when `query` does not match. Every query word must match somewhere, each may have one slip.
pub fn score(query: &str, name: &str) -> Option<i32> {
    rank(query, name, true)
}
/// The same without slips: for what must not happen by mistake, and for long texts, where something always looks alike.
pub fn score_exact(query: &str, name: &str) -> Option<i32> {
    rank(query, name, false)
}
fn rank(query: &str, name: &str, slips: bool) -> Option<i32> {
    let name = letters(name);
    let low: Vec<char> = name.iter().map(|&c| fold(c)).collect();
    let start = |i: usize| i == 0 || !low[i - 1].is_alphanumeric() || (name[i].is_uppercase() && name[i - 1].is_lowercase()) || (low[i].is_ascii_digit() && !low[i - 1].is_ascii_digit());
    let mut total = 0;
    let mut any = false;
    for word in query.split_whitespace() {
        let q: Vec<char> = plain(word).chars().collect();
        if q.is_empty() {
            continue;
        }
        any = true;
        total += word_score(&q, &low, &start).or_else(|| (slips && slipped(&q, &low, &start)).then_some(80))?;
    }
    any.then_some(total - (low.len() as i32) / 4)
}

/// Whether each word of `query` is somewhere in one of the texts.
pub fn mentions(query: &str, texts: &[&str]) -> bool {
    let low = |s: &str| s.chars().map(fold).collect::<String>();
    let texts: Vec<String> = texts.iter().map(|t| low(t)).collect();
    query.split_whitespace().all(|w| texts.iter().any(|t| t.contains(&low(w))))
}

fn word_score(q: &[char], low: &[char], start: &dyn Fn(usize) -> bool) -> Option<i32> {
    let n = q.len();
    if n > low.len() {
        return None;
    }
    let mut best: Option<i32> = None;
    for i in 0..=low.len() - n {
        if low[i..i + n] == *q {
            let s = if i == 0 && n == low.len() {
                1000
            } else if i == 0 {
                800
            } else if start(i) {
                600
            } else {
                300 - i.min(40) as i32
            };
            best = best.max(Some(s + n as i32 * 4));
        }
    }
    if best.is_some() {
        return best;
    }
    // Initials: "vsc" finds Visual Studio Code.
    let initials: Vec<char> = (0..low.len()).filter(|&i| low[i].is_alphanumeric() && start(i)).map(|i| low[i]).collect();
    if n >= 2 && initials.starts_with(q) {
        return Some(500 + n as i32 * 4);
    }
    // Letters in order, starting at a word, without big holes.
    if n < 3 {
        return None;
    }
    (0..low.len())
        .filter(|&i| low[i] == q[0] && start(i))
        .filter_map(|s| {
            let (mut at, mut gaps) = (s, 0i32);
            for &c in &q[1..] {
                let next = low[at + 1..].iter().position(|&x| x == c)?;
                gaps += next as i32;
                at += next + 1;
            }
            (gaps <= n as i32).then_some(200 - gaps * 15)
        })
        .max()
}

/// The first letter has to be right, and short words are taken at their word: that keeps the noise out. What is found
/// like this comes after everything that was typed right.
fn slipped(q: &[char], low: &[char], start: &dyn Fn(usize) -> bool) -> bool {
    q.len() >= 4 && (0..low.len()).any(|i| low[i] == q[0] && start(i) && slip(&q[1..], &low[i + 1..], true))
}
/// Whether `q` begins `name` but for one slip, if there is one to `spare`: a wrong letter, one too many,
/// one left out, or two the wrong way round.
fn slip(q: &[char], name: &[char], spare: bool) -> bool {
    match (q, name) {
        ([], _) => true,
        ([_], []) => spare,
        (_, []) => false,
        ([a, q @ ..], [b, name @ ..]) if a == b => slip(q, name, spare),
        _ if !spare => false,
        _ => {
            slip(&q[1..], &name[1..], false)
                || slip(&q[1..], name, false)
                || slip(q, &name[1..], false)
                || (q.len() > 1 && name.len() > 1 && q[0] == name[1] && q[1] == name[0] && slip(&q[2..], &name[2..], false))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn best<'a>(q: &str, names: &[&'a str]) -> Option<&'a str> {
        names.iter().filter_map(|n| score(q, n).map(|s| (s, *n))).max_by_key(|x| x.0).map(|x| x.1)
    }
    #[test]
    fn settings_are_found_by_any_of_their_texts() {
        let row = ["Automatyczne ukrywanie", "Hide by itself", "Dotknij krawędzi"];
        assert!(["ukryw", "HIDE", "krawedzi hide", " "].iter().all(|q| mentions(q, &row)));
        assert!(!mentions("hide clock", &row));
    }
    #[test]
    fn ranks() {
        let apps = ["Visual Studio Code", "Discord", "Disk Cleanup", "Microsoft Edge", "Settings", "Źródło", "Paint 3D", "Notepad++", "Steam"];
        assert_eq!(best("disc", &apps), Some("Discord"));
        assert_eq!(best("vsc", &apps), Some("Visual Studio Code"));
        assert_eq!(best("code", &apps), Some("Visual Studio Code"));
        assert_eq!(best("zrodlo", &apps), Some("Źródło"));
        assert_eq!(best("edge mic", &apps), Some("Microsoft Edge"));
        assert_eq!(best("dscrd", &apps), Some("Discord"));
        assert_eq!(best("qqq", &apps), None);
        assert_eq!(best("", &apps), None);
        assert!(score("steam", "Steam") > score("steam", "Steam Support Center"));
    }
    #[test]
    fn accents_need_not_be_typed() {
        for (typed, name) in
            [("priklad", "Příklad"), ("tazky", "Ťažký"), ("dabel", "Ďábel"), ("lubica", "Ľubica"), ("erzsebet furdo", "Erzsébet Fürdő"), ("stiri tari", "Știri Țări"), ("dorde", "Đorđe")]
        {
            assert!(score(typed, name).is_some(), "{typed}");
            assert_eq!(score(typed, name), score(name, name), "{typed}");
        }
    }
    #[test]
    fn letters_that_stand_for_two() {
        for (query, name) in [("strasse", "Hauptstraße"), ("straße", "Strasse"), ("aeroskobing", "Ærøskøbing"), ("coeur", "Cœur"), ("STRASSE", "STRAẞE")] {
            assert!(score(query, name).is_some_and(|s| s >= 260), "{query}");
        }
    }
    #[test]
    fn every_language_can_be_typed_plainly() {
        // Turkish, Vietnamese and Russian.
        for (typed, name) in [
            ("dogrulama", "Doğrulama"),
            ("isik", "Işık"),
            ("duvar kagidi", "Duvar kâğıdı"),
            ("istanbul", "İstanbul"),
            ("cai dat", "Cài đặt"),
            ("trinh duyet", "Trình duyệt"),
            ("dieu khien", "Điều khiển"),
            ("елка", "Ёлка"),
        ] {
            assert!(score(typed, name).is_some(), "{typed}");
            assert_eq!(score(typed, name), score(name, name), "{typed}");
        }
        // All the vowels of Vietnamese, with every tone.
        for (plain, marked) in [('a', "àảãáạăằẳẵắặâầẩẫấậ"), ('e', "èẻẽéẹêềểễếệ"), ('i', "ìỉĩíị"), ('o', "òỏõóọôồổỗốộơờởỡớợ"), ('u', "ùủũúụưừửữứự"), ('y', "ỳỷỹýỵ")]
        {
            for c in marked.chars().chain(marked.to_uppercase().chars()) {
                assert_eq!(fold(c), plain, "{c}");
            }
        }
    }
    #[test]
    fn an_accent_can_be_a_character_of_its_own() {
        assert_eq!(score("Ca\u{300}i \u{111}a\u{323}\u{306}t", "Cài đặt"), score("Cài đặt", "Cài đặt"));
        assert_eq!(score("cafe", "Cafe\u{301}"), score("cafe", "Café"));
        assert_eq!(score("\u{300}", "Cài đặt"), None, "nothing but an accent");
    }
    #[test]
    fn a_slip_of_the_fingers_still_finds_it() {
        let apps = ["Google Chrome", "Discord", "Spotify", "Notepad", "Visual Studio Code"];
        // Two the wrong way round, a wrong one, one too many, one left out.
        for typed in ["chorme", "chrime", "chroome", "chome"] {
            assert_eq!(best(typed, &apps), Some("Google Chrome"), "{typed}");
        }
        assert_eq!(best("sptify", &apps), Some("Spotify"));
        assert_eq!(best("studoi", &apps), Some("Visual Studio Code"));
        // Typed right always wins, two slips are one too many, and short words are taken at their word.
        assert!(score("note", "Notepad") > score("nite", "Notepad"));
        assert_eq!((best("chorem", &apps), best("dsi", &apps), best("xhrome", &apps)), (None, None, None));
        assert_eq!((score_exact("chorme", "Google Chrome"), score_exact("chrome", "Google Chrome")), (None, score("chrome", "Google Chrome")));
    }
    #[test]
    fn the_other_layout_has_the_same_keys() {
        for (en, ru) in [("ghbdtn!", "привет!"), (",kjryjn", "блокнот"), ("Discord", "Вшысщкв"), ("Yo 42", "Нщ 42"), ("`;", "ёж")] {
            assert_eq!(other_layout(ru).as_deref(), Some(en));
        }
        assert_eq!(other_layout(",kjryjn").as_deref(), Some("блокнот"));
        for q in ["x", "42", "app тест", "rust-lang.org", "https://example.com", "Łódź"] {
            assert_eq!(other_layout(q), None, "{q}");
        }
    }
}
