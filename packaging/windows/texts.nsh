; The installer's own texts. All others come with NSIS, which has no Azerbaijani and no Maltese.
; $Old is the version that is installed now.

!macro TEXTS LANGUAGE ABOUT THERE QUESTION HAVE UPDATE KEPT REMOVE RUNNING FOLDER DESKTOP DATA
    LangString ABOUT ${LANG_${LANGUAGE}} "${ABOUT}"
    LangString THERE ${LANG_${LANGUAGE}} "${THERE}"
    LangString QUESTION ${LANG_${LANGUAGE}} "${QUESTION}"
    LangString HAVE ${LANG_${LANGUAGE}} "${HAVE}"
    LangString UPDATE ${LANG_${LANGUAGE}} "${UPDATE}"
    LangString KEPT ${LANG_${LANGUAGE}} "${KEPT}"
    LangString REMOVE ${LANG_${LANGUAGE}} "${REMOVE}"
    LangString RUNNING ${LANG_${LANGUAGE}} "${RUNNING}"
    LangString FOLDER ${LANG_${LANGUAGE}} "${FOLDER}"
    LangString DESKTOP ${LANG_${LANGUAGE}} "${DESKTOP}"
    LangString DATA ${LANG_${LANGUAGE}} "${DATA}"
!macroend

!insertmacro TEXTS ENGLISH \
    "Digital radio for your computer" \
    "DABoxide is already installed" \
    "What would you like to do?" \
    "Installed now: version $Old" \
    "Install version ${VERSION}" \
    "Your stations and settings are kept." \
    "Remove DABoxide" \
    "DABoxide is running and has to be closed first. Close it now?" \
    "DABoxide cannot be installed in this folder. Please choose a different one." \
    "Put an icon on the desktop" \
    "Also delete my stations and settings"

!insertmacro TEXTS GERMAN \
    "Digitalradio für deinen Computer" \
    "DABoxide ist bereits installiert" \
    "Was möchtest du tun?" \
    "Zurzeit installiert: Version $Old" \
    "Version ${VERSION} installieren" \
    "Deine Sender und Einstellungen bleiben erhalten." \
    "DABoxide entfernen" \
    "DABoxide läuft und muss zuerst geschlossen werden. Jetzt schließen?" \
    "DABoxide kann in diesem Ordner nicht installiert werden. Bitte wähle einen anderen." \
    "Symbol auf dem Desktop ablegen" \
    "Auch meine Sender und Einstellungen löschen"

!insertmacro TEXTS FRENCH \
    "La radio numérique sur votre ordinateur" \
    "DABoxide est déjà installé" \
    "Que voulez-vous faire ?" \
    "Installée actuellement : version $Old" \
    "Installer la version ${VERSION}" \
    "Vos stations et réglages sont conservés." \
    "Supprimer DABoxide" \
    "DABoxide est ouvert et doit d’abord être fermé. Le fermer maintenant ?" \
    "DABoxide ne peut pas être installé dans ce dossier. Veuillez en choisir un autre." \
    "Placer une icône sur le bureau" \
    "Supprimer aussi mes stations et réglages"

!insertmacro TEXTS ITALIAN \
    "La radio digitale sul tuo computer" \
    "DABoxide è già installato" \
    "Che cosa vuoi fare?" \
    "Installata ora: versione $Old" \
    "Installa la versione ${VERSION}" \
    "Le tue stazioni e impostazioni vengono mantenute." \
    "Rimuovi DABoxide" \
    "DABoxide è in esecuzione e deve prima essere chiuso. Chiuderlo ora?" \
    "Non è possibile installare DABoxide in questa cartella. Scegline un’altra." \
    "Metti un’icona sul desktop" \
    "Elimina anche le mie stazioni e impostazioni"

