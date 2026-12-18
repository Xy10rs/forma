//! Small working applications for the template gallery; no external runtimes required.
use crate::model::{Page, block_visible};

#[derive(Clone, Copy, Debug)]
pub struct Template {
    pub title: &'static str,
    pub description: &'static str,
    pub category: &'static str,
}

pub const CATALOG: &[Template] = &[
    Template {
        title: "Text toolbox",
        description: "Trim and uppercase text, count words and characters, and inspect several branches from one input.",
        category: "Text",
    },
    Template {
        title: "Tip calculator",
        description: "Move a bill slider to calculate a 15% tip and the total. Change the math operands to adapt it.",
        category: "Numbers",
    },
    Template {
        title: "Click counter",
        description: "Count button presses and reset the counter. State lasts for the current preview or application session.",
        category: "Numbers",
    },
    Template {
        title: "Session list",
        description: "Enter items and keep the latest 50 in an on-screen list. The list is temporary and is not saved to disk.",
        category: "Lists",
    },
    Template {
        title: "JSON inspector",
        description: "Paste JSON and extract its name field with the /name JSON Pointer. Edit the pointer to explore other fields.",
        category: "Data",
    },
    Template {
        title: "Status dashboard",
        description: "Combine a clock, network status and a selectable work status in a resizable dashboard.",
        category: "Dashboard",
    },
    Template {
        title: "Progress controller",
        description: "Connect a slider to a progress bar and a percentage label. Explore one event feeding several outputs.",
        category: "Controls",
    },
    Template {
        title: "Delayed echo",
        description: "Send text through a 750 ms delay while a second branch shows the immediate value.",
        category: "Events",
    },
    Template {
        title: "Keyword gate",
        description: "Only messages containing #keep reach the result. Matching is case-sensitive and does not validate arbitrary data.",
        category: "Events",
    },
    Template {
        title: "Unit converter",
        description: "Enter kilometres and convert them to miles with a math block and a formatted result.",
        category: "Numbers",
    },
];

const RUSSIAN: &[Template] = &[
    Template {
        title: "Работа с текстом",
        description: "Уберите пробелы по краям, измените регистр, посчитайте слова и символы: несколько веток от одного ввода.",
        category: "Текст",
    },
    Template {
        title: "Калькулятор чаевых",
        description: "Выберите сумму счёта ползунком: приложение рассчитает чаевые 15% и итог. Процент меняется в математических блоках.",
        category: "Числа",
    },
    Template {
        title: "Счётчик нажатий",
        description: "Считайте нажатия кнопки и сбрасывайте результат. Счётчик хранится только во время текущего запуска.",
        category: "Числа",
    },
    Template {
        title: "Временный список",
        description: "Добавляйте пункты в экранный список. Хранятся последние 50 записей; после закрытия они исчезнут.",
        category: "Списки",
    },
    Template {
        title: "Просмотр JSON",
        description: "Вставьте JSON и получите поле name через JSON Pointer /name. Измените путь для доступа к другим полям.",
        category: "Данные",
    },
    Template {
        title: "Панель статуса",
        description: "Часы, доступность сети и выбранный статус работы в одном макете, который подстраивается под окно.",
        category: "Панель",
    },
    Template {
        title: "Индикатор прогресса",
        description: "Ползунок управляет индикатором и подписью с процентом: одно событие направляется в несколько выходов.",
        category: "Элементы",
    },
    Template {
        title: "Эхо с задержкой",
        description: "Одна ветка показывает текст сразу, а вторая получает его через 750 мс.",
        category: "События",
    },
    Template {
        title: "Фильтр по слову",
        description: "До результата доходят только сообщения с #keep. Поиск учитывает регистр и не проверяет корректность данных.",
        category: "События",
    },
    Template {
        title: "Конвертер расстояний",
        description: "Введите километры и получите мили через математический блок и форматирование текста.",
        category: "Числа",
    },
];

pub fn catalog(language: &str) -> &'static [Template] {
    if language == "ru" { RUSSIAN } else { CATALOG }
}

