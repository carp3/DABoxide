# Navigation
nav-radio = Radio
nav-stations = Stazioni
nav-signal = Segnale
nav-settings = Impostazioni

# Player
recent-stations = Recenti
your-stations = Le tue stazioni
your-stations-empty = Tocca il cuore di una stazione per tenerla qui.
play = Riproduci
stop = Ferma
previous-station = Stazione precedente
next-station = Stazione successiva
favourite-add = Aggiungi alle tue stazioni
favourite-remove = Rimuovi dalle tue stazioni
volume = Volume
mute = Disattiva audio
unmute = Riattiva audio
channel = Canale
frequency = Frequenza
bitrate = Bitrate
format = Formato
connecting = Connessione…
no-signal = Nessun segnale
in-browser = In riproduzione in un browser web
in-browser-text = Premi Riproduci per ascoltare qui.
no-station = Scegli una stazione da ascoltare
station-artwork = Immagine inviata da { $station }
picture-choose = Scegli immagine…
picture-remove = Rimuovi immagine

# Finding stations
scan-start = Trova stazioni
scan-again = Cerca di nuovo
scan-cancel = Annulla
scan-channel = Ricerca sul canale { $channel }…
scan-found = { $count ->
    [one] { $count } stazione trovata
   *[other] { $count } stazioni trovate
}
station-count = { $count ->
    [one] { $count } stazione
   *[other] { $count } stazioni
}
search-stations = Cerca stazioni
search-empty = Nessuna stazione corrisponde alla ricerca.
welcome-title = Ti diamo il benvenuto in DABoxide
welcome-text = Collega la chiavetta RTL-SDR e la sua antenna, poi lascia che DABoxide trovi le stazioni nella tua zona. Ci vogliono uno o due minuti.

# Reception
signal-good = Buona ricezione
signal-good-text = Tutto arriva chiaramente.
signal-fair = Ricezione discreta
signal-fair-text = Sono possibili brevi interruzioni. Spostare un po’ l’antenna può aiutare.
signal-poor = Ricezione scarsa
signal-poor-text = Metti l’antenna in verticale vicino a una finestra, lontano dal computer e da altri dispositivi elettronici.
signal-none = Nessuna ricezione
signal-idle-text = Ascolta una stazione per vedere come viene ricevuta. Poi sposta l’antenna e osserva l’indicatore.
signal-snr = Rapporto segnale/rumore
signal-intact = Audio ricevuto intatto
signal-level = Livello d’ingresso
signal-gain = Guadagno del sintonizzatore
signal-offset = Scostamento di frequenza
signal-tuner = Sintonizzatore
signal-multiplex = Multiplex
signal-protection = Protezione dagli errori

# Receiver
receiver = Ricevitore
receiver-connected = RTL-SDR collegato
receiver-disconnected = Nessun ricevitore collegato

# Settings
automatic = Automatico
settings-general = Generali
language = Lingua
appearance = Aspetto
appearance-light = Chiaro
appearance-dark = Scuro
keep-playing = Continua la riproduzione quando la finestra è chiusa
online-logos = Cerca online i loghi mancanti delle stazioni
online-logos-text = Usa RadioDNS, l’elenco delle emittenti stesse. Tutto il resto funziona senza Internet.
receiver-network = Ricevitore di rete
receiver-address = Indirizzo
receiver-address-hint = L’indirizzo di un server rtl_tcp, ad esempio 192.168.1.20:1234

# Web server
web-server = Server web
web-text = Ascolta e controlla la radio in un browser web.
web-port = Porta
web-access = Disponibile su
web-access-local = Solo questo computer
web-access-network = Rete domestica
web-password = Password
web-password-hint = Facoltativa
web-open = Apri la pagina web
web-running = Attivo all’indirizzo { $address }
web-port-busy = Un altro programma sta usando la porta { $port }. Scegline un’altra.
web-port-reserved = La porta { $port } richiede i diritti di amministratore. Scegline una da 1024 a 65535.
web-failed = Impossibile avviare il server web.
web-open-warning = Senza password, chiunque sulla tua rete può controllare la radio.

# Web page
web-sign-in = Accedi
web-wrong-password = La password non è corretta.
web-on-computer = In riproduzione sul computer. Premi Riproduci per ascoltare qui.
web-elsewhere = In riproduzione in un altro browser. Premi Riproduci per ascoltare anche qui.
web-disconnected = Connessione a DABoxide persa. Nuovo tentativo…

