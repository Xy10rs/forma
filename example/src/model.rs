use crate::i18n::{in_language, tr};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const PROJECT_VERSION: u8 = 7;
pub const MAX_TREE_DEPTH: usize = 32;

fn enabled_by_default() -> bool {
    true
}

/// Object identities survive edits, saves and graph rearrangement.
pub fn new_object_id() -> String {
    crate::app_data::new_data_id().replacen("app-", "object-", 1)
}

fn legacy_language() -> String {
    "ru".into()
}

#[cfg(test)]
mod studio_tests {
    use super::*;
    use crate::app_data::{ValueKind, Variable};

    fn design() -> Project {
        let mut project = Project::new_in(1, false, "en");
        for (name, kind, initial) in [
            ("title", ValueKind::Text, serde_json::json!("Hello")),
            ("show", ValueKind::Boolean, serde_json::json!(true)),
            ("amount", ValueKind::Number, serde_json::json!(4)),
            ("tasks", ValueKind::List, serde_json::json!([])),
        ] {
            project.variables.push(Variable {
                name: name.into(),
                kind,
                initial,
                persistent: true,
            });
        }
        let page = &mut project.pages[0];
        page.layout_mode = 1;
        for kind in [29, 9, 1, 2, 34] {
            page.add(kind, 0., 0., DEFAULT[kind]);
        }
        let root = page.nodes[0].id.clone();
        for index in 1..5 {
            page.set_parent(index, &root).unwrap();
        }
        page.nodes[1].bindings.push(PropertyBinding {
            property: PropertyKind::Value,
            variable: "title".into(),
            two_way: true,
        });
        page.nodes[4].bindings.push(PropertyBinding {
            property: PropertyKind::Value,
            variable: "show".into(),
            two_way: true,
        });
        let output = page.nodes[3].id.clone();
        let input = page.nodes[1].id.clone();
        page.nodes[2].actions.push(ActionRule {
            event: EventKind::Click,
            action: ActionKind::SetText,
            target: output,
            source: ValueSource::Widget,
            value: input,
        });
        project
    }

    fn round_trip(project: &Project) -> Result<Project, String> {
        Project::parse(&serde_json::to_string(project).unwrap())
    }

    #[test]
    fn legacy_formats_get_stable_ids_and_preserve_signal_language_and_flow_order() {
        for version in 1..=6 {
            let mut original = Project::new_in(1, true, "ru");
            original.pages[0].layout_mode = 1;
            original.pages[0].nodes[0].layout.top = 400;
            original.pages[0].nodes[1].layout.top = 100;
            original.pages[0].nodes[2].layout.top = 200;
            let mut value = serde_json::to_value(&original).unwrap();
            value["version"] = version.into();
            value.as_object_mut().unwrap().remove("components");
            for page in value["pages"].as_array_mut().unwrap() {
                page.as_object_mut().unwrap().remove("id");
                for node in page["nodes"].as_array_mut().unwrap() {
                    for key in [
                        "id", "name", "parent", "visible", "enabled", "actions", "bindings",
                    ] {
                        node.as_object_mut().unwrap().remove(key);
                    }
                    for key in ["spacing", "padding", "columns", "expand", "order"] {
                        node["layout"].as_object_mut().unwrap().remove(key);
                    }
                }
            }
            let imported = Project::parse(&value.to_string()).unwrap();
            assert_eq!(imported.version, PROJECT_VERSION);
            assert_eq!(imported.language, "ru");
            assert_eq!(imported.data_id, original.data_id);
            assert_eq!(imported.pages[0].links, original.pages[0].links);
            assert!(
                imported.pages[0]
                    .nodes
                    .iter()
                    .all(|node| node.visible && node.enabled)
            );
            assert_eq!(round_trip(&imported).unwrap(), imported);
            assert_eq!(
                imported.pages[0].children(""),
                if version == 1 { [0, 1, 2] } else { [1, 2, 0] }
            );
        }
    }

    #[test]
    fn format_seven_rejects_missing_duplicate_and_foreign_object_identities() {
        let original = design();
        assert_eq!(round_trip(&original).unwrap(), original);
        let mut bad = original.clone();
        bad.pages[0].id.clear();
        assert!(round_trip(&bad).is_err());
        bad = original.clone();
        bad.pages[0].nodes[0].id.clear();
        assert!(round_trip(&bad).is_err());
        bad = original.clone();
        bad.pages[0].nodes[1].id = bad.pages[0].nodes[2].id.clone();
        assert!(round_trip(&bad).is_err());
        bad = original.clone();
        bad.pages.push(bad.pages[0].clone());
        assert!(round_trip(&bad).is_err());
        bad = original.clone();
        bad.pages[0].nodes[1].parent = "missing-parent".into();
        assert!(round_trip(&bad).is_err());
        bad = original.clone();
        bad.pages[0].nodes[1].parent = bad.pages[0].nodes[2].id.clone();
        assert!(round_trip(&bad).is_err());
    }

    #[test]
    fn reparent_reorder_and_depth_validation_are_atomic_and_keep_graph_indices() {
        let mut project = design();
        let page = &mut project.pages[0];
        page.connect(2, 3).unwrap();
        let links = page.links.clone();
        let identities: Vec<_> = page.nodes.iter().map(|node| node.id.clone()).collect();
        page.move_before(4, Some(1)).unwrap();
        assert_eq!(page.children(&page.nodes[0].id), [4, 1, 2, 3]);
        assert_eq!(page.links, links);
        assert_eq!(
            page.nodes
                .iter()
                .map(|node| node.id.clone())
                .collect::<Vec<_>>(),
            identities
        );
        let row = page.add(30, 0., 0., "Row");
        page.set_parent(row, &page.nodes[0].id.clone()).unwrap();
        let before = page.clone();
        assert!(page.set_parent(0, &page.nodes[row].id.clone()).is_err());
        assert_eq!(*page, before);
        assert!(page.move_before(1, Some(0)).is_err());
        assert_eq!(*page, before);
        let mut deep = Page::default();
        let mut parent = String::new();
        for _ in 0..=MAX_TREE_DEPTH {
            let index = deep.add(29, 0., 0., "Container");
            deep.set_parent(index, &parent).unwrap();
            parent = deep.nodes[index].id.clone();
        }
        let extra = deep.add(2, 0., 0., "Too deep");
        let before = deep.clone();
        assert!(deep.set_parent(extra, &parent).is_err());
        assert_eq!(deep, before);
    }

    #[test]
    fn deleting_subtrees_and_screens_prunes_cross_screen_behavior() {
        let mut project = design();
        let target = project.pages[0].nodes[3].id.clone();
        let source = project.pages[0].nodes[1].id.clone();
        let page_id = project.pages[0].id.clone();
        let mut other = Page::default();
        let button = other.add(1, 0., 0., "Update");
        other.nodes[button].actions = vec![
            ActionRule {
                event: EventKind::Click,
                action: ActionKind::SetText,
                target,
                source: ValueSource::Widget,
                value: source,
            },
            ActionRule {
                event: EventKind::Click,
                action: ActionKind::Navigate,
                target: page_id,
                ..Default::default()
            },
        ];
        project.pages.push(other);
        assert!(round_trip(&project).is_ok());
        project.remove_node(0, 0);
        assert!(project.pages[0].nodes.is_empty());
        assert_eq!(project.pages[1].nodes[0].actions.len(), 1);
        project.remove_page(0).unwrap();
        assert!(project.pages[0].nodes[0].actions.is_empty());
        assert!(round_trip(&project).is_ok());
        let before = project.clone();
        assert!(project.remove_page(0).is_err());
        assert_eq!(project, before);
    }

    #[test]
    fn action_and_binding_validation_checks_semantics_and_reference_types() {
        let original = design();
        let mut bad = original.clone();
        bad.pages[0].nodes[2].actions[0].event = EventKind::Submit;
        assert!(round_trip(&bad).is_err());
        bad = original.clone();
        bad.pages[0].nodes[2].actions[0].target = bad.pages[0].nodes[0].id.clone();
        assert!(round_trip(&bad).is_err());
        bad = original.clone();
        bad.pages[0].nodes[2].actions[0].source = ValueSource::Variable;
        bad.pages[0].nodes[2].actions[0].value = "undefined".into();
        assert!(round_trip(&bad).is_err());
        bad = original.clone();
        bad.pages[0].nodes[2].actions[0] = ActionRule {
            event: EventKind::Click,
            action: ActionKind::SetVisible,
            target: bad.pages[0].nodes[3].id.clone(),
            source: ValueSource::Literal,
            value: "perhaps".into(),
        };
        assert!(round_trip(&bad).is_err());
        bad = original.clone();
        bad.pages[0].nodes[4].bindings[0].variable = "title".into();
        assert!(round_trip(&bad).is_err());
        bad = original.clone();
        bad.pages[0].nodes[3].bindings.push(PropertyBinding {
            property: PropertyKind::Text,
            variable: "title".into(),
            two_way: true,
        });
        assert!(round_trip(&bad).is_err());
        bad = original.clone();
        let duplicate = bad.pages[0].nodes[1].bindings[0].clone();
        bad.pages[0].nodes[1].bindings.push(duplicate);
        assert!(round_trip(&bad).is_err());
        bad = original.clone();
        bad.pages[0].nodes[2].actions[0] = ActionRule {
            event: EventKind::Click,
            action: ActionKind::AppendRecord,
            target: "tasks".into(),
            source: ValueSource::Widget,
            value: bad.pages[0].nodes[1].id.clone(),
        };
        assert!(round_trip(&bad).is_ok());
        bad.pages[0].nodes[2].actions[0].target = "title".into();
        assert!(round_trip(&bad).is_err());
    }

    #[test]
    fn duplicate_screen_remaps_internal_actions_and_navigation_but_keeps_variables() {
        let mut project = design();
        let source = project.pages[0].clone();
        project.pages[0].nodes[2].actions.push(ActionRule {
            event: EventKind::Click,
            action: ActionKind::Navigate,
            target: source.id.clone(),
            ..Default::default()
        });
        let index = project.duplicate_page(0).unwrap();
        let copy = &project.pages[index];
        assert_ne!(copy.id, source.id);
        assert_ne!(copy.nodes[0].id, source.nodes[0].id);
        assert_eq!(copy.nodes[1].parent, copy.nodes[0].id);
        assert_eq!(copy.nodes[2].actions[0].target, copy.nodes[3].id);
        assert_eq!(copy.nodes[2].actions[0].value, copy.nodes[1].id);
        assert_eq!(copy.nodes[2].actions[1].target, copy.id);
        assert_eq!(copy.nodes[1].bindings, source.nodes[1].bindings);
        assert_eq!(round_trip(&project).unwrap(), project);
    }

    #[test]
    fn new_widgets_and_containers_have_bounded_valid_properties_and_ports() {
        let mut project = Project::new_in(1, false, "en");
        for kind in 29..BLOCKS.len() {
            project.pages[0].add(kind, 0., 0., DEFAULT[kind]);
            assert!(block_visible(kind));
            assert!(!block_help(kind).is_empty());
            assert!(!block_icon(kind).is_empty());
        }
        assert!(round_trip(&project).is_ok());
        for kind in [29, 30, 31, 32, 39] {
            assert!(block_container(kind));
        }
        let mut bad = project.clone();
        bad.pages[0].nodes[0].layout.columns = 0;
        assert!(round_trip(&bad).is_err());
        bad = project.clone();
        bad.pages[0].nodes[6].config.step = 0.;
        assert!(round_trip(&bad).is_err());
        bad = project.clone();
        bad.pages[0].nodes[12].config.url = "file:///etc/passwd".into();
        assert!(round_trip(&bad).is_err());
        assert!(valid_link_url("https://example.org/help?from=studio"));
        assert!(!valid_link_url("https:///missing-host"));
        assert!(!valid_link_url("https://example.org/\n"));
        let mut page = Page::default();
        page.add(34, 0., 0., "Check");
        page.add(40, 0., 0., "Busy");
        page.connect(0, 1).unwrap();
        assert_eq!(page.propagate(0, "true".into()), [(1, "true".into())]);
    }
}

