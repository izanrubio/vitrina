//! Guessing what is wanted from the app it will be pasted into.

use crate::{
    items::Kind,
    store::{Habit, Item},
};

const MAX_SUGGESTIONS: usize = 3;
/// How sure to be that a kind belongs in an app before suggesting it.
const THRESHOLD: f32 = 0.35;
/// A starting guess weighs as much as this many real pastes.
const GUESS: f32 = 3.0;

#[rustfmt::skip]
const GUESSES: [(&[Kind], &[&str]); 4] = [
    (&[Kind::Code], &[
        "code", "code - insiders", "cursor", "windsurf", "zed", "devenv", "rider64", "idea64",
        "pycharm64", "webstorm64", "phpstorm64", "sublime_text", "notepad++", "windowsterminal",
        "powershell", "pwsh", "cmd",
    ]),
    (&[Kind::Color, Kind::Image], &["photoshop", "illustrator", "figma", "gimp", "canva", "paintdotnet"]),
    (&[Kind::Image], &["mspaint", "powerpnt"]),
    (&[Kind::Link], &["chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "arc"]),
];

fn confidence(app: &str, habits: &Habit, kind: Kind) -> f32 {
    let guesses =
        GUESSES.iter().find(|(_, apps)| apps.contains(&app)).map_or(&[][..], |(kinds, _)| *kinds);
    let pastes = habits.values().sum::<u32>() as f32;
    let guess = if guesses.contains(&kind) { GUESS } else { 0.0 };
    let own = habits.get(kind.id()).copied().unwrap_or(0) as f32 + guess;
    own / (pastes + guesses.len() as f32 * GUESS + 2.0)
}

/// Moves what suits the app right below the latest copy, which always stays
/// first so opening and pressing Enter never surprises. Returns the new order
/// and how many items after the first are suggestions.
pub fn suggest(items: &[(Item, Kind)], app: &str, habits: &Habit) -> (Vec<usize>, usize) {
    let all = || (0..items.len()).collect::<Vec<_>>();
    if items.len() < 3 {
        return (all(), 0);
    }
    let mut picks: Vec<(usize, f32)> = (1..items.len())
        .map(|i| {
            let (item, kind) = &items[i];
            let score = confidence(app, habits, *kind);
            // Something already pasted here is likely to be wanted here again.
            let known = item.pasted_in.iter().any(|other| other == app);
            (i, if known { 1.0 + score } else { score })
        })
        .filter(|(_, score)| *score >= THRESHOLD)
        .collect();
    picks.sort_by(|a, b| b.1.total_cmp(&a.1));
    picks.truncate(MAX_SUGGESTIONS);
    let picks: Vec<usize> = picks.into_iter().map(|(i, _)| i).collect();
    // No news if they were next in line anyway.
    if picks.iter().enumerate().all(|(n, i)| *i == n + 1) {
        return (all(), 0);
    }
    let rest = (1..items.len()).filter(|i| !picks.contains(i));
    let order = [0].into_iter().chain(picks.iter().copied()).chain(rest);
    (order.collect(), picks.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{kind_of, tests::item};

    const TEXTS: [&str; 5] = ["hola", "adiós", "https://a.es", "const a = () => 1;", "#fff"];

    fn order(app: &str, habits: &[(&str, u32)], extra: Option<Item>) -> (usize, Vec<String>) {
        let items: Vec<_> = TEXTS
            .map(|text| item(Some(text)))
            .into_iter()
            .chain(extra)
            .map(|item| (item.clone(), kind_of(&item)))
            .collect();
        let habits = habits.iter().map(|(kind, n)| (kind.to_string(), *n));
        let (order, count) = suggest(&items, app, &habits.collect());
        let texts = order.iter().map(|i| items[*i].0.text.clone().unwrap());
        (count, texts.collect())
    }

    #[test]
    fn known_apps_start_with_a_guess_below_the_latest_copy() {
        let (count, texts) = order("code", &[], None);
        assert_eq!(count, 1);
        assert_eq!(texts, ["hola", TEXTS[3], "adiós", "https://a.es", "#fff"]);
        assert_eq!(order("chrome", &[], None).1[..2], ["hola", "https://a.es"]);
    }

    #[test]
    fn unknown_apps_suggest_nothing_until_there_is_a_habit() {
        assert_eq!(order("slack", &[], None).0, 0);
        assert_eq!(order("slack", &[("color", 1)], None).0, 0);
        let (count, texts) = order("slack", &[("color", 2)], None);
        assert_eq!((count, &texts[1][..]), (1, "#fff"));
    }

    #[test]
    fn habits_outweigh_the_starting_guess() {
        let (count, texts) = order("code", &[("color", 20)], None);
        assert_eq!((count, &texts[1][..]), (1, "#fff"));
    }

    #[test]
    fn what_was_pasted_in_the_app_before_comes_first() {
        let mut known = item(Some("Calle Mayor 12"));
        known.pasted_in.push("chrome".into());
        let (count, texts) = order("chrome", &[], Some(known));
        assert_eq!(count, 2);
        assert_eq!(texts[..3], ["hola", "Calle Mayor 12", "https://a.es"]);
    }

    #[test]
    fn suggestions_that_were_next_anyway_are_not_announced() {
        let (count, texts) = order("slack", &[("text", 9)], None);
        assert_eq!((count, &texts[..]), (0, &TEXTS.map(String::from)[..]));
    }
}
