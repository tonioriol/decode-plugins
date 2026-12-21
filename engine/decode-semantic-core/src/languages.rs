//! Which files Semble indexes (by extension, or by shebang for a file without one) and the tree-sitter grammar each
//! language is chunked with.

use tree_sitter::Language;

use crate::language_table::{EXTENSIONS, Kind, UNINDEXED_LANGUAGES};

/// How many leading bytes of a file without an extension [`detect_language`] needs: Semble reads its first line with
/// `readline(256)`.
pub const SHEBANG_BYTES: usize = 256;

/// Semble `_INTERPRETER_TO_LANGUAGE`: the language of a shebang interpreter not named after it.
const INTERPRETERS: [(&str, &str); 14] = [
    ("sh", "bash"),
    ("dash", "bash"),
    ("ksh", "bash"),
    ("node", "javascript"),
    ("nodejs", "javascript"),
    ("bun", "javascript"),
    ("deno", "typescript"),
    ("rscript", "r"),
    ("pwsh", "powershell"),
    ("nu", "nushell"),
    ("tclsh", "tcl"),
    ("wish", "tcl"),
    ("escript", "erlang"),
    ("guile", "scheme"),
];

/// The language of `path`, if Semble indexes it as code or docs (Semble `detect_language` over `file_extension`):
/// by its last extension, lowercased (Python `Path.suffix.lower()`); for a file without one, by the interpreter its
/// shebang names in `head`, the file's first [`SHEBANG_BYTES`] bytes (empty when unreadable). `head` is called only
/// for a file without an extension.
pub fn detect_language(path: &str, head: impl FnOnce() -> Vec<u8>) -> Option<&'static str> {
    match suffix(path) {
        Some(extension) => row(&extension).map(|(_, language, _)| *language),
        None => shebang_language(&head()),
    }
}

/// Semble `file_extension` for a file without an extension: its first line must start with `#!`; the line's
/// lowercased `[a-z]+` words are tried from last to first, an interpreter mapped through [`INTERPRETERS`], and the
/// first known language wins (one that CODE and DOCS leave out, such as `json`, ends the search unindexed).
fn shebang_language(head: &[u8]) -> Option<&'static str> {
    let head = head.get(..SHEBANG_BYTES).unwrap_or(head);
    let line = head
        .split_inclusive(|byte| *byte == b'\n')
        .next()
        .unwrap_or_default();
    if !line.starts_with(b"#!") {
        return None;
    }
    let line = String::from_utf8_lossy(line).to_lowercase();
    line.split(|c: char| !c.is_ascii_lowercase())
        .filter(|word| !word.is_empty())
        .rev()
        .find_map(|word| {
            let language = INTERPRETERS
                .iter()
                .find(|(interpreter, _)| *interpreter == word)
                .map_or(word, |(_, language)| *language);
            if UNINDEXED_LANGUAGES.binary_search(&language).is_ok() {
                return Some(None);
            }
            EXTENSIONS
                .iter()
                .find(|(_, known, _)| *known == language)
                .map(|(_, known, _)| Some(*known))
        })
        .flatten()
}

/// `Path.suffix` without the dot, lowercased: the text after the last dot, unless the name starts with that dot or
/// ends with it.
fn suffix(path: &str) -> Option<String> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let dot = name.rfind('.').filter(|dot| *dot > 0 && *dot + 1 < name.len())?;
    Some(name.get(dot + 1..)?.to_ascii_lowercase())
}

/// The [`EXTENSIONS`] row of `extension`.
fn row(extension: &str) -> Option<&'static (&'static str, &'static str, Kind)> {
    EXTENSIONS
        .binary_search_by(|(ext, _, _)| (*ext).cmp(extension))
        .ok()
        .and_then(|index| EXTENSIONS.get(index))
}

/// The [`EXTENSIONS`] row of `path`'s last extension.
fn entry(path: &str) -> Option<&'static (&'static str, &'static str, Kind)> {
    row(&suffix(path)?)
}

/// Whether `language` is documentation (Markdown, reStructuredText, …) rather than code.
pub fn is_doc_language(language: &str) -> bool {
    EXTENSIONS
        .iter()
        .any(|(_, name, kind)| *name == language && *kind == Kind::Docs)
}

/// Whether `path` has a recognized documentation extension.
pub(crate) fn is_doc_path(path: &str) -> bool {
    entry(path).is_some_and(|(_, _, kind)| *kind == Kind::Docs)
}

/// Whether `path` has a recognized code (non-documentation) extension.
pub(crate) fn is_code_path(path: &str) -> bool {
    entry(path).is_some_and(|(_, _, kind)| *kind == Kind::Code)
}

/// The grammar of a language [`grammar`] has none for, supplied by the caller: `None` leaves the language to line
/// chunking.
pub type ExtraGrammar = fn(&str) -> Option<Language>;

