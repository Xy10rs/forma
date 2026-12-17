use std::sync::atomic::{AtomicU8, Ordering};

// English is the default. The application initializes this from its settings or
// FORMA_LANG before creating windows. Project text has its own stored language.
static LANGUAGE: AtomicU8 = AtomicU8::new(0);

pub fn set_language(language: &str) {
    LANGUAGE.store(u8::from(is_russian(language)), Ordering::Relaxed);
}

pub fn language() -> &'static str {
    if LANGUAGE.load(Ordering::Relaxed) == 1 {
        "ru"
    } else {
        "en"
    }
}

fn is_russian(language: &str) -> bool {
    language
        .split(['-', '_', '.', '@'])
        .next()
        .unwrap_or("")
        .eq_ignore_ascii_case("ru")
}

/// Translate application-owned interface text only. User text is never passed here.
pub fn tr(key: &str) -> &str {
    in_language(language(), key)
}

pub fn in_language<'a>(language: &str, key: &'a str) -> &'a str {
    if is_russian(language) {
        return TRANSLATIONS
            .iter()
            .find_map(|(source, translated)| (*translated == key).then_some(*source))
            .unwrap_or(key);
    }
    TRANSLATIONS
        .iter()
        .find_map(|(source, translated)| (*source == key).then_some(*translated))
        .unwrap_or(key)
}

/// Replace positional {} markers without interpreting inserted user text.
pub fn format(key: &str, arguments: &[&str]) -> String {
    format_in_language(language(), key, arguments)
}

pub fn format_in_language(language: &str, key: &str, arguments: &[&str]) -> String {
    let mut parts = in_language(language, key).split("{}");
    let mut output = parts.next().unwrap_or("").to_owned();
    for (index, part) in parts.enumerate() {
        output.push_str(arguments.get(index).copied().unwrap_or("{}"));
        output.push_str(part);
    }
    output
}