fn phrase<'a>(language: &str, english: &'a str, russian: &'a str) -> &'a str {
    if language == "ru" { russian } else { english }
}

fn node(page: &mut Page, kind: usize, text: &str) -> usize {
    let index = page.add(kind, 0.0, 0.0, text);
    let node = &mut page.nodes[index];
    if matches!(kind, 2 | 20) {
        node.layout.height = if kind == 20 { 28 } else { 32 };
    }
    if kind == 21 {
        node.layout.height = 140;
    }
    if kind == 23 {
        node.layout.height = 180;
        node.config.max_items = 50;
    }
    index
}

fn heading(page: &mut Page, title: &str, help: &str) {
    let title = node(page, 2, title);
    page.nodes[title].appearance.font_size = 22;
    page.nodes[title].appearance.bold = true;
    let help = node(page, 2, help);
    page.nodes[help].appearance.font_size = 12;
    page.nodes[help].layout.height = 40;
}

fn chain(page: &mut Page, nodes: &[usize]) {
    for pair in nodes.windows(2) {
        page.connect(pair[0], pair[1])
            .expect("valid built-in template");
    }
}

fn formatted_output(page: &mut Page, from: usize, format: &str, initial: &str) {
    let format = node(page, 13, format);
    let output = node(page, 2, initial);
    chain(page, &[from, format, output]);
}

fn cents(page: &mut Page, from: usize, language: &str) -> usize {
    let scale = node(page, 14, phrase(language, "To cents", "Перевести в сотые"));
    page.nodes[scale].config.operation = "multiply".into();
    page.nodes[scale].config.number = 100.0;
    let round = node(page, 14, phrase(language, "Round cents", "Округлить сотые"));
    page.nodes[round].config.operation = "round".into();
    let result = node(page, 14, phrase(language, "From cents", "Из сотых"));
    page.nodes[result].config.operation = "divide".into();
    page.nodes[result].config.number = 100.0;
    chain(page, &[from, scale, round, result]);
    result
}

