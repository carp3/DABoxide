# Navigation
nav-radio = الراديو
nav-stations = المحطات
nav-signal = الإشارة
nav-settings = الإعدادات

# Player
recent-stations = الأخيرة
your-stations = محطاتك
your-stations-empty = اضغط على القلب بجانب أي محطة للاحتفاظ بها هنا.
play = تشغيل
stop = إيقاف
previous-station = المحطة السابقة
next-station = المحطة التالية
favourite-add = إضافة إلى محطاتك
favourite-remove = إزالة من محطاتك
volume = مستوى الصوت
mute = كتم الصوت
unmute = إلغاء كتم الصوت
channel = القناة
frequency = التردد
bitrate = معدل البت
format = الصيغة
connecting = جارٍ الاتصال…
no-signal = لا توجد إشارة
in-browser = قيد التشغيل في متصفح ويب
in-browser-text = اضغط على تشغيل للاستماع هنا بدلًا من ذلك.
no-station = اختر محطة للاستماع
station-artwork = صورة مرسلة من { $station }
picture-choose = اختيار صورة…
picture-remove = إزالة الصورة

# Finding stations
scan-start = البحث عن المحطات
scan-again = البحث مجددًا
scan-cancel = إلغاء
scan-channel = جارٍ البحث في القناة { $channel }…
scan-found = { $count ->
    [zero] لم يُعثر على محطات
    [one] عُثر على محطة واحدة ({ $count })
    [two] عُثر على محطتين ({ $count })
    [few] عُثر على { $count } محطات
    [many] عُثر على { $count } محطة
   *[other] عُثر على { $count } محطة
}
station-count = { $count ->
    [zero] لا محطات ({ $count })
    [one] محطة واحدة ({ $count })
    [two] محطتان ({ $count })
    [few] { $count } محطات
    [many] { $count } محطة
   *[other] { $count } محطة
}
search-stations = ابحث في المحطات
search-empty = لا توجد محطة تطابق بحثك.
welcome-title = مرحبًا بك في DABoxide
welcome-text = وصّل مستقبل RTL-SDR وهوائيه، ثم دع DABoxide يعثر على المحطات القريبة منك. يستغرق ذلك دقيقة أو دقيقتين.

# Reception
signal-good = استقبال جيد
signal-good-text = كل شيء يصل بوضوح.
signal-fair = استقبال متوسط
signal-fair-text = قد تحدث انقطاعات قصيرة. قد يساعد تحريك الهوائي قليلًا.
signal-poor = استقبال ضعيف
signal-poor-text = ضع الهوائي عموديًا قرب نافذة، بعيدًا عن الكمبيوتر والأجهزة الإلكترونية الأخرى.
signal-none = لا يوجد استقبال
signal-idle-text = شغّل محطة لترى جودة استقبالها، ثم حرّك الهوائي وراقب المؤشر.
signal-snr = نسبة الإشارة إلى الضوضاء
signal-intact = الصوت المستلم سليمًا
signal-level = مستوى الدخل
signal-gain = كسب الموالف
signal-offset = انحراف التردد
signal-tuner = الموالف
signal-multiplex = المجمّع
signal-protection = الحماية من الأخطاء

# Receiver
receiver = المستقبل
receiver-connected = RTL-SDR موصول
receiver-disconnected = لا يوجد مستقبل موصول

# Settings
automatic = تلقائي
settings-general = عام
language = اللغة
appearance = المظهر
appearance-light = فاتح
appearance-dark = داكن
keep-playing = متابعة التشغيل عند إغلاق النافذة
online-logos = البحث عبر الإنترنت عن شعارات المحطات الناقصة
online-logos-text = يستخدم RadioDNS، وهو دليل المحطات الإذاعية نفسها. كل ما عدا ذلك يعمل دون إنترنت.
receiver-network = مستقبل عبر الشبكة
receiver-address = العنوان
receiver-address-hint = عنوان خادم rtl_tcp، مثل 192.168.1.20:1234

# Web server
web-server = خادم الويب
web-text = استمع إلى الراديو وتحكّم فيه من متصفح ويب.
web-port = المنفذ
web-access = متاح على
web-access-local = هذا الكمبيوتر فقط
web-access-network = الشبكة المنزلية
web-password = كلمة المرور
web-password-hint = اختيارية
web-open = فتح صفحة الويب
web-running = يعمل على { $address }
web-port-busy = يستخدم برنامج آخر المنفذ { $port }. اختر منفذًا آخر.
web-port-reserved = يحتاج المنفذ { $port } إلى صلاحيات المسؤول. اختر منفذًا من 1024 إلى 65535.
web-failed = تعذّر تشغيل خادم الويب.
web-open-warning = من دون كلمة مرور، يستطيع كل من على شبكتك التحكم في الراديو.

# Web page
web-sign-in = تسجيل الدخول
web-wrong-password = كلمة المرور غير صحيحة.
web-on-computer = قيد التشغيل على الكمبيوتر. اضغط على تشغيل للاستماع هنا بدلًا من ذلك.
web-elsewhere = قيد التشغيل في متصفح آخر. اضغط على تشغيل للاستماع معه.
web-disconnected = انقطع الاتصال بـ DABoxide. جارٍ إعادة المحاولة…

