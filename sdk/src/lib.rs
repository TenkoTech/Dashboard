//! Public, dependency-pinned layout ABI. There are no database calls. Each
//! render is a fresh view of anonymous, short-lived references supplied by
//! the panel that owns the records. A layout can never execute an action.
//! An editor view (0.19.0) receives only its `editor-view` setting and
//! arranges the parts and commands of Tenko's own editors.
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[doc(hidden)]
pub mod bindings {
    wit_bindgen::generate!({
        path: ["../wit/public-services-v1.wit", "../wit/public-widget-v1.wit"],
        world: "nucleus:public-widget/public-widget-world@1.0.0",
        generate_all,
        pub_export_macro: true,
    });
}

#[macro_export]
macro_rules! export_workspace {
    (view = $view:path $(, $hook:ident = $value:path)*) => {
        $crate::export_workspace!(@view $view, None $(, $hook = $value)*);
    };
    ($project:path) => {
        $crate::export_workspace!($project, $crate::automatic);
    };
    ($project:path, $display:path $(, $control:ident)*) => {
        $crate::export_workspace!(@bind $project, $display, None, None, None, None $(, $control)*);
    };
    ($project:path, $display:path $(, $control:ident)*; launcher = $launcher:path) => {
        $crate::export_workspace!(@bind $project, $display, Some($launcher), None, None, None $(, $control)*);
    };
    ($project:path, $display:path $(, $control:ident)*; starter = $starter:path) => {
        $crate::export_workspace!(@bind $project, $display, None, Some($starter), None, None $(, $control)*);
    };
    ($project:path, $display:path $(, $control:ident)*; starter = $starter:path, editor = $editor:path) => {
        $crate::export_workspace!(@render $project, $display, None, Some($starter), None, None, Some($editor) $(, $control)*);
    };
    ($project:path, $display:path $(, $control:ident)*; task_tools = $task_tools:path) => {
        $crate::export_workspace!(@bind $project, $display, None, None, Some($task_tools), None $(, $control)*);
    };
    ($project:path, $display:path $(, $control:ident)*; document = $document:path) => {
        $crate::export_workspace!(@bind $project, $display, None, None, None, Some($document) $(, $control)*);
    };
    ($project:path, $display:path $(, $control:ident)*; document = $document:path, editor = $editor:path) => {
        $crate::export_workspace!(@render $project, $display, None, None, None, Some($document), Some($editor) $(, $control)*);
    };
    ($project:path, $display:path $(, $control:ident)*; inbox = $inbox:path) => {
        $crate::export_workspace!(@scoped $project, $display, None, None, None, None, None, Some($inbox) $(, $control)*);
    };
    ($project:path, $display:path $(, $control:ident)*; view = $view:path $(, $hook:ident = $value:path)*) => {
        $crate::export_workspace!(@view $view, Some(($project, $display, &[$($crate::Control::$control),*])) $(, $hook = $value)*);
    };
    (@view $view:path, $panel:expr $(, $hook:ident = $value:path)*) => {
        use $crate::bindings as workspace_bindings;
        struct View;
        impl workspace_bindings::exports::nucleus::public_widget::widget::Guest for View {
            fn init(version: String) -> Result<(), String> {
                if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
            }
            fn render(_id: String, props: String) -> Result<String, String> {
                $crate::render_view_widget(&props, include_str!("../manifest.json"), $view, $panel,
                    $crate::Hooks { $($hook: Some($value),)* ..$crate::Hooks::NONE })
            }
            fn on_event(_id: String, _event: String) -> Result<Option<String>, String> {
                Ok(None)
            }
        }
        workspace_bindings::export!(View with_types_in workspace_bindings);
    };
    (@bind $project:path, $display:path, $launcher:expr, $starter:expr, $task_tools:expr, $document:expr $(, $control:ident)*) => {
        $crate::export_workspace!(@render $project, $display, $launcher, $starter, $task_tools, $document, None $(, $control)*);
    };
    (@render $project:path, $display:path, $launcher:expr, $starter:expr, $task_tools:expr, $document:expr, $editor:expr $(, $control:ident)*) => {
        $crate::export_workspace!(@scoped $project, $display, $launcher, $starter, $task_tools, $document, $editor, None $(, $control)*);
    };
    (@scoped $project:path, $display:path, $launcher:expr, $starter:expr, $task_tools:expr, $document:expr, $editor:expr, $inbox:expr $(, $control:ident)*) => {
        use $crate::bindings as workspace_bindings;
        struct View;
        impl workspace_bindings::exports::nucleus::public_widget::widget::Guest for View {
            fn init(version: String) -> Result<(), String> {
                if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
            }
            fn render(_id: String, props: String) -> Result<String, String> {
                $crate::render_scoped_widget(&props, include_str!("../manifest.json"), $project, $display,
                    &[$($crate::Control::$control),*], $launcher, $starter, $task_tools, $document, $editor, $inbox)
            }
            fn on_event(_id: String, _event: String) -> Result<Option<String>, String> {
                Ok(None)
            }
        }
        workspace_bindings::export!(View with_types_in workspace_bindings);
    }
}

