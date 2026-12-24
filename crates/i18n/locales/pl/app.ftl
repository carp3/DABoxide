# Navigation
nav-radio = Radio
nav-stations = Stacje
nav-signal = Sygnał
nav-settings = Ustawienia

# Player
recent-stations = Ostatnie
your-stations = Twoje stacje
your-stations-empty = Dotknij serca przy stacji, aby zachować ją tutaj.
play = Odtwórz
stop = Zatrzymaj
previous-station = Poprzednia stacja
next-station = Następna stacja
favourite-add = Dodaj do swoich stacji
favourite-remove = Usuń ze swoich stacji
volume = Głośność
mute = Wycisz
unmute = Wyłącz wyciszenie
channel = Kanał
frequency = Częstotliwość
bitrate = Przepływność
format = Format
connecting = Łączenie…
no-signal = Brak sygnału
in-browser = Odtwarzanie w przeglądarce
in-browser-text = Naciśnij Odtwórz, aby słuchać tutaj.
no-station = Wybierz stację, której chcesz posłuchać
station-artwork = Obraz nadany przez { $station }
picture-choose = Wybierz obraz…
picture-remove = Usuń obraz

# Finding stations
scan-start = Znajdź stacje
scan-again = Szukaj ponownie
scan-cancel = Anuluj
scan-channel = Przeszukiwanie kanału { $channel }…
scan-found = { $count ->
    [one] Znaleziono { $count } stację
    [few] Znaleziono { $count } stacje
    [many] Znaleziono { $count } stacji
   *[other] Znaleziono { $count } stacji
}
station-count = { $count ->
    [one] { $count } stacja
    [few] { $count } stacje
    [many] { $count } stacji
   *[other] { $count } stacji
}
search-stations = Szukaj stacji
search-empty = Żadna stacja nie pasuje do wyszukiwania.
welcome-title = Witamy w DABoxide
welcome-text = Podłącz odbiornik USB RTL-SDR z anteną, a DABoxide znajdzie stacje w Twojej okolicy. Potrwa to minutę lub dwie.

# Reception
signal-good = Dobry odbiór
signal-good-text = Wszystko dociera wyraźnie.
signal-fair = Średni odbiór
signal-fair-text = Możliwe są krótkie przerwy. Może pomóc niewielkie przesunięcie anteny.
signal-poor = Słaby odbiór
signal-poor-text = Ustaw antenę pionowo przy oknie, z dala od komputera i innych urządzeń elektronicznych.
signal-none = Brak odbioru
signal-idle-text = Włącz stację, aby zobaczyć, jak dobrze jest odbierana. Potem przesuwaj antenę i obserwuj wskaźnik.
signal-snr = Stosunek sygnału do szumu
signal-intact = Dźwięk odebrany bez błędów
signal-level = Poziom wejściowy
signal-gain = Wzmocnienie tunera
signal-offset = Odchyłka częstotliwości
signal-tuner = Tuner
signal-multiplex = Multipleks
signal-protection = Ochrona przed błędami

# Receiver
receiver = Odbiornik
receiver-connected = RTL-SDR podłączony
receiver-disconnected = Brak podłączonego odbiornika

# Settings
automatic = Automatycznie
settings-general = Ogólne
language = Język
appearance = Wygląd
appearance-light = Jasny
appearance-dark = Ciemny
keep-playing = Odtwarzaj dalej po zamknięciu okna
online-logos = Szukaj brakujących logo stacji w internecie
online-logos-text = Korzysta z RadioDNS, katalogu prowadzonego przez nadawców. Wszystko inne działa bez internetu.
receiver-network = Odbiornik sieciowy
receiver-address = Adres
receiver-address-hint = Adres serwera rtl_tcp, na przykład 192.168.1.20:1234

# Web server
web-server = Serwer WWW
web-text = Słuchaj radia i steruj nim w przeglądarce.
web-port = Port
web-access = Dostępny w
web-access-local = Tylko ten komputer
web-access-network = Sieć domowa
web-password = Hasło
web-password-hint = Opcjonalne
web-open = Otwórz stronę
web-running = Działa pod adresem { $address }
web-port-busy = Inny program używa portu { $port }. Wybierz inny.
web-port-reserved = Port { $port } wymaga uprawnień administratora. Wybierz port od 1024 do 65535.
web-failed = Nie udało się uruchomić serwera WWW.
web-open-warning = Bez hasła każdy w Twojej sieci może sterować radiem.

# Web page
web-sign-in = Zaloguj się
web-wrong-password = To hasło jest nieprawidłowe.
web-on-computer = Odtwarzanie na komputerze. Naciśnij Odtwórz, aby słuchać tutaj.
web-elsewhere = Odtwarzanie w innej przeglądarce. Naciśnij Odtwórz, aby też słuchać tutaj.
web-disconnected = Utracono połączenie z DABoxide. Ponawianie…