pub fn switch_value(language: &str, enabled: bool) -> &str {
    in_language(language, if enabled { "Да" } else { "Нет" })
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Project {
    pub version: u8,
    #[serde(default = "legacy_language")]
    pub language: String,
    pub name: String,
    pub kind: usize,
    pub pages: Vec<Page>,
    #[serde(default)]
    pub variables: Vec<crate::app_data::Variable>,
    #[serde(default)]
    pub data_id: String,
    #[serde(default)]
    pub components: Vec<Component>,
}

/// Reusable, independent design snapshots. Inserting one creates fresh object IDs.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Component {
    pub id: String,
    pub name: String,
    pub page: Page,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    #[default]
    Click,
    Change,
    Submit,
    Open,
}
impl EventKind {
    pub const ALL: [Self; 4] = [Self::Click, Self::Change, Self::Submit, Self::Open];
    pub fn label(self) -> &'static str {
        match self {
            Self::Click => "Click",
            Self::Change => "Value changes",
            Self::Submit => "Submit",
            Self::Open => "Screen opens",
        }
    }
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ValueSource {
    #[default]
    Event,
    Literal,
    Widget,
    Variable,
}
impl ValueSource {
    pub const ALL: [Self; 4] = [Self::Event, Self::Literal, Self::Widget, Self::Variable];
    pub fn label(self) -> &'static str {
        match self {
            Self::Event => "Event value",
            Self::Literal => "Fixed value",
            Self::Widget => "Object value",
            Self::Variable => "Application variable",
        }
    }
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    #[default]
    SetText,
    SetValue,
    SetVisible,
    SetEnabled,
    ToggleVisible,
    WriteVariable,
    AppendRecord,
    Clear,
    Navigate,
    Notify,
    CopyText,
    Emit,
}
impl ActionKind {
    pub const ALL: [Self; 12] = [
        Self::SetText,
        Self::SetValue,
        Self::SetVisible,
        Self::SetEnabled,
        Self::ToggleVisible,
        Self::WriteVariable,
        Self::AppendRecord,
        Self::Clear,
        Self::Navigate,
        Self::Notify,
        Self::CopyText,
        Self::Emit,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::SetText => "Set text",
            Self::SetValue => "Set value",
            Self::SetVisible => "Set visibility",
            Self::SetEnabled => "Set enabled",
            Self::ToggleVisible => "Toggle visibility",
            Self::WriteVariable => "Write variable",
            Self::AppendRecord => "Add record",
            Self::Clear => "Clear object",
            Self::Navigate => "Open screen",
            Self::Notify => "Show notification",
            Self::CopyText => "Copy text",
            Self::Emit => "Send signal",
        }
    }
    pub fn targets_widget(self) -> bool {
        matches!(
            self,
            Self::SetText
                | Self::SetValue
                | Self::SetVisible
                | Self::SetEnabled
                | Self::ToggleVisible
                | Self::Clear
                | Self::Emit
        )
    }
    pub fn uses_value(self) -> bool {
        !matches!(self, Self::ToggleVisible | Self::Clear | Self::Navigate)
    }
}

