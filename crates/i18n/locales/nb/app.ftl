# Navigation
nav-radio = Radio
nav-stations = Stasjoner
nav-signal = Signal
nav-settings = Innstillinger

# Player
recent-stations = Nylige
your-stations = Dine stasjoner
your-stations-empty = Trykk på hjertet ved en stasjon for å beholde den her.
play = Spill av
stop = Stopp
previous-station = Forrige stasjon
next-station = Neste stasjon
favourite-add = Legg til i dine stasjoner
favourite-remove = Fjern fra dine stasjoner
volume = Volum
mute = Lyd av
unmute = Lyd på
channel = Kanal
frequency = Frekvens
bitrate = Bithastighet
format = Format
connecting = Kobler til…
no-signal = Ingen signal
in-browser = Spilles av i en nettleser
in-browser-text = Trykk på Spill av for å lytte her i stedet.
no-station = Velg en stasjon å lytte til
station-artwork = Bilde sendt av { $station }
picture-choose = Velg bilde…
picture-remove = Fjern bilde

# Finding stations
scan-start = Finn stasjoner
scan-again = Søk på nytt
scan-cancel = Avbryt
scan-channel = Søker på kanal { $channel }…
scan-found = { $count ->
    [one] { $count } stasjon funnet
   *[other] { $count } stasjoner funnet
}
station-count = { $count ->
    [one] { $count } stasjon
   *[other] { $count } stasjoner
}
search-stations = Søk etter stasjoner
search-empty = Ingen stasjoner passer med søket.
welcome-title = Velkommen til DABoxide
welcome-text = Koble til RTL-SDR-pinnen og antennen, og la DABoxide finne stasjonene i nærheten. Det tar et minutt eller to.

# Reception
signal-good = God mottakelse
signal-good-text = Alt kommer klart gjennom.
signal-fair = Grei mottakelse
signal-fair-text = Korte utfall kan forekomme. Det kan hjelpe å flytte litt på antennen.
signal-poor = Dårlig mottakelse
signal-poor-text = Sett antennen loddrett ved et vindu, unna datamaskinen og annen elektronikk.
signal-none = Ingen mottakelse
signal-idle-text = Spill av en stasjon for å se hvor godt den kommer inn. Flytt så på antennen og følg med på måleren.
signal-snr = Signal-støy-forhold
signal-intact = Lyd mottatt feilfritt
signal-level = Inngangsnivå
signal-gain = Tunerforsterkning
signal-offset = Frekvensavvik
signal-tuner = Tuner
signal-multiplex = Multipleks
signal-protection = Feilbeskyttelse

# Receiver
receiver = Mottaker
receiver-connected = RTL-SDR tilkoblet
receiver-disconnected = Ingen mottaker tilkoblet

# Settings
automatic = Automatisk
settings-general = Generelt
language = Språk
appearance = Utseende
appearance-light = Lyst
appearance-dark = Mørkt
keep-playing = Fortsett avspillingen når vinduet lukkes
online-logos = Finn manglende stasjonslogoer på nettet
online-logos-text = Bruker RadioDNS, kringkasternes egen katalog. Alt annet virker uten internett.
receiver-network = Nettverksmottaker
receiver-address = Adresse
receiver-address-hint = Adressen til en rtl_tcp-tjener, for eksempel 192.168.1.20:1234

# Web server
web-server = Webserver
web-text = Lytt til og styr radioen i en nettleser.
web-port = Port
web-access = Tilgjengelig på
web-access-local = Bare denne datamaskinen
web-access-network = Hjemmenettverk
web-password = Passord
web-password-hint = Valgfritt
web-open = Åpne nettsiden
web-running = Kjører på { $address }
web-port-busy = Et annet program bruker port { $port }. Velg en annen.
web-port-reserved = Port { $port } krever administratorrettigheter. Velg en fra 1024 til 65535.
web-failed = Webserveren kunne ikke starte.
web-open-warning = Uten passord kan alle på nettverket ditt styre radioen.

# Web page
web-sign-in = Logg inn
web-wrong-password = Passordet er feil.
web-on-computer = Spilles av på datamaskinen. Trykk på Spill av for å lytte her i stedet.
web-elsewhere = Spilles av i en annen nettleser. Trykk på Spill av for å lytte med.
web-disconnected = Mistet forbindelsen til DABoxide. Prøver igjen…