/// Presentation is a hint to the host. Neither data fields nor command
/// handlers can be supplied by a layout. Older hosts get the original tree.
pub enum Display {
    Automatic, Grid, Board, Columns, Rows, Agenda, Tiles, Week, Month,
}
impl Display {
    fn root(self) -> &'static str {
        match self {
            Self::Automatic => "workspace",
            Self::Grid => "workspace-grid",
            Self::Board => "workspace-board",
            Self::Columns => "workspace-columns",
            Self::Rows => "workspace-rows",
            Self::Agenda => "workspace-agenda",
            Self::Tiles => "workspace-tiles",
            Self::Week => "workspace-week",
            Self::Month => "workspace-month",
        }
    }
}
pub enum Control {
    MoveCard, TaskPriority, TaskDueDate, TaskStatus, TaskCreate, NoteCapture,
    ColumnLast, ColumnRange, ColumnGroup, SheetHome, SheetAdd,
    SlideEarlier, SlideLater, SlideOrder, DuplicateSlide, NewSlide, PresentSlide,
    CardDetail, CardKind, CardAge, CardState, CardPriority, CardDue, CardCurrent,
    Today, Tomorrow, NextWeekday, InWeek, InFortnight,
    EmptyColumns, ColumnMove, ColumnAdd, DayMove, DayAdd,
}
impl Control {
    /// The host joins these slots to the current row after validation. A
    /// template is one small instruction per page, never a copy of the data.
    fn card_field(&self) -> Option<&'static str> {
        Some(match self {
            Self::CardDetail => "detail",
            Self::CardKind => "kind",
            Self::CardAge => "age",
            Self::CardState => "state",
            Self::CardPriority => "priority",
            Self::CardDue => "due",
            Self::CardCurrent => "current",
            _ => return None,
        })
    }
    fn date_choice(&self) -> Option<&'static str> {
        Some(match self {
            Self::Today => "today",
            Self::Tomorrow => "tomorrow",
            Self::NextWeekday => "workday",
            Self::InWeek => "week",
            Self::InFortnight => "fortnight",
            _ => return None,
        })
    }
    /// These are ordered suggestions. Only the editor knows which of its
    /// rows are editable and which gesture can run against the live document.
    fn outline(&self) -> Option<(&'static str, &'static str, &'static str)> {
        Some(match self {
            Self::ColumnLast => ("column-last", "Last populated cell", "navigate"),
            Self::ColumnRange => ("column-range", "Select populated range", "range"),
            Self::ColumnGroup => ("column-group", "Select ranges", "range"),
            Self::SlideOrder => ("slide-order", "Review slide order", "move"),
            Self::SheetHome => ("sheet-home", "Go to A1", "navigate"),
            Self::SheetAdd => ("sheet-add", "Add sheet", "add"),
            Self::NewSlide => ("slide-new", "New slide after this one", "add"),
            Self::PresentSlide => ("slide-present", "Present from here", "present"),
            Self::SlideEarlier => ("slide-earlier", "Move slide up", "move"),
            Self::SlideLater => ("slide-later", "Move slide down", "move"),
            Self::DuplicateSlide => ("slide-duplicate", "Duplicate slide", "duplicate"),
            _ => return None,
        })
    }
}
pub fn automatic(_: &str, _: bool) -> Display { Display::Automatic }

/// The host supplies the actual labels, icons, selection targets and menus.
/// The plugin can arrange actions. It cannot supply a menu ID or run one.
pub enum LaunchAction { Create, Open, Plugin }
pub struct Launcher {
    pub actions: [LaunchAction; 3],
    pub count: u32,
}
type Launch = fn(&str, u32) -> Launcher;

/// The host supplies the title, completion control and route to the full
/// editor. These options expose no task values or calendar positions.
pub enum TaskTool {
    Description, Type, Status, Priority, Dates, Recurrence, Zone, Tags, Properties, History,
    Previous, Today, Next, Days(u16),
}
type TaskTools = fn(&str, u16) -> Vec<TaskTool>;
fn task_tools_tree(settings: &Value, tools: TaskTools) -> Result<String, String> {
    use TaskTool::*;
    let card = settings["card"].as_str().unwrap_or("full");
    let days = settings["window-days"].as_u64().unwrap_or(30).clamp(7, 730) as u16;
    let mut nodes = vec![json!({"id":"task-tools","parent":null,"kind":"column","props":{"gap":"small"}})];
    for tool in tools(card, days) {
        let id = match tool {
            Description => "show-description".into(), Type => "show-type".into(),
            Status => "show-status".into(), Priority => "show-priority".into(),
            Dates => "show-dates".into(), Recurrence => "show-recurrence".into(),
            Zone => "show-zone".into(), Tags => "show-tags".into(),
            Properties => "show-properties".into(), History => "show-history".into(),
            Previous => "previous".into(), Today => "today".into(), Next => "next".into(),
            Days(count) => format!("days-{}", count.clamp(7, 730)),
        };
        nodes.push(json!({"id":id,"parent":"task-tools","kind":"button",
            "props":{"action":id,"label":id,"size":"compact"}}));
    }
    Ok(json!({"version":4,"nodes":nodes}).to_string())
}

