# Navigation
nav-radio = Rádio
nav-stations = Stanice
nav-signal = Signál
nav-settings = Nastavení

# Player
recent-stations = Nedávné
your-stations = Vaše stanice
your-stations-empty = Klepnutím na srdce u stanice si ji sem uložíte.
play = Přehrát
stop = Zastavit
previous-station = Předchozí stanice
next-station = Další stanice
favourite-add = Přidat k vašim stanicím
favourite-remove = Odebrat z vašich stanic
volume = Hlasitost
mute = Ztlumit
unmute = Zrušit ztlumení
channel = Kanál
frequency = Frekvence
bitrate = Datový tok
format = Formát
connecting = Připojování…
no-signal = Žádný signál
in-browser = Přehrává se ve webovém prohlížeči
in-browser-text = Stisknutím Přehrát budete poslouchat zde.
no-station = Vyberte stanici k poslechu
station-artwork = Obrázek vysílaný stanicí { $station }
picture-choose = Vybrat obrázek…
picture-remove = Odebrat obrázek

# Finding stations
scan-start = Najít stanice
scan-again = Hledat znovu
scan-cancel = Zrušit
scan-channel = Prohledává se kanál { $channel }…
scan-found = { $count ->
    [one] Nalezena { $count } stanice
    [few] Nalezeny { $count } stanice
   *[other] Nalezeno { $count } stanic
}
station-count = { $count ->
    [one] { $count } stanice
    [few] { $count } stanice
   *[other] { $count } stanic
}
search-stations = Hledat stanice
search-empty = Hledání neodpovídá žádná stanice.
welcome-title = Vítá vás DABoxide
welcome-text = Připojte USB přijímač RTL-SDR s anténou a nechte DABoxide najít stanice ve vašem okolí. Potrvá to minutu nebo dvě.

# Reception
signal-good = Dobrý příjem
signal-good-text = Vše přichází čistě.
signal-fair = Průměrný příjem
signal-fair-text = Mohou nastat krátké výpadky. Může pomoci anténu trochu posunout.
signal-poor = Špatný příjem
signal-poor-text = Postavte anténu svisle k oknu, dál od počítače a další elektroniky.
signal-none = Žádný příjem
signal-idle-text = Spusťte stanici a uvidíte, jak dobře ji přijímáte. Pak hýbejte anténou a sledujte ukazatel.
signal-snr = Odstup signálu od šumu
signal-intact = Zvuk přijatý bez chyb
signal-level = Vstupní úroveň
signal-gain = Zesílení tuneru
signal-offset = Odchylka frekvence
signal-tuner = Tuner
signal-multiplex = Multiplex
signal-protection = Ochrana proti chybám

# Receiver
receiver = Přijímač
receiver-connected = RTL-SDR připojen
receiver-disconnected = Není připojen žádný přijímač

# Settings
automatic = Automaticky
settings-general = Obecné
language = Jazyk
appearance = Vzhled
appearance-light = Světlý
appearance-dark = Tmavý
keep-playing = Pokračovat v přehrávání po zavření okna
online-logos = Hledat chybějící loga stanic na internetu
online-logos-text = Používá RadioDNS, vlastní adresář vysílatelů. Vše ostatní funguje bez internetu.
receiver-network = Síťový přijímač
receiver-address = Adresa
receiver-address-hint = Adresa serveru rtl_tcp, například 192.168.1.20:1234

# Web server
web-server = Webový server
web-text = Poslouchejte a ovládejte rádio ve webovém prohlížeči.
web-port = Port
web-access = Dostupné na
web-access-local = Pouze tento počítač
web-access-network = Domácí síť
web-password = Heslo
web-password-hint = Nepovinné
web-open = Otevřít webovou stránku
web-running = Běží na adrese { $address }
web-port-busy = Port { $port } používá jiný program. Zvolte jiný.
web-port-reserved = Port { $port } vyžaduje práva správce. Zvolte port od 1024 do 65535.
web-failed = Webový server se nepodařilo spustit.
web-open-warning = Bez hesla může rádio ovládat kdokoli ve vaší síti.

# Web page
web-sign-in = Přihlásit se
web-wrong-password = Heslo není správné.
web-on-computer = Přehrává se na počítači. Stisknutím Přehrát budete poslouchat zde.
web-elsewhere = Přehrává se v jiném prohlížeči. Stisknutím Přehrát se přidáte.
web-disconnected = Spojení s DABoxide se přerušilo. Zkouší se znovu…