#[derive(Clone, Default, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct ActionRule {
    pub event: EventKind,
    pub action: ActionKind,
    /// Object ID, variable name, or screen ID, according to the action.
    pub target: String,
    pub source: ValueSource,
    /// Literal text, object ID, or variable name, according to the source.
    pub value: String,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PropertyKind {
    #[default]
    Text,
    Value,
    Visible,
    Enabled,
}
impl PropertyKind {
    pub const ALL: [Self; 4] = [Self::Text, Self::Value, Self::Visible, Self::Enabled];
    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "Text",
            Self::Value => "Value",
            Self::Visible => "Visible",
            Self::Enabled => "Enabled",
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct PropertyBinding {
    pub property: PropertyKind,
    pub variable: String,
    pub two_way: bool,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Outlet {
    #[default]
    Value,
    Yes,
    No,
    Error,
}
impl Outlet {
    pub fn label(self) -> &'static str {
        match self {
            Self::Value => "Value",
            Self::Yes => "Yes",
            Self::No => "No",
            Self::Error => "Error",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Inlet {
    #[default]
    Value,
    A,
    B,
    Run,
}
impl Inlet {
    pub fn label(self) -> &'static str {
        match self {
            Self::Value => "Value",
            Self::A => "A",
            Self::B => "B",
            Self::Run => "Run",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Connection {
    pub from: usize,
    pub to: usize,
    pub outlet: Outlet,
    pub inlet: Inlet,
}
impl Connection {
    pub const fn new(from: usize, to: usize) -> Self {
        Self::ports(from, Outlet::Value, to, Inlet::Value)
    }
    pub const fn ports(from: usize, outlet: Outlet, to: usize, inlet: Inlet) -> Self {
        Self {
            from,
            to,
            outlet,
            inlet,
        }
    }
}
impl From<(usize, usize)> for Connection {
    fn from((from, to): (usize, usize)) -> Self {
        Self::new(from, to)
    }
}
impl<'de> Deserialize<'de> for Connection {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Representation {
            Legacy((usize, usize)),
            Named {
                from: usize,
                to: usize,
                #[serde(default)]
                outlet: Outlet,
                #[serde(default)]
                inlet: Inlet,
            },
        }
        Ok(match Representation::deserialize(deserializer)? {
            Representation::Legacy((from, to)) => Self::new(from, to),
            Representation::Named {
                from,
                to,
                outlet,
                inlet,
            } => Self::ports(from, outlet, to, inlet),
        })
    }
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Page {
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub nodes: Vec<Node>,
    pub links: Vec<Connection>,
    /// 0 keeps explicit positions; 1 and 2 arrange widgets in a resizable box.
    #[serde(default)]
    pub layout_mode: usize,
}
impl Default for Page {
    fn default() -> Self {
        Self {
            id: new_object_id(),
            name: String::new(),
            nodes: Vec::new(),
            links: Vec::new(),
            layout_mode: 0,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Node {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// Empty for a root object, otherwise a container ID on this page.
    #[serde(default)]
    pub parent: String,
    #[serde(default = "enabled_by_default")]
    pub visible: bool,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
    #[serde(default)]
    pub actions: Vec<ActionRule>,
    #[serde(default)]
    pub bindings: Vec<PropertyBinding>,
    pub kind: usize,
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub group: String,
    #[serde(default)]
    pub layout: Layout,
    #[serde(default)]
    pub appearance: Appearance,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub config: BlockConfig,
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct BlockConfig {
    pub variable: String,
    pub operation: String,
    pub number: f64,
    pub minimum: f64,
    pub maximum: f64,
    pub step: f64,
    pub delay_ms: u32,
    pub options: Vec<String>,
    pub max_items: usize,
    pub url: String,
}
impl Default for BlockConfig {
    fn default() -> Self {
        Self {
            variable: String::new(),
            operation: "trim".into(),
            number: 1.,
            minimum: 0.,
            maximum: 100.,
            step: 1.,
            delay_ms: 500,
            options: vec!["Option 1".into(), "Option 2".into(), "Option 3".into()],
            max_items: 100,
            url: "https://example.com".into(),
        }
    }
}
impl BlockConfig {
    pub fn for_kind(kind: usize) -> Self {
        Self {
            operation: match kind {
                14 => "add",
                15 => "contains",
                26 => "equals",
                27 => "multiply",
                _ => "trim",
            }
            .into(),
            ..Self::default()
        }
    }
}

/// Shared by file validation and the editor's live problem inspector.
pub fn configuration_error(node: &Node) -> Option<&'static str> {
    if node.actions.len() > 64 || node.bindings.len() > 4 {
        return Some("An object supports at most 64 actions and 4 property bindings.");
    }
    if !(0..=512).contains(&node.layout.spacing)
        || !(0..=512).contains(&node.layout.padding)
        || !(1..=64).contains(&node.layout.columns)
        || !(0..=2000).contains(&node.layout.order)
    {
        return Some("Object layout settings exceed the supported range.");
    }
    let config = &node.config;
    if config.variable.len() > 64 {
        return Some("The variable name is too long.");
    }
    if ![config.number, config.minimum, config.maximum, config.step]
        .iter()
        .all(|value| value.is_finite())
    {
        return Some("Block numbers must be finite.");
    }
    if config.operation.len() > 32 {
        return Some("The operation name is too long.");
    }
    if config.delay_ms > 60_000 {
        return Some("Delay must be between 0 and 60000 milliseconds.");
    }
    if !(1..=1000).contains(&config.max_items) {
        return Some("List capacity must be between 1 and 1000.");
    }
    if config.options.len() > 256
        || config.options.iter().any(|option| option.len() > 4096)
        || config.options.iter().map(String::len).sum::<usize>() > 256 * 1024
    {
        return Some("Dropdown options exceed the supported size.");
    }
    if matches!(node.kind, 18 | 20 | 35)
        && (config.minimum >= config.maximum
            || config.minimum.abs() > 1e12
            || config.maximum.abs() > 1e12)
    {
        return Some("Minimum must be below Maximum, with both between -1e12 and 1e12.");
    }
    if matches!(node.kind, 16 | 18 | 35) && config.step <= 0. {
        return Some("Step must be greater than zero.");
    }
    if node.kind == 19 && config.options.is_empty() {
        return Some("A dropdown needs at least one option.");
    }
    if node.kind == 12
        && ![
            "trim",
            "uppercase",
            "lowercase",
            "reverse",
            "length",
            "words",
        ]
        .contains(&config.operation.as_str())
    {
        return Some("Unknown text operation.");
    }
    if node.kind == 14
        && !["add", "subtract", "multiply", "divide", "round", "abs"]
            .contains(&config.operation.as_str())
    {
        return Some("Unknown math operation.");
    }
    if node.kind == 15 && !["contains", "not_contains"].contains(&config.operation.as_str()) {
        return Some("Unknown filter operation.");
    }
    if node.kind == 22 && !node.text.is_empty() && !node.text.starts_with('/') {
        return Some("A JSON Pointer must be empty or start with a slash.");
    }
    if node.kind == 26
        && ![
            "equals",
            "not_equals",
            "contains",
            "not_contains",
            "greater",
            "less",
            "is_empty",
            "is_not_empty",
        ]
        .contains(&config.operation.as_str())
    {
        return Some("Unknown branch operation.");
    }
    if node.kind == 27
        && !["add", "subtract", "multiply", "divide"].contains(&config.operation.as_str())
    {
        return Some("Unknown calculation operation.");
    }
    if config.url.len() > 8192 || (node.kind == 41 && !valid_link_url(&config.url)) {
        return Some("A link needs a valid HTTP or HTTPS address.");
    }
    None
}

pub fn valid_link_url(value: &str) -> bool {
    let Some(rest) = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))
    else {
        return false;
    };
    !rest.is_empty()
        && !rest.starts_with('/')
        && rest
            .split(['/', '?', '#'])
            .next()
            .is_some_and(|host| !host.is_empty())
        && !value.chars().any(|c| c.is_control() || c.is_whitespace())
}

pub fn variable_reference_error(
    node: &Node,
    variables: &[crate::app_data::Variable],
) -> Option<&'static str> {
    if !matches!(node.kind, 24 | 25 | 28) {
        return None;
    }
    let Some(variable) = variables
        .iter()
        .find(|variable| variable.name == node.config.variable)
    else {
        return Some("Choose an existing application variable for this block.");
    };
    if node.kind == 28 && variable.kind != crate::app_data::ValueKind::List {
        return Some("A record list needs a List variable.");
    }
    if node.kind == 28 && crate::app_data::decode_records(&variable.initial).is_err() {
        return Some("The List variable must start with valid records or an empty array.");
    }
    None
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Layout {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub accent: bool,
    pub spacing: i32,
    pub padding: i32,
    pub columns: u32,
    pub expand: bool,
    /// Sibling order is independent of graph indices and connections.
    pub order: i32,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            left: 0,
            top: 0,
            width: 0,
            height: 0,
            accent: false,
            spacing: 12,
            padding: 12,
            columns: 2,
            expand: false,
            order: 0,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Appearance {
    pub background: String,
    pub foreground: String,
    pub border: String,
    pub radius: i32,
    pub border_width: i32,
    pub font_size: i32,
    pub bold: bool,
    pub style: usize,
    pub wrap: bool,
    pub align: usize,
    pub image: Vec<u8>,
    pub image_name: String,
    pub image_size: i32,
    pub image_only: bool,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            background: String::new(),
            foreground: String::new(),
            border: String::new(),
            radius: 8,
            border_width: 1,
            font_size: 14,
            bold: false,
            style: 0,
            wrap: true,
            align: 0,
            image: vec![],
            image_name: String::new(),
            image_size: 32,
            image_only: false,
        }
    }
}
pub fn valid_color(value: &str) -> bool {
    value.is_empty()
        || value.len() == 7
            && value.starts_with('#')
            && value[1..].bytes().all(|c| c.is_ascii_hexdigit())
}
pub const PYTHON_CODE: &str = "import sys\nvalue = sys.stdin.read()\nprint(value.upper())\n";
pub const RUST_CODE: &str = "use std::io::{self, Read};\nfn main() {\n    let mut value = String::new();\n    io::stdin().read_to_string(&mut value).unwrap();\n    println!(\"{}\", value.to_uppercase());\n}\n";
pub const TYPES: [&str; 4] = ["Оболочка", "Приложение", "Виджет", "Расширение"];
pub const BLOCKS: [&str; 43] = [
    "При открытии",
    "Кнопка",
    "Текст",
    "Состояние",
    "Если равно",
    "Часы",
    "Сеть",
    "Переключатель",
    "Уведомление",
    "Поле ввода",
    "Python",
    "Rust",
    "Transform text",
    "Format text",
    "Math",
    "Contains",
    "Counter",
    "Delay",
    "Slider",
    "Dropdown",
    "Progress",
    "Multiline input",
    "JSON field",
    "List",
    "Read variable",
    "Write variable",
    "Branch",
    "Calculate",
    "Record list",
    "Column",
    "Row",
    "Grid",
    "Panel",
    "Image",
    "Checkbox",
    "Number input",
    "Password input",
    "Separator",
    "Heading",
    "Expander",
    "Spinner",
    "Link button",
    "Text area",
];
pub const DEFAULT: [&str; 43] = [
    "Старт",
    "Нажать",
    "Привет!",
    "Готово",
    "Да",
    "%H:%M",
    "Сеть",
    "Включить",
    "Сообщение",
    "Введите текст",
    "Python-обработка",
    "Rust-обработка",
    "Transform text",
    "Result: {value}",
    "Math",
    "hello",
    "Counter",
    "Delay",
    "Value",
    "Choose an option",
    "Progress",
    "Enter text",
    "/name",
    "Items",
    "Read variable",
    "Write variable",
    "hello",
    "Calculate",
    "Tasks",
    "Column",
    "Row",
    "Grid",
    "Panel",
    "Image",
    "Accept",
    "Amount",
    "Password",
    "Separator",
    "Heading",
    "More details",
    "Loading",
    "Open website",
    "Write here",
];
pub fn block_source(kind: usize) -> bool {
    !block_outlets(kind).is_empty()
}
pub fn block_target(kind: usize) -> bool {
    !block_inlets(kind).is_empty()
}
pub fn block_visible(kind: usize) -> bool {
    matches!(kind, 1 | 2 | 7..=9 | 18..=21 | 23 | 28..=42)
}

pub fn block_container(kind: usize) -> bool {
    matches!(kind, 29..=32 | 39)
}

pub fn input_kind(kind: usize) -> bool {
    matches!(kind, 7 | 9 | 18 | 19 | 21 | 34..=36 | 39 | 42)
}

pub fn property_supported(kind: usize, property: PropertyKind) -> bool {
    match property {
        PropertyKind::Visible | PropertyKind::Enabled => block_visible(kind),
        PropertyKind::Text => matches!(kind, 1 | 2 | 8 | 9 | 21 | 32 | 34 | 36 | 38 | 39 | 41 | 42),
        PropertyKind::Value => matches!(kind, 7 | 9 | 18..=21 | 34..=36 | 39 | 40 | 42),
    }
}

pub fn action_target_supported(kind: usize, action: ActionKind) -> bool {
    match action {
        ActionKind::SetText => property_supported(kind, PropertyKind::Text),
        ActionKind::SetValue => property_supported(kind, PropertyKind::Value),
        ActionKind::SetVisible | ActionKind::ToggleVisible => {
            property_supported(kind, PropertyKind::Visible)
        }
        ActionKind::SetEnabled => property_supported(kind, PropertyKind::Enabled),
        ActionKind::Clear => matches!(kind, 9 | 21 | 23 | 28 | 36 | 42),
        ActionKind::Emit => block_outlets(kind).contains(&Outlet::Value),
        _ => false,
    }
}

pub fn block_events(kind: usize) -> &'static [EventKind] {
    match kind {
        1 | 41 => &[EventKind::Click, EventKind::Open],
        9 | 21 | 36 | 42 => &[EventKind::Change, EventKind::Submit, EventKind::Open],
        7 | 18 | 19 | 28 | 34 | 35 | 39 => &[EventKind::Change, EventKind::Open],
        0 => &[EventKind::Open],
        3..=6 | 10..=17 | 22 | 24..=27 => &[EventKind::Change],
        _ if block_visible(kind) => &[EventKind::Open],
        _ => &[],
    }
}

pub fn block_outlets(kind: usize) -> &'static [Outlet] {
    match kind {
        26 => &[Outlet::Yes, Outlet::No, Outlet::Error],
        3 | 4 | 10..=17 | 22 | 24 | 25 | 27 | 28 => &[Outlet::Value, Outlet::Error],
        0 | 1 | 5..=7 | 9 | 18 | 19 | 21 | 34..=36 | 39 | 41 | 42 => &[Outlet::Value],
        _ => &[],
    }
}

pub fn block_inlets(kind: usize) -> &'static [Inlet] {
    match kind {
        27 => &[Inlet::A, Inlet::B, Inlet::Run],
        2..=4 | 8 | 10..=17 | 20 | 22..=26 | 28 | 38 | 40 => &[Inlet::Value],
        _ => &[],
    }
}

pub fn default_outlet(kind: usize) -> Outlet {
    if kind == 26 {
        Outlet::Yes
    } else {
        Outlet::Value
    }
}

pub fn default_inlet(kind: usize) -> Inlet {
    if kind == 27 { Inlet::Run } else { Inlet::Value }
}

pub fn block_icon(kind: usize) -> &'static str {
    const ICONS: [&str; 43] = [
        "media-playback-start-symbolic",
        "input-mouse-symbolic",
        "format-text-bold-symbolic",
        "document-save-symbolic",
        "go-next-symbolic",
        "alarm-symbolic",
        "network-wireless-symbolic",
        "object-select-symbolic",
        "preferences-system-notifications-symbolic",
        "edit-select-all-symbolic",
        "utilities-terminal-symbolic",
        "applications-engineering-symbolic",
        "edit-find-replace-symbolic",
        "format-text-italic-symbolic",
        "accessories-calculator-symbolic",
        "edit-find-symbolic",
        "list-add-symbolic",
        "appointment-soon-symbolic",
        "preferences-system-symbolic",
        "pan-down-symbolic",
        "view-continuous-symbolic",
        "text-x-generic-symbolic",
        "folder-open-symbolic",
        "view-list-symbolic",
        "document-open-symbolic",
        "document-save-symbolic",
        "view-list-tree-symbolic",
        "accessories-calculator-symbolic",
        "view-list-symbolic",
        "view-list-symbolic",
        "view-dual-symbolic",
        "view-grid-symbolic",
        "view-app-grid-symbolic",
        "image-x-generic-symbolic",
        "object-select-symbolic",
        "accessories-calculator-symbolic",
        "dialog-password-symbolic",
        "list-remove-symbolic",
        "format-text-bold-symbolic",
        "pan-down-symbolic",
        "content-loading-symbolic",
        "insert-link-symbolic",
        "text-x-generic-symbolic",
    ];
    ICONS
        .get(kind)
        .copied()
        .unwrap_or("application-x-executable-symbolic")
}
pub fn block_help(kind: usize) -> &'static str {
    const HELP: [&str; 43] = [
        "Передаёт значение один раз при открытии окна.",
        "При нажатии передаёт надпись кнопки.",
        "Показывает начальную надпись или последнее полученное значение.",
        "При получении сигнала отправляет своё значение.",
        "Пропускает только точное совпадение с указанным значением.",
        "Передаёт местное время при изменении показаний.",
        "Отправляет «В сети» или «Нет сети» при запуске и изменении доступности сети.",
        "Передаёт «Да» при включении и «Нет» при выключении.",
        "В сборке отправляет системное уведомление. В просмотре показывает сообщение в окне.",
        "При нажатии Enter передаёт введённый текст по исходящим связям.",
        "Исполняет Python-код. Получает текст через stdin, отправляет stdout.",
        "Компилирует и исполняет Rust-код. Получает stdin, отправляет stdout.",
        "Trim, change case, reverse, count characters or count words without code.",
        "Replace every {value} in the text with the incoming value.",
        "Apply an operation to an incoming number. Invalid numbers and division by zero stop this branch.",
        "Pass a value only when it contains the text, or when it does not contain it.",
        "Start at Minimum, add Step for each event, and emit the count. The value reset starts again at Minimum.",
        "Forward each value after the configured delay. At most 32 delayed events may be pending per graph.",
        "Choose a number with a slider. Emits its initial value and every change.",
        "Choose an item from a list. Emits its initial selection and every change.",
        "Show a numeric value as a progress bar between Minimum and Maximum.",
        "Write several lines and press Send to emit the text.",
        "Read a JSON Pointer such as /user/name or /items/0. An empty pointer selects the whole JSON value.",
        "Append incoming values to a visible list. Send clear or press Clear to empty it. Keeps the most recent configured number of items.",
        "Emit an application variable at startup, when it changes, or when this block receives an event.",
        "Validate and store an incoming value in the selected application variable, then emit the stored value.",
        "Send the original value through Yes or No according to the selected condition. Invalid numeric input uses Error.",
        "Store numbers received at A and B. An event at Run calculates the result; Error receives missing values or failed calculations.",
        "Add, edit, complete, filter, and remove records stored in a List variable. Incoming text adds a record; changes emit the complete list as JSON.",
        "Arrange child objects vertically. Set spacing, padding, and expansion in the object properties.",
        "Arrange child objects horizontally. Child order is independent of the signal graph.",
        "Arrange child objects in a responsive grid with the configured number of columns.",
        "Group related objects in a titled panel. Child objects use a vertical layout.",
        "Display an image embedded in the project. The image is carried into exported applications.",
        "Choose a Boolean value. Bind Value to a Boolean variable or add a Value changes action.",
        "Enter a number within Minimum and Maximum. Step controls the increment.",
        "Enter concealed text and submit with Enter. Project files and variables are not encrypted.",
        "Separate sections of an interface with a horizontal line.",
        "Display a prominent heading. Incoming signals or Text bindings update its caption.",
        "Show or hide a nested section. Bind Value to a Boolean variable to control expansion.",
        "Show an activity indicator. Bind Value to a Boolean variable or send true or false.",
        "Open the configured HTTP or HTTPS address. Click actions can also run before navigation.",
        "Edit multiple lines directly. Emit changes as you type, or submit with Ctrl+Enter.",
    ];
    HELP.get(kind).copied().unwrap_or("")
}

pub const MAX_SIGNAL_BYTES: usize = 1024 * 1024;
pub const MAX_EVENT_BYTES: usize = 16 * 1024 * 1024;
#[derive(Default)]
pub struct GraphState {
    counters: std::collections::BTreeMap<usize, f64>,
    calculations: std::collections::BTreeMap<usize, [Option<f64>; 2]>,
}
#[derive(Debug, PartialEq)]
pub enum FlowEvent {
    Value(usize, String),
    Processed(usize, String),
    Filtered(usize),
    Delay(usize, String, u32),
    Error(usize, String),
    CaughtError(usize, String),
    Latched(usize, Inlet, String),
}

fn reserve_event(
    bytes: &mut usize,
    cost: usize,
    index: usize,
    events: &mut Vec<FlowEvent>,
) -> bool {
    if cost > MAX_EVENT_BYTES.saturating_sub(*bytes) {
        events.push(FlowEvent::Error(
            index,
            tr("This event exceeds the 16 MiB processing limit. Reduce the value size or fan-out.")
                .into(),
        ));
        false
    } else {
        *bytes += cost;
        true
    }
}

pub fn number_text(number: f64) -> String {
    if number == 0. {
        "0".into()
    } else {
        number.to_string()
    }
}

pub fn numeric_range(node: &Node) -> (f64, f64) {
    let (minimum, maximum) = (node.config.minimum, node.config.maximum);
    if minimum.is_finite()
        && maximum.is_finite()
        && minimum < maximum
        && minimum.abs() <= 1e12
        && maximum.abs() <= 1e12
    {
        (minimum, maximum)
    } else {
        (0., 100.)
    }
}

fn signal_number(value: &str) -> Result<f64, String> {
    value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .ok_or_else(|| tr("Expected a finite number.").into())
}

fn transform(
    node: &Node,
    index: usize,
    value: &str,
    state: &mut GraphState,
) -> Result<Option<String>, String> {
    let config = &node.config;
    let result = match node.kind {
        3 => node.text.clone(),
        4 => return Ok((value == node.text).then(|| value.into())),
        12 => match config.operation.as_str() {
            "trim" => value.trim().into(),
            "uppercase" => value.to_uppercase(),
            "lowercase" => value.to_lowercase(),
            "reverse" => value.chars().rev().collect(),
            "length" => value.chars().count().to_string(),
            "words" => value.split_whitespace().count().to_string(),
            _ => return Err(tr("Unknown text operation.").into()),
        },
        13 => {
            let occurrences = node.text.matches("{value}").count();
            let size = node
                .text
                .len()
                .saturating_sub(occurrences * 7)
                .checked_add(
                    occurrences
                        .checked_mul(value.len())
                        .ok_or(tr("Formatted value is too large."))?,
                )
                .ok_or(tr("Formatted value is too large."))?;
            if size > MAX_SIGNAL_BYTES {
                return Err(tr("Formatted value exceeds the 1 MiB limit.").into());
            }
            node.text.replace("{value}", value)
        }
        14 => {
            let input = signal_number(value)?;
            let result = match config.operation.as_str() {
                "add" => input + config.number,
                "subtract" => input - config.number,
                "multiply" => input * config.number,
                "divide" if config.number != 0. => input / config.number,
                "divide" => return Err(tr("Division by zero is not allowed.").into()),
                "round" => input.round(),
                "abs" => input.abs(),
                _ => return Err(tr("Unknown math operation.").into()),
            };
            if !result.is_finite() {
                return Err(tr("The math result is outside the supported numeric range.").into());
            }
            number_text(result)
        }
        15 => {
            let contains = value.contains(&node.text);
            let pass = match config.operation.as_str() {
                "contains" => contains,
                "not_contains" => !contains,
                _ => return Err(tr("Unknown filter operation.").into()),
            };
            return Ok(pass.then(|| value.into()));
        }
        16 => {
            let current = state
                .counters
                .get(&index)
                .copied()
                .unwrap_or(config.minimum);
            let result = if value.trim().eq_ignore_ascii_case("reset") {
                config.minimum
            } else {
                current + config.step
            };
            if !result.is_finite() {
                return Err(tr("The counter is outside the supported numeric range.").into());
            }
            state.counters.insert(index, result);
            number_text(result)
        }
        22 => {
            let json: serde_json::Value = serde_json::from_str(value)
                .map_err(|error| crate::i18n::format("Invalid JSON: {}", &[&error.to_string()]))?;
            let selected = json.pointer(&node.text).ok_or_else(|| {
                crate::i18n::format("JSON Pointer {} was not found.", &[&node.text])
            })?;
            match selected {
                serde_json::Value::String(text) => text.clone(),
                other => other.to_string(),
            }
        }
        _ => return Err(tr("This block does not transform values.").into()),
    };
    if result.len() > MAX_SIGNAL_BYTES {
        return Err(tr("The result exceeds the 1 MiB signal limit.").into());
    }
    Ok(Some(result))
}

fn branch(node: &Node, value: &str) -> Result<Outlet, String> {
    let yes = match node.config.operation.as_str() {
        "equals" => value == node.text,
        "not_equals" => value != node.text,
        "contains" => value.contains(&node.text),
        "not_contains" => !value.contains(&node.text),
        "greater" => signal_number(value)? > node.config.number,
        "less" => signal_number(value)? < node.config.number,
        "is_empty" => value.trim().is_empty(),
        "is_not_empty" => !value.trim().is_empty(),
        _ => return Err(tr("Unknown branch operation.").into()),
    };
    Ok(if yes { Outlet::Yes } else { Outlet::No })
}

fn calculate(node: &Node, inputs: [Option<f64>; 2]) -> Result<String, String> {
    let [Some(a), Some(b)] = inputs else {
        return Err(tr("Calculate needs numbers at A and B before Run.").into());
    };
    let result = match node.config.operation.as_str() {
        "add" => a + b,
        "subtract" => a - b,
        "multiply" => a * b,
        "divide" if b != 0. => a / b,
        "divide" => return Err(tr("Division by zero is not allowed.").into()),
        _ => return Err(tr("Unknown calculation operation.").into()),
    };
    if !result.is_finite() {
        return Err(tr("The math result is outside the supported numeric range.").into());
    }
    Ok(number_text(result))
}

/// Deliver data in dependency order. Calculate A/B always arrive before its Run
/// event in the same dispatch, independent of the order links were authored.
struct Dispatch {
    events: Vec<FlowEvent>,
    pending: std::collections::BTreeMap<(usize, u8, usize), (usize, Inlet, String)>,
    ranks: Vec<usize>,
    bytes: usize,
    order: usize,
}
impl Dispatch {
    fn reserve(&mut self, cost: usize, index: usize) -> bool {
        reserve_event(&mut self.bytes, cost, index, &mut self.events)
    }
    fn emit(&mut self, page: &Page, from: usize, outlet: Outlet, value: &str) -> bool {
        for link in page
            .links
            .iter()
            .filter(|link| link.from == from && link.outlet == outlet)
        {
            if link.to >= page.nodes.len()
                || !block_inlets(page.nodes[link.to].kind).contains(&link.inlet)
            {
                continue;
            }
            if !self.reserve(value.len(), link.to) {
                return false;
            }
            self.pending.insert(
                (
                    self.ranks[link.to],
                    u8::from(link.inlet == Inlet::Run),
                    self.order,
                ),
                (link.to, link.inlet, value.into()),
            );
            self.order += 1;
        }
        true
    }
    fn result(&mut self, page: &Page, index: usize, outlet: Outlet, value: String) -> bool {
        if !self.reserve(value.len(), index) {
            return false;
        }
        self.events.push(FlowEvent::Processed(index, value.clone()));
        self.emit(page, index, outlet, &value)
    }
    fn error(&mut self, page: &Page, index: usize, error: String) -> bool {
        let error: String = error.chars().take(4000).collect();
        if !self.reserve(error.len(), index) {
            return false;
        }
        if page.has_outlet_connection(index, Outlet::Error) {
            self.events
                .push(FlowEvent::CaughtError(index, error.clone()));
            self.emit(page, index, Outlet::Error, &error)
        } else {
            self.events.push(FlowEvent::Error(index, error));
            true
        }
    }
}

impl Page {
    /// Remap a copied design without changing signal-connection indices.
    pub fn regenerate_ids(&mut self) -> BTreeMap<String, String> {
        let mut ids = BTreeMap::new();
        ids.insert(self.id.clone(), new_object_id());
        for node in &self.nodes {
            ids.insert(node.id.clone(), new_object_id());
        }
        self.id = ids[&self.id].clone();
        for node in &mut self.nodes {
            node.id = ids[&node.id].clone();
            if let Some(parent) = ids.get(&node.parent) {
                node.parent = parent.clone();
            }
            for rule in &mut node.actions {
                if (rule.action.targets_widget() || rule.action == ActionKind::Navigate)
                    && let Some(target) = ids.get(&rule.target)
                {
                    rule.target = target.clone();
                }
                if rule.source == ValueSource::Widget
                    && let Some(source) = ids.get(&rule.value)
                {
                    rule.value = source.clone();
                }
            }
        }
        ids
    }