# About
about = حول
about-text = راديو رقمي لجهاز الكمبيوتر
about-author = بواسطة { $name }
about-version = الإصدار { $version }
about-licence = مجاني ومفتوح المصدر، بموجب رخصة Mozilla Public License 2.0
about-source = الشفرة المصدرية
about-report = الإبلاغ عن مشكلة
about-licences = رخص المصادر المفتوحة

# Menus and tray
menu-main = القائمة الرئيسية
menu-about = حول DABoxide
menu-settings = الإعدادات…
menu-show = إظهار DABoxide
menu-hide = إخفاء DABoxide
menu-hide-others = إخفاء التطبيقات الأخرى
menu-show-all = إظهار الكل
menu-quit = إنهاء DABoxide
menu-edit = تحرير
menu-cut = قص
menu-copy = نسخ
menu-paste = لصق
menu-select-all = تحديد الكل
menu-playback = التشغيل
menu-window = النافذة
menu-close = إغلاق
menu-minimise = تصغير
background-title = ما زال DABoxide يعمل
background-menu-bar = انقر على أيقونته في شريط القوائم لفتحه مجددًا.
background-taskbar = انقر على أيقونته في زاوية شريط المهام لفتحه مجددًا.
background-desktop = افتحه مجددًا من تطبيقاتك.

# Problems
retry = إعادة المحاولة
problem-no-receiver = لم يُعثر على مستقبل راديو
problem-no-receiver-text = وصّل مستقبل RTL-SDR بهذا الكمبيوتر. سيتابع DABoxide من تلقاء نفسه.
problem-receiver-busy = مستقبل الراديو قيد الاستخدام
problem-receiver-busy-text = أغلق برامج الراديو الأخرى، ثم حاول مجددًا.
problem-permission = يحتاج مستقبل الراديو إلى إذن
problem-permission-text = لا يسمح لك Linux باستخدام هذا المستقبل بعد. يمكن لـ DABoxide إعداد ذلك مرة واحدة. بعدها افصل المستقبل ثم وصّله مجددًا.
problem-permission-action = السماح بالوصول
problem-permission-failed = تعذّر إعداد الوصول
problem-permission-failed-text = أدخل هذه الأوامر في الطرفية بدلًا من ذلك، ثم وصّل المستقبل مجددًا.
problem-driver-missing = يحتاج مستقبل الراديو إلى برنامج تشغيل
problem-driver-missing-text = يتضمن Windows برنامج تشغيل مناسبًا بالفعل. يمكن لـ DABoxide إعداده لهذا المستقبل. سيطلب Windows إذنك أولًا.
problem-driver-missing-action = إعداد برنامج التشغيل
problem-unknown-tuner = مستقبل الراديو هذا غير مدعوم
problem-unknown-tuner-text = لا يعرف DABoxide شريحة الموالف في هذا المستقبل.
problem-receiver-lost = فُصل مستقبل الراديو
problem-receiver-lost-text = وصّله مجددًا. سيتابع DABoxide من تلقاء نفسه.
problem-network-receiver = لا يستجيب المستقبل عبر الشبكة
problem-network-receiver-text = تأكد من أنه يعمل ومن صحة عنوانه في الإعدادات.
problem-installation = لم يُثبَّت DABoxide بالكامل
problem-installation-text = ينقص جزء يتصل بمستقبل الراديو. يُرجى تثبيت DABoxide مجددًا.
problem-audio-output = لا يوجد مخرج صوت
problem-audio-output-text = وصّل مكبرات صوت أو سماعات، أو تحقق من إعدادات الصوت في هذا الكمبيوتر.
problem-nothing-found = لم يُعثر على محطات
problem-nothing-found-text = تأكد من توصيل الهوائي، وضعه عموديًا قرب نافذة، ثم ابحث مجددًا.
problem-no-signal = لا يمكن استقبال هذه المحطة الآن
problem-no-signal-text = جرّب تحريك الهوائي. سيتابع DABoxide عند عودة الإشارة.

# Driver guide (Windows)
driver-failed = تعذّر إعداد برنامج التشغيل تلقائيًا
driver-step-download = نزّل Zadig من موقعه على الويب وافتحه.
driver-step-list = في Zadig، اختر “Options” ثم “List All Devices”.
driver-step-choose = اختر “Bulk-In, Interface (Interface 0)” من القائمة. تظهر بعض الأجهزة باسم “RTL2832U”.
driver-step-install = تأكد من ظهور WinUSB على اليمين، ثم اختر “Replace Driver” أو “Install Driver”.
driver-open = فتح موقع Zadig

# Command line
cli-no-stations = لا توجد محطات بعد. ابحث عنها أولًا باستخدام: daboxide-cli scan
cli-unknown-station = لا توجد محطة باسم “{ $name }”.
cli-stop-hint = اضغط Ctrl+C للإيقاف.
