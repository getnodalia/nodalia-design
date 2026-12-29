// SPDX-License-Identifier: MIT
pub(super) struct Labels {
    pub edit: &'static str,
    pub open: &'static str,
    pub save: &'static str,
    pub name: &'static str,
    pub refresh: &'static str,
    pub saved: &'static str,
    pub conflict: &'static str,
    pub empty: &'static str,
    pub cancel: &'static str,
}

pub(super) fn get(code: &str) -> Labels {
    let [open, save, name, refresh, saved, conflict, empty] = match code {
        "es" => ["Abrir una copia", "Guardar una copia", "Nombre del archivo", "Actualizar", "Copia guardada", "El archivo ya existe o ha cambiado. Actualiza la lista o cambia el nombre.", "No hay archivos compatibles"],
        "ar" => ["فتح نسخة", "حفظ نسخة", "اسم الملف", "تحديث", "تم حفظ النسخة", "الملف موجود أو تغير. حدّث القائمة أو اختر اسمًا آخر.", "لا توجد ملفات متوافقة"],
        "bg" => ["Отваряне на копие", "Запазване на копие", "Име на файл", "Обновяване", "Копието е запазено", "Файлът съществува или е променен. Обновете или изберете друго име.", "Няма съвместими файлове"],
        "bs" => ["Otvori kopiju", "Sačuvaj kopiju", "Naziv datoteke", "Osvježi", "Kopija sačuvana", "Datoteka postoji ili je izmijenjena. Osvježite ili promijenite naziv.", "Nema podržanih datoteka"],
        "cs" => ["Otevřít kopii", "Uložit kopii", "Název souboru", "Obnovit", "Kopie uložena", "Soubor existuje nebo se změnil. Obnovte seznam nebo změňte název.", "Žádné kompatibilní soubory"],
        "da" => ["Åbn en kopi", "Gem en kopi", "Filnavn", "Opdater", "Kopi gemt", "Filen findes eller er ændret. Opdater eller vælg et andet navn.", "Ingen kompatible filer"],
        "de" => ["Kopie öffnen", "Kopie speichern", "Dateiname", "Aktualisieren", "Kopie gespeichert", "Datei vorhanden oder geändert. Aktualisieren oder anderen Namen wählen.", "Keine passenden Dateien"],
        "fi" => ["Avaa kopio", "Tallenna kopio", "Tiedostonimi", "Päivitä", "Kopio tallennettu", "Tiedosto on jo olemassa tai muuttunut. Päivitä tai vaihda nimi.", "Ei yhteensopivia tiedostoja"],
        "fr" => ["Ouvrir une copie", "Enregistrer une copie", "Nom du fichier", "Actualiser", "Copie enregistrée", "Le fichier existe ou a changé. Actualisez ou changez de nom.", "Aucun fichier compatible"],
        "he" => ["פתיחת עותק", "שמירת עותק", "שם הקובץ", "רענון", "העותק נשמר", "הקובץ קיים או השתנה. יש לרענן או לשנות את השם.", "אין קבצים תואמים"],
        "hu" => ["Másolat megnyitása", "Másolat mentése", "Fájlnév", "Frissítés", "Másolat mentve", "A fájl létezik vagy módosult. Frissítsen vagy válasszon másik nevet.", "Nincs megfelelő fájl"],
        "id" => ["Buka salinan", "Simpan salinan", "Nama berkas", "Muat ulang", "Salinan disimpan", "Berkas sudah ada atau berubah. Muat ulang atau ganti nama.", "Tidak ada berkas yang sesuai"],
        "it" => ["Apri una copia", "Salva una copia", "Nome file", "Aggiorna", "Copia salvata", "Il file esiste o è cambiato. Aggiorna o cambia nome.", "Nessun file compatibile"],
        "ja" => ["コピーを開く", "コピーを保存", "ファイル名", "更新", "コピーを保存しました", "ファイルが存在するか変更されました。更新するか名前を変更してください。", "対応するファイルはありません"],
        "ka" => ["ასლის გახსნა", "ასლის შენახვა", "ფაილის სახელი", "განახლება", "ასლი შენახულია", "ფაილი არსებობს ან შეიცვალა. განაახლეთ ან შეცვალეთ სახელი.", "თავსებადი ფაილები არ არის"],
        "ko" => ["복사본 열기", "복사본 저장", "파일 이름", "새로 고침", "복사본 저장됨", "파일이 이미 있거나 변경되었습니다. 새로 고치거나 다른 이름을 선택하세요.", "호환되는 파일 없음"],
        "nb" => ["Åpne en kopi", "Lagre en kopi", "Filnavn", "Oppdater", "Kopi lagret", "Filen finnes eller er endret. Oppdater eller bruk et annet navn.", "Ingen kompatible filer"],
        "nl" => ["Kopie openen", "Kopie opslaan", "Bestandsnaam", "Vernieuwen", "Kopie opgeslagen", "Bestand bestaat of is gewijzigd. Vernieuw of kies een andere naam.", "Geen geschikte bestanden"],
        "pl" => ["Otwórz kopię", "Zapisz kopię", "Nazwa pliku", "Odśwież", "Zapisano kopię", "Plik istnieje lub został zmieniony. Odśwież lub wybierz inną nazwę.", "Brak zgodnych plików"],
        "pt-BR" | "pt-br" => ["Abrir uma cópia", "Salvar uma cópia", "Nome do arquivo", "Atualizar", "Cópia salva", "O arquivo existe ou mudou. Atualize ou escolha outro nome.", "Nenhum arquivo compatível"],
        "ro" => ["Deschide o copie", "Salvează o copie", "Nume fișier", "Reîncarcă", "Copie salvată", "Fișierul există sau a fost modificat. Reîncarcă sau schimbă numele.", "Nu există fișiere compatibile"],
        "ru" => ["Открыть копию", "Сохранить копию", "Имя файла", "Обновить", "Копия сохранена", "Файл существует или изменён. Обновите список или укажите другое имя.", "Нет подходящих файлов"],
        "sr" => ["Отвори копију", "Сачувај копију", "Име датотеке", "Освежи", "Копија је сачувана", "Датотека постоји или је промењена. Освежите или изаберите друго име.", "Нема подржаних датотека"],
        "sv" => ["Öppna en kopia", "Spara en kopia", "Filnamn", "Uppdatera", "Kopia sparad", "Filen finns eller har ändrats. Uppdatera eller välj ett annat namn.", "Inga kompatibla filer"],
        "tr" => ["Kopya aç", "Kopya kaydet", "Dosya adı", "Yenile", "Kopya kaydedildi", "Dosya var veya değişti. Yenileyin ya da başka ad seçin.", "Uyumlu dosya yok"],
        "uk" => ["Відкрити копію", "Зберегти копію", "Ім’я файлу", "Оновити", "Копію збережено", "Файл існує або змінився. Оновіть список чи змініть ім’я.", "Немає сумісних файлів"],
        "vi" => ["Mở bản sao", "Lưu bản sao", "Tên tệp", "Làm mới", "Đã lưu bản sao", "Tệp đã có hoặc đã thay đổi. Làm mới hoặc đổi tên.", "Không có tệp phù hợp"],
        "zh-CN" | "zh-hans" => ["打开副本", "保存副本", "文件名", "刷新", "已保存副本", "文件已存在或已更改。请刷新或重命名。", "没有兼容的文件"],
        "zh-TW" | "zh-hant" => ["開啟副本", "儲存副本", "檔案名稱", "重新整理", "已儲存副本", "檔案已存在或已變更。請重新整理或重新命名。", "沒有相容的檔案"],
        _ => ["Open a copy", "Save a copy", "File name", "Refresh", "Copy saved", "The file exists or changed. Refresh or choose another name.", "No compatible files"],
    };
    let cancel = crate::labels::for_language(code).cancel;
    let edit = match code {
        "es" => "Editar en la nube",
        "de" => "In der Cloud bearbeiten",
        "fr" => "Modifier dans le cloud",
        "it" => "Modifica nel cloud",
        "pt-BR" | "pt-br" => "Editar na nuvem",
        _ => "Edit in cloud",
    };
    Labels { edit, open, save, name, refresh, saved, conflict, empty, cancel }
}