    pub fn node_index(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|node| node.id == id)
    }

    /// Direct children in visual order. Graph indices never change when reordered.
    pub fn children(&self, parent: &str) -> Vec<usize> {
        let mut children: Vec<_> = self
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(index, node)| (node.parent == parent).then_some(index))
            .collect();
        children.sort_by_key(|&index| (self.nodes[index].layout.order, index));
        children
    }

    /// Descendants in visual preorder, excluding the requested root itself.
    pub fn descendants(&self, index: usize) -> Vec<usize> {
        let Some(root) = self.nodes.get(index) else {
            return Vec::new();
        };
        let mut result = Vec::new();
        let mut seen = BTreeSet::from([index]);
        let mut pending = self.children(&root.id);
        pending.reverse();
        while let Some(index) = pending.pop() {
            if !seen.insert(index) {
                continue;
            }
            result.push(index);
            let mut children = self.children(&self.nodes[index].id);
            children.reverse();
            pending.extend(children);
        }
        result
    }

    pub fn validate_tree(&self) -> Result<(), String> {
        let mut ids = BTreeMap::new();
        for (index, node) in self.nodes.iter().enumerate() {
            if crate::app_data::validate_data_id(&node.id).is_err()
                || ids.insert(node.id.as_str(), index).is_some()
            {
                return Err(tr("Every object needs a unique, valid ID.").into());
            }
        }
        for (index, node) in self.nodes.iter().enumerate() {
            if !node.parent.is_empty() && !block_visible(node.kind) {
                return Err(tr("Only visible objects can be placed inside a container.").into());
            }
            let mut parent = node.parent.as_str();
            let mut seen = BTreeSet::from([index]);
            let mut depth = 0;
            while !parent.is_empty() {
                let Some(&parent_index) = ids.get(parent) else {
                    return Err(tr("An object's parent container no longer exists.").into());
                };
                if !block_container(self.nodes[parent_index].kind) {
                    return Err(tr("An object's parent must be a container.").into());
                }
                if !seen.insert(parent_index) {
                    return Err(
                        tr("A container cannot contain itself or one of its ancestors.").into(),
                    );
                }
                depth += 1;
                if depth > MAX_TREE_DEPTH {
                    return Err(tr("The object tree exceeds 32 nested containers.").into());
                }
                parent = &self.nodes[parent_index].parent;
            }
        }
        Ok(())
    }

    /// Reparent an object atomically; the subtree and graph connections stay intact.
    pub fn set_parent(&mut self, index: usize, parent: &str) -> Result<(), String> {
        let Some(node) = self.nodes.get(index) else {
            return Err(tr("The selected object no longer exists.").into());
        };
        if !block_visible(node.kind) {
            return Err(tr("Only visible objects can be placed inside a container.").into());
        }
        let previous = node.parent.clone();
        self.nodes[index].parent = parent.into();
        if let Err(error) = self.validate_tree() {
            self.nodes[index].parent = previous;
            return Err(error);
        }
        self.move_before(index, None)
    }

    /// Move before another sibling, or to the end when `before` is `None`.
    pub fn move_before(&mut self, index: usize, before: Option<usize>) -> Result<(), String> {
        let Some(node) = self.nodes.get(index) else {
            return Err(tr("The selected object no longer exists.").into());
        };
        if let Some(before) = before {
            let Some(other) = self.nodes.get(before) else {
                return Err(tr("The selected object no longer exists.").into());
            };
            if node.parent != other.parent {
                return Err(tr("Reordering requires two objects in the same container.").into());
            }
            if before == index {
                return Ok(());
            }
        }
        let mut siblings = self.children(&node.parent);
        siblings.retain(|&sibling| sibling != index);
        let insertion = before
            .and_then(|before| siblings.iter().position(|&sibling| sibling == before))
            .unwrap_or(siblings.len());
        siblings.insert(insertion, index);
        for (order, index) in siblings.into_iter().enumerate() {
            self.nodes[index].layout.order = order as i32;
        }
        Ok(())
    }

    pub fn add(&mut self, k: usize, x: f64, y: f64, s: &str) -> usize {
        self.nodes.push(Node {
            id: new_object_id(),
            name: s.chars().take(160).collect(),
            parent: String::new(),
            visible: true,
            enabled: true,
            actions: Vec::new(),
            bindings: Vec::new(),
            config: BlockConfig::for_kind(k),
            appearance: Appearance::default(),
            code: match k {
                10 => PYTHON_CODE,
                11 => RUST_CODE,
                _ => "",
            }
            .into(),
            kind: k,
            text: s.into(),
            x,
            y,
            group: String::new(),
            layout: Layout {
                left: 24,
                top: (24 + 60 * self.nodes.iter().filter(|n| block_visible(n.kind)).count() as i32)
                    .min(10000),
                accent: k == 1,
                order: self.nodes.len() as i32,
                ..Default::default()
            },
        });
        self.nodes.len() - 1
    }
    pub fn remove(&mut self, i: usize) {
        if i >= self.nodes.len() {
            return;
        }
        let mut removed: BTreeSet<_> = self.descendants(i).into_iter().collect();
        removed.insert(i);
        let removed_ids: BTreeSet<_> = removed
            .iter()
            .map(|&index| self.nodes[index].id.clone())
            .collect();
        let mut mapping = vec![None; self.nodes.len()];
        let mut next = 0;
        for (old, position) in mapping.iter_mut().enumerate() {
            if !removed.contains(&old) {
                *position = Some(next);
                next += 1;
            }
        }
        self.nodes = std::mem::take(&mut self.nodes)
            .into_iter()
            .enumerate()
            .filter_map(|(index, node)| (!removed.contains(&index)).then_some(node))
            .collect();
        self.links = std::mem::take(&mut self.links)
            .into_iter()
            .filter_map(|link| {
                Some(Connection::ports(
                    *mapping.get(link.from)?.as_ref()?,
                    link.outlet,
                    *mapping.get(link.to)?.as_ref()?,
                    link.inlet,
                ))
            })
            .collect();
        for node in &mut self.nodes {
            node.actions.retain(|rule| {
                !(rule.action.targets_widget() && removed_ids.contains(&rule.target)
                    || rule.action.uses_value()
                        && rule.source == ValueSource::Widget
                        && removed_ids.contains(&rule.value))
            });
        }
    }
    pub fn connect(&mut self, a: usize, b: usize) -> Result<(), String> {
        let outlet = self
            .nodes
            .get(a)
            .map_or(Outlet::Value, |node| default_outlet(node.kind));
        let inlet = self
            .nodes
            .get(b)
            .map_or(Inlet::Value, |node| default_inlet(node.kind));
        self.connect_ports(a, outlet, b, inlet)
    }
    pub fn connect_ports(
        &mut self,
        a: usize,
        outlet: Outlet,
        b: usize,
        inlet: Inlet,
    ) -> Result<(), String> {
        if self.links.len() >= 8000 {
            return Err(tr("This graph has reached its connection limit.").into());
        }
        if a >= self.nodes.len()
            || b >= self.nodes.len()
            || !block_outlets(self.nodes[a].kind).contains(&outlet)
            || !block_inlets(self.nodes[b].kind).contains(&inlet)
        {
            return Err(tr(
                "Соедините источник с текстом, состоянием, условием, кодом или уведомлением",
            )
            .into());
        }
        let mut stack = vec![b];
        let mut seen = vec![false; self.nodes.len()];
        while let Some(i) = stack.pop() {
            if i >= self.nodes.len() {
                return Err(tr("The graph contains invalid or cyclic connections.").into());
            }
            if i == a {
                return Err(tr("Циклическая связь заблокирована").into());
            }
            if !seen[i] {
                seen[i] = true;
                stack.extend(self.links.iter().filter(|e| e.from == i).map(|e| e.to))
            }
        }
        let connection = Connection::ports(a, outlet, b, inlet);
        if self.links.contains(&connection) {
            return Err(tr("Связь уже существует").into());
        }
        self.links.push(connection);
        Ok(())
    }
    pub fn has_outlet_connection(&self, from: usize, outlet: Outlet) -> bool {
        self.links
            .iter()
            .any(|link| link.from == from && link.outlet == outlet)
    }

    fn dependency_ranks(&self) -> Option<Vec<usize>> {
        let mut incoming = vec![0usize; self.nodes.len()];
        let mut children = vec![Vec::new(); self.nodes.len()];
        for link in &self.links {
            if link.from >= self.nodes.len() || link.to >= self.nodes.len() {
                return None;
            }
            incoming[link.to] += 1;
            children[link.from].push(link.to);
        }
        let mut ready: std::collections::VecDeque<_> = incoming
            .iter()
            .enumerate()
            .filter_map(|(index, &count)| (count == 0).then_some(index))
            .collect();
        let mut ranks = vec![0usize; self.nodes.len()];
        let mut visited = 0;
        while let Some(index) = ready.pop_front() {
            visited += 1;
            for &next in &children[index] {
                ranks[next] = ranks[next].max(ranks[index] + 1);
                incoming[next] -= 1;
                if incoming[next] == 0 {
                    ready.push_back(next);
                }
            }
        }
        (visited == self.nodes.len()).then_some(ranks)
    }
    pub fn drag(&mut self, i: usize, dx: f64, dy: f64) {
        let g = self.nodes[i].group.clone();
        for (j, n) in self.nodes.iter_mut().enumerate() {
            if i == j || !g.is_empty() && g == n.group {
                n.x = (n.x + dx).clamp(0., 3800.);
                n.y = (n.y + dy).clamp(0., 2900.)
            }
        }
    }
    #[cfg(test)]
    pub fn propagate(&self, from: usize, value: String) -> Vec<(usize, String)> {
        self.dispatch(from, value, &mut GraphState::default())
            .into_iter()
            .filter_map(|event| match event {
                FlowEvent::Value(index, value) => Some((index, value)),
                _ => None,
            })
            .collect()
    }

    /// Process one event without executing code or waiting. Deferred work returns
    /// an explicit event so the UI remains responsive and callers can apply limits.
    pub fn dispatch(&self, from: usize, value: String, state: &mut GraphState) -> Vec<FlowEvent> {
        self.dispatch_from(from, Outlet::Value, value, state)
    }

    pub fn dispatch_from(
        &self,
        from: usize,
        outlet: Outlet,
        value: String,
        state: &mut GraphState,
    ) -> Vec<FlowEvent> {
        if from >= self.nodes.len() {
            return Vec::new();
        }
        if value.len() > MAX_SIGNAL_BYTES {
            return vec![FlowEvent::Error(
                from,
                tr("A signal exceeds the 1 MiB limit.").into(),
            )];
        }
        let Some(ranks) = self.dependency_ranks() else {
            return vec![FlowEvent::Error(
                from,
                tr("The graph contains invalid or cyclic connections.").into(),
            )];
        };
        let mut dispatch = Dispatch {
            events: Vec::new(),
            pending: std::collections::BTreeMap::new(),
            ranks,
            bytes: value.len(),
            order: 0,
        };
        if !dispatch.emit(self, from, outlet, &value) {
            return dispatch.events;
        }
        let mut processed = std::collections::BTreeSet::new();
        while let Some((_, (index, inlet, value))) = dispatch.pending.pop_first() {
            let node = &self.nodes[index];
            let proceed = match node.kind {
                3 | 4 | 12..=16 | 22 => {
                    if !processed.insert((index, inlet)) {
                        continue;
                    }
                    match transform(node, index, &value, state) {
                        Ok(Some(result)) => dispatch.result(self, index, Outlet::Value, result),
                        Ok(None) => {
                            dispatch.events.push(FlowEvent::Filtered(index));
                            true
                        }
                        Err(error) => dispatch.error(self, index, error),
                    }
                }
                26 => {
                    if !processed.insert((index, inlet)) {
                        continue;
                    }
                    match branch(node, &value) {
                        Ok(outlet) => dispatch.result(self, index, outlet, value),
                        Err(error) => dispatch.error(self, index, error),
                    }
                }
                27 => {
                    if !processed.insert((index, inlet)) {
                        continue;
                    }
                    match inlet {
                        Inlet::A | Inlet::B => {
                            let slot = usize::from(inlet == Inlet::B);
                            match signal_number(&value) {
                                Ok(number) => {
                                    state.calculations.entry(index).or_default()[slot] =
                                        Some(number);
                                    let rendered = number_text(number);
                                    if !dispatch.reserve(rendered.len(), index) {
                                        break;
                                    }
                                    dispatch
                                        .events
                                        .push(FlowEvent::Latched(index, inlet, rendered));
                                    true
                                }
                                Err(error) => {
                                    // An invalid edit must not leave an earlier valid operand active.
                                    state.calculations.entry(index).or_default()[slot] = None;
                                    dispatch.error(self, index, error)
                                }
                            }
                        }
                        Inlet::Run => match calculate(
                            node,
                            state.calculations.get(&index).copied().unwrap_or_default(),
                        ) {
                            Ok(result) => dispatch.result(self, index, Outlet::Value, result),
                            Err(error) => dispatch.error(self, index, error),
                        },
                        Inlet::Value => dispatch.error(
                            self,
                            index,
                            tr("Choose A, B, or Run for a Calculate input.").into(),
                        ),
                    }
                }
                17 => {
                    dispatch
                        .events
                        .push(FlowEvent::Delay(index, value, node.config.delay_ms));
                    true
                }
                2 | 8 | 10 | 11 | 20 | 23..=25 | 28 | 38 | 40 => {
                    dispatch.events.push(FlowEvent::Value(index, value));
                    true
                }
                _ => true,
            };
            if !proceed {
                break;
            }
        }
        dispatch.events
    }
}
impl Project {
    pub fn object_count(&self) -> usize {
        self.pages
            .iter()
            .chain(self.components.iter().map(|component| &component.page))
            .map(|page| page.nodes.len())
            .sum()
    }