/// Numeric geometry only. Whole percentages are measured from the top
/// left. Tenko checks bounds, overlap and font sizes before using a plan.
pub enum EditorTool {
    Title(u8, u8, u8, u8, u8),
    Body(u8, u8, u8, u8, u8),
    Subtitle(u8, u8, u8, u8, u8),
    Blank,
    ColumnWidth(u16),
    EventMinutes(u16),
    /// Divide the indexed rectangle, keeping the left or top part. The
    /// other part becomes the next rectangle. No dashboard data is supplied.
    SplitRight(u8, u8),
    SplitBelow(u8, u8),
    CardLimit(u16),
    RowHeight(u16),
    StartMinute(u16),
}
/// Each call supplies only the matching surface's preference. It cannot
/// include a slide, cell, task, event or document identifier.
pub enum EditorSetting<'a> {
    NewSlide(&'a str),
    ColumnWidth(u16),
    EventMinutes(u16),
    Arrangement(&'a str, u8),
    CardLimit(u16),
    RowDensity(&'a str),
    StartMinute(u16),
}
type Editor = fn(EditorSetting<'_>) -> Vec<EditorTool>;

fn editor_tree(settings: &Value, surface: &str, editor: Editor) -> Result<String, String> {
    use EditorTool::*;
    let number = |key: &str| settings[key].as_u64()
        .and_then(|n| u16::try_from(n).ok()).ok_or("Invalid editor preference");
    let preference = match surface {
        "dashboard" => EditorSetting::Arrangement(
            settings["arrangement"].as_str().ok_or("Missing arrangement")?,
            number("arrange-split")?.clamp(25, 75) as u8,
        ),
        "presentations" => EditorSetting::NewSlide(settings["new-slide"].as_str().ok_or("Missing layout")?),
        "kanban" | "tables" => EditorSetting::ColumnWidth(number("column-width")?),
        "calendar" => EditorSetting::EventMinutes(number("event-minutes")?),
        _ => return Err("Unsupported editor".into()),
    };
    let mut tools = editor(preference);
    let max = if surface == "dashboard" { 63 } else { 5 };
    if !(1..=max).contains(&tools.len()) { return Err("Invalid editor plan".into()); }
    let mut alternate = None;
    match surface {
        "kanban" if settings.get("card-limit").is_some() =>
            tools.extend(editor(EditorSetting::CardLimit(number("card-limit")?))),
        "tables" if settings.get("row-density").is_some() =>
            tools.extend(editor(EditorSetting::RowDensity(settings["row-density"].as_str().ok_or("Missing density")?))),
        "calendar" if settings.get("start-hour").is_some() =>
            tools.extend(editor(EditorSetting::StartMinute(number("start-hour")?.saturating_mul(60)))),
        "presentations" => {
            if let Some(choice) = settings["alternate-slide"].as_str().filter(|v| *v != "off") {
                let other = editor(EditorSetting::NewSlide(choice));
                if !(1..=5).contains(&other.len()) { return Err("Invalid alternate layout".into()); }
                alternate = Some(tools.len());
                tools.extend(other);
            }
        }
        _ => {}
    }
    if tools.len() > 63 { return Err("Editor plan too large".into()); }
    let mut nodes = vec![json!({"id":"editor-tools","parent":null,"kind":"column","props":{"gap":"small"}})];
    for (index, tool) in tools.into_iter().enumerate() {
        let id = match tool {
            Title(x,y,w,h,pt) => format!("title-{x}-{y}-{w}-{h}-{pt}"),
            Body(x,y,w,h,pt) => format!("body-{x}-{y}-{w}-{h}-{pt}"),
            Subtitle(x,y,w,h,pt) => format!("subtitle-{x}-{y}-{w}-{h}-{pt}"),
            Blank => "blank".into(),
            ColumnWidth(px) => format!("column-{px}"),
            EventMinutes(minutes) => format!("minutes-{minutes}"),
            SplitRight(panel, percent) => format!("split-{index}-{panel}-right-{percent}"),
            SplitBelow(panel, percent) => format!("split-{index}-{panel}-below-{percent}"),
            CardLimit(n) => format!("limit-{n}"),
            RowHeight(px) => format!("row-{px}"),
            StartMinute(minutes) => format!("start-{minutes}"),
        };
        let id = if alternate.is_some_and(|at| index >= at) { format!("also-{id}") } else { id };
        nodes.push(json!({"id":id,"parent":"editor-tools","kind":"button",
            "props":{"action":id,"label":id,"size":"compact"}}));
    }
    Ok(json!({"version":4,"nodes":nodes}).to_string())
}

/// A template is a list of tokens from the appropriate editor vocabulary.
/// The editor alone creates files, allocates IDs and serializes contents.
type Document = fn(&str) -> &'static [&'static str];
fn document_tree(settings: &Value, document: Document) -> Result<String, String> {
    let mode = settings["new-document"].as_str().unwrap_or("standard");
    let parts = document(mode);
    if parts.is_empty() || parts.len() > 9 {
        return Err("No document starter for this choice".into());
    }
    let mut nodes = vec![json!({"id":"new-document","parent":null,"kind":"column","props":{"gap":"small"}})];
    for part in parts {
        let id = format!("part-{part}");
        nodes.push(json!({"id":id,"parent":"new-document","kind":"button",
            "props":{"action":id,"label":id,"size":"compact"}}));
    }
    Ok(json!({"version":4,"nodes":nodes}).to_string())
}

/// Physical bounds in percentages. No arbitrary module ID, note content or
/// serialized panel state is accepted. Only the desktop assigns identities.
pub enum Panel { Note, Clock }
pub struct Tile(pub Panel, pub u8, pub u8, pub u8, pub u8);
type Starter = fn(&str, u8) -> Vec<Tile>;

fn starter_tree(settings: &Value, layout: Starter) -> Result<String, String> {
    let mode = settings["starter"].as_str().unwrap_or("focus");
    let split = settings["starter-split"].as_u64().unwrap_or(65).clamp(25, 75) as u8;
    let tiles = layout(mode, split);
    if !(1..=8).contains(&tiles.len()) { return Err("Invalid panel count".into()); }
    let mut nodes = vec![json!({"id":"starter","parent":null,"kind":"column","props":{"gap":"small"}})];
    for (i, Tile(panel, left, top, right, bottom)) in tiles.into_iter().enumerate() {
        let (key, label) = match panel { Panel::Note => ("note", "Note"), Panel::Clock => ("clock", "Clock") };
        let id = format!("tile-{i}-{key}-{left}-{top}-{right}-{bottom}");
        nodes.push(json!({"id":id,"parent":"starter","kind":"button",
            "props":{"action":id,"label":label,"size":"compact"}}));
    }
    Ok(json!({"version":4,"nodes":nodes}).to_string())
}

fn launch_tree(settings: &Value, layout: Launch) -> Result<String, String> {
    let mode = settings["launcher"].as_str().unwrap_or("create");
    let count = settings["launch-count"].as_u64().unwrap_or(100).clamp(1, 100) as u32;
    let Launcher { actions, count } = layout(mode, count);
    let root = format!("new-tab-{}", count.clamp(1, 100));
    let mut nodes = vec![json!({"id":root,"parent":null,"kind":"column","props":{"gap":"small"}})];
    for action in actions {
        let (key, label) = match action {
            LaunchAction::Create => ("create", "Create File"),
            LaunchAction::Open => ("open", "Open File"),
            LaunchAction::Plugin => ("plugin", "Start Plugin"),
        };
        let id = format!("launch-{key}");
        nodes.push(json!({"id":id,"parent":root,"kind":"button",
            "props":{"label":label,"action":id,"size":"compact"}}));
    }
    Ok(json!({"version":4,"nodes":nodes}).to_string())
}

/// The host supplies only coarse, closed-vocabulary properties. A day is
/// relative to local today. Missing values stay unknown.
pub struct Row<'a> {
    pub source: &'a str,
    pub kind: &'a str,
    pub state: &'a str,
    pub due: Option<i32>,
    pub age: Option<i32>,
    pub priority: i32,
    pub tagged: bool,
    /// Only for an explicitly selected document outline.
    pub current: bool,
}
pub struct Group(pub i32, pub String, pub i32);
pub fn group(order: i32, title: impl Into<String>, rank: i32) -> Option<Group> {
    Some(Group(order, title.into(), rank))
}
pub type Project = fn(&str, &Row<'_>) -> Option<Group>;
impl Row<'_> {
    /// Date grids are joined to private days in the host. Supply one ranked
    /// group across the page so that even very distant tasks remain eligible.
    pub fn dated(&self, rank: i32) -> Option<Group> {
        if self.source == "tasks" && self.due.is_some() { group(0, "Scheduled", rank) } else { None }
    }
    pub fn day(&self) -> i32 { self.due.unwrap_or(i32::MAX) }
    pub fn recent(&self) -> i32 { self.age.unwrap_or(i32::MAX) }
    pub fn status(&self) -> (i32, &'static str) {
        match self.state {
            "active" => (1, "In progress"),
            "waiting" => (2, "Waiting"),
            "done" => (3, "Completed"),
            _ => (0, "Open"),
        }
    }
    pub fn deadline(&self) -> (i32, &'static str) {
        match self.due {
            None => (4, "Unscheduled"),
            Some(d) if d < 0 => (0, "Overdue"),
            Some(0) => (1, "Today"),
            Some(1..=6) => (2, "Next six days"),
            _ => (3, "Later"),
        }
    }
    pub fn importance(&self) -> (i32, &'static str) {
        match self.priority {
            3.. => (0, "High priority"),
            2 => (1, "Medium priority"),
            1 => (2, "Low priority"),
            _ => (3, "Unprioritized"),
        }
    }
}

pub fn render(raw: &str, config: &str, project: Project) -> Result<String, String> {
    render_with(raw, config, project, automatic, &[])
}

pub fn render_with(raw: &str, config: &str, project: Project,
    display: fn(&str, bool) -> Display, controls: &[Control]) -> Result<String, String> {
    render_widget(raw, config, project, display, controls, None, None, None, None)
}

#[doc(hidden)]
pub fn render_widget(raw: &str, config: &str, project: Project,
    display: fn(&str, bool) -> Display, controls: &[Control],
    launcher: Option<Launch>, starter: Option<Starter>, task_tools: Option<TaskTools>,
    document: Option<Document>) -> Result<String, String> {
    render_editor_widget(raw, config, project, display, controls, launcher, starter, task_tools, document, None)
}

#[doc(hidden)]
pub fn render_editor_widget(raw: &str, config: &str, project: Project,
    display: fn(&str, bool) -> Display, controls: &[Control],
    launcher: Option<Launch>, starter: Option<Starter>, task_tools: Option<TaskTools>,
    document: Option<Document>, editor: Option<Editor>) -> Result<String, String> {
    render_scoped_widget(raw, config, project, display, controls, launcher, starter, task_tools, document, editor, None)
}

#[doc(hidden)]
pub fn render_scoped_widget(raw: &str, config: &str, project: Project,
    display: fn(&str, bool) -> Display, controls: &[Control],
    launcher: Option<Launch>, starter: Option<Starter>, task_tools: Option<TaskTools>,
    document: Option<Document>, editor: Option<Editor>, inbox_project: Option<Project>) -> Result<String, String> {
    render_workspace(raw, config, None, Some((project, display, controls)), Hooks {
        launcher, starter, task_tools, document, editor, inbox: inbox_project,
    })
}

#[doc(hidden)]
pub type PanelLayout<'a> = (Project, fn(&str, bool) -> Display, &'a [Control]);