/// The built-in tree-sitter grammar for `language`, when one is available.
/// Others fall back to line chunking, as Semble does for a language its bundle lacks.
pub(crate) fn grammar(language: &str) -> Option<Language> {
    let function = match language {
        "bash" => tree_sitter_bash::LANGUAGE,
        "c" => tree_sitter_c::LANGUAGE,
        "cpp" => tree_sitter_cpp::LANGUAGE,
        "csharp" => tree_sitter_c_sharp::LANGUAGE,
        "css" => tree_sitter_css::LANGUAGE,
        "dart" => tree_sitter_dart_orchard::LANGUAGE,
        "elixir" => tree_sitter_elixir::LANGUAGE,
        "go" => tree_sitter_go::LANGUAGE,
        "haskell" => tree_sitter_haskell::LANGUAGE,
        "html" => tree_sitter_html::LANGUAGE,
        "java" => tree_sitter_java::LANGUAGE,
        "javascript" => tree_sitter_javascript::LANGUAGE,
        "kotlin" => tree_sitter_kotlin_sg::LANGUAGE,
        "lua" => tree_sitter_lua::LANGUAGE,
        "markdown" => tree_sitter_md::LANGUAGE,
        "ocaml" => tree_sitter_ocaml::LANGUAGE_OCAML,
        // The workspace pins tree-sitter-php 0.22, which still exposes a function returning the `Language`.
        "php" => return Some(tree_sitter_php::language_php()),
        "python" => tree_sitter_python::LANGUAGE,
        "ruby" => tree_sitter_ruby::LANGUAGE,
        "rust" => tree_sitter_rust::LANGUAGE,
        "solidity" => tree_sitter_solidity::LANGUAGE,
        "swift" => tree_sitter_swift::LANGUAGE,
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX,
        "typescript" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
        "vue" => crate::vendored_grammar::LANGUAGE_VUE,
        "zig" => tree_sitter_zig::LANGUAGE,
        _ => return None,
    };
    Some(function.into())
}

#[cfg(test)]
mod tests {
    use super::{detect_language, grammar};
    use crate::language_table::{EXTENSIONS, UNINDEXED_LANGUAGES};

    fn by_name(path: &str) -> Option<&'static str> {
        detect_language(path, || {
            panic!("{path} has an extension: its content is never read")
        })
    }

    #[test]
    fn detects_by_last_lowercased_extension() {
        assert_eq!(by_name("src/a.d.ts"), Some("typescript"));
        assert_eq!(by_name("A.RS"), Some("rust"));
        assert_eq!(by_name("docs/README.md"), Some("markdown"));
        assert_eq!(by_name("data.json"), None);
        assert_eq!(by_name("run.txt"), None);
    }

    /// Semble 0.9.2 `tests/test_files.py` `test_detect_language`: a file without an extension is read for its shebang.
    #[test]
    fn detects_a_file_without_an_extension_by_its_shebang() {
        let long = [b"#!".as_slice(), &[b' '; 300], b"python\n"].concat();
        for (name, head, language) in [
            ("deploy", &b"#!/bin/sh\nrsync -a src dst\n"[..], Some("bash")),
            ("tool", b"#!/usr/bin/env python3.12\n", Some("python")),
            (
                "serve",
                b"#!/usr/bin/env -S node --no-warnings\n",
                Some("javascript"),
            ),
            (
                "utf8",
                b"#!/usr/bin/env -S PYTHONUTF8=1 python3\n",
                Some("python"),
            ),
            ("hook", b"#!/usr/bin/zsh\n", Some("zsh")),
            ("odd", b"#!/usr/bin/env unknown-interpreter\n", None),
            ("notes", b"no shebang here\n", None),
            ("bare", b"#!\n", None),
            ("env-only", b"#!/usr/bin/env\n", None),
            ("binary", b"\x7fELF\x02\x01\x01\x00", None),
            ("missing", b"", None),
            // A known language that CODE and DOCS leave out ends the search before the interpreter.
            ("cfg", b"#!/usr/bin/env -S deno run --config=deno.json\n", None),
            // Only the first line counts, and only its first 256 bytes.
            ("second", b"\n#!/bin/sh\n", None),
            ("next-line", b"#!/usr/bin/env unknown\npython\n", None),
            ("long", &long, None),
            (".bashrc", b"#!/bin/bash\n", Some("bash")),
            ("dir/Makefile", b"all:\n", None),
        ] {
            assert_eq!(detect_language(name, || head.to_vec()), language, "{name}");
        }
    }

    #[test]
    fn tables_are_sorted_for_binary_search() {
        assert!(
            EXTENSIONS
                .windows(2)
                .all(|pair| matches!(pair, [a, b] if a.0 < b.0))
        );
        assert!(
            UNINDEXED_LANGUAGES
                .windows(2)
                .all(|pair| matches!(pair, [a, b] if a < b))
        );
    }

    #[test]
    fn every_grammar_loads_into_a_parser() {
        for (_, language, _) in EXTENSIONS {
            if let Some(grammar) = grammar(language) {
                assert!(
                    tree_sitter::Parser::new().set_language(&grammar).is_ok(),
                    "{language}"
                );
            }
        }
    }
}
