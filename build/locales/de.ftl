app-name = PractiCal
nav-calendar = Kalender
nav-contacts = Kontakte
nav-tasks = Aufgaben
nav-history = Änderungen
nav-settings = Einstellungen
source-code = Quelltext (AGPL-3.0)
logout = Abmelden
scheme-toggle = Farbschema wechseln
search-placeholder = Suchen: Termine, Kontakte, Aufgaben, Datum, …
filter = Filter
filter-calendars = Kalender
filter-addressbooks = Adressbücher
filter-all = Alle
filter-pin = Schnellwahl neben dem Filter
filter-none = Keine
login-title = Anmelden
login-with = Anmelden mit { $name }
login-redirecting = Weiterleitung zur Anmeldung …
login-username = Benutzername
login-password = Passwort
login-submit = Anmelden
login-failed = Anmeldung fehlgeschlagen.
login-too-many = Zu viele Fehlversuche – bitte eine Minute warten und es dann erneut versuchen.
login-hint = Der Zugang gilt für jeden RustiCal-Account. Ein neues Konto entsteht bei der ersten Anmeldung unter { $dav }.
login-hint-signup = Der Zugang gilt für jeden Account des Single Sign-on. Ein neues Konto entsteht hier bei der ersten Anmeldung.
login-no-account = Zu dieser Anmeldung gibt es noch kein Konto.
login-create-account = Konto bei RustiCal anlegen
login-id-rejected = Der Benutzername aus dem Single Sign-on ist als Kontoname nicht erlaubt.
tab-account = Verbundene Geräte
tab-groups = Gruppen
tab-collections = Kalender & Adressbücher
tab-trash = Papierkorb
tab-categories = Kategorien
cat-hint = Eine Kategorie kann Einstellungen eines Termins vorbelegen (Vorlage, im Termin änderbar) oder festlegen (Vorgabe, im Termin gesperrt). Bei mehreren Kategorien gewinnt die im Termin weiter oben stehende. Vorgaben gelten nur in dieser Oberfläche und in deinen eigenen Kalendern samt denen deiner Gruppen; in geteilten Kalendern belegen sie neue Termine nur vor. Andere Kalender-Apps ändern frei.
cat-share-label = Regeln teilen
cat-share = Meine Kategorie-Regeln teilen
cat-share-hint = Wenn du jemandem einen Kalender freigibst, sieht diese Person deine Regel zu einer Kategorie, die sie selbst sieht, und kann sie übernehmen. Eine gemeinsame Gruppe reicht dafür nicht. Umgekehrt erscheint die Regel einer Person, die dir einen Kalender freigibt, hier bei der Kategorie, wenn sie von deiner abweicht.
cat-count = { $n ->
    [one] { $n } Termin
   *[other] { $n } Termine
}
cat-none = Noch keine Kategorien.
cat-add = Neue Kategorie
tab-general = Allgemein
pref-sec-alarms = Erinnerungen
groups-intro = Eine Gruppe gehört ihren Mitgliedern: jedes Mitglied darf Mitglieder aufnehmen oder entfernen, Kalender und Adressbücher der Gruppe anlegen und die Gruppe löschen.
group-name-placeholder = Neue Gruppe, z. B. Familie
group-create = Gruppe anlegen
group-leave = Austreten
group-delete = Gruppe löschen …
group-delete-explain = Löscht die Gruppe „{ $name }“ mit allen Kalendern und Adressbüchern.
group-purge-explain = Löscht die Gruppe „{ $name }“ mit allen Kalendern und Adressbüchern endgültig. Das lässt sich nicht rückgängig machen.
confirm-type = Zum Bestätigen eintippen:
group-delete-confirm = In den Papierkorb
groups-none = Du bist in keiner Gruppe.
member-remove = entfernen
member-pick = Mitglied auswählen …
member-add = Aufnehmen
n-calendars = { $n ->
    [one] 1 Kalender
   *[other] { $n } Kalender
}
n-addressbooks = { $n ->
    [one] 1 Adressbuch
   *[other] { $n } Adressbücher
}
trash-retention = { $days ->
    [one] Im Papierkorb bleibt alles { $days } Tag wiederherstellbar.
   *[other] Im Papierkorb bleibt alles { $days } Tage wiederherstellbar.
}
calendars = Kalender
addressbooks = Adressbücher
col-first-calendar = Mein Kalender
col-first-addressbook = Meine Kontakte
col-name = Name
col-owner = Gehört zu
col-components = Inhalte
col-color = Farbe
col-description = Beschreibung
col-created = Erstellt
group = Gruppe
subscription = Abo
timezone = Zeitzone
save = Speichern
create = Anlegen
delete = Löschen
restore = Wiederherstellen
purge = Endgültig löschen
purge-confirm = Endgültig löschen
expires = läuft ab am
deleted-by = gelöscht von { $name }
calendar-create = Kalender anlegen …
calendar-import = Kalender importieren …
set-import-calendar = Kalender importieren
imp-choose = Von .ics-Datei …
imp-hint = Aus der Quelle entsteht ein neuer Kalender. Name, Beschreibung, Farbe und Zeitzone werden übernommen, soweit sie dort stehen – du kannst sie vor dem Import ändern.
imp-comp-hint = Was die Datei enthält, ist fest eingeschaltet.
imp-go = Importieren
addressbook-create = Adressbuch anlegen …
addressbook-import = Adressbuch importieren …
set-import-addressbook = Adressbuch importieren
imp-ab-hint = Aus der Quelle entsteht ein neues Adressbuch. vCard-Dateien tragen keinen Namen: vorgeschlagen wird der Dateiname – du kannst ihn vor dem Import ändern.
token-new-hint = Neues Passwort – jetzt kopieren, es wird nicht noch einmal angezeigt:
# "add a device" (settings › connected devices, routes::connect)
connect-hero-title = Deine Kalender auf all deinen Geräten
connect-hero-text = Termine, Kontakte und Aufgaben auf Smartphone, Tablet und Computer – immer synchron mit PractiCal.
connect-add = Gerät hinzufügen
devices-title = Meine verbundenen Geräte
devices-since = verbunden seit { $date }
devices-seen-hour = zuletzt verbunden vor Kurzem
devices-seen-hours = { $n ->
    [one] zuletzt verbunden vor einer Stunde
   *[other] zuletzt verbunden vor { $n } Stunden
}
devices-seen-days = { $n ->
    [one] zuletzt verbunden vor einem Tag
   *[other] zuletzt verbunden vor { $n } Tagen
}
devices-none = Noch kein Gerät verbunden.
devices-foot = Ein getrenntes Gerät synchronisiert ab sofort nicht mehr. Deine Daten bleiben erhalten.
device-disconnect = Trennen
confirm-disconnect = „{ $name }“ trennen? Das Gerät synchronisiert danach nicht mehr.
wiz-step = Schritt { $n } von { $of }
wiz-back = Zurück
wiz-choose-title = Was möchtest du verbinden?
wiz-choose-text = Wähle das Gerät oder die App.
wiz-android-sub = Smartphone oder Tablet
wiz-manual = Manuell
wiz-manual-sub = Jede andere App
wiz-qr = QR-Code
wiz-install-text = In den meisten Stores kostet DAVx5 eine kleine Gebühr, bei F-Droid ist es kostenlos.
wiz-fee = kleine Gebühr
wiz-free = kostenlos
wiz-free-apk = APK, kostenlos
wiz-store-scan = Mit der Handy-Kamera scannen öffnet DAVx⁵ bei { $store }.
wiz-connect-title = Mit DAVx⁵ verbinden
about-label = So funktioniert es
about-title = So kommen deine Kalender aufs Handy
about-d-sync = DAVx⁵ synchronisiert
about-d-apps = deine Kalender- und Kontakte-Apps
about-1 = Zum Abgleich deiner Kalender und Kontakte aus PractiCal in Android braucht es eine App: DAVx⁵.
about-2 = DAVx⁵ ist nicht selbst die Kalender- oder Kontakte-App.
about-3 = Du nutzt weiter jede beliebige Kalender- und Kontakte-App auf Android – sie bekommen ihre Inhalte von DAVx⁵.
about-4 = Nach der Installation verbindest du DAVx⁵ einmalig mit PractiCal und richtest es ein.
about-5 = Das zeige ich dir einfach und Schritt für Schritt auf den nächsten Seiten.
about-go = Los geht's
inst-label = Installieren
inst-title = DAVx⁵ installieren und einrichten
inst-skip = DAVx⁵ ist schon eingerichtet? Direkt verbinden ›
inst-step1 = 1 · Installieren
inst-step2 = 2 · Einmal öffnen und einrichten
inst-step2-text = Nach dem ersten Öffnen von DAVx⁵ zeigt es dir ein paar Einführungsseiten an, die du wie folgt konfigurierst:
inst-cap-perm = Alle Schalter einschalten
inst-cap-battery = Schalter einschalten, dann →
dx-battery-title = Regelmäßige Sync-Intervalle
done-phone-lead = Auf dem Handy geht es so weiter:
inst-cap-backup = Haken setzen, dann ✓
inst-cap-welcome = Fertig – hier nichts weiter tippen und zurück zu PractiCal
inst-sys-title = Lässt sich ein Schalter nicht einschalten?
inst-sys-text = Tippe in DAVx⁵ auf „{ dx-app-settings }“ und stelle dort ein:
inst-sys-1 = Benachrichtigungen: zulassen
inst-sys-2 = Berechtigungen: alle erlauben
inst-sys-3 = „App verwalten, wenn ungenutzt“ (oder „App-Verhalten bei Nichtnutzung“): ausschalten
inst-sys-4 = Festlegen als Standard: „Unterstützte Links öffnen“ einschalten
inst-sys-5 = Akku: „Nicht eingeschränkt“
inst-sys-note = Die Bezeichnungen können je nach Handy etwas abweichen.
inst-next = Eingerichtet – weiter
wiz-missing-banner = DAVx⁵ ist auf diesem Gerät noch nicht installiert. Installiere und richte es ein – danach geht es mit „{ inst-next }“ weiter.
dx-permissions = Berechtigungsverwaltung
dx-keep-perms = Berechtigungen behalten
dx-all-below = Alles darunter
dx-app-settings = App-Einstellungen
dx-backup-title = Erinnerung zur Sicherung
dx-backup-accept = Ich habe bereits eine funktionierende Sicherungsstrategie oder benötige keine.
dx-welcome = Willkommen bei DAVx⁵!
sys-notifications = Benachrichtigungen
sys-allowed = Zugelassen
sys-permissions = Berechtigungen
sys-all = alle erlaubt
sys-unused = App verwalten, wenn ungenutzt
sys-links = Unterstützte Links öffnen
sys-battery = Akku
sys-unrestricted = Nicht eingeschränkt
dx-add-account = Konto hinzufügen
dx-login-nc = Mit Nextcloud anmelden
dx-server = Nextcloud-Serveradresse
dx-account-name = Kontoname
dx-group-method = Kontaktgruppen-Methode:
dx-groups-vcards = Gruppen sind eigene vCards
dx-groups-cats = Gruppen sind Kategorien der Kontakte
dx-caldav = CalDAV
dx-carddav = CardDAV
dx-sync-now = Jetzt synchronisieren
wiz-scan-label = Mit dem Handy scannen
wiz-scan-title = Mit dem Android-Gerät scannen
wiz-scan-text = Scanne den Code mit der Kamera deines Android-Geräts. DAVx⁵ öffnet sich und verbindet sich mit PractiCal. Fehlt DAVx5, öffnet sich die App im PlayStore. Führe die Installation und Ersteinrichtung durch (wie auf der vorhergehenden Seite beschrieben) und scanne den Code anschließend noch einmal. Öffnet sich die App nicht, dann DAVx5 und den Browser einmal vollständig schließen.
wiz-scan-then = Dann auf dem Handy:
wiz-connect-lead = Ein Tipp öffnet DAVx⁵ mit deinem Server. Dort geht es so weiter:
wiz-how-1 = In DAVx⁵ unten links auf „{ wiz-scr-1 }“ tippen
wiz-how-2 = Im Browser auf „{ connect-ok }“ tippen
wiz-how-after = Danach zeigt dir die Seite die letzten drei Einstellungen in DAVx⁵.
trail-back = Zurück zu DAVx⁵
trail-cals = Kalender einschalten
next-manual = Mehr im DAVx⁵-Handbuch ›
next-lead = Jetzt noch drei Einstellungen in DAVx⁵:
next-1-text = Tippe unten links auf ✕. Dieses Fenster schließt sich, und DAVx⁵ erscheint wieder.
next-2-title = Konto anlegen
next-2-text = Den Kontonamen kannst du so lassen. Wähle „{ dx-groups-cats }“ und tippe auf „{ wiz-scr-3 }“.
next-2-rec = Empfohlen: So ordnet auch PractiCal Kontakte in Gruppen.
next-3-text = Schalte unter „{ dx-caldav }“ alle Kalender ein, danach unter „{ dx-carddav }“ alle Adressbücher.
next-4-text = DAVx⁵ synchronisiert jetzt von selbst. „{ dx-sync-now }“ holt alles sofort.
connect-done-other = Tippe auf ✕, um zu { $app } zurückzukehren, und schließe dort die Einrichtung ab.
wiz-scr-1 = Anmelden
wiz-scr-3 = Abschließen
wiz-waiting = Wartet auf dein Gerät …
wiz-done-title = Verbunden!
wiz-done-just = gerade eben verbunden
wiz-new = neu
wiz-another = Noch ein Gerät hinzufügen
wiz-finish = Fertig
manual-title = Manuell verbinden
manual-server = Server
manual-server-addr = Server-Adresse
manual-user = Benutzername
manual-caldav = CalDAV (Kalender, Aufgaben)
manual-carddav = CardDAV (Kontakte)
manual-server-foot = Die meisten Apps brauchen nur die Server-Adresse und finden den Rest selbst.
manual-pw-label = Passwort für ein Gerät
manual-pw-placeholder = Gib einen Namen für das Gerät ein …
manual-pw-create = Passwort erzeugen
manual-pw-foot = Melde dich in der App mit deinem Benutzernamen und diesem Passwort an – nie mit deinem PractiCal-Passwort. Jedes Gerät bekommt ein eigenes; es erscheint unter „Meine verbundenen Geräte“, sobald sich das Gerät damit verbunden hat. Ein Passwort, das 24 Stunden unbenutzt bleibt, wird gelöscht.
connect-page-title = Gerät verbinden
connect-title = { $app } verbinden?
connect-text = Die App bekommt Zugriff auf die Kalender, Kontakte und Aufgaben von { $user }.
connect-name = Gerätename
connect-name-hint = So erscheint es unter „Meine verbundenen Geräte“. Trennen kannst du es dort jederzeit.
connect-warn = Bestätige nur, wenn du die Verbindung gerade selbst auf deinem Gerät gestartet hast.
connect-ok = Verbinden
connect-done-title = Verbunden
connect-gone-title = Dieser Link ist abgelaufen
connect-gone-text = Starte die Verbindung in der App noch einmal.
connect-name-android = Android-Gerät (DAVx⁵)
# "add a device" › iPhone/iPad (no app: a configuration profile, routes::connect apple_*)
ios-about-title = So kommen deine Kalender aufs iPhone
ios-about-apps = Kalender, Erinnerungen und Kontakte
ios-about-2 = Du lädst dir von PractiCal ein sogenanntes Profil auf dein iPhone. Es beinhaltet alle Verbindungseinstellungen.
ios-about-3 = Installiert wird das Profil in den Einstellungen. iOS nennt es dort „{ io-not-signed }“ – das ist bei solchen Profilen normal.
ios-load-label = Profil laden
ios-load-title = Das Profil aufs iPhone laden
ios-scan-text = Öffne auf dem iPhone das { io-cc } und tippe auf „{ io-scan }“. Richte die Kamera auf den Code.
ios-scan-note = Der Code gilt für ein Gerät und erneuert sich von selbst. Zeige ihn niemandem: Er verbindet ein Gerät mit deinem Konto.
ios-here-text = Ein Tipp lädt das Profil für dieses Gerät.
ios-not-safari = Nur Safari und Chrome können Profile installieren. Öffne diesen Link in Safari:
ios-load = Profil laden
ios-then = So geht es weiter:
ios-loaded-sub = hat das Profil geladen
ios-inst-title = Jetzt das Profil installieren
ios-inst-text = Öffne auf dem iPhone die Einstellungen. Installiere das Profil innerhalb von 8 Minuten – danach löscht iOS es wieder.
ios-trouble = Probleme oder kein „{ io-loaded }“ zu sehen?
ios-trouble-1 = Das geladene Profil steht auch unter { io-settings } › { io-general } › { io-vpn }.
ios-trouble-2 = Nach 8 Minuten ist es verfallen: Gehe zurück und lade es noch einmal.
ios-trouble-3 = Im { io-lockdown } lassen sich keine Profile installieren.
ios-trouble-4 = Verlangt der „{ io-sdp }“ eine Wartezeit, installiere das Profil an einem vertrauten Ort, etwa zu Hause.
ios-inst-next = Installiert – weiter
io-page-title = PractiCal auf diesem Gerät einrichten
io-page-text = Lade das Profil und installiere es: Dann gleichen Kalender, Erinnerungen und Kontakte dieses Geräts mit PractiCal ab (Konto { $user }).
apple-profile-text = Kalender, Erinnerungen und Kontakte von { $user } aus PractiCal.
connect-gone-apple = Starte in PractiCal unter { tab-account } noch einmal „{ connect-add }“.
io-cap-allow = „{ io-allow }“ tippen
io-cap-close = „{ io-close }“ tippen
io-cap-settings = { io-settings } öffnen, oben auf „{ io-loaded }“ tippen
io-cap-install = „{ io-install }“ tippen, dann den Code des iPhones eingeben
io-cap-warn = Noch zweimal „{ io-install }“ tippen
io-cap-done = „{ io-done }“ – geschafft
wiz-ios-auto = automatisch (empfohlen)
wiz-ios-manual = manuell
ios-scan-cam = Kein „{ io-scan }“ im { io-cc }? Dann öffne die Kamera, richte sie auf den Code und tippe auf den gelben Link. Das klappt nur, wenn Safari oder Chrome dein Standardbrowser ist.
ios-alt = Klappt es nicht – meldet das iPhone etwa „{ io-blocked }“ (bei Firmen-iPhones) oder öffnet sich ein anderer Browser? Dann verbinde es manuell:
ios-alt-link = iPhone / iPad manuell verbinden
io-cap-scan = { io-cc }: „{ io-scan }“ tippen
io-cap-open = „{ io-settings }“ öffnen
io-cap-down = Nach unten scrollen, „{ $item }“ tippen
io-cap-tap = „{ $item }“ tippen
iom-open-label = Einstellungen öffnen
iom-open-title = Einen CalDAV-Account anlegen
iom-on-phone = Scanne den Code mit dem iPhone: Diese Anleitung öffnet sich dort im Browser, ohne Anmeldung, und du kopierst jeden Wert mit einem Tipp. Der Code gilt kurz und für ein Gerät.
iom-open-text = Öffne auf dem iPhone die { io-settings } und tippe dich bis zum „{ io-caldav }“ durch:
iom-open-back = Wenn du die Einstellungsseite geöffnet hast, komme hierher zurück und tippe auf „{ iom-next }“.
iom-next = Weiter
iom-values-label = Werte eintragen
iom-values-title = Die Werte eintragen
iom-values-text = Kopiere nun diese Werte in die Einstellungen: Jedes Feld hat rechts einen Knopf zum Kopieren.
iom-desc-hint = Gibt es auf dem iPhone schon einen Account mit der Beschreibung „PractiCal“, ändere die Beschreibung, etwa in „PractiCal 2“.
iom-save-text = Nach dem Bestätigen deiner Eingaben mit „{ io-next }“ siehst du folgende Seite, die du mit „{ io-save }“ bestätigst:
iom-more-label = Kontakte
iom-more-title = Jetzt noch deine Kontakte
iom-more-text = Kontakte brauchen einen eigenen Account: Gehe in den { io-settings } wieder bis „{ io-add-other }“ und wähle diesmal „{ io-carddav }“. Trage dieselben Werte ein:
iom-groups-title = Kalender deiner Gruppen
iom-groups-text = Für jede Gruppe noch ein „{ io-caldav }“ wie vorhin, mit diesem Benutzernamen (alles andere gleich):
iom-more-after = Anschließend siehst du in den Apps Kalender, Erinnerungen und Kontakte deine Inhalte von PractiCal.
iom-done = Zum späteren Trennen: Lösche die Accounts unter { io-settings } › { io-apps } › { io-cal-app } › { io-cal-accounts } und trenne das Gerät hier unter „{ devices-title }“.
ios-alt-short = Bei Problemen alternativ
ios-alt-go = manuell fortfahren
iom-values-text-ni = Alternativ, aber etwas umständlich, kannst du die Einstellungen auch hier abtippen. Klicke auf das Auge, um das Passwort sichtbar zu machen, und achte darauf, dass es keiner sieht.
io-password-show = Passwort zeigen
iom-finish-text = Fertig! Die Einrichtung ist abgeschlossen – du kannst diese Seite jetzt schließen.
# Apple's own words, iOS 26 (applelocalization.com, support.apple.com; macros.html io_*)
io-allow-text = „{ $host }“ versucht, ein Konfigurationsprofil zu laden. Möchtest du das erlauben?
io-ignore = Ignorieren
io-allow = Zulassen
io-loaded = Profil geladen
io-loaded-text = Überprüfe das Profil in den Einstellungen, wenn du es installieren möchtest.
io-close = Schließen
io-settings = Einstellungen
io-general = Allgemein
io-vpn = VPN und Geräteverwaltung
io-cancel = Abbrechen
io-install-title = Profil
io-install = Installieren
io-signed = Signiert von
io-not-signed = Nicht signiert
io-contains = Enthält
io-accounts = CalDAV- und CardDAV-Accounts
io-warning = Achtung
io-unsigned = Unsigniertes Profil
io-installed = Profil installiert
io-done = Fertig
io-lockdown = Blockierungsmodus
io-sdp = Schutz für gestohlene Geräte
io-blocked = Profil kann nicht installiert werden
io-cc = Kontrollzentrum
io-scan = Code scannen
io-apps = Apps
io-cal-app = Kalender
io-cal-accounts = Kalender-Accounts
io-add-account = Account hinzufügen
io-add-other = Anderen Account hinzufügen …
io-mail = Mail-Account
io-caldav = CalDAV-Account
io-sub = Kalenderabo
io-carddav = CardDAV-Account
io-server = Server
io-user = Benutzername
io-password = Passwort
io-desc = Beschreibung
io-next = Weiter
io-save = Sichern
io-reminders = Erinnerungen
copy = Kopieren
trash-empty = Leer.
pref-language = Sprache
pref-scheme = Farbschema
scheme-auto = System
scheme-light = Hell
scheme-dark = Dunkel
pref-snaps = Rastpunkte der Zeitleiste
pref-snaps-hint = Die Leiste im Termin rastet an diesen Punkten. Klick auf einen Punkt: ändern oder entfernen. Das ＋ zwischen zwei Punkten fügt den runden Wert dazwischen ein.
pref-snaps-reset = Standard wiederherstellen
confirm-remove-member = { $name } aus der Gruppe entfernen?
confirm-leave = Gruppe „{ $name }“ verlassen?
confirm-trash-collection = „{ $name }“ in den Papierkorb legen?
confirm-purge-collection = „{ $name }“ endgültig löschen? Das kann nicht rückgängig gemacht werden.
flash-forbidden = Dafür fehlt die Berechtigung.
flash-not-found = Nicht gefunden.
flash-exists = Das gibt es schon.
flash-bad-data = Die Daten sind ungültig: { $detail }
flash-failed = Das hat nicht geklappt – die Einzelheiten stehen im Server-Log.
flash-busy = Der Server ist gerade beschäftigt – bitte gleich noch einmal versuchen.
err-etag-required = Die Version, auf der die Änderung beruht, fehlt – bitte neu laden und erneut speichern.
err-input = Ungültige Angabe im Feld „{ $field }“.
err-input-body = Die Anfrage ließ sich nicht lesen.
err-content-type = Dieser Inhaltstyp wird nicht unterstützt.
err-too-large = Zu groß.
err-window-too-large = Der Zeitraum ist zu groß.
err-too-many-changes = Zu viele Änderungen auf einmal.
err-colour-target = Unbekanntes Ziel für die Farbe.
err-task-calendar = Eine Aufgabe kann den Kalender nicht wechseln.
err-too-long = Zu lang.
err-push-disabled = Benachrichtigungen sind auf diesem Server ausgeschaltet.
err-push-https = Der Endpunkt muss https sein.
err-push-endpoint = Das ist keine Push-Adresse eines Browsers.
err-push-keys = Die Schlüssel der Push-Anmeldung sind ungültig.
err-snap-point = Rastpunkt nicht lesbar: { $token }
err-color = Die Farbe muss #rrggbb sein.
err-color-or-empty = Die Farbe muss #rrggbb oder leer sein.
err-name-required = Bitte einen Namen angeben.
err-summary-required = Bitte einen Titel angeben.
err-end-before-start = Das Ende liegt vor dem Beginn.
err-due-before-start = Die Fälligkeit liegt vor dem Beginn.
err-changed-contact = Der Kontakt wurde anderswo geändert – bitte neu laden.
err-changed-event = Der Termin wurde anderswo geändert – bitte neu laden.
err-move-uid = Im Zielkalender gibt es diesen Termin schon (gleiche UID). Verschieben abgebrochen.
err-move-uid-contact = Im Ziel-Adressbuch gibt es diesen Kontakt schon (gleiche UID). Verschieben abgebrochen.
err-move-owner-trash = Der Besitzer dieses Kalenders hat den Termin noch im Papierkorb, und über eine Freigabe lässt er sich von dort nicht zurückholen. Der Besitzer kann ihn unter „Änderungen“ wiederherstellen; deine Kopie kannst du danach löschen.
err-move-restore-failed = Das Verschieben ist fehlgeschlagen, und der Eintrag ließ sich nicht an seinen Platz zurücklegen: Er liegt jetzt im Papierkorb seines Kalenders oder Adressbuchs. Der Besitzer kann ihn unter „Änderungen“ wiederherstellen.
err-contact-date = Das ist kein gültiges Datum: { $date }
err-purge-not-trashed = Endgültig löschen geht nur aus dem Papierkorb.
err-occurrence-move = Ein einzelner Termin einer Serie bleibt im Kalender seiner Serie.
err-changed-task = Die Aufgabe wurde anderswo geändert – bitte neu laden.
err-undo-nothing = Das Rückgängigmachen hat nichts geändert.
err-attach-base64 = Der Anhang ist nicht Base64-kodiert.
err-attach-too-large = Anhang zu groß: { $size } Bytes (Grenze { $file } je Datei, { $total } je Speichern).
err-too-many-presets = Zu viele Erinnerungsvorlagen.
err-invalid-preset = Ungültige Erinnerungsvorlage.
err-rrule-empty = Die Wiederholungsregel ist leer.
err-rrule-freq = Die Wiederholungsregel muss mit FREQ= beginnen.
err-rrule = Wiederholungsregel ungültig: { $detail }
err-latlon = Breite/Länge außerhalb des gültigen Bereichs.
err-ics = Die .ics-Datei ist ungültig: { $detail }
err-no-calendar-objects = Die Datei enthält keine Termine, Aufgaben oder Journaleinträge.
err-vcf = Die .vcf-Datei ist ungültig: { $detail }
err-no-vcards = Die Datei enthält keine vCards.
err-date-range = Das Datum liegt außerhalb der Jahre 1–9999.
err-move-unsupported = Dieser Termin lässt sich nicht so verschieben – bitte im Editor ändern.
err-alarm-range = Die Erinnerung liegt zu weit vom Termin entfernt (höchstens 400 Jahre).
err-import-too-large = Die Datei ist zu groß: { $size } Bytes (Grenze { $limit }).
err-import-too-many = Die Datei enthält zu viele Einträge: { $count } (Grenze { $limit }).
err-subscribed-read-only = Ein abonnierter Kalender ist schreibgeschützt.
err-no-event-or-task = Dieses Objekt enthält weder Termin noch Aufgabe.
err-rule-mode = Unbekannte Regelart { $mode }.
err-rule-title = Ungültiger Titel.
err-rule-colour = Ungültige Farbe.
err-rule-entries = Zu viele Einträge in der Regel.
err-rule-files = Eine Regel kann keine Dateien einbetten.
err-category-name = Ungültiger Kategoriename.
err-rule-scope = Unbekannter Geltungsbereich der Regel.
err-group-empty-id = Aus diesem Gruppennamen ergibt sich keine Kennung.
err-group-exists = Die Gruppe { $id } gibt es schon.
err-group-individuals = Nur Personen können einer Gruppe beitreten.
err-group-confirm = Der eingegebene Name stimmt nicht überein.
err-group-gone = Die Gruppe gibt es nicht mehr.
flash-confirm-mismatch = Der eingegebene Name stimmt nicht überein.
flash-group-trashed = Gruppe in den Papierkorb verschoben.
flash-saved = Gespeichert.
filter-holidays = Feiertage & Ferien
filter-public = Feiertage
filter-school = Schulferien
filter-mine = Nur meine
filter-categories = Kategorien
pick-date = Datum wählen
today = Heute
nav-prev = Zurück
nav-next = Weiter
cancel = Abbrechen
view-day = Tag
view-week = Woche
view-month = Monat
view-year = Jahr
view-more = Mehr
view-weekends = Freie Wochenenden
view-vacation = Urlaubsplaner
view-countdown = Countdown-Wand
view-numbers = Jahr in Zahlen
ed-dayline = Tagesleiste ein-/ausklappen
ed-dayline-region = Tagesleiste
ed-title = Titel eingeben
ed-title-label = Titel
ed-note-ph = Notiz eingeben (optional)
ed-fmt-bar = Formatierung der Notiz
ed-fmt-bold = Fett
ed-fmt-italic = Kursiv
ed-fmt-underline = Unterstrichen
ed-fmt-strike = Durchgestrichen
ed-fmt-heading = Überschrift
ed-fmt-normal = Normaler Text
ed-fmt-h1 = Überschrift 1
ed-fmt-h2 = Überschrift 2
ed-fmt-h3 = Überschrift 3
ed-fmt-ul = Aufzählung
ed-fmt-ol = Nummerierte Liste
ed-fmt-link = Link
ed-fmt-link-ph = Adresse, z. B. https://…
ed-fmt-color = Textfarbe
ed-fmt-mark = Hervorheben
ed-fmt-none = Ohne Farbe
ed-fmt-clear = Formatierung entfernen
ed-location = Ort
ed-calendar = Kalender
ed-date = Datum
ed-from = Von
ed-to = Bis
ed-end-date = Ende (Datum)
ed-allday = Ganztägig
ed-reminder-0 = Zum Termin
ed-repeat-never = Nie
ed-repeat-daily = Täglich
ed-repeat-weekly = Wöchentlich
ed-repeat-monthly = Monatlich
ed-repeat-yearly = Jährlich
ed-repeat-custom = Eigene Regel …
ed-card-when = Wann
ed-card-where = Ort
ed-card-alarm = Erinnerung
ed-card-repeat = Wiederholung
ed-card-cats = Kategorien
ed-card-note = Notiz
ed-add-card = Kärtchen hinzufügen
ed-unlock = Bearbeiten
ed-close = Schließen
ed-cat-add = Kategorie hinzufügen …
ed-title-new = Neuen Termin anlegen
ed-title-new-task = Neue Aufgabe anlegen
ed-tpl-head = Übernehme aus vergangenem Termin
ed-tpl-count = { $n }×
ed-tpl-last = zuletzt { $date }
ed-series-hint = Serientermin — Änderungen gelten für die ganze Serie.
ed-card-status = Kennzeichnung
ed-status = Status
ed-st-confirmed = bestätigt
ed-st-tentative = vorläufig
ed-st-cancelled = abgesagt
ed-transp = Anzeigen als
ed-transp-opaque = beschäftigt
ed-transp-transparent = frei
ed-class = Sichtbarkeit
ed-class-public = öffentlich
ed-class-private = privat
ed-class-confidential = vertraulich
ed-priority = Priorität
ed-prio-high = hoch
ed-prio-medium = mittel
ed-prio-low = niedrig
ed-unset = nicht gesetzt
ed-transp-default = Standard: beschäftigt
ed-class-default = Standard: öffentlich
ed-vis-any = beliebig
ed-vis-hint = Empfänger sehen: { $what }
ed-prio-none = keine
ed-view-opaque = als beschäftigt angezeigt
ed-view-transparent = als frei angezeigt
ed-view-prio = Priorität { $n }
ed-card-links = Links & Anhänge
ed-link-url = Webseite
ed-link-attach = Anhang
ed-link-conf = Konferenz
ed-link-label = Bezeichnung
ed-embedded = eingebettet
ed-lk-paste = Link einfügen – Art wird erkannt
ed-lk-addbtn = Hinzufügen
ed-lk-search = Termin oder Aufgabe suchen …
ed-lk-drop = Dateien hierher ziehen oder klicken
ed-lk-drop-sub = bis 2 MB eingebettet, größere als Cloud-Link ablegen
ed-lk-toobig = { $name } ist zu groß (max. 2 MB) – als Cloud-Link ablegen
ed-lk-total = eingebettet: { $n } von 6 MB
ed-lk-conf = Konferenz
ed-lk-internal = In diesem Kalender
ed-lk-internet = Im Internet
ed-lk-join = Beitreten
ed-lk-meeting = { $provider }-Meeting
ed-lk-link = Link
ed-lk-id = ID
ed-lk-pwd = Passwort im Link
ed-lk-phone = Telefon
ed-lk-jitsi = Jitsi-Raum anlegen
ed-lk-edit = Bearbeiten
ed-lk-remove = Entfernen
ed-lk-address = Adresse
ed-lk-notfound = nicht gefunden
ed-lk-task = Aufgabe
ed-lk-event = Termin
ed-lk-done = erledigt
ed-lk-download = Herunterladen
ed-lk-nothing = Keine Treffer
ed-nt-to-people = → Personen
ed-nt-to-links = → Links
ed-nt-to-cats = → Kategorien
ed-nt-call = anrufen
ed-nt-mail = schreiben
ed-nt-contact = Kontakt
ed-nt-cat = Kategorie
ed-ct-n = { $n }
ed-ct-rule = Regeln
ed-ct-norule = keine Regel
ed-ct-lock = Vorgabe
ed-ct-default = Vorlage
ed-ct-over = überschrieben von { $n }
ed-ct-up = nach oben
ed-ct-down = nach unten
ed-ct-newonly = gilt für neue Termine
ed-ct-changed = geändert
ed-ct-no = nein
ed-ct-fields = Ganztägig|Kalender|Farbe|Ort|Erinnerung|Wiederholung|Status|Anzeigen als|Sichtbarkeit|Priorität|Links|Titel
ed-ct-any = beliebig
ed-ct-rulemode = beliebig (nicht Teil der Regel), Vorlage (vorbelegt, änderbar) oder Vorgabe (fest)
ed-ct-rule-title = Regel für Kategorie { $name }
ed-lk-save-first = Erst speichern, dann öffnen
ed-color = Farbe
ed-color-cal = Kalenderfarbe
ed-geo = Koordinaten
ed-geo-map = Position auf der Karte wählen
gm-title = Position wählen
gm-none = Keine Adresse gefunden
gm-world = Weltkarte: zur Position ziehen und zoomen, dann übernehmen.
gm-error = Karte oder Suche nicht erreichbar.
ed-address = Adresse
gm-close = Schließen
gm-back = Zurück
ed-unsaved = Wirklich abbrechen und Änderungen verwerfen?
ed-loc-swap = Adresse und Koordinaten tauschen
ed-loc-add-coords = Koordinaten
ed-loc-add-addr = Adresse
ed-loc-rm-coords = Koordinaten verwerfen
ed-loc-rm-addr = Adresse verwerfen
ed-err-coords = Keine Koordinaten zur Adresse gefunden
ed-err-addr = Keine Adresse zur Position gefunden
ed-err-invalid = Ungültige Koordinaten (Breite, Länge)
ed-coords-hint = Breite, Länge
gm-determine = Adresse ermitteln
gm-apply = Übernehmen
ed-card-people = Personen
ed-add-alarm = Erinnerung
ed-exdates = Ausnahmen
ed-rdates = Zusatztermine
ed-every = alle
ed-unit-daily = Tage
ed-unit-weekly = Wochen
ed-unit-monthly = Monate
ed-unit-yearly = Jahre
ed-end = Ende
ed-end-never = nie
ed-end-count = nach Anzahl
ed-end-until = am Datum
ed-times = Mal
ed-rr-freqs = Nie|Tägl.|Wöch.|Mon.|Jährl.
ed-rr-custom-short = Eigene
ed-rr-custom-hint = Diese Regel hat Teile, die der Kalender nicht malen kann. Sie bleibt als Text erhalten.
ed-rr-each = jeden Tag|jede Woche|jeden Monat|jedes Jahr
ed-rr-in = im
ed-rr-ord = ersten|zweiten|dritten|vierten|letzten
ed-rr-interval = Intervall
ed-rr-no-end = ohne Ende
ed-rr-count-q = Wie oft insgesamt?
ed-rr-int-q = Alle wie viele { $u }?
ed-rr-n = alle n …
ed-rr-hint-pattern = Klick auf einen Tag = Wochentag bzw. Monatstag ein- oder ausschalten
ed-rr-hint-ex = Klick auf einen Termin = Ausnahme · auf einen freien Tag = Zusatztermin
ed-rr-lg-occ = Termin
ed-rr-lg-ex = Ausnahme
ed-rr-lg-rd = Zusatztermin
ed-rr-lg-start = Start
ed-rr-lg-end = Ende
ed-rr-pick = Enddatum wählen: klicke den letzten Tag der Serie im Kalender an.
ed-rr-mode = Klick im Kalender
ed-rr-mode-pattern = Muster
ed-rr-mode-ex = Ausnahmen
ed-before-start = vor Beginn
ed-before-end = vor Ende
ed-at-time = zum Zeitpunkt
ed-act-display = Anzeige
ed-act-audio = Ton
ed-act-email = E-Mail
ed-role-organizer = Organisator
ed-role-req = Teilnehmer
ed-role-opt = Optional
ed-role-chair = Leitung
ed-role-non = Zur Info
ed-status-accepted = zugesagt
ed-status-declined = abgesagt
ed-status-tentative = vorläufig
ed-status-needs = offen
ed-status-delegated = delegiert
ed-cu-group = Gruppe
ed-cu-room = Raum
ed-cu-resource = Ressource
ed-pe-org-short = Org.
ed-pe-opt-short = opt.
ed-pe-book = Im Adressbuch öffnen
ed-pe-book-n = { $n } ähnliche Kontakte
ed-pe-pick = Welcher Kontakt?
ed-pe-role = Rolle
ed-pe-reply = Antwort
ed-pe-rsvp = Antwort erbeten
ed-pe-yes = ja
ed-pe-from = vertritt { $n }
ed-pe-to = vertreten durch { $n }
ed-pe-known = im Adressbuch
ed-pe-unknown = nicht im Adressbuch
ed-h-count = { $n }-mal
ed-h-until = bis
ed-h-on = am
ed-h-every = alle { $n }
ed-h-min = { $n } Min.
ed-h-before = vorher
ed-h-hours = { $n } Std.
ed-h-days = { $n ->
    [one] { $n } Tag
   *[other] { $n } Tage
}
ed-h-repeat = { $n }× wiederholt
ed-h-weeks = { $n ->
    [one] { $n } Woche
   *[other] { $n } Wochen
}
ed-h-after = nach Beginn
ed-h-after-end = nach Ende
ed-h-at-start = zum Beginn
ed-h-at-end = zum Ende
ed-h-repeat-every = alle
ed-h-to = an
ed-after-start = nach Beginn
ed-after-end = nach Ende
ed-u-minutes = Minuten
ed-u-hours = Stunden
ed-u-days = Tage
ed-u-weeks = Wochen
ed-u-months = Monate
ed-al-when = Wann
ed-al-kind = Art
ed-al-text = Text
ed-al-text-hint = sonst der Titel des Termins
ed-al-subject = Betreff
ed-al-body = Nachricht
ed-al-to = An
ed-al-to-hint = E-Mail-Adressen, durch Komma getrennt
ed-al-sound = Tondatei
ed-al-sound-hint = leer = Standardton
ed-al-repeat = Wiederholen
ed-al-prox-arrive = bei Ankunft
ed-al-prox-depart = bei Abfahrt
ed-al-prox-connect = im Auto (verbunden)
ed-al-prox-disconnect = im Auto (getrennt)
ed-al-preset = Preset
ed-al-preset-add = Als Preset merken
ed-al-preset-rm = Preset entfernen
ed-al-preset-hint = Presets gelten für alle deine Termine (ohne Text)
ed-al-preset-at = fester Zeitpunkt – kein Preset möglich
ed-al-presets = Presets
ed-al-settings = Einstellungen
ed-al-event = Termin
ed-al-missing = Zeitpunkt fehlt
ed-al-to-missing = Empfänger fehlt
ct-rail = Schnellwahl
ct-list = Liste
ct-table = Tabelle
ct-columns = Spalten:
ct-show = Darstellen von:
col-phone = Telefon
col-email = E-Mail
col-category = Kategorie
col-addressbook = Adressbuch
col-birthday = Geburtstag
col-address = Adresse
col-note = Notiz
col-org = Firma
col-open = Öffnen
ct-none = Noch keine Kontakte. Lege ein Adressbuch an oder importiere eine .vcf-Datei in den Einstellungen.
ct-new-row = Neuer Kontakt …
ct-given = Vorname
ct-family = Nachname
ct-only-me = nur ich
tasks-open = offen
push-title = Benachrichtigung im Browser
push-hint = Erinnerungen der Termine (VALARM) kommen als Push-Nachricht auf dieses Gerät – auch bei geschlossenem Tab.
push-enable = Auf diesem Gerät aktivieren
push-disable = Auf diesem Gerät deaktivieren
push-unavailable = Push ist auf diesem Server nicht eingerichtet (kein VAPID-Schlüssel).
push-devices = Angemeldete Geräte
ct-display-name = Anzeigename
ct-new-title = Neuen Kontakt anlegen
ct-name-hint = Anzeigename folgt Vor- und Nachname, bis du ihn selbst änderst
ct-nickname = Spitzname
ct-prefix = Titel / Präfix
ct-additional = Weitere Vornamen
ct-suffix = Suffix
ct-more-names = Weitere Namensfelder
ct-org = Organisation
ct-dept = Abteilung
ct-title = Position
ct-pobox = Postfach
ct-ext = Adresszusatz (Gebäude, c/o)
ct-street = Straße und Hausnummer
ct-code = PLZ
ct-city = Ort
ct-country = Land
ct-bday = Geburtstag
ct-anniv = Jahrestag
ct-date-label = Bezeichnung, z. B. Namenstag
ct-year-optional = Jahr optional
# the contact date fields (day · month · year, in this order) and the mark between them
ct-ph-d = TT
ct-ph-m = MM
ct-ph-y = JJJJ
ct-date-sep = .
ct-card-name = Name
ct-card-tel = Telefon
ct-card-email = E-Mail
ct-card-adr = Adressen
ct-card-web = Im Netz
ct-card-im = Messenger
ct-card-work = Arbeit
ct-card-dates = Daten
ct-card-rel = Beziehungen
ct-card-cats = Kategorien
ct-card-note = Notiz
ct-add-tel = Telefon
ct-add-email = E-Mail
ct-add-adr = Adresse
ct-add-url = Webseite / Profil
ct-add-im = Messenger
ct-add-date = Weiteres Datum
ct-add-rel = Beziehung
ct-add-card = Kärtchen hinzufügen
ct-remove-card = Kärtchen entfernen (löscht die Angaben)
ct-remove-card-confirm = Kärtchen entfernen? Die Angaben darin werden gelöscht.
ct-cat-add = Kategorie hinzufügen …
ct-value = Wert
ct-pref = bevorzugt
ct-remove = entfernen
ct-unlock = Bearbeiten
ct-read-only = Nur zum Lesen mit dir geteilt · nur Ansicht
ct-back = Zurück zum Anlegen
ct-vcf = vCard herunterladen
ct-days-today = heute!
ct-days-in = { $n ->
    [one] in { $n } Tag
   *[other] in { $n } Tagen
}
ct-turns = wird { $n }
act-call = Anrufen
act-sms = SMS
act-wa = WhatsApp
act-copy = Kopieren
act-copied = kopiert
act-mail = E-Mail schreiben
act-open = Im Browser öffnen
act-chat = Chat öffnen
act-goto = Zum Kontakt
act-goto-missing = Kein Kontakt mit diesem Namen im Adressbuch.
act-osm = OpenStreetMap
act-gmaps = Google Maps
kind-cell = Mobil
kind-home = Privat
kind-work = Arbeit
kind-fax = Fax
kind-other = Sonstige
url-website = Webseite
url-mastodon = Mastodon
url-linkedin = LinkedIn
url-instagram = Instagram
url-other = Sonstige
rel-spouse = Partner:in
rel-child = Kind
rel-parent = Elternteil
rel-sibling = Geschwister
rel-friend = Freund:in
rel-colleague = Kolleg:in
rel-contact = Sonstige