    pub fn new(kind: usize, template: bool) -> Self {
        Self::new_in(kind, template, crate::i18n::language())
    }
    pub fn new_in(kind: usize, template: bool, language: &str) -> Self {
        let kind = kind.min(3);
        let language = if language == "ru" { "ru" } else { "en" };
        let mut p = Page {
            name: in_language(language, "Главная").into(),
            ..Default::default()
        };
        if template {
            let specs: &[(usize, &str, f64, f64)] = match kind {
                0 => &[
                    (5, "%H:%M", 40., 48.),
                    (2, "Рабочий стол", 300., 48.),
                    (6, "Сеть", 40., 208.),
                    (2, "Подключение", 300., 208.),
                ],
                1 => &[
                    (1, "Начать", 48., 72.),
                    (3, "Добро пожаловать!", 312., 72.),
                    (2, "Нажмите «Начать»", 48., 248.),
                ],
                2 => &[(5, "%H:%M:%S", 96., 184.), (2, "Время", 96., 64.)],
                _ => &[(6, "Сеть", 24., 176.), (8, "Статус сети", 24., 40.)],
            };
            for &(k, s, x, y) in specs {
                p.add(k, x, y, in_language(language, s));
            }
            p.links = match kind {
                0 => vec![(0, 1), (2, 3)],
                1 => vec![(0, 1), (1, 2)],
                _ => vec![(0, 1)],
            }
            .into_iter()
            .map(Connection::from)
            .collect();
        }
        Self {
            version: PROJECT_VERSION,
            language: language.into(),
            name: in_language(
                language,
                if template {
                    ["Аврора", "Приветствие", "Часы", "Монитор сети"][kind]
                } else {
                    "Без названия"
                },
            )
            .into(),
            kind,
            pages: vec![p],
            variables: Vec::new(),
            data_id: crate::app_data::new_data_id(),
            components: Vec::new(),
        }
    }
    pub fn node(&self, id: &str) -> Option<&Node> {
        self.pages
            .iter()
            .flat_map(|page| &page.nodes)
            .find(|node| node.id == id)
    }

    /// Components can refer to their own objects, application variables and screens.
    /// Their object references must never accidentally depend on a live instance.
    fn action_node(&self, owner: &Node, id: &str) -> Option<&Node> {
        if let Some(component) = self
            .components
            .iter()
            .find(|component| component.page.nodes.iter().any(|node| node.id == owner.id))
        {
            component.page.nodes.iter().find(|node| node.id == id)
        } else {
            self.node(id)
        }
    }

    pub fn action_error(&self, node: &Node, rule: &ActionRule) -> Option<String> {
        use crate::app_data::{ValueKind, parse_value};
        let error = |message| Some(tr(message).to_string());
        if !block_events(node.kind).contains(&rule.event) {
            return error("This object does not provide the selected event.");
        }
        if rule.target.len() > 1024 || rule.value.len() > 256 * 1024 {
            return error("An action exceeds the supported text size.");
        }
        if rule.action.targets_widget() {
            let Some(target) = self.action_node(node, &rule.target) else {
                return error("Choose an existing target object for this action.");
            };
            if !action_target_supported(target.kind, rule.action) {
                return error("The target object does not support this action.");
            }
        } else {
            match rule.action {
                ActionKind::Navigate => {
                    if !self.pages.iter().any(|page| page.id == rule.target) {
                        return error("Choose an existing screen for this action.");
                    }
                }
                ActionKind::WriteVariable | ActionKind::AppendRecord => {
                    let Some(variable) = self.variables.iter().find(|v| v.name == rule.target)
                    else {
                        return error("Choose an existing application variable for this action.");
                    };
                    if rule.action == ActionKind::AppendRecord
                        && (variable.kind != ValueKind::List
                            || crate::app_data::decode_records(&variable.initial).is_err())
                    {
                        return error("Add record needs a List variable containing valid records.");
                    }
                    if rule.action == ActionKind::WriteVariable
                        && rule.source == ValueSource::Literal
                        && let Err(error) = parse_value(variable.kind, &rule.value)
                    {
                        return Some(error);
                    }
                }
                _ => {}
            }
        }
        if !rule.action.uses_value() {
            return None;
        }
        match rule.source {
            ValueSource::Widget => {
                let Some(source) = self.action_node(node, &rule.value) else {
                    return error("Choose an existing source object for this action.");
                };
                if !property_supported(source.kind, PropertyKind::Value)
                    && !property_supported(source.kind, PropertyKind::Text)
                    && source.kind != 28
                {
                    return error("The source object does not provide a readable value.");
                }
            }
            ValueSource::Variable => {
                if !self.variables.iter().any(|v| v.name == rule.value) {
                    return error("Choose an existing source variable for this action.");
                }
            }
            ValueSource::Literal => {
                let expected = match rule.action {
                    ActionKind::SetVisible | ActionKind::SetEnabled => Some(ValueKind::Boolean),
                    ActionKind::SetValue => {
                        self.action_node(node, &rule.target)
                            .and_then(|target| match target.kind {
                                7 | 34 | 39 | 40 => Some(ValueKind::Boolean),
                                18 | 20 | 35 => Some(ValueKind::Number),
                                _ => None,
                            })
                    }
                    _ => None,
                };
                if let Some(kind) = expected
                    && let Err(error) = parse_value(kind, &rule.value)
                {
                    return Some(error);
                }
                if rule.action == ActionKind::AppendRecord
                    && (rule.value.trim().is_empty() || rule.value.len() > 4096)
                {
                    return error("Record text must contain 1–4096 bytes and cannot be blank.");
                }
            }
            ValueSource::Event => {}
        }
        None
    }

    pub fn binding_error(&self, node: &Node, binding: &PropertyBinding) -> Option<String> {
        use crate::app_data::ValueKind;
        let error = |message| Some(tr(message).to_string());
        if !property_supported(node.kind, binding.property) {
            return error("This object does not support the selected property.");
        }
        let Some(variable) = self.variables.iter().find(|v| v.name == binding.variable) else {
            return error("Choose an existing application variable for this binding.");
        };
        if binding.two_way && (binding.property != PropertyKind::Value || !input_kind(node.kind)) {
            return error("Two-way bindings are available only for input values.");
        }
        let expected = match binding.property {
            PropertyKind::Visible | PropertyKind::Enabled => Some(ValueKind::Boolean),
            PropertyKind::Value => Some(match node.kind {
                7 | 34 | 39 | 40 => ValueKind::Boolean,
                18 | 20 | 35 => ValueKind::Number,
                _ => ValueKind::Text,
            }),
            PropertyKind::Text => None,
        };
        if expected.is_some_and(|expected| expected != variable.kind) {
            return error("The variable type does not match this property.");
        }
        None
    }