!insertmacro TEXTS DUTCH \
    "Digitale radio voor je computer" \
    "DABoxide is al geïnstalleerd" \
    "Wat wil je doen?" \
    "Nu geïnstalleerd: versie $Old" \
    "Versie ${VERSION} installeren" \
    "Je zenders en instellingen blijven bewaard." \
    "DABoxide verwijderen" \
    "DABoxide is geopend en moet eerst worden gesloten. Nu sluiten?" \
    "DABoxide kan niet in deze map worden geïnstalleerd. Kies een andere map." \
    "Pictogram op het bureaublad zetten" \
    "Ook mijn zenders en instellingen verwijderen"

!insertmacro TEXTS SPANISH \
    "Radio digital para tu ordenador" \
    "DABoxide ya está instalado" \
    "¿Qué quieres hacer?" \
    "Instalada ahora: versión $Old" \
    "Instalar la versión ${VERSION}" \
    "Tus emisoras y ajustes se conservan." \
    "Eliminar DABoxide" \
    "DABoxide está abierto y hay que cerrarlo primero. ¿Cerrarlo ahora?" \
    "DABoxide no se puede instalar en esta carpeta. Elige otra." \
    "Poner un icono en el escritorio" \
    "Eliminar también mis emisoras y ajustes"

!insertmacro TEXTS DANISH \
    "Digital radio til din computer" \
    "DABoxide er allerede installeret" \
    "Hvad vil du gøre?" \
    "Installeret nu: version $Old" \
    "Installer version ${VERSION}" \
    "Dine stationer og indstillinger bevares." \
    "Fjern DABoxide" \
    "DABoxide kører og skal lukkes først. Vil du lukke det nu?" \
    "DABoxide kan ikke installeres i denne mappe. Vælg en anden." \
    "Læg et ikon på skrivebordet" \
    "Slet også mine stationer og indstillinger"

!insertmacro TEXTS SWEDISH \
    "Digitalradio för din dator" \
    "DABoxide är redan installerat" \
    "Vad vill du göra?" \
    "Installerat nu: version $Old" \
    "Installera version ${VERSION}" \
    "Dina stationer och inställningar behålls." \
    "Ta bort DABoxide" \
    "DABoxide körs och måste stängas först. Vill du stänga det nu?" \
    "DABoxide kan inte installeras i den här mappen. Välj en annan." \
    "Lägg en ikon på skrivbordet" \
    "Ta även bort mina stationer och inställningar"

!insertmacro TEXTS NORWEGIAN \
    "Digitalradio for datamaskinen din" \
    "DABoxide er allerede installert" \
    "Hva vil du gjøre?" \
    "Installert nå: versjon $Old" \
    "Installer versjon ${VERSION}" \
    "Stasjonene og innstillingene dine beholdes." \
    "Fjern DABoxide" \
    "DABoxide kjører og må lukkes først. Vil du lukke det nå?" \
    "DABoxide kan ikke installeres i denne mappen. Velg en annen." \
    "Legg et ikon på skrivebordet" \
    "Slett også stasjonene og innstillingene mine"

!insertmacro TEXTS POLISH \
    "Radio cyfrowe na Twoim komputerze" \
    "DABoxide jest już zainstalowany" \
    "Co chcesz zrobić?" \
    "Obecnie zainstalowana: wersja $Old" \
    "Zainstaluj wersję ${VERSION}" \
    "Twoje stacje i ustawienia zostaną zachowane." \
    "Usuń DABoxide" \
    "DABoxide jest uruchomiony i trzeba go najpierw zamknąć. Zamknąć teraz?" \
    "Nie można zainstalować DABoxide w tym folderze. Wybierz inny." \
    "Umieść ikonę na pulpicie" \
    "Usuń także moje stacje i ustawienia"

