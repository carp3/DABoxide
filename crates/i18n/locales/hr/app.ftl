# Navigation
nav-radio = Radio
nav-stations = Postaje
nav-signal = Signal
nav-settings = Postavke

# Player
recent-stations = Nedavno
your-stations = Vaše postaje
your-stations-empty = Dodirnite srce uz postaju da biste je sačuvali ovdje.
play = Reproduciraj
stop = Zaustavi
previous-station = Prethodna postaja
next-station = Sljedeća postaja
favourite-add = Dodaj u vaše postaje
favourite-remove = Ukloni iz vaših postaja
volume = Glasnoća
mute = Isključi zvuk
unmute = Uključi zvuk
channel = Kanal
frequency = Frekvencija
bitrate = Brzina prijenosa
format = Format
connecting = Povezivanje…
no-signal = Nema signala
in-browser = Reproducira se u web-pregledniku
in-browser-text = Pritisnite Reproduciraj da biste slušali ovdje.
no-station = Odaberite postaju za slušanje
station-artwork = Slika koju šalje { $station }
picture-choose = Odaberi sliku…
picture-remove = Ukloni sliku

# Finding stations
scan-start = Pronađi postaje
scan-again = Traži ponovno
scan-cancel = Odustani
scan-channel = Pretražuje se kanal { $channel }…
scan-found = { $count ->
    [one] Pronađena { $count } postaja
    [few] Pronađene { $count } postaje
   *[other] Pronađeno { $count } postaja
}
station-count = { $count ->
    [one] { $count } postaja
    [few] { $count } postaje
   *[other] { $count } postaja
}
search-stations = Traži postaje
search-empty = Nijedna postaja ne odgovara pretrazi.
welcome-title = Dobro došli u DABoxide
welcome-text = Priključite USB prijamnik RTL-SDR i njegovu antenu, a DABoxide će pronaći postaje u vašoj blizini. To traje minutu ili dvije.

# Reception
signal-good = Dobar prijam
signal-good-text = Sve stiže jasno.
signal-fair = Osrednji prijam
signal-fair-text = Mogući su kratki prekidi. Može pomoći ako malo pomaknete antenu.
signal-poor = Slab prijam
signal-poor-text = Postavite antenu uspravno uz prozor, dalje od računala i druge elektronike.
signal-none = Nema prijama
signal-idle-text = Pokrenite postaju da vidite kako se prima. Zatim pomičite antenu i pratite pokazivač.
signal-snr = Omjer signala i šuma
signal-intact = Zvuk primljen bez pogrešaka
signal-level = Ulazna razina
signal-gain = Pojačanje tunera
signal-offset = Odstupanje frekvencije
signal-tuner = Tuner
signal-multiplex = Multipleks
signal-protection = Zaštita od pogrešaka

# Receiver
receiver = Prijamnik
receiver-connected = RTL-SDR je priključen
receiver-disconnected = Nijedan prijamnik nije priključen

# Settings
automatic = Automatski
settings-general = Općenito
language = Jezik
appearance = Izgled
appearance-light = Svijetlo
appearance-dark = Tamno
keep-playing = Nastavi reprodukciju kada se prozor zatvori
online-logos = Potraži logotipe postaja koji nedostaju na internetu
online-logos-text = Koristi RadioDNS, imenik samih radijskih postaja. Sve ostalo radi bez interneta.
receiver-network = Mrežni prijamnik
receiver-address = Adresa
receiver-address-hint = Adresa poslužitelja rtl_tcp, na primjer 192.168.1.20:1234

# Web server
web-server = Web-poslužitelj
web-text = Slušajte radio i upravljajte njime u web-pregledniku.
web-port = Priključak
web-access = Dostupno na
web-access-local = Samo ovo računalo
web-access-network = Kućna mreža
web-password = Lozinka
web-password-hint = Neobavezno
web-open = Otvori web-stranicu
web-running = Radi na adresi { $address }
web-port-busy = Drugi program koristi priključak { $port }. Odaberite neki drugi.
web-port-reserved = Za priključak { $port } potrebna su administratorska prava. Odaberite jedan od 1024 do 65535.
web-failed = Web-poslužitelj se nije mogao pokrenuti.
web-open-warning = Bez lozinke svatko na vašoj mreži može upravljati radiom.

# Web page
web-sign-in = Prijava
web-wrong-password = Lozinka nije točna.
web-on-computer = Reproducira se na računalu. Pritisnite Reproduciraj da biste slušali ovdje.
web-elsewhere = Reproducira se u drugom pregledniku. Pritisnite Reproduciraj da biste se pridružili.
web-disconnected = Izgubljena je veza s programom DABoxide. Pokušava se ponovno…