## Aufgaben-Editor (teilt sich die Kärtchen mit dem Termin-Editor, siehe templates/editor.html)
ed-card-general = Allgemein
ed-card-progress = Bearbeitungsstand
ed-start = Beginn
ed-due = Fällig
ed-percent = Fortschritt
ed-completed-at = Erledigt am
ed-tst-open = Offen
ed-tst-doing = In Arbeit
ed-tst-done = Erledigt
ed-tst-cancelled = Abgebrochen
ed-view-pct = { $n } % erledigt
ed-view-done = erledigt am { $at }
cat-scope-events = Termine
cat-scope-tasks = Aufgaben

## Aufgaben-Ansichten
tk-back = Erledigte zeigen
tk-back-hint = Wie weit zurück erledigte Aufgaben angezeigt werden
tk-back-day = Heute
tk-back-week = Diese Woche
tk-back-month = Diesen Monat
tk-back-quarter = Dieses Quartal
tk-back-year = Dieses Jahr
tk-back-all = Unbegrenzt
tk-v-groups = Gruppen
tk-v-table = Tabelle
tk-v-board = Board
tk-v-timeline = Zeitstrahl
tk-v-deck = Karten
tk-v-history = Chronik
tk-columns = Spalten
tk-col-created = Erstellt
set-views = Ansichten
set-views-rules = { $n ->
    [one] { $n } Regel
   *[other] { $n } Regeln
}
set-views-year = Jahresansicht
set-views-vacation = Urlaubsplaner
set-views-countdown = Countdown-Wand
set-views-hint = Lege fest, welche Termine diese Ansichten hervorheben. Eine Regel ist eine Kategorie, Kalender oder beides.
set-views-year-hint = Termine, die zu einer Regel passen, färben ihre Tage in der Jahresansicht ein, auf Wunsch mit Symbol.
set-views-vacation-hint = Termine, die zu einer Regel passen, zählen als Urlaub. Gezählt werden Werktage ohne Feiertage.
set-views-countdown-hint = Termine, die zu einer Regel passen, erscheinen mit ihrem Symbol auf der Countdown-Wand – neben Geburtstagen und Feiertagen.
privacy-views = Regeln und Urlaub teilen
privacy-views-hint = In den Ansichten legst du fest, ob Personen, die deine Kalender sehen, deine Regeln übernehmen und deine Urlaubstage sehen können.
err-views-rule = Eine Regel braucht eine Kategorie oder mindestens einen Kalender.
err-views-too-many = Zu viele Regeln in einer Ansicht.
v-shared-vacations = Urlaub anderer
v-shared-vacations-hint = Gezählt nach den Terminen, die du siehst, und nach den Feiertagen der jeweiligen Region.
set-days = { $n ->
    [one] { $n } Tag
   *[other] { $n } Tage
}
set-snaps = { $n ->
    [one] { $n } Rastpunkt
   *[other] { $n } Rastpunkte
}
set-data = Daten
set-push-here = In diesem Browser
set-export-ics = Exportieren (.ics)
set-export-vcf = Exportieren (.vcf)
set-import = Importieren …
set-new-calendar = Neuer Kalender
set-new-addressbook = Neues Adressbuch
set-comp-event = Termine
set-comp-todo = Aufgaben
set-comp-journal = Journal
set-rule = Regel
cat-count-task = { $n ->
    [one] { $n } Aufgabe
   *[other] { $n } Aufgaben
}
set-region = Region
set-regions-public = Feiertage
set-regions-school = Schulferien
set-region-add = Region hinzufügen
set-regions-none = Keine
set-regions-n = { $n } Regionen
set-regions-public-hint = Die erste Region ist deine eigene: nach ihr zählen Urlaubstage und Brückentage. Feiertage, die nicht in allen Regionen gelten, tragen das Kürzel ihrer Regionen, etwa „Buß- und Bettag (SN)“.
set-regions-school-hint = Ferien, die nicht in allen Regionen gelten, tragen das Kürzel ihrer Regionen, etwa „Winterferien (BY)“.
set-tz-default = Standard ({ $tz })
set-colors = Farben
set-colors-hint = Hier steht jedes Element mit einer Farbe. Der Farbwähler bietet genau diese Farben an, jede benannt nach ihrer Quelle; mit ＋ kommt eine neue hinzu. Bei einer Kategorie ändert sich die Farbe in ihrer Regel.
set-sources = Feiertage: { $public } · Schulferien: { $school }
set-src-none = keine Quelle
set-pick-search = Suchen