# About
about = Om
about-text = Digitalradio for datamaskinen din
about-author = av { $name }
about-version = Versjon { $version }
about-licence = Fri programvare med åpen kildekode, under Mozilla Public License 2.0
about-source = Kildekode
about-report = Meld fra om et problem
about-licences = Lisenser for åpen kildekode

# Menus and tray
menu-main = Hovedmeny
menu-about = Om DABoxide
menu-settings = Innstillinger…
menu-show = Vis DABoxide
menu-hide = Skjul DABoxide
menu-hide-others = Skjul andre
menu-show-all = Vis alle
menu-quit = Avslutt DABoxide
menu-edit = Rediger
menu-cut = Klipp ut
menu-copy = Kopier
menu-paste = Lim inn
menu-select-all = Velg alt
menu-playback = Avspilling
menu-window = Vindu
menu-close = Lukk
menu-minimise = Minimer
background-title = DABoxide kjører fortsatt
background-menu-bar = Klikk på symbolet i menylinjen for å åpne det igjen.
background-taskbar = Klikk på ikonet i hjørnet av oppgavelinjen for å åpne det igjen.
background-desktop = Åpne det igjen fra programmene dine.

# Problems
retry = Prøv igjen
problem-no-receiver = Fant ingen radiopinne
problem-no-receiver-text = Koble en RTL-SDR-pinne til denne datamaskinen. DABoxide fortsetter av seg selv.
problem-receiver-busy = Radiopinnen er i bruk
problem-receiver-busy-text = Lukk andre radioprogrammer, og prøv igjen.
problem-permission = Radiopinnen trenger tillatelse
problem-permission-text = Linux lar deg ikke bruke denne pinnen ennå. DABoxide kan ordne det én gang for alle. Trekk deretter ut pinnen og koble den til igjen.
problem-permission-action = Gi tilgang
problem-permission-failed = Tilgangen kunne ikke settes opp
problem-permission-failed-text = Skriv i stedet inn disse kommandoene i en terminal, og koble til pinnen på nytt.
problem-driver-missing = Radiopinnen trenger en driver
problem-driver-missing-text = Windows har allerede en som passer. DABoxide kan sette den opp for denne pinnen. Windows ber om tillatelse først.
problem-driver-missing-action = Sett opp driver
problem-unknown-tuner = Denne radiopinnen støttes ikke
problem-unknown-tuner-text = DABoxide kjenner ikke tunerbrikken i denne pinnen.
problem-receiver-lost = Radiopinnen ble koblet fra
problem-receiver-lost-text = Koble den til igjen. DABoxide fortsetter av seg selv.
problem-network-receiver = Nettverksmottakeren svarer ikke
problem-network-receiver-text = Kontroller at den kjører, og at adressen i innstillingene er riktig.
problem-installation = DABoxide er ikke fullstendig installert
problem-installation-text = En del som snakker med radiopinnen, mangler. Installer DABoxide på nytt.
problem-audio-output = Ingen lydutgang
problem-audio-output-text = Koble til høyttalere eller hodetelefoner, eller kontroller lydinnstillingene på datamaskinen.
problem-nothing-found = Fant ingen stasjoner
problem-nothing-found-text = Kontroller at antennen er koblet til, sett den loddrett ved et vindu, og søk på nytt.
problem-no-signal = Denne stasjonen kan ikke tas inn akkurat nå
problem-no-signal-text = Prøv å flytte på antennen. DABoxide fortsetter når signalet er tilbake.

# Driver guide (Windows)
driver-failed = Driveren kunne ikke settes opp automatisk
driver-step-download = Last ned Zadig fra nettstedet deres, og åpne det.
driver-step-list = Velg «Options» og deretter «List All Devices» i Zadig.
driver-step-choose = Velg «Bulk-In, Interface (Interface 0)» i listen. Noen pinner heter «RTL2832U» i stedet.
driver-step-install = Kontroller at det står WinUSB til høyre, og velg «Replace Driver» eller «Install Driver».
driver-open = Åpne nettstedet til Zadig

# Command line
cli-no-stations = Ingen stasjoner ennå. Søk etter dem først med: daboxide-cli scan
cli-unknown-station = Det finnes ingen stasjon som heter «{ $name }».
cli-stop-hint = Trykk på Ctrl+C for å stoppe.
