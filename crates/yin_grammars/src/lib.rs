//! Tree-sitter grammars for files gpui-component has none for: Dockerfiles,
//! Jenkinsfiles (Groovy) and Go templates such as Helm's `.tpl` files.

use tree_sitter_language::LanguageFn;

/// One grammar and its queries, ready to register with the highlighter.
pub struct Grammar {
    pub name: &'static str,
    pub language: LanguageFn,
    pub highlights: &'static str,
    pub injections: &'static str,
    /// Languages its injections may name.
    pub injection_languages: &'static [&'static str],
}

unsafe extern "C" {
    fn tree_sitter_helm() -> *const ();
}

pub const DOCKERFILE: Grammar = Grammar {
    name: "dockerfile",
    language: tree_sitter_containerfile::LANGUAGE,
    highlights: tree_sitter_containerfile::HIGHLIGHTS_QUERY,
    injections: tree_sitter_containerfile::INJECTIONS_QUERY,
    injection_languages: &["bash", "json", "yaml", "toml"],
};

pub const GROOVY: Grammar = Grammar {
    name: "groovy",
    language: tree_sitter_groovy::LANGUAGE,
    // The crate ships no queries; this one is yin's.
    highlights: include_str!("../queries/groovy-highlights.scm"),
    injections: "",
    injection_languages: &[],
};

pub const GO_TEMPLATE: Grammar = Grammar {
    name: "gotmpl",
    language: unsafe { LanguageFn::from_raw(tree_sitter_helm) },
    highlights: include_str!("../../../vendor/tree-sitter-go-template/queries/highlights.scm"),
    injections: "",
    injection_languages: &[],
};

pub const ALL: [Grammar; 3] = [DOCKERFILE, GROOVY, GO_TEMPLATE];

/// The grammar for a file name gpui-component doesn't recognize, if any.
pub fn for_file_name(name: &str) -> Option<&'static str> {
    let name = name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(name)
        .to_lowercase();
    let extension = name.rsplit_once('.').map(|(_, extension)| extension);
    if name == "dockerfile"
        || name == "containerfile"
        || name.starts_with("dockerfile.")
        || extension == Some("dockerfile")
    {
        return Some("dockerfile");
    }
    if name == "jenkinsfile" || name.starts_with("jenkinsfile.") {
        return Some("groovy");
    }
    match extension {
        Some("groovy" | "gradle" | "jenkinsfile") => Some("groovy"),
        Some("tpl" | "gotmpl" | "tmpl") => Some("gotmpl"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grammars_load_and_their_queries_compile() {
        for grammar in ALL {
            let language = tree_sitter::Language::new(grammar.language);
            let mut parser = tree_sitter::Parser::new();
            parser.set_language(&language).unwrap();
            tree_sitter::Query::new(&language, grammar.highlights)
                .unwrap_or_else(|error| panic!("{}: {error}", grammar.name));
            if !grammar.injections.is_empty() {
                tree_sitter::Query::new(&language, grammar.injections).unwrap();
            }
        }
    }

    #[test]
    fn names_files() {
        assert_eq!(for_file_name("Dockerfile"), Some("dockerfile"));
        assert_eq!(for_file_name("deploy/Dockerfile.prod"), Some("dockerfile"));
        assert_eq!(for_file_name("api.dockerfile"), Some("dockerfile"));
        assert_eq!(for_file_name("Jenkinsfile"), Some("groovy"));
        assert_eq!(for_file_name("build.gradle"), Some("groovy"));
        assert_eq!(for_file_name("templates/_helpers.tpl"), Some("gotmpl"));
        assert_eq!(for_file_name("main.rs"), None);
    }
}
