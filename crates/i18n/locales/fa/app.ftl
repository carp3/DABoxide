# Navigation
nav-radio = رادیو
nav-stations = ایستگاه‌ها
nav-signal = سیگنال
nav-settings = تنظیمات

# Player
recent-stations = اخیر
your-stations = ایستگاه‌های شما
your-stations-empty = برای نگه‌داشتن هر ایستگاه در اینجا، روی قلب کنار آن بزنید.
play = پخش
stop = توقف
previous-station = ایستگاه قبلی
next-station = ایستگاه بعدی
favourite-add = افزودن به ایستگاه‌های شما
favourite-remove = حذف از ایستگاه‌های شما
volume = بلندی صدا
mute = بی‌صدا
unmute = باصدا
channel = کانال
frequency = فرکانس
bitrate = نرخ بیت
format = قالب
connecting = در حال اتصال…
no-signal = بدون سیگنال
in-browser = در حال پخش در مرورگر وب
in-browser-text = برای شنیدن در اینجا، پخش را بزنید.
no-station = یک ایستگاه برای شنیدن انتخاب کنید
station-artwork = تصویر ارسالی از { $station }
picture-choose = انتخاب تصویر…
picture-remove = حذف تصویر

# Finding stations
scan-start = یافتن ایستگاه‌ها
scan-again = جست‌وجوی دوباره
scan-cancel = لغو
scan-channel = در حال جست‌وجوی کانال { $channel }…
scan-found = { $count ->
    [one] { $count } ایستگاه پیدا شد
   *[other] { $count } ایستگاه پیدا شد
}
station-count = { $count ->
    [one] { $count } ایستگاه
   *[other] { $count } ایستگاه
}
search-stations = جست‌وجوی ایستگاه‌ها
search-empty = هیچ ایستگاهی با جست‌وجوی شما مطابقت ندارد.
welcome-title = به DABoxide خوش آمدید
welcome-text = گیرندهٔ RTL-SDR و آنتن آن را وصل کنید و بگذارید DABoxide ایستگاه‌های اطراف شما را پیدا کند. این کار یکی دو دقیقه طول می‌کشد.

# Reception
signal-good = دریافت خوب
signal-good-text = همه چیز واضح دریافت می‌شود.
signal-fair = دریافت متوسط
signal-fair-text = ممکن است قطعی‌های کوتاه پیش بیاید. کمی جابه‌جا کردن آنتن می‌تواند کمک کند.
signal-poor = دریافت ضعیف
signal-poor-text = آنتن را ایستاده کنار پنجره و دور از رایانه و دیگر وسایل الکترونیکی بگذارید.
signal-none = بدون دریافت
signal-idle-text = ایستگاهی را پخش کنید تا کیفیت دریافت آن را ببینید. سپس آنتن را جابه‌جا کنید و به نشانگر نگاه کنید.
signal-snr = نسبت سیگنال به نویز
signal-intact = صدای دریافت‌شدهٔ سالم
signal-level = سطح ورودی
signal-gain = بهرهٔ تیونر
signal-offset = انحراف فرکانس
signal-tuner = تیونر
signal-multiplex = مالتی‌پلکس
signal-protection = حفاظت در برابر خطا

# Receiver
receiver = گیرنده
receiver-connected = RTL-SDR وصل است
receiver-disconnected = گیرنده‌ای وصل نیست

# Settings
automatic = خودکار
settings-general = عمومی
language = زبان
appearance = ظاهر
appearance-light = روشن
appearance-dark = تیره
keep-playing = ادامهٔ پخش پس از بستن پنجره
online-logos = یافتن نشان‌های ناموجود ایستگاه‌ها از اینترنت
online-logos-text = از RadioDNS، فهرست خود فرستنده‌ها، استفاده می‌کند. بقیهٔ امکانات بدون اینترنت کار می‌کنند.
receiver-network = گیرندهٔ شبکه
receiver-address = نشانی
receiver-address-hint = نشانی یک سرور rtl_tcp، مانند 192.168.1.20:1234

# Web server
web-server = سرور وب
web-text = رادیو را در مرورگر وب بشنوید و کنترل کنید.
web-port = درگاه
web-access = در دسترس در
web-access-local = فقط این رایانه
web-access-network = شبکهٔ خانگی
web-password = گذرواژه
web-password-hint = اختیاری
web-open = باز کردن صفحهٔ وب
web-running = فعال در { $address }
web-port-busy = برنامهٔ دیگری از درگاه { $port } استفاده می‌کند. درگاه دیگری انتخاب کنید.
web-port-reserved = درگاه { $port } به دسترسی مدیر نیاز دارد. درگاهی از 1024 تا 65535 انتخاب کنید.
web-failed = سرور وب راه‌اندازی نشد.
web-open-warning = بدون گذرواژه، همهٔ افراد شبکهٔ شما می‌توانند رادیو را کنترل کنند.

# Web page
web-sign-in = ورود
web-wrong-password = گذرواژه درست نیست.
web-on-computer = در حال پخش روی رایانه. برای شنیدن در اینجا، پخش را بزنید.
web-elsewhere = در حال پخش در مرورگری دیگر. برای همراهی، پخش را بزنید.
web-disconnected = ارتباط با DABoxide قطع شد. در حال تلاش دوباره…