    pub fn variable_is_used(&self, name: &str) -> bool {
        self.pages
            .iter()
            .chain(self.components.iter().map(|component| &component.page))
            .flat_map(|page| &page.nodes)
            .any(|node| {
                matches!(node.kind, 24 | 25 | 28) && node.config.variable == name
                    || node.bindings.iter().any(|binding| binding.variable == name)
                    || node.actions.iter().any(|rule| {
                        matches!(
                            rule.action,
                            ActionKind::WriteVariable | ActionKind::AppendRecord
                        ) && rule.target == name
                            || rule.action.uses_value()
                                && rule.source == ValueSource::Variable
                                && rule.value == name
                    })
            })
    }

    /// Renames design references; on-disk application values are not migrated.
    pub fn rename_variable(&mut self, old: &str, new: &str) -> Result<(), String> {
        if old == new {
            return Ok(());
        }
        if !crate::app_data::valid_variable_name(new)
            || self.variables.iter().any(|variable| variable.name == new)
        {
            return Err(tr("Choose a unique, valid variable name.").into());
        }
        let Some(variable) = self
            .variables
            .iter_mut()
            .find(|variable| variable.name == old)
        else {
            return Err(tr("The selected variable no longer exists.").into());
        };
        variable.name = new.into();
        for node in self
            .pages
            .iter_mut()
            .chain(
                self.components
                    .iter_mut()
                    .map(|component| &mut component.page),
            )
            .flat_map(|page| &mut page.nodes)
        {
            if matches!(node.kind, 24 | 25 | 28) && node.config.variable == old {
                node.config.variable = new.into();
            }
            for binding in &mut node.bindings {
                if binding.variable == old {
                    binding.variable = new.into();
                }
            }
            for rule in &mut node.actions {
                if matches!(
                    rule.action,
                    ActionKind::WriteVariable | ActionKind::AppendRecord
                ) && rule.target == old
                {
                    rule.target = new.into();
                }
                if rule.source == ValueSource::Variable && rule.value == old {
                    rule.value = new.into();
                }
            }
        }
        Ok(())
    }

    /// Deleting an object/screen also removes rules that could otherwise point at it.
    pub fn prune_references(&mut self) {
        let pages: BTreeSet<_> = self.pages.iter().map(|page| page.id.clone()).collect();
        let live_objects: BTreeSet<_> = self
            .pages
            .iter()
            .flat_map(|page| &page.nodes)
            .map(|node| node.id.clone())
            .collect();
        let variables: BTreeSet<_> = self.variables.iter().map(|v| v.name.clone()).collect();
        for (page, component) in self.pages.iter_mut().map(|page| (page, false)).chain(
            self.components
                .iter_mut()
                .map(|component| (&mut component.page, true)),
        ) {
            let own_objects: BTreeSet<_> = page.nodes.iter().map(|node| node.id.clone()).collect();
            let objects = if component {
                &own_objects
            } else {
                &live_objects
            };
            for node in &mut page.nodes {
                node.actions.retain(|rule| {
                    (!rule.action.targets_widget() || objects.contains(&rule.target))
                        && (rule.action != ActionKind::Navigate || pages.contains(&rule.target))
                        && (!matches!(
                            rule.action,
                            ActionKind::WriteVariable | ActionKind::AppendRecord
                        ) || variables.contains(&rule.target))
                        && (!rule.action.uses_value()
                            || match rule.source {
                                ValueSource::Widget => objects.contains(&rule.value),
                                ValueSource::Variable => variables.contains(&rule.value),
                                _ => true,
                            })
                });
                node.bindings
                    .retain(|binding| variables.contains(&binding.variable));
            }
        }
    }

    pub fn remove_node(&mut self, page: usize, index: usize) {
        if let Some(page) = self.pages.get_mut(page) {
            page.remove(index);
            self.prune_references();
        }
    }

    pub fn remove_page(&mut self, index: usize) -> Result<(), String> {
        if self.pages.len() <= 1 {
            return Err(tr("A project needs at least one screen.").into());
        }
        if index >= self.pages.len() {
            return Err(tr("The selected screen no longer exists.").into());
        }
        self.pages.remove(index);
        self.prune_references();
        Ok(())
    }

    pub fn duplicate_page(&mut self, index: usize) -> Result<usize, String> {
        let Some(original) = self.pages.get(index) else {
            return Err(tr("The selected screen no longer exists.").into());
        };
        if self.pages.len() >= 128 || self.object_count() + original.nodes.len() > 10_000 {
            return Err(
                tr("Project exceeds the supported size (128 scenes, 10,000 blocks)").into(),
            );
        }
        let mut copy = original.clone();
        copy.regenerate_ids();
        copy.name = format!(
            "{} ({})",
            original.name.chars().take(240).collect::<String>(),
            tr("copy")
        );
        let mut staged = self.clone();
        staged.pages.push(copy);
        Self::parse(&serde_json::to_string(&staged).map_err(|error| error.to_string())?)?;
        let index = staged.pages.len() - 1;
        *self = staged;
        Ok(index)
    }

