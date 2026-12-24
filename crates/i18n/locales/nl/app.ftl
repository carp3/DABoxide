# Navigation
nav-radio = Radio
nav-stations = Zenders
nav-signal = Signaal
nav-settings = Instellingen

# Player
recent-stations = Recent
your-stations = Jouw zenders
your-stations-empty = Tik op het hart bij een zender om die hier te bewaren.
play = Afspelen
stop = Stoppen
previous-station = Vorige zender
next-station = Volgende zender
favourite-add = Toevoegen aan jouw zenders
favourite-remove = Verwijderen uit jouw zenders
volume = Volume
mute = Geluid uit
unmute = Geluid aan
channel = Kanaal
frequency = Frequentie
bitrate = Bitsnelheid
format = Formaat
connecting = Verbinden…
no-signal = Geen signaal
in-browser = Speelt af in een webbrowser
in-browser-text = Druk op Afspelen om hier te luisteren.
no-station = Kies een zender om te luisteren
station-artwork = Afbeelding verzonden door { $station }
picture-choose = Afbeelding kiezen…
picture-remove = Afbeelding verwijderen

# Finding stations
scan-start = Zenders zoeken
scan-again = Opnieuw zoeken
scan-cancel = Annuleren
scan-channel = Kanaal { $channel } doorzoeken…
scan-found = { $count ->
    [one] { $count } zender gevonden
   *[other] { $count } zenders gevonden
}
station-count = { $count ->
    [one] { $count } zender
   *[other] { $count } zenders
}
search-stations = Zenders zoeken
search-empty = Geen zender komt overeen met je zoekopdracht.
welcome-title = Welkom bij DABoxide
welcome-text = Sluit je RTL-SDR-stick met antenne aan en laat DABoxide de zenders bij jou in de buurt vinden. Dit duurt een minuut of twee.

# Reception
signal-good = Goede ontvangst
signal-good-text = Alles komt helder binnen.
signal-fair = Redelijke ontvangst
signal-fair-text = Korte onderbrekingen zijn mogelijk. Het kan helpen om de antenne iets te verplaatsen.
signal-poor = Slechte ontvangst
signal-poor-text = Zet de antenne rechtop bij een raam, uit de buurt van de computer en andere elektronica.
signal-none = Geen ontvangst
signal-idle-text = Speel een zender af om te zien hoe goed die binnenkomt. Verplaats dan de antenne en let op de meter.
signal-snr = Signaal-ruisverhouding
signal-intact = Geluid foutloos ontvangen
signal-level = Ingangsniveau
signal-gain = Tunerversterking
signal-offset = Frequentieafwijking
signal-tuner = Tuner
signal-multiplex = Multiplex
signal-protection = Foutbescherming

# Receiver
receiver = Ontvanger
receiver-connected = RTL-SDR aangesloten
receiver-disconnected = Geen ontvanger aangesloten

# Settings
automatic = Automatisch
settings-general = Algemeen
language = Taal
appearance = Weergave
appearance-light = Licht
appearance-dark = Donker
keep-playing = Blijven afspelen als het venster gesloten is
online-logos = Ontbrekende zenderlogo’s online opzoeken
online-logos-text = Gebruikt RadioDNS, de gids van de omroepen zelf. Al het andere werkt zonder internet.
receiver-network = Netwerkontvanger
receiver-address = Adres
receiver-address-hint = Het adres van een rtl_tcp-server, zoals 192.168.1.20:1234

# Web server
web-server = Webserver
web-text = Luister naar de radio en bedien hem in een webbrowser.
web-port = Poort
web-access = Beschikbaar op
web-access-local = Alleen deze computer
web-access-network = Thuisnetwerk
web-password = Wachtwoord
web-password-hint = Optioneel
web-open = Webpagina openen
web-running = Actief op { $address }
web-port-busy = Een ander programma gebruikt poort { $port }. Kies een andere.
web-port-reserved = Voor poort { $port } zijn beheerdersrechten nodig. Kies er een van 1024 tot 65535.
web-failed = De webserver kon niet starten.
web-open-warning = Zonder wachtwoord kan iedereen op je netwerk de radio bedienen.

# Web page
web-sign-in = Inloggen
web-wrong-password = Dat wachtwoord klopt niet.
web-on-computer = Speelt af op de computer. Druk op Afspelen om hier te luisteren.
web-elsewhere = Speelt af in een andere browser. Druk op Afspelen om mee te luisteren.
web-disconnected = Verbinding met DABoxide verbroken. Opnieuw proberen…