# About
about = درباره
about-text = رادیوی دیجیتال برای رایانهٔ شما
about-author = ساختهٔ { $name }
about-version = نسخهٔ { $version }
about-licence = رایگان و متن‌باز، تحت مجوز Mozilla Public License 2.0
about-source = کد منبع
about-report = گزارش مشکل
about-licences = مجوزهای متن‌باز

# Menus and tray
menu-main = منوی اصلی
menu-about = دربارهٔ DABoxide
menu-settings = تنظیمات…
menu-show = نمایش DABoxide
menu-hide = پنهان کردن DABoxide
menu-hide-others = پنهان کردن بقیه
menu-show-all = نمایش همه
menu-quit = خروج از DABoxide
menu-edit = ویرایش
menu-cut = برش
menu-copy = کپی
menu-paste = چسباندن
menu-select-all = انتخاب همه
menu-playback = پخش
menu-window = پنجره
menu-close = بستن
menu-minimise = کوچک کردن
background-title = DABoxide همچنان در حال اجراست
background-menu-bar = برای باز کردن دوباره، روی نماد آن در نوار منو کلیک کنید.
background-taskbar = برای باز کردن دوباره، روی نماد آن در گوشهٔ نوار وظیفه کلیک کنید.
background-desktop = آن را دوباره از میان برنامه‌های خود باز کنید.

# Problems
retry = تلاش دوباره
problem-no-receiver = گیرندهٔ رادیو پیدا نشد
problem-no-receiver-text = یک گیرندهٔ RTL-SDR به این رایانه وصل کنید. DABoxide خودش ادامه می‌دهد.
problem-receiver-busy = گیرندهٔ رادیو در حال استفاده است
problem-receiver-busy-text = برنامه‌های رادیویی دیگر را ببندید و دوباره تلاش کنید.
problem-permission = گیرندهٔ رادیو به مجوز نیاز دارد
problem-permission-text = لینوکس هنوز به شما اجازهٔ استفاده از این گیرنده را نمی‌دهد. DABoxide می‌تواند این را یک بار برای همیشه تنظیم کند. پس از آن، گیرنده را جدا و دوباره وصل کنید.
problem-permission-action = اجازهٔ دسترسی
problem-permission-failed = دسترسی تنظیم نشد
problem-permission-failed-text = به‌جای آن، این دستورها را در پایانه وارد کنید و سپس گیرنده را دوباره وصل کنید.
problem-driver-missing = گیرندهٔ رادیو به درایور نیاز دارد
problem-driver-missing-text = ویندوز از پیش درایور مناسبی دارد. DABoxide می‌تواند آن را برای این گیرنده تنظیم کند. ویندوز ابتدا از شما اجازه می‌گیرد.
problem-driver-missing-action = تنظیم درایور
problem-unknown-tuner = این گیرندهٔ رادیو پشتیبانی نمی‌شود
problem-unknown-tuner-text = DABoxide تراشهٔ تیونر این گیرنده را نمی‌شناسد.
problem-receiver-lost = گیرندهٔ رادیو جدا شد
problem-receiver-lost-text = آن را دوباره وصل کنید. DABoxide خودش ادامه می‌دهد.
problem-network-receiver = گیرندهٔ شبکه پاسخ نمی‌دهد
problem-network-receiver-text = بررسی کنید که روشن باشد و نشانی آن در تنظیمات درست باشد.
problem-installation = DABoxide کامل نصب نشده است
problem-installation-text = بخشی که با گیرندهٔ رادیو ارتباط برقرار می‌کند موجود نیست. لطفاً DABoxide را دوباره نصب کنید.
problem-audio-output = خروجی صدا وجود ندارد
problem-audio-output-text = بلندگو یا هدفون وصل کنید یا تنظیمات صدای این رایانه را بررسی کنید.
problem-nothing-found = ایستگاهی پیدا نشد
problem-nothing-found-text = بررسی کنید که آنتن وصل باشد، آن را ایستاده کنار پنجره بگذارید و دوباره جست‌وجو کنید.
problem-no-signal = این ایستگاه اکنون قابل دریافت نیست
problem-no-signal-text = آنتن را جابه‌جا کنید. با برگشتن سیگنال، DABoxide ادامه می‌دهد.

# Driver guide (Windows)
driver-failed = درایور به‌طور خودکار تنظیم نشد
driver-step-download = برنامهٔ Zadig را از وب‌سایت آن دریافت و باز کنید.
driver-step-list = در Zadig، ابتدا «Options» و سپس «List All Devices» را انتخاب کنید.
driver-step-choose = از فهرست، «Bulk-In, Interface (Interface 0)» را انتخاب کنید. نام برخی گیرنده‌ها «RTL2832U» است.
driver-step-install = بررسی کنید که در سمت راست WinUSB نوشته شده باشد، سپس «Replace Driver» یا «Install Driver» را انتخاب کنید.
driver-open = باز کردن وب‌سایت Zadig

# Command line
cli-no-stations = هنوز ایستگاهی نیست. ابتدا با این دستور جست‌وجو کنید: daboxide-cli scan
cli-unknown-station = ایستگاهی با نام «{ $name }» وجود ندارد.
cli-stop-hint = برای توقف، Ctrl+C را بزنید.
