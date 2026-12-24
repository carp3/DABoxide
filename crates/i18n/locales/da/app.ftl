# Navigation
nav-radio = Radio
nav-stations = Stationer
nav-signal = Signal
nav-settings = Indstillinger

# Player
recent-stations = Seneste
your-stations = Dine stationer
your-stations-empty = Tryk på hjertet ved en station for at beholde den her.
play = Afspil
stop = Stop
previous-station = Forrige station
next-station = Næste station
favourite-add = Føj til dine stationer
favourite-remove = Fjern fra dine stationer
volume = Lydstyrke
mute = Slå lyden fra
unmute = Slå lyden til
channel = Kanal
frequency = Frekvens
bitrate = Bithastighed
format = Format
connecting = Opretter forbindelse…
no-signal = Intet signal
in-browser = Afspilles i en webbrowser
in-browser-text = Tryk på Afspil for at lytte her i stedet.
no-station = Vælg en station at lytte til
station-artwork = Billede sendt af { $station }
picture-choose = Vælg billede…
picture-remove = Fjern billede

# Finding stations
scan-start = Find stationer
scan-again = Søg igen
scan-cancel = Annuller
scan-channel = Søger på kanal { $channel }…
scan-found = { $count ->
    [one] { $count } station fundet
   *[other] { $count } stationer fundet
}
station-count = { $count ->
    [one] { $count } station
   *[other] { $count } stationer
}
search-stations = Søg efter stationer
search-empty = Ingen stationer passer til din søgning.
welcome-title = Velkommen til DABoxide
welcome-text = Tilslut din RTL-SDR-stick og dens antenne, og lad DABoxide finde stationerne i nærheden. Det tager et minut eller to.

# Reception
signal-good = God modtagelse
signal-good-text = Alt kommer klart igennem.
signal-fair = Rimelig modtagelse
signal-fair-text = Der kan være korte udfald. Det kan hjælpe at flytte antennen lidt.
signal-poor = Dårlig modtagelse
signal-poor-text = Stil antennen lodret ved et vindue, væk fra computeren og anden elektronik.
signal-none = Ingen modtagelse
signal-idle-text = Afspil en station for at se, hvor godt den går igennem. Flyt så antennen, og hold øje med måleren.
signal-snr = Signal-støj-forhold
signal-intact = Lyd modtaget fejlfrit
signal-level = Indgangsniveau
signal-gain = Tunerforstærkning
signal-offset = Frekvensafvigelse
signal-tuner = Tuner
signal-multiplex = Multipleks
signal-protection = Fejlbeskyttelse

# Receiver
receiver = Modtager
receiver-connected = RTL-SDR tilsluttet
receiver-disconnected = Ingen modtager tilsluttet

# Settings
automatic = Automatisk
settings-general = Generelt
language = Sprog
appearance = Udseende
appearance-light = Lyst
appearance-dark = Mørkt
keep-playing = Fortsæt afspilningen, når vinduet lukkes
online-logos = Find manglende stationslogoer online
online-logos-text = Bruger RadioDNS, radiostationernes egen oversigt. Alt andet virker uden internet.
receiver-network = Netværksmodtager
receiver-address = Adresse
receiver-address-hint = Adressen på en rtl_tcp-server, f.eks. 192.168.1.20:1234

# Web server
web-server = Webserver
web-text = Lyt til og styr radioen i en webbrowser.
web-port = Port
web-access = Tilgængelig på
web-access-local = Kun denne computer
web-access-network = Hjemmenetværk
web-password = Adgangskode
web-password-hint = Valgfri
web-open = Åbn webside
web-running = Kører på { $address }
web-port-busy = Et andet program bruger port { $port }. Vælg en anden.
web-port-reserved = Port { $port } kræver administratorrettigheder. Vælg en fra 1024 til 65535.
web-failed = Webserveren kunne ikke starte.
web-open-warning = Uden adgangskode kan alle på dit netværk styre radioen.

# Web page
web-sign-in = Log ind
web-wrong-password = Adgangskoden er forkert.
web-on-computer = Afspilles på computeren. Tryk på Afspil for at lytte her i stedet.
web-elsewhere = Afspilles i en anden browser. Tryk på Afspil for at lytte med.
web-disconnected = Mistede forbindelsen til DABoxide. Prøver igen…

