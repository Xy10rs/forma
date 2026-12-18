//! A complete, editable application that demonstrates the studio without code.
use crate::app_data::{ValueKind, Variable, encode_records, new_record};
use crate::model::*;
use serde_json::{Value, json};

fn phrase<'a>(language: &str, english: &'a str, russian: &'a str) -> &'a str {
    if language == "ru" { russian } else { english }
}

fn variable(name: &str, kind: ValueKind, initial: Value) -> Variable {
    Variable {
        name: name.into(),
        kind,
        initial,
        persistent: true,
    }
}

fn add(page: &mut Page, kind: usize, name: &str, text: &str, parent: Option<usize>) -> usize {
    let count = page.nodes.len();
    let index = page.add(
        kind,
        48. + (count % 4) as f64 * 252.,
        48. + (count / 4) as f64 * 118.,
        text,
    );
    let node = &mut page.nodes[index];
    node.name = name.into();
    node.layout.accent = false;
    node.layout.padding = if matches!(kind, 32 | 39) { 16 } else { 0 };
    node.layout.spacing = 12;
    node.layout.expand = block_container(kind) || matches!(kind, 9 | 28 | 37 | 42);
    node.appearance.foreground = "#e7edf7".into();
    if kind == 32 {
        node.appearance.background = "#1e293b".into();
        node.appearance.border = "#334155".into();
        node.appearance.radius = 14;
    }
    if kind == 38 {
        node.appearance.font_size = 28;
        node.appearance.bold = true;
    }
    if let Some(parent) = parent {
        let id = page.nodes[parent].id.clone();
        page.set_parent(index, &id)
            .expect("demo hierarchy must be valid");
    }
    index
}

fn muted(page: &mut Page, index: usize) {
    page.nodes[index].appearance.foreground = "#a8b8cf".into();
    page.nodes[index].appearance.font_size = 13;
    page.nodes[index].appearance.wrap = true;
    page.nodes[index].layout.width = 300;
}

fn binding(page: &mut Page, node: usize, property: PropertyKind, variable: &str, two_way: bool) {
    page.nodes[node].bindings.push(PropertyBinding {
        property,
        variable: variable.into(),
        two_way,
    });
}

fn action(
    page: &mut Page,
    node: usize,
    event: EventKind,
    action: ActionKind,
    target: &str,
    source: ValueSource,
    value: &str,
) {
    page.nodes[node].actions.push(ActionRule {
        event,
        action,
        target: target.into(),
        source,
        value: value.into(),
    });
}