!insertmacro TEXTS CZECH \
    "Digitální rádio pro váš počítač" \
    "DABoxide je již nainstalován" \
    "Co chcete udělat?" \
    "Nyní nainstalováno: verze $Old" \
    "Nainstalovat verzi ${VERSION}" \
    "Vaše stanice a nastavení zůstanou zachovány." \
    "Odebrat DABoxide" \
    "DABoxide je spuštěn a je třeba ho nejdříve ukončit. Ukončit nyní?" \
    "DABoxide nelze do této složky nainstalovat. Vyberte prosím jinou." \
    "Umístit ikonu na plochu" \
    "Odstranit také moje stanice a nastavení"

!insertmacro TEXTS SLOVENIAN \
    "Digitalni radio za vaš računalnik" \
    "DABoxide je že nameščen" \
    "Kaj želite storiti?" \
    "Trenutno nameščena: različica $Old" \
    "Namesti različico ${VERSION}" \
    "Vaše postaje in nastavitve se ohranijo." \
    "Odstrani DABoxide" \
    "DABoxide se izvaja in ga je treba najprej zapreti. Ga želite zapreti zdaj?" \
    "DABoxide ni mogoče namestiti v to mapo. Izberite drugo." \
    "Postavi ikono na namizje" \
    "Izbriši tudi moje postaje in nastavitve"

!insertmacro TEXTS CROATIAN \
    "Digitalni radio za vaše računalo" \
    "DABoxide je već instaliran" \
    "Što želite učiniti?" \
    "Trenutačno instalirana: verzija $Old" \
    "Instaliraj verziju ${VERSION}" \
    "Vaše postaje i postavke ostaju sačuvane." \
    "Ukloni DABoxide" \
    "DABoxide je pokrenut i prvo ga treba zatvoriti. Zatvoriti ga sada?" \
    "DABoxide se ne može instalirati u ovu mapu. Odaberite drugu." \
    "Postavi ikonu na radnu površinu" \
    "Izbriši i moje postaje i postavke"

!insertmacro TEXTS GREEK \
    "Ψηφιακό ραδιόφωνο για τον υπολογιστή σας" \
    "Το DABoxide είναι ήδη εγκατεστημένο" \
    "Τι θέλετε να κάνετε;" \
    "Εγκατεστημένη τώρα: έκδοση $Old" \
    "Εγκατάσταση της έκδοσης ${VERSION}" \
    "Οι σταθμοί και οι ρυθμίσεις σας διατηρούνται." \
    "Κατάργηση του DABoxide" \
    "Το DABoxide εκτελείται και πρέπει πρώτα να κλείσει. Να κλείσει τώρα;" \
    "Το DABoxide δεν μπορεί να εγκατασταθεί σε αυτόν τον φάκελο. Επιλέξτε έναν άλλον." \
    "Τοποθέτηση εικονιδίου στην επιφάνεια εργασίας" \
    "Διαγραφή και των σταθμών και των ρυθμίσεών μου"

!insertmacro TEXTS ESTONIAN \
    "Digiraadio sinu arvutis" \
    "DABoxide on juba paigaldatud" \
    "Mida soovid teha?" \
    "Praegu paigaldatud: versioon $Old" \
    "Paigalda versioon ${VERSION}" \
    "Sinu jaamad ja seaded jäävad alles." \
    "Eemalda DABoxide" \
    "DABoxide töötab ja tuleb enne sulgeda. Kas sulgeda kohe?" \
    "DABoxide’i ei saa sellesse kausta paigaldada. Vali mõni teine." \
    "Pane ikoon töölauale" \
    "Kustuta ka minu jaamad ja seaded"

!insertmacro TEXTS LUXEMBOURGISH \
    "Digitalradio fir däi Computer" \
    "DABoxide ass schonn installéiert" \
    "Wat wëllt Dir maachen?" \
    "Elo installéiert: Versioun $Old" \
    "Versioun ${VERSION} installéieren" \
    "Är Senderen an Astellunge bleiwen erhalen." \
    "DABoxide ewechhuelen" \
    "DABoxide leeft a muss fir d’éischt zougemaach ginn. Elo zoumaachen?" \
    "DABoxide kann net an dësem Dossier installéiert ginn. Wielt wgl. en aneren." \
    "Eng Ikon op de Schreifdësch leeën" \
    "Och meng Senderen an Astellunge läschen"