# About
about = Om
about-text = Digital radio til din computer
about-author = af { $name }
about-version = Version { $version }
about-licence = Gratis og open source, under Mozilla Public License 2.0
about-source = Kildekode
about-report = Rapportér et problem
about-licences = Open source-licenser

# Menus and tray
menu-main = Hovedmenu
menu-about = Om DABoxide
menu-settings = Indstillinger…
menu-show = Vis DABoxide
menu-hide = Skjul DABoxide
menu-hide-others = Skjul andre
menu-show-all = Vis alle
menu-quit = Afslut DABoxide
menu-edit = Rediger
menu-cut = Klip
menu-copy = Kopiér
menu-paste = Sæt ind
menu-select-all = Vælg alt
menu-playback = Afspilning
menu-window = Vindue
menu-close = Luk
menu-minimise = Minimer
background-title = DABoxide kører stadig
background-menu-bar = Klik på ikonet i menulinjen for at åbne det igen.
background-taskbar = Klik på ikonet i hjørnet af proceslinjen for at åbne det igen.
background-desktop = Åbn det igen fra dine programmer.

# Problems
retry = Prøv igen
problem-no-receiver = Ingen radiostick fundet
problem-no-receiver-text = Tilslut en RTL-SDR-stick til denne computer. DABoxide fortsætter af sig selv.
problem-receiver-busy = Radiosticken er i brug
problem-receiver-busy-text = Luk andre radioprogrammer, og prøv igen.
problem-permission = Radiosticken kræver tilladelse
problem-permission-text = Linux lader dig endnu ikke bruge denne stick. DABoxide kan ordne det én gang for alle. Tag derefter sticken ud, og sæt den i igen.
problem-permission-action = Tillad adgang
problem-permission-failed = Adgangen kunne ikke konfigureres
problem-permission-failed-text = Skriv i stedet disse kommandoer i en terminal, og tilslut sticken igen.
problem-driver-missing = Radiosticken mangler en driver
problem-driver-missing-text = Windows har allerede en, der passer. DABoxide kan konfigurere den til denne stick. Windows beder først om din tilladelse.
problem-driver-missing-action = Konfigurer driver
problem-unknown-tuner = Denne radiostick understøttes ikke
problem-unknown-tuner-text = DABoxide kender ikke tunerchippen i denne stick.
problem-receiver-lost = Radiosticken blev taget ud
problem-receiver-lost-text = Tilslut den igen. DABoxide fortsætter af sig selv.
problem-network-receiver = Netværksmodtageren svarer ikke
problem-network-receiver-text = Kontrollér, at den kører, og at dens adresse i Indstillinger er rigtig.
problem-installation = DABoxide er ikke installeret helt
problem-installation-text = En del, der taler med radiosticken, mangler. Installer DABoxide igen.
problem-audio-output = Ingen lydudgang
problem-audio-output-text = Tilslut højttalere eller hovedtelefoner, eller kontrollér computerens lydindstillinger.
problem-nothing-found = Ingen stationer fundet
problem-nothing-found-text = Kontrollér, at antennen er tilsluttet, stil den lodret ved et vindue, og søg igen.
problem-no-signal = Denne station kan ikke modtages lige nu
problem-no-signal-text = Prøv at flytte antennen. DABoxide fortsætter, når signalet er tilbage.

# Driver guide (Windows)
driver-failed = Driveren kunne ikke konfigureres automatisk
driver-step-download = Hent Zadig fra programmets websted, og åbn det.
driver-step-list = Vælg “Options” og derefter “List All Devices” i Zadig.
driver-step-choose = Vælg “Bulk-In, Interface (Interface 0)” på listen. Nogle sticks hedder i stedet “RTL2832U”.
driver-step-install = Kontrollér, at der står WinUSB til højre, og vælg så “Replace Driver” eller “Install Driver”.
driver-open = Åbn Zadigs websted

# Command line
cli-no-stations = Ingen stationer endnu. Søg efter dem først med: daboxide-cli scan
cli-unknown-station = Der er ingen station med navnet “{ $name }”.
cli-stop-hint = Tryk på Ctrl+C for at stoppe.
