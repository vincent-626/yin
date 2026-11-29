//! Generated files, which diffs fold by default as GitHub does: whatever
//! `.gitattributes` marks `linguist-generated`, and well-known lockfiles and
//! build output by name. `linguist-generated=false` overrides the names.

use std::collections::HashSet;

use crate::Repository;

impl Repository {
    /// Which of `paths` are generated.
    pub fn generated_paths(&self, paths: &[String]) -> HashSet<String> {
        let mut generated = HashSet::new();
        for chunk in paths.chunks(500) {
            let mut args = vec!["check-attr", "-z", "linguist-generated", "--"];
            args.extend(chunk.iter().map(String::as_str));
            let attributes = self.git(args).unwrap_or_default();
            let mut fields = attributes.split('\0');
            let mut marked = std::collections::HashMap::new();
            while let (Some(path), Some(_), Some(value)) =
                (fields.next(), fields.next(), fields.next())
            {
                marked.insert(path.to_owned(), value.to_owned());
            }
            for path in chunk {
                let is_generated = match marked.get(path).map(String::as_str) {
                    Some("set" | "true") => true,
                    Some("unset" | "false") => false,
                    _ => looks_generated(path),
                };
                if is_generated {
                    generated.insert(path.clone());
                }
            }
        }
        generated
    }
}

/// Lockfiles, minified bundles, source maps and protobuf output: files no one
/// reviews line by line.
pub fn looks_generated(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    const NAMES: &[&str] = &[
        "Cargo.lock",
        "package-lock.json",
        "npm-shrinkwrap.json",
        "yarn.lock",
        "pnpm-lock.yaml",
        "bun.lock",
        "bun.lockb",
        "go.sum",
        "Gemfile.lock",
        "poetry.lock",
        "uv.lock",
        "Pipfile.lock",
        "composer.lock",
        "flake.lock",
        "Podfile.lock",
        "Package.resolved",
        "mix.lock",
        "pubspec.lock",
        "gradle.lockfile",
    ];
    const SUFFIXES: &[&str] = &[
        ".min.js",
        ".min.css",
        ".js.map",
        ".css.map",
        ".pb.go",
        ".pb.cc",
        ".pb.h",
        "_pb2.py",
        "_pb2.pyi",
        "_pb2_grpc.py",
        ".designer.cs",
        ".g.dart",
        ".freezed.dart",
    ];
    NAMES.contains(&name)
        || SUFFIXES.iter().any(|suffix| name.ends_with(suffix))
        || path.split('/').any(|part| part == "__generated__")
}
