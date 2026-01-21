const SRC: &str = "const SRC: &str = \"?\";\nconst QUESTION_MARK: char = 63 as char;\nconst QUOTATION_MARK: char = 34 as char;\nconst BACK_SLASH: char = 92 as char;\n\nfn main() {\n    for ch in SRC.chars() {\n        match ch {\n            QUESTION_MARK => for inner_ch in SRC.chars() {\n                match inner_ch {\n                    '\\n' => print!(\"\\\\n\"),\n                    QUOTATION_MARK => print!(\"\\\\{}\", QUOTATION_MARK),\n                    BACK_SLASH => print!(\"\\\\\\\\\"),\n                    _ => print!(\"{}\", inner_ch),\n                }\n            },\n            _ => print!(\"{}\", ch),\n        }\n    }\n}\n";
const QUESTION_MARK: char = 63 as char;
const QUOTATION_MARK: char = 34 as char;
const BACK_SLASH: char = 92 as char;

fn main() {
    for ch in SRC.chars() {
        match ch {
            QUESTION_MARK => for inner_ch in SRC.chars() {
                match inner_ch {
                    '\n' => print!("\\n"),
                    QUOTATION_MARK => print!("\\{}", QUOTATION_MARK),
                    BACK_SLASH => print!("\\\\"),
                    _ => print!("{}", inner_ch),
                }
            },
            _ => print!("{}", ch),
        }
    }
}