const TRANSLATIONS: &[(&str, &str)] = &[
    (
        "Сборка не удалась • {}\nЖурнал: {}\n{}",
        "Build failed • {}\nLog: {}\n{}",
    ),
    ("Среда сборки не готова", "Build environment check failed"),
    (
        "Сборка превысила ограничение в 20 минут",
        "Build timed out after 20 minutes",
    ),
    (
        "Вывод сборки превысил 16 МиБ",
        "Build output exceeded 16 MiB",
    ),
    (
        "Не удалось создать журнал сборки • {}",
        "Could not create build log • {}",
    ),
    (
        "Не удалось получить вывод сборки • {}",
        "Could not capture build output • {}",
    ),
    (
        "Не удалось скопировать собранное приложение • {}",
        "Could not copy the built application • {}",
    ),
    (
        "Не удалось запустить собранное приложение • {}",
        "Could not start the built application • {}",
    ),
    (
        "Не удалось получить вывод кода • {}",
        "Could not capture code output • {}",
    ),
    (
        "Не удалось прочитать вывод кода • {}",
        "Could not read code output • {}",
    ),
    (
        "Достигнуто ограничение количества связей в схеме.",
        "This graph has reached its connection limit.",
    ),
    (
        "Нельзя сохранить некорректный проект",
        "Cannot save invalid project",
    ),
    ("Недавние проекты…", "Recent projects…"),
    ("Дублировать блок", "Duplicate block"),
    ("Среда сборки…", "Build environment…"),
    ("Журнал сборки…", "Build log…"),
    ("Настройки…", "Settings…"),
    ("Горячие клавиши…", "Keyboard shortcuts…"),
    ("О Forma", "About Forma"),
    ("Главное меню", "Main menu"),
    ("Горячие клавиши", "Keyboard shortcuts"),
    (
        "Создавайте небольшие приложения из связанных блоков.",
        "Build small applications with connected blocks.",
    ),
    ("Не удалось открыть проект", "Could not open project"),
    ("Не удалось сохранить проект", "Could not save project"),
    ("Копировать в буфер", "Copy to clipboard"),
    (
        "Не удалось сохранить данные восстановления",
        "Recovery could not be saved",
    ),
    ("Проекты Forma (*.json)", "Forma projects (*.json)"),
    (
        "Сохранить изменения перед продолжением?",
        "Save changes before continuing?",
    ),
    (
        "Можно сохранить проект, отменить изменения или продолжить редактирование.",
        "You can save your project, discard these changes, or keep editing.",
    ),
    ("Не сохранять изменения", "Discard changes"),
    (
        "Восстановить несохранённый проект?",
        "Recover unsaved work?",
    ),
    (
        "Предыдущий сеанс завершился до сохранения этих изменений.",
        "An earlier session ended before these changes were saved.",
    ),
    ("Позже", "Later"),
    ("Удалить восстановление", "Discard recovery"),
    ("Восстановить", "Restore"),
    (
        "Изменения восстановлены. Сохраните проект, когда будете готовы.",
        "Recovered changes. Save the project when ready.",
    ),
    (
        "Выберите блок для дублирования.",
        "Select a block to duplicate.",
    ),
    (
        "Достигнуто ограничение количества блоков в схеме.",
        "This graph has reached its block limit.",
    ),
    (
        "Достигнуто ограничение количества схем в проекте.",
        "This project has reached its graph limit.",
    ),
    (
        "Блок продублирован без связей.",
        "Block duplicated without connections.",
    ),
    (
        "Разрешить выполнение кода проекта?",
        "Run this project's code?",
    ),
    (
        "Блоки Python и Rust выполняются с правами вашей учётной записи. Продолжайте, только если доверяете проекту. Разрешение действует до открытия другого проекта.",
        "Python and Rust blocks run with your account's permissions. Continue only if you trust this project. This choice lasts until you open another project.",
    ),
    ("Выполнить код", "Run code"),
    ("Недавние проекты", "Recent projects"),
    (
        "Здесь появятся сохранённые и открытые проекты.",
        "Saved and opened projects appear here.",
    ),
    ("Настройки", "Settings"),
    ("Язык интерфейса", "Interface language"),
    (
        "Язык изменится после перезапуска Forma. Тексты проекта сохранят исходный язык.",
        "Language changes apply after restarting Forma. Project text keeps its original language.",
    ),
    ("Внешний вид", "Appearance"),
    ("Тёмная", "Dark"),
    ("Светлая", "Light"),
    ("Системная", "System"),
    ("Готово и закрыть", "Done"),
    ("Среда сборки", "Build environment"),
    (
        "Проверка инструментов и библиотек…",
        "Checking tools and libraries…",
    ),
    (
        "Сначала соберите проект, чтобы создать журнал.",
        "Build a project first to create a log.",
    ),
    ("Журнал сборки", "Build log"),
    (
        "Неподдерживаемый язык проекта",
        "Unsupported project language",
    ),
    (
        "Проект превышает ограничения: 128 схем, 10 000 блоков",
        "Project exceeds the supported size (128 scenes, 10,000 blocks)",
    ),
    (
        "Схема превышает ограничения: 2 000 блоков, 8 000 связей",
        "Scene exceeds the supported size (2,000 blocks, 8,000 connections)",
    ),
    ("Не удалось проверить файл", "Cannot inspect file"),
    ("Не удалось открыть файл", "Cannot open file"),
    ("Не удалось прочитать файл", "Cannot read file"),
    (
        "Не удалось проверить место сохранения",
        "Cannot inspect destination",
    ),
    (
        "Не удалось создать временный файл",
        "Cannot create temporary file",
    ),
    (
        "Не удалось записать временный файл",
        "Cannot write temporary file",
    ),
    ("Не удалось заменить файл", "Cannot replace destination"),
    (
        "Не удалось преобразовать проект в JSON",
        "Cannot encode JSON",
    ),
    (
        "Не удалось создать каталог хранения",
        "Cannot create storage directory",
    ),
    (
        "Файл проекта имеет некорректную кодировку UTF-8",
        "Project is not valid UTF-8",
    ),
    ("Не удалось прочитать проект", "Cannot read project"),
    (
        "Ctrl+N  Новый проект\nCtrl+O  Открыть проект\nCtrl+S  Сохранить\nCtrl+Shift+S  Сохранить как\nCtrl+Z  Отменить\nCtrl+Shift+Z  Повторить\nCtrl+D  Дублировать выбранный блок\nDelete  Удалить выбранный блок (фокус на холсте)\nEscape  Отменить соединение\nF5  Просмотр\nF6  Собрать\nF7  Собрать и запустить\nCtrl+Shift+E  Экспорт исходников\nF1  Справка",
        "Ctrl+N  New project\nCtrl+O  Open project\nCtrl+S  Save\nCtrl+Shift+S  Save as\nCtrl+Z  Undo\nCtrl+Shift+Z  Redo\nCtrl+D  Duplicate selected block\nDelete  Delete selected block (canvas focus)\nEscape  Cancel connection\nF5  Preview\nF6  Build\nF7  Build and run\nCtrl+Shift+E  Export source\nF1  Help",
    ),
    ("Оболочка", "Shell"),
    ("Приложение", "Application"),
    ("Виджет", "Widget"),
    ("Расширение", "Extension"),
    ("При открытии", "On open"),
    ("Кнопка", "Button"),
    ("Текст", "Text"),
    ("Состояние", "State"),
    ("Если равно", "Equals"),
    ("Часы", "Clock"),
    ("Сеть", "Network"),
    ("Переключатель", "Switch"),
    ("Уведомление", "Notification"),
    ("Поле ввода", "Text input"),
    ("Старт", "Start"),
    ("Нажать", "Click"),
    ("Привет!", "Hello!"),
    ("Готово", "Ready"),
    ("Да", "Yes"),
    ("Нет", "No"),
    ("Включить", "Enable"),
    ("Сообщение", "Message"),
    ("Введите текст", "Enter text"),
    ("Python-обработка", "Python processing"),
    ("Rust-обработка", "Rust processing"),
    ("Главная", "Main"),
    ("Рабочий стол", "Desktop"),
    ("Подключение", "Connection"),
    ("Начать", "Start"),
    ("Добро пожаловать!", "Welcome!"),
    ("Нажмите «Начать»", "Click “Start”"),
    ("Время", "Time"),
    ("Статус сети", "Network status"),
    ("Аврора", "Aurora"),
    ("Приветствие", "Welcome"),
    ("Монитор сети", "Network monitor"),
    ("Без названия", "Untitled"),
    ("Пустая схема", "Empty graph"),
    ("Ввод текста", "Text input"),
    ("Настройка переключателем", "Switch control"),
    ("Часы и сеть", "Clock and network"),
    ("Обработка Python", "Python processing"),
    ("Обработка Rust", "Rust processing"),
    ("Начните с чистого холста.", "Start with an empty canvas."),
    (
        "Кнопка передаёт сообщение через состояние в надпись.",
        "A button sends a message through a State block to a Text block.",
    ),
    (
        "Введите строку и нажмите Enter, чтобы отобразить её ниже.",
        "Enter text and press Enter to display it below.",
    ),
    (
        "Включение переключателя передаёт «Да» через условие.",
        "Turning on the switch sends “Yes” through an Equals block.",
    ),
    (
        "Сервисы обновляют две надписи с временем и статусом сети.",
        "Services update two labels with the time and network status.",
    ),
    (
        "Ввод текста → Python → результат. Пример переводит строку в верхний регистр.",
        "Text input → Python → result. This example converts text to uppercase.",
    ),
    (
        "Ввод текста → Rust → результат. Для выполнения нужен rustc.",
        "Text input → Rust → result. Requires rustc to run.",
    ),
    (
        "Передаёт значение один раз при открытии окна.",
        "Sends its value once when the window opens.",
    ),
    (
        "При нажатии передаёт надпись кнопки.",
        "Sends the button label when clicked.",
    ),
    (
        "Показывает начальную надпись или последнее полученное значение.",
        "Displays its initial text or the most recently received value.",
    ),
    (
        "При получении сигнала отправляет своё значение.",
        "Sends its own value when it receives a signal.",
    ),
    (
        "Пропускает только точное совпадение с указанным значением.",
        "Passes through only values that exactly match the specified value.",
    ),
    (
        "Передаёт местное время при изменении показаний.",
        "Sends the local time whenever the displayed value changes.",
    ),
    (
        "Отправляет «В сети» или «Нет сети» при запуске и изменении доступности сети.",
        "Sends “Online” or “Offline” on startup and when network availability changes.",
    ),
    (
        "Передаёт «Да» при включении и «Нет» при выключении.",
        "Sends “Yes” when switched on and “No” when switched off.",
    ),
    (
        "В сборке отправляет системное уведомление. В просмотре показывает сообщение в окне.",
        "Sends a system notification in the built app. In preview, displays the message in the window.",
    ),
    (
        "При нажатии Enter передаёт введённый текст по исходящим связям.",
        "Sends the entered text through outgoing connections when Enter is pressed.",
    ),
    (
        "Исполняет Python-код. Получает текст через stdin, отправляет stdout.",
        "Runs Python code. Receives text through stdin and sends stdout.",
    ),
    (
        "Компилирует и исполняет Rust-код. Получает stdin, отправляет stdout.",
        "Compiles and runs Rust code. Receives stdin and sends stdout.",
    ),
    ("История пуста", "History is empty"),
    ("Изменение повторено", "Change redone"),
    ("Изменение отменено", "Change undone"),
    (
        "Блок добавлен • Для связи нажмите правый контакт блока",
        "Block added • Click its right port to create a connection",
    ),
    ("Проект", "Project"),
    ("Название", "Name"),
    ("Название схемы", "Graph name"),
    ("Удалить схему", "Delete graph"),
    ("Удалить текущую схему", "Delete the current graph"),
    (
        "Выберите блок на холсте для настройки. Нажмите на свободное место, чтобы вернуться к проекту.",
        "Select a block on the canvas to edit it. Click an empty area to return to project settings.",
    ),
    ("Часы и минуты", "Hours and minutes"),
    ("С секундами", "With seconds"),
    ("Дата", "Date"),
    ("Сравнить с", "Compare with"),
    ("Значение", "Value"),
    ("Редактировать код", "Edit code"),
    ("Исходный код и пробный запуск", "Source code and test run"),
    ("Группа перемещения", "Movement group"),
    ("В окне приложения", "In the app window"),
    ("Слева", "Left"),
    ("Сверху", "Top"),
    ("Мин. ширина", "Min. width"),
    ("Мин. высота", "Min. height"),
    ("Выделить элемент", "Emphasize element"),
    ("Оформление…", "Appearance…"),
    ("Цвета, шрифт и изображение", "Colors, font and image"),
    ("На схеме", "On the graph"),
    ("СВЯЗИ", "CONNECTIONS"),
    ("Разорвать связь", "Remove connection"),
    ("Удалить блок", "Delete block"),
    ("Удалить со связями", "Delete the block and its connections"),
    (
        "Выберите блок в библиотеке слева",
        "Choose a block from the library on the left",
    ),
    ("Связь добавлена", "Connection added"),
    (
        "Выберите блок-получатель • Щелчок по фону отменяет связь",
        "Choose a destination block • Click the background to cancel",
    ),
    ("Положение обновлено", "Position updated"),
    ("Проект открыт", "Project opened"),
    (
        "Закрыть проект без сохранения?",
        "Close the project without saving?",
    ),
    (
        "Несохранённые изменения будут потеряны.",
        "Unsaved changes will be lost.",
    ),
    ("Отмена", "Cancel"),
    ("Закрыть без сохранения", "Close without saving"),
    ("Новый проект", "New project"),
    ("Что создадим?", "What would you like to create?"),
    ("Начать с шаблона", "Start with a template"),
    (
        "Аврора • Рабочий стол с часами и статусом сети",
        "Aurora • Desktop with a clock and network status",
    ),
    (
        "Приветствие • Кнопка меняет текст через состояние",
        "Welcome • A button changes text through a State block",
    ),
    (
        "Часы • Текущее время с секундами",
        "Clock • Current time with seconds",
    ),
    (
        "Монитор сети • Системные уведомления",
        "Network monitor • System notifications",
    ),
    ("Создать", "Create"),
    ("Создать проект", "Create project"),
    ("Сохранить проект", "Save project"),
    ("Открыть проект", "Open project"),
    ("Сохранить", "Save"),
    ("Открыть", "Open"),
    ("Выберите локальный файл", "Choose a local file"),
    ("Сохранено • {}", "Saved • {}"),
    (
        "Дождитесь завершения сборки",
        "Wait for the build to finish",
    ),
    ("Экспорт • {}", "Exported • {}"),
    (
        "Сборка Cargo… Первая сборка может занять несколько минут",
        "Building with Cargo… The first build may take several minutes",
    ),
    ("Сбой сборки", "Build failed unexpectedly"),
    (
        "Код получает сигнал через stdin. Вывод stdout передаётся дальше по связям. Выполняется с правами вашего пользователя. Python требует python3, Rust — rustc и стандартную библиотеку.",
        "Code receives a signal through stdin. Its stdout continues through outgoing connections. Code runs with your user permissions. Python requires python3; Rust requires rustc and the standard library.",
    ),
    ("Входной текст для проверки", "Test input"),
    ("Проверить код", "Test code"),
    (
        "Максимальный размер кода — 256 КБ",
        "Maximum code size is 256 KB",
    ),
    ("Выполнение…", "Running…"),
    ("Сбой исполнителя", "Code runner failed unexpectedly"),
    ("Применить", "Apply"),
    ("Сохранить код", "Save code"),
    ("Добавить схему", "Add graph"),
    ("Название схемы — необязательно", "Graph name — optional"),
    ("Добавить", "Add"),
    ("Добавить выбранную схему", "Add the selected graph"),
    ("Макет интерфейса", "Interface layout"),
    ("Перетащите элементы окна", "Drag elements to position them"),
    ("Сохранить расположение", "Save layout"),
    ("Справочник Forma", "Forma guide"),
    (
        "Готово  •  Нажмите на правый контакт блока, затем на получателя",
        "Ready • Click a block’s right port, then its destination",
    ),
    ("Сохранить как", "Save as"),
    ("Отменить", "Undo"),
    ("Повторить", "Redo"),
    ("Экспорт Rust / GTK4", "Export Rust / GTK4"),
    ("Макет", "Layout"),
    (
        "Разместить элементы текущей схемы",
        "Arrange elements in the current graph",
    ),
    ("Собрать", "Build"),
    ("Просмотр", "Preview"),
    ("Предпросмотр", "Preview"),
    ("Запуск", "Run"),
    ("Собрать и запустить", "Build and run"),
    ("Справочник", "Guide"),
    ("СХЕМЫ", "GRAPHS"),
    ("ИНТЕРФЕЙС", "INTERFACE"),
    ("ЛОГИКА", "LOGIC"),
    ("СЕРВИСЫ", "SERVICES"),
    ("Редактор схем", "Graph editor"),
    ("Сетка и привязка", "Grid and snapping"),
    ("Уменьшить", "Zoom out"),
    ("Увеличить", "Zoom in"),
    ("Сбросить вид", "Reset view"),
    ("ИНСПЕКТОР", "INSPECTOR"),
    ("Оформление элемента", "Element appearance"),
    ("Обычная кнопка", "Standard button"),
    ("Плоская кнопка", "Flat button"),
    ("Кнопка-капсула", "Pill button"),
    ("Деструктивная кнопка", "Destructive button"),
    ("Фон", "Background"),
    ("Рамка", "Border"),
    ("Тема", "Theme"),
    ("Вернуть цвет темы", "Restore the theme color"),
    ("Скругление", "Corner radius"),
    ("Толщина рамки", "Border width"),
    ("Размер шрифта", "Font size"),
    ("Жирный текст", "Bold text"),
    ("Переносить текст", "Wrap text"),
    ("По левому краю", "Align left"),
    ("По центру", "Center"),
    ("По правому краю", "Align right"),
    ("Ширина области", "Content width"),
    ("Высота области", "Content height"),
    (
        "0 — естественный размер. Высота задаёт минимум, длинный текст увеличивает область при переносе.",
        "0 uses the natural size. Height is a minimum; wrapped text may increase it.",
    ),
    ("Выбрать изображение…", "Choose image…"),
    ("Изображение кнопки", "Button image"),
    ("Выберите локальное изображение", "Choose a local image"),
    (
        "Максимальный размер изображения — 5 МБ",
        "Maximum image size is 5 MB",
    ),
    ("Убрать изображение", "Remove image"),
    ("Размер изображения", "Image size"),
    ("Только изображение", "Image only"),
    (
        "Соедините источник с текстом, состоянием, условием, кодом или уведомлением",
        "Connect the source to a Text, State, Equals, Code or Notification block",
    ),
    (
        "Циклическая связь заблокирована",
        "This connection would create a cycle",
    ),
    ("Связь уже существует", "This connection already exists"),
    (
        "Неизвестная версия или тип проекта",
        "Unknown project version or type",
    ),
    ("Некорректный блок", "Invalid block"),
    (
        "Некорректные настройки оформления или размер кода",
        "Invalid appearance settings or code size",
    ),
    ("Вывод кода превысил 1 МБ", "Code output exceeded 1 MB"),
    (
        "Превышено время выполнения кода",
        "Code execution timed out",
    ),
    (
        "Очередь кода заполнена. Дождитесь обработки.",
        "The code queue is full. Wait for processing to finish.",
    ),
    ("Блок #{} • {}", "Block #{} • {}"),
    ("Ошибка формата времени", "Invalid time format"),
    ("В сети", "Online"),
    ("Нет сети", "Offline"),
    ("Расширение активно", "Extension is active"),
    ("Нет видимых элементов", "No visible elements"),
    ("Приложения", "Applications"),
    ("Поиск по названию", "Search by name"),
    ("Приложения не найдены", "No applications found"),
    ("Закрыть оболочку", "Close shell"),
    ("Компилятор Rust (rustc)", "Rust compiler (rustc)"),
    (
        "{} не найден в окружении Forma. Проверены PATH, $CARGO_HOME/bin и $HOME/.cargo/bin. Если инструмент работает в терминале, запустите Forma из этого терминала или добавьте каталог инструмента в PATH.",
        "{} was not found in Forma’s environment. Checked PATH, $CARGO_HOME/bin and $HOME/.cargo/bin. If it works in a terminal, start Forma from that terminal or add the tool’s directory to PATH.",
    ),
    (
        "Не удалось определить рабочий каталог Forma • {}",
        "Could not determine Forma’s working directory • {}",
    ),
    (
        "Не удалось настроить PATH для Rust • {}",
        "Could not configure PATH for Rust • {}",
    ),
    (
        "Не удалось создать временный файл • {}",
        "Could not create a temporary file • {}",
    ),
    ("Не удалось сохранить • {}", "Could not save • {}"),
    ("Ошибка экспорта • {}", "Export failed • {}"),
    (
        "Каталог проекта недоступен • {} • {}",
        "Project directory is unavailable • {} • {}",
    ),
    (
        "Путь проекта не является каталогом • {}",
        "Project path is not a directory • {}",
    ),
    (
        "В каталоге проекта нет Cargo.toml • {}",
        "Project directory does not contain Cargo.toml • {}",
    ),
    (
        "Не удалось запустить Cargo «{}» • {}",
        "Could not start Cargo “{}” • {}",
    ),
    (
        "Сборка не удалась. Проверьте Rust, GTK4 и Libadwaita. Журнал {}",
        "Build failed. Check Rust, GTK4 and Libadwaita. Log: {}",
    ),
    ("Запущено", "Started"),
    ("Собрано", "Built"),
    (
        "Не удалось запустить программу • {}",
        "Could not start the program • {}",
    ),
    (
        "Ошибка запуска • {}",
        "Could not launch the application • {}",
    ),
    ("Ошибка формата проекта • {}", "Invalid project format • {}"),
    ("Ошибка чтения • {}", "Could not read the file • {}"),
    ("Результат\n{}", "Result\n{}"),
    (
        "Код завершился с ошибкой {}\n{}",
        "Code exited with an error: {}\n{}",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interface_language_and_unknown_text() {
        assert_eq!(in_language("en", "Сохранить"), "Save");
        assert_eq!(in_language("ru", "Сохранить"), "Сохранить");
        assert_eq!(in_language("ru_RU.UTF-8", "Сохранить"), "Сохранить");
        assert_eq!(
            in_language("en", "Custom text: Привет"),
            "Custom text: Привет"
        );
    }
    #[test]
    fn formatting_preserves_user_values_and_missing_arguments() {
        assert_eq!(
            format_in_language("en", "Сохранено • {}", &["Проект {name} {}.json"]),
            "Saved • Проект {name} {}.json"
        );
        assert_eq!(
            format_in_language("ru", "Блок #{} • {}", &["2", "{}"]),
            "Блок #2 • {}"
        );
        assert_eq!(
            format_in_language("en", "Блок #{} • {}", &["2"]),
            "Block #2 • {}"
        );
    }
    #[test]
    fn translation_keys_are_unique_and_placeholders_match() {
        let mut seen = std::collections::HashSet::new();
        for (source, translated) in TRANSLATIONS {
            assert!(seen.insert(*source), "Duplicate translation: {source}");
            assert!(!translated.is_empty(), "Empty translation: {source}");
            assert_eq!(
                source.matches("{}").count(),
                translated.matches("{}").count(),
                "Placeholder mismatch: {source}"
            );
        }
    }
}
