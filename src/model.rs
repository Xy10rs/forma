use crate::i18n::{in_language, tr};
use serde::{Deserialize, Serialize};

fn legacy_language() -> String {
    "ru".into()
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
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
pub struct Page {
    pub name: String,
    pub nodes: Vec<Node>,
    pub links: Vec<(usize, usize)>,
    /// 0 keeps explicit positions; 1 and 2 arrange widgets in a resizable box.
    #[serde(default)]
    pub layout_mode: usize,
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Node {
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
    pub operation: String,
    pub number: f64,
    pub minimum: f64,
    pub maximum: f64,
    pub step: f64,
    pub delay_ms: u32,
    pub options: Vec<String>,
    pub max_items: usize,
}
impl Default for BlockConfig {
    fn default() -> Self {
        Self {
            operation: "trim".into(),
            number: 1.,
            minimum: 0.,
            maximum: 100.,
            step: 1.,
            delay_ms: 500,
            options: vec!["Option 1".into(), "Option 2".into(), "Option 3".into()],
            max_items: 100,
        }
    }
}
impl BlockConfig {
    pub fn for_kind(kind: usize) -> Self {
        Self {
            operation: match kind {
                14 => "add",
                15 => "contains",
                _ => "trim",
            }
            .into(),
            ..Self::default()
        }
    }
}

/// Shared by file validation and the editor's live problem inspector.
pub fn configuration_error(node: &Node) -> Option<&'static str> {
    let config = &node.config;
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
    if matches!(node.kind, 18 | 20)
        && (config.minimum >= config.maximum
            || config.minimum.abs() > 1e12
            || config.maximum.abs() > 1e12)
    {
        return Some("Minimum must be below Maximum, with both between -1e12 and 1e12.");
    }
    if matches!(node.kind, 16 | 18) && config.step <= 0. {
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
    None
}
#[derive(Clone, Default, Serialize, Deserialize, Debug, PartialEq)]
pub struct Layout {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub accent: bool,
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
pub const BLOCKS: [&str; 24] = [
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
];
pub const DEFAULT: [&str; 24] = [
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
];
pub fn block_source(kind: usize) -> bool {
    matches!(kind, 0 | 1 | 3..=7 | 9..=19 | 21 | 22)
}
pub fn block_target(kind: usize) -> bool {
    matches!(kind, 2..=4 | 8 | 10..=17 | 20 | 22 | 23)
}
pub fn block_visible(kind: usize) -> bool {
    matches!(kind, 1 | 2 | 7..=9 | 18..=21 | 23)
}
pub fn block_icon(kind: usize) -> &'static str {
    const ICONS: [&str; 24] = [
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
    ];
    ICONS
        .get(kind)
        .copied()
        .unwrap_or("application-x-executable-symbolic")
}
pub fn block_help(kind: usize) -> &'static str {
    const HELP: [&str; 24] = [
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
    ];
    HELP.get(kind).copied().unwrap_or("")
}

pub const MAX_SIGNAL_BYTES: usize = 1024 * 1024;
pub const MAX_EVENT_BYTES: usize = 16 * 1024 * 1024;
#[derive(Default)]
pub struct GraphState {
    counters: std::collections::BTreeMap<usize, f64>,
}
#[derive(Debug, PartialEq)]
pub enum FlowEvent {
    Value(usize, String),
    Processed(usize, String),
    Filtered(usize),
    Delay(usize, String, u32),
    Error(usize, String),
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
impl Page {
    pub fn add(&mut self, k: usize, x: f64, y: f64, s: &str) -> usize {
        self.nodes.push(Node {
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
                top: 24 + 60 * self.nodes.iter().filter(|n| block_visible(n.kind)).count() as i32,
                accent: k == 1,
                ..Default::default()
            },
        });
        self.nodes.len() - 1
    }
    pub fn remove(&mut self, i: usize) {
        self.nodes.remove(i);
        self.links.retain(|&(a, b)| a != i && b != i);
        for (a, b) in &mut self.links {
            *a -= usize::from(*a > i);
            *b -= usize::from(*b > i)
        }
    }
    pub fn connect(&mut self, a: usize, b: usize) -> Result<(), String> {
        if self.links.len() >= 8000 {
            return Err(tr("This graph has reached its connection limit.").into());
        }
        if a >= self.nodes.len()
            || b >= self.nodes.len()
            || !block_source(self.nodes[a].kind)
            || !block_target(self.nodes[b].kind)
        {
            return Err(tr(
                "Соедините источник с текстом, состоянием, условием, кодом или уведомлением",
            )
            .into());
        }
        let mut stack = vec![b];
        let mut seen = vec![false; self.nodes.len()];
        while let Some(i) = stack.pop() {
            if i == a {
                return Err(tr("Циклическая связь заблокирована").into());
            }
            if !seen[i] {
                seen[i] = true;
                stack.extend(self.links.iter().filter(|e| e.0 == i).map(|e| e.1))
            }
        }
        if self.links.contains(&(a, b)) {
            return Err(tr("Связь уже существует").into());
        }
        self.links.push((a, b));
        Ok(())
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
        let mut out = vec![];
        if from >= self.nodes.len() {
            return out;
        }
        if value.len() > MAX_SIGNAL_BYTES {
            return vec![FlowEvent::Error(
                from,
                tr("A signal exceeds the 1 MiB limit.").into(),
            )];
        }
        let mut seen = vec![false; self.nodes.len()];
        let mut processed = vec![false; self.nodes.len()];
        let mut event_bytes = value.len();
        let mut queue = std::collections::VecDeque::from([(from, value)]);
        while let Some((index, value)) = queue.pop_front() {
            if seen[index] {
                continue;
            }
            seen[index] = true;
            for &(_, next) in self.links.iter().filter(|edge| edge.0 == index) {
                let Some(node) = self.nodes.get(next) else {
                    continue;
                };
                match node.kind {
                    3 | 4 | 12..=16 | 22 => {
                        if processed[next] {
                            continue;
                        }
                        processed[next] = true;
                        match transform(node, next, &value, state) {
                            Ok(Some(result)) => {
                                if !reserve_event(
                                    &mut event_bytes,
                                    result.len().saturating_mul(2),
                                    next,
                                    &mut out,
                                ) {
                                    return out;
                                }
                                out.push(FlowEvent::Processed(next, result.clone()));
                                queue.push_back((next, result));
                            }
                            Ok(None) => out.push(FlowEvent::Filtered(next)),
                            Err(error) => {
                                let error: String = error.chars().take(4000).collect();
                                if !reserve_event(&mut event_bytes, error.len(), next, &mut out) {
                                    return out;
                                }
                                out.push(FlowEvent::Error(next, error));
                            }
                        }
                    }
                    17 => {
                        if !reserve_event(&mut event_bytes, value.len(), next, &mut out) {
                            return out;
                        }
                        out.push(FlowEvent::Delay(next, value.clone(), node.config.delay_ms));
                    }
                    2 | 8 | 10 | 11 | 20 | 23 => {
                        if !reserve_event(&mut event_bytes, value.len(), next, &mut out) {
                            return out;
                        }
                        out.push(FlowEvent::Value(next, value.clone()));
                    }
                    _ => {}
                }
            }
        }
        out
    }
}
impl Project {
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
            };
        }
        Self {
            version: 5,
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
        }
    }
    pub fn parse(data: &str) -> Result<Self, String> {
        let mut p: Self = serde_json::from_str(data)
            .map_err(|e| crate::i18n::format("Ошибка формата проекта • {}", &[&e.to_string()]))?;
        if !(1..=5).contains(&p.version) || p.kind >= 4 || p.pages.is_empty() {
            return Err(tr("Неизвестная версия или тип проекта").into());
        }
        if !["en", "ru"].contains(&p.language.as_str()) {
            return Err(tr("Unsupported project language").into());
        }
        if p.pages.len() > 128
            || p.name.len() > 1024
            || p.pages.iter().map(|page| page.nodes.len()).sum::<usize>() > 10_000
        {
            return Err(
                tr("Project exceeds the supported size (128 scenes, 10,000 blocks)").into(),
            );
        }
        for page in &mut p.pages {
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
            for node in &page.nodes {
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
                    || node.code.len() > 256 * 1024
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
                if let Some(error) = configuration_error(node) {
                    return Err(tr(error).into());
                }
            }
            for (a, b) in std::mem::take(&mut page.links) {
                page.connect(a, b)?
            }
        }
        p.version = 5;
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
        assert_eq!(g.links, [(0, 1), (0, 2)])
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
        p.pages[0].links.push((0, 123));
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
        assert_eq!(project.version, 5);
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
        assert_eq!(project.version, 5);
        assert_eq!(project.pages[0].layout_mode, 0);
        assert_eq!(project.pages[0].nodes[0].config, BlockConfig::default());
    }
    #[test]
    fn every_new_block_round_trips_and_bad_settings_fail_validation() {
        let mut project = Project::new_in(1, false, "en");
        for kind in 0..BLOCKS.len() {
            project.pages[0].add(kind, 0., 0., DEFAULT[kind]);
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