## server-rendered views (render.rs, more.rs, calendar.rs)
v-after = danach
v-all-day = ganztags
v-at-start = zum Termin
v-attachment = Anhang
v-before = vorher
v-birthdays-in-the-address-books = { $n ->
    [one] Geburtstag im Adressbuch
   *[other] Geburtstage im Adressbuch
}
v-bridge-days = Brückentage
v-busiest-weeks = Dichteste Wochen
v-busy-weekend-days = { $n ->
    [one] voller Wochenendtag
   *[other] volle Wochenendtage
}
v-cancelled = Abgesagt
v-coming-up = Demnächst
v-confidential = Vertraulich
v-copy-address = Adresse kopieren
v-copy-coordinates = Koordinaten kopieren
v-counting-rule = Zählregel:
v-daily = Täglich
v-day-off = Tag frei
v-days = { $n ->
    [one] Tag
   *[other] Tage
}
v-days-in-a-row = Tage am Stück
v-density = Dichte
v-shown-free = Als frei angezeigt
v-entitlement-and-rule-in-the-settings = Urlaubstage und Regeln in den Einstellungen › Ansichten.
v-evenings-booked-from-6-pm = { $n ->
    [one] verplanter Abend (ab 18 Uhr)
   *[other] verplante Abende (ab 18 Uhr)
}
v-n-events = { $n ->
    [one] { $n } Termin
   *[other] { $n } Termine
}
v-events-per-calendar = Termine je Kalender
v-events-this-year = { $n ->
    [one] Termin im Jahr
   *[other] Termine im Jahr
}
v-extended-by-a-holiday = { $n ->
   *[other] verlängert durch Feiertag
}
v-free = frei
v-free-weekends = { $n ->
    [one] freies Wochenende
   *[other] freie Wochenenden
}
v-high-priority = Hohe Priorität
v-holidays = Feiertage
v-just-passed = Gerade vorbei
v-last = letzten
v-load-per-week = Belegung je Kalenderwoche
v-long-weekend = verlängert
v-low-priority = Niedrige Priorität
v-medium-priority = Mittlere Priorität
v-monthly = Monatlich
v-more = weitere
v-new-year = Neues Jahr
v-no-bridge-days-this-year = Keine Brückentage in diesem Jahr.
v-no-events = Keine Termine
v-new-event = Neuer Termin
v-no-events-on-this-day = Keine Termine an diesem Tag.
v-not-congratulated-yet = noch nicht gratuliert?
v-over = vorbei
v-planned = { $n ->
   *[other] verplant
}
v-print-ctrl-p = Druck: Strg+P
v-private = Privat
v-public-holiday = Feiertag
v-recurring = Serie
v-remaining-of = { $n ->
   *[other] Resturlaub von
}
v-school-holidays = Schulferien
v-tentative = Vorläufig
v-today = Heute
v-top-right-on-mondays = oben rechts am Montag
v-trips = { $n ->
    [one] Reise
   *[other] Reisen
}
v-up-to-30-days = bis 30 Tage
v-vacation = Urlaub
v-vacation-days-planned = { $n ->
    [one] Urlaubstag geplant
   *[other] Urlaubstage geplant
}
v-was = war
v-week-abbr = KW
v-weekend = Wochenende
v-weekends = Wochenenden
v-weekly = Wöchentlich
v-year-planner = Jahresplaner
v-yearly = Jährlich
mon-1 = Januar
mon-2 = Februar
mon-3 = März
mon-4 = April
mon-5 = Mai
mon-6 = Juni
mon-7 = Juli
mon-8 = August
mon-9 = September
mon-10 = Oktober
mon-11 = November
mon-12 = Dezember
dow-1 = Mo
dow-2 = Di
dow-3 = Mi
dow-4 = Do
dow-5 = Fr
dow-6 = Sa
dow-7 = So
dowl-1 = Montag
dowl-2 = Dienstag
dowl-3 = Mittwoch
dowl-4 = Donnerstag
dowl-5 = Freitag
dowl-6 = Samstag
dowl-7 = Sonntag
date-long = { $dow }, { $day }. { $month }
date-dm = { $d }.{ $m }.
date-fmt = %d.%m.%Y
date-day-title = { $day }. { $month } { $year }
date-week = KW { $week } { $year }
date-week-short = KW { $week }
v-rr-every-days = Alle { $n } Tage
v-rr-every-weeks = Alle { $n } Wochen
v-rr-every-months = Alle { $n } Monate
v-rr-every-years = Alle { $n } Jahre
v-rr-on-days = am { $days }
v-rr-ordinal = { $n }.
v-rr-on-nth = am { $which } { $day }
v-rr-on-monthday = am { $d }.
v-rr-on-date = am { $d }. { $month }
v-rr-in-month = im { $month }
v-rr-count = { $n ->
    [one] { $n } Termin
   *[other] { $n } Termine
}
v-rr-until = bis { $date }
v-n-days = { $n ->
    [one] { $n } Tag
   *[other] { $n } Tage
}
v-n-hours = { $n ->
    [one] { $n } Stunde
   *[other] { $n } Stunden
}
v-n-minutes = { $n ->
    [one] { $n } Minute
   *[other] { $n } Minuten
}