!insertmacro TEXTS UKRAINIAN \
    "Цифрове радіо для вашого комп’ютера" \
    "DABoxide вже встановлено" \
    "Що ви хочете зробити?" \
    "Зараз встановлено: версія $Old" \
    "Встановити версію ${VERSION}" \
    "Ваші станції та налаштування збережуться." \
    "Видалити DABoxide" \
    "DABoxide працює, і його потрібно спершу закрити. Закрити зараз?" \
    "DABoxide не можна встановити в цю теку. Виберіть іншу." \
    "Додати значок на стільницю" \
    "Видалити також мої станції та налаштування"

!insertmacro TEXTS TURKISH \
    "Bilgisayarınız için dijital radyo" \
    "DABoxide zaten yüklü" \
    "Ne yapmak istersiniz?" \
    "Şu anda yüklü: sürüm $Old" \
    "${VERSION} sürümünü yükle" \
    "İstasyonlarınız ve ayarlarınız korunur." \
    "DABoxide uygulamasını kaldır" \
    "DABoxide çalışıyor ve önce kapatılması gerekiyor. Şimdi kapatılsın mı?" \
    "DABoxide bu klasöre yüklenemiyor. Lütfen başka bir klasör seçin." \
    "Masaüstüne simge koy" \
    "İstasyonlarımı ve ayarlarımı da sil"

!insertmacro TEXTS ARABIC \
    "راديو رقمي لجهاز الكمبيوتر" \
    "‏DABoxide مثبّت بالفعل" \
    "ماذا تريد أن تفعل؟" \
    "المثبّت الآن: الإصدار $Old" \
    "تثبيت الإصدار ${VERSION}" \
    "ستبقى محطاتك وإعداداتك محفوظة." \
    "إزالة DABoxide" \
    "‏DABoxide قيد التشغيل ويجب إغلاقه أولاً. هل تريد إغلاقه الآن؟" \
    "لا يمكن تثبيت DABoxide في هذا المجلد. يُرجى اختيار مجلد آخر." \
    "وضع أيقونة على سطح المكتب" \
    "حذف محطاتي وإعداداتي أيضًا"

!insertmacro TEXTS FARSI \
    "رادیوی دیجیتال برای رایانهٔ شما" \
    "‏DABoxide از قبل نصب شده است" \
    "می‌خواهید چه کار کنید؟" \
    "نسخهٔ نصب‌شده: $Old" \
    "نصب نسخهٔ ${VERSION}" \
    "ایستگاه‌ها و تنظیمات شما حفظ می‌شوند." \
    "حذف DABoxide" \
    "‏DABoxide در حال اجراست و باید اول بسته شود. الان بسته شود؟" \
    "نمی‌توان DABoxide را در این پوشه نصب کرد. لطفاً پوشهٔ دیگری انتخاب کنید." \
    "گذاشتن نماد روی میزکار" \
    "ایستگاه‌ها و تنظیمات من هم پاک شوند"

!insertmacro TEXTS KOREAN \
    "컴퓨터로 듣는 디지털 라디오" \
    "DABoxide가 이미 설치되어 있습니다" \
    "무엇을 하시겠습니까?" \
    "현재 설치됨: 버전 $Old" \
    "버전 ${VERSION} 설치" \
    "방송국과 설정은 그대로 유지됩니다." \
    "DABoxide 제거" \
    "DABoxide가 실행 중이므로 먼저 닫아야 합니다. 지금 닫을까요?" \
    "이 폴더에는 DABoxide를 설치할 수 없습니다. 다른 폴더를 선택하세요." \
    "바탕 화면에 아이콘 만들기" \
    "내 방송국과 설정도 삭제"
