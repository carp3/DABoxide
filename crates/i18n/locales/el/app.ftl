# Navigation
nav-radio = Ραδιόφωνο
nav-stations = Σταθμοί
nav-signal = Σήμα
nav-settings = Ρυθμίσεις

# Player
recent-stations = Πρόσφατοι
your-stations = Οι σταθμοί σας
your-stations-empty = Πατήστε την καρδιά σε έναν σταθμό για να τον κρατήσετε εδώ.
play = Αναπαραγωγή
stop = Διακοπή
previous-station = Προηγούμενος σταθμός
next-station = Επόμενος σταθμός
favourite-add = Προσθήκη στους σταθμούς σας
favourite-remove = Αφαίρεση από τους σταθμούς σας
volume = Ένταση
mute = Σίγαση
unmute = Κατάργηση σίγασης
channel = Κανάλι
frequency = Συχνότητα
bitrate = Ρυθμός μετάδοσης
format = Μορφή
connecting = Σύνδεση…
no-signal = Δεν υπάρχει σήμα
in-browser = Αναπαραγωγή σε πρόγραμμα περιήγησης
in-browser-text = Πατήστε Αναπαραγωγή για να ακούσετε εδώ.
no-station = Επιλέξτε έναν σταθμό για να ακούσετε
station-artwork = Εικόνα από τον σταθμό { $station }
picture-choose = Επιλογή εικόνας…
picture-remove = Αφαίρεση εικόνας

# Finding stations
scan-start = Εύρεση σταθμών
scan-again = Νέα αναζήτηση
scan-cancel = Ακύρωση
scan-channel = Αναζήτηση στο κανάλι { $channel }…
scan-found = { $count ->
    [one] Βρέθηκε { $count } σταθμός
   *[other] Βρέθηκαν { $count } σταθμοί
}
station-count = { $count ->
    [one] { $count } σταθμός
   *[other] { $count } σταθμοί
}
search-stations = Αναζήτηση σταθμών
search-empty = Κανένας σταθμός δεν ταιριάζει με την αναζήτησή σας.
welcome-title = Καλώς ήρθατε στο DABoxide
welcome-text = Συνδέστε τον δέκτη USB RTL-SDR και την κεραία του και αφήστε το DABoxide να βρει τους σταθμούς της περιοχής σας. Χρειάζονται ένα με δύο λεπτά.

# Reception
signal-good = Καλή λήψη
signal-good-text = Όλα λαμβάνονται καθαρά.
signal-fair = Μέτρια λήψη
signal-fair-text = Μπορεί να υπάρξουν σύντομες διακοπές. Ίσως βοηθήσει μια μικρή μετακίνηση της κεραίας.
signal-poor = Κακή λήψη
signal-poor-text = Στήστε την κεραία όρθια κοντά σε παράθυρο, μακριά από τον υπολογιστή και άλλες ηλεκτρονικές συσκευές.
signal-none = Καμία λήψη
signal-idle-text = Βάλτε έναν σταθμό για να δείτε πόσο καλά λαμβάνεται. Έπειτα μετακινήστε την κεραία και παρακολουθήστε την ένδειξη.
signal-snr = Λόγος σήματος προς θόρυβο
signal-intact = Ήχος που ελήφθη ακέραιος
signal-level = Στάθμη εισόδου
signal-gain = Απολαβή δέκτη
signal-offset = Απόκλιση συχνότητας
signal-tuner = Τσιπ δέκτη
signal-multiplex = Πολυπλέκτης
signal-protection = Προστασία από σφάλματα

# Receiver
receiver = Δέκτης
receiver-connected = Το RTL-SDR είναι συνδεδεμένο
receiver-disconnected = Δεν έχει συνδεθεί δέκτης

