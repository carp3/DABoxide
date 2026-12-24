# Navigation
nav-radio = Radio
nav-stations = Postaje
nav-signal = Signal
nav-settings = Nastavitve

# Player
recent-stations = Nedavno
your-stations = Vaše postaje
your-stations-empty = Tapnite srce pri postaji, da jo shranite tukaj.
play = Predvajaj
stop = Ustavi
previous-station = Prejšnja postaja
next-station = Naslednja postaja
favourite-add = Dodaj med vaše postaje
favourite-remove = Odstrani iz vaših postaj
volume = Glasnost
mute = Izklopi zvok
unmute = Vklopi zvok
channel = Kanal
frequency = Frekvenca
bitrate = Bitna hitrost
format = Oblika
connecting = Povezovanje…
no-signal = Ni signala
in-browser = Predvaja se v spletnem brskalniku
in-browser-text = Pritisnite Predvajaj, če želite poslušati tukaj.
no-station = Izberite postajo za poslušanje
station-artwork = Slika, ki jo oddaja { $station }
picture-choose = Izberi sliko…
picture-remove = Odstrani sliko

# Finding stations
scan-start = Poišči postaje
scan-again = Išči znova
scan-cancel = Prekliči
scan-channel = Iskanje na kanalu { $channel }…
scan-found = { $count ->
    [one] Najdena { $count } postaja
    [two] Najdeni { $count } postaji
    [few] Najdene { $count } postaje
   *[other] Najdenih { $count } postaj
}
station-count = { $count ->
    [one] { $count } postaja
    [two] { $count } postaji
    [few] { $count } postaje
   *[other] { $count } postaj
}
search-stations = Išči postaje
search-empty = Nobena postaja ne ustreza iskanju.
welcome-title = Dobrodošli v DABoxide
welcome-text = Priključite USB-sprejemnik RTL-SDR in njegovo anteno, nato pa naj DABoxide poišče postaje v vaši bližini. To traja minuto ali dve.

# Reception
signal-good = Dober sprejem
signal-good-text = Vse prihaja jasno.
signal-fair = Zadovoljiv sprejem
signal-fair-text = Možne so kratke prekinitve. Pomaga lahko že majhen premik antene.
signal-poor = Slab sprejem
signal-poor-text = Postavite anteno pokonci k oknu, stran od računalnika in drugih elektronskih naprav.
signal-none = Ni sprejema
signal-idle-text = Predvajajte postajo, da vidite, kako dober je sprejem. Nato premikajte anteno in spremljajte merilnik.
signal-snr = Razmerje med signalom in šumom
signal-intact = Zvok, sprejet brez napak
signal-level = Vhodna raven
signal-gain = Ojačenje sprejemnika
signal-offset = Odstopanje frekvence
signal-tuner = Čip sprejemnika
signal-multiplex = Multipleks
signal-protection = Zaščita pred napakami

# Receiver
receiver = Sprejemnik
receiver-connected = RTL-SDR je priključen
receiver-disconnected = Sprejemnik ni priključen

# Settings
automatic = Samodejno
settings-general = Splošno
language = Jezik
appearance = Videz
appearance-light = Svetlo
appearance-dark = Temno
keep-playing = Nadaljuj predvajanje, ko se okno zapre
online-logos = Poišči manjkajoče logotipe postaj v spletu
online-logos-text = Uporablja RadioDNS, imenik samih radijskih postaj. Vse drugo deluje brez interneta.
receiver-network = Omrežni sprejemnik
receiver-address = Naslov
receiver-address-hint = Naslov strežnika rtl_tcp, na primer 192.168.1.20:1234

# Web server
web-server = Spletni strežnik
web-text = Poslušajte in upravljajte radio v spletnem brskalniku.
web-port = Vrata
web-access = Na voljo v
web-access-local = Samo ta računalnik
web-access-network = Domače omrežje
web-password = Geslo
web-password-hint = Neobvezno
web-open = Odpri spletno stran
web-running = Deluje na naslovu { $address }
web-port-busy = Vrata { $port } uporablja drug program. Izberite druga.
web-port-reserved = Vrata { $port } zahtevajo skrbniške pravice. Izberite vrata med 1024 in 65535.
web-failed = Spletnega strežnika ni bilo mogoče zagnati.
web-open-warning = Brez gesla lahko radio upravlja vsakdo v vašem omrežju.

# Web page
web-sign-in = Prijava
web-wrong-password = Geslo ni pravilno.
web-on-computer = Predvaja se na računalniku. Pritisnite Predvajaj, če želite poslušati tukaj.
web-elsewhere = Predvaja se v drugem brskalniku. Pritisnite Predvajaj, da se pridružite.
web-disconnected = Povezava z DABoxide je prekinjena. Poskušam znova…

