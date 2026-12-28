app-name = PractiCal
nav-calendar = Calendrier
nav-contacts = Contacts
nav-tasks = Tâches
nav-history = Modifications
nav-settings = Réglages
source-code = Code source (AGPL-3.0)
logout = Se déconnecter
scheme-toggle = Changer de thème
search-placeholder = Rechercher : événements, contacts, tâches, date, …
filter = Filtrer
filter-calendars = Calendriers
filter-addressbooks = Carnets d'adresses
filter-all = Tous
filter-pin = Accès rapide à côté du filtre
filter-none = Aucun
login-title = Connexion
login-with = Se connecter avec { $name }
login-redirecting = Redirection vers la connexion …
login-username = Nom d'utilisateur
login-password = Mot de passe
login-submit = Se connecter
login-failed = Échec de la connexion.
login-too-many = Trop de tentatives échouées – veuillez patienter une minute puis réessayer.
login-hint = Tout compte RustiCal peut se connecter. Un nouveau compte est créé lors de la première connexion sur { $dav }.
login-hint-signup = Tout compte de l’authentification unique peut se connecter. Un nouveau compte est créé ici lors de la première connexion.
login-no-account = Il n’existe pas encore de compte pour cette connexion.
login-create-account = Créer un compte sur RustiCal
login-id-rejected = Le nom d’utilisateur de l’authentification unique n’est pas autorisé comme nom de compte.
tab-account = Appareils connectés
tab-groups = Groupes
tab-collections = Calendriers et carnets d'adresses
tab-trash = Corbeille
tab-categories = Catégories
cat-hint = Une catégorie peut préremplir des réglages d'un événement (modèle, modifiable dans l'événement) ou les imposer (verrou, non modifiable dans l'événement). Avec plusieurs catégories, celle placée le plus haut dans l'événement l'emporte. Les verrous ne s'appliquent que dans cette interface, dans vos propres calendriers et ceux de vos groupes ; dans les calendriers partagés, ils ne font que préremplir les nouveaux événements. Les autres apps de calendrier peuvent tout modifier.
cat-share-label = Partager les règles
cat-share = Partager mes règles de catégorie
cat-share-hint = Lorsque vous partagez un calendrier avec quelqu'un, cette personne voit votre règle pour une catégorie qu'elle voit elle-même et peut la reprendre. Faire partie du même groupe ne suffit pas. À l'inverse, la règle d'une personne qui partage un calendrier avec vous apparaît ici à côté de la catégorie lorsqu'elle diffère de la vôtre.
cat-count = { $n ->
    [one] { $n } événement
   *[other] { $n } événements
}
cat-none = Aucune catégorie pour l'instant.
cat-add = Nouvelle catégorie
tab-general = Général
pref-sec-alarms = Rappels
groups-intro = Un groupe appartient à ses membres : chaque membre peut ajouter ou retirer des membres, créer les calendriers et carnets d'adresses du groupe et supprimer le groupe.
group-name-placeholder = Nouveau groupe, p. ex. Famille
group-create = Créer le groupe
group-leave = Quitter
group-delete = Supprimer le groupe …
group-delete-explain = Supprime le groupe « { $name } » avec tous ses calendriers et carnets d'adresses.
group-purge-explain = Supprime définitivement le groupe « { $name } » avec tous ses calendriers et carnets d'adresses. Cette action est irréversible.
confirm-type = Saisir pour confirmer :
group-delete-confirm = Mettre à la corbeille
groups-none = Vous ne faites partie d'aucun groupe.
member-remove = retirer
member-pick = Choisir un membre …
member-add = Ajouter
n-calendars = { $n ->
    [one] 1 calendrier
   *[other] { $n } calendriers
}
n-addressbooks = { $n ->
    [one] 1 carnet d'adresses
   *[other] { $n } carnets d'adresses
}
trash-retention = { $days ->
    [one] Tout ce qui est dans la corbeille reste restaurable pendant { $days } jour.
   *[other] Tout ce qui est dans la corbeille reste restaurable pendant { $days } jours.
}
calendars = Calendriers
addressbooks = Carnets d'adresses
col-first-calendar = Mon agenda
col-first-addressbook = Mes contacts
col-name = Nom
col-owner = Appartient à
col-components = Contenu
col-color = Couleur
col-description = Description
col-created = Créé
group = Groupe
subscription = Abonnement
timezone = Fuseau horaire
save = Enregistrer
create = Créer
delete = Supprimer
restore = Restaurer
purge = Supprimer définitivement
purge-confirm = Supprimer définitivement
expires = expire le
deleted-by = supprimé par { $name }
calendar-create = Créer un calendrier …
calendar-import = Importer un calendrier …
set-import-calendar = Importer un calendrier
imp-choose = Depuis un fichier .ics …
imp-hint = La source devient un nouvel agenda. Nom, description, couleur et fuseau horaire sont repris lorsqu’ils y figurent — vous pouvez les changer avant l’import.
imp-comp-hint = Ce que contient le fichier reste activé.
imp-go = Importer
addressbook-create = Créer un carnet d'adresses …
addressbook-import = Importer un carnet d'adresses …
set-import-addressbook = Importer un carnet d'adresses
imp-ab-hint = La source devient un nouveau carnet d’adresses. Les fichiers vCard ne portent pas de nom : le nom du fichier est proposé — vous pouvez le changer avant l’import.
token-new-hint = Nouveau mot de passe – copiez-le maintenant, il ne sera plus affiché :
# "add a device" (settings › connected devices, routes::connect)
connect-hero-title = Vos calendriers sur tous vos appareils
connect-hero-text = Événements, contacts et tâches sur smartphone, tablette et ordinateur – toujours synchronisés avec PractiCal.
connect-add = Ajouter un appareil
devices-title = Mes appareils connectés
devices-since = connecté depuis le { $date }
devices-seen-hour = dernière connexion récemment
devices-seen-hours = { $n ->
    [one] dernière connexion il y a une heure
   *[other] dernière connexion il y a { $n } heures
}
devices-seen-days = { $n ->
    [one] dernière connexion il y a un jour
   *[other] dernière connexion il y a { $n } jours
}
devices-none = Aucun appareil connecté pour l'instant.
devices-foot = Un appareil déconnecté cesse aussitôt de se synchroniser. Vos données restent.
device-disconnect = Déconnecter
confirm-disconnect = Déconnecter « { $name } » ? L'appareil ne se synchronisera plus.
wiz-step = Étape { $n } sur { $of }
wiz-back = Retour
wiz-choose-title = Que voulez-vous connecter ?
wiz-choose-text = Choisissez l'appareil ou l'app.
wiz-android-sub = Smartphone ou tablette
wiz-manual = Manuel
wiz-manual-sub = Toute autre app
wiz-qr = Code QR
wiz-install-text = La plupart des boutiques font payer DAVx⁵ un petit prix ; sur F-Droid, il est gratuit.
wiz-fee = petit prix
wiz-free = gratuit
wiz-free-apk = APK, gratuit
wiz-store-scan = Scannez avec l'appareil photo du téléphone pour ouvrir DAVx⁵ sur { $store }.
wiz-connect-title = Connecter avec DAVx⁵
about-label = Comment ça marche
about-title = Comment vos calendriers arrivent sur le téléphone
about-d-sync = DAVx⁵ synchronise
about-d-apps = vos apps d'agenda et de contacts
about-1 = Pour synchroniser vos agendas et contacts de PractiCal avec Android, il faut une app : DAVx⁵.
about-2 = DAVx⁵ n'est pas lui-même l'app d'agenda ou de contacts.
about-3 = Vous continuez à utiliser l'app d'agenda et de contacts de votre choix sur Android – elles reçoivent leur contenu de DAVx⁵.
about-4 = Après l'installation, vous connectez DAVx⁵ une seule fois à PractiCal et le configurez.
about-5 = Les pages suivantes vous montrent comment, simplement et étape par étape.
about-go = C'est parti
inst-label = Installer
inst-title = Installer et configurer DAVx⁵
inst-skip = DAVx⁵ déjà configuré ? Connecter directement ›
inst-step1 = 1 · Installer
inst-step2 = 2 · L'ouvrir une fois et le configurer
inst-step2-text = À la première ouverture, DAVx⁵ affiche quelques pages d'introduction ; configurez-les ainsi :
inst-cap-perm = Activez tous les interrupteurs
inst-cap-battery = Activez l'interrupteur, puis →
dx-battery-title = Intervalles de synchronisation régulières
done-phone-lead = Sur le téléphone, la suite :
inst-cap-backup = Cochez la case, puis ✓
inst-cap-welcome = Terminé – ne touchez plus rien ici, revenez à PractiCal
inst-sys-title = Un interrupteur ne s'active pas ?
inst-sys-text = Dans DAVx⁵, touchez « { dx-app-settings } » et réglez :
inst-sys-1 = Notifications : autoriser
inst-sys-2 = Autorisations : tout autoriser
inst-sys-3 = « Gérer l'app si elle n'est pas utilisée » : désactiver
inst-sys-4 = Définir par défaut : activer « Ouvrir les liens compatibles »
inst-sys-5 = Batterie : « Sans restriction »
inst-sys-note = Les intitulés peuvent varier un peu selon le téléphone.
inst-next = Configuré – suivant
wiz-missing-banner = DAVx⁵ n'est pas encore installé sur cet appareil. Installez-le et configurez-le – puis continuez avec « { inst-next } ».
dx-permissions = Autorisations
dx-keep-perms = Conserver les autorisations
dx-all-below = Tout autoriser
dx-app-settings = Paramètres de l'application
dx-backup-title = Rappel de sauvegardes
dx-backup-accept = Je dispose déjà d'une stratégie de sauvegarde ou je n'en ai pas besoin.
dx-welcome = Bienvenue sur DAVx⁵!
sys-notifications = Notifications
sys-allowed = Autorisées
sys-permissions = Autorisations
sys-all = toutes autorisées
sys-unused = Gérer l'app si inutilisée
sys-links = Ouvrir les liens compatibles
sys-battery = Batterie
sys-unrestricted = Sans restriction
dx-add-account = Ajouter un compte
dx-login-nc = Se connecter avec Nextcloud
dx-server = Adresse du serveur Nextcloud
dx-account-name = Nom du compte
dx-group-method = Méthode pour les contacts de type groupe :
dx-groups-vcards = Les groupes sont des VCards indépendantes
dx-groups-cats = Les groupes sont des catégories pour chacun des contacts
dx-caldav = Agendas (CalDAV)
dx-carddav = Carnets d'adresses (CardDAV)
dx-sync-now = Synchroniser maintenant
wiz-scan-label = Scanner avec le téléphone
wiz-scan-title = Scannez avec l'appareil Android
wiz-scan-text = Scannez le code avec l'appareil photo de votre appareil Android. DAVx⁵ s'ouvre et se connecte à PractiCal. Si DAVx⁵ manque, l'app s'ouvre dans le Play Store : installez-la et configurez-la (comme décrit à la page précédente), puis scannez de nouveau le code. Si l'app ne s'ouvre pas, fermez complètement DAVx⁵ et le navigateur une fois.
wiz-scan-then = Puis sur le téléphone :
wiz-connect-lead = Un appui ouvre DAVx⁵ avec votre serveur. Ensuite :
wiz-how-1 = Dans DAVx⁵, touchez « { wiz-scr-1 } » en bas à gauche
wiz-how-2 = Dans le navigateur, touchez « { connect-ok } »
wiz-how-after = Cette page vous montre ensuite les trois derniers réglages dans DAVx⁵.
trail-back = Retour à DAVx⁵
trail-cals = Activer les agendas
next-manual = Plus dans le manuel de DAVx⁵ ›
next-lead = Encore trois réglages dans DAVx⁵ :
next-1-text = Touchez ✕ en bas à gauche. Cette fenêtre se ferme et DAVx⁵ réapparaît.
next-2-title = Créer le compte
next-2-text = Vous pouvez garder le nom du compte. Choisissez « { dx-groups-cats } » et touchez « { wiz-scr-3 } ».
next-2-rec = Recommandé : c'est aussi ainsi que PractiCal regroupe les contacts.
next-3-text = Activez tous les agendas sous « { dx-caldav } », puis tous les carnets d'adresses sous « { dx-carddav } ».
next-4-text = DAVx⁵ se synchronise désormais tout seul. « { dx-sync-now } » récupère tout immédiatement.
connect-done-other = Touchez ✕ pour revenir à { $app } et y terminer la configuration.
wiz-scr-1 = Se connecter
wiz-scr-3 = Finis
wiz-waiting = En attente de votre appareil…
wiz-done-title = Connecté !
wiz-done-just = connecté à l'instant
wiz-new = nouveau
wiz-another = Ajouter un autre appareil
wiz-finish = Terminé
manual-title = Connexion manuelle
manual-server = Serveur
manual-server-addr = Adresse du serveur
manual-user = Nom d'utilisateur
manual-caldav = CalDAV (calendriers, tâches)
manual-carddav = CardDAV (contacts)
manual-server-foot = La plupart des apps n'ont besoin que de l'adresse du serveur et trouvent le reste seules.
manual-pw-label = Mot de passe pour un appareil
manual-pw-placeholder = Saisissez un nom pour l'appareil…
manual-pw-create = Créer un mot de passe
manual-pw-foot = Connectez-vous dans l'app avec votre nom d'utilisateur et ce mot de passe – jamais avec votre mot de passe PractiCal. Chaque appareil a le sien ; il apparaît sous « Mes appareils connectés » dès que l’appareil s’est connecté avec lui. Un mot de passe inutilisé pendant 24 heures est supprimé.
connect-page-title = Connecter un appareil
connect-title = Connecter { $app } ?
connect-text = L'app obtient l'accès aux calendriers, contacts et tâches de { $user }.
connect-name = Nom de l'appareil
connect-name-hint = C'est ainsi qu'il apparaît sous « Mes appareils connectés ». Vous pouvez l'y déconnecter à tout moment.
connect-warn = Ne confirmez que si vous venez de lancer cette connexion sur votre propre appareil.
connect-ok = Connecter
connect-done-title = Connecté
connect-gone-title = Ce lien a expiré
connect-gone-text = Relancez la connexion dans l'app.
connect-name-android = Appareil Android (DAVx⁵)
# "add a device" › iPhone/iPad (no app: a configuration profile, routes::connect apple_*)
ios-about-title = Vos agendas sur votre iPhone
ios-about-apps = Calendrier, Rappels et Contacts
ios-about-2 = Vous chargez depuis PractiCal un « profil » sur votre iPhone. Il contient tous les réglages de connexion.
ios-about-3 = Le profil s'installe dans Réglages. iOS l'y indique « { io-not-signed } » – c'est normal pour ce type de profil.
ios-load-label = Charger le profil
ios-load-title = Charger le profil sur l'iPhone
ios-scan-text = Sur l’iPhone, ouvrez le { io-cc } et touchez « { io-scan } ». Visez le code.
ios-scan-note = Le code vaut pour un appareil et se renouvelle tout seul. Ne le montrez à personne : il connecte un appareil à votre compte.
ios-here-text = Un appui charge le profil pour cet appareil.
ios-not-safari = Seuls Safari et Chrome peuvent installer des profils. Ouvrez ce lien dans Safari :
ios-load = Charger le profil
ios-then = Ensuite :
ios-loaded-sub = a chargé le profil
ios-inst-title = Installez maintenant le profil
ios-inst-text = Ouvrez Réglages sur l'iPhone. Installez le profil dans les 8 minutes – sinon iOS le supprime.
ios-trouble = Des problèmes, ou pas de « { io-loaded } » ?
ios-trouble-1 = Le profil chargé se trouve aussi sous { io-settings } › { io-general } › { io-vpn }.
ios-trouble-2 = Après 8 minutes, il a expiré : revenez en arrière et chargez-le à nouveau.
ios-trouble-3 = En { io-lockdown }, aucun profil ne peut être installé.
ios-trouble-4 = Si la « { io-sdp } » impose un délai, installez le profil dans un lieu familier, par exemple chez vous.
ios-inst-next = Installé – suivant
io-page-title = Configurer PractiCal sur cet appareil
io-page-text = Chargez le profil et installez-le : Calendrier, Rappels et Contacts de cet appareil se synchronisent alors avec PractiCal (compte { $user }).
apple-profile-text = Agendas, rappels et contacts de { $user } depuis PractiCal.
connect-gone-apple = Relancez « { connect-add } » dans PractiCal sous { tab-account }.
io-cap-allow = Touchez « { io-allow } »
io-cap-close = Touchez « { io-close } »
io-cap-settings = Ouvrez { io-settings }, touchez « { io-loaded } » en haut
io-cap-install = Touchez « { io-install } », puis saisissez le code de l'iPhone
io-cap-warn = Touchez encore deux fois « { io-install } »
io-cap-done = « { io-done } » – c'est fait
wiz-ios-auto = automatique (recommandé)
wiz-ios-manual = manuel
ios-scan-cam = Pas de « { io-scan } » dans le { io-cc } ? Ouvrez alors l’appareil photo, visez le code et touchez le lien jaune. Cela ne fonctionne que si Safari ou Chrome est votre navigateur par défaut.
ios-alt = Ça ne marche pas – l’iPhone affiche « { io-blocked } » (iPhone d’entreprise) ou un autre navigateur s’ouvre ? Connectez-le alors manuellement :
ios-alt-link = Connecter un iPhone / iPad manuellement
io-cap-scan = { io-cc } : touchez « { io-scan } »
io-cap-open = Ouvrez « { io-settings } »
io-cap-down = Faites défiler, touchez « { $item } »
io-cap-tap = Touchez « { $item } »
iom-open-label = Ouvrir Réglages
iom-open-title = Ajouter un compte CalDAV
iom-on-phone = Scannez le code avec l’iPhone : ce guide s’ouvre dans son navigateur, sans connexion, et vous copiez chaque valeur d’un appui. Le code vaut brièvement et pour un appareil.
iom-open-text = Sur l’iPhone, ouvrez { io-settings } et avancez jusqu’à « { io-caldav } » :
iom-open-back = Une fois la page de réglages ouverte, revenez ici et touchez « { iom-next } ».
iom-next = Suivant
iom-values-label = Saisir les valeurs
iom-values-title = Saisir les valeurs
iom-values-text = Copiez maintenant ces valeurs dans la page de réglages. Dans chaque champ, utilisez le bouton à droite pour copier la valeur.
iom-desc-hint = Si l’iPhone a déjà un compte décrit « PractiCal », changez la description, par exemple en « PractiCal 2 ».
iom-save-text = Après avoir validé vos saisies avec « { io-next } », vous voyez cette page ; validez-la avec « { io-save } » :
iom-more-label = Contacts
iom-more-title = Maintenant vos contacts
iom-more-text = Les contacts ont besoin de leur propre compte : dans { io-settings }, retournez à « { io-add-other } » et choisissez cette fois « { io-carddav } ». Saisissez les mêmes valeurs :
iom-groups-title = Agendas de vos groupes
iom-groups-text = Pour chaque groupe, un « { io-caldav } » de plus comme avant, avec ce nom d’utilisateur (le reste identique) :
iom-more-after = Ensuite, les apps Calendrier, Rappels et Contacts affichent votre contenu PractiCal.
iom-done = Pour déconnecter : supprimez les comptes sous { io-settings } › { io-apps } › { io-cal-app } › { io-cal-accounts } et déconnectez l’appareil ici sous « { devices-title } ».
ios-alt-short = En cas de problème, sinon
ios-alt-go = continuer manuellement
iom-values-text-ni = Sinon, un peu plus laborieux, vous pouvez recopier les réglages d’ici. Cliquez sur l’œil pour afficher le mot de passe, et veillez à ce que personne ne le voie.
io-password-show = Afficher le mot de passe
iom-finish-text = Terminé ! La configuration est faite – vous pouvez fermer cette page.
# Apple's own words, iOS 26 (applelocalization.com, support.apple.com; macros.html io_*)
io-allow-text = « { $host } » tente de télécharger un profil de configuration. Autorisez-vous cette action ?
io-ignore = Ignorer
io-allow = Autoriser
io-loaded = Profil téléchargé
io-loaded-text = Vérifiez le profil dans l’app Réglages si vous souhaitez l’installer.
io-close = Fermer
io-settings = Réglages
io-general = Général
io-vpn = VPN et gestion de l’appareil
io-cancel = Annuler
io-install-title = Profil
io-install = Installer
io-signed = Signé par
io-not-signed = Non signé
io-contains = Contenu
io-accounts = Comptes CalDAV et CardDAV
io-warning = Avertissement
io-unsigned = Profil non signé
io-installed = Profil installé
io-done = OK
io-lockdown = mode Isolement
io-sdp = Protection en cas de vol de l’appareil
io-blocked = Impossible d’installer le profil
io-cc = Centre de contrôle
io-scan = Scanner un code
io-apps = Apps
io-cal-app = Calendrier
io-cal-accounts = Comptes Calendrier
io-add-account = Ajouter un compte
io-add-other = Ajouter un autre compte…
io-mail = Compte Mail
io-caldav = Compte CalDAV
io-sub = Calendrier (abonnement)
io-carddav = Compte CardDAV
io-server = Serveur
io-user = Nom d’utilisateur
io-password = Mot de passe
io-desc = Description
io-next = Suivant
io-save = Enregistrer
io-reminders = Rappels
copy = Copier
trash-empty = Vide.
pref-language = Langue
pref-scheme = Thème de couleurs
scheme-auto = Système
scheme-light = Clair
scheme-dark = Sombre
pref-snaps = Points d'accroche de la réglette
pref-snaps-hint = La réglette d'un événement s'accroche à ces points. Cliquez sur un point pour le modifier ou le supprimer. Le ＋ entre deux points ajoute la valeur ronde intermédiaire.
pref-snaps-reset = Rétablir les valeurs par défaut
confirm-remove-member = Retirer { $name } du groupe ?
confirm-leave = Quitter le groupe « { $name } » ?
confirm-trash-collection = Mettre « { $name } » à la corbeille ?
confirm-purge-collection = Supprimer « { $name } » définitivement ? Cette action est irréversible.
flash-forbidden = Vous n'avez pas l'autorisation de faire cela.
flash-not-found = Introuvable.
flash-exists = Cela existe déjà.
flash-bad-data = Les données ne sont pas valides : { $detail }
flash-failed = Cela n'a pas fonctionné – les détails figurent dans le journal du serveur.
flash-busy = Le serveur est occupé pour le moment – veuillez réessayer dans un instant.
err-etag-required = La version sur laquelle repose cette modification manque – veuillez recharger et enregistrer à nouveau.
err-input = Valeur non valide dans le champ « { $field } ».
err-input-body = La requête n'a pas pu être lue.
err-content-type = Ce type de contenu n'est pas pris en charge.
err-too-large = Trop volumineux.
err-window-too-large = La période est trop longue.
err-too-many-changes = Trop de modifications à la fois.
err-colour-target = Cible de couleur inconnue.
err-task-calendar = Une tâche ne peut pas changer de calendrier.
err-too-long = Trop long.
err-push-disabled = Les notifications sont désactivées sur ce serveur.
err-push-https = Le point de terminaison doit être en https.
err-push-endpoint = Ce n'est pas une adresse de notification d'un navigateur.
err-push-keys = Les clés de l'abonnement aux notifications ne sont pas valides.
err-snap-point = Point d'accroche illisible : { $token }
err-color = La couleur doit être au format #rrggbb.
err-color-or-empty = La couleur doit être au format #rrggbb ou vide.
err-name-required = Indiquez un nom.
err-summary-required = Indiquez un titre.
err-end-before-start = La fin précède le début.
err-due-before-start = L'échéance précède le début.
err-changed-contact = Le contact a été modifié ailleurs – rechargez la page.
err-changed-event = L'événement a été modifié ailleurs – rechargez la page.
err-move-uid = Le calendrier cible contient déjà cet événement (même UID). Le déplacement a été annulé.
err-move-uid-contact = Le carnet d'adresses cible contient déjà ce contact (même UID). Le déplacement a été annulé.
err-move-owner-trash = Le propriétaire de ce calendrier a encore cet événement dans sa corbeille, et un partage ne peut pas l'en sortir. Le propriétaire peut le rétablir dans « Modifications » ; vous pourrez ensuite supprimer votre copie.
err-move-restore-failed = Le déplacement a échoué et l'élément n'a pas pu être remis en place : il se trouve maintenant dans la corbeille de son calendrier ou carnet d'adresses. Son propriétaire peut le rétablir dans « Modifications ».
err-contact-date = Date non valide : { $date }
err-purge-not-trashed = Seuls les éléments de la corbeille peuvent être supprimés définitivement.
err-occurrence-move = Une occurrence seule reste dans l’agenda de sa série.
err-changed-task = La tâche a été modifiée ailleurs – rechargez la page.
err-undo-nothing = L'annulation n'a rien changé.
err-attach-base64 = La pièce jointe n'est pas encodée en base64.
err-attach-too-large = Pièce jointe trop volumineuse : { $size } octets (limite { $file } par fichier, { $total } par enregistrement).
err-too-many-presets = Trop de rappels prédéfinis.
err-invalid-preset = Rappel prédéfini non valide.
err-rrule-empty = La règle de répétition est vide.
err-rrule-freq = La règle de répétition doit commencer par FREQ=.
err-rrule = Règle de répétition non valide : { $detail }
err-latlon = Latitude/longitude hors limites.
err-ics = Le fichier .ics n'est pas valide : { $detail }
err-no-calendar-objects = Le fichier ne contient aucun événement, tâche ni entrée de journal.
err-vcf = Le fichier .vcf n'est pas valide : { $detail }
err-no-vcards = Le fichier ne contient aucune vCard.
err-date-range = La date est hors des années 1 à 9999.
err-move-unsupported = Cet événement ne peut pas être déplacé ainsi – modifiez-le dans l'éditeur.
err-alarm-range = Le rappel est trop éloigné de l'événement (400 ans au plus).
err-import-too-large = Le fichier est trop volumineux : { $size } octets (limite { $limit }).
err-import-too-many = Le fichier contient trop d'entrées : { $count } (limite { $limit }).
err-subscribed-read-only = Un calendrier abonné est en lecture seule.
err-no-event-or-task = Cet objet ne contient ni événement ni tâche.
err-rule-mode = Mode de règle inconnu { $mode }.
err-rule-title = Titre non valide.
err-rule-colour = Couleur non valide.
err-rule-entries = Trop d'entrées dans la règle.
err-rule-files = Une règle ne peut pas intégrer de fichiers.
err-category-name = Nom de catégorie non valide.
err-rule-scope = Portée de règle inconnue.
err-group-empty-id = Ce nom de groupe ne donne aucun identifiant.
err-group-exists = Le groupe { $id } existe déjà.
err-group-individuals = Seules des personnes peuvent rejoindre un groupe.
err-group-confirm = Le nom saisi ne correspond pas.
err-group-gone = Le groupe n'existe plus.
flash-confirm-mismatch = Le nom saisi ne correspond pas.
flash-group-trashed = Groupe mis à la corbeille.
flash-saved = Enregistré.
filter-holidays = Jours fériés et vacances
filter-public = Jours fériés
filter-school = Vacances scolaires
filter-mine = Uniquement les miens
filter-categories = Catégories
pick-date = Choisir une date
today = Aujourd'hui
nav-prev = Précédent
nav-next = Suivant
cancel = Annuler
view-day = Jour
view-week = Semaine
view-month = Mois
view-year = Année
view-more = Plus
view-weekends = Week-ends libres
view-vacation = Planning des congés
view-countdown = Mur des comptes à rebours
view-numbers = L'année en chiffres
ed-dayline = Afficher/masquer la ligne du jour
ed-dayline-region = Ligne du jour
ed-title = Saisissez un titre
ed-title-label = Titre
ed-note-ph = Saisissez une note (facultatif)
ed-fmt-bar = Mise en forme de la note
ed-fmt-bold = Gras
ed-fmt-italic = Italique
ed-fmt-underline = Souligné
ed-fmt-strike = Barré
ed-fmt-heading = Titre de section
ed-fmt-normal = Texte normal
ed-fmt-h1 = Titre 1
ed-fmt-h2 = Titre 2
ed-fmt-h3 = Titre 3
ed-fmt-ul = Liste à puces
ed-fmt-ol = Liste numérotée
ed-fmt-link = Lien
ed-fmt-link-ph = Adresse, p. ex. https://…
ed-fmt-color = Couleur du texte
ed-fmt-mark = Surligner
ed-fmt-none = Sans couleur
ed-fmt-clear = Effacer la mise en forme
ed-location = Lieu
ed-calendar = Calendrier
ed-date = Date
ed-from = De
ed-to = À
ed-end-date = Fin (date)
ed-allday = Toute la journée
ed-reminder-0 = Au début
ed-repeat-never = Jamais
ed-repeat-daily = Tous les jours
ed-repeat-weekly = Toutes les semaines
ed-repeat-monthly = Tous les mois
ed-repeat-yearly = Tous les ans
ed-repeat-custom = Règle personnalisée …
ed-card-when = Quand
ed-card-where = Lieu
ed-card-alarm = Rappel
ed-card-repeat = Répétition
ed-card-cats = Catégories
ed-card-note = Notes
ed-add-card = Ajouter une carte
ed-unlock = Modifier
ed-close = Fermer
ed-cat-add = Ajouter une catégorie …
ed-title-new = Créer un événement
ed-title-new-task = Créer une tâche
ed-tpl-head = Reprendre d’un événement passé
ed-tpl-count = { $n }×
ed-tpl-last = dernier { $date }
ed-series-hint = Événement récurrent — les modifications s'appliquent à toute la série.
ed-card-status = Indicateurs
ed-status = Statut
ed-st-confirmed = confirmé
ed-st-tentative = provisoire
ed-st-cancelled = annulé
ed-transp = Afficher comme
ed-transp-opaque = occupé
ed-transp-transparent = disponible
ed-class = Visibilité
ed-class-public = public
ed-class-private = privé
ed-class-confidential = confidentiel
ed-priority = Priorité
ed-prio-high = haute
ed-prio-medium = moyenne
ed-prio-low = basse
ed-unset = non défini
ed-transp-default = par défaut : occupé
ed-class-default = par défaut : public
ed-vis-any = indifférent
ed-vis-hint = Les destinataires voient : { $what }
ed-prio-none = aucune
ed-view-opaque = affiché comme occupé
ed-view-transparent = affiché comme disponible
ed-view-prio = priorité { $n }
ed-card-links = Liens et pièces jointes
ed-link-url = Site web
ed-link-attach = Pièce jointe
ed-link-conf = Conférence
ed-link-label = Libellé
ed-embedded = intégré
ed-lk-paste = Collez un lien – son type est détecté
ed-lk-addbtn = Ajouter
ed-lk-search = Rechercher un événement ou une tâche …
ed-lk-drop = Déposez des fichiers ici ou cliquez
ed-lk-drop-sub = jusqu'à 2 Mo intégrés, au-delà sous forme de lien cloud
ed-lk-toobig = { $name } est trop volumineux (max. 2 Mo) – enregistrez-le comme lien cloud
ed-lk-total = intégré : { $n } sur 6 Mo
ed-lk-conf = Conférence
ed-lk-internal = Dans ce calendrier
ed-lk-internet = Sur Internet
ed-lk-join = Rejoindre
ed-lk-meeting = Réunion { $provider }
ed-lk-link = Lien
ed-lk-id = ID
ed-lk-pwd = mot de passe dans le lien
ed-lk-phone = Téléphone
ed-lk-jitsi = Créer une salle Jitsi
ed-lk-edit = Modifier
ed-lk-remove = Retirer
ed-lk-address = Adresse
ed-lk-notfound = introuvable
ed-lk-task = Tâche
ed-lk-event = Événement
ed-lk-done = terminée
ed-lk-download = Télécharger
ed-lk-nothing = Aucun résultat
ed-nt-to-people = → Personnes
ed-nt-to-links = → Liens
ed-nt-to-cats = → Catégories
ed-nt-call = appeler
ed-nt-mail = écrire
ed-nt-contact = Contact
ed-nt-cat = Catégorie
ed-ct-n = { $n }
ed-ct-rule = Règles
ed-ct-norule = aucune règle
ed-ct-lock = Verrou
ed-ct-default = Modèle
ed-ct-over = remplacé par { $n }
ed-ct-up = monter
ed-ct-down = descendre
ed-ct-newonly = s'applique aux nouveaux événements
ed-ct-changed = modifié
ed-ct-no = non
ed-ct-fields = Toute la journée|Calendrier|Couleur|Lieu|Rappel|Répétition|Statut|Afficher comme|Visibilité|Priorité|Liens|Titre
ed-ct-any = quelconque
ed-ct-rulemode = quelconque (hors règle), modèle (prérempli, modifiable) ou verrou (imposé)
ed-ct-rule-title = Règle pour la catégorie { $name }
ed-lk-save-first = Enregistrez d'abord, puis ouvrez
ed-color = Couleur
ed-color-cal = couleur du calendrier
ed-geo = Coordonnées
ed-geo-map = Choisir la position sur une carte
gm-title = Choisir une position
gm-none = Aucune adresse trouvée
gm-world = Carte du monde : faites glisser et zoomez jusqu'à la position, puis appliquez.
gm-error = Carte ou recherche indisponible.
ed-address = Adresse
gm-close = Fermer
gm-back = Retour
ed-unsaved = Vraiment annuler et abandonner les modifications ?
ed-loc-swap = Échanger adresse et coordonnées
ed-loc-add-coords = Coordonnées
ed-loc-add-addr = Adresse
ed-loc-rm-coords = Retirer les coordonnées
ed-loc-rm-addr = Retirer l'adresse
ed-err-coords = Aucune coordonnée trouvée pour cette adresse
ed-err-addr = Aucune adresse trouvée à cette position
ed-err-invalid = Coordonnées non valides (latitude, longitude)
ed-coords-hint = latitude, longitude
gm-determine = Trouver l'adresse
gm-apply = Appliquer
ed-card-people = Personnes
ed-add-alarm = Rappel
ed-exdates = Exceptions
ed-rdates = Dates supplémentaires
ed-every = tous les
ed-unit-daily = jours
ed-unit-weekly = semaines
ed-unit-monthly = mois
ed-unit-yearly = ans
ed-end = Fin
ed-end-never = jamais
ed-end-count = après un nombre
ed-end-until = à une date
ed-times = fois
ed-rr-freqs = Jamais|Quot.|Hebdo.|Mens.|Annuel
ed-rr-custom-short = Personnalisée
ed-rr-custom-hint = Cette règle contient des éléments que le calendrier ne peut pas afficher. Elle est conservée sous forme de texte.
ed-rr-each = chaque jour|chaque semaine|chaque mois|chaque année
ed-rr-in = en
ed-rr-ord = premier|deuxième|troisième|quatrième|dernier
ed-rr-interval = Intervalle
ed-rr-no-end = sans fin
ed-rr-count-q = Combien de fois au total ?
ed-rr-int-q = Tous les combien de { $u } ?
ed-rr-n = tous les n …
ed-rr-hint-pattern = Clic sur un jour = active ou désactive ce jour de la semaine ou du mois
ed-rr-hint-ex = Clic sur une occurrence = exception · sur un jour libre = date supplémentaire
ed-rr-lg-occ = Occurrence
ed-rr-lg-ex = Exception
ed-rr-lg-rd = Date supplémentaire
ed-rr-lg-start = Début
ed-rr-lg-end = Fin
ed-rr-pick = Choisissez la date de fin : cliquez sur le dernier jour de la série dans le calendrier.
ed-rr-mode = Clic dans le calendrier
ed-rr-mode-pattern = Motif
ed-rr-mode-ex = Exceptions
ed-before-start = avant le début
ed-before-end = avant la fin
ed-at-time = à une heure précise
ed-act-display = Affichage
ed-act-audio = Son
ed-act-email = E-mail
ed-role-organizer = Organisateur
ed-role-req = Participant
ed-role-opt = Facultatif
ed-role-chair = Président
ed-role-non = Pour information
ed-status-accepted = accepté
ed-status-declined = refusé
ed-status-tentative = provisoire
ed-status-needs = sans réponse
ed-status-delegated = délégué
ed-cu-group = Groupe
ed-cu-room = Salle
ed-cu-resource = Ressource
ed-pe-org-short = org.
ed-pe-opt-short = fac.
ed-pe-book = Ouvrir dans le carnet d'adresses
ed-pe-book-n = { $n } contacts similaires
ed-pe-pick = Quel contact ?
ed-pe-role = Rôle
ed-pe-reply = Réponse
ed-pe-rsvp = Réponse demandée
ed-pe-yes = oui
ed-pe-from = remplace { $n }
ed-pe-to = représenté par { $n }
ed-pe-known = dans le carnet d'adresses
ed-pe-unknown = absent du carnet d'adresses
ed-h-count = { $n } fois
ed-h-until = jusqu'au
ed-h-on = le
ed-h-every = tous les { $n }
ed-h-min = { $n } min
ed-h-before = avant
ed-h-hours = { $n } h
ed-h-days = { $n ->
    [one] { $n } jour
   *[other] { $n } jours
}
ed-h-repeat = répété { $n }×
ed-h-weeks = { $n ->
    [one] { $n } semaine
   *[other] { $n } semaines
}
ed-h-after = après le début
ed-h-after-end = après la fin
ed-h-at-start = au début
ed-h-at-end = à la fin
ed-h-repeat-every = tous les
ed-h-to = à
ed-after-start = après le début
ed-after-end = après la fin
ed-u-minutes = minutes
ed-u-hours = heures
ed-u-days = jours
ed-u-weeks = semaines
ed-u-months = mois
ed-al-when = Quand
ed-al-kind = Type
ed-al-text = Texte
ed-al-text-hint = sinon le titre de l'événement
ed-al-subject = Objet
ed-al-body = Message
ed-al-to = À
ed-al-to-hint = adresses e-mail, séparées par des virgules
ed-al-sound = Fichier son
ed-al-sound-hint = vide = son par défaut
ed-al-repeat = Répéter
ed-al-prox-arrive = à l'arrivée
ed-al-prox-depart = au départ
ed-al-prox-connect = voiture connectée
ed-al-prox-disconnect = voiture déconnectée
ed-al-preset = Préréglage
ed-al-preset-add = Enregistrer comme préréglage
ed-al-preset-rm = Retirer le préréglage
ed-al-preset-hint = Les préréglages s'appliquent à tous vos événements (sans le texte)
ed-al-preset-at = heure fixe – ne peut pas être un préréglage
ed-al-presets = Préréglages
ed-al-settings = Réglages
ed-al-event = Événement
ed-al-missing = heure manquante
ed-al-to-missing = destinataire manquant
ct-rail = Accès rapide
ct-list = Liste
ct-table = Tableau
ct-columns = Colonnes :
ct-show = Afficher :
col-phone = Téléphone
col-email = E-mail
col-category = Catégorie
col-addressbook = Carnet d'adresses
col-birthday = Anniversaire
col-address = Adresse
col-note = Note
col-org = Entreprise
col-open = Ouvrir
ct-none = Aucun contact pour l'instant. Créez un carnet d'adresses ou importez un fichier .vcf dans les réglages.
ct-new-row = Nouveau contact …
ct-given = Prénom
ct-family = Nom
ct-only-me = moi uniquement
tasks-open = en cours
push-title = Notifications du navigateur
push-hint = Les rappels d'événements (VALARM) arrivent comme notifications Push sur cet appareil — même onglet fermé.
push-enable = Activer sur cet appareil
push-disable = Désactiver sur cet appareil
push-unavailable = Push n'est pas configuré sur ce serveur (pas de clé VAPID).
push-devices = Appareils enregistrés
ct-display-name = Nom affiché
ct-new-title = Créer un contact
ct-name-hint = Le nom affiché suit le prénom et le nom jusqu'à ce que vous le modifiiez vous-même
ct-nickname = Surnom
ct-prefix = Titre / préfixe
ct-additional = Autres prénoms
ct-suffix = Suffixe
ct-more-names = Plus de champs de nom
ct-org = Organisation
ct-dept = Service
ct-title = Fonction
ct-pobox = Boîte postale
ct-ext = Complément d’adresse (bâtiment, c/o)
ct-street = Rue et numéro
ct-code = Code postal
ct-city = Ville
ct-country = Pays
ct-bday = Anniversaire
ct-anniv = Date anniversaire
ct-date-label = Libellé, p. ex. fête
ct-year-optional = année facultative
# the contact date fields (day · month · year, in this order) and the mark between them
ct-ph-d = JJ
ct-ph-m = MM
ct-ph-y = AAAA
ct-date-sep = /
ct-card-name = Nom
ct-card-tel = Téléphone
ct-card-email = E-mail
ct-card-adr = Adresses
ct-card-web = En ligne
ct-card-im = Messageries
ct-card-work = Travail
ct-card-dates = Dates
ct-card-rel = Relations
ct-card-cats = Catégories
ct-card-note = Note
ct-add-tel = Téléphone
ct-add-email = E-mail
ct-add-adr = Adresse
ct-add-url = Site web / profil
ct-add-im = Messagerie
ct-add-date = Autre date
ct-add-rel = Relation
ct-add-card = Ajouter une carte
ct-remove-card = Retirer la carte (supprime ses données)
ct-remove-card-confirm = Retirer cette carte ? Ses données seront supprimées.
ct-cat-add = Ajouter une catégorie …
ct-value = Valeur
ct-pref = préféré
ct-remove = retirer
ct-unlock = Modifier
ct-read-only = Partagé avec vous en lecture seule · affichage uniquement
ct-back = Retour au nouveau contact
ct-vcf = Télécharger la vCard
ct-days-today = aujourd'hui !
ct-days-in = { $n ->
    [one] dans { $n } jour
   *[other] dans { $n } jours
}
ct-turns = aura { $n } ans
act-call = Appeler
act-sms = SMS
act-wa = WhatsApp
act-copy = Copier
act-copied = copié
act-mail = Écrire un e-mail
act-open = Ouvrir dans le navigateur
act-chat = Ouvrir la discussion
act-goto = Aller au contact
act-goto-missing = Aucun contact portant ce nom dans le carnet d'adresses.
act-osm = OpenStreetMap
act-gmaps = Google Maps
kind-cell = Mobile
kind-home = Domicile
kind-work = Travail
kind-fax = Fax
kind-other = Autre
url-website = Site web
url-mastodon = Mastodon
url-linkedin = LinkedIn
url-instagram = Instagram
url-other = Autre
rel-spouse = Conjoint(e)
rel-child = Enfant
rel-parent = Parent
rel-sibling = Frère/sœur
rel-friend = Ami(e)
rel-colleague = Collègue
rel-contact = Autre

## Task editor (shares its cards with the event editor, see templates/editor.html)
ed-card-general = Général
ed-card-progress = Avancement
ed-start = Début
ed-due = Échéance
ed-percent = Avancement
ed-completed-at = Terminée le
ed-tst-open = À faire
ed-tst-doing = En cours
ed-tst-done = Terminée
ed-tst-cancelled = Annulée
ed-view-pct = { $n } % effectué
ed-view-done = terminée le { $at }
cat-scope-events = Événements
cat-scope-tasks = Tâches

## Task views
tk-back = Afficher les terminées
tk-back-hint = Jusqu'où remonter pour afficher les tâches terminées
tk-back-day = Aujourd'hui
tk-back-week = Cette semaine
tk-back-month = Ce mois-ci
tk-back-quarter = Ce trimestre
tk-back-year = Cette année
tk-back-all = Sans limite
tk-v-groups = Groupes
tk-v-table = Tableau
tk-v-board = Tableau kanban
tk-v-timeline = Chronologie
tk-v-deck = Cartes
tk-v-history = Historique
tk-columns = Colonnes
tk-col-created = Créée
set-views = Vues
set-views-rules = { $n ->
    [one] { $n } règle
   *[other] { $n } règles
}
set-views-year = Vue annuelle
set-views-vacation = Planning des congés
set-views-countdown = Mur des comptes à rebours
set-views-hint = Choisissez les événements que ces vues mettent en avant. Une règle est une catégorie, des calendriers ou les deux.
set-views-year-hint = Les événements qui correspondent à une règle colorent leurs jours dans la vue annuelle, avec une icône si vous le souhaitez.
set-views-vacation-hint = Les événements qui correspondent à une règle comptent comme congés. Seuls les jours ouvrés hors jours fériés sont comptés.
set-views-countdown-hint = Les événements qui correspondent à une règle apparaissent avec leur icône sur le mur des comptes à rebours, à côté des anniversaires et des jours fériés.
privacy-views = Partager règles et congés
privacy-views-hint = Dans Vues, vous choisissez si les personnes qui voient vos calendriers peuvent reprendre vos règles et voir vos jours de congé.
err-views-rule = Une règle a besoin d’une catégorie ou d’au moins un calendrier.
err-views-too-many = Trop de règles dans une vue.
v-shared-vacations = Congés des autres
v-shared-vacations-hint = Compté d’après les événements que vous voyez et les jours fériés de la région de chaque personne.
set-days = { $n ->
    [one] { $n } jour
   *[other] { $n } jours
}
set-snaps = { $n ->
    [one] { $n } point d'accroche
   *[other] { $n } points d'accroche
}
set-data = Données
set-push-here = Dans ce navigateur
set-export-ics = Exporter (.ics)
set-export-vcf = Exporter (.vcf)
set-import = Importer …
set-new-calendar = Nouveau calendrier
set-new-addressbook = Nouveau carnet d'adresses
set-comp-event = Événements
set-comp-todo = Tâches
set-comp-journal = Journal
set-rule = Règle
cat-count-task = { $n ->
    [one] { $n } tâche
   *[other] { $n } tâches
}
set-region = Région
set-regions-public = Jours fériés
set-regions-school = Vacances scolaires
set-region-add = Ajouter une région
set-regions-none = Aucune
set-regions-n = { $n } régions
set-regions-public-hint = La première région est la vôtre : les jours de congé et les ponts se comptent d’après elle. Les jours fériés qui ne valent pas dans toutes les régions portent le code de leurs régions, par ex. « Buß- und Bettag (SN) ».
set-regions-school-hint = Les vacances qui ne valent pas dans toutes les régions portent le code de leurs régions, par ex. « Winterferien (BY) ».
set-tz-default = Par défaut ({ $tz })
set-colors = Couleurs
set-colors-hint = Chaque élément doté d’une couleur figure ici. Le sélecteur propose exactement ces couleurs, chacune nommée d’après sa source ; ＋ en ajoute une nouvelle. La couleur d’une catégorie est modifiée dans sa règle.
set-sources = Jours fériés : { $public } · Vacances scolaires : { $school }
set-src-none = aucune source
set-pick-search = Rechercher

## server-rendered views (render.rs, more.rs, calendar.rs)
v-after = après
v-all-day = toute la journée
v-at-start = au début
v-attachment = Pièce jointe
v-before = avant
v-birthdays-in-the-address-books = { $n ->
    [one] anniversaire dans les carnets d'adresses
   *[other] anniversaires dans les carnets d'adresses
}
v-bridge-days = Ponts
v-busiest-weeks = Semaines les plus chargées
v-busy-weekend-days = { $n ->
    [one] jour de week-end occupé
   *[other] jours de week-end occupés
}
v-cancelled = Annulé
v-coming-up = À venir
v-confidential = Confidentiel
v-copy-address = Copier l'adresse
v-copy-coordinates = Copier les coordonnées
v-counting-rule = Règle de décompte :
v-daily = Tous les jours
v-day-off = jour de congé
v-days = { $n ->
    [one] jour
   *[other] jours
}
v-days-in-a-row = jours d'affilée
v-density = Densité
v-shown-free = Affiché comme disponible
v-entitlement-and-rule-in-the-settings = Jours de congé et règles dans Réglages › Vues.
v-evenings-booked-from-6-pm = { $n ->
    [one] soirée prise (à partir de 18 h)
   *[other] soirées prises (à partir de 18 h)
}
v-n-events = { $n ->
    [one] { $n } événement
   *[other] { $n } événements
}
v-events-per-calendar = Événements par calendrier
v-events-this-year = { $n ->
    [one] événement cette année
   *[other] événements cette année
}
v-extended-by-a-holiday = { $n ->
    [one] prolongé par un jour férié
   *[other] prolongés par un jour férié
}
v-free = libre
v-free-weekends = { $n ->
    [one] week-end libre
   *[other] week-ends libres
}
v-high-priority = Priorité haute
v-holidays = Jours fériés
v-just-passed = Tout juste passé
v-last = derniers
v-load-per-week = Charge par semaine
v-long-weekend = week-end prolongé
v-low-priority = Priorité basse
v-medium-priority = Priorité moyenne
v-monthly = Tous les mois
v-more = de plus
v-new-year = Nouvel an
v-no-bridge-days-this-year = Aucun pont cette année.
v-no-events = Aucun événement
v-new-event = Nouvel événement
v-no-events-on-this-day = Aucun événement ce jour-là.
v-not-congratulated-yet = pas encore félicité ?
v-over = terminé
v-planned = { $n ->
    [one] prévu
   *[other] prévus
}
v-print-ctrl-p = Imprimer : Ctrl+P
v-private = Privé
v-public-holiday = Jour férié
v-recurring = Récurrent
v-remaining-of = { $n ->
    [one] restant sur
   *[other] restants sur
}
v-school-holidays = Vacances scolaires
v-tentative = Provisoire
v-today = Aujourd'hui
v-top-right-on-mondays = en haut à droite le lundi
v-trips = { $n ->
    [one] voyage
   *[other] voyages
}
v-up-to-30-days = jusqu'à 30 jours
v-vacation = Congés
v-vacation-days-planned = { $n ->
    [one] jour de congé prévu
   *[other] jours de congé prévus
}
v-was = était
v-week-abbr = Sem.
v-weekend = Week-end
v-weekends = Week-ends
v-weekly = Toutes les semaines
v-year-planner = Planning annuel
v-yearly = Tous les ans
mon-1 = janvier
mon-2 = février
mon-3 = mars
mon-4 = avril
mon-5 = mai
mon-6 = juin
mon-7 = juillet
mon-8 = août
mon-9 = septembre
mon-10 = octobre
mon-11 = novembre
mon-12 = décembre
dow-1 = lun
dow-2 = mar
dow-3 = mer
dow-4 = jeu
dow-5 = ven
dow-6 = sam
dow-7 = dim
dowl-1 = lundi
dowl-2 = mardi
dowl-3 = mercredi
dowl-4 = jeudi
dowl-5 = vendredi
dowl-6 = samedi
dowl-7 = dimanche
date-long = { $dow } { $day } { $month }
date-dm = { $d }/{ $m }
date-fmt = %d/%m/%Y
date-day-title = { $day } { $month } { $year }
date-week = Semaine { $week } { $year }
date-week-short = S{ $week }
v-rr-every-days = Tous les { $n } jours
v-rr-every-weeks = Toutes les { $n } semaines
v-rr-every-months = Tous les { $n } mois
v-rr-every-years = Tous les { $n } ans
v-rr-on-days = le { $days }
v-rr-ordinal = { $n ->
    [1] 1er
   *[other] { $n }e
}
v-rr-on-nth = le { $which } { $day }
v-rr-on-monthday = le { $d }
v-rr-on-date = le { $d } { $month }
v-rr-in-month = en { $month }
v-rr-count = { $n ->
   *[other] { $n } fois
}
v-rr-until = jusqu'au { $date }
v-n-days = { $n ->
    [one] { $n } jour
   *[other] { $n } jours
}
v-n-hours = { $n ->
    [one] { $n } heure
   *[other] { $n } heures
}
v-n-minutes = { $n ->
    [one] { $n } minute
   *[other] { $n } minutes
}

## app.js (shipped as JSON by layout.html; placeholders are %name, not Fluent variables)
js-yes = Oui
js-no = Non
js-discard-ask = Vraiment annuler et abandonner les modifications ?
js-close = Fermer
js-nocal-ro = Tous tes calendriers sont en lecture seule : aucun nouvel événement ne peut y être créé. Crée ton propre calendrier dans les réglages.
js-nocal-none = Tu n’as encore aucun calendrier pour les événements. Crées-en un dans les réglages.
js-nocal-go = Créer un calendrier
js-copied = Copié.
js-copy-failed = Impossible de copier. Le mot de passe est affiché pour le recopier à la main.
js-ok = OK
js-io-pw-failed = Le mot de passe n’a pas pu être créé. Réessayez ou scannez à nouveau le code.
js-req-offline = Pas de connexion au serveur.
js-req-offline-bar = Hors ligne – les modifications ne peuvent pas être enregistrées pour l’instant.
js-req-auth = La session a expiré.
js-req-forbidden = Vous n’avez pas l’autorisation de faire cela.
js-req-notfound = Introuvable – peut-être supprimé ailleurs.
js-req-conflict = Modifié ailleurs entre-temps.
js-req-invalid = La saisie n’a pas été acceptée.
js-req-busy = Le serveur est occupé – réessayez dans un instant.
js-req-server = Le serveur a signalé une erreur – réessayez plus tard.
js-req-conflict-ask = Ceci a été modifié ailleurs entre-temps. Enregistrer votre version par-dessus ou charger l’autre ? (Échap : continuer la modification)
js-req-mine = Enregistrer ma version
js-req-theirs = Charger l’autre (abandonner mes modifications)
js-req-vis-shortened = Ensuite, vous ne verrez plus ceci qu’en abrégé (le partage ne montre pas ce niveau en entier). Enregistrer quand même ?
js-req-vis-gone = Ensuite, vous ne verrez plus ceci du tout (le partage ne montre pas ce niveau). Enregistrer quand même ?
js-req-vis-save = Enregistrer quand même
js-req-vis-back = Revenir à la modification
js-req-alarms = Vos rappels ne sont pas enregistrés dans ce calendrier partagé : il ne garde que ceux de son propriétaire. Enregistrer quand même ?
js-req-series-lost = { $n ->
    [one] Avec la nouvelle répétition, %n événement modifié seul disparaît. Enregistrer quand même ?
   *[other] Avec la nouvelle répétition, %n événements modifiés seuls disparaissent. Enregistrer quand même ?
}
js-req-restored = Vos modifications non enregistrées d’avant la connexion sont de retour – vérifiez-les et enregistrez-les.
js-req-copy = La copie dans le presse-papiers n’a pas fonctionné.
js-week = Semaine %w %y
js-week-short = S%w
js-cal-move-ask = Déplacer « %t » du %a au %b ?
js-cal-move-series = « %t » est un événement récurrent. Le déplacer du %a au %b ?
js-cal-move-one = Seulement cet événement
js-cal-move-all = Toute la série
js-cal-move-yes = Déplacer
js-cal-move-no = Annuler
js-ed-suggNone = Aucune suggestion
js-ed-saved = enregistré
js-ed-err = Erreur
js-ed-del = Supprimer cet événement ?
js-ed-del-one = Supprimer cet événement ? Les autres événements de la série restent.
js-ed-series-edit = « %t » est un événement récurrent. Que voulez-vous modifier ?
js-ed-series-del = « %t » est un événement récurrent. Que voulez-vous supprimer ?
js-ed-series-ask = Événement récurrent — pour modifier ou supprimer, vous choisissez : cet événement seul, celui-ci et les suivants, ou toute la série.
js-ed-occ-hint = Une occurrence d’une série — les modifications ne concernent que cet événement.
js-ed-scope-following = Celui-ci et les suivants
js-ed-following-hint = Cet événement et les suivants — la série est scindée ici ; les événements précédents restent tels quels.
js-ed-del-following = Supprimer cet événement et les suivants ? Les événements précédents de la série restent.
js-ed-delRule = Supprimer cette règle ? Les événements conservent leurs valeurs.
js-ed-series = Événement récurrent : toute la série est modifiée.
js-ed-newEv = Nouvel événement
js-ed-newTask = Nouvelle tâche
js-ed-editEv = Modifier l'événement
js-ed-conflict = Modifié ailleurs — rechargez.
js-ed-copied = Copié
js-ed-delTask = Supprimer cette tâche ?
js-search-jump = Aller à
js-search-ev = Événements
js-search-ct = Contacts
js-search-tk = Tâches
js-search-none = Aucun résultat
js-ct-del = Supprimer ce contact ?
js-ct-err = Erreur
js-ct-phone = Téléphone
js-ct-email = E-mail
js-ct-create = Créer le contact
js-ct-save = Enregistrer
js-ct-reset = Réinitialiser
js-ct-cancel = Annuler
js-ct-delete = Supprimer
js-ctsort-given = Prénom
js-ctsort-family = Nom
js-ctsort-bday = Anniversaire
js-ctsort-email = E-mail
js-ctsort-none = Non renseigné
js-sort-due = Échéance
js-sort-done = Terminée le
js-sort-prio = Priorité
js-sort-pct = Avancement
js-sort-title = Titre
js-sort-cal = Calendrier
js-sort-created = Création
js-set-err = Erreur
js-set-active = Actif sur cet appareil.
js-set-denied = Les notifications ont été refusées dans le navigateur.
js-set-unsupported = Ce navigateur ne prend pas en charge les notifications Push.
js-set-imported = { $n ->
    [one] %n objet importé.
   *[other] %n objets importés.
}
js-set-refused = { $n ->
    [one] %n élément ignoré : le partage ne l'accepte pas.
   *[other] %n éléments ignorés : le partage ne les accepte pas.
}
js-set-alarms-dropped = { $n ->
    [one] Les rappels de %n entrée n'ont pas été repris : dans un calendrier partagé, seuls ceux de son propriétaire s'appliquent.
   *[other] Les rappels de %n entrées n'ont pas été repris : dans un calendrier partagé, seuls ceux de son propriétaire s'appliquent.
}
js-set-skipped = { $n ->
    [one] %n entrée ignorée : le serveur ne peut pas la lire.
   *[other] %n entrées ignorées : le serveur ne peut pas les lire.
}
js-tk-open = À faire
js-tk-doing = En cours
js-tk-done = Terminée
js-tk-cancelled = Annulée
js-tk-nodate = Sans date
js-tk-overdue = En retard
js-tk-today = Aujourd'hui
js-tk-week = Cette semaine
js-tk-later = Plus tard
js-tk-del = Supprimer cette tâche ?
js-tk-err = Erreur
js-tk-sort = Trier
js-tk-askDone = Marquer « %t » comme terminée ?
js-tk-yes = Oui
js-tk-no = Non
js-tk-asc = Croissant
js-tk-desc = Décroissant
js-tk-done_at = terminée
js-tk-due = échéance
js-tk-wasdue = échéance passée
js-tk-empty = Rien ici.
js-tk-prio = Priorité
js-tk-pct = % effectué
js-tk-count = sur
js-tk-keys = J/K parcourir · Espace termine · E modifie
js-tk-hist = plus foncé = plus de tâches terminées
js-tk-histNone = Rien n'a été terminé ce jour-là.
js-tk-nodateBox = Sans date
js-tk-loading = chargement …
js-tk-start = Début
js-tk-cats = Catégories
js-tk-edit = Modifier
js-pick-country = Pays
js-pick-tz = Fuseau horaire
js-pick-whole = Tout le pays
js-pick-all = Tout %name
js-pick-default = Par défaut (%tz)
js-pick-none = Aucun résultat
js-region-remove = Retirer
js-region-first = En faire votre région
js-region-own = La vôtre
js-regions-none = Aucune
js-regions-n = %n régions
js-snp-min = %n min
js-snp-h = %n h
js-snp-d = { $n ->
    [one] %n jour
   *[other] %n jours
}
js-snp-w = { $n ->
    [one] %n semaine
   *[other] %n semaines
}
js-snp-u-min = min
js-snp-u-h = h
js-snp-u-d = jours
js-snp-u-w = semaines
js-snp-start = avant le début
js-snp-end = avant la fin
js-snp-begin = Début
js-snp-finish = Fin
js-snp-change = Modifier
js-snp-remove = Supprimer
js-snp-close = Fermer
js-snp-add = Ajouter %what
js-snp-amount = Nombre
js-snp-bad = Saisissez un nombre supérieur à 0
js-snp-max = 366 jours au maximum
js-snp-dup = Ce point d'accroche existe déjà
js-snp-last = Un point avant le début doit rester
js-snaps-n = { $n ->
    [one] %n point d'accroche
   *[other] %n points d'accroche
}
js-imp-file = Fichier « %file »
js-imp-ev = { $n ->
    [one] %n événement
   *[other] %n événements
}
js-imp-td = { $n ->
    [one] %n tâche
   *[other] %n tâches
}
js-imp-jr = { $n ->
    [one] %n entrée de journal
   *[other] %n entrées de journal
}
js-imp-taken = repris du fichier : %what
js-imp-f-name = nom
js-imp-f-desc = description
js-imp-f-color = couleur
js-imp-f-tz = fuseau horaire
js-imp-empty = Le fichier ne contient ni événements, ni tâches, ni entrées de journal.
js-imp-other = Choisir un autre fichier …
js-imp-in-file = Contenu dans le fichier
js-imp-busy = Import en cours …
js-imp-done = { $count ->
    [one] « %title » créé · %count entrée importée
   *[other] « %title » créé · %count entrées importées
}
js-imp-ct = { $n ->
    [one] %n contact
   *[other] %n contacts
}
js-imp-gr = { $n ->
    [one] %n groupe
   *[other] %n groupes
}
js-imp-ab-empty = Le fichier ne contient aucun contact.
js-vw-rules = { $n ->
    [one] %n règle
   *[other] %n règles
}
js-vw-days-n = { $n ->
    [one] %n jour de congé
   *[other] %n jours de congé
}
js-vw-cal-gone = Calendrier disparu
js-vw-cat = Catégorie %c
js-vw-cats = Catégories %c
js-vw-q = « %c »
js-vw-cats-none = aucune catégorie choisie
js-vw-categories = Catégories
js-vw-cat-any-short = Toutes
js-vw-cat-new = Autre catégorie …
js-vw-cat-any = toute catégorie
js-vw-cals-all = Tous vos propres calendriers
js-vw-cals-theirs = tous les calendriers partagés
js-vw-cals-pick = Sélection
js-vw-cals-none = aucun calendrier choisi
js-vw-name = Libellé
js-vw-optional = facultatif
js-vw-calendars = Calendriers
js-vw-color = Couleur
js-vw-color-mine = Votre couleur
js-vw-icon = Icône
js-vw-icon-none = Sans icône
js-vw-icon-mine = Votre icône
js-vw-invalid = Choisissez une catégorie ou au moins un calendrier, sinon rien n’est enregistré.
js-vw-done = Terminé
js-vw-days = Jours de congé par an
js-vw-own = Vos règles
js-vw-new = Nouvelle règle
js-vw-up = Monter
js-vw-none = Aucune règle pour l’instant.
js-vw-add = Ajouter une règle
js-vw-first-wins = Si un événement correspond à plusieurs règles, la plus haute s’applique, puis celles reprises.
js-vw-share = Partage
js-vw-share-rules = Les personnes qui voient vos calendriers peuvent reprendre ces règles
js-vw-share-vac = Les personnes qui voient vos calendriers voient vos jours de congé et vos règles
js-vw-share-hint = Les règles partagées ne s’appliquent qu’à vos calendriers que la personne voit déjà. Elle peut changer couleurs et icônes pour elle-même.
js-vw-share-hint-vac = La personne voit vos jours de congé et les congés de ceux de vos calendriers qu’elle voit déjà.
js-vw-from-others = Partagé par d’autres
js-vw-others-none = Personne ne partage de règles pour cela avec vous.
js-vw-others-nobody = Personne ne partage de calendrier avec vous.
js-vw-others-hint = Les règles reprises ne s’appliquent qu’aux calendriers de cette personne que vous voyez. Votre choix de couleur et d’icône n’appartient qu’à vous.
js-vw-others-hint-vac = Leurs congés apparaissent sur leur propre ligne dans le planning des congés, comptés d’après les événements que vous voyez.
js-vw-adopt = Reprendre « %what »
js-vw-del-ask = Supprimer la règle « %what » ?
js-vw-ico-luggage = Valise
js-vw-ico-palm = Palmier
js-vw-ico-plane = Avion
js-vw-ico-party = Fête
js-vw-ico-cake = Gâteau
js-vw-ico-star = Étoile
js-vw-ico-heart = Cœur
js-vw-ico-gift = Cadeau
js-vw-ico-house = Maison
js-vw-ico-car = Voiture
js-vw-ico-briefcase = Porte-documents
js-vw-ico-grad = École
js-vw-ico-sun = Soleil
js-vw-ico-sofa = Canapé
js-vw-ico-flag = Drapeau
js-vw-ico-users = Personnes
js-vw-ico-dumbbell = Sport
js-vw-ico-music = Musique
js-vw-ico-stethoscope = Médecin
js-vw-ico-pin = Lieu
js-vw-ico-globe = Monde
js-color-k-calendar = Agenda
js-color-k-addressbook = Carnet d’adresses
js-color-k-event = Événement
js-color-k-task = Tâche
js-color-k-category = Catégorie
js-color-k-category-task = Catégorie de tâches
js-color-k-holiday = Jours fériés
js-color-k-school = Vacances scolaires
js-color-src = %kind « %name »
js-color-more = { $n ->
    [one] + %n autre
   *[other] + %n autres
}
js-color-count = { $n ->
    [one] %n entrée
   *[other] %n entrées
}
js-color-changed = Recolorés : %n.
js-color-recolor-event = Événements existants de la catégorie « %cat » avec l’ancienne couleur : %n. Leur donner la nouvelle couleur ?
js-color-recolor-task = Tâches existantes de la catégorie « %cat » avec l’ancienne couleur : %n. Leur donner la nouvelle couleur ?
js-color-recolor-yes = Recolorer
js-color-recolor-no = Seulement la règle
js-color-recolored = Recolorés : %n.
js-color-std = Par défaut
js-color-own = Couleur propre
js-color-ro = abonnement, lecture seule
js-color-in-rule = Définie dans la règle
js-color-current = Couleur actuelle
js-color-add = Nouvelle couleur …
js-color-inherit-cal = Comme l’agenda – %cal
js-color-inherited = Héritée : %src
js-color-del = Supprimer la couleur propre
js-color-del-to = Supprimer la couleur propre – ensuite : %src
js-color-edit = Modifier la couleur
js-color-parents = couleur de la catégorie ou de l’agenda
js-color-del-q-event = { $n ->
    [one] Supprimer la couleur propre de « %name » ?
   *[other] Supprimer la couleur propre de %n événements « %name » ?
}
js-color-del-q-task = { $n ->
    [one] Supprimer la couleur propre de « %name » ?
   *[other] Supprimer la couleur propre de %n tâches « %name » ?
}
js-color-del-then = Ensuite s’applique : %src.
js-color-del-seen = Toutes les autres personnes qui utilisent cet agenda voient aussi ce changement.
js-color-del-yes = Supprimer
js-color-pv-allday = Toute la journée
js-color-on-light = sur clair %r : 1
js-color-on-dark = sur sombre %r : 1
js-color-new = Nouvelle couleur
js-color-for = pour %what
js-color-tab-fan = Nuancier
js-color-tab-field = Champ et curseurs
js-color-close = Fermer
js-color-apply = Appliquer
js-color-dist = Écart avec les couleurs utilisées
js-color-same = Presque identique à %src.
js-color-take = Prendre celle-ci
js-color-near = difficile à distinguer
js-color-similar = proche
js-color-prev = Carte précédente
js-color-next = Carte suivante
js-color-fan-tone = %fam · teinte %n sur 5
js-color-fan-near = Teinte la plus proche : %fam %n
js-color-text = Couleur en texte
js-color-dice = Couleur aléatoire et lisible
js-color-sugg = Suggestions
js-color-bad = Pas une couleur – p. ex. #2f6fed, tomato ou rgb(20 120 200)
js-color-m-simple = Simple
js-color-m-rgb = RVB
js-color-m-oklch = OKLCH
js-color-hue = Teinte
js-color-sat = Saturation
js-color-light = Luminosité
js-color-chroma = Chroma
js-color-red = Rouge
js-color-green = Vert
js-color-blue = Bleu
js-color-fam-red = Rouge
js-color-fam-coral = Corail
js-color-fam-orange = Orange
js-color-fam-mustard = Moutarde
js-color-fam-lime = Citron vert
js-color-fam-green = Vert
js-color-fam-teal = Pétrole
js-color-fam-sky = Ciel
js-color-fam-blue = Bleu
js-color-fam-indigo = Indigo
js-color-fam-violet = Violet
js-color-fam-berry = Baie
js-color-fam-earth = Terre
js-color-fam-slate = Ardoise
js-color-g-calendar = Agendas
js-color-g-addressbook = Carnets d’adresses
js-color-g-holiday = Jours fériés et vacances
js-color-g-category = Catégories · événements
js-color-g-category-task = Catégories · tâches
js-color-g-event = Événements avec leur propre couleur
js-color-g-task = Tâches avec leur propre couleur
js-color-g-offer = { $n ->
    [one] Dans le sélecteur · %n couleur
   *[other] Dans le sélecteur · %n couleurs
}
js-cfo-block-event = Calendrier et événements
js-cfo-block-task = Tâches
js-cfo-btn = Optimiser les couleurs
js-cfo-title = Optimiser les couleurs
js-cfo-sub-event = Calendriers, événements, leurs catégories, jours fériés et vacances – tout ce que la vue calendrier montre ensemble
js-cfo-sub-task = Tâches et leurs catégories – les couleurs des calendriers restent telles quelles
js-cfo-scope = Portée
js-cfo-rec = recommandé
js-cfo-l0 = Prudent
js-cfo-l0-text = Seules les entrées au titre identique et les événements d'une même catégorie reçoivent une couleur commune – la plus utilisée parmi eux. Rien n'est séparé.
js-cfo-l1 = Ranger
js-cfo-l1-text = Les titres de même racine (« Congé », « Congés ») et les abréviations (« AS » pour « Astreinte ») vont aussi ensemble. Les couleurs presque identiques de choses différentes sont séparées.
js-cfo-l2 = Ordonner
js-cfo-l2-text = La catégorie, le calendrier et les jours fériés donnent la couleur de leur famille, plus la majorité. Ce qui se distingue à peine est séparé.
js-cfo-l3 = Équilibré
js-cfo-l3-text = Comme « Ordonner », mais ce qui se ressemble seulement est aussi séparé. Moins de couleurs, toutes faciles à distinguer.
js-cfo-l4 = Approfondi
js-cfo-l4-text = Les séries de titres comme « Projet : … » forment aussi une famille, sauf si deux catégories s'y opposent. Séparation généreuse.
js-cfo-l5 = Nouvelle palette
js-cfo-l5-text = Tout ce que fait « Approfondi », et chaque famille reçoit une nouvelle couleur tirée de palettes professionnelles (Apple, Google Agenda), aussi éloignées que possible. Seuls les calendriers, les jours fériés et les vacances gardent la leur. Change le plus.
js-cfo-m-colors = Couleurs %a → %b
js-cfo-m-similar = Trop proches %a → %b
js-cfo-m-changes = Modifications : %n
js-cfo-manual = Modifié par vous : %n
js-cfo-discard = tout annuler
js-cfo-h-now = Éléments aujourd'hui
js-cfo-h-act = Action
js-cfo-h-after = Couleur après
js-cfo-help = À gauche, faites glisser un élément par sa poignée ⠿ vers le haut ou le bas : sur une autre action = l'y harmoniser, sur un séparateur entre deux actions = sa propre action « Séparer ». ⊘ exclut un élément. Touchez une couleur à droite pour la choisir vous-même. La case du milieu omet toute une action.
js-cfo-empty = Rien à améliorer à ce niveau.
js-cfo-empty-hint = Déplacez le curseur vers la droite pour plus de suggestions.
js-cfo-t-unify = Harmoniser
js-cfo-t-separate = Séparer
js-cfo-t-repaint = Nouvelle couleur
js-cfo-tag-split = séparé par vous
js-cfo-tag-moved = modifié par vous
js-cfo-tag-pin = votre couleur
js-cfo-man-moved = déplacé
js-cfo-man-split = séparé
js-cfo-on = ✓ Modifications : %n
js-cfo-none = ✓ rien à changer
js-cfo-off = omise – toucher
js-cfo-off-t = Omettre cette action
js-cfo-on-t = Refaire cette action
js-cfo-why-pin = choisie par vous
js-cfo-why-split = séparé par vous
js-cfo-why-std = couleur par défaut (%kind)
js-cfo-why-cal = couleur du calendrier « %name »
js-cfo-why-cat = couleur de la catégorie « %name »
js-cfo-why-most = couleur la plus utilisée (%n×)
js-cfo-why-pal = couleur de palette, loin des autres
js-cfo-why-same = nouvelle couleur : l'ancienne est la même que pour « %other »
js-cfo-why-near = nouvelle couleur : l'ancienne se distingue à peine de « %other » (%d)
js-cfo-why-none = tout est exclu
js-cfo-excl-state = exclu, reste tel quel
js-cfo-ro = abonné, lecture seule
js-cfo-stay = a déjà la couleur
js-cfo-grip = Faire glisser vers le haut ou le bas
js-cfo-unmove = Revenir à sa place
js-cfo-excl = Ne pas modifier cet élément
js-cfo-incl = inclure
js-cfo-incl-t = Inclure à nouveau
js-cfo-entries = Entrées : %n
js-cfo-new = nouveau
js-cfo-edit = modifier
js-cfo-unpin = Rétablir la suggestion
js-cfo-pick = Choisir une autre couleur
js-cfo-drop-join = Relâcher : harmoniser ici
js-cfo-drop-split = Relâcher : sa propre action « Séparer »
js-cfo-n-moved = À cause de votre couleur pour « %a », « %b » reçoit une nouvelle couleur.
js-cfo-n-same = Votre couleur pour « %a » est la même que pour « %b ».
js-cfo-n-near = Votre couleur pour « %a » se distingue à peine de « %b » (écart %d).
js-cfo-n-both = Vous avez choisi les deux couleurs vous-même.
js-cfo-n-cal = Les couleurs des calendriers ne cèdent pas – choisissez une autre couleur.
js-cfo-n-hol = Les couleurs des jours fériés et des vacances restent – choisissez une autre couleur.
js-cfo-n-fixed = Cette couleur reste telle quelle.
js-cfo-n-full = Il n'y a plus de place pour s'écarter.
js-cfo-n-excl = (exclu)
js-cfo-n-light = Votre couleur pour « %a » se voit mal sur fond clair.
js-cfo-n-dark = Votre couleur pour « %a » se voit mal sur fond sombre.
js-cfo-n-cats = Les catégories %list partageront une couleur.
# a quoted text in this language's marks (search hits, reminder text, colour notes)
js-quoted = « %t »
js-cfo-n-cal-event = La couleur du calendrier « %a » change aussi sur la page des tâches.
js-cfo-n-cal-task = La couleur du calendrier « %a » change aussi dans la vue calendrier.
js-cfo-ask-level = Modifié à la main : %n (couleurs choisies, éléments déplacés ou exclus). Avec la portée « %level », tout est recalculé et ces modifications sont perdues.
js-cfo-ask-yes = Annuler et changer
js-cfo-ask-discard = Annuler toutes les modifications faites à la main ?
js-cfo-discard-yes = Annuler
js-cfo-apply = Appliquer
js-cfo-failed = Non modifiés : %n.

# top-bar search: help, history, all results
search-help = Aide à la recherche
search-help-words = Plusieurs termes affinent la recherche.
search-or = ou
search-help-scope = Chercher seulement des événements, contacts ou tâches :
search-help-cat = Chercher par catégorie (événements de toutes les années) :
search-help-cat-space = avec espaces :
search-help-cat-ex = Travail
search-help-cat-ex2 = Équipe Est
search-scope-ev = événement
search-scope-ct = contact
search-scope-tk = tâche
search-help-date = Une date comme « 15/3 », « mars 2027 » ou « 2027 » y mène.
search-help-all = L’aperçu ne montre que les meilleurs résultats ; Entrée dans le champ les montre tous. La période peut y passer de ±2 ans à toutes les années.
search-help-hist = Les recherches vont dans l’historique (Paramètres → Recherche) ; Tab reprend la suggestion grise dans le champ.
search-key-focus = champ de recherche
search-key-move = choisir
search-key-open = ouvrir / tout
search-key-tab = aller à la suggestion
search-key-esc = fermer
set-search = Recherche
set-search-off = Ne pas conserver
set-search-forever = Illimité
set-search-year = 1 an
set-search-hist = Historique de recherche
set-search-keep = Conserver
set-search-hint = Une recherche entre dans l’historique dès que vous ouvrez un résultat, affichez tous les résultats ou en modifiez plusieurs. Un clic dessus, ou Tab, la reprend dans le champ de recherche. Les entrées plus anciennes s’effacent après la durée choisie.
set-search-entries = Entrées
set-search-clear = Effacer l’historique
set-search-empty = Aucune recherche conservée.
set-search-rm = Retirer
set-search-uses = cherché { $n }×
set-search-clear-ask = Effacer tout l’historique de recherche ?
js-search-all = Détails / Tous les résultats
js-search-of = %n sur %total
js-search-hist = Historique
js-search-histRm = Retirer de l’historique
js-search-dlg = Tous les résultats
js-search-tabAll = Tous
js-search-close = Fermer
js-search-keys = ↑ ↓ choisir · Entrée ouvrir · Échap fermer
js-search-span = Période
js-search-span2 = ±2 ans
js-search-spanAll = Toutes les années
js-cat-search = Afficher dans la recherche
js-cat-rename = Renommer
js-cat-rule-new = Créer une règle
js-cat-rule-edit = Modifier la règle
js-cat-delete = Supprimer
js-cat-q-event = événement: category:%cat
js-cat-q-task = tâche: category:%cat
js-cat-rename-q = Nouveau nom pour « %cat » :
js-cat-cancel = Annuler
js-cat-new = Créer
js-cat-new-q = Nom de la nouvelle catégorie :
js-cat-merge = « %to » existe déjà. Fusionner « %cat » et « %to » en une seule catégorie ?
js-cat-existing = existante
js-cat-create = créer « %name »
js-cat-merge-yes = Fusionner
js-cat-delete-q-event = { $n ->
    [one] Supprimer la catégorie « %cat » et la retirer de %n événement ?
   *[other] Supprimer la catégorie « %cat » et la retirer de %n événements ?
}
js-cat-delete-q-task = { $n ->
    [one] Supprimer la catégorie « %cat » et la retirer de %n tâche ?
   *[other] Supprimer la catégorie « %cat » et la retirer de %n tâches ?
}
js-cat-delete-q-empty = Supprimer la catégorie « %cat » et sa règle ?
js-cat-done-event = { $n ->
    [one] %n événement modifié. Annulable dans l'historique.
   *[other] %n événements modifiés. Annulable dans l'historique.
}
js-cat-done-task = { $n ->
    [one] %n tâche modifiée. Annulable dans l'historique.
   *[other] %n tâches modifiées. Annulable dans l'historique.
}
js-cat-skipped = { $n ->
    [one] %n entrée d'un calendrier partagé ou en lecture seule reste inchangée.
   *[other] %n entrées de calendriers partagés ou en lecture seule restent inchangées.
}
js-cat-failed = { $n ->
    [one] %n entrée n'a pas pu être modifiée.
   *[other] %n entrées n'ont pas pu être modifiées.
}
js-cp-own = calendrier personnel
js-cp-group = groupe %by
js-cp-write = partagé par %by · %by voit la modification
js-cp-read = lecture seule · reste inchangé
js-cp-cals = Calendriers
js-cp-affects = Des règles ou vues de %names utilisent cette catégorie et ne s'y appliqueront plus.
js-cp-affects-more = { $n ->
    [one] Les règles ou vues d'une autre personne peuvent être concernées.
   *[other] Les règles ou vues de %n autres personnes peuvent être concernées.
}
js-cp-noundo = Les modifications dans les calendriers de %names ne peuvent pas être annulées depuis votre historique.
js-cp-views = Règles des vues
js-cp-view-year = Vue annuelle : %rule
js-cp-view-countdown = Mur des comptes à rebours : %rule
js-cp-view-vacation = Planning des congés : %rule
js-cp-view-drop = la règle est supprimée
js-cp-view-keep = seule « %cat » est retirée, la règle reste pour : %others
js-cp-views-follow = Ces règles de vue suivent : %rules.
js-cp-view-stay = la règle reste inchangée
js-cp-views-noundo = La modification des règles des vues est irréversible.
js-cat-gone = Catégorie supprimée.
js-cat-renamed = Catégorie renommée.
js-cat-rename-where = Renommer « %cat » – dans quels calendriers ?
js-cat-delete-where = Retirer « %cat » – de quels calendriers ?
js-cat-rename-to = Nouveau nom
js-cat-rest = { $n ->
    [one] %n entrée garde l'ancien nom.
   *[other] %n entrées gardent l'ancien nom.
}
js-cat-sec-own = Personnelles
js-cat-sec-write = Partagées (écriture)
js-cat-sec-read = Lecture seule
js-cat-conflict = Deux graphies avec des règles différentes – enregistrez la règle pour n'en garder qu'une.
js-cat-others = Autre règle :
js-cat-adopt-q = Reprendre la règle de %who pour « %cat » ?
js-cat-adopt-yes = Reprendre
js-cat-adopt-mine = Votre règle
js-cat-adopt-theirs = Règle de %who
js-cat-adopt-none = aucune
js-cat-adopted = Règle de %who reprise.
js-undo = Annuler
js-rx-lock = verrou
js-rx-default = modèle
js-rx-title = Titre
js-rx-allday = Toute la journée
js-rx-color = Couleur
js-rx-where = Lieu
js-rx-alarm = Rappel
js-rx-min = { $n ->
    [one] %n minute avant
   *[other] %n minutes avant
}
js-rx-repeat = Répétition
js-rx-status = Statut
js-rx-transp = Afficher comme
js-rx-class = Visibilité
js-rx-priority = Priorité
js-rx-link = Lien
js-ct-shared-lock = le verrou ne s'applique pas ici : calendrier partagé
js-ct-lock-own = Les verrous s'appliquent dans vos propres calendriers et ceux de vos groupes. Dans les calendriers partagés, ils ne font que préremplir les nouvelles entrées.
js-vw-cat-unused = Plus aucun événement ne porte cette catégorie.
js-search-only = Seulement %what
js-search-series = %n événements
js-search-why = Trouvé dans
js-search-f-title = Titre
js-search-f-location = Lieu
js-search-f-cats = Catégorie
js-search-f-person = Personne
js-search-f-email = E-mail
js-search-f-link = Lien
js-search-f-note = Note
js-search-f-related = Lié
js-search-f-status = Statut
js-search-f-geo = Coordonnées
js-search-f-coll = Collection
js-search-f-name = Nom
js-search-f-org = Organisation
js-search-f-job = Fonction
js-search-f-affix = Complément du nom
js-search-f-im = Messagerie
js-search-f-address = Adresse
js-search-f-web = Site web
js-search-f-rel = Relation
js-search-f-phone = Téléphone
js-search-f-bday = Anniversaire
js-search-f-anniv = Anniversaire de mariage
js-search-f-date = Date
js-search-f-due = Échéance
js-search-f-start = Début
js-search-f-done = Terminé le
js-search-k-word = mot entier
js-search-k-prefix = début de mot
js-search-k-joined = écrit attaché
js-search-k-chain = débuts de mots
js-search-k-inside = dans un mot
js-search-k-gaps = lettres omises
js-search-k-typo = proche de « %m »
js-search-k-phone = chiffres
js-search-k-date = date

# first start (js/onboarding/*.js): the overview and the hints that lead to each setting
js-onb-start-title = Premiers pas
js-onb-go-settings = Avant de pouvoir utiliser PractiCal, il manque encore quelques réglages.
js-onb-go-settings-b = Cliquez à tout moment sur cette roue dentée pour accéder aux paramètres du programme.
js-onb-back = Retour à tous les paramètres.
js-onb-back-b = Rien n'est ouvert ici. Le point suivant est au niveau supérieur.
js-onb-tz-title = Fuseau horaire
js-onb-tz-row = Définir votre fuseau horaire local.
js-onb-tz-row-b = Les heures des événements de l’agenda sont ainsi ajustées à votre heure locale.
js-onb-tz-act = Proposé : %tz
js-onb-tz-act-b = Trouvez votre fuseau dans la liste, ou confirmez la proposition. Tout événement sans fuseau propre sera ensuite compté dedans.
js-onb-regions-title = Jours fériés
js-onb-regions-row = Ajuster la région des jours fériés affichés.
js-onb-regions-none = N’afficher aucun jour férié
js-onb-tz-keep = Garder la proposition
js-onb-regions-row-b = Choisissez votre région pour que l’agenda affiche les jours fériés. Sans région, ils n’apparaissent pas.
js-onb-regions-add = Élargir les jours fériés affichés dans l’agenda.
js-onb-regions-add-b = Vous pouvez en ajouter plusieurs, si vous voulez voir les jours fériés de plusieurs régions.
js-onb-school-title = Vacances scolaires
js-onb-school-row = Ajuster la région des vacances scolaires affichées.
js-onb-school-row-b = Choisissez la région dont vous voulez voir les vacances — elle peut différer de celle des jours fériés. Sans région, aucune période de vacances n’est affichée.
js-onb-school-none = N’afficher aucune vacance scolaire
js-onb-done-title = Configuration terminée
js-onb-done-body = Tous les réglages de base sont faits. Vous retrouverez chacun d’eux là où je vous l’ai montré.
js-onb-done-go = C’est parti
js-onb-school-add = Élargir les vacances affichées dans l’agenda.
js-onb-school-add-b = Ici aussi, plusieurs sont possibles, si vous voulez voir les vacances de plusieurs régions.
js-onb-either = { $n ->
    [one] Un chemin est entouré.
   *[other] Les %n chemins sont entourés — prenez celui qui vous convient.
}
js-onb-calendar-title = Agenda
js-onb-calendar-row = Créer ou importer agendas et carnets d’adresses.
js-onb-calendar-row-b = Aucun n’existe encore — et sans agenda, il n’y a nulle part où créer un événement.
js-onb-calendar-ways = Trois chemins vers un agenda.
js-onb-calendar-ways-b = Créer si vous partez de zéro. Importer si vous abandonnez votre ancienne application d’agenda — les événements déménagent une fois. Synchroniser si vous voulez continuer à l’utiliser en parallèle — les deux côtés restent alors ensemble.
js-onb-addressbook-title = Carnet d'adresses
js-onb-addressbook-row = Créer ou importer agendas et carnets d’adresses.
js-onb-addressbook-row-b = Il manque encore un carnet d’adresses pour les contacts — sans lui, il n’y a nulle part où créer un contact.
js-onb-addressbook-ways = Trois chemins vers un carnet d’adresses.
js-onb-addressbook-ways-b = Créer si vous partez de zéro. Importer si vous abandonnez votre ancienne application de contacts — les contacts déménagent une fois. Synchroniser si vous voulez continuer à l’utiliser en parallèle.
js-onb-name = Donnez-lui un nom.
js-onb-name-b = Le nom apparaîtra dans la liste et sur chaque appareil. Couleur et composants sont préremplis.
js-onb-make = Tous les champs sont préremplis avec des valeurs par défaut.
js-onb-make-b = Vous pouvez tout changer, ou simplement créer et ajuster plus tard.
js-onb-import = Choisissez le fichier et importez-le.
js-onb-import-b = La collection est créée à partir du fichier ; vous pourrez la renommer ensuite.

## change history (/history): values and labels (domain::history_text), placeholders %name
hx-unit-min = min
hx-unit-h = h
hx-unit-d = jours
hx-unit-w = semaines
hx-al-before = %n avant
hx-al-after = %n après
hx-al-at-start = au début
hx-al-end = par rapport à la fin
hx-alarm = Rappel
hx-rr-daily = tous les jours
hx-rr-weekly = chaque semaine
hx-rr-monthly = chaque mois
hx-rr-yearly = chaque année
hx-rr-daily-n = tous les %n jours
hx-rr-weekly-n = toutes les %n semaines
hx-rr-monthly-n = tous les %n mois
hx-rr-yearly-n = tous les %n ans
hx-rr-until = jusqu’au %date
hx-prio-high = haute
hx-prio-mid = moyenne
hx-prio-low = basse
hx-v-tentative = provisoire
hx-v-confirmed = confirmé
hx-v-cancelled = annulé
hx-v-needs-action = à faire
hx-v-in-process = en cours
hx-v-completed = terminé
hx-v-public = public
hx-v-private = privé
hx-v-confidential = confidentiel
hx-v-opaque = occupé
hx-v-transparent = libre
hx-file = Fichier
hx-a-coll = Calendrier / carnet
hx-a-override = Occurrence du %date
hx-a-summary = Titre
hx-a-dtstart = Début
hx-a-dtend = Fin
hx-a-duration = Durée
hx-a-due = Échéance
hx-a-completed = Terminé le
hx-a-percent-complete = Avancement
hx-a-location = Lieu
hx-a-geo = Coordonnées
hx-a-description = Note
hx-a-valarm = Rappel
hx-a-rrule = Répétition
hx-a-exdate = Exceptions
hx-a-rdate = Dates en plus
hx-a-categories = Catégories
hx-a-color = Couleur
hx-a-attendee = Participants
hx-a-organizer = Organisateur
hx-a-status = Statut
hx-a-class = Visibilité
hx-a-transp = Occupé
hx-a-priority = Priorité
hx-a-url = Lien
hx-a-attach = Pièce jointe
hx-a-conference = Conférence
hx-a-related-to = Lié à
hx-a-fn = Nom
hx-a-n = Nom (parties)
hx-a-nickname = Surnom
hx-a-tel = Téléphone
hx-a-email = E-mail
hx-a-adr = Adresse
hx-a-bday = Anniversaire
hx-a-anniversary = Anniversaire de mariage
hx-a-org = Entreprise
hx-a-title = Fonction
hx-a-role = Rôle
hx-a-note = Note
hx-a-photo = Photo
hx-a-impp = Messagerie
hx-a-related = Relation
hx-a-acknowledged = Rappel acquitté
hx-a-dtstamp = Horodatage
hx-a-last-modified = Modifié le
hx-a-sequence = Révision
hx-a-created = Créé
hx-a-rev = Révision

hx-al-to = à %who
hx-al-repeat = répété %n×, toutes les %every
hx-prio-none = aucune
hx-v-action-display = Affichage
hx-v-action-audio = Son
hx-v-action-email = E-mail
hx-v-action-procedure = Procédure
hx-v-prox-arrive = à l’arrivée
hx-v-prox-depart = au départ
hx-v-prox-connect = à la connexion
hx-v-prox-disconnect = à la déconnexion
hx-v-accepted = accepté
hx-v-declined = refusé
hx-v-delegated = délégué
hx-v-chair = présidence
hx-v-req-participant = requis
hx-v-opt-participant = facultatif
hx-v-non-participant = pour information
hx-v-individual = personne
hx-v-group = groupe
hx-v-resource = ressource
hx-v-room = salle
hx-v-unknown = inconnu
hx-v-parent = parent
hx-v-child = enfant
hx-v-sibling = frère
hx-t-home = domicile
hx-t-work = travail
hx-t-cell = mobile
hx-t-fax = fax
hx-t-pager = bipeur
hx-t-text = SMS
hx-t-video = vidéo
hx-t-main = principal
hx-t-iphone = iPhone
hx-t-other = autre
hx-t-pref = préféré
hx-t-spouse = conjoint
hx-t-child = enfant
hx-t-parent = parent
hx-t-sibling = frère ou sœur
hx-t-friend = ami
hx-t-colleague = collègue
hx-a-x-alt-desc = Note (formatée, Outlook)
hx-a-styled-description = Note (formatée)
hx-a-image = Image
hx-a-contact = Contact
hx-a-resources = Ressources
hx-a-comment = Commentaire
hx-a-x-abdate = Autre date
hx-a-x-abrelatednames = Relation
hx-a-x-socialprofile = Profil
hx-a-gender = Genre
hx-a-kind = Type
hx-a-member = Membre
hx-a-source = Source
hx-a-lang = Langue
hx-a-tz = Fuseau horaire
hx-a-url-work = Lien
hx-a-deathdate = Date de décès
hx-a-logo = Logo
hx-a-label = Étiquette d’adresse
hx-a-prodid = Application
hx-a-version = Version du format
hx-a-x-microsoft-cdo-busystatus = Occupé (Outlook)
hx-a-x-apple-travel-advisory-behavior = Temps de trajet (Apple)
hx-a-x-apple-structured-location = Lieu avec coordonnées (Apple)
hx-a-vlocation = Lieu (bloc)
hx-a-participant = Participant (bloc)
hx-a-vresource = Ressource (bloc)

## change history page (history.js, shipped with its data)
hxj-title = Modifications
hxj-count = { $n ->
    [one] %n modification
   *[other] %n modifications
}
hxj-zoom = Période
hxj-days = %n jours
hxj-q = Filtrer : titre, valeurs, personne, appareil, n°
hxj-filter = Filtre
hxj-view = Vue
hxj-v-map = Plan des lignes
hxj-v-list = Liste détaillée
hxj-today = Aujourd’hui
hxj-yesterday = Hier
hxj-now = maintenant
hxj-k-event = événement
hxj-k-task = tâche
hxj-k-contact = contact
hxj-kp-event = événements
hxj-kp-task = tâches
hxj-kp-contact = contacts
hxj-bulk-colors = Couleurs appliquées (« %name »)
hxj-bulk-colors-rm = Couleur propre supprimée (« %name »)
hxj-bulk-cat-rename = Catégorie « %name » renommée en « %to »
hxj-bulk-cat-delete = Catégorie « %name » supprimée
hxj-bulk-import = Import
hxj-bulk-import-name = Import « %name »
hxj-src-ui = Cette appli
hxj-src-dav = Appareil (synchro)
hxj-src-import = Import
hxj-src-undo = Annulation
hxj-act-create = créé
hxj-act-update = modifié
hxj-act-move = déplacé
hxj-act-delete = supprimé
hxj-act-restore = restauré
hxj-act-take = repris
hxj-s-undo = %who a annulé %ref
hxj-s-bulk = %who a %act %n %kinds
hxj-s-event = %who a %act l’événement %title
hxj-s-task = %who a %act la tâche %title
hxj-s-contact = %who a %act le contact %title
hxj-s-take-event = Événement %title créé, repris par %who
hxj-s-take-task = Tâche %title créée, reprise par %who
hxj-s-take-contact = Contact %title créé, repris par %who
hxj-undone-short = annulé
hxj-quoted = « %t »
hxj-more = { $n ->
    [one] et %n autre
   *[other] et %n autres
}
hxj-empty = (vide)
hxj-coll-gone = (supprimé)
hxj-attr-occurrence = Occurrence d’une série
hxj-st-reverts = annule %ref
hxj-st-undone = annulé par %ref
hxj-st-inactive = inactif · élément supprimé par %ref
hxj-dot-undone = annulé
hxj-dot-inactive = inactif
hxj-why-undone = Déjà annulé (%ref).
hxj-why-inactive = Inactif : l’élément a été supprimé par %ref.
hxj-why-gone = L’élément n’existe plus (%ref) – annulez d’abord la suppression.
hxj-why-exists = L’élément existe déjà à nouveau.
hxj-why-same = L’élément est déjà dans son état d’avant.
hxj-why-coll = Le calendrier ou le carnet est supprimé.
hxj-why-access = Pas de droit d’écriture sur ce calendrier ou carnet.
hxj-undo = Annuler
hxj-undo-warn = Annuler – avec un avertissement
hxj-undo-anyway = Annuler quand même
hxj-cancel = Annuler
hxj-err = Cela n’a pas fonctionné.
hxj-ask = Annuler %ref ?
hxj-done = %ref annulé → nouvelle modification %id.
hxj-w-later = { $n ->
    [one] « %title » sera supprimé. La modification ultérieure (%refs) devient inactive.
   *[other] « %title » sera supprimé. Les %n modifications ultérieures (%refs) deviennent inactives.
}
hxj-w-conflict = « %label » a été modifié depuis%by. L’annulation remplace « %cur » par « %old ».
hxj-w-skip = Ignoré : « %title » – %why
hxj-f-kinds = Type
hxj-f-srcs = Source
hxj-f-who = Personne
hxj-f-acts = Action
hxj-f-colls = Calendrier / carnet
hxj-f-attrs = Attribut modifié
hxj-f-period = Période
hxj-f-status = Statut
hxj-p-all = { $n ->
    [one] Tout (%n jour)
   *[other] Tout (%n jours)
}
hxj-p-today = Aujourd’hui
hxj-p-yesterday = Hier
hxj-p-7 = 7 derniers jours
hxj-p-30 = 30 derniers jours
hxj-p-custom = Période …
hxj-fs-all = Toutes
hxj-fs-active = Actives
hxj-fs-undone = Annulées
hxj-st-only-active = actives seulement
hxj-st-only-undone = annulées/inactives seulement
hxj-only-el = Seulement « %title »
hxj-only-el-tip = N’afficher que cet élément
hxj-with-tech = avec techniques
hxj-show-tech = Afficher les modifications techniques
hxj-reset = Réinitialiser les filtres
hxj-lg-hollow = annulé / inactif
hxj-lg-arc = L’annulation renvoie en arrière
hxj-empty-window = Aucune modification sur cette période.
hxj-before-window = { $n ->
    [one] %n modification correspondante est antérieure –
   *[other] %n modifications correspondantes sont antérieures –
}
hxj-retention = { $n ->
    [one] L’historique remonte à %n jour (jusqu’au %date). Les plus anciennes sont supprimées chaque jour.
   *[other] L’historique remonte à %n jours (jusqu’au %date). Les plus anciennes sont supprimées chaque jour.
}
hxj-close = Fermer
hxj-tech = technique
hxj-col-before = Avant
hxj-col-after = Après
hxj-col-now = Actuel
hxj-col-el = Élément
hxj-present = présent
hxj-new = nouveau
hxj-note-create = Créé avec :
hxj-note-delete = A été supprimé :
hxj-note-restore = A été restauré :
hxj-note-take = A été repris :
hxj-same-as-after = = Après
hxj-pv-no = Impossible à annuler
hxj-pv-plain = La modification est retirée.
hxj-pv-note = L’annulation est elle-même une modification, annulable à son tour.
hxj-see = voir %ref
hxj-pick = Choisissez une modification à gauche.
hxj-back = Liste
hxj-hist-of = Historique de « %title »
hxj-ruler = Frise
hxj-none = Rien trouvé.
hxj-born = Créé le %date
hxj-born-k = Créé
hxj-older = Charger les modifications plus anciennes

# first start (domain::onboarding): the language gate and the way back to the hints
onb-lang-title = Langue
onb-lang-ask = PractiCal parle la langue de votre navigateur. Est-ce correct ?
onb-lang-go = Continuer
onb-lang-later = Plus tard : Paramètres › Général › Langue
onb-reopen = Premiers pas
onb-reopen-hint = Affiche de nouveau les conseils d'installation. Ce que vous avez déjà confirmé reste confirmé.
err-onboarding-step = Étape d'installation inconnue.
err-lang = Cette langue n'existe pas.

# --- remote import and sync (domain::remote)
calendar-sync = Synchroniser un agenda …
addressbook-sync = Synchroniser un carnet d’adresses …
set-remote-import = Importer depuis Nextcloud
set-remote-sync = Synchroniser avec Nextcloud
rm-server = Adresse du serveur
rm-connect = Se connecter …
rm-connect-hint = La connexion se fait chez Nextcloud même, dans une nouvelle fenêtre. PractiCal ne voit jamais votre mot de passe et ne reçoit qu’un mot de passe d’application, révocable à tout moment dans Nextcloud.
js-rm-waiting = En attente de votre confirmation dans l’autre fenêtre …
rm-waiting = En attente de votre confirmation dans l’autre fenêtre …
rm-scope-hint = Nextcloud donne aussi accès à vos fichiers à un mot de passe d’application. Vous pouvez le désactiver pour ce mot de passe sous « Sécurité » dans Nextcloud.
rm-pick = Que voulez-vous reprendre ?
rm-pick-hint = Plusieurs à la fois, c’est possible. Seuls vos propres agendas et carnets d’adresses sont proposés : Nextcloud ne transmet pas un agenda partagé en entier — les événements privés manquent, les confidentiels se réduisent à « Occupé ».
rm-owner-hint = S’applique à toutes les collections choisies. Si elles appartiennent à un groupe, tous ses membres les voient et les modifient — avec une synchronisation, leurs modifications arrivent aussi sur votre serveur.
js-rm-nothing = Il n’y a rien à reprendre ici.
js-rm-readonly-src = lecture seule (Nextcloud n’autorise pas l’écriture)
rm-import-go = Importer une fois
rm-link-go = Mettre en place la synchronisation
rm-direction = Sens
rm-both = Les deux sens
rm-pull = Lecture seule
js-rm-both-hint = Les modifications circulent dans les deux sens. Si les deux côtés modifient le même événement, Nextcloud gagne — votre version reste dans l’historique et peut y être récupérée.
rm-both-hint = Les modifications circulent dans les deux sens. Si les deux côtés modifient le même événement, Nextcloud gagne — votre version reste dans l’historique et peut y être récupérée.
js-rm-pull-hint = Nextcloud est seulement lu. Rien n’y est modifié.
rm-every = Synchroniser toutes les
rm-minutes = minutes
rm-every-hint = Vos propres modifications partent aussitôt. Cet intervalle sert à interroger Nextcloud.
rm-links = Synchronisation
rm-never = pas encore exécutée
rm-now = Synchroniser maintenant
rm-remove = Arrêter la synchronisation
js-rm-remove-hint = La collection et ses entrées restent dans PractiCal. Seule la connexion est coupée et le mot de passe d’application supprimé chez Nextcloud.
rm-remove-hint = La collection et ses entrées restent dans PractiCal. Seule la connexion est coupée et le mot de passe d’application supprimé chez Nextcloud.
rm-ran = Dernière synchronisation
rm-by = Configurée par
err-remote-kind = Type de collection inconnu.
err-remote-href = Le serveur a renvoyé vers une adresse extérieure.
err-remote-discover = Aucun accès aux agendas n’a été trouvé sur ce serveur.
err-remote-login = La connexion à Nextcloud a échoué.
err-remote-auth = Le mot de passe d’application n’est plus valable. Reconnectez-vous.
err-remote-status = Nextcloud a répondu { $status }.
err-remote-net = Nextcloud était injoignable ({ $what }).
err-remote-busy = Nextcloud demande une pause de { $seconds } secondes.
err-remote-gone = Cette collection n’existe plus sur le serveur.
err-remote-no-key = Une synchronisation durable exige une clé que le serveur n’a pas. Un import unique reste possible.
err-remote-too-many = Pas plus de synchronisations possibles.
err-remote-wait = Vient de s’exécuter — patientez un instant.
err-remote-both-maker = Seule la personne qui a configuré cette synchronisation peut la laisser écrire sur l’autre serveur.
err-remote-read-only = L’autre serveur permet seulement de lire cette collection.
err-remote-not-offered = Cette collection n’est plus proposée.
hxj-src-sync = Synchronisation
err-remote-skipped = Certaines entrées n’ont pu être synchronisées. La prochaine ronde réessaiera.
err-remote-cut = La réponse de Nextcloud était incomplète. La prochaine ronde réessaiera.
err-remote-big = La réponse de Nextcloud était trop grande (limite { $limit } octets).
err-remote-already-linked = Cet agenda est déjà synchronisé.
err-remote-unreachable = Nextcloud était injoignable.
js-onb-remote = Saisissez l’adresse, puis connectez-vous.
js-onb-remote-b = L’adresse de votre Nextcloud, p. ex. nextcloud.example.com. La connexion se fait ensuite chez Nextcloud même, dans une nouvelle fenêtre ; PractiCal ne voit jamais votre mot de passe.
js-onb-remote-sync = Saisissez l’adresse, puis connectez-vous.
js-onb-remote-sync-b = Comme l’import, sauf que la liaison reste : les modifications circulent ensuite dans les deux sens. Vous pouvez aussi choisir « lecture seule ».
js-onb-remote-pick-cal = Connecté. Choisissez les agendas et lancez l’import.
js-onb-remote-pick-cal-b = Tous vos agendas sont déjà cochés. Décochez ce qui ne doit pas être importé, puis cliquez sur « Importer une fois ».
js-onb-remote-pick-ab = Connecté. Choisissez les carnets d’adresses et lancez l’import.
js-onb-remote-pick-ab-b = Tous vos carnets d’adresses sont déjà cochés. Décochez ce qui ne doit pas être importé, puis cliquez sur « Importer une fois ».
js-onb-remote-sync-pick-cal = Connecté. Choisissez les agendas et mettez en place la synchronisation.
js-onb-remote-sync-pick-cal-b = Tous vos agendas sont déjà cochés. Décochez ce qui ne doit pas être synchronisé, vérifiez le sens et la fréquence, puis cliquez sur « Mettre en place la synchronisation ».
js-onb-remote-sync-pick-ab = Connecté. Choisissez les carnets d’adresses et mettez en place la synchronisation.
js-onb-remote-sync-pick-ab-b = Tous vos carnets d’adresses sont déjà cochés. Décochez ce qui ne doit pas être synchronisé, vérifiez le sens et la fréquence, puis cliquez sur « Mettre en place la synchronisation ».
src-nextcloud = Depuis Nextcloud …
set-sync-calendar = Synchroniser un agenda
set-sync-addressbook = Synchroniser un carnet d’adresses
sync-hint = L’agenda reste relié à l’autre application : les modifications circulent dans les deux sens. Choisissez la source.
imp-choose-vcf = Depuis un fichier .vcf …
js-onb-from = D’où doivent venir les entrées ?
js-onb-from-b = D’un fichier que vous avez exporté, ou directement de Nextcloud. Dans les deux cas, une seule fois, et rien n’est retenu ensuite.
js-onb-sync = Avec quoi synchroniser ?
js-onb-sync-b = La liaison reste : ce que vous changez ici apparaît là-bas, et inversement.
rm-server-ph = nextcloud.example.com
rm-doing = Reprise en cours …
js-rm-doing-title = Reprise en cours …
js-rm-entry-count = { $n ->
    [one] 1 entrée
   *[other] { $n } entrées
  }
js-rm-need-server = Veuillez saisir l’adresse de votre Nextcloud.
err-remote-no-server = Une adresse de serveur est nécessaire.
err-remote-bad-server = Ce n’est pas une adresse de serveur. On attend par exemple nextcloud.example.com.
err-remote-bad-direction = Cette direction n’existe pas.
err-remote-https = L’adresse doit être joignable en https:// — sinon le mot de passe et vos événements circuleraient en clair.
err-remote-private = Cette adresse n’est pas sur l’internet ouvert. Par sécurité le serveur n’atteint que des adresses publiques ; un serveur interne doit être autorisé par l’exploitant.
js-rm-need-pick = Veuillez en choisir au moins un.
js-rm-doing = Récupération de %name … (%n sur %of)
js-rm-took = { $n ->
    [one] %n repris.
   *[other] %n repris.
}
js-rm-failed = { $n ->
    [one] %n non repris.
   *[other] %n non repris.
}

# PractiCalUploader (domain::uploader; only with PRACTICAL__UPLOADER=true)
err-calendar-read-only = Ce calendrier est en lecture seule.
err-no-writable-calendar = Aucun calendrier ne peut recevoir de nouveaux événements. Crée un calendrier dans les réglages.
err-name-too-long = Le nom est trop long (60 caractères au plus).
err-uploader-ics = Événement invalide dans l’envoi : { $uid }
err-uploader-too-many = Trop de calendriers ou d’événements dans un envoi.
hxj-src-uploader = PractiCalUploader
wiz-uploader-sub = Outlook pour macOS
upl-label = Uploader
upl-title = Connecter PractiCalUploader
upl-text = Installe PractiCalUploader sur le Mac où tourne Outlook. La marche à suivre se trouve sur
upl-device = Nom de l’appareil
upl-owner = Les calendriers appartiennent à
upl-create = Connecter
upl-done-title = Uploader connecté
upl-done-text = Les calendriers Outlook envoyés, tu les choisis sur le Mac : « practicaluploader calendars ».
upl-gone-text = Les informations de connexion ne s’affichent qu’une fois. Configure à nouveau l’uploader : un appareil qui ne s’est jamais connecté est supprimé de lui-même au bout d’un jour.
upl-gone-title = Informations de connexion plus visibles
upl-config = Informations de connexion
upl-wait-3 = Avec cette commande, l’uploader se connecte tout de suite pour la première fois :
upl-wait-2 = Colle ces informations de connexion et termine avec Ctrl-D. Le mot de passe qu’elles contiennent ne s’affiche que maintenant.
upl-wait-1 = Lance cette commande sur le Mac :
upl-wait-title = Configurer l’uploader
upl-wait-label = Configurer
upl-owner-foot = Les calendriers envoyés t’appartiennent ou appartiennent au groupe choisi. Les calendriers Outlook, tu les choisis plus tard sur le Mac.
err-calendar-managed = Un PractiCalUploader gère ce calendrier. Désélectionne-le là-bas ou supprime l’appareil sous « Appareils connectés ».
err-uploader-other-device = Un autre PractiCalUploader gère déjà le calendrier { $key }.
upl-del-title = Déconnecter { $name }
upl-del-calendars = Supprimer aussi ces calendriers
upl-del-also = Supprimer aussi { $name }
upl-del-hint = Les calendriers cochés vont à la corbeille. Les autres restent en lecture seule ; tu pourras les supprimer plus tard. Si tu reconnectes l’uploader, il reprend ses calendriers.
upl-del-go = Déconnecter l’appareil
upl-managed-hint = Un PractiCalUploader gère ce calendrier. Retire-le dans l’uploader (désélectionne-le) ou avec l’appareil sous « Appareils connectés ».
ed-read-only = Calendrier en lecture seule · affichage uniquement
ed-al-share = Un calendrier partagé ne garde que les rappels de son propriétaire : les vôtres ne sont pas enregistrés.

# Sharing calendars and address books (state::Collections, domain::sharing)
err-share-trash-href = Le propriétaire a un élément de ce nom dans la corbeille. Choisissez un autre nom.
err-share-foreign-uid = Cet événement existe déjà dans le calendrier sous un autre nom.
err-share-uid-changed = L'identifiant (UID) d'un élément existant ne peut pas changer.
err-share-level = Vous ne pouvez modifier que ce que vous voyez en entier.
err-share-read-only = Ceci est partagé avec vous en lecture seule.
err-share-owner = Vous ne pouvez pas partager avec le propriétaire lui-même.
err-share-owner-member = Les membres du groupe propriétaire ont déjà un accès complet.
err-share-unknown = Aucun utilisateur ni groupe avec ce nom ou cette adresse e-mail.
err-share-gone = Ce partage n'existe plus.
err-share-ambiguous = Ce nom et cette adresse e-mail appartiennent à des utilisateurs différents.
err-share-not-shareable = Les calendriers d'anniversaires et les abonnements ne peuvent pas être partagés.
err-visibility = Les événements confidentiels ne peuvent pas en montrer plus que les privés.
err-group-busy = Une autre modification de ce groupe est en cours. Réessayez dans un instant.
share-title = Partages
share-shared-by = Partagé par
share-read = Lecture seule
share-write = Lecture et écriture
share-group-note = Le groupe gère lui-même ses membres ; les membres peuvent en ajouter d'autres.
share-members = Membres actuels : { $list }
share-access-of = Accès de { $name }
share-none = Partagé avec personne.
share-end = Mettre fin au partage
share-end-of = Mettre fin au partage avec { $name }
confirm-unshare = Mettre fin au partage avec { $name } ? La collection y disparaît.
share-with = Partager avec
share-with-ph = Nom ou adresse e-mail
share-sugg = Suggestions
privacy-title = Confidentialité
privacy-sharing = Partage
privacy-find = Trouvable lors d'un partage
privacy-find-both = Nom et e-mail
privacy-find-id = Nom
privacy-find-email = E-mail
privacy-find-none = Introuvable
privacy-by-id = Par nom et nom d'utilisateur
privacy-by-email = Par adresse e-mail
privacy-no-email = Aucune connue pour l'instant
privacy-find-hint = Si vous le souhaitez, votre nom d'utilisateur ou votre adresse e-mail peuvent être proposés aux autres utilisateurs lorsqu'ils partagent des calendriers et des carnets d'adresses. Qui connaît votre nom d'utilisateur ou votre adresse en entier peut partager avec vous sans suggestion. Ce réglage décide seulement si l'on vous trouve dans les suggestions : les personnes qui partagent avec vous ou sont dans un groupe avec vous voient votre nom et votre nom d'utilisateur.
privacy-vis-hint = Vous pouvez régler la visibilité de vos événements sur « privé » ou « confidentiel ». Dans le calendrier, vous décidez ensuite comment ces événements apparaissent dans les calendriers partagés.
share-access = Accès
share-go = Partager
share-uploader-hint = Partagez un calendrier de l'uploader en lecture seule : le prochain envoi écrase les modifications.
share-remove = Retirer de ma liste
confirm-share-remove = Retirer « { $name } » de votre liste ? Le propriétaire garde la collection.
confirm-share-remove-group = Retirer « { $name } » pour tout le groupe « { $group } » ? Tous les membres perdent l’accès ; le propriétaire garde la collection.
js-share-confirm = Partager avec %name ?
js-share-members = Membres actuels : %list
vis-title = Ce que voient les autres
vis-hint = Ainsi apparaissent les événements privés et confidentiels de cet agenda à tous ceux avec qui vous le partagez, dans chaque application. Sans réglage, les deux restent masqués.
vis-of = Visibilité : { $kind }
vis-l0 = Pas du tout
vis-l1 = Seulement l'heure
vis-l2 = Heure et titre
vis-l3 = Heure, titre et lieu
vis-l4 = Tout
vis-apps-hint = Les événements confidentiels n'en montrent jamais plus que les privés. Les appareils qui ont déjà chargé un événement le gardent jusqu'à leur prochaine synchronisation.
flash-shared = Partagé.
flash-unshared = Partages terminés.

# one change to many entries (js/bulk.js), the search field's filters (js/search-fill.js)
err-bulk-field = Ce champ ne peut pas être modifié pour plusieurs entrées.
err-bulk-allday = Toute la journée : une heure demande aussi le début.
err-bulk-series-zone = Cette série est enregistrée dans un autre fuseau horaire. Modifiez son horaire séparément.
err-bulk-alarm-date = Pas de rappel sans date.
js-search-ins = Insérer un filtre de recherche
js-search-ins-event = Événements seulement
js-search-ins-task = Tâches seulement
js-search-ins-contact = Contacts seulement
js-search-ins-cat = Catégorie
js-search-ins-src = Source
js-search-ins-src-sub = Calendrier ou carnet d’adresses
js-search-ins-title = Titre
js-search-ins-title-sub = exactement ce titre
js-search-ins-color = Couleur
js-search-ins-color-sub = couleur propre
js-search-w-event = { search-scope-ev }
js-search-w-contact = { search-scope-ct }
js-search-w-task = { search-scope-tk }
js-search-v-cat = Catégories
js-search-v-cal = Calendriers
js-search-v-ab = Carnets d’adresses
js-search-v-col = Couleurs
js-search-v-none = Aucune correspondance
js-search-v-ro = lecture seule
js-bulk-all = Tout sélectionner
js-bulk-none = Ne rien sélectionner
js-bulk-edit = Modifier
js-bulk-pick = Sélectionner %t
js-bulk-ro = Lecture seule : ne peut pas être modifié
js-bulk-keys = Clic sur la ligne pour ouvrir · case pour sélectionner · Maj+clic sélectionne jusqu’ici
js-bulk-h-event = { $n ->
    [one] Modifier %n événement
   *[other] Modifier %n événements
}
js-bulk-h-contact = { $n ->
    [one] Modifier %n contact
   *[other] Modifier %n contacts
}
js-bulk-h-task = { $n ->
    [one] Modifier %n tâche
   *[other] Modifier %n tâches
}
js-bulk-hint = « divers » signifie : les valeurs diffèrent et restent ainsi. Ce que vous modifiez vaut pour tous.
js-bulk-series = { $n ->
    [one] Une entrée est une série : la modification vaut pour toute la série.
   *[other] %n entrées sont des séries : la modification vaut pour toute la série.
}
js-bulk-skipped = { $n ->
    [one] Une entrée sélectionnée est en lecture seule et reste telle quelle.
   *[other] %n entrées sélectionnées sont en lecture seule et restent telles quelles.
}
js-bulk-mixed = divers
js-bulk-revert = Annuler la modification
js-bulk-clear = Vider pour tous
js-bulk-changes = { $n ->
    [one] %n modification
   *[other] %n modifications
}
js-bulk-nochange = Rien de modifié
js-bulk-cat-add = Ajouter une catégorie à tous
js-bulk-cat-part = %n sur %total
js-bulk-cat-new = nouveau
js-bulk-cat-give = Donner %c à tous
js-bulk-cat-rm = Retirer %c de tous
js-bulk-cat-keep = %c : annuler la modification
js-bulk-cat-hint = Pointillé : seule une partie l’a. Sans clic, cela reste ainsi.
js-bulk-lock-shared = { $n ->
    [one] Vos verrous ne s’appliquent pas dans les calendriers partagés : %n entrée garde ses valeurs.
   *[other] Vos verrous ne s’appliquent pas dans les calendriers partagés : %n entrées gardent leurs valeurs.
}
js-bulk-need-from = Indiquez aussi « De »
js-bulk-ask-event = { $n ->
    [one] Modifier %n événement ?
   *[other] Modifier %n événements ?
}
js-bulk-ask-contact = { $n ->
    [one] Modifier %n contact ?
   *[other] Modifier %n contacts ?
}
js-bulk-ask-task = { $n ->
    [one] Modifier %n tâche ?
   *[other] Modifier %n tâches ?
}
js-bulk-ask-add = Ajouter la catégorie
js-bulk-ask-rm = Retirer la catégorie
js-bulk-empty = vide
js-bulk-save = { save }
js-bulk-yes = Modifier
js-bulk-back = Retour
js-bulk-done-event = { $n ->
    [one] %n événement modifié.
   *[other] %n événements modifiés.
}
js-bulk-done-contact = { $n ->
    [one] %n contact modifié.
   *[other] %n contacts modifiés.
}
js-bulk-done-task = { $n ->
    [one] %n tâche modifiée.
   *[other] %n tâches modifiées.
}
js-bulk-failed = { $n ->
    [one] %n entrée est restée inchangée :
   *[other] %n entrées sont restées inchangées :
}
js-bulk-share = { $n ->
    [one] %n entrée sera alors dans un partage où vous la verrez abrégée ou pas du tout. Modifier quand même ?
   *[other] %n entrées seront alors dans un partage où vous les verrez abrégées ou pas du tout. Modifier quand même ?
}
js-bulk-share-alarm = { $n ->
    [one] %n entrée est dans un partage, qui ne garde que les rappels du propriétaire. Modifier quand même ?
   *[other] %n entrées sont dans un partage, qui ne garde que les rappels du propriétaire. Modifier quand même ?
}
js-bulk-del-event = { $n ->
    [one] Supprimer %n événement ? Une série est supprimée en entier.
   *[other] Supprimer %n événements ? Une série est supprimée en entier.
}
js-bulk-del-contact = { $n ->
    [one] Supprimer %n contact ?
   *[other] Supprimer %n contacts ?
}
js-bulk-del-task = { $n ->
    [one] Supprimer %n tâche ?
   *[other] Supprimer %n tâches ?
}
js-bulk-gone-event = { $n ->
    [one] %n événement supprimé.
   *[other] %n événements supprimés.
}
js-bulk-gone-contact = { $n ->
    [one] %n contact supprimé.
   *[other] %n contacts supprimés.
}
js-bulk-gone-task = { $n ->
    [one] %n tâche supprimée.
   *[other] %n tâches supprimées.
}
js-bulk-undone = Annulé.
js-bulk-undo-no = Annulation impossible : quelque chose a changé depuis, ou des entrées sont dans un calendrier partagé avec vous. Vérifiez sous « Modifications ».
js-bulk-al-before = %t avant
js-bulk-al-own = réglage personnalisé
js-bulk-color-std = hérité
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
js-bulk-f-ab = Carnet d’adresses
js-bulk-f-web = Site web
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
js-bulk-o-allday-1 = oui
js-bulk-o-allday-0 = non, avec une heure
js-bulk-o-class-PUBLIC = { ed-class-public }
js-bulk-o-class-PRIVATE = { ed-class-private }
js-bulk-o-class-CONFIDENTIAL = { ed-class-confidential }
js-bulk-o-alarm-none = { ed-prio-none }
js-bulk-o-alarm-0 = { ed-reminder-0 }
search-help-src = Chercher dans un seul calendrier ou carnet d’adresses :
search-help-ins = Le bouton + du champ de recherche insère ces filtres et propose leurs valeurs.
