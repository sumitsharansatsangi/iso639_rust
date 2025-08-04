use iso639_rust::{Lang, is_language};

fn main() {
    let lg = Lang::new(Some("deu"), None, None, None, None, None, None).unwrap();
    println!("{:?} => {}", lg, lg.name);
    println!("Type: {:?}", lg.lang_type());
    let macro_lang = lg.macro_lang();
    if let Some(m) = macro_lang {
        println!("Macro: {:?}", m.name);
    }
    for i in lg.individuals() {
        println!("{}", i.name);
    }
    println!("Supported: {}", is_language("fr", None));

    // --- 2-letter to 3-letter ---
    let french = Lang::new(Some("fr"), None, None, None, None, None, None).unwrap();
    println!("'fr' => pt3: {}", french.pt3); // prints "fra"
    println!("'fr' => name: {}", french.name); // prints "French"

    // --- 3-letter to 2-letter ---
    let russian = Lang::new(Some("rus"), None, None, None, None, None, None).unwrap();
    println!("'rus' => pt1: {}", russian.pt1); // prints "ru"
    println!("'rus' => name: {}", russian.name); // prints "Russian"

    // --- Handling a code with no 2-letter equivalent (e.g. "ast" for Asturian) ---
    let asturian = Lang::new(Some("ast"), None, None, None, None, None, None).unwrap();
    println!("'ast' => pt1: '{}'", asturian.pt1); // prints "" (empty)

    // --- From name to pt1 and pt3 ---
    let german = Lang::new(Some("German"), None, None, None, None, None, None).unwrap();
    println!("'German' => pt1: {}, pt3: {}", german.pt1, german.pt3); // "de", "deu"
}