/// Create a ready-to-run graph. Labels use the project's language, independently of UI language.
pub fn create(index: usize, language: &str) -> Page {
    let index = if index < CATALOG.len() { index } else { 0 };
    let item = catalog(language)[index];
    let mut page = Page {
        name: item.title.into(),
        layout_mode: 1,
        ..Default::default()
    };
    let words = |en, ru| phrase(language, en, ru);
    match index {
        0 => {
            heading(
                &mut page,
                item.title,
                words(
                    "Enter text and press Send to update every result.",
                    "Введите текст и нажмите «Отправить», чтобы обновить результаты.",
                ),
            );
            let input = node(&mut page, 21, words("Your text", "Ваш текст"));
            let trim = node(
                &mut page,
                12,
                words("Trim edges", "Убрать пробелы по краям"),
            );
            let uppercase = node(&mut page, 12, words("Uppercase", "Верхний регистр"));
            page.nodes[uppercase].config.operation = "uppercase".into();
            let output = node(
                &mut page,
                2,
                words(
                    "Your cleaned text will appear here.",
                    "Здесь появится обработанный текст.",
                ),
            );
            chain(&mut page, &[input, trim, uppercase, output]);
            let count_words = node(&mut page, 12, words("Count words", "Посчитать слова"));
            page.nodes[count_words].config.operation = "words".into();
            chain(&mut page, &[trim, count_words]);
            formatted_output(
                &mut page,
                count_words,
                words("Words: {value}", "Слова: {value}"),
                words("Words: 0", "Слова: 0"),
            );
            let characters = node(
                &mut page,
                12,
                words("Count characters", "Посчитать символы"),
            );
            page.nodes[characters].config.operation = "length".into();
            chain(&mut page, &[trim, characters]);
            formatted_output(
                &mut page,
                characters,
                words("Characters: {value}", "Символы: {value}"),
                words("Characters: 0", "Символы: 0"),
            );
        }
        1 => {
            heading(
                &mut page,
                item.title,
                words(
                    "Move the slider to set the bill. Tip: 15%.",
                    "Выберите сумму счёта ползунком. Чаевые: 15%.",
                ),
            );
            let bill = node(&mut page, 18, words("Bill amount", "Сумма счёта"));
            page.nodes[bill].config.maximum = 200.0;
            page.nodes[bill].config.number = 40.0;
            let tip = node(&mut page, 14, words("Tip at 15%", "Чаевые 15%"));
            page.nodes[tip].config.operation = "multiply".into();
            page.nodes[tip].config.number = 0.15;
            let total = node(&mut page, 14, words("Total with tip", "Итого с чаевыми"));
            page.nodes[total].config.operation = "multiply".into();
            page.nodes[total].config.number = 1.15;
            chain(&mut page, &[bill, tip]);
            chain(&mut page, &[bill, total]);
            let tip = cents(&mut page, tip, language);
            let total = cents(&mut page, total, language);
            formatted_output(
                &mut page,
                tip,
                words("Tip: {value}", "Чаевые: {value}"),
                words("Tip: 6", "Чаевые: 6"),
            );
            formatted_output(
                &mut page,
                total,
                words("Total: {value}", "Итого: {value}"),
                words("Total: 46", "Итого: 46"),
            );
        }
        2 => {
            heading(
                &mut page,
                item.title,
                words(
                    "Each press adds one. Reset starts again at zero.",
                    "Каждое нажатие добавляет единицу. Сброс возвращает ноль.",
                ),
            );
            let increment = node(&mut page, 1, words("Add one", "Добавить один"));
            let reset = node(&mut page, 1, words("Reset", "Сброс"));
            page.nodes[reset].appearance.style = 0;
            page.nodes[reset].layout.accent = false;
            let reset_value = node(&mut page, 3, "reset");
            let counter = node(&mut page, 16, words("Session count", "Счётчик сеанса"));
            let start = node(&mut page, 0, "reset");
            chain(&mut page, &[increment, counter]);
            chain(&mut page, &[reset, reset_value, counter]);
            chain(&mut page, &[start, counter]);
            formatted_output(
                &mut page,
                counter,
                words("Count: {value}", "Счёт: {value}"),
                words("Count: 0", "Счёт: 0"),
            );
        }
        3 => {
            heading(
                &mut page,
                item.title,
                words(
                    "Type an item and press Enter. Keeps 50 items until this window closes.",
                    "Введите пункт и нажмите Enter. До закрытия окна хранятся 50 последних пунктов.",
                ),
            );
            let input = node(&mut page, 9, words("New item", "Новый пункт"));
            let trim = node(&mut page, 12, words("Trim item", "Убрать лишние пробелы"));
            let list = node(&mut page, 23, words("Your items", "Ваши пункты"));
            chain(&mut page, &[input, trim, list]);
        }
        4 => {
            heading(
                &mut page,
                item.title,
                words(
                    "Try {\"name\":\"Ada\"}, then press Send. Change /name to read another field.",
                    "Введите {\"name\":\"Ада\"} и нажмите «Отправить». Измените /name для чтения другого поля.",
                ),
            );
            let input = node(&mut page, 21, "JSON");
            let pointer = node(&mut page, 22, "/name");
            chain(&mut page, &[input, pointer]);
            formatted_output(
                &mut page,
                pointer,
                words("Name: {value}", "Имя: {value}"),
                words("Name: —", "Имя: —"),
            );
        }
        5 => {
            heading(
                &mut page,
                item.title,
                words(
                    "Live time and connectivity, plus a status you choose.",
                    "Текущее время, доступность сети и выбранный вами статус.",
                ),
            );
            let clock = node(&mut page, 5, "%H:%M:%S");
            formatted_output(
                &mut page,
                clock,
                words("Time: {value}", "Время: {value}"),
                words("Time: —", "Время: —"),
            );
            let network = node(&mut page, 6, words("Network", "Сеть"));
            formatted_output(
                &mut page,
                network,
                words("Network: {value}", "Сеть: {value}"),
                words("Network: —", "Сеть: —"),
            );
            let status = node(&mut page, 19, words("Work status", "Статус работы"));
            page.nodes[status].config.options = if language == "ru" {
                vec!["Готов", "Работаю", "Перерыв", "Завершено"]
            } else {
                vec!["Ready", "Working", "Taking a break", "Done"]
            }
            .into_iter()
            .map(str::to_owned)
            .collect();
            formatted_output(
                &mut page,
                status,
                words("Status: {value}", "Статус: {value}"),
                words("Status: Ready", "Статус: Готов"),
            );
        }
        6 => {
            heading(
                &mut page,
                item.title,
                words(
                    "Move the slider: the bar and percentage update together.",
                    "Перемещайте ползунок: индикатор и процент обновляются вместе.",
                ),
            );
            let slider = node(&mut page, 18, words("Completion", "Выполнение"));
            page.nodes[slider].config.step = 5.0;
            page.nodes[slider].config.number = 25.0;
            let progress = node(&mut page, 20, words("Progress", "Прогресс"));
            chain(&mut page, &[slider, progress]);
            formatted_output(
                &mut page,
                slider,
                words("Complete: {value}%", "Выполнено: {value}%"),
                words("Complete: 25%", "Выполнено: 25%"),
            );
        }
        7 => {
            heading(
                &mut page,
                item.title,
                words(
                    "Type a message and press Enter. Compare immediate and delayed delivery.",
                    "Введите сообщение и нажмите Enter. Сравните немедленную и отложенную доставку.",
                ),
            );
            let input = node(&mut page, 9, words("Message", "Сообщение"));
            formatted_output(
                &mut page,
                input,
                words("Sent: {value}", "Отправлено: {value}"),
                words("Sent: —", "Отправлено: —"),
            );
            let delay = node(&mut page, 17, words("Wait 750 ms", "Подождать 750 мс"));
            page.nodes[delay].config.delay_ms = 750;
            chain(&mut page, &[input, delay]);
            formatted_output(
                &mut page,
                delay,
                words("Received: {value}", "Получено: {value}"),
                words("Received: —", "Получено: —"),
            );
        }
        8 => {
            heading(
                &mut page,
                item.title,
                words(
                    "Enter a message containing #keep. Other messages leave the result unchanged.",
                    "Введите сообщение с #keep. Остальные сообщения не меняют результат.",
                ),
            );
            let input = node(
                &mut page,
                9,
                words("Try: #keep Buy tea", "Пример: #keep Купить чай"),
            );
            let gate = node(&mut page, 15, "#keep");
            chain(&mut page, &[input, gate]);
            formatted_output(
                &mut page,
                gate,
                words("Accepted: {value}", "Принято: {value}"),
                words("Waiting for #keep…", "Ожидается #keep…"),
            );
        }
        _ => {
            heading(
                &mut page,
                item.title,
                words(
                    "Enter kilometres as a number, for example 10 or 2.5, then press Enter.",
                    "Введите число километров, например 10 или 2.5, и нажмите Enter.",
                ),
            );
            let input = node(&mut page, 9, words("Kilometres", "Километры"));
            let convert = node(
                &mut page,
                14,
                words("Kilometres to miles", "Километры в мили"),
            );
            page.nodes[convert].config.operation = "multiply".into();
            page.nodes[convert].config.number = 0.621371;
            chain(&mut page, &[input, convert]);
            formatted_output(
                &mut page,
                convert,
                words("Miles: {value}", "Мили: {value}"),
                words("Miles: —", "Мили: —"),
            );
        }
    }
    // Coordinates remain meaningful if a user later switches from flow to fixed layout.
    let mut top = 24;
    for node in &mut page.nodes {
        if block_visible(node.kind) {
            node.layout.left = 24;
            node.layout.top = top;
            top += node.layout.height.max(44) + 16;
        }
    }
    crate::workflow::auto_arrange(&mut page).expect("built-in template fits the graph canvas");
    page
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Project;
    use crate::workflow::{Severity, inspect};

    #[test]
    fn every_template_is_portable_connected_and_needs_no_code_runtime() {
        assert_eq!(CATALOG.len(), RUSSIAN.len());
        for language in ["en", "ru"] {
            for index in 0..CATALOG.len() {
                let mut project = Project::new_in(1, false, language);
                project.pages = vec![create(index, language)];
                let encoded = serde_json::to_string(&project).unwrap();
                assert_eq!(
                    Project::parse(&encoded).unwrap(),
                    project,
                    "template {index}/{language}"
                );
                assert!(
                    !project.pages[0]
                        .nodes
                        .iter()
                        .any(|node| matches!(node.kind, 10 | 11))
                );
                assert_eq!(project.pages[0].layout_mode, 1);
                let problems: Vec<_> = inspect(&project)
                    .into_iter()
                    .filter(|issue| issue.severity != Severity::Info)
                    .collect();
                assert!(
                    problems.is_empty(),
                    "template {index}/{language}: {problems:?}"
                );
            }
        }
    }

    #[test]
    fn language_changes_owned_labels_not_logic_commands_or_user_edited_copies() {
        let english = create(2, "en");
        let russian = create(2, "ru");
        assert_ne!(english.name, russian.name);
        assert!(english.nodes.iter().any(|node| node.text == "Reset"));
        assert!(russian.nodes.iter().any(|node| node.text == "Сброс"));
        for page in [&english, &russian] {
            assert!(
                page.nodes
                    .iter()
                    .any(|node| node.kind == 3 && node.text == "reset")
            );
        }
        let mut edited = create(0, "en");
        edited.nodes[0].text = "My custom toolbox".into();
        assert_ne!(edited.nodes[0].text, create(0, "en").nodes[0].text);
        assert_eq!(create(999, "en"), create(0, "en"));
    }

    #[test]
    fn practical_defaults_match_visible_instructions() {
        let tip = create(1, "en");
        let math: Vec<_> = tip.nodes.iter().filter(|node| node.kind == 14).collect();
        assert!(math.iter().any(|node| node.config.number == 0.15));
        assert!(math.iter().any(|node| node.config.number == 1.15));
        assert_eq!(
            create(3, "en")
                .nodes
                .iter()
                .find(|node| node.kind == 23)
                .unwrap()
                .config
                .max_items,
            50
        );
        assert_eq!(
            create(7, "en")
                .nodes
                .iter()
                .find(|node| node.kind == 17)
                .unwrap()
                .config
                .delay_ms,
            750
        );
        assert_eq!(
            create(4, "en")
                .nodes
                .iter()
                .find(|node| node.kind == 22)
                .unwrap()
                .text,
            "/name"
        );
    }

    #[test]
    fn templates_deliver_the_advertised_results() {
        let tip = create(1, "en");
        let bill = tip.nodes.iter().position(|node| node.kind == 18).unwrap();
        let results: Vec<_> = tip
            .propagate(bill, "29".into())
            .into_iter()
            .map(|(_, text)| text)
            .collect();
        assert!(results.contains(&"Tip: 4.35".into()));
        assert!(results.contains(&"Total: 33.35".into()));

        let toolbox = create(0, "en");
        let input = toolbox
            .nodes
            .iter()
            .position(|node| node.kind == 21)
            .unwrap();
        let results: Vec<_> = toolbox
            .propagate(input, "  hi world  ".into())
            .into_iter()
            .map(|(_, text)| text)
            .collect();
        assert!(results.contains(&"HI WORLD".into()));
        assert!(results.contains(&"Words: 2".into()));
        assert!(results.contains(&"Characters: 8".into()));

        let gate = create(8, "en");
        let input = gate.nodes.iter().position(|node| node.kind == 9).unwrap();
        assert!(gate.propagate(input, "Ignore this".into()).is_empty());
        assert!(
            gate.propagate(input, "#KEEP is case-sensitive".into())
                .is_empty()
        );
        assert_eq!(
            gate.propagate(input, "#keep Tea".into())[0].1,
            "Accepted: #keep Tea"
        );
    }
}