    pub fn parse(data: &str) -> Result<Self, String> {
        let mut p: Self = serde_json::from_str(data)
            .map_err(|e| crate::i18n::format("Ошибка формата проекта • {}", &[&e.to_string()]))?;
        if !(1..=PROJECT_VERSION).contains(&p.version) || p.kind >= 4 || p.pages.is_empty() {
            return Err(tr("Неизвестная версия или тип проекта").into());
        }
        if !["en", "ru"].contains(&p.language.as_str()) {
            return Err(tr("Unsupported project language").into());
        }
        if p.pages.len() > 128
            || p.components.len() > 128
            || p.name.len() > 1024
            || p.object_count() > 10_000
        {
            return Err(
                tr("Project exceeds the supported size (128 scenes, 10,000 blocks)").into(),
            );
        }
        if p.data_id.is_empty() && p.version <= 5 {
            p.data_id = crate::app_data::new_data_id();
        }
        crate::app_data::validate_data_id(&p.data_id)?;
        crate::app_data::validate_definitions(&p.variables)?;
        let mut identities = BTreeSet::new();
        for component in &p.components {
            if component.name.trim().is_empty()
                || component.name.len() > 1024
                || crate::app_data::validate_data_id(&component.id).is_err()
                || !identities.insert(component.id.clone())
            {
                return Err(tr("Every component needs a name and a unique, valid ID.").into());
            }
        }
        let mut action_count = 0usize;
        let mut action_bytes = 0usize;
        for page in p
            .pages
            .iter_mut()
            .chain(p.components.iter_mut().map(|component| &mut component.page))
        {
            if p.version <= 6 {
                if page.id.is_empty() {
                    page.id = new_object_id();
                }
                for node in &mut page.nodes {
                    if node.id.is_empty() {
                        node.id = new_object_id();
                    }
                    if node.name.is_empty() {
                        node.name = node.text.chars().take(160).collect();
                    }
                }
            }
            if crate::app_data::validate_data_id(&page.id).is_err()
                || !identities.insert(page.id.clone())
            {
                return Err(tr("Every screen needs a unique, valid ID.").into());
            }
            if page.layout_mode > 2 {
                return Err(tr("Unknown layout mode.").into());
            }
            if page.nodes.len() > 2000 || page.links.len() > 8000 || page.name.len() > 1024 {
                return Err(tr(
                    "Scene exceeds the supported size (2,000 blocks, 8,000 connections)",
                )
                .into());
            }
            if page.nodes.iter().any(|n| {
                n.kind >= BLOCKS.len()
                    || n.text.len() > 256 * 1024
                    || n.group.len() > 1024
                    || n.name.len() > 1024
                    || n.parent.len() > 96
                    || !(0.0..=3800.).contains(&n.x)
                    || !(0.0..=2900.).contains(&n.y)
            }) {
                return Err(tr("Некорректный блок").into());
            }
            if p.version == 1 {
                for n in &mut page.nodes {
                    n.layout = Layout {
                        left: n.x.round() as i32,
                        top: n.y.round() as i32,
                        accent: n.kind == 1,
                        ..Default::default()
                    };
                }
            }
            if p.version <= 6 {
                // Before format 7, flow layouts derived order from positions.
                let mut order: Vec<_> = (0..page.nodes.len()).collect();
                if page.layout_mode != 0 {
                    order.sort_by_key(|&index| {
                        let layout = &page.nodes[index].layout;
                        if page.layout_mode == 2 {
                            (layout.left, layout.top, index)
                        } else {
                            (layout.top, layout.left, index)
                        }
                    });
                }
                for (position, index) in order.into_iter().enumerate() {
                    page.nodes[index].layout.order = position as i32;
                }
            }
            for node in &page.nodes {
                if !identities.insert(node.id.clone()) {
                    return Err(tr("Every object needs a unique, valid ID.").into());
                }
                let a = &node.appearance;
                if ![&a.background, &a.foreground, &a.border]
                    .iter()
                    .all(|v| valid_color(v))
                    || !(6..=160).contains(&a.font_size)
                    || !(0..=100).contains(&a.radius)
                    || !(0..=20).contains(&a.border_width)
                    || a.style > 3
                    || a.align > 2
                    || !(8..=512).contains(&a.image_size)
                    || a.image.len() > 5 * 1024 * 1024
                    || a.image_name.len() > 1024
                    || node.code.len() > 256 * 1024
                    || !(0..=512).contains(&node.layout.spacing)
                    || !(0..=512).contains(&node.layout.padding)
                    || !(1..=64).contains(&node.layout.columns)
                    || !(0..=2000).contains(&node.layout.order)
                    || [
                        node.layout.left,
                        node.layout.top,
                        node.layout.width,
                        node.layout.height,
                    ]
                    .iter()
                    .any(|v| !(0..=10000).contains(v))
                {
                    return Err(tr("Некорректные настройки оформления или размер кода").into());
                }
                if node.actions.len() > 64 || node.bindings.len() > 4 {
                    return Err(tr(
                        "An object supports at most 64 actions and 4 property bindings.",
                    )
                    .into());
                }
                action_count = action_count.saturating_add(node.actions.len());
                action_bytes = action_bytes.saturating_add(
                    node.actions
                        .iter()
                        .map(|rule| rule.value.len())
                        .sum::<usize>(),
                );
                if let Some(error) = configuration_error(node)
                    .or_else(|| variable_reference_error(node, &p.variables))
                {
                    return Err(tr(error).into());
                }
            }
            page.validate_tree()?;
            for link in std::mem::take(&mut page.links) {
                page.connect_ports(link.from, link.outlet, link.to, link.inlet)?
            }
        }
        if action_count > 10_000 || action_bytes > MAX_EVENT_BYTES {
            return Err(tr(
                "Project actions exceed the supported size (10,000 actions, 16 MiB text).",
            )
            .into());
        }
        for node in p
            .pages
            .iter()
            .chain(p.components.iter().map(|component| &component.page))
            .flat_map(|page| &page.nodes)
        {
            for (index, binding) in node.bindings.iter().enumerate() {
                if node.bindings[..index]
                    .iter()
                    .any(|other| other.property == binding.property)
                {
                    return Err(
                        tr("Each object property can have only one variable binding.").into(),
                    );
                }
                if let Some(error) = p.binding_error(node, binding) {
                    return Err(error);
                }
            }
            for rule in &node.actions {
                if let Some(error) = p.action_error(node, rule) {
                    return Err(error);
                }
            }
        }
        p.version = PROJECT_VERSION;
        Ok(p)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        for k in 0..4 {
            for t in [true, false] {
                let p = Project::new(k, t);
                assert_eq!(
                    Project::parse(&serde_json::to_string(&p).unwrap()).unwrap(),
                    p
                )
            }
        }
    }
    #[test]
    fn edges() {
        let mut p = Project::new(1, true);
        let g = &mut p.pages[0];
        assert!(g.connect(0, 1).is_err());
        let j = g.add(4, 0., 0., "Да");
        g.connect(1, j).unwrap();
        assert!(g.connect(j, 1).is_err());
        assert!(g.connect(99, 1).is_err());
        g.remove(0);
        assert_eq!(g.links, [Connection::new(0, 1), Connection::new(0, 2)])
    }
    #[test]
    fn condition() {
        let mut g = Page::default();
        for k in [7, 4, 3, 2] {
            g.add(k, 0., 0., DEFAULT[k]);
        }
        for i in 0..3 {
            g.connect(i, i + 1).unwrap()
        }
        assert!(g.propagate(0, "Нет".into()).is_empty());
        assert_eq!(g.propagate(0, "Да".into()), [(3, "Готово".into())])
    }
    #[test]
    fn invalid() {
        let mut p = Project::new(1, true);
        p.pages[0].links.push(Connection::new(0, 123));
        assert!(Project::parse(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(Project::parse("invalid").is_err())
    }
    #[test]
    fn legacy_layout() {
        let mut old = serde_json::to_value(Project::new(1, true)).unwrap();
        old["version"] = 1.into();
        for node in old["pages"][0]["nodes"].as_array_mut().unwrap() {
            node.as_object_mut().unwrap().remove("layout");
        }
        let mut p = Project::parse(&old.to_string()).unwrap();
        let g = &mut p.pages[0];
        let l = g.nodes[0].layout.clone();
        assert_eq!(l.left, g.nodes[0].x as i32);
        g.drag(0, 88., 16.);
        assert_eq!(l, g.nodes[0].layout);
    }
    #[test]
    fn groups() {
        let mut p = Project::new(1, true);
        let g = &mut p.pages[0];
        for i in 0..2 {
            g.nodes[i].group = "a".into()
        }
        g.drag(0, 10., 0.);
        assert_eq!(g.nodes[1].x, 322.);
        assert_eq!(g.nodes[2].x, 48.)
    }
}

pub const SCHEME_NAMES: [&str; 7] = [
    "Пустая схема",
    "Приветствие",
    "Ввод текста",
    "Настройка переключателем",
    "Часы и сеть",
    "Обработка Python",
    "Обработка Rust",
];
pub const SCHEME_HELP: [&str; 7] = [
    "Начните с чистого холста.",
    "Кнопка передаёт сообщение через состояние в надпись.",
    "Введите строку и нажмите Enter, чтобы отобразить её ниже.",
    "Включение переключателя передаёт «Да» через условие.",
    "Сервисы обновляют две надписи с временем и статусом сети.",
    "Ввод текста → Python → результат. Пример переводит строку в верхний регистр.",
    "Ввод текста → Rust → результат. Для выполнения нужен rustc.",
];
impl Page {
    pub fn template(kind: usize) -> Self {
        Self::template_in(kind, crate::i18n::language())
    }
    pub fn template_in(kind: usize, language: &str) -> Self {
        let kind = kind.min(SCHEME_NAMES.len() - 1);
        let mut page = Self {
            name: in_language(language, SCHEME_NAMES[kind]).into(),
            ..Default::default()
        };
        let kinds: &[usize] = match kind {
            0 => &[],
            1 => &[1, 3, 2],
            2 => &[9, 2],
            3 => &[7, 4, 2],
            4 => &[5, 2, 6, 2],
            5 => &[9, 10, 2],
            _ => &[9, 11, 2],
        };
        for (index, &kind) in kinds.iter().enumerate() {
            page.add(
                kind,
                32. + (index % 3) as f64 * 230.,
                48. + (index / 3) as f64 * 140.,
                in_language(language, DEFAULT[kind]),
            );
        }
        let edges: &[(usize, usize)] = match kind {
            0 => &[],
            1 | 3 | 5 | 6 => &[(0, 1), (1, 2)],
            2 => &[(0, 1)],
            _ => &[(0, 1), (2, 3)],
        };
        for &(a, b) in edges {
            page.connect(a, b).unwrap();
        }
        page
    }
}

#[cfg(test)]
mod customization_tests {
    use super::*;
    #[test]
    fn templates_and_portable_styles() {
        for index in 0..SCHEME_NAMES.len() {
            let mut project = Project::new(1, false);
            project.pages = vec![Page::template(index)];
            for node in &mut project.pages[0].nodes {
                node.appearance.background = "#582a99".into();
                node.appearance.font_size = 23;
                node.appearance.image = include_bytes!("../tests/image.png").to_vec();
            }
            assert_eq!(
                Project::parse(&serde_json::to_string(&project).unwrap()).unwrap(),
                project
            );
        }
    }
    #[test]
    fn version_two_and_validation() {
        let mut old = serde_json::to_value(Project::new(1, true)).unwrap();
        old["version"] = 2.into();
        for node in old["pages"][0]["nodes"].as_array_mut().unwrap() {
            node.as_object_mut().unwrap().remove("appearance");
            node.as_object_mut().unwrap().remove("code");
        }
        let mut p = Project::parse(&old.to_string()).unwrap();
        assert_eq!(p.pages[0].nodes[0].appearance, Appearance::default());
        p.pages[0].nodes[0].appearance.background = "red; }".into();
        assert!(Project::parse(&serde_json::to_string(&p).unwrap()).is_err());
    }
}

#[cfg(test)]
mod release_tests {
    use super::*;

    #[test]
    fn language_belongs_to_the_project() {
        for (language, yes, no) in [("en", "Yes", "No"), ("ru", "Да", "Нет")] {
            let mut project = Project::new_in(1, false, language);
            project.pages = vec![Page::template_in(3, language)];
            assert_eq!(switch_value(language, true), yes);
            assert_eq!(switch_value(language, false), no);
            assert!(project.pages[0].propagate(0, yes.into()).len() == 1);
            assert!(project.pages[0].propagate(0, no.into()).is_empty());
            assert_eq!(
                Project::parse(&serde_json::to_string(&project).unwrap()).unwrap(),
                project
            );
        }
    }

    #[test]
    fn old_projects_keep_their_language_and_user_text() {
        let mut old = serde_json::to_value(Project::new_in(1, true, "ru")).unwrap();
        old["version"] = 3.into();
        old.as_object_mut().unwrap().remove("language");
        old["pages"][0]["nodes"][0]["text"] = "Проект / custom {} text".into();
        let project = Project::parse(&old.to_string()).unwrap();
        assert_eq!(project.version, PROJECT_VERSION);
        assert_eq!(project.language, "ru");
        assert_eq!(project.pages[0].nodes[0].text, "Проект / custom {} text");
        assert_eq!(
            Project::new_in(1, true, "en").pages[0].nodes[0].text,
            "Start"
        );
    }

    #[test]
    fn oversized_graph_and_unknown_language_are_rejected() {
        let mut project = Project::new_in(1, false, "en");
        project.language = "unknown".into();
        assert!(Project::parse(&serde_json::to_string(&project).unwrap()).is_err());
        project.language = "en".into();
        project.pages.resize(129, Page::default());
        assert!(Project::parse(&serde_json::to_string(&project).unwrap()).is_err());
    }
}

#[cfg(test)]
mod workflow_tests {
    use super::*;

    fn chain(kinds: &[usize]) -> Page {
        let mut page = Page::default();
        for &kind in kinds {
            page.add(kind, 0., 0., DEFAULT[kind]);
        }
        for index in 0..kinds.len().saturating_sub(1) {
            page.connect(index, index + 1).unwrap();
        }
        page
    }
    fn values(events: Vec<FlowEvent>) -> Vec<String> {
        events
            .into_iter()
            .filter_map(|event| match event {
                FlowEvent::Value(_, value) => Some(value),
                _ => None,
            })
            .collect()
    }
    #[test]
    fn text_pipeline_supports_unicode_and_multiple_substitutions() {
        let mut page = chain(&[9, 12, 13, 2]);
        page.nodes[1].config.operation = "uppercase".into();
        page.nodes[2].text = "{value} / {value}".into();
        assert_eq!(
            values(page.dispatch(0, "ёж".into(), &mut GraphState::default())),
            ["ЁЖ / ЁЖ"]
        );
        page.nodes[1].config.operation = "length".into();
        assert_eq!(
            values(page.dispatch(0, "ёж🙂".into(), &mut GraphState::default())),
            ["3 / 3"]
        );
        page.nodes[1].config.operation = "words".into();
        assert_eq!(
            values(page.dispatch(0, " two\n words  ".into(), &mut GraphState::default())),
            ["2 / 2"]
        );
    }
    #[test]
    fn math_rejects_bad_input_division_by_zero_and_overflow() {
        let mut page = chain(&[9, 14, 2]);
        page.nodes[1].config.operation = "multiply".into();
        page.nodes[1].config.number = 2.5;
        assert_eq!(
            values(page.dispatch(0, "4".into(), &mut GraphState::default())),
            ["10"]
        );
        for input in ["not a number", "NaN", "inf", "1e309"] {
            assert!(matches!(
                page.dispatch(0, input.into(), &mut GraphState::default())
                    .as_slice(),
                [FlowEvent::Error(1, _)]
            ));
        }
        page.nodes[1].config.operation = "divide".into();
        page.nodes[1].config.number = 0.;
        assert!(matches!(
            page.dispatch(0, "4".into(), &mut GraphState::default())
                .as_slice(),
            [FlowEvent::Error(1, _)]
        ));
        page.nodes[1].config.operation = "multiply".into();
        page.nodes[1].config.number = 1e308;
        assert!(matches!(
            page.dispatch(0, "10".into(), &mut GraphState::default())
                .as_slice(),
            [FlowEvent::Error(1, _)]
        ));
    }
    #[test]
    fn filters_report_dropped_values_without_modifying_passed_text() {
        let mut page = chain(&[9, 15, 2]);
        page.nodes[1].text = "Rust".into();
        assert_eq!(
            values(page.dispatch(0, "Learn Rust!".into(), &mut GraphState::default())),
            ["Learn Rust!"]
        );
        assert_eq!(
            page.dispatch(0, "rust".into(), &mut GraphState::default()),
            [FlowEvent::Filtered(1)]
        );
        page.nodes[1].config.operation = "not_contains".into();
        assert_eq!(
            values(page.dispatch(0, "rust".into(), &mut GraphState::default())),
            ["rust"]
        );
    }
    #[test]
    fn counter_is_session_state_and_reset_is_explicit() {
        let mut page = chain(&[1, 16, 2]);
        page.nodes[1].config.minimum = 10.;
        page.nodes[1].config.step = 2.;
        let mut state = GraphState::default();
        for expected in ["12", "14"] {
            assert_eq!(
                values(page.dispatch(0, "click".into(), &mut state)),
                [expected]
            );
        }
        assert_eq!(
            values(page.dispatch(0, " reset ".into(), &mut state)),
            ["10"]
        );
        assert_eq!(values(page.dispatch(0, "click".into(), &mut state)), ["12"]);
        assert_eq!(
            values(page.dispatch(0, "click".into(), &mut GraphState::default())),
            ["12"]
        );
    }
    #[test]
    fn a_converging_event_does_not_increment_one_counter_twice() {
        let mut page = Page::default();
        for kind in [1, 3, 3, 16, 2] {
            page.add(kind, 0., 0., DEFAULT[kind]);
        }
        for (a, b) in [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4)] {
            page.connect(a, b).unwrap();
        }
        assert_eq!(
            values(page.dispatch(0, "click".into(), &mut GraphState::default())),
            ["1"]
        );
    }
    #[test]
    fn delay_returns_deferred_work_with_the_original_value() {
        let mut page = chain(&[9, 17, 2]);
        page.nodes[1].config.delay_ms = 125;
        assert_eq!(
            page.dispatch(0, "snapshot".into(), &mut GraphState::default()),
            [FlowEvent::Delay(1, "snapshot".into(), 125)]
        );
        assert_eq!(
            values(page.dispatch(1, "snapshot".into(), &mut GraphState::default())),
            ["snapshot"]
        );
    }
    #[test]
    fn json_pointer_handles_arrays_escaped_keys_and_missing_values() {
        let mut page = chain(&[9, 22, 2]);
        let input = r#"{"items":[{"a/b":"hello"}],"null":null}"#;
        page.nodes[1].text = "/items/0/a~1b".into();
        assert_eq!(
            values(page.dispatch(0, input.into(), &mut GraphState::default())),
            ["hello"]
        );
        page.nodes[1].text = "/null".into();
        assert_eq!(
            values(page.dispatch(0, input.into(), &mut GraphState::default())),
            ["null"]
        );
        page.nodes[1].text = "/missing".into();
        assert!(matches!(
            page.dispatch(0, input.into(), &mut GraphState::default())
                .as_slice(),
            [FlowEvent::Error(1, _)]
        ));
        assert!(matches!(
            page.dispatch(0, "invalid".into(), &mut GraphState::default())
                .as_slice(),
            [FlowEvent::Error(1, _)]
        ));
    }
    #[test]
    fn signal_and_format_growth_are_bounded_before_allocation() {
        let mut page = chain(&[9, 13, 2]);
        page.nodes[1].text = "{value}{value}".repeat(2000);
        assert!(matches!(
            page.dispatch(0, "x".repeat(MAX_SIGNAL_BYTES), &mut GraphState::default())
                .as_slice(),
            [FlowEvent::Error(1, _)]
        ));
        assert!(matches!(
            page.dispatch(
                0,
                "x".repeat(MAX_SIGNAL_BYTES + 1),
                &mut GraphState::default()
            )
            .as_slice(),
            [FlowEvent::Error(0, _)]
        ));
    }
    #[test]
    fn broad_fan_out_cannot_clone_unbounded_signal_data() {
        let mut page = Page::default();
        page.add(9, 0., 0., "Input");
        for _ in 0..40 {
            let target = page.add(2, 0., 0., "Output");
            page.connect(0, target).unwrap();
        }
        let events = page.dispatch(
            0,
            "x".repeat(MAX_SIGNAL_BYTES / 2),
            &mut GraphState::default(),
        );
        assert!(matches!(events.last(), Some(FlowEvent::Error(_, _))));
        let payloads = values(events);
        assert!(payloads.len() < 40);
        assert!(payloads.iter().map(String::len).sum::<usize>() <= MAX_EVENT_BYTES);
    }
    #[test]
    fn old_projects_receive_safe_default_settings() {
        let mut data = serde_json::to_value(Project::new_in(1, true, "en")).unwrap();
        data["version"] = 4.into();
        for page in data["pages"].as_array_mut().unwrap() {
            page.as_object_mut().unwrap().remove("layout_mode");
            for node in page["nodes"].as_array_mut().unwrap() {
                node.as_object_mut().unwrap().remove("config");
            }
        }
        let project = Project::parse(&data.to_string()).unwrap();
        assert_eq!(project.version, PROJECT_VERSION);
        assert_eq!(project.pages[0].layout_mode, 0);
        assert_eq!(project.pages[0].nodes[0].config, BlockConfig::default());
    }
    #[test]
    fn every_new_block_round_trips_and_bad_settings_fail_validation() {
        let mut project = Project::new_in(1, false, "en");
        project.variables.push(crate::app_data::Variable {
            name: "tasks".into(),
            kind: crate::app_data::ValueKind::List,
            initial: serde_json::json!([]),
            persistent: true,
        });
        for kind in 0..BLOCKS.len() {
            let index = project.pages[0].add(kind, 0., 0., DEFAULT[kind]);
            if matches!(kind, 24 | 25 | 28) {
                project.pages[0].nodes[index].config.variable = "tasks".into();
            }
        }
        for mode in 0..3 {
            project.pages[0].layout_mode = mode;
            assert_eq!(
                Project::parse(&serde_json::to_string(&project).unwrap()).unwrap(),
                project
            );
        }
        for (kind, field, value) in [
            (12, "operation", serde_json::json!("execute")),
            (17, "delay_ms", serde_json::json!(60001)),
            (18, "step", serde_json::json!(0)),
            (19, "options", serde_json::json!([])),
            (23, "max_items", serde_json::json!(1001)),
        ] {
            let mut data = serde_json::to_value(&project).unwrap();
            data["pages"][0]["nodes"][kind]["config"][field] = value;
            assert!(Project::parse(&data.to_string()).is_err(), "{kind}:{field}");
        }
        project.pages[0].layout_mode = 3;
        assert!(Project::parse(&serde_json::to_string(&project).unwrap()).is_err());
    }
    #[test]
    fn new_ports_enforce_direction_and_acyclic_behavior() {
        let mut page = chain(&[18, 14, 17, 20]);
        assert!(page.connect(2, 1).is_err());
        assert!(page.connect(3, 1).is_err());
        assert!(page.connect(1, 0).is_err());
        assert!(block_visible(18) && block_source(18) && !block_target(18));
        assert!(block_visible(23) && block_target(23) && !block_source(23));
    }
}

#[cfg(test)]
mod data_flow_tests {
    use super::*;