# About
about = O aplikaci
about-text = Digitální rádio pro váš počítač
about-author = autor: { $name }
about-version = Verze { $version }
about-licence = Zdarma a s otevřeným kódem, pod licencí Mozilla Public License 2.0
about-source = Zdrojový kód
about-report = Nahlásit problém
about-licences = Licence otevřeného softwaru

# Menus and tray
menu-main = Hlavní nabídka
menu-about = O aplikaci DABoxide
menu-settings = Nastavení…
menu-show = Zobrazit DABoxide
menu-hide = Skrýt DABoxide
menu-hide-others = Skrýt ostatní
menu-show-all = Zobrazit vše
menu-quit = Ukončit DABoxide
menu-edit = Úpravy
menu-cut = Vyjmout
menu-copy = Kopírovat
menu-paste = Vložit
menu-select-all = Vybrat vše
menu-playback = Přehrávání
menu-window = Okno
menu-close = Zavřít
menu-minimise = Minimalizovat
background-title = DABoxide stále běží
background-menu-bar = Znovu ho otevřete kliknutím na ikonu v řádku nabídek.
background-taskbar = Znovu ho otevřete kliknutím na ikonu v rohu hlavního panelu.
background-desktop = Znovu ho otevřete ze svých aplikací.

# Problems
retry = Zkusit znovu
problem-no-receiver = Nebyl nalezen žádný USB přijímač
problem-no-receiver-text = Připojte k tomuto počítači USB přijímač RTL-SDR. DABoxide bude pokračovat sám.
problem-receiver-busy = USB přijímač se už používá
problem-receiver-busy-text = Zavřete ostatní programy pro rádio a zkuste to znovu.
problem-permission = USB přijímač potřebuje oprávnění
problem-permission-text = Linux vám zatím nedovoluje tento přijímač používat. DABoxide to může jednou provždy nastavit. Potom přijímač odpojte a znovu připojte.
problem-permission-action = Povolit přístup
problem-permission-failed = Přístup se nepodařilo nastavit
problem-permission-failed-text = Zadejte místo toho tyto příkazy v terminálu a přijímač znovu připojte.
problem-driver-missing = USB přijímač potřebuje ovladač
problem-driver-missing-text = Windows už vhodný ovladač obsahuje. DABoxide ho může pro tento přijímač nastavit. Windows vás nejdřív požádá o svolení.
problem-driver-missing-action = Nastavit ovladač
problem-unknown-tuner = Tento USB přijímač není podporován
problem-unknown-tuner-text = DABoxide nezná čip tuneru v tomto přijímači.
problem-receiver-lost = USB přijímač byl odpojen
problem-receiver-lost-text = Znovu ho připojte. DABoxide bude pokračovat sám.
problem-network-receiver = Síťový přijímač neodpovídá
problem-network-receiver-text = Zkontrolujte, zda běží a zda je jeho adresa v nastavení správná.
problem-installation = DABoxide není úplně nainstalován
problem-installation-text = Chybí část, která komunikuje s USB přijímačem. Nainstalujte DABoxide znovu.
problem-audio-output = Žádný zvukový výstup
problem-audio-output-text = Připojte reproduktory nebo sluchátka, případně zkontrolujte nastavení zvuku v počítači.
problem-nothing-found = Nebyly nalezeny žádné stanice
problem-nothing-found-text = Zkontrolujte, zda je anténa připojená, postavte ji svisle k oknu a hledejte znovu.
problem-no-signal = Tuto stanici teď nelze přijímat
problem-no-signal-text = Zkuste pohnout anténou. DABoxide bude pokračovat, až se signál vrátí.

# Driver guide (Windows)
driver-failed = Ovladač se nepodařilo nastavit automaticky
driver-step-download = Stáhněte si program Zadig z jeho webu a otevřete ho.
driver-step-list = V programu Zadig zvolte „Options“ a pak „List All Devices“.
driver-step-choose = Vyberte v seznamu „Bulk-In, Interface (Interface 0)“. Některé přijímače jsou uvedeny jako „RTL2832U“.
driver-step-install = Zkontrolujte, že je vpravo uvedeno WinUSB, a zvolte „Replace Driver“ nebo „Install Driver“.
driver-open = Otevřít web programu Zadig

# Command line
cli-no-stations = Zatím žádné stanice. Nejdřív je vyhledejte: daboxide-cli scan
cli-unknown-station = Stanice „{ $name }“ neexistuje.
cli-stop-hint = Ukončíte stisknutím Ctrl+C.
