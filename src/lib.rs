//! Arrange dashboard controls, starter widgets and layout choices.
use tenko_workspace_sdk::{export_workspace, EditorView, Kind, Panel, Part, Slot, Tile};

/// This is applied only when the user asks for a starter on an empty
/// dashboard. The saved document remains independent of this plugin.
fn starter(mode: &str, split: u8) -> Vec<Tile> {
    use Panel::{Clock, Note};
    match mode {
        "compare" => vec![Tile(Note, 0, 0, split, 100), Tile(Note, split, 0, 100, 100)],
        "planning" => vec![
            Tile(Note, 0, 0, split, 100),
            Tile(Clock, split, 0, 100, 30),
            Tile(Note, split, 30, 100, 100),
        ],
        "stack" => vec![Tile(Clock, 0, 0, 100, 100 - split), Tile(Note, 0, 100 - split, 100, 100)],
        _ => vec![Tile(Note, 0, 0, split, 100), Tile(Clock, split, 0, 100, 100)],
    }
}

/// Generate a split order for every possible size, without learning the
/// widget count or contents. A dashboard uses just the prefix it needs.
/// The first rectangle holds the top-left widget in either featured layout.
fn editor_plan(setting: tenko_workspace_sdk::EditorSetting<'_>) -> Vec<tenko_workspace_sdk::EditorTool> {
    use tenko_workspace_sdk::{EditorSetting::Arrangement, EditorTool::*};
    let Arrangement(mode, lead) = setting else { return vec![] };
    let featured = matches!(mode, "lead-left" | "lead-top");
    let mut sizes = vec![(10000u32, 10000u32)];
    let mut plan = Vec::with_capacity(63);
    for i in 0..63 {
        // Keep the lead widget. Otherwise split the largest available area.
        let skip = usize::from(featured && i != 0);
        let (index, &(width, height)) = sizes.iter().enumerate().skip(skip)
            .max_by_key(|(n, (w,h))| (w * h, std::cmp::Reverse(*n))).unwrap();
        let percent = if featured && i == 0 { lead } else { 50 };
        let right = if featured && i == 0 { mode == "lead-left" } else { width * 3 >= height * 2 };
        if right {
            let cut = width * u32::from(percent) / 100;
            sizes[index].0 = cut;
            sizes.push((width - cut, height));
            plan.push(SplitRight(index as u8, percent));
        } else {
            let cut = height * u32::from(percent) / 100;
            sizes[index].1 = cut;
            sizes.push((width, height - cut));
            plan.push(SplitBelow(index as u8, percent));
        }
    }
    plan
}

// Tenko's own Dashboard editor, arranged by the `editor-view` setting (editor
// `dashboard`). Tenko sends only that choice, draws every widget and runs
// every command. A dashboard that another plugin derives keeps its own layout.
// - tools: Retry, Undo layout and Edit dashboard as `retry`, `undo-layout`
//   and `edit` (all required), then Arrange and Add starter layout as
//   `arrange` and `starter`. Tenko still shows each one only when it applies.
//   A list that leaves out `arrange` or `starter` hides it, and an empty list
//   keeps Tenko's order. Add starter layout always follows the others, and
//   Done is always last.
// - parts: `appearance` (spacing, corners and backgrounds), `tiles` (the
//   widgets), `hint` (the editing hint) and `toolbox`, in order. All but
//   `hint` are required. Each widget keeps Remove (`remove`, on the left) and
//   Move (`move`). The toolbox groups by `category` or lists widgets by name.
// - columns: `description` shows each toolbox entry's description.
// - compact: a denser toolbox.
// Tenko keeps its own dashboard for a table it cannot read. Keep `standard`
// first: it reproduces Tenko's layout.
const STANDARD: EditorView = EditorView {
    compact: false,
    tools: &[Slot("retry", "", ""), Slot("undo-layout", "", ""), Slot("edit", "", ""),
        Slot("arrange", "", ""), Slot("starter", "", "")],
    columns: &[("description", "Description")],
    parts: &[
        Part::of("appearance", Kind::Summary),
        Part { negative: &[Slot("remove", "", "")], tools: &[Slot("move", "", "")], ..Part::of("tiles", Kind::Records) },
        Part::of("hint", Kind::Summary),
        Part { groups: &["category"], ..Part::of("toolbox", Kind::Records) },
    ],
};

// Focused: the toolbox above the widgets, listed by name without
// descriptions, and no editing hint.
const FOCUSED: EditorView = EditorView {
    compact: false,
    tools: &[Slot("retry", "", ""), Slot("undo-layout", "", ""), Slot("edit", "", ""),
        Slot("arrange", "", ""), Slot("starter", "", "")],
    columns: &[],
    parts: &[
        Part::of("appearance", Kind::Summary),
        Part::of("toolbox", Kind::Records),
        Part { negative: &[Slot("remove", "", "")], tools: &[Slot("move", "", "")], ..Part::of("tiles", Kind::Records) },
    ],
};

/// The dashboard's arrangement for one `editor-view` choice. An unknown choice
/// keeps Tenko's layout, and an editor this package does not arrange gets none.
fn editor_view(editor: &str, choice: &str) -> Option<&'static EditorView> {
    match (editor, choice) {
        ("dashboard", "focused") => Some(&FOCUSED),
        ("dashboard", _) => Some(&STANDARD),
        _ => None,
    }
}

export_workspace!(view = editor_view, starter = starter, editor = editor_plan);