    fn graph(kinds: &[usize]) -> Page {
        let mut page = Page::default();
        for &kind in kinds {
            page.add(kind, 0., 0., DEFAULT[kind]);
        }
        page
    }
    fn destinations(events: &[FlowEvent]) -> Vec<(usize, String)> {
        events
            .iter()
            .filter_map(|event| match event {
                FlowEvent::Value(index, value) => Some((*index, value.clone())),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn format_five_imports_legacy_links_and_gets_a_stable_saved_data_identity() {
        let mut old = serde_json::to_value(Project::new_in(1, true, "en")).unwrap();
        old["version"] = 5.into();
        old.as_object_mut().unwrap().remove("variables");
        old.as_object_mut().unwrap().remove("data_id");
        old["pages"][0]["links"] = serde_json::json!([[0, 1], [1, 2]]);
        let imported = Project::parse(&old.to_string()).unwrap();
        assert_eq!(imported.version, PROJECT_VERSION);
        assert!(crate::app_data::validate_data_id(&imported.data_id).is_ok());
        assert_eq!(
            imported.pages[0].links,
            [Connection::new(0, 1), Connection::new(1, 2)]
        );
        let reread = Project::parse(&serde_json::to_string(&imported).unwrap()).unwrap();
        assert_eq!(reread, imported);
        let mut new_data = serde_json::to_value(&reread).unwrap();
        new_data["data_id"] = "../escape".into();
        assert!(Project::parse(&new_data.to_string()).is_err());
        new_data["data_id"] = "".into();
        assert!(Project::parse(&new_data.to_string()).is_err());
    }

    #[test]
    fn branch_uses_distinct_yes_and_no_outputs_without_altering_the_value() {
        let mut page = graph(&[9, 26, 2, 2]);
        page.nodes[1].text = "yes".into();
        page.connect(0, 1).unwrap();
        page.connect_ports(1, Outlet::Yes, 2, Inlet::Value).unwrap();
        page.connect_ports(1, Outlet::No, 3, Inlet::Value).unwrap();
        let mut state = GraphState::default();
        assert_eq!(
            destinations(&page.dispatch(0, "yes".into(), &mut state)),
            [(2, "yes".into())]
        );
        assert_eq!(
            destinations(&page.dispatch(0, "YES".into(), &mut state)),
            [(3, "YES".into())]
        );
        page.nodes[1].config.operation = "is_empty".into();
        assert_eq!(
            destinations(&page.dispatch(0, "  \t".into(), &mut state)),
            [(2, "  \t".into())]
        );
        page.nodes[1].config.operation = "greater".into();
        page.nodes[1].config.number = 10.;
        assert_eq!(
            destinations(&page.dispatch(0, "11".into(), &mut state)),
            [(2, "11".into())]
        );
        assert!(matches!(
            page.dispatch(0, "bad".into(), &mut state).as_slice(),
            [FlowEvent::Error(1, _)]
        ));
    }

    #[test]
    fn numeric_errors_follow_error_outlets_without_firing_success_outputs() {
        let mut page = graph(&[9, 14, 2, 2]);
        page.connect(0, 1).unwrap();
        page.connect(1, 2).unwrap();
        page.connect_ports(1, Outlet::Error, 3, Inlet::Value)
            .unwrap();
        let events = page.dispatch(0, "not numeric".into(), &mut GraphState::default());
        assert!(matches!(events.first(), Some(FlowEvent::CaughtError(1, _))));
        let delivered = destinations(&events);
        assert_eq!(delivered.len(), 1);
        assert_eq!(delivered[0].0, 3);
        assert!(!delivered[0].1.is_empty());
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, FlowEvent::Error(..)))
        );
        let values = destinations(&page.dispatch_from(
            1,
            Outlet::Error,
            "external failure".into(),
            &mut GraphState::default(),
        ));
        assert_eq!(values, [(3, "external failure".into())]);
    }

    #[test]
    fn calculate_latches_distinct_inputs_and_runs_only_on_an_explicit_event() {
        let mut page = graph(&[9, 9, 1, 27, 2]);
        page.connect_ports(0, Outlet::Value, 3, Inlet::A).unwrap();
        page.connect_ports(1, Outlet::Value, 3, Inlet::B).unwrap();
        page.connect_ports(2, Outlet::Value, 3, Inlet::Run).unwrap();
        page.connect(3, 4).unwrap();
        let mut state = GraphState::default();
        assert!(matches!(
            page.dispatch(2, "run".into(), &mut state).as_slice(),
            [FlowEvent::Error(3, _)]
        ));
        assert_eq!(
            page.dispatch(0, "12.5".into(), &mut state),
            [FlowEvent::Latched(3, Inlet::A, "12.5".into())]
        );
        assert_eq!(
            page.dispatch(1, "4".into(), &mut state),
            [FlowEvent::Latched(3, Inlet::B, "4".into())]
        );
        assert_eq!(
            destinations(&page.dispatch(2, "run".into(), &mut state)),
            [(4, "50".into())]
        );
        // A failed edit invalidates the previous operand instead of reusing stale data.
        assert!(matches!(
            page.dispatch(0, "bad".into(), &mut state).as_slice(),
            [FlowEvent::Error(3, _)]
        ));
        assert!(matches!(
            page.dispatch(2, "run".into(), &mut state).as_slice(),
            [FlowEvent::Error(3, _)]
        ));
    }

    #[test]
    fn one_event_can_fill_both_calculate_inputs_and_run_regardless_of_link_order() {
        let mut page = graph(&[9, 27, 2]);
        page.connect_ports(0, Outlet::Value, 1, Inlet::Run).unwrap();
        page.connect_ports(0, Outlet::Value, 1, Inlet::B).unwrap();
        page.connect_ports(0, Outlet::Value, 1, Inlet::A).unwrap();
        page.connect(1, 2).unwrap();
        let mut state = GraphState::default();
        assert_eq!(
            destinations(&page.dispatch(0, "7".into(), &mut state)),
            [(2, "49".into())]
        );
        assert!(page.connect_ports(0, Outlet::Value, 1, Inlet::A).is_err());
        assert!(
            page.connect_ports(1, Outlet::Value, 0, Inlet::Value)
                .is_err()
        );
        assert!(page.connect_ports(0, Outlet::Yes, 1, Inlet::A).is_err());
        assert!(
            page.connect_ports(0, Outlet::Value, 1, Inlet::Value)
                .is_err()
        );
    }

    #[test]
    fn dependent_calculations_see_updated_upstream_values_in_the_same_event() {
        let mut page = graph(&[9, 27, 27, 2]);
        for (from, outlet, to, inlet) in [
            (0, Outlet::Value, 2, Inlet::Run),
            (0, Outlet::Value, 2, Inlet::B),
            (0, Outlet::Value, 1, Inlet::Run),
            (0, Outlet::Value, 1, Inlet::B),
            (0, Outlet::Value, 1, Inlet::A),
            (1, Outlet::Value, 2, Inlet::A),
            (2, Outlet::Value, 3, Inlet::Value),
        ] {
            page.connect_ports(from, outlet, to, inlet).unwrap();
        }
        let events = page.dispatch(0, "3".into(), &mut GraphState::default());
        assert_eq!(destinations(&events), [(3, "27".into())]);
    }

    #[test]
    fn calculate_rejects_division_by_zero_and_overflow() {
        let mut page = graph(&[9, 9, 1, 27, 2, 2]);
        page.connect_ports(0, Outlet::Value, 3, Inlet::A).unwrap();
        page.connect_ports(1, Outlet::Value, 3, Inlet::B).unwrap();
        page.connect_ports(2, Outlet::Value, 3, Inlet::Run).unwrap();
        page.connect(3, 4).unwrap();
        page.connect_ports(3, Outlet::Error, 5, Inlet::Value)
            .unwrap();
        let mut state = GraphState::default();
        page.nodes[3].config.operation = "divide".into();
        page.dispatch(0, "3".into(), &mut state);
        page.dispatch(1, "0".into(), &mut state);
        let output = destinations(&page.dispatch(2, "run".into(), &mut state));
        assert_eq!(output.len(), 1);
        assert_eq!(output[0].0, 5);
        page.nodes[3].config.operation = "multiply".into();
        page.dispatch(0, "1e308".into(), &mut state);
        page.dispatch(1, "10".into(), &mut state);
        assert_eq!(
            destinations(&page.dispatch(2, "run".into(), &mut state))[0].0,
            5
        );
    }

    #[test]
    fn variable_references_and_record_initial_values_are_checked_at_import() {
        let mut p = Project::new_in(1, false, "en");
        let i = p.pages[0].add(28, 0., 0., "Tasks");
        p.pages[0].nodes[i].config.variable = "tasks".into();
        assert!(Project::parse(&serde_json::to_string(&p).unwrap()).is_err());
        p.variables.push(crate::app_data::Variable {
            name: "tasks".into(),
            kind: crate::app_data::ValueKind::List,
            initial: serde_json::json!([]),
            persistent: true,
        });
        assert_eq!(
            Project::parse(&serde_json::to_string(&p).unwrap()).unwrap(),
            p
        );
        p.variables[0].initial = serde_json::json!([{"unexpected":"record"}]);
        assert!(Project::parse(&serde_json::to_string(&p).unwrap()).is_err());
        p.variables[0].kind = crate::app_data::ValueKind::Text;
        p.variables[0].initial = serde_json::json!("text");
        assert!(Project::parse(&serde_json::to_string(&p).unwrap()).is_err());
    }

    #[test]
    fn runtime_data_blocks_emit_requests_and_named_connections_survive_serialization() {
        let mut p = Project::new_in(1, false, "en");
        p.variables.push(crate::app_data::Variable {
            name: "name".into(),
            kind: crate::app_data::ValueKind::Text,
            initial: serde_json::json!(""),
            persistent: true,
        });
        let page = &mut p.pages[0];
        for kind in [9, 25, 2, 2] {
            page.add(kind, 0., 0., DEFAULT[kind]);
        }
        page.nodes[1].config.variable = "name".into();
        page.connect(0, 1).unwrap();
        page.connect(1, 2).unwrap();
        page.connect_ports(1, Outlet::Error, 3, Inlet::Value)
            .unwrap();
        assert_eq!(
            page.dispatch(0, "Ada".into(), &mut GraphState::default()),
            [FlowEvent::Value(1, "Ada".into())]
        );
        let serialized = serde_json::to_string(&p).unwrap();
        assert!(serialized.contains("\"outlet\":\"error\""));
        assert_eq!(Project::parse(&serialized).unwrap(), p);
    }
}