# About
about = Informazioni
about-text = La radio digitale sul tuo computer
about-author = di { $name }
about-version = Versione { $version }
about-licence = Gratuito e open source, con licenza Mozilla Public License 2.0
about-source = Codice sorgente
about-report = Segnala un problema
about-licences = Licenze open source

# Menus and tray
menu-main = Menu principale
menu-about = Informazioni su DABoxide
menu-settings = Impostazioni…
menu-show = Mostra DABoxide
menu-hide = Nascondi DABoxide
menu-hide-others = Nascondi altre
menu-show-all = Mostra tutte
menu-quit = Esci da DABoxide
menu-edit = Modifica
menu-cut = Taglia
menu-copy = Copia
menu-paste = Incolla
menu-select-all = Seleziona tutto
menu-playback = Riproduzione
menu-window = Finestra
menu-close = Chiudi
menu-minimise = Riduci a icona
background-title = DABoxide è ancora in esecuzione
background-menu-bar = Fai clic sulla sua icona nella barra dei menu per riaprirlo.
background-taskbar = Fai clic sulla sua icona nell’angolo della barra delle applicazioni per riaprirlo.
background-desktop = Riaprilo dalle tue applicazioni.

# Problems
retry = Riprova
problem-no-receiver = Nessuna chiavetta radio trovata
problem-no-receiver-text = Collega una chiavetta RTL-SDR a questo computer. DABoxide continuerà da solo.
problem-receiver-busy = La chiavetta radio è già in uso
problem-receiver-busy-text = Chiudi gli altri programmi radio, poi riprova.
problem-permission = La chiavetta radio ha bisogno di un’autorizzazione
problem-permission-text = Linux non ti permette ancora di usare questa chiavetta. DABoxide può sistemare la cosa una volta per tutte. Dopo, scollega la chiavetta e ricollegala.
problem-permission-action = Consenti l’accesso
problem-permission-failed = Impossibile configurare l’accesso
problem-permission-failed-text = Inserisci invece questi comandi in un terminale, poi ricollega la chiavetta.
problem-driver-missing = La chiavetta radio ha bisogno di un driver
problem-driver-missing-text = Windows ne include già uno adatto. DABoxide può installarlo per questa chiavetta. Windows ti chiederà prima l’autorizzazione.
problem-driver-missing-action = Installa driver
problem-unknown-tuner = Questa chiavetta radio non è supportata
problem-unknown-tuner-text = DABoxide non conosce il chip sintonizzatore di questa chiavetta.
problem-receiver-lost = La chiavetta radio è stata scollegata
problem-receiver-lost-text = Ricollegala. DABoxide continuerà da solo.
problem-network-receiver = Il ricevitore di rete non risponde
problem-network-receiver-text = Controlla che sia acceso e che il suo indirizzo nelle impostazioni sia corretto.
problem-installation = DABoxide non è installato completamente
problem-installation-text = Manca una parte che comunica con la chiavetta radio. Installa di nuovo DABoxide.
problem-audio-output = Nessuna uscita audio
problem-audio-output-text = Collega altoparlanti o cuffie, oppure controlla le impostazioni audio di questo computer.
problem-nothing-found = Nessuna stazione trovata
problem-nothing-found-text = Controlla che l’antenna sia collegata, mettila in verticale vicino a una finestra, poi cerca di nuovo.
problem-no-signal = Al momento questa stazione non può essere ricevuta
problem-no-signal-text = Prova a spostare l’antenna. DABoxide continuerà quando torna il segnale.

# Driver guide (Windows)
driver-failed = Impossibile installare il driver automaticamente
driver-step-download = Scarica Zadig dal suo sito web e aprilo.
driver-step-list = In Zadig, scegli “Options” e poi “List All Devices”.
driver-step-choose = Scegli “Bulk-In, Interface (Interface 0)” dall’elenco. Alcune chiavette compaiono invece come “RTL2832U”.
driver-step-install = Controlla che a destra sia indicato WinUSB, poi scegli “Replace Driver” o “Install Driver”.
driver-open = Apri il sito web di Zadig

# Command line
cli-no-stations = Ancora nessuna stazione. Cercale prima con: daboxide-cli scan
cli-unknown-station = Nessuna stazione si chiama “{ $name }”.
cli-stop-hint = Premi Ctrl+C per fermare.