## app.js (shipped as JSON by layout.html; placeholders are %name, not Fluent variables)
js-yes = Ja
js-no = Nein
js-discard-ask = Wirklich abbrechen und Änderungen verwerfen?
js-close = Schließen
js-nocal-ro = Alle deine Kalender sind schreibgeschützt: darin können keine neuen Termine entstehen. Lege in den Einstellungen einen eigenen Kalender an.
js-nocal-none = Du hast noch keinen Kalender für Termine. Lege in den Einstellungen einen an.
js-nocal-go = Kalender anlegen
js-copied = Kopiert.
js-copy-failed = Kopieren ging nicht. Das Passwort steht jetzt zum Abschreiben da.
js-ok = OK
js-io-pw-failed = Das Passwort konnte nicht erstellt werden. Versuche es noch einmal oder scanne den Code neu.
js-req-offline = Keine Verbindung zum Server.
js-req-offline-bar = Offline – Änderungen können gerade nicht gespeichert werden.
js-req-auth = Die Anmeldung ist abgelaufen.
js-req-forbidden = Dafür fehlt die Berechtigung.
js-req-notfound = Nicht gefunden – vielleicht anderswo gelöscht.
js-req-conflict = Inzwischen anderswo geändert.
js-req-invalid = Die Eingabe wurde nicht angenommen.
js-req-busy = Der Server ist gerade ausgelastet – bitte gleich noch einmal versuchen.
js-req-server = Der Server hat einen Fehler gemeldet – bitte später noch einmal versuchen.
js-req-conflict-ask = Das wurde inzwischen anderswo geändert. Deine Fassung darüber speichern oder die andere laden? (Esc: weiter bearbeiten)
js-req-mine = Meine Fassung speichern
js-req-theirs = Die andere laden (meine Änderungen verwerfen)
js-req-vis-shortened = Danach siehst du das nur noch gekürzt (die Freigabe zeigt diese Stufe nicht ganz). Trotzdem speichern?
js-req-vis-gone = Danach siehst du das gar nicht mehr (die Freigabe zeigt diese Stufe nicht). Trotzdem speichern?
js-req-vis-save = Trotzdem speichern
js-req-vis-back = Zurück zum Bearbeiten
js-req-alarms = In diesem geteilten Kalender werden deine Erinnerungen nicht gespeichert: Es bleiben nur die seines Besitzers. Trotzdem speichern?
js-req-series-lost = { $n ->
    [one] Mit dem neuen Wiederholungsmuster fällt %n einzeln geänderter Termin weg. Trotzdem speichern?
   *[other] Mit dem neuen Wiederholungsmuster fallen %n einzeln geänderte Termine weg. Trotzdem speichern?
}
js-req-restored = Deine ungespeicherten Änderungen von vor der Anmeldung sind wieder da – bitte prüfen und speichern.
js-req-copy = Kopieren in die Zwischenablage ging nicht.
js-week = KW %w %y
js-week-short = KW %w
js-cal-move-ask = „%t“ von %a auf %b verschieben?
js-cal-move-series = „%t“ ist ein Serientermin. Von %a auf %b verschieben?
js-cal-move-one = Nur diesen Termin
js-cal-move-all = Ganze Serie
js-cal-move-yes = Verschieben
js-cal-move-no = Abbrechen
js-ed-suggNone = Keine Vorschläge
js-ed-saved = gespeichert
js-ed-err = Fehler
js-ed-del = Diesen Termin löschen?
js-ed-del-one = Diesen Termin löschen? Die übrigen Termine der Serie bleiben.
js-ed-series-edit = „%t“ ist ein Serientermin. Was möchtest du bearbeiten?
js-ed-series-del = „%t“ ist ein Serientermin. Was möchtest du löschen?
js-ed-series-ask = Serientermin — beim Bearbeiten oder Löschen wählst du: nur dieser Termin, dieser und alle folgenden oder die ganze Serie.
js-ed-occ-hint = Einzelner Termin einer Serie — Änderungen gelten nur für diesen Termin.
js-ed-scope-following = Diesen und alle folgenden
js-ed-following-hint = Dieser und alle folgenden Termine — die Serie wird hier geteilt, frühere Termine bleiben, wie sie sind.
js-ed-del-following = Diesen und alle folgenden Termine löschen? Frühere Termine der Serie bleiben.
js-ed-delRule = Diese Regel löschen? Termine behalten ihre Werte.
js-ed-series = Serientermin — Änderungen gelten für die ganze Serie.
js-ed-newEv = Neuer Termin
js-ed-newTask = Neue Aufgabe
js-ed-editEv = Termin bearbeiten
js-ed-conflict = Anderswo geändert — bitte neu laden.
js-ed-copied = Kopiert
js-ed-delTask = Diese Aufgabe löschen?
js-search-jump = Springe zu
js-search-ev = Termine
js-search-ct = Kontakte
js-search-tk = Aufgaben
js-search-none = Nichts gefunden
js-ct-del = Diesen Kontakt löschen?
js-ct-err = Fehler
js-ct-phone = Telefon
js-ct-email = E-Mail
js-ct-create = Kontakt anlegen
js-ct-save = Speichern
js-ct-reset = Zurücksetzen
js-ct-cancel = Abbrechen
js-ct-delete = Löschen
js-ctsort-given = Vorname
js-ctsort-family = Nachname
js-ctsort-bday = Geburtstag
js-ctsort-email = E-Mail
js-ctsort-none = Ohne Angabe
js-sort-due = Fälligkeit
js-sort-done = Erledigungsdatum
js-sort-prio = Priorität
js-sort-pct = Fortschritt
js-sort-title = Titel
js-sort-cal = Kalender
js-sort-created = Erstellt
js-set-err = Fehler
js-set-active = Aktiv auf diesem Gerät.
js-set-denied = Benachrichtigungen wurden im Browser abgelehnt.
js-set-unsupported = Dieser Browser unterstützt keine Push-Nachrichten.
js-set-imported = { $n ->
    [one] %n Objekt importiert.
   *[other] %n Objekte importiert.
}
js-set-refused = { $n ->
    [one] %n Eintrag übersprungen: Die Freigabe nimmt ihn nicht an.
   *[other] %n Einträge übersprungen: Die Freigabe nimmt sie nicht an.
}
js-set-alarms-dropped = { $n ->
    [one] Die Erinnerungen von %n Eintrag wurden nicht übernommen: In einem geteilten Kalender gelten nur die seines Besitzers.
   *[other] Die Erinnerungen von %n Einträgen wurden nicht übernommen: In einem geteilten Kalender gelten nur die seines Besitzers.
}
js-set-skipped = { $n ->
    [one] %n Eintrag übersprungen: Der Server kann ihn nicht lesen.
   *[other] %n Einträge übersprungen: Der Server kann sie nicht lesen.
}
js-tk-open = Offen
js-tk-doing = In Arbeit
js-tk-done = Erledigt
js-tk-cancelled = Abgebrochen
js-tk-nodate = Ohne Datum
js-tk-overdue = Überfällig
js-tk-today = Heute
js-tk-week = Diese Woche
js-tk-later = Später
js-tk-del = Diese Aufgabe löschen?
js-tk-err = Fehler
js-tk-sort = Sortierung
js-tk-askDone = Aufgabe „%t“ als erledigt markieren?
js-tk-yes = Ja
js-tk-no = Nein
js-tk-asc = Aufsteigend
js-tk-desc = Absteigend
js-tk-done_at = erledigt
js-tk-due = fällig
js-tk-wasdue = war fällig
js-tk-empty = Hier ist nichts.
js-tk-prio = Priorität
js-tk-pct = % erledigt
js-tk-count = von
js-tk-keys = J/K blättern · Leer erledigt · E bearbeitet
js-tk-hist = dunkler = mehr erledigt
js-tk-histNone = An diesem Tag wurde nichts erledigt.
js-tk-nodateBox = Ohne Datum
js-tk-loading = lade …
js-tk-start = Beginn
js-tk-cats = Kategorien
js-tk-edit = Bearbeiten
js-pick-country = Land
js-pick-tz = Zeitzone
js-pick-whole = Ganzes Land
js-pick-all = Ganz %name
js-pick-default = Standard (%tz)
js-pick-none = Nichts gefunden
js-region-remove = Entfernen
js-region-first = Zur eigenen Region machen
js-region-own = Eigene
js-regions-none = Keine
js-regions-n = %n Regionen
js-snp-min = %n min
js-snp-h = %n Std.
js-snp-d = { $n ->
    [one] %n Tag
   *[other] %n Tage
}
js-snp-w = { $n ->
    [one] %n Woche
   *[other] %n Wochen
}
js-snp-u-min = min
js-snp-u-h = Std.
js-snp-u-d = Tage
js-snp-u-w = Wochen
js-snp-start = vor Beginn
js-snp-end = vor Ende
js-snp-begin = Beginn
js-snp-finish = Ende
js-snp-change = Ändern
js-snp-remove = Entfernen
js-snp-close = Schließen
js-snp-add = %what hinzufügen
js-snp-amount = Anzahl
js-snp-bad = Bitte eine Zahl größer 0
js-snp-max = Höchstens 366 Tage
js-snp-dup = Diesen Rastpunkt gibt es schon
js-snp-last = Ein Rastpunkt vor Beginn muss bleiben
js-snaps-n = { $n ->
    [one] %n Rastpunkt
   *[other] %n Rastpunkte
}
js-imp-file = Datei „%file“
js-imp-ev = { $n ->
    [one] %n Termin
   *[other] %n Termine
}
js-imp-td = { $n ->
    [one] %n Aufgabe
   *[other] %n Aufgaben
}
js-imp-jr = { $n ->
    [one] %n Journaleintrag
   *[other] %n Journaleinträge
}
js-imp-taken = aus der Datei: %what
js-imp-f-name = Name
js-imp-f-desc = Beschreibung
js-imp-f-color = Farbe
js-imp-f-tz = Zeitzone
js-imp-empty = Die Datei enthält keine Termine, Aufgaben oder Journaleinträge.
js-imp-other = Andere Datei wählen …
js-imp-in-file = In der Datei enthalten
js-imp-busy = Importiere …
js-imp-done = { $count ->
    [one] „%title“ angelegt · %count Eintrag importiert
   *[other] „%title“ angelegt · %count Einträge importiert
}
js-imp-ct = { $n ->
    [one] %n Kontakt
   *[other] %n Kontakte
}
js-imp-gr = { $n ->
    [one] %n Gruppe
   *[other] %n Gruppen
}
js-imp-ab-empty = Die Datei enthält keine Kontakte.
js-vw-rules = { $n ->
    [one] %n Regel
   *[other] %n Regeln
}
js-vw-days-n = { $n ->
    [one] %n Urlaubstag
   *[other] %n Urlaubstage
}
js-vw-cal-gone = Kalender nicht mehr da
js-vw-cat = Kategorie %c
js-vw-cats = Kategorien %c
js-vw-q = „%c“
js-vw-cats-none = keine Kategorie gewählt
js-vw-categories = Kategorien
js-vw-cat-any-short = Jede
js-vw-cat-new = Weitere Kategorie …
js-vw-cat-any = jede Kategorie
js-vw-cals-all = Alle eigenen Kalender
js-vw-cals-theirs = alle geteilten Kalender
js-vw-cals-pick = Auswahl
js-vw-cals-none = kein Kalender gewählt
js-vw-name = Bezeichnung
js-vw-optional = optional
js-vw-calendars = Kalender
js-vw-color = Farbe
js-vw-color-mine = Eigene Farbe
js-vw-icon = Symbol
js-vw-icon-none = Kein Symbol
js-vw-icon-mine = Eigenes Symbol
js-vw-invalid = Wähle eine Kategorie oder mindestens einen Kalender – sonst wird nicht gespeichert.
js-vw-done = Fertig
js-vw-days = Urlaubstage pro Jahr
js-vw-own = Eigene Regeln
js-vw-new = Neue Regel
js-vw-up = Nach oben
js-vw-none = Noch keine Regel.
js-vw-add = Regel hinzufügen
js-vw-first-wins = Passt ein Termin zu mehreren Regeln, gilt die oberste – danach die übernommenen.
js-vw-share = Teilen
js-vw-share-rules = Personen, die deine Kalender sehen, können diese Regeln übernehmen
js-vw-share-vac = Personen, die deine Kalender sehen, sehen deine Urlaubstage und Regeln
js-vw-share-hint = Geteilte Regeln wirken nur auf deine Kalender, die die Person ohnehin sieht. Farben und Symbole kann sie für sich ändern.
js-vw-share-hint-vac = Die Person sieht deine Urlaubstage und die Urlaube in deinen Kalendern, die sie ohnehin sieht.
js-vw-from-others = Von anderen geteilt
js-vw-others-none = Niemand teilt hierfür Regeln mit dir.
js-vw-others-nobody = Niemand teilt Kalender mit dir.
js-vw-others-hint = Übernommene Regeln wirken nur auf die Kalender der Person, die du siehst. Deine Farb- und Symbolwahl gilt nur für dich.
js-vw-others-hint-vac = Ihre Urlaube erscheinen im Urlaubsplaner in einer eigenen Zeile – gezählt nach den Terminen, die du siehst.
js-vw-adopt = „%what“ übernehmen
js-vw-del-ask = Regel „%what“ löschen?
js-vw-ico-luggage = Koffer
js-vw-ico-palm = Palme
js-vw-ico-plane = Flugzeug
js-vw-ico-party = Party
js-vw-ico-cake = Kuchen
js-vw-ico-star = Stern
js-vw-ico-heart = Herz
js-vw-ico-gift = Geschenk
js-vw-ico-house = Haus
js-vw-ico-car = Auto
js-vw-ico-briefcase = Aktentasche
js-vw-ico-grad = Schule
js-vw-ico-sun = Sonne
js-vw-ico-sofa = Sofa
js-vw-ico-flag = Fahne
js-vw-ico-users = Personen
js-vw-ico-dumbbell = Sport
js-vw-ico-music = Musik
js-vw-ico-stethoscope = Arzt
js-vw-ico-pin = Ort
js-vw-ico-globe = Welt
js-color-k-calendar = Kalender
js-color-k-addressbook = Adressbuch
js-color-k-event = Termin
js-color-k-task = Aufgabe
js-color-k-category = Kategorie
js-color-k-category-task = Aufgaben-Kategorie
js-color-k-holiday = Feiertage
js-color-k-school = Schulferien
js-color-src = %kind „%name“
js-color-more = { $n ->
   *[other] + %n weitere
}
js-color-count = { $n ->
    [one] %n Eintrag
   *[other] %n Einträge
}
js-color-changed = Neu eingefärbt: %n.
js-color-recolor-event = Bestehende Termine der Kategorie „%cat“ mit der alten Farbe: %n. Sollen sie die neue Farbe bekommen?
js-color-recolor-task = Bestehende Aufgaben der Kategorie „%cat“ mit der alten Farbe: %n. Sollen sie die neue Farbe bekommen?
js-color-recolor-yes = Umfärben
js-color-recolor-no = Nur die Regel
js-color-recolored = Umgefärbt: %n.
js-color-std = Standard
js-color-own = Eigene Farbe
js-color-ro = abonniert, nur lesbar
js-color-in-rule = In der Regel festgelegt
js-color-current = Aktuelle Farbe
js-color-add = Neue Farbe …
js-color-inherit-cal = Wie der Kalender – %cal
js-color-inherited = Geerbt: %src
js-color-del = Eigene Farbe löschen
js-color-del-to = Eigene Farbe löschen – danach: %src
js-color-edit = Farbe ändern
js-color-parents = Farbe von Kategorie oder Kalender
js-color-del-q-event = { $n ->
    [one] Eigene Farbe von „%name“ löschen?
   *[other] Eigene Farbe von %n Terminen „%name“ löschen?
}
js-color-del-q-task = { $n ->
    [one] Eigene Farbe von „%name“ löschen?
   *[other] Eigene Farbe von %n Aufgaben „%name“ löschen?
}
js-color-del-then = Danach gilt: %src.
js-color-del-seen = Das sehen auch alle anderen, die diesen Kalender nutzen.
js-color-del-yes = Löschen
js-color-pv-allday = Ganztägig
js-color-on-light = auf Hell %r : 1
js-color-on-dark = auf Dunkel %r : 1
js-color-new = Neue Farbe
js-color-for = für %what
js-color-tab-fan = Farbfächer
js-color-tab-field = Feld & Regler
js-color-close = Schließen
js-color-apply = Übernehmen
js-color-dist = Abstand zu den Farben im System
js-color-same = Fast gleich wie %src.
js-color-take = Diese nehmen
js-color-near = kaum zu unterscheiden
js-color-similar = ähnlich
js-color-prev = Karte zurück
js-color-next = Karte vor
js-color-fan-tone = %fam · Ton %n von 5
js-color-fan-near = Nächster Ton: %fam %n
js-color-text = Farbe als Text
js-color-dice = Zufällige, gut lesbare Farbe
js-color-sugg = Vorschläge
js-color-bad = Keine Farbe – z. B. #2f6fed, tomato oder rgb(20 120 200)
js-color-m-simple = Einfach
js-color-m-rgb = RGB
js-color-m-oklch = OKLCH
js-color-hue = Farbton
js-color-sat = Sättigung
js-color-light = Helligkeit
js-color-chroma = Buntheit
js-color-red = Rot
js-color-green = Grün
js-color-blue = Blau
js-color-fam-red = Rot
js-color-fam-coral = Koralle
js-color-fam-orange = Orange
js-color-fam-mustard = Senf
js-color-fam-lime = Limette
js-color-fam-green = Grün
js-color-fam-teal = Petrol
js-color-fam-sky = Himmel
js-color-fam-blue = Blau
js-color-fam-indigo = Indigo
js-color-fam-violet = Violett
js-color-fam-berry = Beere
js-color-fam-earth = Erde
js-color-fam-slate = Schiefer
js-color-g-calendar = Kalender
js-color-g-addressbook = Adressbücher
js-color-g-holiday = Feiertage & Ferien
js-color-g-category = Kategorien · Termine
js-color-g-category-task = Kategorien · Aufgaben
js-color-g-event = Termine mit eigener Farbe
js-color-g-task = Aufgaben mit eigener Farbe
js-color-g-offer = { $n ->
    [one] Im Farbwähler · %n Farbe
   *[other] Im Farbwähler · %n Farben
}
js-cfo-block-event = Kalender & Termine
js-cfo-block-task = Aufgaben
js-cfo-btn = Farben optimieren
js-cfo-title = Farben optimieren
js-cfo-sub-event = Kalender, Termine, ihre Kategorien, Feiertage und Ferien – alles, was die Kalenderansicht gemeinsam zeigt
js-cfo-sub-task = Aufgaben und ihre Kategorien – Kalenderfarben bleiben, wie sie sind
js-cfo-scope = Umfang
js-cfo-rec = empfohlen
js-cfo-l0 = Behutsam
js-cfo-l0-text = Nur Einträge mit genau gleichem Titel und Termine derselben Kategorie bekommen eine gemeinsame Farbe – die, die dort am häufigsten ist. Getrennt wird nichts.
js-cfo-l1 = Aufräumen
js-cfo-l1-text = Dazu gehören auch Titel mit gleichem Wortstamm („Urlaub“, „Urlaubstag“) und Kürzel („RB“ für „Rufbereitschaft“) zusammen. Fast gleiche Farben verschiedener Dinge werden getrennt.
js-cfo-l2 = Ordnen
js-cfo-l2-text = Kategorie, Kalender und Feiertage geben die Farbe ihrer Familie vor, nicht mehr die Mehrheit. Getrennt wird, was kaum zu unterscheiden ist.
js-cfo-l3 = Ausgewogen
js-cfo-l3-text = Wie „Ordnen“, aber getrennt wird auch, was sich nur ähnlich sieht. Weniger Farben, und alle gut zu unterscheiden.
js-cfo-l4 = Gründlich
js-cfo-l4-text = Auch Titel-Reihen wie „Projekt: …“ werden eine Familie, solange keine zwei Kategorien dagegen sprechen. Getrennt wird großzügig.
js-cfo-l5 = Neue Palette
js-cfo-l5-text = Alles aus „Gründlich“, und jede Familie bekommt eine neue Farbe aus professionellen Paletten (Apple, Google Kalender) – so weit auseinander wie möglich. Nur Kalender, Feiertage und Ferien behalten ihre. Ändert am meisten.
js-cfo-m-colors = Farben %a → %b
js-cfo-m-similar = Zu ähnlich %a → %b
js-cfo-m-changes = Änderungen: %n
js-cfo-manual = Von dir geändert: %n
js-cfo-discard = alle verwerfen
js-cfo-h-now = Elemente heute
js-cfo-h-act = Aktion
js-cfo-h-after = Farbe danach
js-cfo-help = Links ein Element am Griff ⠿ nach oben oder unten ziehen: auf eine andere Aktion = dort mit angleichen, auf einen Trenner zwischen zwei Aktionen = eigene Aktion „Trennen“. ⊘ nimmt ein Element aus. Rechts auf eine Farbe tippen = selbst wählen. Die mittlere Box lässt eine ganze Aktion aus.
js-cfo-empty = Auf dieser Stufe gibt es nichts zu verbessern.
js-cfo-empty-hint = Schieb den Regler nach rechts für mehr Vorschläge.
js-cfo-t-unify = Angleichen
js-cfo-t-separate = Trennen
js-cfo-t-repaint = Neue Farbe
js-cfo-tag-split = von dir abgetrennt
js-cfo-tag-moved = von dir geändert
js-cfo-tag-pin = deine Farbe
js-cfo-man-moved = verschoben
js-cfo-man-split = abgetrennt
js-cfo-on = ✓ Änderungen: %n
js-cfo-none = ✓ nichts zu ändern
js-cfo-off = ausgelassen – antippen
js-cfo-off-t = Diese Aktion auslassen
js-cfo-on-t = Diese Aktion wieder machen
js-cfo-why-pin = von dir gewählt
js-cfo-why-split = von dir abgetrennt
js-cfo-why-std = Standardfarbe (%kind)
js-cfo-why-cal = Farbe des Kalenders „%name“
js-cfo-why-cat = Farbe der Kategorie „%name“
js-cfo-why-most = häufigste Farbe (%n×)
js-cfo-why-pal = Palettenfarbe, weit weg von den anderen
js-cfo-why-same = neue Farbe: die bisherige ist dieselbe wie bei „%other“
js-cfo-why-near = neue Farbe: die bisherige ist kaum von „%other“ zu unterscheiden (%d)
js-cfo-why-none = alles ausgenommen
js-cfo-excl-state = ausgenommen, bleibt so
js-cfo-ro = abonniert, nur lesen
js-cfo-stay = hat die Farbe schon
js-cfo-grip = Anfassen und nach oben oder unten ziehen
js-cfo-unmove = Zurück an den alten Platz
js-cfo-excl = Dieses Element nicht ändern
js-cfo-incl = einbeziehen
js-cfo-incl-t = Wieder mit einbeziehen
js-cfo-entries = Einträge: %n
js-cfo-new = neu
js-cfo-edit = ändern
js-cfo-unpin = Vorschlag wiederherstellen
js-cfo-pick = Andere Farbe wählen
js-cfo-drop-join = Loslassen: hier mit angleichen
js-cfo-drop-split = Loslassen: eigene Aktion „Trennen“
js-cfo-n-moved = Wegen deiner Farbe für „%a“ bekommt „%b“ eine neue Farbe.
js-cfo-n-same = Deine Farbe für „%a“ ist dieselbe wie bei „%b“.
js-cfo-n-near = Deine Farbe für „%a“ ist kaum von „%b“ zu unterscheiden (Abstand %d).
js-cfo-n-both = Beide Farben hast du selbst gewählt.
js-cfo-n-cal = Kalenderfarben weichen nicht aus – wähl eine andere Farbe.
js-cfo-n-hol = Feiertags- und Ferienfarben bleiben – wähl eine andere Farbe.
js-cfo-n-fixed = Diese Farbe bleibt, wie sie ist.
js-cfo-n-full = Dort ist kein Platz mehr zum Ausweichen.
js-cfo-n-excl = (ausgenommen)
js-cfo-n-light = Deine Farbe für „%a“ ist auf hellem Hintergrund kaum zu sehen.
js-cfo-n-dark = Deine Farbe für „%a“ ist auf dunklem Hintergrund kaum zu sehen.
js-cfo-n-cats = Die Kategorien %list teilen sich danach eine Farbe.
# a quoted text in this language's marks (search hits, reminder text, colour notes)
js-quoted = „%t“
js-cfo-n-cal-event = Die Farbe des Kalenders „%a“ ändert sich damit auch auf der Aufgaben-Seite.
js-cfo-n-cal-task = Die Farbe des Kalenders „%a“ ändert sich damit auch in der Kalenderansicht.
js-cfo-ask-level = Von Hand geändert: %n (Farben gewählt, Elemente verschoben oder ausgenommen). Mit dem Umfang „%level“ wird alles neu berechnet, und diese Änderungen gehen verloren.
js-cfo-ask-yes = Verwerfen und ändern
js-cfo-ask-discard = Alle Änderungen verwerfen, die du von Hand gemacht hast?
js-cfo-discard-yes = Verwerfen
js-cfo-apply = Übernehmen
js-cfo-failed = Nicht geändert: %n.

