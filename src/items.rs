//! What each item is, and finding items.

use crate::store::Item;
use regex::{Regex, RegexSet};
use std::sync::LazyLock;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Text,
    Link,
    Code,
    Color,
    Image,
}

impl Kind {
    /// The name habits are saved under.
    pub fn id(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Link => "link",
            Self::Code => "code",
            Self::Color => "color",
            Self::Image => "image",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    Pinned,
    Kind(Kind),
}

pub const FILTERS: [Filter; 7] = [
    Filter::All,
    Filter::Pinned,
    Filter::Kind(Kind::Text),
    Filter::Kind(Kind::Link),
    Filter::Kind(Kind::Code),
    Filter::Kind(Kind::Color),
    Filter::Kind(Kind::Image),
];

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a valid pattern")
}

static COLOR: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"(?i)^(#([\da-f]{3,4}|[\da-f]{6}|[\da-f]{8})|((rgb|hsl)a?|hwb|(ok)?(lab|lch))\((\d|\s|[.,%/+-]|deg|none)+\))$",
    )
});

// Without http, only well-known endings count: `notes.md` is a file, not a site.
static LINK: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"(?i)^((https?|ftp)://\S+|mailto:\S+@\S+|www\.\S+|([a-z\d-]+\.)+(com|org|net|es|io|dev|app|ai|co|me|tv|gg|eu|uk|us|mx|ar|cl|pe|br|fr|de|it|pt|gov|edu|info|cat|gal|eus)(:\d+)?([/?#]\S*)?)$",
    )
});

/// Any one of these is code. Each asks for something prose wouldn't have.
static SURE: LazyLock<RegexSet> = LazyLock::new(|| {
    RegexSet::new([
        // Markup: closing tags, attributes, self-closing tags
        r"(?i)</[a-z][\w-]*>|<[a-z][\w-]*\s[^<>]*=[^<>]*>|<[a-z][\w-]*\s*/>|<!doctype|<\?(php|xml)",
        // Styles: selector { property: value }
        r"(?m)^[^{}\n]*[\w\])*]\s*\{\s*[\w-]+\s*:[^{}]+\}",
        r#"(?m)^\s*(#!/|#include\s*[<"])"#,
        // Terminal
        r"(?m)^\s*(curl|wget|ssh|cd|ls|rm|mkdir|chmod|python3?|node)\s+(-\w|--\w|https?:|[~.]?/)",
        r"(?m)(^|[|(=]\s*)(Get|Set|New|Remove|Add|Start|Stop|Select|Where|ForEach|Write|Invoke|Import|Export|Test|Out|ConvertTo|ConvertFrom)-[A-Z][A-Za-z]{3,}",
        // Variables: $x = 1, $user->name, API_KEY=abc
        r"(?m)^\s*\$[\w:]+\s*=|\$\w+->\w|^\s*(export\s+)?[A-Z][A-Z\d_]+=\S",
        // SQL
        r"(?m)^\s*(SELECT\s[\s\S]+\sFROM\s|select\s+(\*|[\w.]+(\s*,\s*[\w.]+)+)\s+from\s)",
        r"(?im)^\s*(insert\s+into\s+\S+\s*\(|update\s+\S+\s+set\s+\S+\s*=|delete\s+from\s+\S+\s+where\s|create\s+table\s[^(]+\(|alter\s+table\s+\S+\s+(add|drop|modify)\s)",
        // A call on its own line: console.log("x"), array.map(x => x * 2)
        r"(?m)^\s*[\w$]+(\.[\w$]+)+\(.*\)[;,]?\s*$",
        r#"(?m)^\s*[\w$]+\((.*["'`=].*)?\);?\s*$"#,
        // Python and imports
        r"(?m)^\s*(async\s+)?def\s+\w+\(.*\).*:\s*$|^\s*class\s+\w+(\(.*\))?:\s*$|^\s*for\s+\w+(,\s*\w+)*\s+in\s+.+:\s*$",
        r#"(?m)^\s*(import\s.+\sfrom\s+['"]|from\s+[\w.]+\s+import\s|import\s+[a-z][\w.]*;?\s*$)"#,
        // YAML: a key with keys inside
        r"(?m)^[a-z][\w-]*:\n\s+[a-z][\w-]*:",
    ])
    .expect("valid patterns")
});

