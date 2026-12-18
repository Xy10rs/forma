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
    ("Добро пожаловать в Forma", "Welcome to Forma"),
    (
        "Создавайте приложения для Linux с помощью визуальных инструментов. Выберите язык интерфейса, затем познакомьтесь с рабочим пространством в коротком туре.",
        "Create Linux apps with visual tools. Choose your interface language, then take a short tour of your workspace.",
    ),
    (
        "Изменить язык и снова пройти тур можно в настройках. Текст существующих проектов сохраняет свой язык.",
        "You can change the language and start the tour again in Settings. Existing project text keeps its own language.",
    ),
    ("Пройти тур", "Start tour"),
    ("Пропустить тур", "Skip tour"),
    ("Тур по интерфейсу", "Guided tour"),
    (
        "Познакомьтесь с рабочим пространством ещё раз. Приветствие появляется автоматически только при первом запуске.",
        "Explore the workspace again. The automatic welcome appears only on the first launch.",
    ),
    (
        "Не удалось сохранить настройки первого запуска. Откройте настройки, чтобы пройти тур.",
        "First-launch settings could not be saved. Open Settings to start the tour.",
    ),
    (
        "Не удалось сохранить выбранный язык. Он будет действовать в этом сеансе.",
        "Your language choice could not be saved. It is active for this session.",
    ),
    ("Создайте свой экран", "Design your screen"),
    (
        "Это интерактивный макет вашего приложения. Добавляйте объекты с панели «Дизайн», выбирайте компоновку и размер области просмотра, затем размещайте элементы интерфейса. Тур только показывает рабочее пространство; ваш проект остаётся без изменений.",
        "This is the live layout of your app. Add objects from the Design toolbar, choose a layout and viewport, then arrange your interface. The tour only shows the workspace; your project stays unchanged.",
    ),
    ("Найдите любой объект", "Find every object"),
    (
        "Дерево объектов показывает текущий экран и его контейнеры. Выберите объект здесь или на макете. Выбор родителя и команды перемещения помогут упорядочить объекты, даже если они скрыты или до них трудно добраться.",
        "The object tree shows the current screen and its containers. Select an object here or on the canvas. Use the parent selector and move controls to organize it, even when it is hidden or hard to reach.",
    ),
    ("Настройте под себя", "Make it your own"),
    (
        "Инспектор показывает свойства выбранного объекта. Здесь можно изменить его текст, внешний вид, расположение, события и привязки данных. Если ничего не выбрано, отображаются настройки проекта.",
        "The inspector follows your selection. Edit an object's text, appearance, layout, events and data bindings here. With nothing selected, it shows the project settings.",
    ),
    ("Свяжите действия", "Connect what happens"),
    (
        "В разделе «Логика» соедините выходной контакт с входным, чтобы задать поведение приложения. Кнопки, условия и вычисления работают без Python. Команда «Проверить проект» поможет найти ошибки в связях перед предпросмотром.",
        "In Logic, connect an output port to an input port to describe what your app does. Buttons, conditions and calculations work without Python. Check project helps you find broken connections before previewing.",
    ),
    ("Добавьте приложению память", "Give your app a memory"),
    (
        "В разделе «Данные» хранятся именованные значения: текст, числа, логические значения и списки. Привяжите их к объектам или читайте и изменяйте через логику. Для каждого значения можно выбрать, действует ли оно только в текущем сеансе или сохраняется между запусками.",
        "Data holds named values such as text, numbers, switches and lists. Bind them to objects or read and update them through logic. Choose whether each value lasts for one session or is saved between runs.",
    ),
    ("Используйте готовые части повторно", "Reuse useful parts"),
    (
        "Сохраните объект или группу как компонент, затем вставляйте его копии на другие экраны. Компоненты позволяют повторно использовать части интерфейса и их внутреннее поведение, не создавая их каждый раз заново.",
        "Save an object or a group as a component, then insert copies into other screens. Components help you reuse interface pieces and their internal behavior without rebuilding them each time.",
    ),
    (
        "Храните изображения в проекте",
        "Keep images with the project",
    ),
    (
        "В разделе «Ресурсы» перечислены изображения, встроенные в проект. Добавляйте или заменяйте изображения в настройках внешнего вида объекта, затем просматривайте их здесь. Встроенные ресурсы передаются вместе с проектом.",
        "Resources lists images embedded in your project. Add or replace images in an object's appearance settings, then review them here. Embedded resources travel with the project when you share it.",
    ),
    (
        "Попробуйте, когда будете готовы",
        "Try it when you are ready",
    ),
    (
        "Предпросмотр открывает ваше приложение, чтобы проверить его поведение. Команды «Собрать» и «Запуск» создают исполняемый файл, если доступны инструменты сборки. Завершите тур и попробуйте предпросмотр сами. Повторить тур можно через «Настройки → Пройти тур».",
        "Preview opens your app so you can try its behavior. Build and Run create an executable when the build tools are available. Finish the tour, then try Preview yourself. You can replay this guide from Settings → Start tour.",
    ),
    (
        "Закрыть тур. Его можно снова запустить в настройках.",
        "Close the tour. You can start it again in Settings.",
    ),
    ("Назад", "Back"),
    ("Далее", "Next"),
    ("Завершить", "Finish"),
    ("{} из {}", "{} of {}"),
    (
        "Тур завершён. Повторить его можно через «Настройки → Пройти тур».",
        "Tour finished. You can replay it in Settings → Start tour.",
    ),
    (
        "Тур закрыт. Повторить его можно через «Настройки → Пройти тур».",
        "Tour closed. You can replay it in Settings → Start tour.",
    ),
    (
        "Тур закрыт, но не удалось сохранить его настройки.",
        "Tour closed, but its settings could not be saved.",
    ),
    (
        "Здесь начинается экран. Добавьте контейнер, затем разместите в нём элементы.",
        "Your screen starts here. Add a container, then place elements inside it.",
    ),
    (
        "Объект-получатель больше не существует.",
        "The target object no longer exists.",
    ),
    (
        "Экран-получатель больше не существует.",
        "The target screen no longer exists.",
    ),
    (
        "Объект-получатель недоступен.",
        "The target object is not available.",
    ),
    (
        "Для этого свойства нужно конечное число.",
        "This property expects a finite number.",
    ),
    (
        "Такого значения нет среди вариантов выпадающего списка.",
        "The value is not one of this dropdown's options.",
    ),
    (
        "Этот объект нельзя очистить.",
        "This object cannot be cleared.",
    ),
    ("Проект студии", "Studio project"),
    (
        "Готовое приложение с двумя экранами: вложенный интерфейс, сохранённые данные, визуальные действия, привязки свойств и повторно используемый компонент.",
        "A complete two-screen workspace: nested interface, saved data, visual actions, property bindings and a reusable component.",
    ),
    (
        "Готово · Выберите объект для настройки свойств, событий и привязок данных.",
        "Ready · Select an object to edit its properties, events and data bindings.",
    ),
    ("Экран", "Screen"),
    ("Выбрать экран", "Choose a screen"),
    ("Добавить экран", "Add screen"),
    (
        "Располагает дочерние объекты горизонтально. Их порядок не меняет связи графа.",
        "Arrange child objects horizontally. Child order is independent of the signal graph.",
    ),
    (
        "Располагает дочерние объекты в сетке с заданным числом столбцов.",
        "Arrange child objects in a responsive grid with the configured number of columns.",
    ),
    (
        "Объединяет связанные объекты в панель с заголовком. Дочерние объекты располагаются вертикально.",
        "Group related objects in a titled panel. Child objects use a vertical layout.",
    ),
    (
        "Показывает встроенное в проект изображение. Оно включается в экспорт приложения.",
        "Display an image embedded in the project. The image is carried into exported applications.",
    ),
    (
        "Выбор логического значения. Свяжите его с логической переменной или добавьте действие на изменение.",
        "Choose a Boolean value. Bind Value to a Boolean variable or add a Value changes action.",
    ),
    (
        "Ввод числа между минимумом и максимумом. Шаг задаёт приращение.",
        "Enter a number within Minimum and Maximum. Step controls the increment.",
    ),
    (
        "Ввод скрытого текста с подтверждением по Enter. Файлы проекта и переменные не зашифрованы.",
        "Enter concealed text and submit with Enter. Project files and variables are not encrypted.",
    ),
    (
        "Разделяет секции интерфейса горизонтальной линией.",
        "Separate sections of an interface with a horizontal line.",
    ),
    (
        "Показывает заголовок. Входящие сигналы и привязка текста изменяют его подпись.",
        "Display a prominent heading. Incoming signals or Text bindings update its caption.",
    ),
    (
        "Раскрывает или сворачивает вложенную секцию. Для управления свяжите значение с логической переменной.",
        "Show or hide a nested section. Bind Value to a Boolean variable to control expansion.",
    ),
    (
        "Показывает индикатор работы. Свяжите значение с логической переменной или передайте true либо false.",
        "Show an activity indicator. Bind Value to a Boolean variable or send true or false.",
    ),
    (
        "Открывает указанный адрес HTTP или HTTPS. Перед переходом также могут выполняться действия нажатия.",
        "Open the configured HTTP or HTTPS address. Click actions can also run before navigation.",
    ),
    (
        "Редактирование многострочного текста. Передаёт изменения при вводе; подтверждение — Ctrl+Enter.",
        "Edit multiple lines directly. Emit changes as you type, or submit with Ctrl+Enter.",
    ),
    ("Дизайн", "Design"),
    ("Логика", "Logic"),
    ("Данные", "Data"),
    ("Компоненты", "Components"),
    ("Ресурсы", "Resources"),
    ("Редактировать текущий экран", "Design the current screen"),
    ("Контейнеры", "Containers"),
    ("Колонка", "Column"),
    ("Строка", "Row"),
    ("Сетка", "Grid"),
    ("Панель", "Panel"),
    ("Изображение", "Image"),
    ("Флажок", "Checkbox"),
    ("Числовое поле", "Number input"),
    ("Поле пароля", "Password input"),
    ("Разделитель", "Separator"),
    ("Заголовок", "Heading"),
    ("Раскрывающаяся панель", "Expander"),
    ("Индикатор загрузки", "Spinner"),
    ("Кнопка-ссылка", "Link button"),
    ("Текстовая область", "Text area"),
    ("Принять", "Accept"),
    ("Количество", "Amount"),
    ("Пароль", "Password"),
    ("Подробнее", "More details"),
    ("Загрузка", "Loading"),
    ("Открыть сайт", "Open website"),
    ("Напишите здесь", "Write here"),
    ("Объекты", "Objects"),
    ("Имя объекта", "Object name"),
    ("Виден", "Visible"),
    ("Активен", "Enabled"),
    ("Интервал", "Spacing"),
    ("Внутренний отступ", "Padding"),
    ("Столбцы сетки", "Grid columns"),
    ("Занимать свободное место", "Expand to available space"),
    ("События и действия", "Events and actions"),
    (
        "Настроить поведение без написания кода",
        "Configure behavior without writing code",
    ),
    ("Привязки данных", "Data bindings"),
    (
        "Связать свойства с переменными приложения",
        "Connect properties to application variables",
    ),
    ("Сохранить как компонент", "Save as component"),
    (
        "Повторно использовать элемент с дочерними объектами",
        "Reuse this element and its children",
    ),
    ("Значение изменилось", "Value changes"),
    ("Подтверждение ввода", "Submit"),
    ("Открытие экрана", "Screen opens"),
    ("Значение события", "Event value"),
    ("Фиксированное значение", "Fixed value"),
    ("Значение объекта", "Object value"),
    ("Переменная приложения", "Application variable"),
    ("Изменить текст", "Set text"),
    ("Изменить значение", "Set value"),
    ("Изменить видимость", "Set visibility"),
    ("Изменить активность", "Set enabled"),
    ("Переключить видимость", "Toggle visibility"),
    ("Добавить запись в список", "Add record"),
    ("Очистить объект", "Clear object"),
    ("Открыть экран", "Open screen"),
    ("Показать уведомление", "Show notification"),
    ("Копировать текст", "Copy text"),
    ("Отправить сигнал", "Send signal"),
    (
        "Выберите поведение объекта. Действия выполняются по порядку и используют общие со схемой ограничения выполнения.",
        "Choose what happens when this object is used. Actions run in the order shown, and share the graph's execution limits.",
    ),
    (
        "Действий пока нет. Добавьте действие, чтобы связать объект с приложением.",
        "No actions yet. Add an action to connect this object to your application.",
    ),
    ("Получатель", "Target"),
    ("Изменить действие", "Edit action"),
    ("Выше", "Move up"),
    ("Ниже", "Move down"),
    ("Удалить действие", "Remove action"),
    ("Добавить действие", "Add action"),
    (
        "Выбрать событие и его действие",
        "Choose an event and its effect",
    ),
    ("Когда", "When"),
    ("Выполнить", "Do"),
    ("Источник значения", "Value from"),
    (
        "Использует значение, переданное событием.",
        "Uses the value carried by the event.",
    ),
    (
        "Для видимости и активности используйте true или false. Переключение, очистка и переход не требуют значения.",
        "For visibility and enabled state use true or false. Toggle, clear and navigation actions do not need a value.",
    ),
    (
        "Отменить редактирование действия",
        "Discard this action edit",
    ),
    ("Сохранить действие", "Save action"),
    ("Применить правило события", "Apply this event rule"),
    (
        "Достигнуто ограничение количества действий объекта.",
        "This object has reached its action limit.",
    ),
    (
        "Привязка синхронизирует свойство объекта с переменной. Двусторонняя привязка значения также сохраняет изменения пользователя в переменную.",
        "A binding keeps an object property synchronized with a variable. Two-way Value bindings also save user changes back to the variable.",
    ),
    ("Без привязки", "Not bound"),
    (
        "Двусторонняя: сохранять изменения пользователя",
        "Two-way: save user changes",
    ),
    (
        "Создайте переменные в разделе «Данные», затем вернитесь для привязки свойств.",
        "Create variables in the Data workspace, then return here to connect properties.",
    ),
    ("Отменить изменения привязок", "Discard binding edits"),
    ("Сохранить привязки", "Save bindings"),
    ("Применить привязки свойств", "Apply property bindings"),
    ("Данные приложения", "Application data"),
    ("Библиотека компонентов", "Component library"),
    ("Ресурсы проекта", "Project resources"),
    (
        "Определите данные приложения. Свяжите переменные со свойствами объектов или используйте их через события и блоки логики.",
        "Define the information your application remembers. Bind these variables to object properties or read and change them through events and logic blocks.",
    ),
    (
        "Переменных пока нет. Здесь можно хранить текст, числа, логические значения и списки.",
        "No variables yet. Text, numbers, switches and lists can all be stored here.",
    ),
    (
        "Выбрать объект, использующий переменную",
        "Select the object using this variable",
    ),
    ("Управление переменными", "Manage variables"),
    (
        "Изменить или удалить определения переменных",
        "Edit or remove variable definitions",
    ),
    (
        "Сохраните элемент с вложенными объектами, действиями и привязками. Вставляйте его копии в проект. Копии независимы: обновление библиотеки не меняет уже вставленные элементы.",
        "Save an element with its nested children, actions and bindings. Insert a fresh copy anywhere in this project. Copies are independent; updating the library does not alter existing copies.",
    ),
    (
        "Сохранить выбранное как компонент",
        "Save selected as component",
    ),
    (
        "Повторно использовать выбранный элемент и его дочерние объекты",
        "Reuse the selected element and its children",
    ),
    (
        "Выберите контейнер или элемент в разделе «Дизайн» и сохраните первый компонент.",
        "Select a container or an element in Design, then save your first component.",
    ),
    ("Объектов: {}", "{} objects"),
    ("Вставить", "Insert"),
    (
        "Вставить в текущий экран или выбранный контейнер",
        "Insert into the current screen or selected container",
    ),
    (
        "Компонент вставлен. Эту копию можно редактировать независимо.",
        "Component inserted. This copy can be edited independently.",
    ),
    ("Обновить из выбранного", "Update from selection"),
    (
        "Заменить образец в библиотеке выбранным элементом с дочерними объектами",
        "Replace the library snapshot with the selected subtree",
    ),
    ("Сначала выберите элемент.", "Select an element first."),
    (
        "Образец компонента обновлён. Вставленные копии сохранились.",
        "Component snapshot updated. Existing copies are unchanged.",
    ),
    (
        "Удалить компонент из библиотеки",
        "Remove component from library",
    ),
    (
        "Изображения хранятся в проекте и включаются в экспорт. Выберите объект, чтобы изменить изображение или оформление. Python и Rust доступны как дополнительные средства.",
        "Images are embedded in the project and travel with exported applications. Select an object to change its image or appearance. Python and Rust blocks are optional extensions.",
    ),
    ("Расширение Python", "Python extension"),
    ("Расширение Rust", "Rust extension"),
    ("Выбрать объект", "Select object"),
    ("Открыть свойства объекта", "Open the object's properties"),
    (
        "Изображений и расширений с кодом пока нет. Добавьте элемент «Изображение» или откройте «Оформление» в свойствах объекта.",
        "No embedded images or code extensions yet. Add an Image element or choose Appearance in an object's properties.",
    ),
    ("Встроенные изображения", "Embedded images"),
    ("Имя компонента", "Component name"),
    (
        "Сохраняет выбранный элемент с дочерними объектами как независимый образец для повторного использования.",
        "Saves the selected element and its children as an independent reusable snapshot.",
    ),
    ("Сохранить компонент", "Save component"),
    (
        "Добавить в библиотеку компонентов проекта",
        "Add to this project's component library",
    ),
    (
        "Компонент сохранён. Его можно вставить из раздела «Компоненты».",
        "Component saved. Insert it from the Components workspace.",
    ),
    ("Расположение на экране", "Screen layout"),
    ("Вертикально", "Vertical"),
    ("Горизонтально", "Horizontal"),
    ("Компьютер · 960 × 640", "Desktop · 960 × 640"),
    ("Планшет · 768 × 1024", "Tablet · 768 × 1024"),
    ("Телефон · 390 × 844", "Phone · 390 × 844"),
    (
        "Размер области макета; размер окон экспортированного приложения можно менять",
        "Design viewport; exported windows remain resizable",
    ),
    ("Добавить элемент", "Add element"),
    (
        "Добавьте элемент, чтобы начать оформление экрана.",
        "Add an element to start designing this screen.",
    ),
    ("Родительский контейнер", "Parent container"),
    ("Корень экрана", "Screen root"),
    ("Переместить раньше", "Move earlier"),
    ("Переместить позже", "Move later"),
    (
        "Удалить элемент и дочерние объекты",
        "Delete element and its children",
    ),
    (
        "Выберите элемент для изменения свойств. В свободном расположении можно перетаскивать корневые элементы.",
        "Select an element to edit its properties. Drag root elements in Free placement.",
    ),
    (
        "Выделение продублировано с внутренними связями и действиями.",
        "Selection duplicated with its internal behavior.",
    ),
    ("Адрес ссылки", "Link URL"),
    (
        "Объект не поддерживает выбранное событие.",
        "This object does not provide the selected event.",
    ),
    (
        "Текст действия превышает допустимый размер.",
        "An action exceeds the supported text size.",
    ),
    (
        "Выберите существующий объект-получатель действия.",
        "Choose an existing target object for this action.",
    ),
    (
        "Объект-получатель не поддерживает действие.",
        "The target object does not support this action.",
    ),
    (
        "Выберите существующий экран для действия.",
        "Choose an existing screen for this action.",
    ),
    (
        "Выберите существующую переменную приложения для действия.",
        "Choose an existing application variable for this action.",
    ),
    (
        "Для добавления записи нужна переменная-список с корректными записями.",
        "Add record needs a List variable containing valid records.",
    ),
    (
        "Выберите существующий объект-источник для действия.",
        "Choose an existing source object for this action.",
    ),
    (
        "Объект-источник не предоставляет доступного значения.",
        "The source object does not provide a readable value.",
    ),
    (
        "Выберите существующую переменную-источник для действия.",
        "Choose an existing source variable for this action.",
    ),
    (
        "Текст записи должен содержать от 1 до 4096 байт и не быть пустым.",
        "Record text must contain 1–4096 bytes and cannot be blank.",
    ),
    (
        "Объект не поддерживает выбранное свойство.",
        "This object does not support the selected property.",
    ),
    (
        "Выберите существующую переменную приложения для привязки.",
        "Choose an existing application variable for this binding.",
    ),
    (
        "Двусторонние привязки доступны только для значений элементов ввода.",
        "Two-way bindings are available only for input values.",
    ),
    (
        "Располагает дочерние объекты вертикально. Интервалы, отступы и растяжение настраиваются в свойствах объекта.",
        "Arrange child objects vertically. Set spacing, padding, and expansion in the object properties.",
    ),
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
    // Forma 1.1 workflow tools and built-in blocks.
    ("Преобразовать текст", "Transform text"),
    ("Форматировать текст", "Format text"),
    ("Арифметика", "Math"),
    ("Содержит", "Contains"),
    ("Счётчик", "Counter"),
    ("Задержка", "Delay"),
    ("Ползунок", "Slider"),
    ("Выпадающий список", "Dropdown"),
    ("Прогресс", "Progress"),
    ("Многострочный ввод", "Multiline input"),
    ("Поле JSON", "JSON field"),
    ("Список", "List"),
    ("Исправьте настройки проекта", "Fix project settings"),
    (
        "Проверьте настройки блоков и попробуйте снова.",
        "Review the block settings, then try again.",
    ),
    ("Найти блок…", "Find a block…"),
    (
        "Поиск блоков по названию или назначению",
        "Search blocks by name or purpose",
    ),
    ("Интерфейс", "Interface"),
    ("Текст и данные", "Text and data"),
    ("Логика и события", "Logic and events"),
    ("Система и код", "System and code"),
    ("Добавление схемы", "Add a workflow"),
    (
        "Начните с полезного инструмента",
        "Start with a useful tool",
    ),
    ("Что вы хотите создать?", "What would you like to build?"),
    (
        "Выберите рабочий пример, измените его блоки и проверьте результат. Каждая схема станет вкладкой приложения.",
        "Choose a working example, change its blocks, and preview the result. Each workflow becomes a tab in your application.",
    ),
    ("Поиск шаблонов…", "Search templates…"),
    ("Название (необязательно)", "Name (optional)"),
    ("Добавить новую схему", "Add workflow"),
    ("Открыть выбранный шаблон", "Open the selected template"),
    (
        "Достигнуто ограничение количества схем или блоков в проекте.",
        "The project has reached its graph or block limit.",
    ),
    ("Макет приложения", "Application layout"),
    ("Свободное размещение", "Free placement"),
    ("Вертикальный поток", "Vertical flow"),
    ("Горизонтальный поток", "Horizontal flow"),
    (
        "Потоковый макет подстраивается под окно. Вертикальный поток следует позициям сверху вниз, горизонтальный — слева направо. Изменяйте порядок в редакторе макета.",
        "Flow layouts adapt to the window. Vertical flow follows top-to-bottom positions; horizontal flow follows left-to-right positions. Use Layout to change the order.",
    ),
    ("Дублировать схему", "Duplicate workflow"),
    (
        "Скопировать эту схему вместе со связями",
        "Copy this graph and its connections",
    ),
    ("Поведение", "Behavior"),
    ("Операнд", "Operand"),
    ("Начало отсчёта", "Start value"),
    ("Приращение", "Increment"),
    ("Задержка (миллисекунды)", "Delay (milliseconds)"),
    ("Минимум", "Minimum"),
    ("Максимум", "Maximum"),
    ("Лимит элементов списка", "Maximum list items"),
    ("Шаг", "Step"),
    ("Начальное значение", "Initial value"),
    ("Варианты (по одному на строку)", "Options (one per line)"),
    (
        "Вставьте {value} в те места, где должен появиться входящий текст.",
        "Use {value} wherever the incoming text should appear.",
    ),
    (
        "Выберите, пропускать значения с указанным текстом или без него. Регистр учитывается.",
        "Choose whether to keep values that contain or do not contain the text above. Matching is case-sensitive.",
    ),
    (
        "Каждый сигнал увеличивает счётчик. Передайте reset, чтобы вернуть начальное значение.",
        "Each signal increments the counter. Send reset to return to the start value.",
    ),
    (
        "Задерживает сигналы, сохраняя отзывчивость интерфейса. Число ожидающих событий ограничено.",
        "Delays signals without freezing the interface. Pending events are limited.",
    ),
    (
        "Укажите JSON Pointer, например /user/name или /items/0. Пустое поле выбирает всё значение.",
        "Use a JSON Pointer such as /user/name or /items/0. Leave empty for the whole value.",
    ),
    (
        "Каждый сигнал добавляет элемент. Передайте clear для очистки списка. Элементы сохраняются в текущем сеансе.",
        "Each signal appends an item. Send clear to empty the list. Items last for this session.",
    ),
    ("Соединить с выбранным блоком", "Connect to selected block"),
    (
        "Создать связь без перетаскивания",
        "Create a connection without dragging",
    ),
    ("Поиск по проекту", "Find in project"),
    ("Поиск по проекту…", "Find in project…"),
    (
        "Найти схему, блок, значение, группу или код…",
        "Find a workflow, block, value, group, or code…",
    ),
    ("Найдено: {}", "{} matches"),
    ("Проверка проекта", "Project check"),
    ("Проверить проект", "Check project"),
    ("Проверить проект…", "Check project…"),
    ("Проверьте проект перед сборкой", "Check before you build"),
    ("Ошибок: {} · Предложений: {}", "{} errors · {} suggestions"),
    (
        "Можно открыть предпросмотр. Проблем со схемами не обнаружено.",
        "Ready to preview. No graph problems found.",
    ),
    ("Проверить снова", "Check again"),
    (
        "Обновить результаты после изменения проекта",
        "Refresh checks after editing",
    ),
    ("Структура схемы", "Workflow outline"),
    ("Структура схемы…", "Workflow outline…"),
    (" · нет пути от события", " · no event path"),
    ("входов: {} · выходов: {}", "{} in · {} out"),
    ("Расположить схему", "Arrange graph"),
    ("Вписать схему", "Fit graph"),
    (
        "Схема расположена. Позиции элементов приложения сохранены.",
        "Graph arranged. Application positions are unchanged.",
    ),
    ("(копия)", "(copy)"),
    (
        "Сначала выберите отдельный блок или блок группы.",
        "Select a block or a grouped block first.",
    ),
    (
        "Блок или группа скопированы вместе с внутренними связями.",
        "Copied the block or group with its internal connections.",
    ),
    (
        "Сначала скопируйте блок или группу.",
        "Copy a block or group first.",
    ),
    (
        "Блоки вставлены. Действие можно отменить.",
        "Blocks pasted. Undo is available.",
    ),
    ("Копировать блок или группу", "Copy block or group"),
    ("Вставить блоки", "Paste blocks"),
    ("Отладочный предпросмотр", "Debug preview"),
    ("Отладочный предпросмотр…", "Debug preview…"),
    ("Журнал сигналов", "Signal monitor"),
    (
        "Посмотрите, как работает приложение",
        "See how your application behaves",
    ),
    (
        "Попробуйте элементы предпросмотра. Журнал показывает входы и выходы блоков, отсеянные значения и ошибки этого снимка проекта.",
        "Interact with the preview. This log shows block inputs, outputs, filtered values, and errors for that snapshot.",
    ),
    ("Приостановить запись", "Pause log"),
    ("Ожидание событий…", "Waiting for events…"),
    ("Очистить", "Clear"),
    ("Очистить журнал сигналов", "Clear the signal log"),
    (
        "Событий: {} · показаны последние 500",
        "{} events · showing the latest 500",
    ),
    (
        "Создавайте и проверяйте полезные инструменты для Linux из связанных блоков.",
        "Build and test useful Linux tools with connected blocks.",
    ),
    ("Отправить", "Send"),
    ("Список очищен", "List cleared"),
    ("Блок", "Block"),
    ("Условие не совпало", "Condition did not match"),
    (
        "Очередь задержанных событий заполнена. Дождитесь их обработки.",
        "The delay queue is full. Wait for pending events.",
    ),
    (
        "Блок прогресса ожидает конечное число.",
        "Progress expects a finite number.",
    ),
    ("Ожидалось конечное число.", "Expected a finite number."),
    ("Неизвестная операция с текстом.", "Unknown text operation."),
    (
        "Результат форматирования слишком велик.",
        "Formatted value is too large.",
    ),
    (
        "Результат форматирования превышает предел в 1 МиБ.",
        "Formatted value exceeds the 1 MiB limit.",
    ),
    (
        "Деление на ноль недопустимо.",
        "Division by zero is not allowed.",
    ),
    (
        "Неизвестная арифметическая операция.",
        "Unknown math operation.",
    ),
    (
        "Результат вычисления выходит за допустимый числовой диапазон.",
        "The math result is outside the supported numeric range.",
    ),
    ("Неизвестная операция фильтра.", "Unknown filter operation."),
    (
        "Значение счётчика выходит за допустимый числовой диапазон.",
        "The counter is outside the supported numeric range.",
    ),
    ("Некорректный JSON: {}", "Invalid JSON: {}"),
    (
        "JSON Pointer {} не найден.",
        "JSON Pointer {} was not found.",
    ),
    (
        "Этот блок не преобразует значения.",
        "This block does not transform values.",
    ),
    (
        "Результат превышает предел сигнала в 1 МиБ.",
        "The result exceeds the 1 MiB signal limit.",
    ),
    (
        "Событие превышает предел обработки в 16 МиБ. Уменьшите размер значения или число ветвей.",
        "This event exceeds the 16 MiB processing limit. Reduce the value size or fan-out.",
    ),
    (
        "Числовые настройки блока должны быть конечными.",
        "Block numbers must be finite.",
    ),
    (
        "Название операции слишком длинное.",
        "The operation name is too long.",
    ),
    (
        "Задержка должна быть от 0 до 60000 миллисекунд.",
        "Delay must be between 0 and 60000 milliseconds.",
    ),
    (
        "Вместимость списка должна быть от 1 до 1000.",
        "List capacity must be between 1 and 1000.",
    ),
    (
        "Варианты выпадающего списка превышают допустимый размер.",
        "Dropdown options exceed the supported size.",
    ),
    (
        "Минимум должен быть меньше максимума; оба значения должны быть между -1e12 и 1e12.",
        "Minimum must be below Maximum, with both between -1e12 and 1e12.",
    ),
    (
        "Шаг должен быть больше нуля.",
        "Step must be greater than zero.",
    ),
    (
        "Выпадающему списку нужен хотя бы один вариант.",
        "A dropdown needs at least one option.",
    ),
    (
        "JSON Pointer должен быть пустым или начинаться с косой черты.",
        "A JSON Pointer must be empty or start with a slash.",
    ),
    ("Неизвестный режим макета.", "Unknown layout mode."),
    (
        "Некорректные настройки блока.",
        "Invalid block configuration.",
    ),
    (
        "Удаляет пробелы по краям, меняет регистр, обращает текст, считает символы или слова без кода.",
        "Trim, change case, reverse, count characters or count words without code.",
    ),
    (
        "Заменяет каждый маркер {value} в тексте входящим значением.",
        "Replace every {value} in the text with the incoming value.",
    ),
    (
        "Выполняет операцию над входящим числом. Некорректное число или деление на ноль останавливает эту ветвь.",
        "Apply an operation to an incoming number. Invalid numbers and division by zero stop this branch.",
    ),
    (
        "Пропускает значение, только если оно содержит указанный текст или не содержит его, в зависимости от операции.",
        "Pass a value only when it contains the text, or when it does not contain it.",
    ),
    (
        "Начинает с заданного начального значения и прибавляет шаг при каждом событии. Значение reset сбрасывает счётчик к началу отсчёта.",
        "Start at Minimum, add Step for each event, and emit the count. The value reset starts again at Minimum.",
    ),
    (
        "Передаёт каждое значение после заданной задержки. На схему допускается до 32 ожидающих задержанных событий.",
        "Forward each value after the configured delay. At most 32 delayed events may be pending per graph.",
    ),
    (
        "Выбирает число ползунком. Отправляет начальное значение и каждое изменение.",
        "Choose a number with a slider. Emits its initial value and every change.",
    ),
    (
        "Выбирает вариант из списка. Отправляет начальный выбор и каждое изменение.",
        "Choose an item from a list. Emits its initial selection and every change.",
    ),
    (
        "Показывает число на шкале прогресса между минимумом и максимумом.",
        "Show a numeric value as a progress bar between Minimum and Maximum.",
    ),
    (
        "Введите несколько строк и нажмите «Отправить», чтобы передать текст.",
        "Write several lines and press Send to emit the text.",
    ),
    (
        "Читает JSON Pointer, например /user/name или /items/0. Пустой указатель выбирает всё значение JSON.",
        "Read a JSON Pointer such as /user/name or /items/0. An empty pointer selects the whole JSON value.",
    ),
    ("Убрать пробелы", "trim"),
    ("Верхний регистр", "uppercase"),
    ("Нижний регистр", "lowercase"),
    ("Обратить строку", "reverse"),
    ("Число символов", "length"),
    ("Число слов", "words"),
    ("Прибавить", "add"),
    ("Вычесть", "subtract"),
    ("Умножить", "multiply"),
    ("Разделить", "divide"),
    ("Округлить", "round"),
    ("Модуль числа", "abs"),
    ("Содержит подстроку", "contains"),
    ("Не содержит подстроку", "not_contains"),
    (
        "Добавляет входящие значения в видимый список. Хранит заданное число последних элементов. Кнопка «Очистить» или сигнал clear очищает список.",
        "Append incoming values to a visible list. Send clear or press Clear to empty it. Keeps the most recent configured number of items.",
    ),
    (
        "Ctrl+N  Новый проект\nCtrl+O  Открыть проект\nCtrl+S  Сохранить\nCtrl+Shift+S  Сохранить как\nCtrl+Z  Отменить\nCtrl+Shift+Z  Повторить\nCtrl+D  Дублировать выбранный блок\nCtrl+C / Ctrl+X / Ctrl+V  Копировать / вырезать / вставить блок или группу (фокус на холсте)\nCtrl+F  Поиск по проекту\nCtrl+Shift+A  Расположить схему\nCtrl+0  Вписать схему\nF4  Проверить проект\nF8  Отладочный предпросмотр с журналом сигналов\nDelete  Удалить выбранный блок (фокус на холсте)\nEscape  Отменить создание связи\nF5  Предпросмотр\nF6  Собрать\nF7  Собрать и запустить\nCtrl+Shift+E  Экспорт исходников\nF1  Справка",
        "Ctrl+N  New project\nCtrl+O  Open project\nCtrl+S  Save\nCtrl+Shift+S  Save as\nCtrl+Z  Undo\nCtrl+Shift+Z  Redo\nCtrl+D  Duplicate selected block\nCtrl+C / Ctrl+X / Ctrl+V  Copy / cut / paste block or group (canvas focus)\nCtrl+F  Find in project\nCtrl+Shift+A  Arrange graph\nCtrl+0  Fit graph\nF4  Check project\nF8  Debug preview with signal log\nDelete  Delete selected block (canvas focus)\nEscape  Cancel connection\nF5  Preview\nF6  Build\nF7  Build and run\nCtrl+Shift+E  Export source\nF1  Help",
    ),
    (
        "Сигнал превышает предел в 1 МиБ.",
        "A signal exceeds the 1 MiB limit.",
    ),
    ("Результат: {value}", "Result: {value}"),
    ("привет", "hello"),
    ("Выберите вариант", "Choose an option"),
    ("Элементы", "Items"),
    ("Вариант 1", "Option 1"),
    ("Вариант 2", "Option 2"),
    ("Вариант 3", "Option 3"),
    // Application data and named connections (1.2).
    ("Чтение переменной", "Read variable"),
    ("Запись переменной", "Write variable"),
    ("Ветвление", "Branch"),
    ("Вычисление", "Calculate"),
    ("Список записей", "Record list"),
    ("Задачи", "Tasks"),
    ("Число", "Number"),
    ("Логическое значение", "Boolean"),
    ("Объект", "Object"),
    ("Переменные приложения", "Application variables"),
    ("Переменные", "Variables"),
    ("Переменная", "Variable"),
    ("Редактировать", "Edit"),
    ("Редактировать переменную", "Edit this variable"),
    (
        "Удалить определение переменной",
        "Remove variable definition",
    ),
    (
        "Эта переменная используется блоком. Измените его привязку перед удалением определения.",
        "This variable is used by a block. Change its binding before removing the definition.",
    ),
    ("Добавить переменную", "Add variable"),
    (
        "Создать переменную приложения с заданным типом",
        "Create a typed application variable",
    ),
    ("Тип значения", "Value type"),
    (
        "Сохранять между запусками приложения",
        "Save between application runs",
    ),
    (
        "Отменить изменения переменной",
        "Discard this variable edit",
    ),
    ("Сохранить переменную", "Save variable"),
    (
        "Применить определение переменной",
        "Apply the variable definition",
    ),
    ("Переменная сохранена", "Variable saved"),
    (
        "Неизвестная операция ветвления.",
        "Unknown branch operation.",
    ),
    (
        "Перед запуском вычисления нужны числа на входах A и B.",
        "Calculate needs numbers at A and B before Run.",
    ),
    (
        "Неизвестная операция вычисления.",
        "Unknown calculation operation.",
    ),
    (
        "В схеме есть некорректные или циклические связи.",
        "The graph contains invalid or cyclic connections.",
    ),
    (
        "Определить данные и выбрать, что сохраняется",
        "Define data and choose what is saved",
    ),
    ("Добавить запись", "Add a record"),
    ("Все записи", "All records"),
    ("Активные записи", "Active records"),
    ("Выполненные записи", "Completed records"),
    ("Фильтр записей", "Filter records"),
    (
        "Активных: {} · выполненных: {} · всего: {}",
        "{} active · {} completed · {} total",
    ),
    (
        "Отметить запись как выполненную",
        "Mark record as completed",
    ),
    (
        "Измените запись, затем нажмите Enter или кнопку сохранения",
        "Edit record, then press Enter or Save",
    ),
    ("Сохранить запись", "Save record"),
    ("Удалить запись", "Delete record"),
    (
        "Записей пока нет. Добавьте первую выше.",
        "No records yet. Add one above.",
    ),
    (
        "Нет записей, соответствующих фильтру.",
        "No records match this filter.",
    ),
    (
        "Сохранённые записи появятся при запуске приложения.",
        "Saved records appear when the application runs.",
    ),
    (
        "Идентификатор данных приложения должен содержать 1–96 латинских букв, цифр, дефисов или подчёркиваний.",
        "Application data ID must contain 1–96 ASCII letters, digits, hyphens or underscores.",
    ),
    (
        "Данные приложения превышают предел в 1 МиБ.",
        "Application data exceeds the 1 MiB limit.",
    ),
    (
        "Не удалось преобразовать данные приложения: {}",
        "Cannot encode application data: {}",
    ),
    (
        "В проекте может быть не более 256 переменных.",
        "A project supports at most 256 variables.",
    ),
    (
        "Некорректное имя переменной: {}. Начните с латинской буквы или подчёркивания, затем используйте латинские буквы, цифры и подчёркивания. Максимум — 64 символа.",
        "Invalid variable name: {}. Use a letter or underscore followed by letters, digits or underscores, up to 64 characters.",
    ),
    (
        "Переменная {} определена несколько раз.",
        "Variable {} is defined more than once.",
    ),
    (
        "Начальное значение {} должно иметь тип {}.",
        "Initial value for {} must have type {}.",
    ),
    (
        "Некорректное значение заданного типа: {}",
        "Invalid typed value: {}",
    ),
    (
        "Ожидается значение типа {}.",
        "Expected a value of type {}.",
    ),
    (
        "Текст записи не должен быть пустым.",
        "A record needs nonempty text.",
    ),
    (
        "Текст записи превышает предел в 4096 байт.",
        "Record text exceeds the 4096-byte limit.",
    ),
    (
        "Список может содержать не более 1000 записей.",
        "A record list supports at most 1000 records.",
    ),
    (
        "У записи некорректный идентификатор.",
        "A record has an invalid identifier.",
    ),
    (
        "В списке есть записи с одинаковыми идентификаторами.",
        "A record list contains duplicate identifiers.",
    ),
    (
        "Для списка записей нужна переменная типа «Список».",
        "A record list requires a List variable.",
    ),
    ("Некорректный список записей: {}", "Invalid record list: {}"),
    (
        "Не удалось преобразовать список записей: {}",
        "Cannot encode record list: {}",
    ),
    (
        "Неподдерживаемый формат данных приложения. Существующие данные сохранены без изменений.",
        "Unsupported application data format. Existing data was left unchanged.",
    ),
    (
        "В файле данных приложения есть некорректные имена переменных или превышено их количество.",
        "The application data file has invalid variable names or too many variables.",
    ),
    (
        "Не удалось найти данные приложения: переменная HOME не задана.",
        "Cannot locate application data: HOME is not set.",
    ),
    (
        "Путь к папке данных приложения должен быть абсолютным и не содержать переходов к родительской папке.",
        "The application data directory must be an absolute path without parent traversal.",
    ),
    (
        "У пути к данным приложения нет родительской папки.",
        "Application data path has no parent directory.",
    ),
    (
        "Путь к данным приложения не является обычной папкой: {}",
        "Application data directory is not a real directory: {}",
    ),
    (
        "Данные приложения находятся не в обычном файле: {}",
        "Application data is not a regular file: {}",
    ),
    (
        "Данные приложения изменились во время открытия. Откройте приложение заново.",
        "Application data changed while it was being opened. Reopen the application.",
    ),
    (
        "Данные изменились в другом экземпляре приложения. Откройте приложение заново перед следующим сохранением.",
        "Application data changed in another instance. Reopen the application before saving again.",
    ),
    (
        "Блокировка данных приложения находится не в обычном файле: {}",
        "Application data lock is not a regular file: {}",
    ),
    (
        "Другой экземпляр приложения сохраняет данные. Повторите действие после завершения сохранения.",
        "Application data is being saved by another instance. Try again after that save finishes.",
    ),
    (
        "Блокировка данных изменилась во время открытия. Повторите действие.",
        "Application data lock changed while it was being opened. Try again.",
    ),
    (
        "Не удалось загрузить данные приложения: {}. Существующие данные сохранены без изменений.",
        "Cannot load application data: {}. Existing data was left unchanged.",
    ),
    (
        "Сохранённое значение {} имеет другой тип. Существующие данные сохранены без изменений.",
        "Stored value for {} has a different type. Existing data was left unchanged.",
    ),
    ("Неизвестная переменная: {}", "Unknown variable: {}"),
    (
        "Переменная {} требует тип {}.",
        "Variable {} requires type {}.",
    ),
    (
        "Цепочка событий превысила предел обновлений. Проверьте обратные связи через переменные.",
        "This event chain exceeds its update limit. Check variable feedback connections.",
    ),
    (
        "Очередь событий приложения заполнена. Дождитесь обработки ожидающих событий.",
        "The application event queue is full. Wait for pending events.",
    ),
    (
        "Этот сеанс приложения закрыт.",
        "This application session is closed.",
    ),
    (
        "Список записей достиг заданного предела.",
        "This record list has reached its configured capacity.",
    ),
    (
        "Выбранная переменная не существует.",
        "The selected variable does not exist.",
    ),
    (
        "Выбранная запись больше не существует.",
        "The selected record no longer exists.",
    ),
    (
        "Не удалось загрузить данные приложения. Изменение данных отключено: {}",
        "Application data could not be loaded. Data changes are disabled: {}",
    ),
    (
        "Данные предпросмотра сохраняются отдельно от данных экспортированного приложения.",
        "Preview data is saved separately from exported application data.",
    ),
    ("Выберите переменную", "Select a variable"),
    ("Выход", "Output"),
    ("Получатель и вход", "Destination and input"),
    (
        "Не удалось проверить папку данных приложения",
        "Cannot inspect application data directory",
    ),
    (
        "Не удалось создать папку данных приложения",
        "Cannot create application data directory",
    ),
    (
        "Не удалось проверить данные приложения",
        "Cannot inspect application data",
    ),
    (
        "Не удалось прочитать данные приложения",
        "Cannot read application data",
    ),
    (
        "Не удалось проверить блокировку данных приложения",
        "Cannot inspect application data lock",
    ),
    (
        "Не удалось открыть блокировку данных приложения",
        "Cannot open application data lock",
    ),
    (
        "Не удалось заблокировать данные приложения",
        "Cannot lock application data",
    ),
    (
        "Не удалось создать временный файл данных приложения",
        "Cannot create application data temporary file",
    ),
    (
        "Не удалось записать данные приложения",
        "Cannot write application data",
    ),
    (
        "Не удалось заменить данные приложения",
        "Cannot replace application data",
    ),
    (
        "Переменные доступны всем схемам приложения. Выберите значения, которые сохраняются после перезапуска.",
        "Variables are shared by the application's workflows. Choose which values survive a restart.",
    ),
    (
        "Данные предпросмотра и экспортированного приложения хранятся отдельно. Сохранение проекта Forma записывает определения переменных; рабочие записи сохраняются отдельно.",
        "Preview data and exported application data are stored separately. Saving a Forma project saves definitions, not runtime records.",
    ),
    (
        "Переменных пока нет. Добавьте переменную и выберите её в блоке чтения, записи или списка записей.",
        "No variables yet. Add one, then select it in a Read variable, Write variable, or Record list block.",
    ),
    ("Сохраняется между запусками", "Saved between runs"),
    ("Только текущий сеанс", "Session only"),
    (
        "При удалении определения его сохранённые данные остаются. Начальные значения используются, когда сохранённого значения ещё нет.",
        "Removing a definition keeps its saved application data. Initial values apply when no saved value exists.",
    ),
    ("Редактировать переменную приложения", "Edit variable"),
    (
        "Используйте латинские буквы, цифры и подчёркивания. Постоянные имена позволяют найти сохранённые значения после обновления.",
        "Use letters, numbers and underscores. Names stay stable so saved values can be found after an update.",
    ),
    (
        "Текст вводится напрямую. Списки и объекты задаются в JSON. Для списка записей начните с пустого массива: [].",
        "Text is entered directly. Lists and objects use JSON. A Record list starts with an empty list: [].",
    ),
    ("Равно", "equals"),
    ("Не равно", "not_equals"),
    ("Больше", "greater"),
    ("Меньше", "less"),
    ("Пустое значение", "is_empty"),
    ("Непустое значение", "is_not_empty"),
    ("Число для сравнения", "Numeric comparison"),
    (
        "Выберите переменную типа «Список» с начальным значением []. Записи можно изменять, отмечать, фильтровать и удалять. Настройка переменной определяет, сохраняются ли они.",
        "Choose a List variable with an empty initial list []. Entries can be edited, completed, filtered and removed. The variable controls whether they are saved.",
    ),
    (
        "Передаёт текущее значение при открытии окна, изменении переменной и получении сигнала.",
        "Emits the current value when the window opens, when the variable changes, and when a signal reaches this block.",
    ),
    (
        "Преобразует вход в тип переменной и сохраняет его. Принятое значение идёт на обычный выход, ошибки — на выход «Ошибка».",
        "Converts input to the variable type and saves it. The output emits the accepted value; failures use the Error output.",
    ),
    (
        "Подходящие значения идут на выход «Да», остальные — на «Нет». Текст сравнивается со значением выше, числа — с полем «Число для сравнения».",
        "Matching values follow Yes; other values follow No. Text comparisons use the value above, numeric comparisons use Numeric comparison.",
    ),
    (
        "Подключите числа ко входам A и B, а кнопку — ко входу запуска. A и B запоминают последние значения; событие запуска выполняет вычисление.",
        "Connect numbers to A and B, then a button to Run. A and B remember their latest values; Run performs the calculation.",
    ),
    (
        "Имя переменной слишком длинное.",
        "The variable name is too long.",
    ),
    (
        "Выберите существующую переменную приложения для этого блока.",
        "Choose an existing application variable for this block.",
    ),
    (
        "Списку записей нужна переменная типа «Список».",
        "A record list needs a List variable.",
    ),
    (
        "Начальным значением переменной списка должны быть корректные записи или пустой массив.",
        "The List variable must start with valid records or an empty array.",
    ),
    (
        "Передаёт переменную приложения при запуске, её изменении и получении события.",
        "Emit an application variable at startup, when it changes, or when this block receives an event.",
    ),
    (
        "Проверяет и сохраняет входящее значение в выбранной переменной приложения, затем передаёт сохранённое значение.",
        "Validate and store an incoming value in the selected application variable, then emit the stored value.",
    ),
    (
        "Направляет исходное значение на выход «Да» или «Нет» по выбранному условию. Некорректное число идёт на выход «Ошибка».",
        "Send the original value through Yes or No according to the selected condition. Invalid numeric input uses Error.",
    ),
    (
        "Запоминает числа на входах A и B. Событие запуска вычисляет результат; отсутствие значений и ошибки вычисления идут на выход «Ошибка».",
        "Store numbers received at A and B. An event at Run calculates the result; Error receives missing values or failed calculations.",
    ),
    (
        "Позволяет добавлять, изменять, отмечать, фильтровать и удалять записи в переменной списка. Входящий текст добавляет запись; изменения передают весь список в JSON.",
        "Add, edit, complete, filter, and remove records stored in a List variable. Incoming text adds a record; changes emit the complete list as JSON.",
    ),
    (
        "Выберите A, B или запуск в качестве входа блока вычисления.",
        "Choose A, B, or Run for a Calculate input.",
    ),
    (
        "Сохраните проект, чтобы после перезапуска Forma сохранить доступ к записям предпросмотра.",
        "Save this project to keep access to its preview records after restarting Forma.",
    ),
    (
        "Не удалось загрузить сохранённые записи переменной {}. Изменение данных отключено: {}",
        "Saved records for variable {} could not be loaded. Data changes are disabled: {}",
    ),
    (
        "Выбран выход «{}». Выберите входной контакт; щелчок по фону отменяет связь.",
        "Output {} selected. Choose an input port; click the background to cancel.",
    ),
    (
        "Выберите выходной контакт, затем входной.",
        "Choose an output port, then an input port.",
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