# About
about = Over
about-text = Digitale radio voor je computer
about-author = door { $name }
about-version = Versie { $version }
about-licence = Gratis en open source, onder de Mozilla Public License 2.0
about-source = Broncode
about-report = Een probleem melden
about-licences = Opensourcelicenties

# Menus and tray
menu-main = Hoofdmenu
menu-about = Over DABoxide
menu-settings = Instellingen…
menu-show = DABoxide tonen
menu-hide = DABoxide verbergen
menu-hide-others = Andere verbergen
menu-show-all = Alles tonen
menu-quit = DABoxide afsluiten
menu-edit = Bewerken
menu-cut = Knippen
menu-copy = Kopiëren
menu-paste = Plakken
menu-select-all = Alles selecteren
menu-playback = Afspelen
menu-window = Venster
menu-close = Sluiten
menu-minimise = Minimaliseren
background-title = DABoxide is nog actief
background-menu-bar = Klik op het pictogram in de menubalk om het weer te openen.
background-taskbar = Klik op het pictogram in de hoek van de taakbalk om het weer te openen.
background-desktop = Open het opnieuw vanuit je apps.

# Problems
retry = Opnieuw proberen
problem-no-receiver = Geen radiostick gevonden
problem-no-receiver-text = Sluit een RTL-SDR-stick op deze computer aan. DABoxide gaat vanzelf verder.
problem-receiver-busy = De radiostick is in gebruik
problem-receiver-busy-text = Sluit andere radioprogramma’s en probeer het opnieuw.
problem-permission = De radiostick heeft toestemming nodig
problem-permission-text = Je mag deze stick van Linux nog niet gebruiken. DABoxide kan dat eenmalig instellen. Koppel de stick daarna los en sluit hem weer aan.
problem-permission-action = Toegang toestaan
problem-permission-failed = De toegang kon niet worden ingesteld
problem-permission-failed-text = Voer in plaats daarvan deze opdrachten in een terminal in en sluit de stick opnieuw aan.
problem-driver-missing = De radiostick heeft een stuurprogramma nodig
problem-driver-missing-text = Windows bevat al een geschikt stuurprogramma. DABoxide kan het voor deze stick instellen. Windows vraagt eerst om je toestemming.
problem-driver-missing-action = Stuurprogramma instellen
problem-unknown-tuner = Deze radiostick wordt niet ondersteund
problem-unknown-tuner-text = DABoxide kent de tunerchip in deze stick niet.
problem-receiver-lost = De radiostick is losgekoppeld
problem-receiver-lost-text = Sluit hem weer aan. DABoxide gaat vanzelf verder.
problem-network-receiver = De netwerkontvanger reageert niet
problem-network-receiver-text = Controleer of hij aanstaat en of het adres in de instellingen klopt.
problem-installation = DABoxide is niet volledig geïnstalleerd
problem-installation-text = Een onderdeel dat met de radiostick communiceert, ontbreekt. Installeer DABoxide opnieuw.
problem-audio-output = Geen geluidsuitvoer
problem-audio-output-text = Sluit luidsprekers of een koptelefoon aan, of controleer de geluidsinstellingen van deze computer.
problem-nothing-found = Geen zenders gevonden
problem-nothing-found-text = Controleer of de antenne is aangesloten, zet hem rechtop bij een raam en zoek opnieuw.
problem-no-signal = Deze zender is nu niet te ontvangen
problem-no-signal-text = Probeer de antenne te verplaatsen. DABoxide gaat verder zodra het signaal terug is.

# Driver guide (Windows)
driver-failed = Het stuurprogramma kon niet automatisch worden ingesteld
driver-step-download = Download Zadig van de website en open het.
driver-step-list = Kies in Zadig ‘Options’ en daarna ‘List All Devices’.
driver-step-choose = Kies ‘Bulk-In, Interface (Interface 0)’ in de lijst. Sommige sticks heten daar ‘RTL2832U’.
driver-step-install = Controleer of rechts WinUSB staat en kies dan ‘Replace Driver’ of ‘Install Driver’.
driver-open = Website van Zadig openen

# Command line
cli-no-stations = Nog geen zenders. Zoek ze eerst met: daboxide-cli scan
cli-unknown-station = Er is geen zender met de naam ‘{ $name }’.
cli-stop-hint = Druk op Ctrl+C om te stoppen.