# top-bar search: help, history, all results
search-help = Hilfe zur Suche
search-help-words = Mehrere Begriffe grenzen die Suche weiter ein.
search-or = oder
search-help-scope = Nur Termine, Kontakte oder Aufgaben durchsuchen:
search-help-cat = Nach einer Kategorie suchen (Termine aller Jahre):
search-help-cat-space = mit Leerzeichen:
search-help-cat-ex = Arbeit
search-help-cat-ex2 = Team Ost
search-scope-ev = termin
search-scope-ct = kontakt
search-scope-tk = aufgabe
search-help-date = Ein Datum wie „15.3.“, „März 2027“ oder „2027“ springt dorthin.
search-help-all = Vorschau zeigt nur die passendsten Treffer; Enter im Suchfeld zeigt alle. Dort lässt sich der Zeitraum von ±2 Jahren auf alle Jahre erweitern.
search-help-hist = Gesuchtes merkt sich der Verlauf (Einstellungen → Suche); Tab übernimmt den grauen Vorschlag ins Suchfeld.
search-key-focus = Suchfeld
search-key-move = wählen
search-key-open = öffnen / alle
search-key-tab = zu Vorschlag springen
search-key-esc = schließen
set-search = Suche
set-search-off = Nicht speichern
set-search-forever = Unbegrenzt
set-search-year = 1 Jahr
set-search-hist = Suchverlauf
set-search-keep = Aufbewahren
set-search-hint = Eine Suche kommt in den Verlauf, sobald du ein Ergebnis öffnest, alle Ergebnisse aufrufst oder mehrere Einträge daraus bearbeitest. Ein Klick darauf oder Tab übernimmt sie ins Suchfeld. Ältere Einträge löschen sich nach der gewählten Zeit.
set-search-entries = Einträge
set-search-clear = Verlauf löschen
set-search-empty = Noch keine Suchen gespeichert.
set-search-rm = Entfernen
set-search-uses = { $n }× gesucht
set-search-clear-ask = Den ganzen Suchverlauf löschen?
js-search-all = Details / Alle Ergebnisse
js-search-of = %n von %total
js-search-hist = Verlauf
js-search-histRm = Aus dem Verlauf entfernen
js-search-dlg = Alle Suchergebnisse
js-search-tabAll = Alle
js-search-close = Schließen
js-search-keys = ↑ ↓ wählen · Enter öffnen · Esc schließen
js-search-span = Zeitraum
js-search-span2 = ±2 Jahre
js-search-spanAll = Alle Jahre
js-cat-search = In der Suche zeigen
js-cat-rename = Umbenennen
js-cat-rule-new = Regel anlegen
js-cat-rule-edit = Regel bearbeiten
js-cat-delete = Löschen
js-cat-q-event = termin: category:%cat
js-cat-q-task = aufgabe: category:%cat
js-cat-rename-q = Neuer Name für „%cat“:
js-cat-cancel = Abbrechen
js-cat-new = Anlegen
js-cat-new-q = Name der neuen Kategorie:
js-cat-merge = „%to“ gibt es schon. Sollen „%cat“ und „%to“ zu einer Kategorie zusammengeführt werden?
js-cat-existing = vorhanden
js-cat-create = „%name“ neu anlegen
js-cat-merge-yes = Zusammenführen
js-cat-delete-q-event = { $n ->
    [one] Kategorie „%cat“ löschen und von %n Termin entfernen?
   *[other] Kategorie „%cat“ löschen und von %n Terminen entfernen?
}
js-cat-delete-q-task = { $n ->
    [one] Kategorie „%cat“ löschen und von %n Aufgabe entfernen?
   *[other] Kategorie „%cat“ löschen und von %n Aufgaben entfernen?
}
js-cat-delete-q-empty = Kategorie „%cat“ mit ihrer Regel löschen?
js-cat-done-event = { $n ->
    [one] %n Termin geändert. Rückgängig über den Verlauf.
   *[other] %n Termine geändert. Rückgängig über den Verlauf.
}
js-cat-done-task = { $n ->
    [one] %n Aufgabe geändert. Rückgängig über den Verlauf.
   *[other] %n Aufgaben geändert. Rückgängig über den Verlauf.
}
js-cat-skipped = { $n ->
    [one] %n Eintrag in einem fremden oder nur lesbaren Kalender bleibt unverändert.
   *[other] %n Einträge in fremden oder nur lesbaren Kalendern bleiben unverändert.
}
js-cat-failed = { $n ->
    [one] %n Eintrag ließ sich nicht ändern.
   *[other] %n Einträge ließen sich nicht ändern.
}
js-cp-own = eigener Kalender
js-cp-group = Gruppe %by
js-cp-write = geteilt von %by · %by sieht die Änderung
js-cp-read = nur lesbar · bleibt unverändert
js-cp-cals = Kalender
js-cp-affects = Regeln oder Ansichten von %names nutzen diese Kategorie und greifen dort dann nicht mehr.
js-cp-affects-more = { $n ->
    [one] Regeln oder Ansichten einer weiteren Person können betroffen sein.
   *[other] Regeln oder Ansichten von %n weiteren Personen können betroffen sein.
}
js-cp-noundo = Änderungen in Kalendern von %names lassen sich nicht über deinen Verlauf rückgängig machen.
js-cp-views = Ansichtsregeln
js-cp-view-year = Jahresansicht: %rule
js-cp-view-countdown = Countdown-Wand: %rule
js-cp-view-vacation = Urlaubsplaner: %rule
js-cp-view-drop = Regel wird entfernt
js-cp-view-keep = nur „%cat“ wird entfernt, die Regel bleibt für: %others
js-cp-views-follow = Diese Ansichtsregeln ziehen mit: %rules.
js-cp-view-stay = Regel bleibt unverändert
js-cp-views-noundo = Die Änderung an den Ansichtsregeln lässt sich nicht rückgängig machen.
js-cat-gone = Kategorie gelöscht.
js-cat-renamed = Kategorie umbenannt.
js-cat-rename-where = „%cat“ umbenennen – in welchen Kalendern?
js-cat-delete-where = „%cat“ entfernen – aus welchen Kalendern?
js-cat-rename-to = Neuer Name
js-cat-rest = { $n ->
    [one] %n Eintrag behält den alten Namen.
   *[other] %n Einträge behalten den alten Namen.
}
js-cat-sec-own = Eigene
js-cat-sec-write = Geteilt (Schreibberechtigung)
js-cat-sec-read = Nur lesbar
js-cat-conflict = Zwei Schreibweisen mit verschiedenen Regeln – speichere die Regel, um eine zu behalten.
js-cat-others = Andere Regel:
js-cat-adopt-q = Regel von %who für „%cat“ übernehmen?
js-cat-adopt-yes = Übernehmen
js-cat-adopt-mine = Deine Regel
js-cat-adopt-theirs = Regel von %who
js-cat-adopt-none = keine
js-cat-adopted = Regel von %who übernommen.
js-undo = Rückgängig
js-rx-lock = Vorgabe
js-rx-default = Vorlage
js-rx-title = Titel
js-rx-allday = Ganztägig
js-rx-color = Farbe
js-rx-where = Ort
js-rx-alarm = Erinnerung
js-rx-min = { $n ->
    [one] %n Minute vorher
   *[other] %n Minuten vorher
}
js-rx-repeat = Wiederholung
js-rx-status = Status
js-rx-transp = Zeit anzeigen als
js-rx-class = Sichtbarkeit
js-rx-priority = Priorität
js-rx-link = Link
js-ct-shared-lock = Vorgabe gilt hier nicht: geteilter Kalender
js-ct-lock-own = Vorgaben gelten in deinen eigenen Kalendern und denen deiner Gruppen. In geteilten Kalendern belegen sie neue Einträge nur vor.
js-vw-cat-unused = Kein Termin trägt diese Kategorie mehr.
js-search-only = Nur %what
js-search-series = %n Termine
js-search-why = Gefunden in
js-search-f-title = Titel
js-search-f-location = Ort
js-search-f-cats = Kategorie
js-search-f-person = Person
js-search-f-email = E-Mail
js-search-f-link = Link
js-search-f-note = Notiz
js-search-f-related = Verknüpft
js-search-f-status = Status
js-search-f-geo = Koordinaten
js-search-f-coll = Sammlung
js-search-f-name = Name
js-search-f-org = Firma
js-search-f-job = Position
js-search-f-affix = Namenszusatz
js-search-f-im = Messenger
js-search-f-address = Adresse
js-search-f-web = Webseite
js-search-f-rel = Beziehung
js-search-f-phone = Telefon
js-search-f-bday = Geburtstag
js-search-f-anniv = Jahrestag
js-search-f-date = Datum
js-search-f-due = Fällig
js-search-f-start = Beginn
js-search-f-done = Erledigt am
js-search-k-word = ganzes Wort
js-search-k-prefix = Wortanfang
js-search-k-joined = zusammengeschrieben
js-search-k-chain = Wortanfänge
js-search-k-inside = im Wort
js-search-k-gaps = Buchstaben mit Lücken
js-search-k-typo = ähnlich wie „%m“
js-search-k-phone = Ziffern
js-search-k-date = Datum

