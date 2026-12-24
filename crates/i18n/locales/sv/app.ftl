# Navigation
nav-radio = Radio
nav-stations = Stationer
nav-signal = Signal
nav-settings = Inställningar

# Player
recent-stations = Senaste
your-stations = Dina stationer
your-stations-empty = Tryck på hjärtat vid en station för att spara den här.
play = Spela
stop = Stoppa
previous-station = Föregående station
next-station = Nästa station
favourite-add = Lägg till i dina stationer
favourite-remove = Ta bort från dina stationer
volume = Volym
mute = Ljud av
unmute = Ljud på
channel = Kanal
frequency = Frekvens
bitrate = Bithastighet
format = Format
connecting = Ansluter…
no-signal = Ingen signal
in-browser = Spelas i en webbläsare
in-browser-text = Tryck på Spela för att lyssna här i stället.
no-station = Välj en station att lyssna på
station-artwork = Bild skickad av { $station }
picture-choose = Välj bild…
picture-remove = Ta bort bild

# Finding stations
scan-start = Hitta stationer
scan-again = Sök igen
scan-cancel = Avbryt
scan-channel = Söker på kanal { $channel }…
scan-found = { $count ->
    [one] { $count } station hittad
   *[other] { $count } stationer hittade
}
station-count = { $count ->
    [one] { $count } station
   *[other] { $count } stationer
}
search-stations = Sök stationer
search-empty = Ingen station matchar din sökning.
welcome-title = Välkommen till DABoxide
welcome-text = Anslut din RTL-SDR-sticka och dess antenn och låt DABoxide hitta stationerna nära dig. Det tar en minut eller två.

# Reception
signal-good = Bra mottagning
signal-good-text = Allt kommer fram tydligt.
signal-fair = Hyfsad mottagning
signal-fair-text = Korta avbrott kan förekomma. Det kan hjälpa att flytta antennen lite.
signal-poor = Dålig mottagning
signal-poor-text = Ställ antennen upprätt vid ett fönster, en bit från datorn och annan elektronik.
signal-none = Ingen mottagning
signal-idle-text = Spela en station för att se hur bra den kommer in. Flytta sedan antennen och håll koll på mätaren.
signal-snr = Signal-brusförhållande
signal-intact = Ljud mottaget felfritt
signal-level = Ingångsnivå
signal-gain = Mottagarförstärkning
signal-offset = Frekvensavvikelse
signal-tuner = Mottagarkrets
signal-multiplex = Multiplex
signal-protection = Felskydd

# Receiver
receiver = Mottagare
receiver-connected = RTL-SDR ansluten
receiver-disconnected = Ingen mottagare ansluten

# Settings
automatic = Automatiskt
settings-general = Allmänt
language = Språk
appearance = Utseende
appearance-light = Ljust
appearance-dark = Mörkt
keep-playing = Fortsätt spela när fönstret stängs
online-logos = Sök efter saknade stationslogotyper på nätet
online-logos-text = Använder RadioDNS, radiostationernas egen katalog. Allt annat fungerar utan internet.
receiver-network = Nätverksmottagare
receiver-address = Adress
receiver-address-hint = Adressen till en rtl_tcp-server, till exempel 192.168.1.20:1234

# Web server
web-server = Webbserver
web-text = Lyssna på och styr radion i en webbläsare.
web-port = Port
web-access = Tillgänglig på
web-access-local = Endast den här datorn
web-access-network = Hemnätverk
web-password = Lösenord
web-password-hint = Valfritt
web-open = Öppna webbsidan
web-running = Körs på { $address }
web-port-busy = Ett annat program använder port { $port }. Välj en annan.
web-port-reserved = Port { $port } kräver administratörsbehörighet. Välj en från 1024 till 65535.
web-failed = Webbservern kunde inte starta.
web-open-warning = Utan lösenord kan alla i ditt nätverk styra radion.

# Web page
web-sign-in = Logga in
web-wrong-password = Lösenordet stämmer inte.
web-on-computer = Spelas på datorn. Tryck på Spela för att lyssna här i stället.
web-elsewhere = Spelas i en annan webbläsare. Tryck på Spela för att lyssna med.
web-disconnected = Tappade anslutningen till DABoxide. Försöker igen…

