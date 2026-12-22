// SPDX-License-Identifier: MIT
//! The banner's own sentences, in the languages the apps share, so each app does not translate them
//! again. A language that is not here reads English.

/// The sentences of one language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Texts {
    /// Label of the Preferences choice for [`crate::preference::set_stay`].
    pub stay: &'static str,
    /// Its first option: no minimum.
    pub until_ready: &'static str,
    at_least: &'static str,
    pub(crate) preparing: &'static str,
    failed: &'static str,
    pub(crate) copy_kept: &'static str,
    pub(crate) open_normally: &'static str,
    pub(crate) open_defaults: &'static str,
}

impl Texts {
    /// The option for `seconds` of [`crate::preference::STAYS`].
    pub fn stay_option(&self, seconds: u64) -> String {
        if seconds == 0 {
            self.until_ready.to_owned()
        } else {
            self.at_least.replace("{n}", &seconds.to_string())
        }
    }

    pub(crate) fn failed(&self, app: &str) -> String {
        self.failed.replace("{app}", app)
    }
}

/// The sentences for a language code such as `es`, `pt-BR` or `zh_Hant`.
pub fn texts(language: &str) -> Texts {
    let code = language.to_ascii_lowercase().replace('_', "-");
    let base = code.split('-').next().unwrap_or_default();
    let key = match base {
        "zh" if ["hant", "tw", "hk", "mo"].iter().any(|t| code.contains(t)) => "zh-hant",
        "zh" => "zh-hans",
        "no" | "nn" => "nb",
        "iw" => "he",
        "in" => "id",
        "mo" => "ro",
        other => other,
    };
    let row = TABLE.iter().find(|(c, _)| *c == key).or(TABLE.first());
    let [stay, until_ready, at_least, preparing, failed, copy_kept, open_normally, open_defaults] =
        row.map_or([""; 8], |(_, row)| *row);
    Texts {
        stay,
        until_ready,
        at_least,
        preparing,
        failed,
        copy_kept,
        open_normally,
        open_defaults,
    }
}

type Row = (&'static str, [&'static str; 8]);