/// The shipped starter has no Python, Rust, shell execution or network calls.
/// Every visible control has a useful behavior, configured as editable data.
pub fn create(language: &str) -> Project {
    let language = if language == "ru" { "ru" } else { "en" };
    let text = |english, russian| phrase(language, english, russian);
    let mut project = Project::new(1, false);
    project.language = language.into();
    project.name = text("Daybook", "Мой день").into();
    let profile = text("Alex", "Алекс");
    let notes = text(
        "One useful step is enough to get started.",
        "Для начала достаточно одного полезного шага.",
    );
    let records = [
        text(
            "Choose one thing that matters today",
            "Выбрать одно важное дело на сегодня",
        ),
        text(
            "Make this workspace your own",
            "Настроить это пространство под себя",
        ),
    ]
    .map(|text| new_record(text).expect("bundled sample record is valid"));
    project.variables = vec![
        variable("profile_name", ValueKind::Text, json!(profile)),
        variable("daily_target", ValueKind::Number, json!(3)),
        variable("show_notes", ValueKind::Boolean, json!(true)),
        variable("notes", ValueKind::Text, json!(notes)),
        variable("tasks", ValueKind::List, encode_records(&records).unwrap()),
    ];
    project.pages = vec![
        Page {
            name: text("Dashboard", "Главная").into(),
            layout_mode: 1,
            ..Page::default()
        },
        Page {
            name: text("Settings", "Настройки").into(),
            layout_mode: 1,
            ..Page::default()
        },
    ];
    let dashboard_id = project.pages[0].id.clone();
    let settings_id = project.pages[1].id.clone();
    {
        let page = &mut project.pages[0];
        let root = add(page, 29, "Dashboard", "", None);
        page.nodes[root].appearance.background = "#111827".into();
        page.nodes[root].layout.padding = 20;
        page.nodes[root].layout.spacing = 20;
        let header = add(page, 30, "Header", "", Some(root));
        let title = add(
            page,
            38,
            "App title",
            text("Daybook", "Мой день"),
            Some(header),
        );
        page.nodes[title].layout.expand = true;
        let settings = add(
            page,
            1,
            "Open settings",
            text("Settings", "Настройки"),
            Some(header),
        );
        page.nodes[settings].appearance.style = 1;
        action(
            page,
            settings,
            EventKind::Click,
            ActionKind::Navigate,
            &settings_id,
            ValueSource::Event,
            "",
        );
        let welcome = add(page, 30, "Profile line", "", Some(root));
        let caption = add(
            page,
            2,
            "Welcome label",
            text("A little space for", "Пространство для"),
            Some(welcome),
        );
        muted(page, caption);
        page.nodes[caption].layout.width = 0;
        let person = add(page, 2, "Profile name", profile, Some(welcome));
        page.nodes[person].appearance.bold = true;
        binding(page, person, PropertyKind::Text, "profile_name", false);

        let tasks_panel = add(
            page,
            32,
            "Tasks panel",
            text("Make room for what matters", "Место для важного"),
            Some(root),
        );
        let capture = add(page, 30, "Quick capture", "", Some(tasks_panel));
        let task_input = add(
            page,
            9,
            "Task input",
            text(
                "What is the next small step?",
                "Какой следующий небольшой шаг?",
            ),
            Some(capture),
        );
        page.nodes[task_input].layout.width = 280;
        let task_input_id = page.nodes[task_input].id.clone();
        let add_task = add(
            page,
            1,
            "Add task",
            text("Add task", "Добавить"),
            Some(capture),
        );
        page.nodes[add_task].layout.accent = true;
        page.nodes[add_task].appearance.background = "#2563eb".into();
        for (node, event) in [
            (add_task, EventKind::Click),
            (task_input, EventKind::Submit),
        ] {
            action(
                page,
                node,
                event,
                ActionKind::AppendRecord,
                "tasks",
                ValueSource::Widget,
                &task_input_id,
            );
            action(
                page,
                node,
                event,
                ActionKind::Clear,
                &task_input_id,
                ValueSource::Event,
                "",
            );
        }
        let tasks = add(
            page,
            28,
            "Saved tasks",
            text("Your list", "Ваш список"),
            Some(tasks_panel),
        );
        page.nodes[tasks].config.variable = "tasks".into();
        page.nodes[tasks].layout.width = 400;
        let task_hint = add(
            page,
            2,
            "Task storage hint",
            text(
                "Tasks are saved on this device. Edit, complete or remove them at any time.",
                "Задачи сохраняются на этом устройстве. Их можно менять, отмечать и удалять.",
            ),
            Some(tasks_panel),
        );
        muted(page, task_hint);
        page.nodes[task_hint].layout.width = 480;

        let cards = add(page, 31, "Personal cards", "", Some(root));
        page.nodes[cards].layout.columns = 2;
        page.nodes[cards].layout.spacing = 16;
        let focus = add(
            page,
            32,
            "Daily focus",
            text("Keep it manageable", "Без лишней спешки"),
            Some(cards),
        );
        let goal_label = add(
            page,
            2,
            "Target label",
            text("Your daily task target", "Цель по задачам на день"),
            Some(focus),
        );
        muted(page, goal_label);
        page.nodes[goal_label].layout.width = 200;
        let goal = add(
            page,
            35,
            "Daily target",
            text("Daily target", "Цель на день"),
            Some(focus),
        );
        page.nodes[goal].config.minimum = 1.;
        page.nodes[goal].config.maximum = 20.;
        page.nodes[goal].config.number = 3.;
        page.nodes[goal].config.step = 1.;
        binding(page, goal, PropertyKind::Value, "daily_target", true);
        let goal_hint = add(
            page,
            2,
            "Target summary",
            text("Useful steps for today: 3.", "Полезных дел на сегодня: 3."),
            Some(focus),
        );
        muted(page, goal_hint);
        page.nodes[goal_hint].layout.width = 200;
        let read_goal = add(
            page,
            24,
            "Read daily target",
            text("Read daily target", "Прочитать цель на день"),
            None,
        );
        page.nodes[read_goal].config.variable = "daily_target".into();
        let format_goal = add(
            page,
            13,
            "Format target summary",
            text(
                "Useful steps for today: {value}.",
                "Полезных дел на сегодня: {value}.",
            ),
            None,
        );
        page.connect(read_goal, format_goal).unwrap();
        page.connect(format_goal, goal_hint).unwrap();
        let notes_panel = add(
            page,
            32,
            "Notes panel",
            text("A thought to keep", "Мысль на память"),
            Some(cards),
        );
        binding(
            page,
            notes_panel,
            PropertyKind::Visible,
            "show_notes",
            false,
        );
        let note = add(
            page,
            42,
            "Notes editor",
            text("Saved as you type", "Сохраняется при вводе"),
            Some(notes_panel),
        );
        page.nodes[note].layout.width = 240;
        binding(page, note, PropertyKind::Value, "notes", true);
        let note_id = page.nodes[note].id.clone();
        let note_actions = add(page, 30, "Note actions", "", Some(notes_panel));
        let copy_note = add(
            page,
            1,
            "Copy note",
            text("Copy", "Скопировать"),
            Some(note_actions),
        );
        page.nodes[copy_note].appearance.style = 1;
        action(
            page,
            copy_note,
            EventKind::Click,
            ActionKind::CopyText,
            "",
            ValueSource::Variable,
            "notes",
        );
        let clear_note = add(
            page,
            1,
            "Clear note",
            text("Clear", "Очистить"),
            Some(note_actions),
        );
        page.nodes[clear_note].appearance.style = 1;
        action(
            page,
            clear_note,
            EventKind::Click,
            ActionKind::Clear,
            &note_id,
            ValueSource::Event,
            "",
        );

        let guide_toggle = add(
            page,
            1,
            "Toggle guide",
            text("Show / hide workspace tips", "Показать / скрыть подсказки"),
            Some(root),
        );
        page.nodes[guide_toggle].appearance.style = 1;
        let guide = add(
            page,
            39,
            "Workspace guide",
            text(
                "This is your app to change",
                "Это приложение можно изменить",
            ),
            Some(root),
        );
        page.nodes[guide].appearance.background = "#172033".into();
        page.nodes[guide].appearance.radius = 12;
        let guide_id = page.nodes[guide].id.clone();
        action(
            page,
            guide_toggle,
            EventKind::Click,
            ActionKind::ToggleVisible,
            &guide_id,
            ValueSource::Event,
            "",
        );
        let guide_text = add(
            page,
            2,
            "Workspace guide text",
            text(
                "Select objects in Design to change the screen. Events connect buttons to actions. Data stores your profile, notes and tasks. The Settings action row is saved in Components for reuse.",
                "Выбирайте объекты в редакторе дизайна, чтобы менять экран. События связывают кнопки с действиями. Данные хранят профиль, заметки и задачи. Ряд кнопок настроек сохранён в компонентах для повторного использования.",
            ),
            Some(guide),
        );
        muted(page, guide_text);
        page.nodes[guide_text].layout.width = 520;
    }
    let reusable_row;
    {
        let page = &mut project.pages[1];
        let root = add(page, 29, "Settings", "", None);
        page.nodes[root].appearance.background = "#111827".into();
        page.nodes[root].layout.padding = 20;
        page.nodes[root].layout.spacing = 20;
        add(
            page,
            38,
            "Settings title",
            text("Make it yours", "Настройте под себя"),
            Some(root),
        );
        let hint = add(
            page,
            2,
            "Settings storage hint",
            text(
                "Your changes are saved automatically on this device.",
                "Изменения автоматически сохраняются на этом устройстве.",
            ),
            Some(root),
        );
        muted(page, hint);
        page.nodes[hint].layout.width = 480;
        let panel = add(
            page,
            32,
            "Preferences panel",
            text("Your workspace", "Ваше пространство"),
            Some(root),
        );
        let fields = add(page, 31, "Profile fields", "", Some(panel));
        page.nodes[fields].layout.columns = 2;
        add(
            page,
            2,
            "Name label",
            text("Display name", "Ваше имя"),
            Some(fields),
        );
        let name = add(
            page,
            9,
            "Profile editor",
            text("Your name", "Ваше имя"),
            Some(fields),
        );
        page.nodes[name].layout.width = 240;
        binding(page, name, PropertyKind::Value, "profile_name", true);
        add(
            page,
            2,
            "Daily target label",
            text("Daily task target", "Цель по задачам"),
            Some(fields),
        );
        let goal = add(
            page,
            35,
            "Target editor",
            text("Daily task target", "Цель по задачам"),
            Some(fields),
        );
        page.nodes[goal].config.minimum = 1.;
        page.nodes[goal].config.maximum = 20.;
        page.nodes[goal].config.number = 3.;
        page.nodes[goal].config.step = 1.;
        binding(page, goal, PropertyKind::Value, "daily_target", true);
        let show_notes = add(
            page,
            34,
            "Show notes",
            text(
                "Show notes on the dashboard",
                "Показывать заметки на главной",
            ),
            Some(panel),
        );
        binding(page, show_notes, PropertyKind::Value, "show_notes", true);
        add(page, 37, "Preferences separator", "", Some(panel));
        let explanation = add(
            page,
            2,
            "Preferences explanation",
            text(
                "The name and target are shared between both screens. Your notes and tasks stay intact when you reset preferences.",
                "Имя и цель связаны между двумя экранами. При сбросе настроек заметки и задачи сохраняются.",
            ),
            Some(panel),
        );
        muted(page, explanation);
        page.nodes[explanation].layout.width = 480;
        reusable_row = add(page, 30, "Preferences actions", "", Some(root));
        let back = add(
            page,
            1,
            "Back to dashboard",
            text("Back to dashboard", "На главную"),
            Some(reusable_row),
        );
        page.nodes[back].layout.accent = true;
        page.nodes[back].appearance.background = "#2563eb".into();
        action(
            page,
            back,
            EventKind::Click,
            ActionKind::Navigate,
            &dashboard_id,
            ValueSource::Event,
            "",
        );
        let reset = add(
            page,
            1,
            "Reset preferences",
            text("Reset preferences", "Сбросить настройки"),
            Some(reusable_row),
        );
        page.nodes[reset].appearance.style = 1;
        for (variable, value) in [
            ("profile_name", profile),
            ("daily_target", "3"),
            ("show_notes", "true"),
        ] {
            action(
                page,
                reset,
                EventKind::Click,
                ActionKind::WriteVariable,
                variable,
                ValueSource::Literal,
                value,
            );
        }
        let tip = add(
            page,
            2,
            "Component hint",
            text(
                "This action row is also a reusable component. Insert it on another screen and edit the copy independently.",
                "Этот ряд кнопок также сохранён как компонент. Добавьте его на другой экран и изменяйте копию независимо.",
            ),
            Some(root),
        );
        muted(page, tip);
        page.nodes[tip].layout.width = 480;
    }
    crate::workflow::save_component(
        &mut project,
        1,
        reusable_row,
        text("Preferences actions", "Кнопки настроек"),
    )
    .expect("bundled component must be valid");
    project
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_starter_is_valid_localized_and_has_no_code_dependencies() {
        for language in ["en", "ru"] {
            let project = create(language);
            assert_eq!(project.pages.len(), 2);
            assert_eq!(project.language, language);
            assert_eq!(project.components.len(), 1);
            assert_eq!(project.pages[0].links.len(), 2);
            assert!(project.variables.iter().all(|variable| variable.persistent));
            assert!(
                project
                    .pages
                    .iter()
                    .flat_map(|page| &page.nodes)
                    .all(|node| !matches!(node.kind, 10 | 11))
            );
            assert!(
                project
                    .pages
                    .iter()
                    .flat_map(|page| &page.nodes)
                    .any(|node| node
                        .actions
                        .iter()
                        .any(|rule| rule.action == ActionKind::AppendRecord))
            );
            let parsed = Project::parse(&serde_json::to_string(&project).unwrap()).unwrap();
            assert_eq!(parsed, project);
            let component = &project.components[0].page;
            assert_eq!(component.nodes.len(), 3);
            assert_eq!(
                component
                    .nodes
                    .iter()
                    .map(|node| node.actions.len())
                    .sum::<usize>(),
                4
            );
        }
    }
}
