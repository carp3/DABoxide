# Navigation
nav-radio = Радіо
nav-stations = Станції
nav-signal = Сигнал
nav-settings = Налаштування

# Player
recent-stations = Нещодавні
your-stations = Ваші станції
your-stations-empty = Торкніться серця біля станції, щоб зберегти її тут.
play = Відтворити
stop = Зупинити
previous-station = Попередня станція
next-station = Наступна станція
favourite-add = Додати до ваших станцій
favourite-remove = Вилучити з ваших станцій
volume = Гучність
mute = Вимкнути звук
unmute = Увімкнути звук
channel = Канал
frequency = Частота
bitrate = Бітрейт
format = Формат
connecting = З’єднання…
no-signal = Немає сигналу
in-browser = Відтворюється у веббраузері
in-browser-text = Натисніть «Відтворити», щоб слухати тут.
no-station = Виберіть станцію, щоб слухати
station-artwork = Зображення від { $station }
picture-choose = Вибрати зображення…
picture-remove = Вилучити зображення

# Finding stations
scan-start = Знайти станції
scan-again = Шукати знову
scan-cancel = Скасувати
scan-channel = Пошук на каналі { $channel }…
scan-found = { $count ->
    [one] Знайдено { $count } станцію
    [few] Знайдено { $count } станції
    [many] Знайдено { $count } станцій
   *[other] Знайдено { $count } станції
}
station-count = { $count ->
    [one] { $count } станція
    [few] { $count } станції
    [many] { $count } станцій
   *[other] { $count } станції
}
search-stations = Пошук станцій
search-empty = Жодна станція не відповідає запиту.
welcome-title = Вітаємо в DABoxide
welcome-text = Під’єднайте USB-приймач RTL-SDR з антеною, і DABoxide знайде станції поблизу. Це триватиме хвилину або дві.

# Reception
signal-good = Добрий прийом
signal-good-text = Усе надходить чітко.
signal-fair = Задовільний прийом
signal-fair-text = Можливі короткі перерви. Може допомогти, якщо трохи пересунути антену.
signal-poor = Поганий прийом
signal-poor-text = Поставте антену вертикально біля вікна, подалі від комп’ютера та іншої електроніки.
signal-none = Немає прийому
signal-idle-text = Увімкніть станцію, щоб побачити, як добре вона приймається. Потім пересувайте антену й стежте за індикатором.
signal-snr = Відношення сигнал/шум
signal-intact = Звук, прийнятий без помилок
signal-level = Вхідний рівень
signal-gain = Підсилення тюнера
signal-offset = Відхилення частоти
signal-tuner = Тюнер
signal-multiplex = Мультиплекс
signal-protection = Захист від помилок

# Receiver
receiver = Приймач
receiver-connected = RTL-SDR під’єднано
receiver-disconnected = Приймач не під’єднано

# Settings
automatic = Автоматично
settings-general = Загальні
language = Мова
appearance = Вигляд
appearance-light = Світлий
appearance-dark = Темний
keep-playing = Продовжувати відтворення, коли вікно закрито
online-logos = Шукати відсутні логотипи станцій в інтернеті
online-logos-text = Використовує RadioDNS, власний каталог мовників. Усе інше працює без інтернету.
receiver-network = Мережевий приймач
receiver-address = Адреса
receiver-address-hint = Адреса сервера rtl_tcp, наприклад 192.168.1.20:1234

# Web server
web-server = Вебсервер
web-text = Слухайте радіо та керуйте ним у веббраузері.
web-port = Порт
web-access = Доступний у
web-access-local = Лише цей комп’ютер
web-access-network = Домашня мережа
web-password = Пароль
web-password-hint = Необов’язково
web-open = Відкрити вебсторінку
web-running = Працює за адресою { $address }
web-port-busy = Порт { $port } використовує інша програма. Виберіть інший.
web-port-reserved = Порт { $port } потребує прав адміністратора. Виберіть порт від 1024 до 65535.
web-failed = Не вдалося запустити вебсервер.
web-open-warning = Без пароля радіо може керувати будь-хто у вашій мережі.

# Web page
web-sign-in = Увійти
web-wrong-password = Неправильний пароль.
web-on-computer = Відтворюється на комп’ютері. Натисніть «Відтворити», щоб слухати тут.
web-elsewhere = Відтворюється в іншому браузері. Натисніть «Відтворити», щоб долучитися.
web-disconnected = Втрачено зв’язок із DABoxide. Повторна спроба…