#[doc(hidden)]
pub fn render_view_widget(raw: &str, config: &str, views: Views, panel: Option<PanelLayout<'_>>, h: Hooks) -> Result<String, String> {
    render_workspace(raw, config, Some(views), panel, h)
}

fn render_workspace(raw: &str, config: &str, views: Option<Views>, panel: Option<PanelLayout<'_>>, h: Hooks) -> Result<String, String> {
    let Hooks { launcher, starter, task_tools, document, editor, inbox: inbox_project } = h;
    let props: Value = serde_json::from_str(raw).map_err(|_| "Invalid view properties")?;
    let manifest: Value = serde_json::from_str(config).map_err(|_| "Invalid view configuration")?;
    let data = &props["workspace"];
    let settings = &props["settings"];
    if data["context"] == "editor-view" {
        if data["surface"] != manifest["contributes"]["workspace"]["surface"] || !data["rows"].is_null()
            || data["editorView"].as_u64().unwrap_or(0) < EDITOR_VIEW {
            return Err("Editor views receive settings only".into());
        }
        let editors = data["editors"].as_array().ok_or("Missing editor keys")?;
        return editor_view_tree(views.ok_or("No editor view")?, props["settings"]["editor-view"].as_str().unwrap_or(""), editors);
    }
    if data["context"] == "editor-tools" {
        if data["surface"] != manifest["contributes"]["workspace"]["surface"] || !data["rows"].is_null() {
            return Err("Editor tools receive settings only".into());
        }
        return editor_tree(settings, data["surface"].as_str().ok_or("Missing surface")?, editor.ok_or("No editor tools")?);
    }
    if data["context"] == "new-document" {
        if data["surface"] != manifest["contributes"]["workspace"]["surface"] || !data["rows"].is_null() {
            return Err("New documents use this editor's settings only".into());
        }
        return document_tree(settings, document.ok_or("No template")?);
    }
    if data["context"] == "task-tools" {
        if data["surface"] != "tasks" || !data["rows"].is_null() {
            return Err("Task tools cannot receive records".into());
        }
        return task_tools_tree(settings, task_tools.ok_or("No task tools")?);
    }
    if data["context"] == "starter" {
        if data["surface"] != "dashboard" || !data["rows"].is_null() {
            return Err("A dashboard starter cannot receive records".into());
        }
        return starter_tree(settings, starter.ok_or("No dashboard starter")?);
    }
    if data["context"] == "launcher" {
        if data["surface"] != "recent" || !data["rows"].is_null() {
            return Err("A launcher cannot receive document data".into());
        }
        return launch_tree(settings, launcher.ok_or("No launcher")?);
    }
    let (project, display, controls) = panel.ok_or("This editor has no panel")?;
    let fields = manifest["contributes"]["settings"]["fields"].as_array().ok_or("Missing settings")?;
    let outline = data["context"] == "outline";
    let tags = data["context"] == "tags";
    let inbox = data["context"] == "inbox";
    let project = if inbox {
        if data["surface"] != "notes" || manifest["contributes"]["workspace"]["surface"] != "notes" {
            return Err("The inbox requires a Notes view".into());
        }
        inbox_project.ok_or("No inbox layout")?
    } else { project };
    let field = if outline { "outline" } else if tags { "tags" } else if inbox { "inbox" } else { "layout" };
    let layout = fields.iter().find(|f| f["id"] == field).ok_or("Missing layout")?;
    let modes = layout["options"].as_array().ok_or("Expected a layout menu")?;
    let supported = data["presentation"] == 1;
    let date_grid = supported && data["dateGrid"] == 1 && !outline;
    // A saved grid mode may be opened by a host predating date grids.
    // Omit unsupported choices and fall back without changing the preference.
    let modes: Vec<&Value> = modes.iter().filter(|option| {
        date_grid || !matches!(display(option["value"].as_str().unwrap_or(""), outline), Display::Week | Display::Month)
    }).collect();
    let selected = data["mode"].as_str().or_else(|| settings[field].as_str());
    let mode = [selected, layout["default"].as_str()].into_iter().flatten()
        .find(|m| modes.iter().any(|option| option["value"] == *m))
        .or_else(|| modes.first()?.get("value")?.as_str()).ok_or("No compatible layout")?;
    let root = if supported { display(mode, outline).root() } else { "workspace" };
    // Only the host knows actual board columns and calendar days. It caps
    // each group after joining. Outlines retain the whole page.
    let limit = if outline || matches!(root, "workspace-columns" | "workspace-week" | "workspace-month") { 100 }
        else { settings["limit"].as_u64().unwrap_or(24).clamp(1,100) as usize };
    let mut nodes = vec![
        json!({"id":root,"parent":null,"kind":"column","props":{"gap":"small"}}),
        json!({"id":"modes","parent":root,"kind":"row","props":{"wrap":true}}),
    ];
    for option in modes {
        let id = format!("mode-{}",option["value"].as_str().ok_or("Invalid mode")?);
        nodes.push(json!({"id":id,"parent":"modes","kind":"button",
            "props":{"action":id,"label":option["label"],"size":"compact","disabled":option["value"] == mode}}));
    }
    if supported {
        let edits = settings["quick-edits"].as_str().unwrap_or("both");
        let actions = settings["outline-actions"].as_str().unwrap_or("all");
        // Earlier hosts do not advertise row tools. Keep their original
        // response, including their edit controls and grouping behavior.
        if data["rowTools"] == 1 {
            let mut card = vec!["title"];
            match settings["card-view"].as_str() {
                Some("compact") => {}
                Some("review") => card.extend(controls.iter().filter_map(Control::card_field)),
                _ => card.push("detail"),
            }
            nodes.push(json!({"id":"workspace-card","parent":"modes","kind":"text",
                "props":{"text":card.join(" "),"lines":1}}));
            if data["taskEdits"] == 1 && settings["date-choices"] == true
                && matches!(edits, "all" | "both" | "date")
                && controls.iter().any(|c| matches!(c, Control::TaskDueDate)) {
                let choices: Vec<_> = controls.iter().filter_map(Control::date_choice).collect();
                if !choices.is_empty() {
                    nodes.push(json!({"id":"workspace-dates","parent":"modes","kind":"text",
                        "props":{"text":choices.join(" "),"lines":1}}));
                }
            }
        }
        // Choose gestures by presentation. No date, column or record key is
        // ever sent back to the guest. A drop requests a local review only.
        if data["targets"] == 1 && data["taskEdits"] == 1 {
            let columns = root == "workspace-columns";
            let days = matches!(root, "workspace-week" | "workspace-month");
            let actions = settings["card-actions"].as_str().unwrap_or("buttons");
            let mut targets = Vec::new();
            if columns && controls.iter().any(|c| matches!(c, Control::EmptyColumns)) {
                targets.push("empty");
            }
            if matches!(actions, "move" | "full")
                && ((columns && controls.iter().any(|c| matches!(c, Control::ColumnMove))
                    && controls.iter().any(|c| matches!(c, Control::MoveCard)))
                || (days && matches!(edits, "all" | "both" | "date")
                    && controls.iter().any(|c| matches!(c, Control::DayMove))
                    && controls.iter().any(|c| matches!(c, Control::TaskDueDate)))) {
                targets.push("move");
            }
            if matches!(actions, "add" | "full") && edits == "all" && data["taskCreate"] == 1
                && controls.iter().any(|c| matches!(c, Control::TaskCreate))
                && ((columns && controls.iter().any(|c| matches!(c, Control::ColumnAdd)))
                || (days && controls.iter().any(|c| matches!(c, Control::DayAdd)))) {
                targets.push("add");
            }
            if !targets.is_empty() {
                nodes.push(json!({"id":"workspace-targets","parent":"modes","kind":"text",
                    "props":{"text":targets.join(" "),"lines":1}}));
            }
        }
        for control in controls {
            if let Some((name, label, group)) = control.outline() {
                if matches!(group, "add" | "present") && data["editorTools"] != 1 { continue; }
                // Hosts advertising only single-row tools reject unknown
                // actions. They keep the old tree and their existing gestures.
                if matches!(control, Control::ColumnGroup | Control::SlideOrder) && data["outlineGroups"] != 1 { continue; }
                if outline && data["outlineTools"] == 1 && (actions == "all" || actions == group) {
                    let id = format!("offer-outline-{name}");
                    nodes.push(json!({"id":id,"parent":"modes","kind":"button",
                        "props":{"action":id,"label":label,"size":"compact"}}));
                }
                continue;
            }
            match control {
                Control::MoveCard => nodes.push(json!({"id":"offer-move-card","parent":"modes","kind":"button",
                    "props":{"action":"offer-move-card","label":"Move card","size":"compact"}})),
                Control::NoteCapture if inbox && data["noteCapture"] == 1 && settings["capture"] != false =>
                    nodes.push(json!({"id":"offer-note-capture","parent":"modes","kind":"button",
                        "props":{"action":"offer-note-capture","label":"New Quick Note","size":"compact"}})),
                Control::TaskCreate if data["taskCreate"] == 1 && edits == "all" =>
                    nodes.push(json!({"id":"offer-task-create","parent":"modes","kind":"button",
                        "props":{"action":"offer-task-create","label":"New vault task","size":"compact"}})),
                Control::TaskStatus if data["taskStatus"] == 1 && matches!(edits, "all" | "status") =>
                    nodes.push(json!({"id":"offer-task-status","parent":"modes","kind":"button",
                        "props":{"action":"offer-task-status","label":"Set status","size":"compact"}})),
                Control::TaskPriority if matches!(edits, "all" | "both" | "priority") => nodes.push(json!({"id":"offer-task-priority","parent":"modes","kind":"button",
                    "props":{"action":"offer-task-priority","label":"Set priority","size":"compact"}})),
                Control::TaskDueDate if data["taskEdits"] == 1 && matches!(edits, "all" | "both" | "date") =>
                    nodes.push(json!({"id":"offer-task-due-date","parent":"modes","kind":"button",
                        "props":{"action":"offer-task-due-date","label":"Set due date","size":"compact"}})),
                _ => {}
            }
        }
    }
    let mut groups: BTreeMap<(i32, String), Vec<(i32, usize)>> = BTreeMap::new();
    if let Some(rows) = data["rows"].as_array() {
        for (index, v) in rows.iter().take(256).enumerate() {
            let text = |key: &str| v[key].as_str().unwrap_or("");
            let number = |key: &str| v[key].as_i64().and_then(|n| i32::try_from(n).ok());
            let row = Row {
                source: text("source"), kind: text("kind"), state: text("state"),
                due: number("due"), age: number("age"), priority: number("priority").unwrap_or(0),
                tagged: v["tagged"].as_bool().unwrap_or(false),
                current: outline && v["current"] == true,
            };
            if outline != (row.source == "outline") { return Err("Mixed workspace scopes".into()); }
            if inbox && (row.source != "index" || row.kind != "Note") {
                return Err("Invalid inbox row".into());
            }
            if tags && (row.source != "metadata" || !matches!(row.kind, "Tags" | "Tag groups")) {
                return Err("Invalid tag category".into());
            }
            if row.source == "tasks" && row.state == "done" && settings["completed"] == false { continue; }
            if let Some(Group(order, title, rank)) = project(mode, &row) {
                groups.entry((order,title)).or_default().push((rank,index));
            }
        }
    }
    for (n, ((_, title), mut rows)) in groups.into_iter().take(36).enumerate() {
        let section = format!("group-{n}");
        rows.sort_unstable();
        nodes.push(json!({"id":section,"parent":root,"kind":"column","props":{"gap":"small"}}));
        nodes.push(json!({"id":format!("title-{n}"),"parent":section,"kind":"text",
            "props":{"text":title,"lines":1}}));
        for (_, index) in rows.into_iter().take(limit) {
            let id = format!("item-{index}");
            nodes.push(json!({"id":id,"parent":section,"kind":"button",
                "props":{"action":id,"label":"View item","size":"compact"}}));
        }
    }
    Ok(json!({"version":4,"nodes":nodes}).to_string())
}