# Settings
automatic = Αυτόματα
settings-general = Γενικά
language = Γλώσσα
appearance = Εμφάνιση
appearance-light = Φωτεινή
appearance-dark = Σκούρα
keep-playing = Συνέχιση αναπαραγωγής όταν κλείνει το παράθυρο
online-logos = Αναζήτηση στο διαδίκτυο για λογότυπα που λείπουν
online-logos-text = Χρησιμοποιεί το RadioDNS, τον κατάλογο των ίδιων των σταθμών. Όλα τα άλλα λειτουργούν χωρίς διαδίκτυο.
receiver-network = Δέκτης δικτύου
receiver-address = Διεύθυνση
receiver-address-hint = Η διεύθυνση ενός διακομιστή rtl_tcp, π.χ. 192.168.1.20:1234

# Web server
web-server = Διακομιστής ιστού
web-text = Ακούστε και ελέγξτε το ραδιόφωνο σε ένα πρόγραμμα περιήγησης.
web-port = Θύρα
web-access = Διαθέσιμο σε
web-access-local = Μόνο αυτόν τον υπολογιστή
web-access-network = Οικιακό δίκτυο
web-password = Κωδικός πρόσβασης
web-password-hint = Προαιρετικός
web-open = Άνοιγμα ιστοσελίδας
web-running = Λειτουργεί στη διεύθυνση { $address }
web-port-busy = Ένα άλλο πρόγραμμα χρησιμοποιεί τη θύρα { $port }. Επιλέξτε άλλη.
web-port-reserved = Η θύρα { $port } χρειάζεται δικαιώματα διαχειριστή. Επιλέξτε μία από 1024 έως 65535.
web-failed = Δεν ήταν δυνατή η εκκίνηση του διακομιστή ιστού.
web-open-warning = Χωρίς κωδικό, όλοι στο δίκτυό σας μπορούν να ελέγχουν το ραδιόφωνο.

# Web page
web-sign-in = Σύνδεση
web-wrong-password = Ο κωδικός δεν είναι σωστός.
web-on-computer = Αναπαραγωγή στον υπολογιστή. Πατήστε Αναπαραγωγή για να ακούσετε εδώ.
web-elsewhere = Αναπαραγωγή σε άλλο πρόγραμμα περιήγησης. Πατήστε Αναπαραγωγή για να ακούσετε κι εδώ.
web-disconnected = Χάθηκε η σύνδεση με το DABoxide. Νέα προσπάθεια…

# About
about = Πληροφορίες
about-text = Ψηφιακό ραδιόφωνο για τον υπολογιστή σας
about-author = από { $name }
about-version = Έκδοση { $version }
about-licence = Δωρεάν και ανοιχτού κώδικα, με άδεια Mozilla Public License 2.0
about-source = Πηγαίος κώδικας
about-report = Αναφορά προβλήματος
about-licences = Άδειες ανοιχτού κώδικα

# Menus and tray
menu-main = Κύριο μενού
menu-about = Πληροφορίες για το DABoxide
menu-settings = Ρυθμίσεις…
menu-show = Εμφάνιση DABoxide
menu-hide = Απόκρυψη DABoxide
menu-hide-others = Απόκρυψη άλλων
menu-show-all = Εμφάνιση όλων
menu-quit = Τερματισμός DABoxide
menu-edit = Επεξεργασία
menu-cut = Αποκοπή
menu-copy = Αντιγραφή
menu-paste = Επικόλληση
menu-select-all = Επιλογή όλων
menu-playback = Αναπαραγωγή
menu-window = Παράθυρο
menu-close = Κλείσιμο
menu-minimise = Ελαχιστοποίηση
background-title = Το DABoxide εξακολουθεί να λειτουργεί
background-menu-bar = Κάντε κλικ στο εικονίδιό του στη γραμμή μενού για να το ανοίξετε ξανά.
background-taskbar = Κάντε κλικ στο εικονίδιό του στη γωνία της γραμμής εργασιών για να το ανοίξετε ξανά.
background-desktop = Ανοίξτε το ξανά από τις εφαρμογές σας.

