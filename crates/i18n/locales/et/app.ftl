# Navigation
nav-radio = Raadio
nav-stations = Jaamad
nav-signal = Signaal
nav-settings = Seaded

# Player
recent-stations = Hiljutised
your-stations = Sinu jaamad
your-stations-empty = Jaama siia salvestamiseks puuduta selle juures olevat südant.
play = Esita
stop = Peata
previous-station = Eelmine jaam
next-station = Järgmine jaam
favourite-add = Lisa oma jaamade hulka
favourite-remove = Eemalda oma jaamade hulgast
volume = Helitugevus
mute = Vaigista
unmute = Lülita heli sisse
channel = Kanal
frequency = Sagedus
bitrate = Bitikiirus
format = Vorming
connecting = Ühendamine…
no-signal = Signaal puudub
in-browser = Mängib veebibrauseris
in-browser-text = Siin kuulamiseks vajuta Esita.
no-station = Vali jaam, mida kuulata
station-artwork = Pildi saatis { $station }
picture-choose = Vali pilt…
picture-remove = Eemalda pilt

# Finding stations
scan-start = Otsi jaamu
scan-again = Otsi uuesti
scan-cancel = Loobu
scan-channel = Otsitakse kanalilt { $channel }…
scan-found = { $count ->
    [one] Leitud { $count } jaam
   *[other] Leitud { $count } jaama
}
station-count = { $count ->
    [one] { $count } jaam
   *[other] { $count } jaama
}
search-stations = Otsi jaamade seast
search-empty = Otsingule ei vasta ükski jaam.
welcome-title = Tere tulemast DABoxide’i
welcome-text = Ühenda RTL-SDR-pulk koos antenniga ja lase DABoxide’il leida lähedal olevad jaamad. See võtab minuti või paar.

# Reception
signal-good = Hea vastuvõtt
signal-good-text = Kõik jõuab selgelt kohale.
signal-fair = Rahuldav vastuvõtt
signal-fair-text = Võib esineda lühikesi katkestusi. Abi võib olla antenni nihutamisest.
signal-poor = Halb vastuvõtt
signal-poor-text = Pane antenn püstiselt akna lähedale, eemale arvutist ja muust elektroonikast.
signal-none = Vastuvõtt puudub
signal-idle-text = Pane jaam mängima, et näha, kui hästi see levib. Seejärel liiguta antenni ja jälgi näidikut.
signal-snr = Signaali ja müra suhe
signal-intact = Veatult vastu võetud heli
signal-level = Sisendi tase
signal-gain = Tuuneri võimendus
signal-offset = Sageduse hälve
signal-tuner = Tuuner
signal-multiplex = Multipleks
signal-protection = Veakaitse

# Receiver
receiver = Vastuvõtja
receiver-connected = RTL-SDR ühendatud
receiver-disconnected = Ühtegi vastuvõtjat pole ühendatud

# Settings
automatic = Automaatne
settings-general = Üldine
language = Keel
appearance = Välimus
appearance-light = Hele
appearance-dark = Tume
keep-playing = Jätka esitamist, kui aken suletakse
online-logos = Otsi puuduvaid jaamade logosid võrgust
online-logos-text = Kasutab RadioDNS-i, ringhäälingute enda kataloogi. Kõik muu töötab internetita.
receiver-network = Võrguvastuvõtja
receiver-address = Aadress
receiver-address-hint = rtl_tcp-serveri aadress, näiteks 192.168.1.20:1234

# Web server
web-server = Veebiserver
web-text = Kuula ja juhi raadiot veebibrauseris.
web-port = Port
web-access = Kättesaadav
web-access-local = Ainult selles arvutis
web-access-network = Koduvõrgus
web-password = Parool
web-password-hint = Valikuline
web-open = Ava veebileht
web-running = Töötab aadressil { $address }
web-port-busy = Porti { $port } kasutab teine programm. Vali mõni muu.
web-port-reserved = Port { $port } nõuab administraatori õigusi. Vali port vahemikus 1024 kuni 65535.
web-failed = Veebiserverit ei saanud käivitada.
web-open-warning = Ilma paroolita saavad raadiot juhtida kõik sinu võrgus.

# Web page
web-sign-in = Logi sisse
web-wrong-password = Parool ei ole õige.
web-on-computer = Mängib arvutis. Siin kuulamiseks vajuta Esita.
web-elsewhere = Mängib teises brauseris. Kaasa kuulamiseks vajuta Esita.
web-disconnected = Ühendus DABoxide’iga katkes. Proovitakse uuesti…