/// Editor views (0.19.0). A view arranges one of Tenko's own editors: which of
/// its parts show and in what order, the details each record shows, the order
/// of its commands and its density. Tenko draws every part from its own
/// records and runs every command. The request carries only the `editor-view`
/// setting and the editor keys this desktop can arrange. A view with a
/// `Kind::Canvas` part arranges the chrome around a grid, deck or show. Any
/// other view arranges a list in the panel view grammar.
pub const EDITOR_VIEW: u64 = 1;
pub enum Kind { Summary, Records, Form, Canvas, Bar, List, Pane }

/// A command id, a short caption shown after Tenko's own label and a public
/// icon. Empty strings keep Tenko's label and glyph. An icon needs a caption.
/// In a bar, `BREAK` starts the next tool group.
pub struct Slot(pub &'static str, pub &'static str, pub &'static str);
pub const BREAK: Slot = Slot("", "", "");

/// One section of a list or one region of a chrome, in display order.
pub struct Part {
    pub id: &'static str,
    pub kind: Kind,
    /// Grouping levels of a record section, outermost first.
    pub groups: &'static [&'static str],
    /// Details as (field, caption): a record section's own columns, a form's
    /// fields or a list region's details, in order.
    pub fields: &'static [(&'static str, &'static str)],
    /// Decision slots of a record row or a form. Negatives are always drawn first.
    pub negative: &'static [Slot],
    pub affirmative: &'static [Slot],
    /// Neutral tools of a record row, a form, a list region or a bar.
    pub tools: &'static [Slot],
}
impl Part {
    pub const fn of(id: &'static str, kind: Kind) -> Part {
        Part { id, kind, groups: &[], fields: &[], negative: &[], affirmative: &[], tools: &[] }
    }
}
pub struct EditorView {
    pub compact: bool,
    /// The editor's own commands (its header or action bar), in order.
    pub tools: &'static [Slot],
    /// A list's details after each record's name, as (field, caption).
    pub columns: &'static [(&'static str, &'static str)],
    pub parts: &'static [Part],
}
/// Called once per requested editor key with the `editor-view` choice.
/// `None` keeps Tenko's standard editor.
pub type Views = fn(&str, &str) -> Option<&'static EditorView>;

