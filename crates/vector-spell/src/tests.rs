use super::*;

fn dictionary(tag: &str) -> Dictionary {
    let read = |ext: &str| {
        let packed = std::fs::read(format!("{}/dict/{tag}.{ext}.br", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let mut out = Vec::new();
        brotli_decompressor::BrotliDecompress(&mut &packed[..], &mut out).unwrap();
        out
    };
    Dictionary::parse(tag, &read("aff"), &read("dic")).unwrap()
}

fn english() -> Speller {
    Speller::new(vec![dictionary("en-US")])
}

const NONE: &dyn Fn(&str) -> bool = &|_| false;

fn marked<'a>(s: &Speller, text: &'a str) -> Vec<&'a str> {
    s.misspelled(text, NONE).into_iter().map(|r| &text[r]).collect()
}

#[test]
fn marks_the_wrong_words_only() {
    let s = english();
    assert_eq!(marked(&s, "Thiss line 👋 has erorrs."), ["Thiss", "erorrs"]);
    assert_eq!(marked(&s, "\u{201C}Don\u{2019}t\u{201D} stop, I'm well-known!"), Vec::<&str>::new());
    assert_eq!(marked(&s, "a well-knwon fact"), ["knwon"]);
    assert_eq!(marked(&s, "the dogs' bones, 'quoted wrods'"), ["wrods"]);
    assert_eq!(marked(&s, "then i left"), ["i"]);
}

#[test]
fn leaves_addresses_names_and_numbers_alone() {
    let s = english();
    for text in [
        "@jskity #tagg :smiel: /clipp",
        "see exmaple.cmo or https://exmple.cmo/pth?q=zz",
        "mail jsk@exmple.cmo about snake_caes",
        "NASA HDR 3rd mp4 v0.6 x86_64",
        "lol brb npub nostr gm",
    ] {
        assert_eq!(marked(&s, text), Vec::<&str>::new(), "{text}");
    }
    // A sentence's own full stop hides nothing.
    assert_eq!(marked(&s, "I said helllo."), ["helllo"]);
}

#[test]
fn another_script_is_nobodys_business() {
    let s = english();
    assert!(marked(&s, "привет こんにちは 안녕 γειά").is_empty());
}

#[test]
fn accepted_and_ignored_words_pass() {
    let s = english();
    let mine = |w: &str| w == "frobnik";
    assert!(s.misspelled("frobnik Frobnik", &mine).is_empty());
    s.ignore("zzgrob");
    assert!(marked(&s, "zzgrob").is_empty());
}

#[test]
fn guesses_lead_with_the_slip() {
    let s = english();
    assert_eq!(s.guesses("recieve")[0], "receive");
    assert_eq!(s.guesses("thats")[0], "that's");
    assert_eq!(s.guesses("teh")[0], "the");
    assert!(s.guesses("helo").contains(&"hello".to_string()));
}

#[test]
fn corrects_only_what_has_one_reading() {
    let s = english();
    let fix = |w: &str| s.correction(w, NONE);
    for (typed, meant) in [
        ("teh", "the"),
        ("Teh", "The"),
        ("adn", "and"),
        ("recieve", "receive"),
        ("dont", "don't"),
        ("didnt", "didn't"),
        ("thats", "that's"),
        ("im", "I'm"),
        ("ive", "I've"),
        ("youre", "you're"),
        ("i", "I"),
    ] {
        assert_eq!(fix(typed).as_deref(), Some(meant), "{typed}");
    }
    // Slang, real words and plain unknowns stay as typed.
    for typed in ["omg", "idk", "cant", "its", "were", "the", "xqzvbnm", "helo", "bobs", "gms", "NASA", "ty", "ur"] {
        assert_eq!(fix(typed), None, "{typed}");
    }
}

#[test]
fn a_second_language_vouches_for_its_words() {
    let s = Speller::new(vec![dictionary("en-US"), dictionary("en-GB")]);
    assert!(marked(&s, "color colour organize organise").is_empty());
}

#[test]
fn reads_an_8_bit_dictionary() {
    let d = Dictionary::parse("de-DE", b"SET ISO8859-1\n", b"1\nstra\xdfe\n").unwrap();
    assert!(marked(&Speller::new(vec![d]), "straße").is_empty());
}

#[test]
fn chooses_by_region_then_home_then_any() {
    let have: Vec<String> = ["de_AT", "de_DE", "en_AU", "en_GB", "en_US", "fr"].map(String::from).into();
    let pick = |want: &[&str]| choose(&want.iter().map(|s| s.to_string()).collect::<Vec<_>>(), &have);
    assert_eq!(pick(&["en-GB"]), ["en_GB"]);
    assert_eq!(pick(&["en-IN"]), ["en_US"]);
    assert_eq!(pick(&["de", "en-AU", "fr-CA"]), ["de_DE", "en_AU"]);
    assert_eq!(pick(&["de-CH", "de-AT"]), ["de_DE"]);
    assert_eq!(pick(&["fr-CA"]), ["fr"]);
    assert!(pick(&["ja-JP"]).is_empty());
}

#[test]
fn a_malformed_entry_costs_only_itself() {
    let d = Dictionary::parse("da-DK", b"SET UTF-8\nFLAG num\n", b"4\nhej\nA/S\nB/T\ndav\n").unwrap();
    assert!(marked(&Speller::new(vec![d]), "hej dav").is_empty());
}
