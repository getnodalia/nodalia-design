// SPDX-License-Identifier: MIT
//! The words of the choice, in the languages the apps share, so each app does not translate them
//! again. A language that is not here reads English.

use crate::Style;

/// The words of one language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Texts {
    /// The setting's name, for apps that label their rows.
    pub title: &'static str,
    face: &'static str,
    work: &'static str,
    piece: &'static str,
    /// Where the choice does not reach the app while it is closed: macOS and Windows.
    pub closed: &'static str,
    /// The system or the disk refused.
    pub failed: &'static str,
}

impl Texts {
    /// The name of a style.
    pub fn style(&self, style: Style) -> &'static str {
        match style {
            Style::Face => self.face,
            Style::Work => self.work,
            Style::Piece => self.piece,
        }
    }
}

/// The words for a language code such as `es`, `pt-BR` or `zh_Hant`.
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
    let [title, face, work, piece, closed, failed] = row.map_or([""; 6], |(_, row)| *row);
    Texts {
        title,
        face,
        work,
        piece,
        closed,
        failed,
    }
}

type Row = (&'static str, [&'static str; 6]);

#[rustfmt::skip]
const TABLE: &[Row] = &[
    ("en", ["App icon", "The face", "The work", "The object", "While the app is closed, the system shows its usual icon.", "The icon could not be changed."]),
    ("es", ["Icono de la app", "La cara", "La obra", "La pieza", "Con la app cerrada, el sistema muestra su icono habitual.", "No se pudo cambiar el icono."]),
    ("ar", ["أيقونة التطبيق", "الوجه", "العمل", "الأداة", "عندما يكون التطبيق مغلقًا، يعرض النظام أيقونته المعتادة.", "تعذّر تغيير الأيقونة."]),
    ("bg", ["Икона на приложението", "Лицето", "Творбата", "Предметът", "Когато приложението е затворено, системата показва обичайната му икона.", "Иконата не можа да бъде сменена."]),
    ("bs", ["Ikona aplikacije", "Lice", "Djelo", "Predmet", "Dok je aplikacija zatvorena, sistem prikazuje njenu uobičajenu ikonu.", "Ikona se nije mogla promijeniti."]),
    ("cs", ["Ikona aplikace", "Tvář", "Dílo", "Předmět", "Když je aplikace zavřená, systém zobrazuje její obvyklou ikonu.", "Ikonu se nepodařilo změnit."]),
    ("da", ["Appikon", "Ansigtet", "Værket", "Genstanden", "Når appen er lukket, viser systemet dens sædvanlige ikon.", "Ikonet kunne ikke ændres."]),
    ("de", ["App-Symbol", "Das Gesicht", "Das Werk", "Der Gegenstand", "Bei geschlossener App zeigt das System das übliche Symbol.", "Das Symbol konnte nicht geändert werden."]),
    ("fi", ["Sovelluksen kuvake", "Kasvot", "Teos", "Esine", "Kun sovellus on suljettu, järjestelmä näyttää sen tavallisen kuvakkeen.", "Kuvaketta ei voitu vaihtaa."]),
    ("fr", ["Icône de l’app", "Le visage", "L’œuvre", "L’objet", "Lorsque l’app est fermée, le système affiche son icône habituelle.", "Impossible de changer l’icône."]),
    ("he", ["סמל היישום", "הפנים", "היצירה", "החפץ", "כשהיישום סגור, המערכת מציגה את הסמל הרגיל שלו.", "לא ניתן היה לשנות את הסמל."]),
    ("hu", ["Alkalmazásikon", "Az arc", "A mű", "A tárgy", "Amikor az alkalmazás be van zárva, a rendszer a szokásos ikonját mutatja.", "Az ikont nem sikerült módosítani."]),
    ("id", ["Ikon aplikasi", "Wajah", "Karya", "Benda", "Saat aplikasi ditutup, sistem menampilkan ikon biasanya.", "Ikon tidak dapat diubah."]),
    ("it", ["Icona dell’app", "Il volto", "L’opera", "L’oggetto", "Quando l’app è chiusa, il sistema mostra la sua icona abituale.", "Impossibile cambiare l’icona."]),
    ("ja", ["アプリのアイコン", "顔", "作品", "道具", "アプリを閉じている間は、システムには通常のアイコンが表示されます。", "アイコンを変更できませんでした。"]),
    ("ka", ["აპის ხატულა", "სახე", "ნამუშევარი", "საგანი", "როცა აპი დახურულია, სისტემა მის ჩვეულებრივ ხატულას აჩვენებს.", "ხატულის შეცვლა ვერ მოხერხდა."]),
    ("ko", ["앱 아이콘", "얼굴", "작품", "도구", "앱이 닫혀 있는 동안에는 시스템에 기본 아이콘이 표시됩니다.", "아이콘을 변경할 수 없습니다."]),
    ("nb", ["Appikon", "Ansiktet", "Verket", "Gjenstanden", "Når appen er lukket, viser systemet det vanlige ikonet.", "Ikonet kunne ikke endres."]),
    ("nl", ["App-pictogram", "Het gezicht", "Het werk", "Het voorwerp", "Als de app gesloten is, toont het systeem het gebruikelijke pictogram.", "Het pictogram kon niet worden gewijzigd."]),
    ("pl", ["Ikona aplikacji", "Twarz", "Dzieło", "Przedmiot", "Gdy aplikacja jest zamknięta, system pokazuje jej zwykłą ikonę.", "Nie udało się zmienić ikony."]),
    ("pt", ["Ícone do app", "O rosto", "A obra", "O objeto", "Com o app fechado, o sistema mostra o ícone habitual.", "Não foi possível mudar o ícone."]),
    ("ro", ["Pictograma aplicației", "Chipul", "Opera", "Obiectul", "Când aplicația este închisă, sistemul afișează pictograma obișnuită.", "Pictograma nu a putut fi schimbată."]),
    ("ru", ["Значок приложения", "Лицо", "Творение", "Предмет", "Когда приложение закрыто, система показывает его обычный значок.", "Не удалось изменить значок."]),
    ("sr", ["Икона апликације", "Лице", "Дело", "Предмет", "Док је апликација затворена, систем приказује њену уобичајену икону.", "Икона није могла да се промени."]),
    ("sv", ["Appikon", "Ansiktet", "Verket", "Föremålet", "När appen är stängd visar systemet dess vanliga ikon.", "Ikonen kunde inte ändras."]),
    ("tr", ["Uygulama simgesi", "Yüz", "Eser", "Nesne", "Uygulama kapalıyken sistem her zamanki simgesini gösterir.", "Simge değiştirilemedi."]),
    ("uk", ["Значок застосунку", "Обличчя", "Творіння", "Предмет", "Коли застосунок закрито, система показує його звичайний значок.", "Не вдалося змінити значок."]),
    ("vi", ["Biểu tượng ứng dụng", "Gương mặt", "Tác phẩm", "Đồ vật", "Khi ứng dụng đóng, hệ thống hiển thị biểu tượng thông thường.", "Không thể đổi biểu tượng."]),
    ("zh-hans", ["应用图标", "面孔", "作品", "器物", "应用关闭时，系统会显示其常规图标。", "无法更改图标。"]),
    ("zh-hant", ["應用程式圖示", "面孔", "作品", "器物", "應用程式關閉時，系統會顯示其一般圖示。", "無法變更圖示。"]),
    ("ca", ["Icona de l’app", "La cara", "L’obra", "La peça", "Amb l’app tancada, el sistema mostra la seva icona habitual.", "No s’ha pogut canviar la icona."]),
    ("el", ["Εικονίδιο εφαρμογής", "Το πρόσωπο", "Το έργο", "Το αντικείμενο", "Όταν η εφαρμογή είναι κλειστή, το σύστημα εμφανίζει το συνηθισμένο της εικονίδιο.", "Δεν ήταν δυνατή η αλλαγή του εικονιδίου."]),
    ("hi", ["ऐप का आइकन", "चेहरा", "कृति", "वस्तु", "ऐप बंद होने पर सिस्टम उसका सामान्य आइकन दिखाता है।", "आइकन बदला नहीं जा सका।"]),
    ("gu", ["ઍપનું આઇકન", "ચહેરો", "કૃતિ", "વસ્તુ", "ઍપ બંધ હોય ત્યારે સિસ્ટમ તેનું સામાન્ય આઇકન બતાવે છે.", "આઇકન બદલી શકાયું નહીં."]),
    ("az", ["Tətbiq ikonu", "Üz", "Əsər", "Əşya", "Tətbiq bağlı olduqda sistem onun adi ikonunu göstərir.", "İkonu dəyişmək mümkün olmadı."]),
    ("ta", ["செயலி ஐகான்", "முகம்", "படைப்பு", "பொருள்", "செயலி மூடப்பட்டிருக்கும்போது, கணினி அதன் வழக்கமான ஐகானைக் காட்டும்.", "ஐகானை மாற்ற முடியவில்லை."]),
    ("th", ["ไอคอนแอป", "ใบหน้า", "ผลงาน", "สิ่งของ", "เมื่อปิดแอป ระบบจะแสดงไอคอนปกติของแอป", "เปลี่ยนไอคอนไม่ได้"]),
    ("ur", ["ایپ کا آئیکن", "چہرہ", "کام", "چیز", "ایپ بند ہونے پر سسٹم اس کا معمول کا آئیکن دکھاتا ہے۔", "آئیکن تبدیل نہیں ہو سکا۔"]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_is_complete_and_tells_the_styles_apart() {
        assert_eq!(TABLE.len(), 38);
        for (code, row) in TABLE {
            assert!(row.iter().all(|s| !s.trim().is_empty()), "{code}");
            let words = texts(code);
            let names = Style::ALL.map(|style| words.style(style));
            assert!(
                names[0] != names[1] && names[1] != names[2] && names[0] != names[2],
                "{code}"
            );
            assert!(*code == "en" || words != texts("en"), "{code}");
        }
    }

    #[test]
    fn codes_are_matched_the_way_the_apps_write_them() {
        assert_eq!(texts("es-ES"), texts("es"));
        assert_eq!(texts("zh_TW"), texts("zh-hant"));
        assert_eq!(texts("zh-CN"), texts("zh-hans"));
        assert_eq!(texts("no"), texts("nb"));
        assert_eq!(texts("xx"), texts("en"));
        assert_eq!(texts(""), texts("en"));
        assert_eq!(texts("es").style(Style::Face), "La cara");
    }
}