#[doc(hidden)]
pub struct Hooks {
    pub launcher: Option<Launch>, pub starter: Option<Starter>, pub task_tools: Option<TaskTools>,
    pub document: Option<Document>, pub editor: Option<Editor>, pub inbox: Option<Project>,
}
impl Hooks {
    pub const NONE: Hooks = Hooks { launcher: None, starter: None, task_tools: None, document: None, editor: None, inbox: None };
}

fn put(nodes: &mut Vec<Value>, id: String, parent: &str, kind: &str, props: Value) -> String {
    nodes.push(json!({"id":id,"parent":parent,"kind":kind,"props":props}));
    id
}
fn slot(nodes: &mut Vec<Value>, parent: &str, at: &str, s: &Slot, decision: &str) {
    let Slot(action, caption, icon) = s;
    let label = if caption.is_empty() { action } else { caption };
    let mut props = json!({"action":action,"label":label});
    if !caption.is_empty() { props["iconOnly"] = json!(true); }
    if !caption.is_empty() && !icon.is_empty() { props["icon"] = json!(icon); }
    if !decision.is_empty() { props["decision"] = json!(decision); }
    put(nodes, format!("{at}.{action}"), parent, "button", props);
}
fn texts(nodes: &mut Vec<Value>, parent: &str, fields: &[(&str, &str)]) {
    for (field, caption) in fields { put(nodes, format!("{parent}.{field}"), parent, "text", json!({"text":caption})); }
}
fn lanes(nodes: &mut Vec<Value>, row: &str, p: &Part) {
    if !p.negative.is_empty() || !p.affirmative.is_empty() {
        let lane = put(nodes, format!("{row}.actions"), row, "actions", json!({}));
        for s in p.negative { slot(nodes, &lane, row, s, "negative"); }
        for s in p.affirmative { slot(nodes, &lane, row, s, "affirmative"); }
    }
    if !p.tools.is_empty() {
        let lane = put(nodes, format!("{row}.tools"), row, "row", json!({}));
        for s in p.tools { slot(nodes, &lane, row, s, ""); }
    }
}