# About
about = Teave
about-text = Digiraadio sinu arvutis
about-author = autor: { $name }
about-version = Versioon { $version }
about-licence = Tasuta ja avatud lähtekoodiga, Mozilla Public License 2.0 litsentsiga
about-source = Lähtekood
about-report = Teata probleemist
about-licences = Avatud lähtekoodi litsentsid

# Menus and tray
menu-main = Peamenüü
menu-about = DABoxide’i teave
menu-settings = Seaded…
menu-show = Näita DABoxide’i
menu-hide = Peida DABoxide
menu-hide-others = Peida muud
menu-show-all = Näita kõiki
menu-quit = Välju DABoxide’ist
menu-edit = Redigeeri
menu-cut = Lõika
menu-copy = Kopeeri
menu-paste = Kleebi
menu-select-all = Vali kõik
menu-playback = Esitus
menu-window = Aken
menu-close = Sulge
menu-minimise = Minimeeri
background-title = DABoxide töötab edasi
background-menu-bar = Uuesti avamiseks klõpsa selle ikoonil menüüribal.
background-taskbar = Uuesti avamiseks klõpsa selle ikoonil tegumiriba nurgas.
background-desktop = Ava see uuesti oma rakenduste hulgast.

# Problems
retry = Proovi uuesti
problem-no-receiver = Raadiopulka ei leitud
problem-no-receiver-text = Ühenda selle arvutiga RTL-SDR-pulk. DABoxide jätkab ise.
problem-receiver-busy = Raadiopulk on kasutusel
problem-receiver-busy-text = Sulge teised raadioprogrammid ja proovi uuesti.
problem-permission = Raadiopulk vajab luba
problem-permission-text = Linux ei luba sul seda pulka veel kasutada. DABoxide saab selle ühe korraga seadistada. Pärast eemalda pulk ja ühenda see uuesti.
problem-permission-action = Luba juurdepääs
problem-permission-failed = Juurdepääsu ei saanud seadistada
problem-permission-failed-text = Sisesta selle asemel need käsud terminalis ja ühenda pulk uuesti.
problem-driver-missing = Raadiopulk vajab draiverit
problem-driver-missing-text = Windowsis on sobiv draiver juba olemas. DABoxide saab selle pulga jaoks seadistada. Windows küsib enne sinult luba.
problem-driver-missing-action = Seadista draiver
problem-unknown-tuner = Seda raadiopulka ei toetata
problem-unknown-tuner-text = DABoxide ei tunne selle pulga tuunerikiipi.
problem-receiver-lost = Raadiopulk eemaldati
problem-receiver-lost-text = Ühenda see uuesti. DABoxide jätkab ise.
problem-network-receiver = Võrguvastuvõtja ei vasta
problem-network-receiver-text = Kontrolli, kas see töötab ja kas selle aadress seadetes on õige.
problem-installation = DABoxide ei ole täielikult paigaldatud
problem-installation-text = Raadiopulgaga suhtlev osa on puudu. Paigalda DABoxide uuesti.
problem-audio-output = Heliväljund puudub
problem-audio-output-text = Ühenda kõlarid või kõrvaklapid või kontrolli arvuti heliseadeid.
problem-nothing-found = Jaamu ei leitud
problem-nothing-found-text = Kontrolli, kas antenn on ühendatud, pane see püstiselt akna lähedale ja otsi uuesti.
problem-no-signal = Seda jaama ei saa praegu vastu võtta
problem-no-signal-text = Proovi antenni liigutada. DABoxide jätkab, kui signaal taastub.

# Driver guide (Windows)
driver-failed = Draiverit ei saanud automaatselt seadistada
driver-step-download = Laadi Zadig selle veebilehelt alla ja ava see.
driver-step-list = Vali Zadigis „Options“ ja seejärel „List All Devices“.
driver-step-choose = Vali loendist „Bulk-In, Interface (Interface 0)“. Mõni pulk on loendis nimega „RTL2832U“.
driver-step-install = Kontrolli, et paremal oleks WinUSB, ja vali siis „Replace Driver“ või „Install Driver“.
driver-open = Ava Zadigi veebileht

# Command line
cli-no-stations = Jaamu veel pole. Otsi need esmalt käsuga: daboxide-cli scan
cli-unknown-station = Jaama nimega „{ $name }“ pole olemas.
cli-stop-hint = Peatamiseks vajuta Ctrl+C.
