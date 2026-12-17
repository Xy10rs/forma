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
pub const BLOCKS: [&str; 12] = [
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
];
pub const DEFAULT: [&str; 12] = [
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
];
impl Page {
    pub fn add(&mut self, k: usize, x: f64, y: f64, s: &str) -> usize {
        self.nodes.push(Node {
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
                top: 24
                    + 60 * self
                        .nodes
                        .iter()
                        .filter(|n| matches!(n.kind, 1 | 2 | 7 | 8 | 9))
                        .count() as i32,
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
            || ![0, 1, 3, 4, 5, 6, 7, 9, 10, 11].contains(&self.nodes[a].kind)
            || ![2, 3, 4, 8, 10, 11].contains(&self.nodes[b].kind)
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
    pub fn propagate(&self, from: usize, value: String) -> Vec<(usize, String)> {
        let mut out = vec![];
        if from >= self.nodes.len() {
            return out;
        }
        let mut seen = vec![false; self.nodes.len()];
        let mut q = std::collections::VecDeque::from([(from, value)]);
        while let Some((i, v)) = q.pop_front() {
            if seen[i] {
                continue;
            }
            seen[i] = true;
            for &(_, b) in self.links.iter().filter(|e| e.0 == i) {
                let n = &self.nodes[b];
                match n.kind {
                    3 => q.push_back((b, n.text.clone())),
                    4 if v == n.text => q.push_back((b, v.clone())),
                    2 | 8 | 10 | 11 => out.push((b, v.clone())),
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
            version: 4,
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
        if !(1..=4).contains(&p.version) || p.kind >= 4 || p.pages.is_empty() {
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
            if page.nodes.len() > 2000 || page.links.len() > 8000 || page.name.len() > 1024 {
                return Err(tr(
                    "Scene exceeds the supported size (2,000 blocks, 8,000 connections)",
                )
                .into());
            }
            if page.nodes.iter().any(|n| {
                n.kind >= 12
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
            }
            for (a, b) in std::mem::take(&mut page.links) {
                page.connect(a, b)?
            }
        }
        p.version = 4;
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
        assert_eq!(project.version, 4);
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
