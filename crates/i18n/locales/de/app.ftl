# Navigation
nav-radio = Radio
nav-stations = Sender
nav-signal = Empfang
nav-settings = Einstellungen

# Player
recent-stations = Zuletzt gehört
your-stations = Meine Sender
your-stations-empty = Tippe bei einem Sender auf das Herz, um ihn hier zu behalten.
play = Wiedergabe
stop = Stopp
previous-station = Vorheriger Sender
next-station = Nächster Sender
favourite-add = Zu „Meine Sender“ hinzufügen
favourite-remove = Aus „Meine Sender“ entfernen
volume = Lautstärke
mute = Stummschalten
unmute = Ton einschalten
channel = Kanal
frequency = Frequenz
bitrate = Bitrate
format = Format
connecting = Verbindung wird hergestellt …
no-signal = Kein Empfang
in-browser = Läuft in einem Webbrowser
in-browser-text = Drücke auf Wiedergabe, um stattdessen hier zu hören.
no-station = Wähle einen Sender aus
station-artwork = Von { $station } gesendetes Bild
picture-choose = Bild auswählen …
picture-remove = Bild entfernen

# Finding stations
scan-start = Sender suchen
scan-again = Erneut suchen
scan-cancel = Abbrechen
scan-channel = Kanal { $channel } wird durchsucht …
scan-found = { $count ->
    [one] { $count } Sender gefunden
   *[other] { $count } Sender gefunden
}
station-count = { $count ->
    [one] { $count } Sender
   *[other] { $count } Sender
}
search-stations = Sender durchsuchen
search-empty = Kein Sender passt zu deiner Suche.
welcome-title = Willkommen bei DABoxide
welcome-text = Schließe deinen RTL-SDR-Stick mit Antenne an und lass DABoxide die Sender in deiner Nähe finden. Das dauert ein bis zwei Minuten.

# Reception
signal-good = Guter Empfang
signal-good-text = Alles kommt klar an.
signal-fair = Mittelmäßiger Empfang
signal-fair-text = Kurze Aussetzer sind möglich. Es kann helfen, die Antenne ein wenig zu bewegen.
signal-poor = Schlechter Empfang
signal-poor-text = Stelle die Antenne aufrecht ans Fenster, mit Abstand zum Computer und zu anderen Geräten.
signal-none = Kein Empfang
signal-idle-text = Spiele einen Sender ab, um seinen Empfang zu sehen. Bewege dann die Antenne und beobachte die Anzeige.
signal-details = Technische Details
signal-snr = Signal-Rausch-Verhältnis
signal-intact = Fehlerfrei empfangener Ton
signal-level = Eingangspegel
signal-gain = Tunerverstärkung
signal-offset = Frequenzabweichung
signal-tuner = Tuner
signal-multiplex = Multiplex
signal-protection = Fehlerschutz

# Receiver
receiver = Empfänger
receiver-connected = RTL-SDR verbunden
receiver-disconnected = Kein Empfänger verbunden

# Settings
automatic = Automatisch
settings-general = Allgemein
language = Sprache
appearance = Erscheinungsbild
appearance-light = Hell
appearance-dark = Dunkel
keep-playing = Weiterspielen, wenn das Fenster geschlossen wird
online-logos = Fehlende Senderlogos online suchen
online-logos-text = Nutzt RadioDNS, das Verzeichnis der Sender. Alles andere funktioniert ohne Internet.
receiver-network = Netzwerkempfänger
receiver-address = Adresse
receiver-address-hint = Die Adresse eines rtl_tcp-Servers, zum Beispiel 192.168.1.20:1234

# Web server
web-server = Webserver
web-text = Radio im Browser hören und steuern.
web-port = Port
web-access = Erreichbar über
web-access-local = Nur diesen Computer
web-access-network = Heimnetzwerk
web-password = Passwort
web-password-hint = Optional
web-open = Webseite öffnen
web-running = Läuft unter { $address }
web-port-busy = Ein anderes Programm verwendet Port { $port }. Wähle einen anderen.
web-port-reserved = Port { $port } erfordert Administratorrechte. Wähle einen von 1024 bis 65535.
web-failed = Der Webserver konnte nicht gestartet werden.
web-open-warning = Ohne Passwort kann jeder in deinem Netzwerk das Radio steuern.

# Web page
web-sign-in = Anmelden
web-wrong-password = Das Passwort stimmt nicht.
web-on-computer = Läuft auf dem Computer. Drücke auf Wiedergabe, um stattdessen hier zu hören.
web-elsewhere = Läuft in einem anderen Browser. Drücke auf Wiedergabe, um mitzuhören.
web-disconnected = Verbindung zu DABoxide verloren. Neuer Versuch …