# Problems
retry = Νέα προσπάθεια
problem-no-receiver = Δεν βρέθηκε δέκτης USB
problem-no-receiver-text = Συνδέστε έναν δέκτη USB RTL-SDR σε αυτόν τον υπολογιστή. Το DABoxide θα συνεχίσει μόνο του.
problem-receiver-busy = Ο δέκτης USB χρησιμοποιείται ήδη
problem-receiver-busy-text = Κλείστε άλλα προγράμματα ραδιοφώνου και δοκιμάστε ξανά.
problem-permission = Ο δέκτης USB χρειάζεται άδεια
problem-permission-text = Το Linux δεν σας επιτρέπει ακόμα να χρησιμοποιήσετε αυτόν τον δέκτη. Το DABoxide μπορεί να το ρυθμίσει μία φορά. Έπειτα αποσυνδέστε τον δέκτη και συνδέστε τον ξανά.
problem-permission-action = Να επιτραπεί η πρόσβαση
problem-permission-failed = Δεν ήταν δυνατή η ρύθμιση της πρόσβασης
problem-permission-failed-text = Πληκτρολογήστε αυτές τις εντολές σε ένα τερματικό και συνδέστε ξανά τον δέκτη.
problem-driver-missing = Ο δέκτης USB χρειάζεται πρόγραμμα οδήγησης
problem-driver-missing-text = Τα Windows διαθέτουν ήδη ένα κατάλληλο. Το DABoxide μπορεί να το ρυθμίσει για αυτόν τον δέκτη. Τα Windows θα ζητήσουν πρώτα την άδειά σας.
problem-driver-missing-action = Ρύθμιση οδηγού
problem-unknown-tuner = Αυτός ο δέκτης USB δεν υποστηρίζεται
problem-unknown-tuner-text = Το DABoxide δεν γνωρίζει το τσιπ αυτού του δέκτη.
problem-receiver-lost = Ο δέκτης USB αποσυνδέθηκε
problem-receiver-lost-text = Συνδέστε τον ξανά. Το DABoxide θα συνεχίσει μόνο του.
problem-network-receiver = Ο δέκτης δικτύου δεν απαντά
problem-network-receiver-text = Ελέγξτε ότι λειτουργεί και ότι η διεύθυνσή του στις Ρυθμίσεις είναι σωστή.
problem-installation = Η εγκατάσταση του DABoxide δεν είναι πλήρης
problem-installation-text = Λείπει το τμήμα που επικοινωνεί με τον δέκτη USB. Εγκαταστήστε ξανά το DABoxide.
problem-audio-output = Δεν υπάρχει έξοδος ήχου
problem-audio-output-text = Συνδέστε ηχεία ή ακουστικά ή ελέγξτε τις ρυθμίσεις ήχου του υπολογιστή.
problem-nothing-found = Δεν βρέθηκαν σταθμοί
problem-nothing-found-text = Ελέγξτε ότι η κεραία είναι συνδεδεμένη, στήστε την όρθια κοντά σε παράθυρο και αναζητήστε ξανά.
problem-no-signal = Αυτός ο σταθμός δεν λαμβάνεται αυτή τη στιγμή
problem-no-signal-text = Δοκιμάστε να μετακινήσετε την κεραία. Το DABoxide θα συνεχίσει όταν επιστρέψει το σήμα.

# Driver guide (Windows)
driver-failed = Δεν ήταν δυνατή η αυτόματη ρύθμιση του οδηγού
driver-step-download = Κατεβάστε το Zadig από τον ιστότοπό του και ανοίξτε το.
driver-step-list = Στο Zadig, επιλέξτε «Options» και μετά «List All Devices».
driver-step-choose = Επιλέξτε «Bulk-In, Interface (Interface 0)» από τη λίστα. Ορισμένοι δέκτες εμφανίζονται ως «RTL2832U».
driver-step-install = Ελέγξτε ότι δεξιά εμφανίζεται WinUSB και επιλέξτε «Replace Driver» ή «Install Driver».
driver-open = Άνοιγμα του ιστότοπου του Zadig

# Command line
cli-no-stations = Δεν υπάρχουν ακόμα σταθμοί. Αναζητήστε τους πρώτα με: daboxide-cli scan
cli-unknown-station = Δεν υπάρχει σταθμός με το όνομα «{ $name }».
cli-stop-hint = Πατήστε Ctrl+C για διακοπή.
