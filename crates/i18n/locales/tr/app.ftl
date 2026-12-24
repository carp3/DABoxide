# Navigation
nav-radio = Radyo
nav-stations = İstasyonlar
nav-signal = Sinyal
nav-settings = Ayarlar

# Player
recent-stations = Son dinlenenler
your-stations = İstasyonlarınız
your-stations-empty = Bir istasyonu burada tutmak için kalbine dokunun.
play = Oynat
stop = Durdur
previous-station = Önceki istasyon
next-station = Sonraki istasyon
favourite-add = İstasyonlarınıza ekle
favourite-remove = İstasyonlarınızdan çıkar
volume = Ses düzeyi
mute = Sesi kapat
unmute = Sesi aç
channel = Kanal
frequency = Frekans
bitrate = Bit hızı
format = Biçim
connecting = Bağlanılıyor…
no-signal = Sinyal yok
in-browser = Bir web tarayıcısında çalıyor
in-browser-text = Burada dinlemek için Oynat’a basın.
no-station = Dinlemek için bir istasyon seçin
station-artwork = { $station } tarafından gönderilen resim
picture-choose = Resim seç…
picture-remove = Resmi kaldır

# Finding stations
scan-start = İstasyonları bul
scan-again = Yeniden ara
scan-cancel = İptal
scan-channel = { $channel } kanalı aranıyor…
scan-found = { $count ->
    [one] { $count } istasyon bulundu
   *[other] { $count } istasyon bulundu
}
station-count = { $count ->
    [one] { $count } istasyon
   *[other] { $count } istasyon
}
search-stations = İstasyon ara
search-empty = Aramanızla eşleşen istasyon yok.
welcome-title = DABoxide’a hoş geldiniz
welcome-text = RTL-SDR USB alıcınızı ve antenini takın, ardından DABoxide yakınınızdaki istasyonları bulsun. Bu, bir iki dakika sürer.

# Reception
signal-good = İyi alım
signal-good-text = Her şey net geliyor.
signal-fair = Orta düzeyde alım
signal-fair-text = Kısa kesintiler olabilir. Anteni biraz oynatmak yardımcı olabilir.
signal-poor = Zayıf alım
signal-poor-text = Anteni pencere kenarına dik olarak, bilgisayardan ve diğer elektronik aletlerden uzağa koyun.
signal-none = Alım yok
signal-idle-text = Ne kadar iyi alındığını görmek için bir istasyon açın. Sonra anteni hareket ettirip göstergeyi izleyin.
signal-snr = Sinyal-gürültü oranı
signal-intact = Hatasız alınan ses
signal-level = Giriş düzeyi
signal-gain = Alıcı kazancı
signal-offset = Frekans sapması
signal-tuner = Alıcı yongası
signal-multiplex = Çoğullama
signal-protection = Hata koruması

# Receiver
receiver = Alıcı
receiver-connected = RTL-SDR bağlı
receiver-disconnected = Bağlı alıcı yok

# Settings
automatic = Otomatik
settings-general = Genel
language = Dil
appearance = Görünüm
appearance-light = Açık
appearance-dark = Koyu
keep-playing = Pencere kapatılınca çalmaya devam et
online-logos = Eksik istasyon logolarını çevrimiçi ara
online-logos-text = Yayıncıların kendi dizini olan RadioDNS’i kullanır. Diğer her şey internetsiz çalışır.
receiver-network = Ağ alıcısı
receiver-address = Adres
receiver-address-hint = Bir rtl_tcp sunucusunun adresi, örneğin 192.168.1.20:1234

# Web server
web-server = Web sunucusu
web-text = Radyoyu web tarayıcısında dinleyin ve kontrol edin.
web-port = Bağlantı noktası
web-access = Erişim
web-access-local = Yalnızca bu bilgisayar
web-access-network = Ev ağı
web-password = Parola
web-password-hint = İsteğe bağlı
web-open = Web sayfasını aç
web-running = { $address } adresinde çalışıyor
web-port-busy = Başka bir program { $port } numaralı bağlantı noktasını kullanıyor. Farklı bir tane seçin.
web-port-reserved = { $port } numaralı bağlantı noktası yönetici hakları gerektirir. 1024 ile 65535 arasında bir tane seçin.
web-failed = Web sunucusu başlatılamadı.
web-open-warning = Parola olmadan ağınızdaki herkes radyoyu kontrol edebilir.

# Web page
web-sign-in = Oturum aç
web-wrong-password = Parola doğru değil.
web-on-computer = Bilgisayarda çalıyor. Burada dinlemek için Oynat’a basın.
web-elsewhere = Başka bir tarayıcıda çalıyor. Katılmak için Oynat’a basın.
web-disconnected = DABoxide bağlantısı koptu. Yeniden deneniyor…