# About
about = Informacje
about-text = Radio cyfrowe na Twoim komputerze
about-author = autor: { $name }
about-version = Wersja { $version }
about-licence = Bezpłatny program o otwartym kodzie, na licencji Mozilla Public License 2.0
about-source = Kod źródłowy
about-report = Zgłoś problem
about-licences = Licencje open source

# Menus and tray
menu-main = Menu główne
menu-about = O programie DABoxide
menu-settings = Ustawienia…
menu-show = Pokaż DABoxide
menu-hide = Ukryj DABoxide
menu-hide-others = Ukryj pozostałe
menu-show-all = Pokaż wszystko
menu-quit = Zakończ DABoxide
menu-edit = Edycja
menu-cut = Wytnij
menu-copy = Kopiuj
menu-paste = Wklej
menu-select-all = Zaznacz wszystko
menu-playback = Odtwarzanie
menu-window = Okno
menu-close = Zamknij
menu-minimise = Minimalizuj
background-title = DABoxide nadal działa
background-menu-bar = Kliknij ikonę na pasku menu, aby otworzyć okno ponownie.
background-taskbar = Kliknij ikonę w rogu paska zadań, aby otworzyć okno ponownie.
background-desktop = Otwórz go ponownie z listy aplikacji.

# Problems
retry = Spróbuj ponownie
problem-no-receiver = Nie znaleziono odbiornika USB
problem-no-receiver-text = Podłącz odbiornik USB RTL-SDR do tego komputera. DABoxide sam wznowi działanie.
problem-receiver-busy = Odbiornik USB jest używany
problem-receiver-busy-text = Zamknij inne programy radiowe i spróbuj ponownie.
problem-permission = Odbiornik USB wymaga uprawnień
problem-permission-text = Linux nie pozwala jeszcze korzystać z tego odbiornika. DABoxide może to skonfigurować raz na zawsze. Potem odłącz odbiornik i podłącz go ponownie.
problem-permission-action = Zezwól na dostęp
problem-permission-failed = Nie udało się skonfigurować dostępu
problem-permission-failed-text = Zamiast tego wpisz te polecenia w terminalu, a potem ponownie podłącz odbiornik.
problem-driver-missing = Odbiornik USB wymaga sterownika
problem-driver-missing-text = Windows ma już odpowiedni sterownik. DABoxide może go skonfigurować dla tego odbiornika. Windows najpierw poprosi o zgodę.
problem-driver-missing-action = Skonfiguruj sterownik
problem-unknown-tuner = Ten odbiornik USB nie jest obsługiwany
problem-unknown-tuner-text = DABoxide nie zna układu tunera w tym odbiorniku.
problem-receiver-lost = Odbiornik USB został odłączony
problem-receiver-lost-text = Podłącz go ponownie. DABoxide sam wznowi działanie.
problem-network-receiver = Odbiornik sieciowy nie odpowiada
problem-network-receiver-text = Sprawdź, czy jest włączony i czy jego adres w ustawieniach jest poprawny.
problem-installation = DABoxide nie jest w pełni zainstalowany
problem-installation-text = Brakuje części, która komunikuje się z odbiornikiem USB. Zainstaluj DABoxide ponownie.
problem-audio-output = Brak wyjścia dźwięku
problem-audio-output-text = Podłącz głośniki lub słuchawki albo sprawdź ustawienia dźwięku na tym komputerze.
problem-nothing-found = Nie znaleziono stacji
problem-nothing-found-text = Sprawdź, czy antena jest podłączona, ustaw ją pionowo przy oknie i szukaj ponownie.
problem-no-signal = Tej stacji nie można teraz odebrać
problem-no-signal-text = Spróbuj przesunąć antenę. DABoxide wznowi odtwarzanie, gdy sygnał powróci.

# Driver guide (Windows)
driver-failed = Nie udało się automatycznie skonfigurować sterownika
driver-step-download = Pobierz program Zadig z jego strony i otwórz go.
driver-step-list = W programie Zadig wybierz „Options”, a potem „List All Devices”.
driver-step-choose = Wybierz z listy „Bulk-In, Interface (Interface 0)”. Niektóre odbiorniki są widoczne jako „RTL2832U”.
driver-step-install = Sprawdź, czy po prawej widać WinUSB, a potem wybierz „Replace Driver” lub „Install Driver”.
driver-open = Otwórz stronę programu Zadig

# Command line
cli-no-stations = Nie ma jeszcze stacji. Najpierw je wyszukaj: daboxide-cli scan
cli-unknown-station = Nie ma stacji o nazwie „{ $name }”.
cli-stop-hint = Naciśnij Ctrl+C, aby zatrzymać.
