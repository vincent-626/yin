//! Grammars beyond gpui-component's own (Dockerfile, Groovy, Go templates),
//! registered with its highlighter once at launch.

use gpui_kit::component::highlighter::{LanguageConfig, LanguageRegistry};

pub fn register() {
    let registry = LanguageRegistry::singleton();
    for grammar in yin_grammars::ALL {
        let config = LanguageConfig::new(
            grammar.name,
            tree_sitter::Language::new(grammar.language),
            grammar
                .injection_languages
                .iter()
                .map(|name| (*name).into())
                .collect(),
            grammar.highlights,
            grammar.injections,
            "",
        );
        registry.register(grammar.name, &config);
    }
}