# first start (js/onboarding/*.js): the overview and the hints that lead to each setting
js-onb-start-title = Erste Schritte
js-onb-go-settings = Bevor du PractiCal nutzen kannst, fehlen noch ein paar Einstellungen.
js-onb-go-settings-b = Klicke jederzeit auf dieses Zahnrad, um zu den Programmeinstellungen zu gelangen.
js-onb-back = Zurück zu allen Einstellungen.
js-onb-back-b = Hier ist nichts mehr offen. Der nächste Punkt liegt eine Ebene höher.
js-onb-tz-title = Zeitzone
js-onb-tz-row = Lokale Zeitzone festlegen.
js-onb-tz-row-b = Dadurch werden Zeitangaben in Kalenderterminen an deine lokale Uhrzeit angepasst.
js-onb-tz-act = Vorgeschlagen: %tz
js-onb-tz-act-b = Suche deine Zone in der Liste — oder bestätige den Vorschlag. Danach rechnet jeder Termin ohne eigene Zone damit.
js-onb-regions-title = Feiertage
js-onb-regions-row = Region angezeigter Feiertage anpassen.
js-onb-regions-none = Keine Feiertage anzeigen
js-onb-tz-keep = Vorschlag übernehmen
js-onb-regions-row-b = Wähle deine Region, damit der Kalender die Feiertage einzeichnet. Ohne Region bleiben sie aus.
js-onb-regions-add = Im Kalender angezeigte Feiertage erweitern.
js-onb-regions-add-b = Du kannst auch mehrere hinzufügen, wenn du die Feiertage mehrerer Regionen angezeigt bekommen möchtest.
js-onb-school-title = Schulferien
js-onb-school-row = Region angezeigter Schulferien anpassen.
js-onb-school-row-b = Wähle die Region, deren Ferien du angezeigt bekommen möchtest — sie kann eine andere sein als die der Feiertage. Ohne Region werden keine Ferienzeiten dargestellt.
js-onb-school-none = Keine Schulferien anzeigen
js-onb-done-title = Fertig eingerichtet
js-onb-done-body = Alle Grundeinstellungen sind vorgenommen. Jede davon findest du dort wieder, wo ich sie dir gezeigt habe.
js-onb-done-go = Los geht’s
js-onb-school-add = Im Kalender angezeigte Ferien erweitern.
js-onb-school-add-b = Auch hier darfs mehr als eine sein, wenn du die Ferien mehrerer Regionen angezeigt bekommen möchtest.
js-onb-either = { $n ->
    [one] Ein Weg ist markiert.
   *[other] Die %n Wege sind markiert — nimm den, der dir passt.
}
js-onb-calendar-title = Kalender
js-onb-calendar-row = Kalender und Adressbücher anlegen oder importieren.
js-onb-calendar-row-b = Noch ist keiner angelegt — und ohne Kalender gibt es nichts, wo ein Termin angelegt werden kann.
js-onb-calendar-ways = Drei Wege zum Kalender.
js-onb-calendar-ways-b = Anlegen, wenn du frisch anfängst. Importieren, wenn du deine alte Kalender-Anwendung nicht mehr nutzen willst — die Termine ziehen einmalig um. Synchronisieren, wenn du sie weiter parallel nutzen willst — dann bleiben beide Seiten zusammen.
js-onb-addressbook-title = Adressbuch
js-onb-addressbook-row = Kalender und Adressbücher anlegen oder importieren.
js-onb-addressbook-row-b = Für Kontakte fehlt noch ein Adressbuch — ohne eines gibt es nichts, wo ein Kontakt angelegt werden kann.
js-onb-addressbook-ways = Drei Wege zum Adressbuch.
js-onb-addressbook-ways-b = Anlegen, wenn du frisch anfängst. Importieren, wenn du deine alte Kontakte-Anwendung nicht mehr nutzen willst — die Kontakte ziehen einmalig um. Synchronisieren, wenn du sie weiter parallel nutzen willst.
js-onb-name = Gib ihm einen Namen.
js-onb-name-b = Der Name steht später in der Liste und auf jedem Gerät. Farbe und Komponenten sind vorbelegt.
js-onb-make = Alle Felder sind mit Standardwerten vorbelegt.
js-onb-make-b = Du kannst alles ändern — oder einfach anlegen und später anpassen.
js-onb-import = Wähle die Datei und importiere sie.
js-onb-import-b = Aus der Datei entsteht die Sammlung; umbenennen kannst du sie danach.

## change history (/history): values and labels (domain::history_text), placeholders %name
hx-unit-min = Min.
hx-unit-h = Std.
hx-unit-d = Tage
hx-unit-w = Wochen
hx-al-before = %n vorher
hx-al-after = %n danach
hx-al-at-start = zum Beginn
hx-al-end = bezogen auf das Ende
hx-alarm = Erinnerung
hx-rr-daily = täglich
hx-rr-weekly = wöchentlich
hx-rr-monthly = monatlich
hx-rr-yearly = jährlich
hx-rr-daily-n = alle %n Tage
hx-rr-weekly-n = alle %n Wochen
hx-rr-monthly-n = alle %n Monate
hx-rr-yearly-n = alle %n Jahre
hx-rr-until = bis %date
hx-prio-high = hoch
hx-prio-mid = mittel
hx-prio-low = niedrig
hx-v-tentative = vorläufig
hx-v-confirmed = bestätigt
hx-v-cancelled = abgesagt
hx-v-needs-action = offen
hx-v-in-process = in Arbeit
hx-v-completed = erledigt
hx-v-public = öffentlich
hx-v-private = privat
hx-v-confidential = vertraulich
hx-v-opaque = belegt
hx-v-transparent = frei
hx-file = Datei
hx-a-coll = Kalender / Adressbuch
hx-a-override = Termin am %date
hx-a-summary = Titel
hx-a-dtstart = Beginn
hx-a-dtend = Ende
hx-a-duration = Dauer
hx-a-due = Fällig
hx-a-completed = Erledigt am
hx-a-percent-complete = Fortschritt
hx-a-location = Ort
hx-a-geo = Koordinaten
hx-a-description = Notiz
hx-a-valarm = Erinnerung
hx-a-rrule = Wiederholung
hx-a-exdate = Ausnahmen
hx-a-rdate = Zusätzliche Termine
hx-a-categories = Kategorien
hx-a-color = Farbe
hx-a-attendee = Teilnehmer
hx-a-organizer = Organisator
hx-a-status = Status
hx-a-class = Sichtbarkeit
hx-a-transp = Belegt
hx-a-priority = Priorität
hx-a-url = Link
hx-a-attach = Anhang
hx-a-conference = Konferenz
hx-a-related-to = Verknüpft mit
hx-a-fn = Name
hx-a-n = Name (Teile)
hx-a-nickname = Spitzname
hx-a-tel = Telefon
hx-a-email = E-Mail
hx-a-adr = Adresse
hx-a-bday = Geburtstag
hx-a-anniversary = Jahrestag
hx-a-org = Firma
hx-a-title = Position
hx-a-role = Rolle
hx-a-note = Notiz
hx-a-photo = Foto
hx-a-impp = Messenger
hx-a-related = Beziehung
hx-a-acknowledged = Erinnerung quittiert
hx-a-dtstamp = Zeitstempel
hx-a-last-modified = Zuletzt geändert
hx-a-sequence = Versionszähler
hx-a-created = Angelegt
hx-a-rev = Version

hx-al-to = an %who
hx-al-repeat = %n× wiederholt, alle %every
hx-prio-none = keine
hx-v-action-display = Anzeige
hx-v-action-audio = Ton
hx-v-action-email = E-Mail
hx-v-action-procedure = Programm
hx-v-prox-arrive = beim Ankommen
hx-v-prox-depart = beim Losfahren
hx-v-prox-connect = beim Verbinden
hx-v-prox-disconnect = beim Trennen
hx-v-accepted = zugesagt
hx-v-declined = abgesagt
hx-v-delegated = weitergegeben
hx-v-chair = Leitung
hx-v-req-participant = erforderlich
hx-v-opt-participant = optional
hx-v-non-participant = zur Info
hx-v-individual = Person
hx-v-group = Gruppe
hx-v-resource = Ressource
hx-v-room = Raum
hx-v-unknown = unbekannt
hx-v-parent = übergeordnet
hx-v-child = untergeordnet
hx-v-sibling = gleichrangig
hx-t-home = privat
hx-t-work = dienstlich
hx-t-cell = mobil
hx-t-fax = Fax
hx-t-pager = Pager
hx-t-text = SMS
hx-t-video = Video
hx-t-main = Hauptnummer
hx-t-iphone = iPhone
hx-t-other = sonstige
hx-t-pref = bevorzugt
hx-t-spouse = Ehepartner
hx-t-child = Kind
hx-t-parent = Elternteil
hx-t-sibling = Geschwister
hx-t-friend = Freund
hx-t-colleague = Kollege
hx-a-x-alt-desc = Notiz (formatiert, Outlook)
hx-a-styled-description = Notiz (formatiert)
hx-a-image = Bild
hx-a-contact = Kontakt
hx-a-resources = Ressourcen
hx-a-comment = Kommentar
hx-a-x-abdate = Weiteres Datum
hx-a-x-abrelatednames = Beziehung
hx-a-x-socialprofile = Profil
hx-a-gender = Geschlecht
hx-a-kind = Art
hx-a-member = Mitglied
hx-a-source = Quelle
hx-a-lang = Sprache
hx-a-tz = Zeitzone
hx-a-url-work = Link
hx-a-deathdate = Todestag
hx-a-logo = Logo
hx-a-label = Adress-Etikett
hx-a-prodid = Programm
hx-a-version = Format-Version
hx-a-x-microsoft-cdo-busystatus = Belegt (Outlook)
hx-a-x-apple-travel-advisory-behavior = Fahrzeit-Hinweis (Apple)
hx-a-x-apple-structured-location = Ort mit Koordinaten (Apple)
hx-a-vlocation = Ort (Block)
hx-a-participant = Beteiligte (Block)
hx-a-vresource = Ressource (Block)