# About
about = Om
about-text = Digitalradio för din dator
about-author = av { $name }
about-version = Version { $version }
about-licence = Fri och öppen källkod, under Mozilla Public License 2.0
about-source = Källkod
about-report = Rapportera ett problem
about-licences = Licenser för öppen källkod

# Menus and tray
menu-main = Huvudmeny
menu-about = Om DABoxide
menu-settings = Inställningar…
menu-show = Visa DABoxide
menu-hide = Dölj DABoxide
menu-hide-others = Dölj övriga
menu-show-all = Visa alla
menu-quit = Avsluta DABoxide
menu-edit = Redigera
menu-cut = Klipp ut
menu-copy = Kopiera
menu-paste = Klistra in
menu-select-all = Markera allt
menu-playback = Uppspelning
menu-window = Fönster
menu-close = Stäng
menu-minimise = Minimera
background-title = DABoxide är fortfarande igång
background-menu-bar = Klicka på symbolen i menyraden för att öppna det igen.
background-taskbar = Klicka på ikonen i aktivitetsfältets hörn för att öppna det igen.
background-desktop = Öppna det igen bland dina program.

# Problems
retry = Försök igen
problem-no-receiver = Ingen radiosticka hittades
problem-no-receiver-text = Anslut en RTL-SDR-sticka till den här datorn. DABoxide fortsätter av sig självt.
problem-receiver-busy = Radiostickan används redan
problem-receiver-busy-text = Stäng andra radioprogram och försök igen.
problem-permission = Radiostickan behöver behörighet
problem-permission-text = Linux låter dig inte använda den här stickan ännu. DABoxide kan ordna det en gång för alla. Dra sedan ut stickan och anslut den igen.
problem-permission-action = Tillåt åtkomst
problem-permission-failed = Åtkomsten kunde inte ställas in
problem-permission-failed-text = Skriv i stället in dessa kommandon i en terminal och anslut stickan igen.
problem-driver-missing = Radiostickan behöver en drivrutin
problem-driver-missing-text = Windows har redan en som passar. DABoxide kan ställa in den för den här stickan. Windows ber om ditt tillstånd först.
problem-driver-missing-action = Ställ in drivrutin
problem-unknown-tuner = Den här radiostickan stöds inte
problem-unknown-tuner-text = DABoxide känner inte igen mottagarkretsen i den här stickan.
problem-receiver-lost = Radiostickan kopplades från
problem-receiver-lost-text = Anslut den igen. DABoxide fortsätter av sig självt.
problem-network-receiver = Nätverksmottagaren svarar inte
problem-network-receiver-text = Kontrollera att den är igång och att adressen i inställningarna stämmer.
problem-installation = DABoxide är inte helt installerat
problem-installation-text = En del som pratar med radiostickan saknas. Installera DABoxide igen.
problem-audio-output = Ingen ljudutgång
problem-audio-output-text = Anslut högtalare eller hörlurar, eller kontrollera datorns ljudinställningar.
problem-nothing-found = Inga stationer hittades
problem-nothing-found-text = Kontrollera att antennen är ansluten, ställ den upprätt vid ett fönster och sök igen.
problem-no-signal = Den här stationen kan inte tas emot just nu
problem-no-signal-text = Prova att flytta antennen. DABoxide fortsätter när signalen är tillbaka.

# Driver guide (Windows)
driver-failed = Drivrutinen kunde inte ställas in automatiskt
driver-step-download = Hämta Zadig från dess webbplats och öppna det.
driver-step-list = Välj ”Options” och sedan ”List All Devices” i Zadig.
driver-step-choose = Välj ”Bulk-In, Interface (Interface 0)” i listan. Vissa stickor heter ”RTL2832U” i stället.
driver-step-install = Kontrollera att det står WinUSB till höger och välj sedan ”Replace Driver” eller ”Install Driver”.
driver-open = Öppna Zadigs webbplats

# Command line
cli-no-stations = Inga stationer ännu. Sök efter dem först med: daboxide-cli scan
cli-unknown-station = Det finns ingen station som heter ”{ $name }”.
cli-stop-hint = Tryck på Ctrl+C för att stoppa.
