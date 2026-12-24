# Navigation
nav-radio = Radio
nav-stations = Stations
nav-signal = Signal
nav-settings = Réglages

# Player
recent-stations = Récentes
your-stations = Vos stations
your-stations-empty = Touchez le cœur d’une station pour la garder ici.
play = Lecture
stop = Arrêter
previous-station = Station précédente
next-station = Station suivante
favourite-add = Ajouter à vos stations
favourite-remove = Retirer de vos stations
volume = Volume
mute = Couper le son
unmute = Rétablir le son
channel = Canal
frequency = Fréquence
bitrate = Débit
format = Format
connecting = Connexion…
no-signal = Aucun signal
in-browser = Lecture dans un navigateur web
in-browser-text = Appuyez sur Lecture pour écouter ici.
no-station = Choisissez une station à écouter
station-artwork = Image envoyée par { $station }
picture-choose = Choisir une image…
picture-remove = Supprimer l’image

# Finding stations
scan-start = Rechercher des stations
scan-again = Relancer la recherche
scan-cancel = Annuler
scan-channel = Recherche sur le canal { $channel }…
scan-found = { $count ->
    [one] { $count } station trouvée
   *[other] { $count } stations trouvées
}
station-count = { $count ->
    [one] { $count } station
   *[other] { $count } stations
}
search-stations = Rechercher une station
search-empty = Aucune station ne correspond à votre recherche.
welcome-title = Bienvenue dans DABoxide
welcome-text = Branchez votre clé RTL-SDR et son antenne, puis laissez DABoxide trouver les stations près de chez vous. Cela prend une à deux minutes.

# Reception
signal-good = Bonne réception
signal-good-text = Tout arrive clairement.
signal-fair = Réception moyenne
signal-fair-text = De courtes coupures sont possibles. Déplacer un peu l’antenne peut aider.
signal-poor = Mauvaise réception
signal-poor-text = Placez l’antenne à la verticale près d’une fenêtre, loin de l’ordinateur et des autres appareils électroniques.
signal-none = Aucune réception
signal-idle-text = Écoutez une station pour voir comment elle est reçue. Déplacez ensuite l’antenne en observant l’indicateur.
signal-snr = Rapport signal/bruit
signal-intact = Son reçu intact
signal-level = Niveau d’entrée
signal-gain = Gain du tuner
signal-offset = Décalage de fréquence
signal-tuner = Tuner
signal-multiplex = Multiplex
signal-protection = Protection contre les erreurs

# Receiver
receiver = Récepteur
receiver-connected = RTL-SDR connecté
receiver-disconnected = Aucun récepteur connecté

# Settings
automatic = Automatique
settings-general = Général
language = Langue
appearance = Apparence
appearance-light = Clair
appearance-dark = Sombre
keep-playing = Continuer la lecture quand la fenêtre est fermée
online-logos = Chercher en ligne les logos manquants
online-logos-text = Utilise RadioDNS, l’annuaire des radiodiffuseurs. Tout le reste fonctionne sans Internet.
receiver-network = Récepteur réseau
receiver-address = Adresse
receiver-address-hint = L’adresse d’un serveur rtl_tcp, par exemple 192.168.1.20:1234

# Web server
web-server = Serveur web
web-text = Écouter et commander la radio dans un navigateur web.
web-port = Port
web-access = Accessible depuis
web-access-local = Cet ordinateur uniquement
web-access-network = Réseau domestique
web-password = Mot de passe
web-password-hint = Facultatif
web-open = Ouvrir la page web
web-running = Actif à l’adresse { $address }
web-port-busy = Un autre programme utilise le port { $port }. Choisissez-en un autre.
web-port-reserved = Le port { $port } exige des droits d’administrateur. Choisissez-en un entre 1024 et 65535.
web-failed = Le serveur web n’a pas pu démarrer.
web-open-warning = Sans mot de passe, toute personne sur votre réseau peut commander la radio.

# Web page
web-sign-in = Se connecter
web-wrong-password = Ce mot de passe est incorrect.
web-on-computer = Lecture sur l’ordinateur. Appuyez sur Lecture pour écouter ici.
web-elsewhere = Lecture dans un autre navigateur. Appuyez sur Lecture pour écouter aussi.
web-disconnected = Connexion à DABoxide perdue. Nouvelle tentative…