/// Programs run from a terminal. What follows matters: "git es una herramienta"
/// is a sentence.
static COMMAND: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"(?m)^\s*[$>]?\s*(git (add|commit|push|pull|clone|checkout|switch|branch|merge|rebase|status|log|diff|fetch|init|stash|tag|reset|remote)|(npm|pnpm|yarn|bun) (install|i|ci|run|add|remove|test|start|build|create|init|dev)|docker (compose|run|build|ps|exec|pull|push|images|logs|stop)|cargo (build|run|test|add|install|new|check|fmt|clippy)|composer (install|require|update|create-project|dump-autoload)|(pip3?|winget|choco|scoop|brew|apt|apt-get) (install|update|upgrade|search|uninstall)|php artisan|npx|kubectl|sudo)\b( (es|is)\b)?",
    )
});

/// Common in code but possible in prose, so it takes two.
static HINTS: LazyLock<RegexSet> = LazyLock::new(|| {
    RegexSet::new([
        r"(?m)[;{}]\s*$",
        r"=>|->|::|&&|\|\||===?|!=",
        r"(?m)^\s*(const|let|var|function|class|return|public|private|fn|use|if|for|while)\b.*[({;:=]",
        r"(?m)^\s*(//|/\*)",
    ])
    .expect("valid patterns")
});

static ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| regex(r"^\s*[\w.$\[\]]+\s*[-+*/]?=\s*\S"));

/// The start of a long text says enough, and keeps this instant.
const SAMPLE: usize = 3000;

/// As much of the text as fits, without cutting a letter in half.
pub fn start_of(text: &str, bytes: usize) -> &str {
    &text[..text.floor_char_boundary(bytes)]
}

fn is_code(text: &str) -> bool {
    if text.starts_with(['[', '{'])
        && text.len() < 100_000
        && serde_json::from_str::<serde_json::Value>(text).is_ok()
    {
        // `[1]` or `{}` alone could be anything; quoted keys and values are JSON.
        return text.contains('"');
    }
    let sample = start_of(text, SAMPLE);
    if SURE.is_match(sample)
        || COMMAND.captures_iter(sample).any(|found| found.get(found.len() - 1).is_none())
        || HINTS.matches(sample).iter().count() >= 2
    {
        return true;
    }
    let mut lines = sample.lines().filter(|line| !line.trim().is_empty());
    sample.trim().contains('\n') && lines.all(|line| ASSIGNMENT.is_match(line))
}

pub fn kind_of(item: &Item) -> Kind {
    if item.image.is_some() {
        return Kind::Image;
    }
    let text = item.text.as_deref().unwrap_or_default().trim();
    if COLOR.is_match(text) {
        return Kind::Color;
    }
    let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    if text.len() < 10_000 && !text.is_empty() && lines.all(|line| LINK.is_match(line)) {
        return Kind::Link;
    }
    if is_code(text) { Kind::Code } else { Kind::Text }
}

fn fold(text: &str) -> String {
    let plain = text.nfd().filter(|letter| !is_combining_mark(*letter));
    plain.flat_map(char::to_lowercase).collect()
}

/// Where the items matching every word of the query are, ignoring accents.
pub fn filter(items: &[(Item, Kind)], query: &str, filter: Filter) -> Vec<usize> {
    let query = fold(query);
    let words: Vec<&str> = query.split_whitespace().collect();
    let shown = |(item, kind): &(Item, Kind)| match filter {
        Filter::All => true,
        Filter::Pinned => item.pinned,
        Filter::Kind(wanted) => *kind == wanted,
    };
    let found = |item: &Item| {
        if words.is_empty() {
            return true;
        }
        let text = fold(item.text.as_deref().unwrap_or_default());
        words.iter().all(|word| text.contains(word))
    };
    (0..items.len()).filter(|i| shown(&items[*i]) && found(&items[*i].0)).collect()
}

#[cfg(test)]
#[path = "items_tests.rs"]
pub(crate) mod tests;