/// One `tools` row with each editor's command lane, then one root per editor.
fn editor_view_tree(views: Views, choice: &str, editors: &[Value]) -> Result<String, String> {
    let (mut head, mut nodes) = (Vec::new(), Vec::new());
    for e in editors.iter().filter_map(Value::as_str) {
        let Some(v) = views(e, choice) else { continue };
        if !v.tools.is_empty() {
            let lane = put(&mut head, format!("tools.{e}"), "tools", "row", json!({}));
            for s in v.tools { slot(&mut head, &lane, &lane, s, ""); }
        }
        let density = if v.compact { json!({"token":"compact"}) } else { json!({}) };
        nodes.push(json!({"id":e,"parent":null,"kind":"column","props":density}));
        if !v.parts.iter().any(|p| matches!(p.kind, Kind::Canvas)) {
            let columns = put(&mut nodes, format!("{e}.columns"), e, "row", json!({}));
            texts(&mut nodes, &columns, v.columns);
        }
        for p in v.parts {
            let id = format!("{e}.{}", p.id);
            match p.kind {
                Kind::Summary | Kind::Canvas | Kind::Pane => { put(&mut nodes, id, e, "row", json!({})); }
                Kind::Records => {
                    put(&mut nodes, id.clone(), e, "column", json!({}));
                    if !p.fields.is_empty() {
                        let columns = put(&mut nodes, format!("{id}.columns"), &id, "row", json!({}));
                        texts(&mut nodes, &columns, p.fields);
                    }
                    for g in p.groups { put(&mut nodes, format!("{id}.by-{g}"), &id, "row", json!({})); }
                    let row = put(&mut nodes, format!("{id}.row"), &id, "row", json!({}));
                    lanes(&mut nodes, &row, p);
                }
                Kind::Form => {
                    put(&mut nodes, id.clone(), e, "column", json!({}));
                    texts(&mut nodes, &id, p.fields);
                    lanes(&mut nodes, &id, p);
                }
                Kind::List => {
                    put(&mut nodes, id.clone(), e, "row", json!({}));
                    texts(&mut nodes, &id, p.fields);
                    for s in p.tools { slot(&mut nodes, &id, &id, s, ""); }
                }
                Kind::Bar => {
                    put(&mut nodes, id.clone(), e, "row", json!({}));
                    let (mut n, mut group) = (0, put(&mut nodes, format!("{id}.g0"), &id, "row", json!({})));
                    for s in p.tools {
                        if !s.0.is_empty() { slot(&mut nodes, &group, &id, s, ""); continue; }
                        n += 1;
                        group = put(&mut nodes, format!("{id}.g{n}"), &id, "row", json!({}));
                    }
                }
            }
        }
    }
    if !head.is_empty() { head.insert(0, json!({"id":"tools","parent":null,"kind":"row","props":{}})); }
    head.extend(nodes);
    Ok(json!({"version":4,"nodes":head}).to_string())
}