# About
about = Hakkında
about-text = Bilgisayarınız için dijital radyo
about-author = geliştiren: { $name }
about-version = Sürüm { $version }
about-licence = Ücretsiz ve açık kaynaklı, Mozilla Public License 2.0 lisansıyla
about-source = Kaynak kodu
about-report = Sorun bildir
about-licences = Açık kaynak lisansları

# Menus and tray
menu-main = Ana menü
menu-about = DABoxide Hakkında
menu-settings = Ayarlar…
menu-show = DABoxide’ı Göster
menu-hide = DABoxide’ı Gizle
menu-hide-others = Diğerlerini Gizle
menu-show-all = Tümünü Göster
menu-quit = DABoxide’tan Çık
menu-edit = Düzen
menu-cut = Kes
menu-copy = Kopyala
menu-paste = Yapıştır
menu-select-all = Tümünü Seç
menu-playback = Oynatma
menu-window = Pencere
menu-close = Kapat
menu-minimise = Küçült
background-title = DABoxide hâlâ çalışıyor
background-menu-bar = Yeniden açmak için menü çubuğundaki simgesine tıklayın.
background-taskbar = Yeniden açmak için görev çubuğunun köşesindeki simgesine tıklayın.
background-desktop = Uygulamalarınızdan yeniden açın.

# Problems
retry = Yeniden dene
problem-no-receiver = USB alıcı bulunamadı
problem-no-receiver-text = Bu bilgisayara bir RTL-SDR USB alıcısı takın. DABoxide kendiliğinden devam eder.
problem-receiver-busy = USB alıcı kullanımda
problem-receiver-busy-text = Diğer radyo programlarını kapatıp yeniden deneyin.
problem-permission = USB alıcı için izin gerekiyor
problem-permission-text = Linux bu alıcıyı kullanmanıza henüz izin vermiyor. DABoxide bunu bir kereliğine ayarlayabilir. Ardından alıcıyı çıkarıp yeniden takın.
problem-permission-action = Erişime izin ver
problem-permission-failed = Erişim ayarlanamadı
problem-permission-failed-text = Bunun yerine bu komutları bir terminale girin, ardından alıcıyı yeniden takın.
problem-driver-missing = USB alıcı için sürücü gerekiyor
problem-driver-missing-text = Windows’ta zaten uygun bir sürücü var. DABoxide onu bu alıcı için kurabilir. Windows önce izninizi ister.
problem-driver-missing-action = Sürücüyü kur
problem-unknown-tuner = Bu USB alıcı desteklenmiyor
problem-unknown-tuner-text = DABoxide bu alıcıdaki yongayı tanımıyor.
problem-receiver-lost = USB alıcının bağlantısı kesildi
problem-receiver-lost-text = Yeniden takın. DABoxide kendiliğinden devam eder.
problem-network-receiver = Ağ alıcısı yanıt vermiyor
problem-network-receiver-text = Çalıştığından ve Ayarlar’daki adresinin doğru olduğundan emin olun.
problem-installation = DABoxide tam olarak kurulmamış
problem-installation-text = USB alıcıyla iletişim kuran bir parça eksik. Lütfen DABoxide’ı yeniden kurun.
problem-audio-output = Ses çıkışı yok
problem-audio-output-text = Hoparlör ya da kulaklık takın veya bu bilgisayarın ses ayarlarını denetleyin.
problem-nothing-found = İstasyon bulunamadı
problem-nothing-found-text = Antenin takılı olduğunu denetleyin, pencere kenarına dik olarak koyun ve yeniden arayın.
problem-no-signal = Bu istasyon şu anda alınamıyor
problem-no-signal-text = Anteni hareket ettirmeyi deneyin. Sinyal geri gelince DABoxide devam eder.

# Driver guide (Windows)
driver-failed = Sürücü otomatik olarak kurulamadı
driver-step-download = Zadig’i web sitesinden indirip açın.
driver-step-list = Zadig’de önce “Options”, sonra “List All Devices” seçeneğini seçin.
driver-step-choose = Listeden “Bulk-In, Interface (Interface 0)” ögesini seçin. Bazı alıcılar “RTL2832U” olarak görünür.
driver-step-install = Sağda WinUSB yazdığını denetleyin, ardından “Replace Driver” veya “Install Driver” seçeneğini seçin.
driver-open = Zadig web sitesini aç

# Command line
cli-no-stations = Henüz istasyon yok. Önce şu komutla arayın: daboxide-cli scan
cli-unknown-station = “{ $name }” adında bir istasyon yok.
cli-stop-hint = Durdurmak için Ctrl+C tuşlarına basın.