# About
about = À propos
about-text = La radio numérique sur votre ordinateur
about-author = par { $name }
about-version = Version { $version }
about-licence = Libre et gratuit, sous licence Mozilla Public License 2.0
about-source = Code source
about-report = Signaler un problème
about-licences = Licences open source

# Menus and tray
menu-main = Menu principal
menu-about = À propos de DABoxide
menu-settings = Réglages…
menu-show = Afficher DABoxide
menu-hide = Masquer DABoxide
menu-hide-others = Masquer les autres
menu-show-all = Tout afficher
menu-quit = Quitter DABoxide
menu-edit = Édition
menu-cut = Couper
menu-copy = Copier
menu-paste = Coller
menu-select-all = Tout sélectionner
menu-playback = Lecture
menu-window = Fenêtre
menu-close = Fermer
menu-minimise = Réduire
background-title = DABoxide est toujours ouvert
background-menu-bar = Cliquez sur son icône dans la barre des menus pour le rouvrir.
background-taskbar = Cliquez sur son icône dans le coin de la barre des tâches pour le rouvrir.
background-desktop = Rouvrez-le depuis vos applications.

# Problems
retry = Réessayer
problem-no-receiver = Aucune clé radio trouvée
problem-no-receiver-text = Branchez une clé RTL-SDR sur cet ordinateur. DABoxide reprendra tout seul.
problem-receiver-busy = La clé radio est déjà utilisée
problem-receiver-busy-text = Fermez les autres programmes de radio, puis réessayez.
problem-permission = La clé radio a besoin d’une autorisation
problem-permission-text = Linux ne vous permet pas encore d’utiliser cette clé. DABoxide peut régler cela une fois pour toutes. Débranchez ensuite la clé, puis rebranchez-la.
problem-permission-action = Autoriser l’accès
problem-permission-failed = L’accès n’a pas pu être configuré
problem-permission-failed-text = Saisissez plutôt ces commandes dans un terminal, puis rebranchez la clé.
problem-driver-missing = La clé radio a besoin d’un pilote
problem-driver-missing-text = Windows en fournit déjà un qui convient. DABoxide peut l’installer pour cette clé. Windows vous demandera d’abord votre autorisation.
problem-driver-missing-action = Installer le pilote
problem-unknown-tuner = Cette clé radio n’est pas prise en charge
problem-unknown-tuner-text = DABoxide ne connaît pas la puce tuner de cette clé.
problem-receiver-lost = La clé radio a été débranchée
problem-receiver-lost-text = Rebranchez-la. DABoxide reprendra tout seul.
problem-network-receiver = Le récepteur réseau ne répond pas
problem-network-receiver-text = Vérifiez qu’il fonctionne et que son adresse dans les réglages est correcte.
problem-installation = L’installation de DABoxide est incomplète
problem-installation-text = L’élément qui communique avec la clé radio est absent. Veuillez réinstaller DABoxide.
problem-audio-output = Aucune sortie audio
problem-audio-output-text = Branchez des haut-parleurs ou un casque, ou vérifiez les réglages audio de cet ordinateur.
problem-nothing-found = Aucune station trouvée
problem-nothing-found-text = Vérifiez que l’antenne est branchée, placez-la à la verticale près d’une fenêtre, puis relancez la recherche.
problem-no-signal = Cette station ne peut pas être reçue pour le moment
problem-no-signal-text = Essayez de déplacer l’antenne. DABoxide reprendra dès le retour du signal.

# Driver guide (Windows)
driver-failed = Le pilote n’a pas pu être installé automatiquement
driver-step-download = Téléchargez Zadig depuis son site web et ouvrez-le.
driver-step-list = Dans Zadig, choisissez « Options », puis « List All Devices ».
driver-step-choose = Choisissez « Bulk-In, Interface (Interface 0) » dans la liste. Certaines clés y figurent sous le nom « RTL2832U ».
driver-step-install = Vérifiez que WinUSB est affiché à droite, puis choisissez « Replace Driver » ou « Install Driver ».
driver-open = Ouvrir le site web de Zadig

# Command line
cli-no-stations = Aucune station pour l’instant. Recherchez-les d’abord avec : daboxide-cli scan
cli-unknown-station = Aucune station ne s’appelle « { $name } ».
cli-stop-hint = Appuyez sur Ctrl+C pour arrêter.