# About
about = Über
about-text = Digitalradio für deinen Computer
about-author = von { $name }
about-version = Version { $version }
about-licence = Frei und quelloffen, unter der Mozilla Public License 2.0
about-source = Quellcode
about-report = Problem melden
about-licences = Open-Source-Lizenzen

# Menus and tray
menu-main = Hauptmenü
menu-about = Über DABoxide
menu-settings = Einstellungen …
menu-show = DABoxide einblenden
menu-hide = DABoxide ausblenden
menu-hide-others = Andere ausblenden
menu-show-all = Alle einblenden
menu-quit = DABoxide beenden
menu-edit = Bearbeiten
menu-cut = Ausschneiden
menu-copy = Kopieren
menu-paste = Einfügen
menu-select-all = Alles auswählen
menu-playback = Wiedergabe
menu-window = Fenster
menu-close = Schließen
menu-minimise = Minimieren
background-title = DABoxide läuft weiter
background-menu-bar = Klicke auf das Symbol in der Menüleiste, um es wieder zu öffnen.
background-taskbar = Klicke auf das Symbol unten in der Taskleiste, um es wieder zu öffnen.
background-desktop = Öffne es wieder über deine Anwendungen.

# Problems
retry = Erneut versuchen
problem-no-receiver = Kein Radio-Stick gefunden
problem-no-receiver-text = Schließe einen RTL-SDR-Stick an diesen Computer an. DABoxide macht dann von selbst weiter.
problem-receiver-busy = Der Radio-Stick wird gerade verwendet
problem-receiver-busy-text = Schließe andere Radioprogramme und versuche es erneut.
problem-permission = Der Radio-Stick braucht eine Berechtigung
problem-permission-text = Linux erlaubt dir noch nicht, diesen Stick zu verwenden. DABoxide kann das einmalig einrichten. Ziehe den Stick danach ab und schließe ihn wieder an.
problem-permission-action = Zugriff erlauben
problem-permission-failed = Der Zugriff konnte nicht eingerichtet werden
problem-permission-failed-text = Gib stattdessen diese Befehle in einem Terminal ein und schließe den Stick dann neu an.
problem-driver-missing = Der Radio-Stick braucht einen Treiber
problem-driver-missing-text = Windows bringt einen passenden schon mit. DABoxide kann ihn für diesen Stick einrichten. Windows fragt dich vorher um Erlaubnis.
problem-driver-missing-action = Treiber einrichten
problem-unknown-tuner = Dieser Radio-Stick wird nicht unterstützt
problem-unknown-tuner-text = DABoxide kennt den Tunerchip in diesem Stick nicht.
problem-receiver-lost = Der Radio-Stick wurde getrennt
problem-receiver-lost-text = Schließe ihn wieder an. DABoxide macht dann von selbst weiter.
problem-network-receiver = Der Netzwerkempfänger antwortet nicht
problem-network-receiver-text = Prüfe, ob er läuft und ob seine Adresse in den Einstellungen stimmt.
problem-installation = DABoxide ist nicht vollständig installiert
problem-installation-text = Der Teil, der mit dem Radio-Stick spricht, fehlt. Bitte installiere DABoxide neu.
problem-audio-output = Keine Tonausgabe
problem-audio-output-text = Schließe Lautsprecher oder Kopfhörer an oder prüfe die Toneinstellungen dieses Computers.
problem-nothing-found = Keine Sender gefunden
problem-nothing-found-text = Prüfe, ob die Antenne angeschlossen ist, stelle sie aufrecht ans Fenster und suche erneut.
problem-no-signal = Dieser Sender ist gerade nicht zu empfangen
problem-no-signal-text = Versuche, die Antenne zu bewegen. DABoxide macht weiter, sobald das Signal zurück ist.

# Driver guide (Windows)
driver-failed = Der Treiber ließ sich nicht automatisch einrichten
driver-step-download = Lade Zadig von seiner Website herunter und öffne es.
driver-step-list = Wähle in Zadig „Options“ und dann „List All Devices“.
driver-step-choose = Wähle „Bulk-In, Interface (Interface 0)“ aus der Liste. Manche Sticks heißen dort „RTL2832U“.
driver-step-install = Prüfe, ob rechts WinUSB steht, und wähle dann „Replace Driver“ oder „Install Driver“.
driver-open = Zadig-Website öffnen

# Command line
cli-no-stations = Noch keine Sender. Suche zuerst danach mit: daboxide-cli scan
cli-unknown-station = Es gibt keinen Sender namens „{ $name }“.
cli-stop-hint = Zum Beenden Strg+C drücken.