## change history page (history.js, shipped with its data)
hxj-title = Änderungen
hxj-count = { $n ->
    [one] %n Änderung
   *[other] %n Änderungen
}
hxj-zoom = Zeitfenster
hxj-days = %n Tage
hxj-q = Filtern: Titel, Werte, Person, Gerät, #Nr
hxj-filter = Filter
hxj-view = Ansicht
hxj-v-map = Linienplan
hxj-v-list = Liste mit Details
hxj-today = Heute
hxj-yesterday = Gestern
hxj-now = jetzt
hxj-k-event = Termin
hxj-k-task = Aufgabe
hxj-k-contact = Kontakt
hxj-kp-event = Termine
hxj-kp-task = Aufgaben
hxj-kp-contact = Kontakte
hxj-bulk-colors = Farben übernommen („%name“)
hxj-bulk-colors-rm = Eigene Farbe gelöscht („%name“)
hxj-bulk-cat-rename = Kategorie „%name“ umbenannt in „%to“
hxj-bulk-cat-delete = Kategorie „%name“ gelöscht
hxj-bulk-import = Import
hxj-bulk-import-name = Import „%name“
hxj-src-ui = Oberfläche
hxj-src-dav = Gerät (Sync)
hxj-src-import = Import
hxj-src-undo = Rückgängig
hxj-act-create = erstellt
hxj-act-update = geändert
hxj-act-move = verschoben
hxj-act-delete = gelöscht
hxj-act-restore = wiederhergestellt
hxj-act-take = übernommen
hxj-s-undo = %who hat %ref rückgängig gemacht
hxj-s-bulk = %who hat %n %kinds %act
hxj-s-event = %who hat den Termin %title %act
hxj-s-task = %who hat die Aufgabe %title %act
hxj-s-contact = %who hat den Kontakt %title %act
hxj-s-take-event = Termin %title erstellt, von %who übernommen
hxj-s-take-task = Aufgabe %title erstellt, von %who übernommen
hxj-s-take-contact = Kontakt %title erstellt, von %who übernommen
hxj-undone-short = rückgängig
hxj-quoted = „%t“
hxj-more = { $n ->
   *[other] und %n weitere
}
hxj-empty = (leer)
hxj-coll-gone = (gelöscht)
hxj-attr-occurrence = Einzeltermin einer Serie
hxj-st-reverts = macht %ref rückgängig
hxj-st-undone = rückgängig gemacht durch %ref
hxj-st-inactive = inaktiv · Element gelöscht durch %ref
hxj-dot-undone = rückgängig gemacht
hxj-dot-inactive = inaktiv
hxj-why-undone = Schon rückgängig gemacht (%ref).
hxj-why-inactive = Inaktiv: das Element wurde mit %ref entfernt.
hxj-why-gone = Das Element gibt es nicht mehr (%ref) – erst das Löschen rückgängig machen.
hxj-why-exists = Das Element gibt es schon wieder.
hxj-why-same = Das Element hat schon den alten Stand.
hxj-why-coll = Der Kalender bzw. das Adressbuch ist gelöscht.
hxj-why-access = Kein Schreibzugriff auf diesen Kalender bzw. dieses Adressbuch.
hxj-undo = Rückgängig machen
hxj-undo-warn = Rückgängig machen – mit Hinweis
hxj-undo-anyway = Trotzdem rückgängig machen
hxj-cancel = Abbrechen
hxj-err = Das hat nicht geklappt.
hxj-ask = %ref rückgängig machen?
hxj-done = %ref rückgängig gemacht → neue Änderung %id.
hxj-w-later = { $n ->
    [one] „%title“ wird gelöscht. Die spätere Änderung (%refs) wird damit inaktiv.
   *[other] „%title“ wird gelöscht. Die %n späteren Änderungen (%refs) werden damit inaktiv.
}
hxj-w-conflict = „%label“ wurde danach geändert%by. Rückgängig überschreibt „%cur“ mit „%old“.
hxj-w-skip = Übersprungen: „%title“ – %why
hxj-f-kinds = Typ
hxj-f-srcs = Quelle
hxj-f-who = Person
hxj-f-acts = Aktion
hxj-f-colls = Kalender / Adressbuch
hxj-f-attrs = Geändertes Attribut
hxj-f-period = Zeitraum
hxj-f-status = Status
hxj-p-all = { $n ->
    [one] Alles (%n Tag)
   *[other] Alles (%n Tage)
}
hxj-p-today = Heute
hxj-p-yesterday = Gestern
hxj-p-7 = Letzte 7 Tage
hxj-p-30 = Letzte 30 Tage
hxj-p-custom = Zeitraum …
hxj-fs-all = Alle
hxj-fs-active = Aktiv
hxj-fs-undone = Rückgängig
hxj-st-only-active = nur aktive
hxj-st-only-undone = nur rückgängig/inaktiv
hxj-only-el = Nur „%title“
hxj-only-el-tip = Nur dieses Element zeigen
hxj-with-tech = mit technischen
hxj-show-tech = Technische Änderungen zeigen
hxj-reset = Filter zurücksetzen
hxj-lg-hollow = rückgängig / inaktiv
hxj-lg-arc = Rückgängig springt zurück
hxj-empty-window = Keine Änderung in diesem Zeitfenster.
hxj-before-window = { $n ->
    [one] %n passende Änderung liegt vor dem Zeitfenster –
   *[other] %n passende Änderungen liegen vor dem Zeitfenster –
}
hxj-retention = { $n ->
    [one] Die Historie reicht %n Tag zurück (bis %date). Ältere Änderungen werden täglich entfernt.
   *[other] Die Historie reicht %n Tage zurück (bis %date). Ältere Änderungen werden täglich entfernt.
}
hxj-close = Schließen
hxj-tech = technisch
hxj-col-before = Vorher
hxj-col-after = Nachher
hxj-col-now = Heute
hxj-col-el = Element
hxj-present = vorhanden
hxj-new = neu
hxj-note-create = Erstellt mit:
hxj-note-delete = Gelöscht wurde:
hxj-note-restore = Wiederhergestellt wurde:
hxj-note-take = Übernommen wurde:
hxj-same-as-after = = Nachher
hxj-pv-no = Nicht rückgängig zu machen
hxj-pv-plain = Die Änderung wird zurückgenommen.
hxj-pv-note = Das Rückgängig ist selbst eine neue Änderung und lässt sich wieder zurücknehmen.
hxj-see = %ref ansehen
hxj-pick = Links eine Änderung wählen.
hxj-back = Liste
hxj-hist-of = Verlauf von „%title“
hxj-ruler = Zeitleiste
hxj-none = Nichts gefunden.
hxj-born = Erstellt am %date
hxj-born-k = Erstellt
hxj-older = Ältere Änderungen laden

# first start (domain::onboarding): the language gate and the way back to the hints
onb-lang-title = Sprache
onb-lang-ask = PractiCal spricht die Sprache deines Browsers. Stimmt das?
onb-lang-go = Weiter
onb-lang-later = Später: Einstellungen › Allgemein › Sprache
onb-reopen = Erste Schritte
onb-reopen-hint = Zeigt die Einrichtungshinweise wieder an. Was du schon bestätigt hast, bleibt bestätigt.
err-onboarding-step = Unbekannter Einrichtungsschritt.
err-lang = Diese Sprache gibt es nicht.

# --- remote import and sync (domain::remote)
calendar-sync = Kalender synchronisieren …
addressbook-sync = Adressbuch synchronisieren …
set-remote-import = Von Nextcloud importieren
set-remote-sync = Mit Nextcloud synchronisieren
rm-server = Server-Adresse
rm-connect = Anmelden …
rm-connect-hint = Die Anmeldung läuft in einem neuen Browser-Fenster bei Nextcloud selbst. PractiCal sieht dein Passwort nie und bekommt nur ein App-Passwort, das du in Nextcloud jederzeit widerrufen kannst.
js-rm-waiting = Warte auf die Bestätigung im anderen Fenster …
rm-waiting = Warte auf die Bestätigung im anderen Fenster …
rm-scope-hint = Nextcloud gibt dem App-Passwort auch Zugriff auf deine Dateien. Du kannst das in Nextcloud unter „Sicherheit“ für dieses Passwort abschalten.
rm-pick = Was möchtest du übernehmen?
rm-pick-hint = Mehrere auf einmal sind möglich. Angeboten werden nur deine eigenen Kalender und Adressbücher: geteilte gibt Nextcloud nicht vollständig heraus — private Termine fehlen ganz, vertrauliche schrumpfen auf „Beschäftigt“.
rm-owner-hint = Gilt für alle gewählten Sammlungen. Gehören sie einer Gruppe, sehen und bearbeiten alle Mitglieder sie – bei einer Synchronisation gehen ihre Änderungen auch an deinen Server.
js-rm-nothing = Hier ist nichts, was sich übernehmen lässt.
js-rm-readonly-src = nur lesen (Nextcloud erlaubt kein Schreiben)
rm-import-go = Einmalig importieren
rm-link-go = Synchronisation einrichten
rm-direction = Richtung
rm-both = Beide Richtungen
rm-pull = Nur lesen
js-rm-both-hint = Änderungen werden in beide Richtungen übertragen. Ändern beide Seiten denselben Termin, gewinnt Nextcloud – deine Fassung bleibt im Änderungsverlauf und lässt sich dort zurückholen.
rm-both-hint = Änderungen werden in beide Richtungen übertragen. Ändern beide Seiten denselben Termin, gewinnt Nextcloud – deine Fassung bleibt im Änderungsverlauf und lässt sich dort zurückholen.
js-rm-pull-hint = Es wird nur von Nextcloud gelesen. Dort wird nichts geändert.
rm-every = Synchronisation alle
rm-minutes = Minuten
rm-every-hint = Eigene Änderungen gehen sofort raus. Dieser Takt gilt für das Nachfragen bei Nextcloud.
rm-links = Synchronisation
rm-never = noch nicht gelaufen
rm-now = Jetzt synchronisieren
rm-remove = Synchronisation beenden
js-rm-remove-hint = Die Sammlung und ihre Einträge bleiben in PractiCal. Nur die Verbindung wird getrennt und das App-Passwort bei Nextcloud gelöscht.
rm-remove-hint = Die Sammlung und ihre Einträge bleiben in PractiCal. Nur die Verbindung wird getrennt und das App-Passwort bei Nextcloud gelöscht.
rm-ran = Letzte Synchronisation
rm-by = Eingerichtet von
err-remote-kind = Unbekannte Art von Sammlung.
err-remote-href = Der Server hat auf eine Adresse außerhalb verwiesen.
err-remote-discover = Auf diesem Server war kein Kalender-Zugang zu finden.
err-remote-login = Die Anmeldung bei Nextcloud hat nicht geklappt.
err-remote-auth = Das App-Passwort gilt nicht mehr. Melde dich neu an.
err-remote-status = Nextcloud hat mit { $status } geantwortet.
err-remote-net = Nextcloud war nicht erreichbar ({ $what }).
err-remote-busy = Nextcloud bittet um { $seconds } Sekunden Pause.
err-remote-gone = Diese Sammlung gibt es auf dem Server nicht mehr.
err-remote-no-key = Für eine dauerhafte Synchronisation fehlt dem Server ein Schlüssel. Einmaliger Import geht trotzdem.
err-remote-too-many = Mehr Synchronisationen sind nicht möglich.
err-remote-wait = Gerade erst gelaufen – bitte kurz warten.
err-remote-both-maker = Nur wer diese Synchronisation eingerichtet hat, kann sie auch in den anderen Server schreiben lassen.
err-remote-read-only = Der andere Server lässt diese Sammlung nur lesen.
err-remote-not-offered = Diese Sammlung wird nicht mehr angeboten.
hxj-src-sync = Synchronisation
err-remote-skipped = Einige Einträge konnten nicht synchronisiert werden. Die nächste Synchronisation versucht es erneut.
err-remote-cut = Die Antwort von Nextcloud war unvollständig. Beim nächsten Versuch wird es erneut probiert.
err-remote-big = Die Antwort von Nextcloud war zu groß (Grenze { $limit } Bytes).
err-remote-already-linked = Dieser Kalender wird schon synchronisiert.
err-remote-unreachable = Nextcloud war nicht erreichbar.
js-onb-remote = Adresse eintragen, dann anmelden.
js-onb-remote-b = Die Adresse deines Nextcloud, z. B. nextcloud.example.com. Die Anmeldung läuft danach in einem neuen Fenster bei Nextcloud selbst; PractiCal sieht dein Passwort nie.
js-onb-remote-sync = Adresse eintragen, dann anmelden.
js-onb-remote-sync-b = Wie beim Import, nur bleibt die Verbindung bestehen: Änderungen gehen danach in beide Richtungen. Du kannst auch „nur lesen“ wählen.
js-onb-remote-pick-cal = Verbunden. Wähle die Kalender und starte den Import.
js-onb-remote-pick-cal-b = Alle deine Kalender sind schon angehakt. Nimm weg, was nicht mitkommen soll, und klicke dann auf „Einmalig importieren“.
js-onb-remote-pick-ab = Verbunden. Wähle die Adressbücher und starte den Import.
js-onb-remote-pick-ab-b = Alle deine Adressbücher sind schon angehakt. Nimm weg, was nicht mitkommen soll, und klicke dann auf „Einmalig importieren“.
js-onb-remote-sync-pick-cal = Verbunden. Wähle die Kalender und richte die Synchronisation ein.
js-onb-remote-sync-pick-cal-b = Alle deine Kalender sind schon angehakt. Nimm weg, was nicht synchronisiert werden soll, prüfe Richtung und Takt und klicke dann auf „Synchronisation einrichten“.
js-onb-remote-sync-pick-ab = Verbunden. Wähle die Adressbücher und richte die Synchronisation ein.
js-onb-remote-sync-pick-ab-b = Alle deine Adressbücher sind schon angehakt. Nimm weg, was nicht synchronisiert werden soll, prüfe Richtung und Takt und klicke dann auf „Synchronisation einrichten“.
src-nextcloud = Von Nextcloud …
set-sync-calendar = Kalender synchronisieren
set-sync-addressbook = Adressbuch synchronisieren
sync-hint = Der Kalender bleibt mit der anderen Anwendung verbunden: Änderungen gehen in beide Richtungen. Wähle die Quelle.
imp-choose-vcf = Von .vcf-Datei …
js-onb-from = Woher sollen die Einträge kommen?
js-onb-from-b = Aus einer Datei, die du exportiert hast, oder direkt von Nextcloud. Beides holt einmalig und merkt sich danach nichts.
js-onb-sync = Womit soll synchronisiert werden?
js-onb-sync-b = Die Verbindung bleibt bestehen: was du hier änderst, steht auch dort, und umgekehrt.
rm-server-ph = nextcloud.example.com
rm-doing = Wird übernommen …
js-rm-doing-title = Wird übernommen …
js-rm-entry-count = { $n ->
    [one] 1 Eintrag
   *[other] { $n } Einträge
  }
js-rm-need-server = Bitte die Adresse deines Nextcloud eintragen.
err-remote-no-server = Ohne Server-Adresse geht es nicht.
err-remote-bad-server = Das ist keine Server-Adresse. Erwartet wird z. B. nextcloud.example.com.
err-remote-bad-direction = Diese Richtung gibt es nicht.
err-remote-https = Die Adresse muss mit https:// erreichbar sein — sonst gehen Passwort und Termine unverschlüsselt über die Leitung.
err-remote-private = Diese Adresse liegt nicht im offenen Internet. Aus Sicherheitsgründen erreicht der Server nur öffentliche Adressen; eigene Server muss die Betreiberin freigeben.
js-rm-need-pick = Bitte mindestens eines auswählen.
js-rm-doing = Hole %name … (%n von %of)
js-rm-took = { $n ->
    [one] %n übernommen.
   *[other] %n übernommen.
}
js-rm-failed = { $n ->
    [one] %n nicht übernommen.
   *[other] %n nicht übernommen.
}