# About
about = Про програму
about-text = Цифрове радіо для вашого комп’ютера
about-author = автор: { $name }
about-version = Версія { $version }
about-licence = Безплатна програма з відкритим кодом за ліцензією Mozilla Public License 2.0
about-source = Вихідний код
about-report = Повідомити про проблему
about-licences = Ліцензії відкритого коду

# Menus and tray
menu-main = Головне меню
menu-about = Про DABoxide
menu-settings = Налаштування…
menu-show = Показати DABoxide
menu-hide = Сховати DABoxide
menu-hide-others = Сховати інші
menu-show-all = Показати все
menu-quit = Завершити DABoxide
menu-edit = Редагування
menu-cut = Вирізати
menu-copy = Копіювати
menu-paste = Вставити
menu-select-all = Вибрати все
menu-playback = Відтворення
menu-window = Вікно
menu-close = Закрити
menu-minimise = Згорнути
background-title = DABoxide досі працює
background-menu-bar = Натисніть його піктограму на смузі меню, щоб відкрити знову.
background-taskbar = Натисніть його піктограму в кутку панелі завдань, щоб відкрити знову.
background-desktop = Відкрийте його знову зі списку програм.

# Problems
retry = Спробувати знову
problem-no-receiver = USB-приймач не знайдено
problem-no-receiver-text = Під’єднайте USB-приймач RTL-SDR до цього комп’ютера. DABoxide продовжить сам.
problem-receiver-busy = USB-приймач уже використовується
problem-receiver-busy-text = Закрийте інші радіопрограми й спробуйте знову.
problem-permission = USB-приймач потребує дозволу
problem-permission-text = Linux ще не дозволяє вам користуватися цим приймачем. DABoxide може налаштувати це раз і назавжди. Після цього від’єднайте приймач і під’єднайте його знову.
problem-permission-action = Дозволити доступ
problem-permission-failed = Не вдалося налаштувати доступ
problem-permission-failed-text = Натомість введіть ці команди в терміналі та знову під’єднайте приймач.
problem-driver-missing = USB-приймач потребує драйвера
problem-driver-missing-text = У Windows уже є відповідний. DABoxide може налаштувати його для цього приймача. Windows спершу попросить вашого дозволу.
problem-driver-missing-action = Налаштувати драйвер
problem-unknown-tuner = Цей USB-приймач не підтримується
problem-unknown-tuner-text = DABoxide не знає мікросхеми тюнера в цьому приймачі.
problem-receiver-lost = USB-приймач від’єднано
problem-receiver-lost-text = Під’єднайте його знову. DABoxide продовжить сам.
problem-network-receiver = Мережевий приймач не відповідає
problem-network-receiver-text = Перевірте, чи він працює і чи правильна його адреса в налаштуваннях.
problem-installation = DABoxide встановлено не повністю
problem-installation-text = Бракує частини, яка взаємодіє з USB-приймачем. Установіть DABoxide ще раз.
problem-audio-output = Немає виведення звуку
problem-audio-output-text = Під’єднайте колонки чи навушники або перевірте налаштування звуку на комп’ютері.
problem-nothing-found = Станцій не знайдено
problem-nothing-found-text = Перевірте, чи під’єднано антену, поставте її вертикально біля вікна й шукайте знову.
problem-no-signal = Цю станцію зараз неможливо прийняти
problem-no-signal-text = Спробуйте пересунути антену. DABoxide продовжить, коли сигнал повернеться.

# Driver guide (Windows)
driver-failed = Не вдалося автоматично налаштувати драйвер
driver-step-download = Завантажте Zadig з його вебсайту та відкрийте.
driver-step-list = У Zadig виберіть «Options», а потім «List All Devices».
driver-step-choose = Виберіть зі списку «Bulk-In, Interface (Interface 0)». Деякі приймачі мають там назву «RTL2832U».
driver-step-install = Переконайтеся, що праворуч указано WinUSB, і виберіть «Replace Driver» або «Install Driver».
driver-open = Відкрити вебсайт Zadig

# Command line
cli-no-stations = Станцій ще немає. Спершу знайдіть їх: daboxide-cli scan
cli-unknown-station = Немає станції з назвою «{ $name }».
cli-stop-hint = Натисніть Ctrl+C, щоб зупинити.