# About
about = O programu
about-text = Digitalni radio za vaše računalo
about-author = autor: { $name }
about-version = Verzija { $version }
about-licence = Besplatno i otvorenog koda, uz licencu Mozilla Public License 2.0
about-source = Izvorni kod
about-report = Prijavi problem
about-licences = Licence otvorenog koda

# Menus and tray
menu-main = Glavni izbornik
menu-about = O programu DABoxide
menu-settings = Postavke…
menu-show = Prikaži DABoxide
menu-hide = Sakrij DABoxide
menu-hide-others = Sakrij ostale
menu-show-all = Prikaži sve
menu-quit = Zatvori DABoxide
menu-edit = Uređivanje
menu-cut = Izreži
menu-copy = Kopiraj
menu-paste = Zalijepi
menu-select-all = Odaberi sve
menu-playback = Reprodukcija
menu-window = Prozor
menu-close = Zatvori
menu-minimise = Smanji
background-title = DABoxide i dalje radi
background-menu-bar = Kliknite ikonu na traci izbornika da biste ga ponovno otvorili.
background-taskbar = Kliknite ikonu u kutu programske trake da biste ga ponovno otvorili.
background-desktop = Ponovno ga otvorite među svojim aplikacijama.

# Problems
retry = Pokušaj ponovno
problem-no-receiver = USB prijamnik nije pronađen
problem-no-receiver-text = Priključite USB prijamnik RTL-SDR na ovo računalo. DABoxide će sam nastaviti.
problem-receiver-busy = USB prijamnik se već koristi
problem-receiver-busy-text = Zatvorite druge radijske programe i pokušajte ponovno.
problem-permission = USB prijamniku treba dopuštenje
problem-permission-text = Linux vam još ne dopušta korištenje ovog prijamnika. DABoxide to može jednom zauvijek postaviti. Nakon toga isključite prijamnik i ponovno ga priključite.
problem-permission-action = Dopusti pristup
problem-permission-failed = Pristup se nije mogao postaviti
problem-permission-failed-text = Umjesto toga unesite ove naredbe u terminal i ponovno priključite prijamnik.
problem-driver-missing = USB prijamniku treba upravljački program
problem-driver-missing-text = Windows već ima odgovarajući. DABoxide ga može postaviti za ovaj prijamnik. Windows će vas najprije pitati za dopuštenje.
problem-driver-missing-action = Postavi upravljački program
problem-unknown-tuner = Ovaj USB prijamnik nije podržan
problem-unknown-tuner-text = DABoxide ne poznaje čip tunera u ovom prijamniku.
problem-receiver-lost = USB prijamnik je isključen
problem-receiver-lost-text = Ponovno ga priključite. DABoxide će sam nastaviti.
problem-network-receiver = Mrežni prijamnik ne odgovara
problem-network-receiver-text = Provjerite radi li i je li njegova adresa u postavkama točna.
problem-installation = DABoxide nije potpuno instaliran
problem-installation-text = Nedostaje dio koji komunicira s USB prijamnikom. Ponovno instalirajte DABoxide.
problem-audio-output = Nema izlaza zvuka
problem-audio-output-text = Priključite zvučnike ili slušalice ili provjerite postavke zvuka na računalu.
problem-nothing-found = Nije pronađena nijedna postaja
problem-nothing-found-text = Provjerite je li antena priključena, postavite je uspravno uz prozor i tražite ponovno.
problem-no-signal = Ova se postaja trenutačno ne može primati
problem-no-signal-text = Pokušajte pomaknuti antenu. DABoxide će nastaviti kada se signal vrati.

# Driver guide (Windows)
driver-failed = Upravljački program nije se mogao automatski postaviti
driver-step-download = Preuzmite Zadig s njegova web-mjesta i otvorite ga.
driver-step-list = U programu Zadig odaberite „Options”, a zatim „List All Devices”.
driver-step-choose = Na popisu odaberite „Bulk-In, Interface (Interface 0)”. Neki su prijamnici navedeni kao „RTL2832U”.
driver-step-install = Provjerite piše li desno WinUSB, a zatim odaberite „Replace Driver” ili „Install Driver”.
driver-open = Otvori web-mjesto Zadig

# Command line
cli-no-stations = Još nema postaja. Najprije ih potražite naredbom: daboxide-cli scan
cli-unknown-station = Ne postoji postaja pod nazivom „{ $name }”.
cli-stop-hint = Pritisnite Ctrl+C za prekid.