# PractiCalUploader (domain::uploader; only with PRACTICAL__UPLOADER=true)
err-calendar-read-only = Dieser Kalender ist schreibgeschützt.
err-no-writable-calendar = Es gibt keinen Kalender, in den neue Termine geschrieben werden können. Lege in den Einstellungen einen Kalender an.
err-name-too-long = Der Name ist zu lang (höchstens 60 Zeichen).
err-uploader-ics = Ungültiger Termin im Upload: { $uid }
err-uploader-too-many = Zu viele Kalender oder Termine in einem Upload.
hxj-src-uploader = PractiCalUploader
wiz-uploader-sub = Outlook für macOS
upl-label = Uploader
upl-title = PractiCalUploader verbinden
upl-text = Installiere den PractiCalUploader auf dem Mac, auf dem Outlook läuft. Wie, steht unter
upl-device = Gerätename
upl-owner = Kalender gehören
upl-create = Verbinden
upl-done-title = Uploader verbunden
upl-done-text = Welche Outlook-Kalender hochgeladen werden, wählst du auf dem Mac: „practicaluploader calendars“.
upl-gone-text = Die Verbindungsdaten werden nur einmal gezeigt. Richte den Uploader neu ein: Ein Gerät, das sich nie verbunden hat, wird nach einem Tag von selbst entfernt.
upl-gone-title = Verbindungsdaten nicht mehr sichtbar
upl-config = Verbindungsdaten
upl-wait-3 = Mit diesem Befehl verbindet sich der Uploader sofort zum ersten Mal:
upl-wait-2 = Füge diese Verbindungsdaten ein und schließe mit Ctrl-D ab. Das Passwort darin siehst du nur jetzt.
upl-wait-1 = Führe auf dem Mac diesen Befehl aus:
upl-wait-title = Uploader einrichten
upl-wait-label = Einrichten
upl-owner-foot = Die hochgeladenen Kalender gehören dir oder der gewählten Gruppe. Welche Outlook-Kalender, wählst du später auf dem Mac.
err-calendar-managed = Diesen Kalender verwaltet ein PractiCalUploader. Wähle ihn dort ab oder lösche das Gerät unter „Verbundene Geräte“.
err-uploader-other-device = Den Kalender { $key } verwaltet bereits ein anderer PractiCalUploader.
upl-del-title = { $name } trennen
upl-del-calendars = Diese Kalender auch löschen
upl-del-also = { $name } auch löschen
upl-del-hint = Angehakte Kalender kommen in den Papierkorb. Die anderen bleiben schreibgeschützt; du kannst sie später löschen. Verbindest du den Uploader neu, übernimmt er seine Kalender wieder.
upl-del-go = Gerät trennen
upl-managed-hint = Diesen Kalender verwaltet ein PractiCalUploader. Entfernen kannst du ihn im Uploader (abwählen) oder zusammen mit dem Gerät unter „Verbundene Geräte“.
ed-read-only = Schreibgeschützter Kalender · nur Ansicht
ed-al-share = In einem geteilten Kalender bleiben nur die Erinnerungen seines Besitzers: deine werden nicht gespeichert.

# Sharing calendars and address books (state::Collections, domain::sharing)
err-share-trash-href = Unter diesem Namen liegt beim Besitzer ein Eintrag im Papierkorb. Wähle einen anderen Namen.
err-share-foreign-uid = Diesen Termin gibt es im Kalender schon unter einem anderen Namen.
err-share-uid-changed = Die Kennung (UID) eines vorhandenen Eintrags lässt sich nicht ändern.
err-share-level = Ändern kannst du nur, was du vollständig siehst.
err-share-read-only = Das ist nur zum Lesen mit dir geteilt.
err-share-owner = Mit dem Besitzer selbst kannst du nicht teilen.
err-share-owner-member = Mitglieder der Besitzer-Gruppe haben schon vollen Zugriff.
err-share-unknown = Es gibt keinen Nutzer und keine Gruppe mit diesem Namen oder dieser E-Mail-Adresse.
err-share-gone = Diese Freigabe gibt es nicht mehr.
err-share-ambiguous = Dieser Name und diese E-Mail-Adresse gehören verschiedenen Nutzern.
err-share-not-shareable = Geburtstagskalender und Abonnements lassen sich nicht teilen.
err-visibility = Vertrauliche Termine dürfen nicht mehr zeigen als private.
err-group-busy = An dieser Gruppe läuft gerade eine andere Änderung. Versuch es gleich noch einmal.
share-title = Freigaben
share-shared-by = Geteilt von
share-read = Nur lesen
share-write = Lesen und schreiben
share-group-note = Die Gruppe verwaltet ihre Mitglieder selbst; Mitglieder können weitere aufnehmen.
share-members = Mitglieder jetzt: { $list }
share-access-of = Zugriff von { $name }
share-none = Mit niemandem geteilt.
share-end = Freigabe beenden
share-end-of = Freigabe für { $name } beenden
confirm-unshare = Die Freigabe für { $name } beenden? Dort verschwindet die Sammlung.
share-with = Teilen mit
share-with-ph = Name oder E-Mail-Adresse
share-sugg = Vorschläge
privacy-title = Privatsphäre
privacy-sharing = Teilen
privacy-find = Beim Teilen auffindbar
privacy-find-both = Name und E-Mail
privacy-find-id = Name
privacy-find-email = E-Mail
privacy-find-none = Nicht auffindbar
privacy-by-id = Über Name und Nutzernamen
privacy-by-email = Über E-Mail-Adresse
privacy-no-email = Noch keine bekannt
privacy-find-hint = Wenn du das möchtest, können anderen Nutzern beim Teilen von Kalendern und Adressbüchern dein Nutzername oder deine E-Mail-Adresse vorgeschlagen werden. Wer deinen Nutzernamen oder deine Adresse ganz kennt, kann auch ohne Vorschlag mit dir teilen. Die Einstellung regelt nur, ob man dich in Vorschlägen findet: Wer mit dir teilt oder mit dir in einer Gruppe ist, sieht deinen Namen und Nutzernamen.
privacy-vis-hint = Du kannst die Sichtbarkeit deiner Termine auf „privat“ oder „vertraulich“ stellen. Im Kalender kannst du dann festlegen, wie diese Termine in geteilten Kalendern dargestellt werden.
share-access = Zugriff
share-go = Teilen
share-uploader-hint = Einen Kalender des Uploaders teilst du am besten nur zum Lesen: Er überschreibt Änderungen beim nächsten Abgleich.
share-remove = Aus meiner Liste entfernen
confirm-share-remove = „{ $name }“ aus deiner Liste entfernen? Der Besitzer behält die Sammlung.
confirm-share-remove-group = „{ $name }“ für die ganze Gruppe „{ $group }“ entfernen? Alle Mitglieder verlieren den Zugriff; der Besitzer behält die Sammlung.
js-share-confirm = Mit %name teilen?
js-share-members = Mitglieder jetzt: %list
vis-title = Was andere sehen
vis-hint = So erscheinen private und vertrauliche Termine dieses Kalenders allen, mit denen du ihn teilst – in jeder App. Ohne Einstellung bleiben beide verborgen.
vis-of = Sichtbarkeit: { $kind }
vis-l0 = Gar nicht
vis-l1 = Nur die Zeit
vis-l2 = Zeit und Titel
vis-l3 = Zeit, Titel und Ort
vis-l4 = Alles
vis-apps-hint = Vertrauliche Termine zeigen nie mehr als private. Geräte, die einen Termin schon geladen haben, behalten ihn, bis sie neu abgleichen.
flash-shared = Geteilt.
flash-unshared = Freigaben beendet.

# one change to many entries (js/bulk.js), the search field's filters (js/search-fill.js)
err-bulk-field = Dieses Feld lässt sich nicht für mehrere Einträge ändern.
err-bulk-allday = Ganztägig: Für eine Uhrzeit bitte auch „Von“ angeben.
err-bulk-series-zone = Diese Serie ist in einer anderen Zeitzone gespeichert. Bitte ändere ihre Zeit einzeln.
err-bulk-alarm-date = Ohne Datum ist keine Erinnerung möglich.
js-search-ins = Suchfilter einfügen
js-search-ins-event = Nur Termine
js-search-ins-task = Nur Aufgaben
js-search-ins-contact = Nur Kontakte
js-search-ins-cat = Kategorie
js-search-ins-src = Quelle
js-search-ins-src-sub = Kalender oder Adressbuch
js-search-ins-title = Titel
js-search-ins-title-sub = genau dieser Titel
js-search-ins-color = Farbe
js-search-ins-color-sub = eigene Farbe
js-search-w-event = { search-scope-ev }
js-search-w-contact = { search-scope-ct }
js-search-w-task = { search-scope-tk }
js-search-v-cat = Kategorien
js-search-v-cal = Kalender
js-search-v-ab = Adressbücher
js-search-v-col = Farben
js-search-v-none = Kein passender Eintrag
js-search-v-ro = nur lesen
js-bulk-all = Alle auswählen
js-bulk-none = Nichts auswählen
js-bulk-edit = Bearbeiten
js-bulk-pick = %t auswählen
js-bulk-ro = Nur lesen: kann nicht geändert werden
js-bulk-keys = Klick auf die Zeile öffnet · Kästchen wählt aus · Umschalt+Klick wählt bis hier
js-bulk-h-event = { $n ->
    [one] %n Termin bearbeiten
   *[other] %n Termine bearbeiten
}
js-bulk-h-contact = { $n ->
    [one] %n Kontakt bearbeiten
   *[other] %n Kontakte bearbeiten
}
js-bulk-h-task = { $n ->
    [one] %n Aufgabe bearbeiten
   *[other] %n Aufgaben bearbeiten
}
js-bulk-hint = „verschieden“ heißt: Die Werte unterscheiden sich und bleiben so. Was du änderst, gilt für alle.
js-bulk-series = { $n ->
    [one] Ein Eintrag ist eine Serie: Die Änderung gilt für die ganze Serie.
   *[other] %n Einträge sind Serien: Die Änderung gilt für die ganze Serie.
}
js-bulk-skipped = { $n ->
    [one] Ein gewählter Eintrag ist schreibgeschützt und bleibt, wie er ist.
   *[other] %n gewählte Einträge sind schreibgeschützt und bleiben, wie sie sind.
}
js-bulk-mixed = verschieden
js-bulk-revert = Änderung zurücknehmen
js-bulk-clear = Bei allen leeren
js-bulk-changes = { $n ->
    [one] %n Änderung
   *[other] %n Änderungen
}
js-bulk-nochange = Noch nichts geändert
js-bulk-cat-add = Kategorie für alle hinzufügen
js-bulk-cat-part = bei %n von %total
js-bulk-cat-new = neu
js-bulk-cat-give = %c allen geben
js-bulk-cat-rm = %c bei allen entfernen
js-bulk-cat-keep = %c: Änderung zurücknehmen
js-bulk-cat-hint = Gestrichelt: nur ein Teil hat sie. Ohne Klick bleibt das so.
js-bulk-lock-shared = { $n ->
    [one] In geteilten Kalendern gelten deine Vorgaben nicht: %n Eintrag behält seine Werte.
   *[other] In geteilten Kalendern gelten deine Vorgaben nicht: %n Einträge behalten ihre Werte.
}
js-bulk-need-from = Bitte noch „Von“ angeben
js-bulk-ask-event = { $n ->
    [one] %n Termin ändern?
   *[other] %n Termine ändern?
}
js-bulk-ask-contact = { $n ->
    [one] %n Kontakt ändern?
   *[other] %n Kontakte ändern?
}
js-bulk-ask-task = { $n ->
    [one] %n Aufgabe ändern?
   *[other] %n Aufgaben ändern?
}
js-bulk-ask-add = Kategorie hinzufügen
js-bulk-ask-rm = Kategorie entfernen
js-bulk-empty = leer
js-bulk-save = { save }
js-bulk-yes = Ändern
js-bulk-back = Zurück
js-bulk-done-event = { $n ->
    [one] %n Termin geändert.
   *[other] %n Termine geändert.
}
js-bulk-done-contact = { $n ->
    [one] %n Kontakt geändert.
   *[other] %n Kontakte geändert.
}
js-bulk-done-task = { $n ->
    [one] %n Aufgabe geändert.
   *[other] %n Aufgaben geändert.
}
js-bulk-failed = { $n ->
    [one] %n Eintrag blieb unverändert:
   *[other] %n Einträge blieben unverändert:
}
js-bulk-share = { $n ->
    [one] %n Eintrag liegt danach in einer Freigabe, in der du ihn nur gekürzt oder gar nicht siehst. Trotzdem ändern?
   *[other] %n Einträge liegen danach in einer Freigabe, in der du sie nur gekürzt oder gar nicht siehst. Trotzdem ändern?
}
js-bulk-share-alarm = { $n ->
    [one] %n Eintrag liegt in einer Freigabe: Sie behält nur die Erinnerungen des Besitzers. Trotzdem ändern?
   *[other] %n Einträge liegen in einer Freigabe: Sie behält nur die Erinnerungen des Besitzers. Trotzdem ändern?
}
js-bulk-del-event = { $n ->
    [one] %n Termin löschen? Serien werden ganz gelöscht.
   *[other] %n Termine löschen? Serien werden ganz gelöscht.
}
js-bulk-del-contact = { $n ->
    [one] %n Kontakt löschen?
   *[other] %n Kontakte löschen?
}
js-bulk-del-task = { $n ->
    [one] %n Aufgabe löschen?
   *[other] %n Aufgaben löschen?
}
js-bulk-gone-event = { $n ->
    [one] %n Termin gelöscht.
   *[other] %n Termine gelöscht.
}
js-bulk-gone-contact = { $n ->
    [one] %n Kontakt gelöscht.
   *[other] %n Kontakte gelöscht.
}
js-bulk-gone-task = { $n ->
    [one] %n Aufgabe gelöscht.
   *[other] %n Aufgaben gelöscht.
}
js-bulk-undone = Rückgängig gemacht.
js-bulk-undo-no = Rückgängig ging nicht: Seitdem hat sich etwas geändert, oder Einträge liegen in einem mit dir geteilten Kalender. Unter „Änderungen“ kannst du es prüfen.
js-bulk-al-before = %t vorher
js-bulk-al-own = eigene Einstellung
js-bulk-color-std = vom Kalender geerbt
js-bulk-f-title = { ed-title-label }
js-bulk-f-date = { ed-date }
js-bulk-f-allday = { ed-allday }
js-bulk-f-due = { ed-due }
js-bulk-f-from = { ed-from }
js-bulk-f-to = { ed-to }
js-bulk-f-cal = { ed-calendar }
js-bulk-f-color = { ed-color }
js-bulk-f-location = { ed-address }
js-bulk-f-status = { ed-status }
js-bulk-f-transp = { ed-transp }
js-bulk-f-priority = { ed-priority }
js-bulk-f-alarm = { ed-card-alarm }
js-bulk-f-note = { ed-card-note }
js-bulk-f-org = { ct-org }
js-bulk-f-department = { ct-dept }
js-bulk-f-job = { ct-title }
js-bulk-f-street = { ct-street }
js-bulk-f-code = { ct-code }
js-bulk-f-city = { ct-city }
js-bulk-f-class = { ed-class }
js-bulk-f-ab = Adressbuch
js-bulk-f-web = Webseite
js-bulk-c-general = { ed-card-general }
js-bulk-c-when = { ed-card-when }
js-bulk-c-where = { ed-card-where }
js-bulk-c-alarm = { ed-card-alarm }
js-bulk-c-mark = { ed-card-status }
js-bulk-c-note = { ed-card-note }
js-bulk-c-cats = { ed-card-cats }
js-bulk-c-work = { ct-card-work }
js-bulk-c-adr = { ct-card-adr }
js-bulk-c-web = { ct-card-web }
js-bulk-o-status-none = { ed-unset }
js-bulk-o-status-CONFIRMED = { ed-st-confirmed }
js-bulk-o-status-TENTATIVE = { ed-st-tentative }
js-bulk-o-status-CANCELLED = { ed-st-cancelled }
js-bulk-o-tstatus-NEEDS-ACTION = { ed-tst-open }
js-bulk-o-tstatus-IN-PROCESS = { ed-tst-doing }
js-bulk-o-tstatus-COMPLETED = { ed-tst-done }
js-bulk-o-tstatus-CANCELLED = { ed-tst-cancelled }
js-bulk-o-transp-none = { ed-transp-default }
js-bulk-o-transp-OPAQUE = { ed-transp-opaque }
js-bulk-o-transp-TRANSPARENT = { ed-transp-transparent }
js-bulk-o-priority-none = { ed-prio-none }
js-bulk-o-priority-1 = { ed-prio-high }
js-bulk-o-priority-5 = { ed-prio-medium }
js-bulk-o-priority-9 = { ed-prio-low }
js-bulk-o-class-none = { ed-class-default }
js-bulk-o-allday-1 = ja
js-bulk-o-allday-0 = nein, mit Uhrzeit
js-bulk-o-class-PUBLIC = { ed-class-public }
js-bulk-o-class-PRIVATE = { ed-class-private }
js-bulk-o-class-CONFIDENTIAL = { ed-class-confidential }
js-bulk-o-alarm-none = { ed-prio-none }
js-bulk-o-alarm-0 = { ed-reminder-0 }
search-help-src = Nur in einem Kalender oder Adressbuch suchen:
search-help-ins = Der Knopf + im Suchfeld fügt diese Filter ein und schlägt ihre Werte vor.