# About
about = O programu
about-text = Digitalni radio za vaš računalnik
about-author = avtor: { $name }
about-version = Različica { $version }
about-licence = Brezplačno in odprtokodno, z licenco Mozilla Public License 2.0
about-source = Izvorna koda
about-report = Prijavi težavo
about-licences = Odprtokodne licence

# Menus and tray
menu-main = Glavni meni
menu-about = O programu DABoxide
menu-settings = Nastavitve…
menu-show = Pokaži DABoxide
menu-hide = Skrij DABoxide
menu-hide-others = Skrij druge
menu-show-all = Pokaži vse
menu-quit = Zapri DABoxide
menu-edit = Uredi
menu-cut = Izreži
menu-copy = Kopiraj
menu-paste = Prilepi
menu-select-all = Izberi vse
menu-playback = Predvajanje
menu-window = Okno
menu-close = Zapri
menu-minimise = Pomanjšaj
background-title = DABoxide še vedno deluje
background-menu-bar = Znova ga odprete s klikom na ikono v menijski vrstici.
background-taskbar = Znova ga odprete s klikom na ikono v kotu opravilne vrstice.
background-desktop = Znova ga odprite med svojimi programi.

# Problems
retry = Poskusi znova
problem-no-receiver = USB-sprejemnika ni mogoče najti
problem-no-receiver-text = Na ta računalnik priključite USB-sprejemnik RTL-SDR. DABoxide bo sam nadaljeval.
problem-receiver-busy = USB-sprejemnik je že v uporabi
problem-receiver-busy-text = Zaprite druge radijske programe in poskusite znova.
problem-permission = USB-sprejemnik potrebuje dovoljenje
problem-permission-text = Linux vam še ne dovoli uporabe tega sprejemnika. DABoxide lahko to uredi enkrat za vselej. Nato sprejemnik odklopite in ga znova priključite.
problem-permission-action = Dovoli dostop
problem-permission-failed = Dostopa ni bilo mogoče nastaviti
problem-permission-failed-text = Namesto tega vnesite te ukaze v terminal in znova priključite sprejemnik.
problem-driver-missing = USB-sprejemnik potrebuje gonilnik
problem-driver-missing-text = Windows že vsebuje ustreznega. DABoxide ga lahko nastavi za ta sprejemnik. Windows vas bo najprej prosil za dovoljenje.
problem-driver-missing-action = Nastavi gonilnik
problem-unknown-tuner = Ta USB-sprejemnik ni podprt
problem-unknown-tuner-text = DABoxide ne pozna čipa v tem sprejemniku.
problem-receiver-lost = USB-sprejemnik je bil odklopljen
problem-receiver-lost-text = Znova ga priključite. DABoxide bo sam nadaljeval.
problem-network-receiver = Omrežni sprejemnik se ne odziva
problem-network-receiver-text = Preverite, ali deluje in ali je njegov naslov v nastavitvah pravilen.
problem-installation = DABoxide ni v celoti nameščen
problem-installation-text = Manjka del, ki komunicira z USB-sprejemnikom. Znova namestite DABoxide.
problem-audio-output = Ni zvočnega izhoda
problem-audio-output-text = Priključite zvočnike ali slušalke ali preverite zvočne nastavitve računalnika.
problem-nothing-found = Ni najdenih postaj
problem-nothing-found-text = Preverite, ali je antena priključena, postavite jo pokonci k oknu in iščite znova.
problem-no-signal = Te postaje trenutno ni mogoče sprejemati
problem-no-signal-text = Poskusite premakniti anteno. DABoxide bo nadaljeval, ko se signal vrne.

# Driver guide (Windows)
driver-failed = Gonilnika ni bilo mogoče samodejno nastaviti
driver-step-download = Prenesite Zadig z njegovega spletnega mesta in ga odprite.
driver-step-list = V programu Zadig izberite »Options« in nato »List All Devices«.
driver-step-choose = Na seznamu izberite »Bulk-In, Interface (Interface 0)«. Nekateri sprejemniki so navedeni kot »RTL2832U«.
driver-step-install = Preverite, ali je na desni prikazano WinUSB, nato izberite »Replace Driver« ali »Install Driver«.
driver-open = Odpri spletno mesto Zadig

# Command line
cli-no-stations = Postaj še ni. Najprej jih poiščite z ukazom: daboxide-cli scan
cli-unknown-station = Postaja »{ $name }« ne obstaja.
cli-stop-hint = Za konec pritisnite Ctrl+C.