#[rustfmt::skip]
const TABLE: &[Row] = &[
    ("en", ["Keep the banner on screen", "Until the app is ready", "At least {n} s", "Preparing the window…", "{app} did not finish opening the last times", "Your current settings are kept as a copy.", "Open normally", "Open with default settings"]),
    ("es", ["Mantener el banner en pantalla", "Hasta que la app esté lista", "Al menos {n} s", "Preparando la ventana…", "{app} no terminó de abrirse las últimas veces", "Se guarda una copia de tus ajustes actuales.", "Abrir normalmente", "Abrir con los ajustes predeterminados"]),
    ("ar", ["إبقاء الشعار على الشاشة", "حتى يصبح التطبيق جاهزًا", "{n} ث على الأقل", "جارٍ تجهيز النافذة…", "لم يكتمل فتح {app} في المرات الأخيرة", "يتم الاحتفاظ بنسخة من إعداداتك الحالية.", "فتح عادي", "فتح بالإعدادات الافتراضية"]),
    ("bg", ["Задържане на банера на екрана", "Докато приложението е готово", "Поне {n} сек", "Подготвяне на прозореца…", "{app} не успя да се отвори последните пъти", "Запазва се копие на текущите ви настройки.", "Нормално отваряне", "Отваряне с настройки по подразбиране"]),
    ("bs", ["Zadrži baner na ekranu", "Dok aplikacija ne bude spremna", "Najmanje {n} s", "Priprema prozora…", "{app} se posljednjih puta nije do kraja otvorio", "Kopija vaših trenutnih postavki se čuva.", "Otvori normalno", "Otvori sa zadanim postavkama"]),
    ("cs", ["Ponechat banner na obrazovce", "Dokud není aplikace připravena", "Alespoň {n} s", "Příprava okna…", "{app} se naposledy nepodařilo otevřít", "Kopie vašeho současného nastavení se uchová.", "Otevřít normálně", "Otevřít s výchozím nastavením"]),
    ("da", ["Behold banneret på skærmen", "Indtil appen er klar", "Mindst {n} sek.", "Klargør vinduet…", "{app} blev ikke færdig med at åbne de seneste gange", "Der gemmes en kopi af dine nuværende indstillinger.", "Åbn normalt", "Åbn med standardindstillinger"]),
    ("de", ["Banner auf dem Bildschirm lassen", "Bis die App bereit ist", "Mindestens {n} s", "Fenster wird vorbereitet…", "{app} wurde die letzten Male nicht vollständig geöffnet", "Eine Kopie Ihrer aktuellen Einstellungen bleibt erhalten.", "Normal öffnen", "Mit Standardeinstellungen öffnen"]),
    ("fi", ["Pidä banneri näytössä", "Kunnes sovellus on valmis", "Vähintään {n} s", "Valmistellaan ikkunaa…", "{app} ei avautunut loppuun viime kerroilla", "Nykyisistä asetuksistasi säilytetään kopio.", "Avaa normaalisti", "Avaa oletusasetuksilla"]),
    ("fr", ["Garder la bannière à l’écran", "Jusqu’à ce que l’app soit prête", "Au moins {n} s", "Préparation de la fenêtre…", "{app} n’a pas fini de s’ouvrir les dernières fois", "Une copie de vos réglages actuels est conservée.", "Ouvrir normalement", "Ouvrir avec les réglages par défaut"]),
    ("he", ["השארת הכרזה על המסך", "עד שהיישום מוכן", "לפחות {n} שנ׳", "החלון בהכנה…", "הפתיחה של {app} לא הושלמה בפעמים האחרונות", "עותק של ההגדרות הנוכחיות נשמר.", "פתיחה רגילה", "פתיחה עם הגדרות ברירת המחדל"]),
    ("hu", ["A nyitókép a képernyőn marad", "Amíg az alkalmazás el nem készül", "Legalább {n} mp", "Az ablak előkészítése…", "A(z) {app} az utóbbi alkalmakkor nem nyílt meg teljesen", "A jelenlegi beállításokról másolat marad.", "Megnyitás normál módon", "Megnyitás alapbeállításokkal"]),
    ("id", ["Pertahankan banner di layar", "Sampai aplikasi siap", "Minimal {n} dtk", "Menyiapkan jendela…", "{app} tidak selesai dibuka beberapa kali terakhir", "Salinan pengaturan Anda saat ini disimpan.", "Buka seperti biasa", "Buka dengan pengaturan bawaan"]),
    ("it", ["Mantieni il banner sullo schermo", "Finché l’app non è pronta", "Almeno {n} s", "Preparazione della finestra…", "{app} non ha completato l’apertura le ultime volte", "Viene conservata una copia delle impostazioni attuali.", "Apri normalmente", "Apri con le impostazioni predefinite"]),
    ("ja", ["バナーを表示する時間", "アプリの準備ができるまで", "{n} 秒以上", "ウインドウを準備中…", "{app} は前回まで起動が完了しませんでした", "現在の設定はコピーとして保存されます。", "通常どおり開く", "初期設定で開く"]),
    ("ka", ["ბანერის ეკრანზე დატოვება", "სანამ აპი მზად იქნება", "მინიმუმ {n} წმ", "ფანჯრის მომზადება…", "{app} ბოლო რამდენჯერმე ბოლომდე არ გაიხსნა", "თქვენი მიმდინარე პარამეტრების ასლი ინახება.", "ჩვეულებრივ გახსნა", "ნაგულისხმევი პარამეტრებით გახსნა"]),
    ("ko", ["배너를 화면에 유지", "앱이 준비될 때까지", "최소 {n}초", "창 준비 중…", "최근 {app} 열기가 완료되지 않았습니다", "현재 설정은 사본으로 보관됩니다.", "일반 열기", "기본 설정으로 열기"]),
    ("nb", ["Behold banneret på skjermen", "Til appen er klar", "Minst {n} s", "Klargjør vinduet…", "{app} ble ikke ferdig åpnet de siste gangene", "En kopi av de nåværende innstillingene beholdes.", "Åpne normalt", "Åpne med standardinnstillinger"]),
    ("nl", ["Banner op het scherm houden", "Tot de app klaar is", "Minstens {n} s", "Venster voorbereiden…", "{app} is de laatste keren niet volledig geopend", "Er wordt een kopie van je huidige instellingen bewaard.", "Normaal openen", "Openen met standaardinstellingen"]),
    ("pl", ["Pozostaw baner na ekranie", "Dopóki aplikacja nie będzie gotowa", "Co najmniej {n} s", "Przygotowywanie okna…", "{app} ostatnio nie otworzyła się do końca", "Kopia bieżących ustawień zostanie zachowana.", "Otwórz normalnie", "Otwórz z ustawieniami domyślnymi"]),
    ("pt", ["Manter o banner na tela", "Até o app estar pronto", "Pelo menos {n} s", "Preparando a janela…", "{app} não terminou de abrir nas últimas vezes", "Uma cópia das suas configurações atuais é mantida.", "Abrir normalmente", "Abrir com as configurações padrão"]),
    ("ro", ["Păstrează bannerul pe ecran", "Până când aplicația este gata", "Cel puțin {n} s", "Se pregătește fereastra…", "{app} nu s-a deschis complet ultimele dăți", "Se păstrează o copie a setărilor curente.", "Deschide normal", "Deschide cu setările implicite"]),
    ("ru", ["Держать баннер на экране", "Пока приложение не будет готово", "Не менее {n} с", "Подготовка окна…", "В последние разы {app} не удалось открыть до конца", "Копия текущих настроек сохраняется.", "Открыть как обычно", "Открыть с настройками по умолчанию"]),
    ("sr", ["Задржи банер на екрану", "Док апликација не буде спремна", "Најмање {n} с", "Припрема прозора…", "{app} се последњих пута није до краја отворио", "Копија ваших тренутних подешавања се чува.", "Отвори нормално", "Отвори са подразумеваним подешавањима"]),
    ("sv", ["Behåll bannern på skärmen", "Tills appen är klar", "Minst {n} s", "Förbereder fönstret…", "{app} öppnades inte helt de senaste gångerna", "En kopia av dina nuvarande inställningar sparas.", "Öppna som vanligt", "Öppna med standardinställningar"]),
    ("tr", ["Afişi ekranda tut", "Uygulama hazır olana kadar", "En az {n} sn", "Pencere hazırlanıyor…", "{app} son birkaç seferde tam olarak açılmadı", "Geçerli ayarlarınızın bir kopyası saklanır.", "Normal aç", "Varsayılan ayarlarla aç"]),
    ("uk", ["Тримати банер на екрані", "Доки програма не буде готова", "Щонайменше {n} с", "Підготовка вікна…", "Останніми разами {app} не вдалося відкрити до кінця", "Копія поточних налаштувань зберігається.", "Відкрити як зазвичай", "Відкрити з типовими налаштуваннями"]),
    ("vi", ["Giữ biểu ngữ trên màn hình", "Cho đến khi ứng dụng sẵn sàng", "Ít nhất {n} giây", "Đang chuẩn bị cửa sổ…", "{app} chưa mở xong trong những lần gần đây", "Một bản sao cài đặt hiện tại được giữ lại.", "Mở bình thường", "Mở với cài đặt mặc định"]),
    ("zh-hans", ["横幅停留时间", "直到应用准备就绪", "至少 {n} 秒", "正在准备窗口…", "{app} 最近几次未能完成启动", "当前设置会保留一份副本。", "正常打开", "使用默认设置打开"]),
    ("zh-hant", ["橫幅停留時間", "直到應用程式準備就緒", "至少 {n} 秒", "正在準備視窗…", "{app} 最近幾次未能完成啟動", "目前的設定會保留一份副本。", "正常開啟", "以預設設定開啟"]),
    ("ca", ["Mantén el bàner a la pantalla", "Fins que l’app estigui a punt", "Almenys {n} s", "S’està preparant la finestra…", "{app} no s’ha acabat d’obrir les últimes vegades", "Es conserva una còpia de la configuració actual.", "Obre normalment", "Obre amb la configuració per defecte"]),
    ("el", ["Διατήρηση του banner στην οθόνη", "Μέχρι να είναι έτοιμη η εφαρμογή", "Τουλάχιστον {n} δ", "Προετοιμασία του παραθύρου…", "Το {app} δεν ολοκλήρωσε το άνοιγμα τις τελευταίες φορές", "Διατηρείται αντίγραφο των τρεχουσών ρυθμίσεων.", "Κανονικό άνοιγμα", "Άνοιγμα με τις προεπιλεγμένες ρυθμίσεις"]),
    ("hi", ["बैनर को स्क्रीन पर रखें", "ऐप तैयार होने तक", "कम से कम {n} से.", "विंडो तैयार हो रही है…", "{app} पिछली बार पूरी तरह नहीं खुला", "आपकी मौजूदा सेटिंग्स की एक प्रति रखी जाती है।", "सामान्य रूप से खोलें", "डिफ़ॉल्ट सेटिंग्स के साथ खोलें"]),
    ("gu", ["બેનરને સ્ક્રીન પર રાખો", "ઍપ તૈયાર થાય ત્યાં સુધી", "ઓછામાં ઓછી {n} સે.", "વિન્ડો તૈયાર થઈ રહી છે…", "{app} છેલ્લી વખત પૂરી રીતે ખૂલી નહોતી", "તમારા હાલનાં સેટિંગ્સની એક નકલ રાખવામાં આવે છે.", "સામાન્ય રીતે ખોલો", "ડિફૉલ્ટ સેટિંગ્સ સાથે ખોલો"]),
    ("az", ["Banneri ekranda saxla", "Tətbiq hazır olana qədər", "Ən azı {n} san", "Pəncərə hazırlanır…", "{app} son dəfələr tam açılmadı", "Cari parametrlərinizin surəti saxlanılır.", "Adi qaydada aç", "Standart parametrlərlə aç"]),
    ("ta", ["பதாகையைத் திரையில் வைத்திரு", "செயலி தயாராகும் வரை", "குறைந்தது {n} வி", "சாளரம் தயாராகிறது…", "{app} கடந்த முறைகளில் முழுமையாகத் திறக்கவில்லை", "உங்கள் தற்போதைய அமைப்புகளின் நகல் வைக்கப்படும்.", "வழக்கமாகத் திற", "இயல்புநிலை அமைப்புகளுடன் திற"]),
    ("th", ["คงแบนเนอร์ไว้บนหน้าจอ", "จนกว่าแอปจะพร้อม", "อย่างน้อย {n} วิ", "กำลังเตรียมหน้าต่าง…", "{app} เปิดไม่สำเร็จในครั้งล่าสุด", "จะเก็บสำเนาการตั้งค่าปัจจุบันของคุณไว้", "เปิดตามปกติ", "เปิดด้วยการตั้งค่าเริ่มต้น"]),
    ("ur", ["بینر کو اسکرین پر رکھیں", "ایپ تیار ہونے تک", "کم از کم {n} سیکنڈ", "ونڈو تیار ہو رہی ہے…", "{app} پچھلی بار مکمل طور پر نہیں کھلی", "آپ کی موجودہ ترتیبات کی ایک نقل رکھی جاتی ہے۔", "معمول کے مطابق کھولیں", "طے شدہ ترتیبات کے ساتھ کھولیں"]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_is_complete_and_keeps_its_placeholders() {
        assert_eq!(TABLE.len(), 38);
        for (code, row) in TABLE {
            assert!(row.iter().all(|s| !s.trim().is_empty()), "{code}");
            assert!(row[2].contains("{n}"), "{code}");
            assert!(row[4].contains("{app}"), "{code}");
        }
    }

    #[test]
    fn codes_are_matched_the_way_the_apps_write_them() {
        assert_eq!(texts("es-ES"), texts("es"));
        assert_eq!(texts("pt-BR"), texts("pt"));
        assert_eq!(texts("zh_TW"), texts("zh-hant"));
        assert_eq!(texts("zh-CN"), texts("zh-hans"));
        assert_ne!(texts("zh-hant"), texts("zh-hans"));
        assert_eq!(texts("no"), texts("nb"));
        assert_eq!(texts("xx"), texts("en"));
        assert_eq!(texts(""), texts("en"));
    }

    #[test]
    fn options_read_as_sentences() {
        let t = texts("es");
        assert_eq!(t.stay_option(0), "Hasta que la app esté lista");
        assert_eq!(t.stay_option(3), "Al menos 3 s");
    }
}
