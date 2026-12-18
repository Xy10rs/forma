//! Pure editor operations. These never execute a block or change application data.
use crate::model::{
    ActionKind, BLOCKS, Component, Connection, Inlet, Page, Project, ValueSource, block_container,
    block_inlets, block_outlets, block_source, block_target, block_visible, configuration_error,
    new_object_id, variable_reference_error,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[cfg(test)]
mod studio_workflow_tests {
    use super::*;
    use crate::app_data::{ValueKind, Variable};
    use crate::model::{ActionRule, EventKind, PropertyBinding, PropertyKind};

    fn project() -> Project {
        let mut project = Project::new_in(1, false, "en");
        project.variables.push(Variable {
            name: "title".into(),
            kind: ValueKind::Text,
            initial: serde_json::json!("Hello"),
            persistent: true,
        });
        let page = &mut project.pages[0];
        for kind in [29, 9, 1, 2, 2] {
            page.add(kind, 0., 0., "Element");
        }
        let root = page.nodes[0].id.clone();
        for index in 1..4 {
            page.set_parent(index, &root).unwrap();
        }
        page.nodes[1].bindings.push(PropertyBinding {
            property: PropertyKind::Value,
            variable: "title".into(),
            two_way: true,
        });
        page.nodes[2].actions = vec![
            ActionRule {
                event: EventKind::Click,
                action: ActionKind::SetText,
                target: page.nodes[3].id.clone(),
                source: ValueSource::Widget,
                value: page.nodes[1].id.clone(),
            },
            ActionRule {
                event: EventKind::Click,
                action: ActionKind::SetText,
                target: page.nodes[4].id.clone(),
                source: ValueSource::Literal,
                value: "Outside".into(),
            },
            ActionRule {
                event: EventKind::Click,
                action: ActionKind::Navigate,
                target: page.id.clone(),
                ..Default::default()
            },
        ];
        page.connect(2, 3).unwrap();
        project
    }

    #[test]
    fn copy_paste_remaps_subtrees_and_internal_rules_without_merging_identities() {
        let mut project = project();
        let page = &mut project.pages[0];
        let fragment = copy_selection(page, 0);
        assert_eq!(fragment.nodes.len(), 4);
        assert_eq!(fragment.nodes[0].id, page.nodes[0].id);
        assert_eq!(fragment.links, [Connection::new(2, 3)]);
        let inserted = paste(page, &fragment).unwrap();
        assert_eq!(inserted, [5, 6, 7, 8]);
        assert_ne!(page.nodes[5].id, page.nodes[0].id);
        assert_eq!(page.nodes[6].parent, page.nodes[5].id);
        assert_eq!(page.nodes[7].actions[0].target, page.nodes[8].id);
        assert_eq!(page.nodes[7].actions[0].value, page.nodes[6].id);
        assert_eq!(page.nodes[7].actions[1].target, page.nodes[4].id);
        assert_eq!(page.nodes[7].actions[2].target, page.id);
        assert_eq!(page.links[1], Connection::new(7, 8));
        let mut other = Page::default();
        paste(&mut other, &fragment).unwrap();
        assert_eq!(other.nodes[2].actions.len(), 2);
        assert_eq!(other.nodes[2].actions[0].target, other.nodes[3].id);
        assert_eq!(other.nodes[2].actions[1].action, ActionKind::Navigate);
        project.pages.push(other);
        assert_eq!(
            Project::parse(&serde_json::to_string(&project).unwrap()).unwrap(),
            project
        );
    }

    #[test]
    fn components_are_independent_snapshots_with_detached_external_references() {
        let mut project = project();
        let component = save_component(&mut project, 0, 0, "Reusable form").unwrap();
        assert_eq!(project.object_count(), 9);
        let saved = project.components[component].clone();
        assert_eq!(saved.page.nodes.len(), 4);
        assert_eq!(saved.page.nodes[2].actions.len(), 2);
        assert_eq!(
            saved.page.nodes[2].actions[0].target,
            saved.page.nodes[3].id
        );
        assert_eq!(saved.page.nodes[2].actions[1].target, project.pages[0].id);
        assert_ne!(saved.page.nodes[0].id, project.pages[0].nodes[0].id);
        let parent = project.pages[0].add(32, 0., 0., "Container");
        let parent_id = project.pages[0].nodes[parent].id.clone();
        let inserted = insert_component(&mut project, 0, component, &parent_id).unwrap();
        assert_eq!(project.object_count(), 14);
        assert_eq!(project.pages[0].nodes[inserted[0]].parent, parent_id);
        assert_eq!(
            project.pages[0].nodes[inserted[1]].parent,
            project.pages[0].nodes[inserted[0]].id
        );
        project.pages[0].nodes[inserted[1]].text = "Edited instance".into();
        assert_eq!(project.components[component], saved);
        update_component(&mut project, component, 0, inserted[0]).unwrap();
        assert_eq!(project.components[component].id, saved.id);
        assert_eq!(project.components[component].name, saved.name);
        assert_eq!(
            project.components[component].page.nodes[1].text,
            "Edited instance"
        );
        assert!(
            project.components[component].page.nodes[0]
                .parent
                .is_empty()
        );
        assert_eq!(project.pages[0].nodes[1].text, "Element");
        assert_eq!(
            Project::parse(&serde_json::to_string(&project).unwrap()).unwrap(),
            project
        );
    }

    #[test]
    fn failed_component_and_clipboard_operations_are_atomic() {
        let mut project = project();
        let component = save_component(&mut project, 0, 0, "Form").unwrap();
        let before = project.clone();
        assert!(insert_component(&mut project, 0, component, "missing-parent").is_err());
        assert_eq!(project, before);
        assert!(save_component(&mut project, 0, 0, " ").is_err());
        assert_eq!(project, before);
        assert!(update_component(&mut project, component, 0, 999).is_err());
        assert_eq!(project, before);
        let mut fragment = copy_selection(&project.pages[0], 0);
        fragment.nodes[1].id = fragment.nodes[0].id.clone();
        assert!(paste(&mut project.pages[0], &fragment).is_err());
        assert_eq!(project, before);
        let mut bad = project.clone();
        bad.components[0].page.nodes[2].actions[0].target = bad.pages[0].nodes[3].id.clone();
        assert!(Project::parse(&serde_json::to_string(&bad).unwrap()).is_err());

        let mut page = project.pages[0].clone();
        let fragment = copy_selection(&page, 0);
        let rule = ActionRule {
            event: EventKind::Click,
            action: ActionKind::SetText,
            target: page.nodes[3].id.clone(),
            source: ValueSource::Literal,
            value: "bounded".into(),
        };
        let mut remaining = 10_000
            - page
                .nodes
                .iter()
                .map(|node| node.actions.len())
                .sum::<usize>();
        while remaining != 0 {
            let index = page.add(1, 0., 0., "Action source");
            let count = remaining.min(64);
            page.nodes[index].actions = vec![rule.clone(); count];
            remaining -= count;
        }
        let before = page.clone();
        assert!(paste(&mut page, &fragment).is_err());
        assert_eq!(page, before);
    }

    #[test]
    fn variable_usage_and_rename_include_saved_components_and_action_sources() {
        let mut project = project();
        project.pages[0].nodes[2].actions.push(ActionRule {
            event: EventKind::Click,
            action: ActionKind::WriteVariable,
            target: "title".into(),
            source: ValueSource::Variable,
            value: "title".into(),
        });
        save_component(&mut project, 0, 0, "Form").unwrap();
        project.pages[0].nodes.clear();
        project.pages[0].links.clear();
        assert!(project.variable_is_used("title"));
        project.rename_variable("title", "caption").unwrap();
        assert!(!project.variable_is_used("title"));
        assert!(project.variable_is_used("caption"));
        let component = &project.components[0].page;
        assert_eq!(component.nodes[1].bindings[0].variable, "caption");
        let action = component.nodes[2].actions.last().unwrap();
        assert_eq!(action.target, "caption");
        assert_eq!(action.value, "caption");
        assert!(Project::parse(&serde_json::to_string(&project).unwrap()).is_ok());
        let before = project.clone();
        assert!(project.rename_variable("caption", "invalid name").is_err());
        assert_eq!(project, before);
    }

    #[test]
    fn diagnostics_understand_visual_actions_bindings_and_object_names() {
        let mut project = project();
        project.pages[0].nodes[1].name = "Customer name input".into();
        project.pages[0].links.clear();
        assert!(!inspect(&project).iter().any(|issue| {
            issue.node == Some(1) && issue.code == "event_without_output"
                || issue.node == Some(2) && issue.code == "event_without_output"
        }));
        assert_eq!(
            search(&project, "customer name"),
            [SearchHit {
                page: 0,
                node: Some(1)
            }]
        );
        project.pages[0].nodes[1].bindings[0].variable = "missing".into();
        project.pages[0].nodes[2].actions[0].target = "missing".into();
        let issues = inspect(&project);
        assert!(
            issues
                .iter()
                .any(|issue| issue.node == Some(1) && issue.code == "invalid_binding")
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.node == Some(2) && issue.code == "invalid_action")
        );
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Issue {
    pub severity: Severity,
    pub page: usize,
    pub node: Option<usize>,
    /// Stable identifier; the human-readable message follows the editor language.
    pub code: &'static str,
    pub message: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchHit {
    pub page: usize,
    pub node: Option<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutlineEntry {
    pub node: usize,
    pub incoming: usize,
    pub outgoing: usize,
    pub reachable: bool,
}

fn text<'a>(english: &'a str, russian: &'a str) -> &'a str {
    if crate::i18n::language() == "ru" {
        russian
    } else {
        english
    }
}

fn event_source(kind: usize) -> bool {
    matches!(
        kind,
        0 | 1 | 5 | 6 | 7 | 9 | 18 | 19 | 21 | 24 | 28 | 34..=36 | 39 | 41 | 42
    )
}

fn degrees(page: &Page) -> (Vec<usize>, Vec<usize>, Vec<Vec<usize>>) {
    let mut incoming = vec![0; page.nodes.len()];
    let mut outgoing = vec![0; page.nodes.len()];
    let mut children = vec![Vec::new(); page.nodes.len()];
    for link in &page.links {
        let (from, to) = (link.from, link.to);
        if from < page.nodes.len() && to < page.nodes.len() {
            incoming[to] += 1;
            outgoing[from] += 1;
            children[from].push(to);
        }
    }
    for (from, node) in page.nodes.iter().enumerate() {
        for rule in &node.actions {
            if rule.action.targets_widget()
                && let Some(to) = page.node_index(&rule.target)
            {
                incoming[to] += 1;
                outgoing[from] += 1;
                children[from].push(to);
            }
        }
    }
    (incoming, outgoing, children)
}

/// Reachability means an event can reach the block, not that a condition will pass.
pub fn outline(page: &Page) -> Vec<OutlineEntry> {
    let (incoming, outgoing, children) = degrees(page);
    let mut reachable = vec![false; page.nodes.len()];
    let mut pending: VecDeque<_> = page
        .nodes
        .iter()
        .enumerate()
        .filter_map(|(index, node)| {
            (event_source(node.kind)
                || node
                    .actions
                    .iter()
                    .any(|rule| rule.event == crate::model::EventKind::Open))
            .then_some(index)
        })
        .collect();
    while let Some(index) = pending.pop_front() {
        if std::mem::replace(&mut reachable[index], true) {
            continue;
        }
        pending.extend(children[index].iter().copied());
    }
    (0..page.nodes.len())
        .map(|node| OutlineEntry {
            node,
            incoming: incoming[node],
            outgoing: outgoing[node],
            reachable: reachable[node],
        })
        .collect()
}

fn topological(page: &Page) -> Result<(Vec<usize>, Vec<Vec<usize>>), String> {
    let mut seen = BTreeSet::new();
    let mut incoming = vec![0usize; page.nodes.len()];
    let mut children = vec![Vec::new(); page.nodes.len()];
    for link in &page.links {
        let (from, to) = (link.from, link.to);
        if from >= page.nodes.len()
            || to >= page.nodes.len()
            || !block_outlets(page.nodes[from].kind).contains(&link.outlet)
            || !block_inlets(page.nodes[to].kind).contains(&link.inlet)
            || !seen.insert(*link)
        {
            return Err(text(
                "A connection is invalid. Repair it before arranging or copying this graph.",
                "В схеме есть некорректная связь. Исправьте её перед упорядочиванием или копированием.",
            )
            .into());
        }
        incoming[to] += 1;
        children[from].push(to);
    }
    for list in &mut children {
        list.sort_unstable();
    }
    let mut ready: BTreeSet<_> = incoming
        .iter()
        .enumerate()
        .filter_map(|(index, &count)| (count == 0).then_some(index))
        .collect();
    let mut order = Vec::with_capacity(page.nodes.len());
    while let Some(index) = ready.pop_first() {
        order.push(index);
        for &next in &children[index] {
            incoming[next] -= 1;
            if incoming[next] == 0 {
                ready.insert(next);
            }
        }
    }
    if order.len() != page.nodes.len() {
        return Err(text(
            "The graph contains a cycle. Remove the cycle before continuing.",
            "В схеме есть цикл. Удалите циклическую связь перед продолжением.",
        )
        .into());
    }
    Ok((order, children))
}

/// Actionable static checks. Static labels and deliberately filtered branches are valid.
pub fn inspect(project: &Project) -> Vec<Issue> {
    let mut issues = Vec::new();
    if let Err(error) = crate::app_data::validate_definitions(&project.variables)
        .and_then(|_| crate::app_data::validate_data_id(&project.data_id))
    {
        issues.push(Issue {
            severity: Severity::Error,
            page: 0,
            node: None,
            code: "invalid_application_data",
            message: error,
        });
    }
    if project.pages.is_empty() {
        issues.push(Issue {
            severity: Severity::Error,
            page: 0,
            node: None,
            code: "no_pages",
            message: text("Add a graph to this project.", "Добавьте схему в проект.").into(),
        });
    }
    for (page_index, page) in project.pages.iter().enumerate() {
        let mut add = |severity, node, code, message: &str| {
            issues.push(Issue {
                severity,
                page: page_index,
                node,
                code,
                message: message.into(),
            });
        };
        if page.nodes.is_empty() {
            add(
                Severity::Info,
                None,
                "empty_graph",
                text(
                    "This graph is empty. Start with a template or add an event and an output.",
                    "Эта схема пуста. Выберите шаблон или добавьте событие и получателя.",
                ),
            );
            continue;
        }
        if let Err(error) = topological(page) {
            add(Severity::Error, None, "invalid_graph", &error);
        }
        if let Err(error) = page.validate_tree() {
            add(Severity::Error, None, "invalid_object_tree", &error);
        }
        let entries = outline(page);
        for (index, (node, entry)) in page.nodes.iter().zip(&entries).enumerate() {
            if node.kind >= BLOCKS.len() {
                add(
                    Severity::Error,
                    Some(index),
                    "unknown_block",
                    text(
                        "This block type is not supported.",
                        "Этот тип блока не поддерживается.",
                    ),
                );
                continue;
            }
            if let Some(error) = configuration_error(node)
                .or_else(|| variable_reference_error(node, &project.variables))
            {
                add(
                    Severity::Error,
                    Some(index),
                    "invalid_configuration",
                    crate::i18n::tr(error),
                );
            }
            for rule in &node.actions {
                if let Some(error) = project.action_error(node, rule) {
                    add(Severity::Error, Some(index), "invalid_action", &error);
                }
            }
            for (binding_index, binding) in node.bindings.iter().enumerate() {
                if node.bindings[..binding_index]
                    .iter()
                    .any(|other| other.property == binding.property)
                {
                    add(
                        Severity::Error,
                        Some(index),
                        "duplicate_binding",
                        crate::i18n::tr("Each object property can have only one variable binding."),
                    );
                } else if let Some(error) = project.binding_error(node, binding) {
                    add(Severity::Error, Some(index), "invalid_binding", &error);
                }
            }
            if node.kind == 14 && node.config.operation == "divide" && node.config.number == 0.0 {
                add(
                    Severity::Warning,
                    Some(index),
                    "division_by_zero",
                    text(
                        "The divisor is zero. Every numeric input will stop here with an error.",
                        "Делитель равен нулю. Любое числовое значение остановится здесь с ошибкой.",
                    ),
                );
            }
            if event_source(node.kind)
                && node.kind != 28
                && entry.outgoing == 0
                && node.actions.is_empty()
                && !node.bindings.iter().any(|binding| binding.two_way)
            {
                add(
                    Severity::Warning,
                    Some(index),
                    "event_without_output",
                    text(
                        "This event is not connected. Connect it to a block that uses its value.",
                        "Событие никуда не подключено. Соедините его с блоком, использующим значение.",
                    ),
                );
            } else if block_target(node.kind)
                && !matches!(node.kind, 2 | 24 | 28 | 38 | 40)
                && entry.incoming == 0
                && node.bindings.is_empty()
            {
                add(
                    Severity::Warning,
                    Some(index),
                    "missing_input",
                    text(
                        "This block has no incoming connection and will not receive events.",
                        "У блока нет входящих связей, поэтому он не получит событий.",
                    ),
                );
            } else if !entry.reachable && entry.incoming > 0 {
                add(
                    Severity::Warning,
                    Some(index),
                    "unreachable",
                    text(
                        "No event source reaches this block. Connect the branch to an event or input.",
                        "До блока не доходит ни один источник событий. Подключите ветку к событию или вводу.",
                    ),
                );
            } else if node.kind != 28
                && block_target(node.kind)
                && block_source(node.kind)
                && entry.outgoing == 0
            {
                add(
                    Severity::Warning,
                    Some(index),
                    "unused_result",
                    text(
                        "This block's result is unused. Connect its output to see or process the value.",
                        "Результат блока не используется. Подключите выход, чтобы увидеть или обработать значение.",
                    ),
                );
            }
            if node.kind == 27 {
                for inlet in [Inlet::A, Inlet::B, Inlet::Run] {
                    if !page
                        .links
                        .iter()
                        .any(|link| link.to == index && link.inlet == inlet)
                    {
                        let message = match inlet {
                            Inlet::A => text(
                                "Connect a numeric source to Calculate input A.",
                                "Подключите источник числа ко входу A блока вычисления.",
                            ),
                            Inlet::B => text(
                                "Connect a numeric source to Calculate input B.",
                                "Подключите источник числа ко входу B блока вычисления.",
                            ),
                            _ => text(
                                "Connect a button or event to Calculate input Run.",
                                "Подключите кнопку или событие ко входу запуска блока вычисления.",
                            ),
                        };
                        add(
                            Severity::Warning,
                            Some(index),
                            "missing_calculate_input",
                            message,
                        );
                    }
                }
            }
            if matches!(node.kind, 10 | 11) {
                if node.code.trim().is_empty() {
                    add(
                        Severity::Warning,
                        Some(index),
                        "empty_code",
                        text("This code block is empty.", "В этом блоке нет кода."),
                    );
                } else {
                    add(
                        Severity::Info,
                        Some(index),
                        "code_runtime",
                        if node.kind == 10 {
                            text(
                                "Python execution needs python3 and any modules imported by this code.",
                                "Для выполнения нужен python3 и модули, импортируемые этим кодом.",
                            )
                        } else {
                            text(
                                "Inline Rust execution needs rustc; external crates are not available.",
                                "Для выполнения встроенного Rust нужен rustc; внешние crates недоступны.",
                            )
                        },
                    );
                }
            }
            if node.kind == 13 && !node.text.contains("{value}") {
                add(
                    Severity::Info,
                    Some(index),
                    "constant_format",
                    text(
                        "This format has no {value} placeholder and always emits the same text.",
                        "В формате нет маркера {value}, поэтому блок всегда выдаёт один и тот же текст.",
                    ),
                );
            }
        }
        if !page.nodes.iter().any(|node| block_visible(node.kind)) {
            add(
                Severity::Info,
                None,
                "no_interface",
                text(
                    "This graph has no visible controls. Preview can still run its event logic.",
                    "В схеме нет видимых элементов. В предпросмотре её события всё равно выполняются.",
                ),
            );
        }
        if page.layout_mode == 0 {
            let mut positions: BTreeMap<(i32, i32), Vec<usize>> = BTreeMap::new();
            for (index, node) in page.nodes.iter().enumerate() {
                if block_visible(node.kind) && node.parent.is_empty() {
                    positions
                        .entry((node.layout.left, node.layout.top))
                        .or_default()
                        .push(index);
                }
            }
            for indices in positions.values().filter(|indices| indices.len() > 1) {
                add(
                    Severity::Info,
                    Some(indices[0]),
                    "shared_position",
                    text(
                        "Several controls share this fixed position. Check Layout or choose a flow layout.",
                        "Несколько элементов стоят в одной позиции. Проверьте макет или выберите потоковую раскладку.",
                    ),
                );
            }
        }
    }
    issues
}

/// Case-insensitive AND search across names, block types, text, groups, code and options.
/// A page name match has no selected node. Blank searches intentionally return no hits.
pub fn search(project: &Project, query: &str) -> Vec<SearchHit> {
    let words: Vec<_> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let matches = |value: &str| {
        let value = value.to_lowercase();
        words.iter().all(|word| value.contains(word))
    };
    let mut hits = Vec::new();
    for (page_index, page) in project.pages.iter().enumerate() {
        if matches(&page.name) {
            hits.push(SearchHit {
                page: page_index,
                node: None,
            });
        }
        for (node_index, node) in page.nodes.iter().enumerate() {
            let kind = BLOCKS.get(node.kind).copied().unwrap_or("");
            let haystack = format!(
                "#{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}",
                node_index + 1,
                node.text,
                node.group,
                node.code,
                crate::i18n::in_language("en", kind),
                crate::i18n::in_language("ru", kind),
                node.config.operation,
                node.config.options.join("\n"),
                node.config.variable,
                node.name,
                node.bindings
                    .iter()
                    .map(|binding| binding.variable.as_str())
                    .collect::<Vec<_>>()
                    .join("\n"),
                node.actions
                    .iter()
                    .map(|rule| format!(
                        "{} {} {} {}",
                        rule.event.label(),
                        rule.action.label(),
                        rule.target,
                        rule.value
                    ))
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
            if matches(&haystack) {
                hits.push(SearchHit {
                    page: page_index,
                    node: Some(node_index),
                });
            }
        }
    }
    hits
}

const GRAPH_LEFT: f64 = 32.0;
const GRAPH_TOP: f64 = 40.0;
const COLUMN_WIDTH: f64 = 236.0;
const ROW_HEIGHT: f64 = 128.0;
const MAX_COLUMNS: usize = 16;
const MAX_ROWS: usize = 23;

/// Arrange by signal depth, keeping all graph boxes separate and in canvas bounds.
/// Deeper graphs wrap into bands. A graph too dense for the canvas is left unchanged.
pub fn auto_arrange(page: &mut Page) -> Result<(), String> {
    let (order, children) = topological(page)?;
    if page.nodes.is_empty() {
        return Ok(());
    }
    if page.nodes.len() > MAX_COLUMNS * MAX_ROWS {
        return Err(text(
            "This graph is too dense to arrange without overlaps. Split it into smaller graphs first.",
            "Схема слишком велика для раскладки без наложений. Сначала разделите её на меньшие схемы.",
        )
        .into());
    }
    let mut depth = vec![0usize; page.nodes.len()];
    for &index in &order {
        for &next in &children[index] {
            depth[next] = depth[next].max(depth[index] + 1);
        }
    }
    let mut levels = vec![Vec::new(); depth.iter().max().copied().unwrap_or(0) + 1];
    for index in 0..page.nodes.len() {
        levels[depth[index]].push(index);
    }
    // Stable predecessor order reduces crossings without relying on previous positions.
    let mut parents = vec![Vec::new(); page.nodes.len()];
    for (index, children) in children.iter().enumerate() {
        for &next in children {
            parents[next].push(index);
        }
    }
    let mut order_in_level = vec![0usize; page.nodes.len()];
    for level in &mut levels {
        level.sort_by_key(|&index| {
            let p = &parents[index];
            (
                if p.is_empty() {
                    index * 1024
                } else {
                    p.iter().map(|&p| order_in_level[p] * 1024).sum::<usize>() / p.len()
                },
                index,
            )
        });
        for (row, &index) in level.iter().enumerate() {
            order_in_level[index] = row;
        }
    }
    let preferred_rows = (page.nodes.len() as f64).sqrt().ceil() as usize;
    let mut best: Option<(usize, Vec<(usize, usize)>)> = None;
    for row_limit in 1..=MAX_ROWS {
        let mut raw = vec![(0usize, 0usize); page.nodes.len()];
        let mut first_column = 0;
        for level in &levels {
            for (row, &index) in level.iter().enumerate() {
                raw[index] = (first_column + row / row_limit, row % row_limit);
            }
            first_column += level.len().div_ceil(row_limit);
        }
        let bands = first_column.div_ceil(MAX_COLUMNS);
        let mut heights = vec![0usize; bands];
        for &(column, row) in &raw {
            heights[column / MAX_COLUMNS] = heights[column / MAX_COLUMNS].max(row + 1);
        }
        let mut offsets = vec![0usize; bands];
        for band in 1..bands {
            offsets[band] = offsets[band - 1] + heights[band - 1];
        }
        let height = offsets[bands - 1] + heights[bands - 1];
        if height > MAX_ROWS {
            continue;
        }
        let coordinates: Vec<_> = raw
            .into_iter()
            .map(|(column, row)| (column % MAX_COLUMNS, offsets[column / MAX_COLUMNS] + row))
            .collect();
        let score = (bands - 1) * 100 + row_limit.abs_diff(preferred_rows);
        if best
            .as_ref()
            .is_none_or(|(best_score, _)| score < *best_score)
        {
            best = Some((score, coordinates));
        }
    }
    let Some((_, coordinates)) = best else {
        return Err(text(
            "This graph cannot fit the supported canvas without overlaps. Split it into smaller graphs first.",
            "Схема не помещается на холсте без наложений. Сначала разделите её на меньшие схемы.",
        )
        .into());
    };
    for (node, (column, row)) in page.nodes.iter_mut().zip(coordinates) {
        node.x = GRAPH_LEFT + column as f64 * COLUMN_WIDTH;
        node.y = GRAPH_TOP + row as f64 * ROW_HEIGHT;
    }
    Ok(())
}

/// Copy a block, its named group and every selected container's descendants.
/// The fragment retains its source page ID so paste can recognize local references.
pub fn copy_selection(page: &Page, node: usize) -> Page {
    let mut fragment = Page {
        id: page.id.clone(),
        name: page.name.clone(),
        layout_mode: page.layout_mode,
        ..Default::default()
    };
    let Some(selected) = page.nodes.get(node) else {
        return fragment;
    };
    let mut selected_indices = BTreeSet::new();
    for (index, candidate) in page.nodes.iter().enumerate() {
        if index == node || !selected.group.is_empty() && candidate.group == selected.group {
            selected_indices.insert(index);
            selected_indices.extend(page.descendants(index));
        }
    }
    let mut mapping = vec![None; page.nodes.len()];
    for (index, candidate) in page.nodes.iter().enumerate() {
        if selected_indices.contains(&index) {
            mapping[index] = Some(fragment.nodes.len());
            fragment.nodes.push(candidate.clone());
        }
    }
    for link in &page.links {
        let (from, to) = (link.from, link.to);
        if let (Some(Some(from)), Some(Some(to))) = (mapping.get(from), mapping.get(to)) {
            fragment
                .links
                .push(Connection::ports(*from, link.outlet, *to, link.inlet));
        }
    }
    fragment
}

fn shortened(value: &str, max_bytes: usize) -> &str {
    let mut boundary = value.len().min(max_bytes);
    while !value.is_char_boundary(boundary) {
        boundary -= 1;
    }
    &value[..boundary]
}

/// Paste independent nodes. Repeated copies cannot merge with existing named groups.
pub fn paste(page: &mut Page, fragment: &Page) -> Result<Vec<usize>, String> {
    if fragment.nodes.is_empty() {
        return Err(text("The clipboard is empty.", "Буфер обмена пуст.").into());
    }
    if page.nodes.len().saturating_add(fragment.nodes.len()) > 2000
        || page.links.len().saturating_add(fragment.links.len()) > 8000
    {
        return Err(text(
            "Pasting would exceed the graph limit of 2,000 blocks or 8,000 connections.",
            "Вставка превысит лимит схемы: 2 000 блоков или 8 000 связей.",
        )
        .into());
    }
    let actions = page
        .nodes
        .iter()
        .chain(&fragment.nodes)
        .flat_map(|node| &node.actions);
    let (action_count, action_bytes) = actions.fold((0usize, 0usize), |(count, bytes), rule| {
        (
            count.saturating_add(1),
            bytes.saturating_add(rule.value.len()),
        )
    });
    if action_count > 10_000 || action_bytes > crate::model::MAX_EVENT_BYTES {
        return Err(text(
            "Pasting would exceed the action limit of 10,000 actions or 16 MiB text.",
            "Вставка превысит лимит: 10 000 действий или 16 МиБ текста.",
        )
        .into());
    }
    topological(fragment)?;
    if fragment.nodes.iter().any(|node| {
        node.kind >= BLOCKS.len()
            || configuration_error(node).is_some()
            || !(0.0..=3800.0).contains(&node.x)
            || !(0.0..=2900.0).contains(&node.y)
    }) {
        return Err(text(
            "The copied blocks are invalid.",
            "Скопированные блоки некорректны.",
        )
        .into());
    }
    let mut copied_ids = BTreeSet::new();
    if fragment.nodes.iter().any(|node| {
        crate::app_data::validate_data_id(&node.id).is_err() || !copied_ids.insert(node.id.clone())
    }) {
        return Err(text(
            "The copied objects have invalid IDs.",
            "У скопированных объектов некорректные идентификаторы.",
        )
        .into());
    }
    let mut names: BTreeSet<_> = page.nodes.iter().map(|node| node.group.clone()).collect();
    let mut renamed = BTreeMap::new();
    for node in &fragment.nodes {
        if node.group.is_empty() || renamed.contains_key(&node.group) {
            continue;
        }
        let base = format!(
            "{} ({})",
            shortened(&node.group, 960),
            text("copy", "копия")
        );
        let mut candidate = base.clone();
        let mut suffix = 2;
        while names.contains(&candidate) {
            candidate = format!("{base} {suffix}");
            suffix += 1;
        }
        names.insert(candidate.clone());
        renamed.insert(node.group.clone(), candidate);
    }
    let maximum_x = fragment.nodes.iter().map(|node| node.x).fold(0.0, f64::max);
    let maximum_y = fragment.nodes.iter().map(|node| node.y).fold(0.0, f64::max);
    let occupied: BTreeSet<_> = page
        .nodes
        .iter()
        .map(|node| (node.x.to_bits(), node.y.to_bits()))
        .collect();
    let mut offset = (
        32.0f64.min(3800.0 - maximum_x),
        32.0f64.min(2900.0 - maximum_y),
    );
    for distance in 1..=64 {
        let candidate = (
            (distance as f64 * 32.0).min(3800.0 - maximum_x),
            (distance as f64 * 32.0).min(2900.0 - maximum_y),
        );
        if fragment.nodes.iter().all(|node| {
            !occupied.contains(&(
                (node.x + candidate.0).to_bits(),
                (node.y + candidate.1).to_bits(),
            ))
        }) {
            offset = candidate;
            break;
        }
    }
    let start = page.nodes.len();
    let same_page = page.id == fragment.id;
    let existing_ids: BTreeSet<_> = page.nodes.iter().map(|node| node.id.clone()).collect();
    let ids: BTreeMap<_, _> = fragment
        .nodes
        .iter()
        .map(|node| (node.id.clone(), new_object_id()))
        .collect();
    let mut staged = page.clone();
    for original in &fragment.nodes {
        let mut node = original.clone();
        node.id = ids[&original.id].clone();
        if let Some(parent) = ids.get(&node.parent) {
            node.parent = parent.clone();
        } else if !same_page || !existing_ids.contains(&node.parent) {
            node.parent.clear();
        }
        node.actions.retain_mut(|rule| {
            if rule.action.targets_widget() {
                if let Some(target) = ids.get(&rule.target) {
                    rule.target = target.clone();
                } else if !same_page || !existing_ids.contains(&rule.target) {
                    return false;
                }
            }
            if rule.action.uses_value() && rule.source == ValueSource::Widget {
                if let Some(source) = ids.get(&rule.value) {
                    rule.value = source.clone();
                } else if !same_page || !existing_ids.contains(&rule.value) {
                    return false;
                }
            }
            true
        });
        node.x += offset.0;
        node.y += offset.1;
        node.layout.left = node.layout.left.saturating_add(24).min(10000);
        node.layout.top = node.layout.top.saturating_add(24).min(10000);
        if let Some(group) = renamed.get(&node.group) {
            node.group = group.clone();
        }
        staged.nodes.push(node);
    }
    staged.links.extend(fragment.links.iter().map(|link| {
        Connection::ports(start + link.from, link.outlet, start + link.to, link.inlet)
    }));
    staged.validate_tree()?;
    let inserted = (start..staged.nodes.len()).collect();
    *page = staged;
    Ok(inserted)
}

fn component_snapshot(project: &Project, page: usize, node: usize) -> Result<Page, String> {
    let Some(page) = project.pages.get(page) else {
        return Err(text(
            "The selected screen no longer exists.",
            "Выбранный экран больше не существует.",
        )
        .into());
    };
    if node >= page.nodes.len() {
        return Err(text(
            "Select an object to save as a component.",
            "Выберите объект для сохранения в компоненты.",
        )
        .into());
    }
    let mut snapshot = copy_selection(page, node);
    let ids: BTreeSet<_> = snapshot.nodes.iter().map(|node| node.id.clone()).collect();
    for node in &mut snapshot.nodes {
        if !ids.contains(&node.parent) {
            node.parent.clear();
        }
        node.actions.retain(|rule| {
            (!rule.action.targets_widget() || ids.contains(&rule.target))
                && (!rule.action.uses_value()
                    || rule.source != ValueSource::Widget
                    || ids.contains(&rule.value))
        });
    }
    // Navigation targets continue to refer to real application screens.
    snapshot.id = new_object_id();
    snapshot.regenerate_ids();
    snapshot.validate_tree()?;
    topological(&snapshot)?;
    Ok(snapshot)
}

/// Save an independent reusable snapshot. Later instance edits do not alter it.
pub fn save_component(
    project: &mut Project,
    page: usize,
    node: usize,
    name: &str,
) -> Result<usize, String> {
    if name.trim().is_empty() || name.len() > 1024 {
        return Err(text(
            "Give the component a name of at most 1024 bytes.",
            "Укажите имя компонента длиной до 1024 байт.",
        )
        .into());
    }
    if project.components.len() >= 128 {
        return Err(text(
            "A project supports at most 128 components.",
            "В проекте может быть не более 128 компонентов.",
        )
        .into());
    }
    let snapshot = component_snapshot(project, page, node)?;
    let mut staged = project.clone();
    staged.components.push(Component {
        id: new_object_id(),
        name: name.into(),
        page: snapshot,
    });
    Project::parse(&serde_json::to_string(&staged).map_err(|error| error.to_string())?)?;
    let index = staged.components.len() - 1;
    *project = staged;
    Ok(index)
}

/// Replace the saved snapshot explicitly; existing instances remain independent.
pub fn update_component(
    project: &mut Project,
    component: usize,
    page: usize,
    node: usize,
) -> Result<(), String> {
    if component >= project.components.len() {
        return Err(text(
            "The selected component no longer exists.",
            "Выбранный компонент больше не существует.",
        )
        .into());
    }
    let snapshot = component_snapshot(project, page, node)?;
    let mut staged = project.clone();
    staged.components[component].page = snapshot;
    Project::parse(&serde_json::to_string(&staged).map_err(|error| error.to_string())?)?;
    *project = staged;
    Ok(())
}

pub fn insert_component(
    project: &mut Project,
    page: usize,
    component: usize,
    parent: &str,
) -> Result<Vec<usize>, String> {
    let Some(component) = project.components.get(component) else {
        return Err(text(
            "The selected component no longer exists.",
            "Выбранный компонент больше не существует.",
        )
        .into());
    };
    let Some(destination) = project.pages.get(page) else {
        return Err(text(
            "The selected screen no longer exists.",
            "Выбранный экран больше не существует.",
        )
        .into());
    };
    if !parent.is_empty()
        && !destination
            .node_index(parent)
            .is_some_and(|index| block_container(destination.nodes[index].kind))
    {
        return Err(text(
            "Choose a container for this component.",
            "Выберите контейнер для компонента.",
        )
        .into());
    }
    if !parent.is_empty()
        && component
            .page
            .nodes
            .iter()
            .any(|node| node.parent.is_empty() && !block_visible(node.kind))
    {
        return Err(text(
            "A component with logic blocks must be inserted at screen level.",
            "Компонент с логическими блоками нужно вставлять на уровень экрана.",
        )
        .into());
    }
    let mut staged = project.clone();
    let inserted = paste(&mut staged.pages[page], &component.page)?;
    for &index in &inserted {
        if !parent.is_empty() && staged.pages[page].nodes[index].parent.is_empty() {
            staged.pages[page].set_parent(index, parent)?;
        }
    }
    Project::parse(&serde_json::to_string(&staged).map_err(|error| error.to_string())?)?;
    *project = staged;
    Ok(inserted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_labels_are_valid_but_disconnected_logic_is_explained() {
        let mut p = Project::new_in(1, false, "en");
        let page = &mut p.pages[0];
        page.add(2, 0.0, 0.0, "A static heading");
        assert!(inspect(&p).is_empty());
        let state = p.pages[0].add(3, 230.0, 0.0, "value");
        let output = p.pages[0].add(2, 460.0, 0.0, "output");
        p.pages[0].connect(state, output).unwrap();
        let issues = inspect(&p);
        assert!(
            issues
                .iter()
                .any(|i| i.node == Some(state) && i.code == "missing_input")
        );
        assert!(
            issues
                .iter()
                .any(|i| i.node == Some(output) && i.code == "unreachable")
        );
        let event = p.pages[0].add(1, 0.0, 150.0, "Run");
        p.pages[0].connect(event, state).unwrap();
        assert!(inspect(&p).is_empty());
    }

    #[test]
    fn search_handles_unicode_groups_options_and_empty_pages() {
        let mut p = Project::new_in(1, false, "en");
        p.pages[0].name = "Пустая страница".into();
        p.pages.push(Page::default());
        let node = p.pages[1].add(19, 0.0, 0.0, "Status");
        p.pages[1].nodes[node].group = "Workflow controls".into();
        p.pages[1].nodes[node].config.options = vec!["Принято".into(), "Completed".into()];
        assert_eq!(
            search(&p, "ПУСТАЯ"),
            [SearchHit {
                page: 0,
                node: None
            }]
        );
        assert_eq!(
            search(&p, "CONTROLS принято"),
            [SearchHit {
                page: 1,
                node: Some(node)
            }]
        );
        assert!(search(&p, " ").is_empty());
        assert!(search(&p, "completed missing").is_empty());
    }

    #[test]
    fn arranging_branches_is_stable_and_preserves_runtime_layout_and_content() {
        let mut p = Page::default();
        for kind in [1, 3, 3, 2, 2, 2] {
            p.add(kind, 0.0, 0.0, "value");
        }
        for edge in [(0, 1), (0, 2), (1, 3), (2, 4)] {
            p.connect(edge.0, edge.1).unwrap();
        }
        let before = p.clone();
        auto_arrange(&mut p).unwrap();
        assert!(p.nodes[0].x < p.nodes[1].x);
        assert!(p.nodes[1].x < p.nodes[3].x);
        assert_ne!(p.nodes[1].y, p.nodes[2].y);
        assert_eq!(p.links, before.links);
        for (node, original) in p.nodes.iter().zip(&before.nodes) {
            assert_eq!(node.layout, original.layout);
            assert_eq!(node.text, original.text);
        }
        let arranged = p.clone();
        auto_arrange(&mut p).unwrap();
        assert_eq!(p, arranged);
        let positions: BTreeSet<_> = p
            .nodes
            .iter()
            .map(|n| (n.x.to_bits(), n.y.to_bits()))
            .collect();
        assert_eq!(positions.len(), p.nodes.len());
    }

    #[test]
    fn long_chains_wrap_but_overfull_or_cyclic_graphs_are_not_modified() {
        let mut page = Page::default();
        for i in 0..40 {
            page.add(if i == 0 { 1 } else { 3 }, 0.0, 0.0, "value");
            if i != 0 {
                page.connect(i - 1, i).unwrap();
            }
        }
        auto_arrange(&mut page).unwrap();
        assert!(
            page.nodes
                .iter()
                .all(|node| (0.0..=3800.0).contains(&node.x) && (0.0..=2900.0).contains(&node.y))
        );
        assert!(page.nodes[16].y > page.nodes[0].y);
        page.links.push(Connection::new(39, 1));
        let cycle = page.clone();
        assert!(auto_arrange(&mut page).is_err());
        assert_eq!(page, cycle);
        let mut dense = Page::default();
        for _ in 0..2000 {
            dense.add(2, 0.0, 0.0, "label");
        }
        let original = dense.clone();
        assert!(auto_arrange(&mut dense).is_err());
        assert_eq!(dense, original);
    }

    #[test]
    fn maximum_arrange_capacity_keeps_every_box_separate_and_inside_the_canvas() {
        let mut page = Page::default();
        for _ in 0..MAX_COLUMNS * MAX_ROWS {
            page.add(2, 0.0, 0.0, "label");
        }
        auto_arrange(&mut page).unwrap();
        let locations: BTreeSet<_> = page
            .nodes
            .iter()
            .map(|node| (node.x.to_bits(), node.y.to_bits()))
            .collect();
        assert_eq!(locations.len(), MAX_COLUMNS * MAX_ROWS);
        assert!(
            page.nodes
                .iter()
                .all(|node| node.x <= 3800.0 && node.y <= 2900.0)
        );
        for pair in page.nodes.windows(2) {
            assert!(
                (pair[0].x - pair[1].x).abs() >= 192.0 || (pair[0].y - pair[1].y).abs() >= 88.0
            );
        }
    }

    #[test]
    fn copy_group_preserves_only_internal_links_and_pastes_independent_groups() {
        let mut page = Page::default();
        for kind in [1, 3, 2, 2] {
            page.add(kind, 0.0, 0.0, "value");
        }
        page.nodes[1].group = "My reusable part".into();
        page.nodes[2].group = "My reusable part".into();
        for (a, b) in [(0, 1), (1, 2), (1, 3)] {
            page.connect(a, b).unwrap();
        }
        let fragment = copy_selection(&page, 2);
        assert_eq!(fragment.nodes.len(), 2);
        assert_eq!(fragment.links, [Connection::new(0, 1)]);
        assert_eq!(paste(&mut page, &fragment).unwrap(), [4, 5]);
        assert_eq!(paste(&mut page, &fragment).unwrap(), [6, 7]);
        assert_eq!(
            page.links[3..],
            [Connection::new(4, 5), Connection::new(6, 7)]
        );
        assert_ne!(page.nodes[1].group, page.nodes[4].group);
        assert_ne!(page.nodes[4].group, page.nodes[6].group);
        assert_eq!(page.nodes[4].group, page.nodes[5].group);
        assert_ne!(page.nodes[4].x, page.nodes[6].x);
        page.remove(1);
        assert_eq!(page.links, [Connection::new(3, 4), Connection::new(5, 6)]);
    }

    #[test]
    fn invalid_clipboard_and_limit_errors_are_atomic() {
        let mut page = Page::default();
        page.add(1, 0.0, 0.0, "Run");
        let mut fragment = copy_selection(&page, 0);
        fragment.links.push(Connection::new(0, 999));
        let original = page.clone();
        assert!(paste(&mut page, &fragment).is_err());
        assert_eq!(page, original);
        let fragment = copy_selection(&page, 0);
        page.nodes.resize(2000, page.nodes[0].clone());
        let original = page.clone();
        assert!(paste(&mut page, &fragment).is_err());
        assert_eq!(page, original);
    }

    #[test]
    fn temporary_invalid_settings_are_reported_on_the_exact_block() {
        let mut project = Project::new_in(1, false, "en");
        let slider = project.pages[0].add(18, 0.0, 0.0, "Value");
        project.pages[0].nodes[slider].config.minimum = 100.0;
        let issues = inspect(&project);
        assert!(issues.iter().any(|issue| issue.node == Some(slider)
            && issue.severity == Severity::Error
            && issue.code == "invalid_configuration"));
        project.pages[0].nodes[slider].config.minimum = 0.0;
        assert!(
            !inspect(&project)
                .iter()
                .any(|issue| issue.code == "invalid_configuration")
        );
        let math = project.pages[0].add(14, 230.0, 0.0, "Divide");
        project.pages[0].nodes[math].config.operation = "divide".into();
        project.pages[0].nodes[math].config.number = 0.0;
        project.pages[0].connect(slider, math).unwrap();
        assert!(
            inspect(&project)
                .iter()
                .any(|issue| issue.node == Some(math)
                    && issue.severity == Severity::Warning
                    && issue.code == "division_by_zero")
        );
    }

    #[test]
    fn flowed_pages_do_not_report_ignored_fixed_positions() {
        let mut project = Project::new_in(1, false, "en");
        for _ in 0..2 {
            project.pages[0].add(2, 0.0, 0.0, "heading");
        }
        project.pages[0].nodes[1].layout = project.pages[0].nodes[0].layout.clone();
        assert!(
            inspect(&project)
                .iter()
                .any(|issue| issue.code == "shared_position")
        );
        project.pages[0].layout_mode = 1;
        assert!(
            !inspect(&project)
                .iter()
                .any(|issue| issue.code == "shared_position")
        );
    }
}

#[cfg(test)]
mod named_port_tests {
    use super::*;
    use crate::model::Outlet;

    #[test]
    fn copying_remapping_and_arranging_keep_named_ports_and_variable_bindings() {
        let mut page = Page::default();
        for kind in [9, 27, 2, 24] {
            page.add(kind, 0., 0., "value");
        }
        for node in &mut page.nodes {
            node.group = "component".into();
        }
        page.nodes[3].config.variable = "quantity".into();
        page.connect_ports(0, Outlet::Value, 1, Inlet::A).unwrap();
        page.connect_ports(0, Outlet::Value, 1, Inlet::B).unwrap();
        page.connect_ports(3, Outlet::Value, 1, Inlet::Run).unwrap();
        page.connect_ports(1, Outlet::Error, 2, Inlet::Value)
            .unwrap();
        let fragment = copy_selection(&page, 0);
        assert_eq!(fragment.links, page.links);
        let inserted = paste(&mut page, &fragment).unwrap();
        assert_eq!(inserted, [4, 5, 6, 7]);
        assert_eq!(page.nodes[7].config.variable, "quantity");
        assert!(
            page.links
                .contains(&Connection::ports(4, Outlet::Value, 5, Inlet::A))
        );
        assert!(
            page.links
                .contains(&Connection::ports(4, Outlet::Value, 5, Inlet::B))
        );
        assert!(
            page.links
                .contains(&Connection::ports(5, Outlet::Error, 6, Inlet::Value))
        );
        let links = page.links.clone();
        auto_arrange(&mut page).unwrap();
        assert_eq!(links, page.links);
        page.remove(0);
        assert!(
            page.links
                .contains(&Connection::ports(4, Outlet::Error, 5, Inlet::Value))
        );
    }

    #[test]
    fn inspector_checks_variable_bindings_and_each_calculate_port() {
        let mut project = Project::new_in(1, false, "en");
        let read = project.pages[0].add(24, 0., 0., "Read");
        project.pages[0].nodes[read].config.variable = "amount".into();
        let calc = project.pages[0].add(27, 240., 0., "Calculate");
        project.pages[0]
            .connect_ports(read, Outlet::Value, calc, Inlet::A)
            .unwrap();
        let problems = inspect(&project);
        assert!(
            problems
                .iter()
                .any(|issue| issue.node == Some(read) && issue.code == "invalid_configuration")
        );
        assert_eq!(
            problems
                .iter()
                .filter(|issue| issue.node == Some(calc) && issue.code == "missing_calculate_input")
                .count(),
            2
        );
        assert_eq!(
            search(&project, "amount"),
            [SearchHit {
                page: 0,
                node: Some(read)
            }]
        );
    }
}
