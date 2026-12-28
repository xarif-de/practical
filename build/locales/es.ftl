app-name = PractiCal
nav-calendar = Calendario
nav-contacts = Contactos
nav-tasks = Tareas
nav-history = Cambios
nav-settings = Ajustes
source-code = Código fuente (AGPL-3.0)
logout = Cerrar sesión
scheme-toggle = Cambiar tema
search-placeholder = Buscar: eventos, contactos, tareas, fecha, …
filter = Filtro
filter-calendars = Calendarios
filter-addressbooks = Libretas de direcciones
filter-all = Todos
filter-pin = Acceso rápido junto al filtro
filter-none = Ninguno
login-title = Iniciar sesión
login-with = Iniciar sesión con { $name }
login-redirecting = Redirigiendo al inicio de sesión …
login-username = Usuario
login-password = Contraseña
login-submit = Iniciar sesión
login-failed = No se ha podido iniciar sesión.
login-too-many = Demasiados intentos fallidos: espera un minuto y vuelve a intentarlo.
login-hint = Cualquier cuenta de RustiCal puede iniciar sesión. En el primer inicio de sesión se crea una cuenta nueva en { $dav }.
login-hint-signup = Cualquier cuenta del inicio de sesión único puede entrar. La cuenta nueva se crea aquí en el primer inicio de sesión.
login-no-account = Todavía no hay ninguna cuenta para este inicio de sesión.
login-create-account = Crear una cuenta en RustiCal
login-id-rejected = El nombre de usuario del inicio de sesión único no se admite como nombre de cuenta.
tab-account = Dispositivos conectados
tab-groups = Grupos
tab-collections = Calendarios y libretas
tab-trash = Papelera
tab-categories = Categorías
cat-hint = Una categoría puede rellenar de antemano ajustes de un evento (plantilla, editable en el evento) o fijarlos (bloqueo, no editable en el evento). Con varias categorías gana la que esté más arriba en el evento. Los bloqueos solo se aplican en esta interfaz y en tus propios calendarios y los de tus grupos; en los calendarios compartidos solo rellenan de antemano los eventos nuevos. Otras apps de calendario pueden cambiarlos libremente.
cat-share-label = Compartir reglas
cat-share = Compartir mis reglas de categoría
cat-share-hint = Cuando compartes un calendario con alguien, esa persona ve tu regla para una categoría que ella misma ve y puede adoptarla. Estar en el mismo grupo no basta. A la inversa, la regla de alguien que comparte un calendario contigo aparece aquí junto a la categoría cuando difiere de la tuya.
cat-count = { $n ->
    [one] { $n } evento
   *[other] { $n } eventos
}
cat-none = Aún no hay categorías.
cat-add = Nueva categoría
tab-general = General
pref-sec-alarms = Recordatorios
groups-intro = Un grupo pertenece a sus miembros: cualquier miembro puede añadir o quitar miembros, crear los calendarios y libretas de direcciones del grupo y eliminar el grupo.
group-name-placeholder = Nuevo grupo, p. ej. Familia
group-create = Crear grupo
group-leave = Salir
group-delete = Eliminar grupo …
group-delete-explain = Elimina el grupo «{ $name }» con todos sus calendarios y libretas de direcciones.
group-purge-explain = Elimina definitivamente el grupo «{ $name }» con todos sus calendarios y libretas de direcciones. No se puede deshacer.
confirm-type = Escribe para confirmar:
group-delete-confirm = Mover a la papelera
groups-none = No perteneces a ningún grupo.
member-remove = quitar
member-pick = Elegir un miembro …
member-add = Añadir
n-calendars = { $n ->
    [one] 1 calendario
   *[other] { $n } calendarios
}
n-addressbooks = { $n ->
    [one] 1 libreta de direcciones
   *[other] { $n } libretas de direcciones
}
trash-retention = { $days ->
    [one] Todo lo que está en la papelera se puede restaurar durante { $days } día.
   *[other] Todo lo que está en la papelera se puede restaurar durante { $days } días.
}
calendars = Calendarios
addressbooks = Libretas de direcciones
col-first-calendar = Mi calendario
col-first-addressbook = Mis contactos
col-name = Nombre
col-owner = Pertenece a
col-components = Contenido
col-color = Color
col-description = Descripción
col-created = Creado
group = Grupo
subscription = Suscripción
timezone = Zona horaria
save = Guardar
create = Crear
delete = Eliminar
restore = Restaurar
purge = Eliminar definitivamente
purge-confirm = Eliminar definitivamente
expires = caduca el
deleted-by = eliminado por { $name }
calendar-create = Crear calendario …
calendar-import = Importar calendario …
set-import-calendar = Importar calendario
imp-choose = Desde un archivo .ics …
imp-hint = La fuente se convierte en un calendario nuevo. Nombre, descripción, color y zona horaria se toman si están ahí; puedes cambiarlos antes del import.
imp-comp-hint = Lo que contiene el archivo queda activado.
imp-go = Importar
addressbook-create = Crear libreta de direcciones …
addressbook-import = Importar libreta de direcciones …
set-import-addressbook = Importar libreta de direcciones
imp-ab-hint = La fuente se convierte en una libreta nueva. Los archivos vCard no llevan nombre: se propone el del archivo; puedes cambiarlo antes del import.
token-new-hint = Contraseña nueva – cópiala ahora, no se volverá a mostrar:
# "add a device" (settings › connected devices, routes::connect)
connect-hero-title = Tus calendarios en todos tus dispositivos
connect-hero-text = Eventos, contactos y tareas en el móvil, la tableta y el ordenador, siempre sincronizados con PractiCal.
connect-add = Añadir un dispositivo
devices-title = Mis dispositivos conectados
devices-since = conectado desde el { $date }
devices-seen-hour = última conexión hace poco
devices-seen-hours = { $n ->
    [one] última conexión hace una hora
   *[other] última conexión hace { $n } horas
}
devices-seen-days = { $n ->
    [one] última conexión hace un día
   *[other] última conexión hace { $n } días
}
devices-none = Aún no hay ningún dispositivo conectado.
devices-foot = Un dispositivo desconectado deja de sincronizar al instante. Tus datos se conservan.
device-disconnect = Desconectar
confirm-disconnect = ¿Desconectar «{ $name }»? El dispositivo dejará de sincronizar.
wiz-step = Paso { $n } de { $of }
wiz-back = Atrás
wiz-choose-title = ¿Qué quieres conectar?
wiz-choose-text = Elige el dispositivo o la app.
wiz-android-sub = Móvil o tableta
wiz-manual = Manual
wiz-manual-sub = Cualquier otra app
wiz-qr = Código QR
wiz-install-text = En la mayoría de las tiendas DAVx⁵ tiene un pequeño precio; en F-Droid es gratis.
wiz-fee = pequeño precio
wiz-free = gratis
wiz-free-apk = APK, gratis
wiz-store-scan = Escanéalo con la cámara del móvil para abrir DAVx⁵ en { $store }.
wiz-connect-title = Conectar con DAVx⁵
about-label = Cómo funciona
about-title = Así llegan tus calendarios al móvil
about-d-sync = DAVx⁵ sincroniza
about-d-apps = tus apps de calendario y contactos
about-1 = Para sincronizar tus calendarios y contactos de PractiCal con Android hace falta una app: DAVx⁵.
about-2 = DAVx⁵ no es la app de calendario ni de contactos.
about-3 = Sigues usando cualquier app de calendario y contactos en Android: reciben su contenido de DAVx⁵.
about-4 = Después de instalarla, conectas DAVx⁵ una sola vez con PractiCal y la configuras.
about-5 = Las páginas siguientes te lo muestran, de forma sencilla y paso a paso.
about-go = Empezar
inst-label = Instalar
inst-title = Instala y configura DAVx⁵
inst-skip = ¿DAVx⁵ ya está configurada? Conectar directamente ›
inst-step1 = 1 · Instalar
inst-step2 = 2 · Ábrela una vez y configúrala
inst-step2-text = La primera vez que abres DAVx⁵ muestra unas páginas de introducción; configúralas así:
inst-cap-perm = Activa todos los interruptores
inst-cap-battery = Activa el interruptor y luego →
dx-battery-title = Sincronización a intervalos regulares
done-phone-lead = En el móvil sigue así:
inst-cap-backup = Marca la casilla y luego ✓
inst-cap-welcome = Listo: no toques nada más aquí y vuelve a PractiCal
inst-sys-title = ¿Un interruptor no se activa?
inst-sys-text = En DAVx⁵, toca «{ dx-app-settings }» y ajusta allí:
inst-sys-1 = Notificaciones: permitir
inst-sys-2 = Permisos: permitir todos
inst-sys-3 = «Gestionar la app si no se usa»: desactivar
inst-sys-4 = Establecer como predeterminada: activar «Abrir enlaces compatibles»
inst-sys-5 = Batería: «Sin restricciones»
inst-sys-note = Los nombres pueden variar un poco según el móvil.
inst-next = Configurada – siguiente
wiz-missing-banner = DAVx⁵ aún no está instalada en este dispositivo. Instálala y configúrala; después sigue con «{ inst-next }».
dx-permissions = Permisos
dx-keep-perms = Mantener permisos
dx-all-below = Todos los siguientes
dx-app-settings = Configuraciones de la app
dx-backup-title = Recordatorio de respaldos
dx-backup-accept = Ya tengo un método de respaldo o no necesito ninguno.
dx-welcome = ¡Bienvenido/a a DAVx⁵!
sys-notifications = Notificaciones
sys-allowed = Permitidas
sys-permissions = Permisos
sys-all = todos permitidos
sys-unused = Gestionar app si no se usa
sys-links = Abrir enlaces compatibles
sys-battery = Batería
sys-unrestricted = Sin restricciones
dx-add-account = Añadir cuenta
dx-login-nc = Iniciar sesión con Nextcloud
dx-server = Dirección del servidor Nextcloud
dx-account-name = Nombre de cuenta
dx-group-method = Método de contacto de grupo:
dx-groups-vcards = Los grupos son vCards separadas
dx-groups-cats = Los grupos son categorías de cada contacto
dx-caldav = CalDAV
dx-carddav = CardDAV
dx-sync-now = Sincronizar ahora
wiz-scan-label = Escanear con el móvil
wiz-scan-title = Escanéalo con el dispositivo Android
wiz-scan-text = Escanea el código con la cámara de tu dispositivo Android. DAVx⁵ se abre y se conecta con PractiCal. Si falta DAVx⁵, la app se abre en Play Store: instálala y configúrala (como se describe en la página anterior) y vuelve a escanear el código. Si la app no se abre, cierra por completo DAVx⁵ y el navegador una vez.
wiz-scan-then = Después, en el móvil:
wiz-connect-lead = Un toque abre DAVx⁵ con tu servidor. Después:
wiz-how-1 = En DAVx⁵, toca «{ wiz-scr-1 }» abajo a la izquierda
wiz-how-2 = En el navegador, toca «{ connect-ok }»
wiz-how-after = Después esa página te muestra los tres últimos ajustes en DAVx⁵.
trail-back = Volver a DAVx⁵
trail-cals = Activar calendarios
next-manual = Más en el manual de DAVx⁵ ›
next-lead = Ahora, tres ajustes más en DAVx⁵:
next-1-text = Toca ✕ abajo a la izquierda. Esta ventana se cierra y vuelve DAVx⁵.
next-2-title = Crear la cuenta
next-2-text = Puedes dejar el nombre de la cuenta. Elige «{ dx-groups-cats }» y toca «{ wiz-scr-3 }».
next-2-rec = Recomendado: así agrupa también PractiCal los contactos.
next-3-text = Activa todos los calendarios en «{ dx-caldav }» y después todas las libretas de direcciones en «{ dx-carddav }».
next-4-text = DAVx⁵ ya sincroniza solo. «{ dx-sync-now }» lo trae todo al momento.
connect-done-other = Toca ✕ para volver a { $app } y termina allí la configuración.
wiz-scr-1 = Registrar
wiz-scr-3 = Finalizar
wiz-waiting = Esperando a tu dispositivo…
wiz-done-title = ¡Conectado!
wiz-done-just = conectado ahora mismo
wiz-new = nuevo
wiz-another = Añadir otro dispositivo
wiz-finish = Listo
manual-title = Conectar manualmente
manual-server = Servidor
manual-server-addr = Dirección del servidor
manual-user = Nombre de usuario
manual-caldav = CalDAV (calendarios, tareas)
manual-carddav = CardDAV (contactos)
manual-server-foot = La mayoría de las apps solo necesitan la dirección del servidor y encuentran el resto solas.
manual-pw-label = Contraseña para un dispositivo
manual-pw-placeholder = Escribe un nombre para el dispositivo…
manual-pw-create = Crear contraseña
manual-pw-foot = Inicia sesión en la app con tu nombre de usuario y esta contraseña, nunca con tu contraseña de PractiCal. Cada dispositivo tiene la suya; aparece en «Mis dispositivos conectados» en cuanto el dispositivo se conecta con ella. Una contraseña sin usar durante 24 horas se elimina.
connect-page-title = Conectar un dispositivo
connect-title = ¿Conectar { $app }?
connect-text = La app obtiene acceso a los calendarios, contactos y tareas de { $user }.
connect-name = Nombre del dispositivo
connect-name-hint = Así aparece en «Mis dispositivos conectados». Puedes desconectarlo allí en cualquier momento.
connect-warn = Confirma solo si acabas de iniciar esta conexión en tu propio dispositivo.
connect-ok = Conectar
connect-done-title = Conectado
connect-gone-title = Este enlace ha caducado
connect-gone-text = Vuelve a iniciar la conexión en la app.
connect-name-android = Dispositivo Android (DAVx⁵)
# "add a device" › iPhone/iPad (no app: a configuration profile, routes::connect apple_*)
ios-about-title = Así llegan tus calendarios al iPhone
ios-about-apps = Calendario, Recordatorios y Contactos
ios-about-2 = Cargas desde PractiCal un llamado perfil en tu iPhone. Contiene todos los ajustes de conexión.
ios-about-3 = El perfil se instala en Ajustes. iOS lo muestra como «{ io-not-signed }»: es normal en este tipo de perfiles.
ios-load-label = Cargar el perfil
ios-load-title = Cargar el perfil en el iPhone
ios-scan-text = En el iPhone, abre el { io-cc } y toca «{ io-scan }». Apunta al código.
ios-scan-note = El código vale para un dispositivo y se renueva solo. No se lo enseñes a nadie: conecta un dispositivo con tu cuenta.
ios-here-text = Un toque carga el perfil para este dispositivo.
ios-not-safari = Solo Safari y Chrome pueden instalar perfiles. Abre este enlace en Safari:
ios-load = Cargar perfil
ios-then = Después:
ios-loaded-sub = ha cargado el perfil
ios-inst-title = Ahora instala el perfil
ios-inst-text = Abre Ajustes en el iPhone. Instala el perfil en menos de 8 minutos; después iOS lo elimina.
ios-trouble = ¿Problemas o no aparece «{ io-loaded }»?
ios-trouble-1 = El perfil cargado también está en { io-settings } › { io-general } › { io-vpn }.
ios-trouble-2 = Pasados 8 minutos caduca: vuelve atrás y cárgalo de nuevo.
ios-trouble-3 = En el { io-lockdown } no se pueden instalar perfiles.
ios-trouble-4 = Si la «{ io-sdp }» pide esperar, instala el perfil en un lugar habitual, por ejemplo en casa.
ios-inst-next = Instalado – siguiente
io-page-title = Configurar PractiCal en este dispositivo
io-page-text = Carga el perfil e instálalo: así Calendario, Recordatorios y Contactos de este dispositivo se sincronizan con PractiCal (cuenta { $user }).
apple-profile-text = Calendarios, recordatorios y contactos de { $user } desde PractiCal.
connect-gone-apple = Vuelve a iniciar «{ connect-add }» en PractiCal en { tab-account }.
io-cap-allow = Toca «{ io-allow }»
io-cap-close = Toca «{ io-close }»
io-cap-settings = Abre { io-settings } y toca «{ io-loaded }» arriba
io-cap-install = Toca «{ io-install }» e introduce el código del iPhone
io-cap-warn = Toca «{ io-install }» dos veces más
io-cap-done = «{ io-done }»: listo
wiz-ios-auto = automático (recomendado)
wiz-ios-manual = manual
ios-scan-cam = ¿No hay «{ io-scan }» en el { io-cc }? Abre la cámara, apunta al código y toca el enlace amarillo. Solo funciona si Safari o Chrome es tu navegador predeterminado.
ios-alt = ¿No funciona? ¿El iPhone muestra «{ io-blocked }» (iPhone de empresa) o se abre otro navegador? Entonces conéctalo a mano:
ios-alt-link = Conectar un iPhone / iPad a mano
io-cap-scan = { io-cc }: toca «{ io-scan }»
io-cap-open = Abre «{ io-settings }»
io-cap-down = Desplázate hacia abajo y toca «{ $item }»
io-cap-tap = Toca «{ $item }»
iom-open-label = Abrir Ajustes
iom-open-title = Añadir una cuenta CalDAV
iom-on-phone = Escanea el código con el iPhone: esta guía se abre en su navegador, sin iniciar sesión, y copias cada valor con un toque. El código vale poco tiempo y para un dispositivo.
iom-open-text = En el iPhone, abre { io-settings } y avanza hasta «{ io-caldav }»:
iom-open-back = Cuando tengas abierta la página de ajustes, vuelve aquí y toca «{ iom-next }».
iom-next = Siguiente
iom-values-label = Introducir los valores
iom-values-title = Introduce los valores
iom-values-text = Ahora copia estos valores en la página de ajustes. En cada campo, usa el botón de la derecha para copiar el valor.
iom-desc-hint = Si el iPhone ya tiene una cuenta con la descripción «PractiCal», cambia la descripción, por ejemplo a «PractiCal 2».
iom-save-text = Tras confirmar tus datos con «{ io-next }», verás esta página; confírmala con «{ io-save }»:
iom-more-label = Contactos
iom-more-title = Ahora tus contactos
iom-more-text = Los contactos necesitan su propia cuenta: en { io-settings }, vuelve a «{ io-add-other }» y elige esta vez «{ io-carddav }». Introduce los mismos valores:
iom-groups-title = Calendarios de tus grupos
iom-groups-text = Para cada grupo, otra «{ io-caldav }» como antes, con este nombre de usuario (lo demás igual):
iom-more-after = Después, las apps Calendario, Recordatorios y Contactos muestran tu contenido de PractiCal.
iom-done = Para desconectar: elimina las cuentas en { io-settings } › { io-apps } › { io-cal-app } › { io-cal-accounts } y desconecta el dispositivo aquí en «{ devices-title }».
ios-alt-short = Si hay problemas, como alternativa
ios-alt-go = continuar a mano
iom-values-text-ni = Como alternativa, algo más laboriosa, puedes teclear los ajustes desde aquí. Haz clic en el ojo para ver la contraseña y asegúrate de que nadie más la vea.
io-password-show = Mostrar contraseña
iom-finish-text = ¡Listo! La configuración ha terminado; ya puedes cerrar esta página.
# Apple's own words, iOS 26 (applelocalization.com, support.apple.com; macros.html io_*)
io-allow-text = { $host } está intentando descargar un perfil de configuración. ¿Quieres permitirlo?
io-ignore = Ignorar
io-allow = Permitir
io-loaded = Perfil descargado
io-loaded-text = Revisa el perfil en la app Ajustes si quieres instalarlo.
io-close = Cerrar
io-settings = Ajustes
io-general = General
io-vpn = VPN y gestión de dispositivos
io-cancel = Cancelar
io-install-title = Instalación del perfil
io-install = Instalar
io-signed = Firmado por
io-not-signed = Sin firma
io-contains = Contiene
io-accounts = Cuentas CalDAV y CardDAV
io-warning = Aviso
io-unsigned = Perfil sin firmar
io-installed = Perfil instalado
io-done = OK
io-lockdown = modo de aislamiento
io-sdp = protección en caso de robo
io-blocked = Imposible instalar el perfil
io-cc = Centro de control
io-scan = Escanear código
io-apps = Apps
io-cal-app = Calendario
io-cal-accounts = Cuentas de Calendario
io-add-account = Añadir cuenta
io-add-other = Añadir otra cuenta…
io-mail = Cuenta de Mail
io-caldav = Cuenta CalDAV
io-sub = Calendario de suscripción
io-carddav = Cuenta CardDAV
io-server = Servidor
io-user = Usuario
io-password = Contraseña
io-desc = Descripción
io-next = Siguiente
io-save = Guardar
io-reminders = Recordatorios
copy = Copiar
trash-empty = Vacía.
pref-language = Idioma
pref-scheme = Esquema de colores
scheme-auto = Sistema
scheme-light = Claro
scheme-dark = Oscuro
pref-snaps = Puntos de ajuste de la barra
pref-snaps-hint = La barra de un evento se ajusta a estos puntos. Haz clic en un punto para cambiarlo o quitarlo. El ＋ entre dos puntos añade el valor redondo intermedio.
pref-snaps-reset = Restablecer valores predeterminados
confirm-remove-member = ¿Quitar a { $name } del grupo?
confirm-leave = ¿Salir del grupo «{ $name }»?
confirm-trash-collection = ¿Mover «{ $name }» a la papelera?
confirm-purge-collection = ¿Eliminar «{ $name }» definitivamente? No se puede deshacer.
flash-forbidden = No tienes permiso para hacer eso.
flash-not-found = No encontrado.
flash-exists = Eso ya existe.
flash-bad-data = Los datos no son válidos: { $detail }
flash-failed = No ha funcionado: los detalles están en el registro del servidor.
flash-busy = El servidor está ocupado en este momento: vuelve a intentarlo enseguida.
err-etag-required = Falta la versión en la que se basa este cambio: vuelve a cargar y guarda de nuevo.
err-input = Valor no válido en el campo «{ $field }».
err-input-body = No se ha podido leer la solicitud.
err-content-type = Este tipo de contenido no es compatible.
err-too-large = Demasiado grande.
err-window-too-large = El periodo es demasiado largo.
err-too-many-changes = Demasiados cambios a la vez.
err-colour-target = Destino de color desconocido.
err-task-calendar = Una tarea no puede cambiar de calendario.
err-too-long = Demasiado largo.
err-push-disabled = Las notificaciones están desactivadas en este servidor.
err-push-https = El punto de conexión debe ser https.
err-push-endpoint = No es una dirección de notificaciones de un navegador.
err-push-keys = Las claves de la suscripción de notificaciones no son válidas.
err-snap-point = Punto de ajuste no válido: { $token }
err-color = El color debe tener el formato #rrggbb.
err-color-or-empty = El color debe tener el formato #rrggbb o estar vacío.
err-name-required = Indica un nombre.
err-summary-required = Indica un título.
err-end-before-start = El final es anterior al inicio.
err-due-before-start = El vencimiento es anterior al inicio.
err-changed-contact = El contacto se cambió en otro lugar: vuelve a cargar.
err-changed-event = El evento se cambió en otro lugar: vuelve a cargar.
err-move-uid = El calendario de destino ya contiene este evento (mismo UID). Se canceló el traslado.
err-move-uid-contact = La libreta de direcciones de destino ya contiene este contacto (mismo UID). Se canceló el traslado.
err-move-owner-trash = El propietario de este calendario aún tiene este evento en su papelera, y no se puede recuperar de ahí a través de un compartido. El propietario puede restaurarlo en «Cambios»; después puedes eliminar tu copia.
err-move-restore-failed = El traslado falló y el elemento no se pudo devolver a su lugar: ahora está en la papelera de su calendario o libreta de direcciones. Su propietario puede restaurarlo en «Cambios».
err-contact-date = Fecha no válida: { $date }
err-purge-not-trashed = Solo se puede eliminar definitivamente lo que está en la papelera.
err-occurrence-move = Una sola repetición se queda en el calendario de su serie.
err-changed-task = La tarea se cambió en otro lugar: vuelve a cargar.
err-undo-nothing = Deshacer no ha cambiado nada.
err-attach-base64 = El adjunto no está codificado en base64.
err-attach-too-large = Adjunto demasiado grande: { $size } bytes (límite { $file } por archivo, { $total } por guardado).
err-too-many-presets = Demasiados recordatorios predefinidos.
err-invalid-preset = Recordatorio predefinido no válido.
err-rrule-empty = La regla de repetición está vacía.
err-rrule-freq = La regla de repetición debe empezar por FREQ=.
err-rrule = Regla de repetición no válida: { $detail }
err-latlon = Latitud/longitud fuera de rango.
err-ics = El archivo .ics no es válido: { $detail }
err-no-calendar-objects = El archivo no contiene eventos, tareas ni entradas de diario.
err-vcf = El archivo .vcf no es válido: { $detail }
err-no-vcards = El archivo no contiene ninguna vCard.
err-date-range = La fecha está fuera de los años 1 a 9999.
err-move-unsupported = Este evento no se puede mover así: cámbialo en el editor.
err-alarm-range = El recordatorio está demasiado lejos del evento (400 años como máximo).
err-import-too-large = El archivo es demasiado grande: { $size } bytes (límite { $limit }).
err-import-too-many = El archivo contiene demasiadas entradas: { $count } (límite { $limit }).
err-subscribed-read-only = Un calendario suscrito es de solo lectura.
err-no-event-or-task = Este objeto no contiene ningún evento ni tarea.
err-rule-mode = Modo de regla desconocido { $mode }.
err-rule-title = Título no válido.
err-rule-colour = Color no válido.
err-rule-entries = Demasiadas entradas en la regla.
err-rule-files = Una regla no puede incrustar archivos.
err-category-name = Nombre de categoría no válido.
err-rule-scope = Ámbito de regla desconocido.
err-group-empty-id = Este nombre de grupo no da ningún identificador.
err-group-exists = El grupo { $id } ya existe.
err-group-individuals = Solo las personas pueden unirse a un grupo.
err-group-confirm = El nombre introducido no coincide.
err-group-gone = El grupo ya no existe.
flash-confirm-mismatch = El nombre introducido no coincide.
flash-group-trashed = Grupo movido a la papelera.
flash-saved = Guardado.
filter-holidays = Festivos y vacaciones
filter-public = Festivos
filter-school = Vacaciones escolares
filter-mine = Solo los míos
filter-categories = Categorías
pick-date = Elegir una fecha
today = Hoy
nav-prev = Anterior
nav-next = Siguiente
cancel = Cancelar
view-day = Día
view-week = Semana
view-month = Mes
view-year = Año
view-more = Más
view-weekends = Fines de semana libres
view-vacation = Planificador de vacaciones
view-countdown = Muro de cuenta atrás
view-numbers = El año en cifras
ed-dayline = Mostrar u ocultar la línea del día
ed-dayline-region = Línea del día
ed-title = Introduce un título
ed-title-label = Título
ed-note-ph = Introduce una nota (opcional)
ed-fmt-bar = Formato de la nota
ed-fmt-bold = Negrita
ed-fmt-italic = Cursiva
ed-fmt-underline = Subrayado
ed-fmt-strike = Tachado
ed-fmt-heading = Encabezado
ed-fmt-normal = Texto normal
ed-fmt-h1 = Encabezado 1
ed-fmt-h2 = Encabezado 2
ed-fmt-h3 = Encabezado 3
ed-fmt-ul = Lista con viñetas
ed-fmt-ol = Lista numerada
ed-fmt-link = Enlace
ed-fmt-link-ph = Dirección, p. ej. https://…
ed-fmt-color = Color del texto
ed-fmt-mark = Resaltar
ed-fmt-none = Sin color
ed-fmt-clear = Borrar formato
ed-location = Ubicación
ed-calendar = Calendario
ed-date = Fecha
ed-from = Desde
ed-to = Hasta
ed-end-date = Fin (fecha)
ed-allday = Todo el día
ed-reminder-0 = Al inicio
ed-repeat-never = Nunca
ed-repeat-daily = Cada día
ed-repeat-weekly = Cada semana
ed-repeat-monthly = Cada mes
ed-repeat-yearly = Cada año
ed-repeat-custom = Regla personalizada …
ed-card-when = Cuándo
ed-card-where = Ubicación
ed-card-alarm = Recordatorio
ed-card-repeat = Repetición
ed-card-cats = Categorías
ed-card-note = Notas
ed-add-card = Añadir tarjeta
ed-unlock = Editar
ed-close = Cerrar
ed-cat-add = Añadir categoría …
ed-title-new = Crear un evento nuevo
ed-title-new-task = Crear una tarea nueva
ed-tpl-head = Copiar de un evento pasado
ed-tpl-count = { $n }×
ed-tpl-last = último { $date }
ed-series-hint = Evento periódico: los cambios se aplican a toda la serie.
ed-card-status = Indicadores
ed-status = Estado
ed-st-confirmed = confirmado
ed-st-tentative = provisional
ed-st-cancelled = cancelado
ed-transp = Mostrar como
ed-transp-opaque = ocupado
ed-transp-transparent = libre
ed-class = Visibilidad
ed-class-public = pública
ed-class-private = privada
ed-class-confidential = confidencial
ed-priority = Prioridad
ed-prio-high = alta
ed-prio-medium = media
ed-prio-low = baja
ed-unset = sin definir
ed-transp-default = predeterminado: ocupado
ed-class-default = predeterminado: pública
ed-vis-any = cualquiera
ed-vis-hint = Los destinatarios ven: { $what }
ed-prio-none = ninguna
ed-view-opaque = se muestra como ocupado
ed-view-transparent = se muestra como libre
ed-view-prio = prioridad { $n }
ed-card-links = Enlaces y adjuntos
ed-link-url = Sitio web
ed-link-attach = Adjunto
ed-link-conf = Conferencia
ed-link-label = Etiqueta
ed-embedded = incrustado
ed-lk-paste = Pega un enlace: su tipo se detecta automáticamente
ed-lk-addbtn = Añadir
ed-lk-search = Buscar un evento o una tarea …
ed-lk-drop = Suelta archivos aquí o haz clic
ed-lk-drop-sub = hasta 2 MB incrustados, los más grandes como enlace a la nube
ed-lk-toobig = { $name } es demasiado grande (máx. 2 MB): guárdalo como enlace a la nube
ed-lk-total = incrustado: { $n } de 6 MB
ed-lk-conf = Conferencia
ed-lk-internal = En este calendario
ed-lk-internet = En internet
ed-lk-join = Unirse
ed-lk-meeting = Reunión de { $provider }
ed-lk-link = Enlace
ed-lk-id = ID
ed-lk-pwd = contraseña en el enlace
ed-lk-phone = Teléfono
ed-lk-jitsi = Crear una sala de Jitsi
ed-lk-edit = Editar
ed-lk-remove = Quitar
ed-lk-address = Dirección
ed-lk-notfound = no encontrado
ed-lk-task = Tarea
ed-lk-event = Evento
ed-lk-done = hecha
ed-lk-download = Descargar
ed-lk-nothing = Sin resultados
ed-nt-to-people = → Personas
ed-nt-to-links = → Enlaces
ed-nt-to-cats = → Categorías
ed-nt-call = llamar
ed-nt-mail = escribir
ed-nt-contact = Contacto
ed-nt-cat = Categoría
ed-ct-n = { $n }
ed-ct-rule = Reglas
ed-ct-norule = sin regla
ed-ct-lock = Bloqueo
ed-ct-default = Plantilla
ed-ct-over = sustituido por { $n }
ed-ct-up = subir
ed-ct-down = bajar
ed-ct-newonly = se aplica a eventos nuevos
ed-ct-changed = modificado
ed-ct-no = no
ed-ct-fields = Todo el día|Calendario|Color|Ubicación|Recordatorio|Repetición|Estado|Mostrar como|Visibilidad|Prioridad|Enlaces|Título
ed-ct-any = cualquiera
ed-ct-rulemode = cualquiera (no forma parte de la regla), plantilla (rellenado, editable) o bloqueo (fijo)
ed-ct-rule-title = Regla para la categoría { $name }
ed-lk-save-first = Guarda primero y luego abre
ed-color = Color
ed-color-cal = color del calendario
ed-geo = Coordenadas
ed-geo-map = Elegir la posición en un mapa
gm-title = Elegir una posición
gm-none = No se ha encontrado ninguna dirección
gm-world = Mapa mundial: arrastra y haz zoom hasta la posición y luego aplica.
gm-error = Mapa o búsqueda no disponibles.
ed-address = Dirección
gm-close = Cerrar
gm-back = Atrás
ed-unsaved = ¿Seguro que quieres cancelar y descartar los cambios?
ed-loc-swap = Intercambiar dirección y coordenadas
ed-loc-add-coords = Coordenadas
ed-loc-add-addr = Dirección
ed-loc-rm-coords = Quitar coordenadas
ed-loc-rm-addr = Quitar dirección
ed-err-coords = No se han encontrado coordenadas para la dirección
ed-err-addr = No se ha encontrado ninguna dirección en la posición
ed-err-invalid = Coordenadas no válidas (latitud, longitud)
ed-coords-hint = latitud, longitud
gm-determine = Buscar dirección
gm-apply = Aplicar
ed-card-people = Personas
ed-add-alarm = Recordatorio
ed-exdates = Excepciones
ed-rdates = Fechas adicionales
ed-every = cada
ed-unit-daily = días
ed-unit-weekly = semanas
ed-unit-monthly = meses
ed-unit-yearly = años
ed-end = Fin
ed-end-never = nunca
ed-end-count = tras un número de veces
ed-end-until = en una fecha
ed-times = veces
ed-rr-freqs = Nunca|Diario|Semanal|Mensual|Anual
ed-rr-custom-short = Personalizada
ed-rr-custom-hint = Esta regla tiene partes que el calendario no puede dibujar. Se conserva como texto.
ed-rr-each = cada día|cada semana|cada mes|cada año
ed-rr-in = en
ed-rr-ord = primer|segundo|tercer|cuarto|último
ed-rr-interval = Intervalo
ed-rr-no-end = sin fin
ed-rr-count-q = ¿Cuántas veces en total?
ed-rr-int-q = ¿Cada cuántos { $u }?
ed-rr-n = cada n …
ed-rr-hint-pattern = Clic en un día = activar o desactivar su día de la semana o del mes
ed-rr-hint-ex = Clic en una repetición = excepción · en un día libre = fecha adicional
ed-rr-lg-occ = Repetición
ed-rr-lg-ex = Excepción
ed-rr-lg-rd = Fecha adicional
ed-rr-lg-start = Inicio
ed-rr-lg-end = Fin
ed-rr-pick = Elige la fecha de fin: haz clic en el último día de la serie en el calendario.
ed-rr-mode = Clic en el calendario
ed-rr-mode-pattern = Patrón
ed-rr-mode-ex = Excepciones
ed-before-start = antes del inicio
ed-before-end = antes del final
ed-at-time = a una hora
ed-act-display = Aviso
ed-act-audio = Sonido
ed-act-email = Correo
ed-role-organizer = Organizador
ed-role-req = Asistente
ed-role-opt = Opcional
ed-role-chair = Presidente
ed-role-non = Para información
ed-status-accepted = aceptado
ed-status-declined = rechazado
ed-status-tentative = provisional
ed-status-needs = sin respuesta
ed-status-delegated = delegado
ed-cu-group = Grupo
ed-cu-room = Sala
ed-cu-resource = Recurso
ed-pe-org-short = org.
ed-pe-opt-short = opc.
ed-pe-book = Abrir en la libreta de direcciones
ed-pe-book-n = { $n } contactos similares
ed-pe-pick = ¿Qué contacto?
ed-pe-role = Función
ed-pe-reply = Respuesta
ed-pe-rsvp = Se solicita respuesta
ed-pe-yes = sí
ed-pe-from = sustituye a { $n }
ed-pe-to = representado por { $n }
ed-pe-known = en la libreta de direcciones
ed-pe-unknown = no está en la libreta de direcciones
ed-h-count = { $n ->
    [one] { $n } vez
   *[other] { $n } veces
}
ed-h-until = hasta
ed-h-on = el
ed-h-every = cada { $n }
ed-h-min = { $n } min
ed-h-before = antes
ed-h-hours = { $n } h
ed-h-days = { $n ->
    [one] { $n } día
   *[other] { $n } días
}
ed-h-repeat = repetido { $n }×
ed-h-weeks = { $n ->
    [one] { $n } semana
   *[other] { $n } semanas
}
ed-h-after = después del inicio
ed-h-after-end = después del final
ed-h-at-start = al inicio
ed-h-at-end = al final
ed-h-repeat-every = cada
ed-h-to = a
ed-after-start = después del inicio
ed-after-end = después del final
ed-u-minutes = minutos
ed-u-hours = horas
ed-u-days = días
ed-u-weeks = semanas
ed-u-months = meses
ed-al-when = Cuándo
ed-al-kind = Tipo
ed-al-text = Texto
ed-al-text-hint = si no, el título del evento
ed-al-subject = Asunto
ed-al-body = Mensaje
ed-al-to = Para
ed-al-to-hint = direcciones de correo, separadas por comas
ed-al-sound = Archivo de sonido
ed-al-sound-hint = vacío = sonido predeterminado
ed-al-repeat = Repetir
ed-al-prox-arrive = al llegar
ed-al-prox-depart = al salir
ed-al-prox-connect = coche conectado
ed-al-prox-disconnect = coche desconectado
ed-al-preset = Preajuste
ed-al-preset-add = Guardar como preajuste
ed-al-preset-rm = Quitar preajuste
ed-al-preset-hint = Los preajustes se aplican a todos tus eventos (sin el texto)
ed-al-preset-at = hora fija: no puede ser un preajuste
ed-al-presets = Preajustes
ed-al-settings = Ajustes
ed-al-event = Evento
ed-al-missing = falta la hora
ed-al-to-missing = falta el destinatario
ct-rail = Salto rápido
ct-list = Lista
ct-table = Tabla
ct-columns = Columnas:
ct-show = Mostrar:
col-phone = Teléfono
col-email = Correo
col-category = Categoría
col-addressbook = Libreta de direcciones
col-birthday = Cumpleaños
col-address = Dirección
col-note = Nota
col-org = Empresa
col-open = Abrir
ct-none = Aún no hay contactos. Crea una libreta de direcciones o importa un archivo .vcf en los ajustes.
ct-new-row = Nuevo contacto …
ct-given = Nombre
ct-family = Apellidos
ct-only-me = solo yo
tasks-open = pendientes
push-title = Notificaciones del navegador
push-hint = Los recordatorios de eventos (VALARM) llegan como notificaciones Push a este dispositivo, incluso con la pestaña cerrada.
push-enable = Activar en este dispositivo
push-disable = Desactivar en este dispositivo
push-unavailable = Push no está configurado en este servidor (sin clave VAPID).
push-devices = Dispositivos registrados
ct-display-name = Nombre visible
ct-new-title = Crear contacto nuevo
ct-name-hint = El nombre visible sigue al nombre y los apellidos hasta que lo cambies tú
ct-nickname = Apodo
ct-prefix = Título / prefijo
ct-additional = Segundo nombre
ct-suffix = Sufijo
ct-more-names = Más campos de nombre
ct-org = Organización
ct-dept = Departamento
ct-title = Cargo
ct-pobox = Apartado postal
ct-ext = Complemento de dirección (edificio, c/o)
ct-street = Calle y número
ct-code = Código postal
ct-city = Ciudad
ct-country = País
ct-bday = Cumpleaños
ct-anniv = Aniversario
ct-date-label = Etiqueta, p. ej. santo
ct-year-optional = año opcional
# the contact date fields (day · month · year, in this order) and the mark between them
ct-ph-d = DD
ct-ph-m = MM
ct-ph-y = AAAA
ct-date-sep = /
ct-card-name = Nombre
ct-card-tel = Teléfono
ct-card-email = Correo
ct-card-adr = Direcciones
ct-card-web = En línea
ct-card-im = Mensajería
ct-card-work = Trabajo
ct-card-dates = Fechas
ct-card-rel = Relaciones
ct-card-cats = Categorías
ct-card-note = Nota
ct-add-tel = Teléfono
ct-add-email = Correo
ct-add-adr = Dirección
ct-add-url = Sitio web / perfil
ct-add-im = Mensajería
ct-add-date = Otra fecha
ct-add-rel = Relación
ct-add-card = Añadir tarjeta
ct-remove-card = Quitar tarjeta (elimina sus datos)
ct-remove-card-confirm = ¿Quitar esta tarjeta? Se eliminarán sus datos.
ct-cat-add = Añadir categoría …
ct-value = Valor
ct-pref = preferido
ct-remove = quitar
ct-unlock = Editar
ct-read-only = Compartido contigo solo para lectura · solo vista
ct-back = Volver al contacto nuevo
ct-vcf = Descargar vCard
ct-days-today = ¡hoy!
ct-days-in = { $n ->
    [one] dentro de { $n } día
   *[other] dentro de { $n } días
}
ct-turns = cumple { $n }
act-call = Llamar
act-sms = SMS
act-wa = WhatsApp
act-copy = Copiar
act-copied = copiado
act-mail = Escribir correo
act-open = Abrir en el navegador
act-chat = Abrir chat
act-goto = Ir al contacto
act-goto-missing = No hay ningún contacto con este nombre en la libreta de direcciones.
act-osm = OpenStreetMap
act-gmaps = Google Maps
kind-cell = Móvil
kind-home = Casa
kind-work = Trabajo
kind-fax = Fax
kind-other = Otro
url-website = Sitio web
url-mastodon = Mastodon
url-linkedin = LinkedIn
url-instagram = Instagram
url-other = Otro
rel-spouse = Cónyuge
rel-child = Hijo/a
rel-parent = Padre/madre
rel-sibling = Hermano/a
rel-friend = Amigo/a
rel-colleague = Compañero/a
rel-contact = Otro

## Task editor (shares its cards with the event editor, see templates/editor.html)
ed-card-general = General
ed-card-progress = Progreso
ed-start = Inicio
ed-due = Vencimiento
ed-percent = Progreso
ed-completed-at = Completada el
ed-tst-open = Pendiente
ed-tst-doing = En curso
ed-tst-done = Completada
ed-tst-cancelled = Cancelada
ed-view-pct = { $n } % hecho
ed-view-done = completada el { $at }
cat-scope-events = Eventos
cat-scope-tasks = Tareas

## Task views
tk-back = Mostrar completadas
tk-back-hint = Hasta cuándo se muestran las tareas completadas
tk-back-day = Hoy
tk-back-week = Esta semana
tk-back-month = Este mes
tk-back-quarter = Este trimestre
tk-back-year = Este año
tk-back-all = Sin límite
tk-v-groups = Grupos
tk-v-table = Tabla
tk-v-board = Tablero
tk-v-timeline = Cronología
tk-v-deck = Tarjetas
tk-v-history = Historial
tk-columns = Columnas
tk-col-created = Creada
set-views = Vistas
set-views-rules = { $n ->
    [one] { $n } regla
   *[other] { $n } reglas
}
set-views-year = Vista anual
set-views-vacation = Planificador de vacaciones
set-views-countdown = Muro de cuenta atrás
set-views-hint = Elige qué eventos destacan estas vistas. Una regla es una categoría, calendarios o ambos.
set-views-year-hint = Los eventos que coinciden con una regla colorean sus días en la vista anual, con un icono si quieres.
set-views-vacation-hint = Los eventos que coinciden con una regla cuentan como vacaciones. Se cuentan los días laborables sin festivos.
set-views-countdown-hint = Los eventos que coinciden con una regla aparecen con su icono en el muro de cuenta atrás, junto a cumpleaños y festivos.
privacy-views = Compartir reglas y vacaciones
privacy-views-hint = En Vistas eliges si las personas que ven tus calendarios pueden adoptar tus reglas y ver tus días de vacaciones.
err-views-rule = Una regla necesita una categoría o al menos un calendario.
err-views-too-many = Demasiadas reglas en una vista.
v-shared-vacations = Vacaciones de otros
v-shared-vacations-hint = Contado según los eventos que ves y los festivos de la región de cada persona.
set-days = { $n ->
    [one] { $n } día
   *[other] { $n } días
}
set-snaps = { $n ->
    [one] { $n } punto de ajuste
   *[other] { $n } puntos de ajuste
}
set-data = Datos
set-push-here = En este navegador
set-export-ics = Exportar (.ics)
set-export-vcf = Exportar (.vcf)
set-import = Importar …
set-new-calendar = Nuevo calendario
set-new-addressbook = Nueva libreta de direcciones
set-comp-event = Eventos
set-comp-todo = Tareas
set-comp-journal = Diario
set-rule = Regla
cat-count-task = { $n ->
    [one] { $n } tarea
   *[other] { $n } tareas
}
set-region = Región
set-regions-public = Festivos
set-regions-school = Vacaciones escolares
set-region-add = Añadir región
set-regions-none = Ninguna
set-regions-n = { $n } regiones
set-regions-public-hint = La primera región es la tuya: los días de vacaciones y los puentes se cuentan según ella. Los festivos que no rigen en todas las regiones llevan el código de sus regiones, p. ej. «Buß- und Bettag (SN)».
set-regions-school-hint = Las vacaciones que no rigen en todas las regiones llevan el código de sus regiones, p. ej. «Winterferien (BY)».
set-tz-default = Predeterminada ({ $tz })
set-colors = Colores
set-colors-hint = Aquí aparece cada elemento con un color. El selector ofrece exactamente estos colores, cada uno con el nombre de su origen; ＋ añade uno nuevo. El color de una categoría se cambia en su regla.
set-sources = Festivos: { $public } · Vacaciones escolares: { $school }
set-src-none = sin fuente
set-pick-search = Buscar

## server-rendered views (render.rs, more.rs, calendar.rs)
v-after = después
v-all-day = todo el día
v-at-start = al inicio
v-attachment = Adjunto
v-before = antes
v-birthdays-in-the-address-books = { $n ->
   *[other] cumpleaños en las libretas de direcciones
}
v-bridge-days = Puentes
v-busiest-weeks = Semanas más ocupadas
v-busy-weekend-days = { $n ->
    [one] día de fin de semana ocupado
   *[other] días de fin de semana ocupados
}
v-cancelled = Cancelado
v-coming-up = Próximamente
v-confidential = Confidencial
v-copy-address = Copiar dirección
v-copy-coordinates = Copiar coordenadas
v-counting-rule = Regla de cómputo:
v-daily = Cada día
v-day-off = día libre
v-days = { $n ->
    [one] día
   *[other] días
}
v-days-in-a-row = días seguidos
v-density = Densidad
v-shown-free = Se muestra como libre
v-entitlement-and-rule-in-the-settings = Días de vacaciones y reglas en Ajustes › Vistas.
v-evenings-booked-from-6-pm = { $n ->
    [one] tarde ocupada (desde las 18:00)
   *[other] tardes ocupadas (desde las 18:00)
}
v-n-events = { $n ->
    [one] { $n } evento
   *[other] { $n } eventos
}
v-events-per-calendar = Eventos por calendario
v-events-this-year = { $n ->
    [one] evento este año
   *[other] eventos este año
}
v-extended-by-a-holiday = { $n ->
    [one] alargado por un festivo
   *[other] alargados por un festivo
}
v-free = libre
v-free-weekends = { $n ->
    [one] fin de semana libre
   *[other] fines de semana libres
}
v-high-priority = Prioridad alta
v-holidays = Festivos
v-just-passed = Recién pasado
v-last = último
v-load-per-week = Carga por semana
v-long-weekend = fin de semana largo
v-low-priority = Prioridad baja
v-medium-priority = Prioridad media
v-monthly = Cada mes
v-more = más
v-new-year = Año nuevo
v-no-bridge-days-this-year = No hay puentes este año.
v-no-events = Sin eventos
v-new-event = Nuevo evento
v-no-events-on-this-day = No hay eventos este día.
v-not-congratulated-yet = ¿aún no has felicitado?
v-over = terminado
v-planned = { $n ->
    [one] planificado
   *[other] planificados
}
v-print-ctrl-p = Imprimir: Ctrl+P
v-private = Privado
v-public-holiday = Festivo
v-recurring = Periódico
v-remaining-of = { $n ->
    [one] restante de
   *[other] restantes de
}
v-school-holidays = Vacaciones escolares
v-tentative = Provisional
v-today = Hoy
v-top-right-on-mondays = arriba a la derecha los lunes
v-trips = { $n ->
    [one] viaje
   *[other] viajes
}
v-up-to-30-days = hasta 30 días
v-vacation = Vacaciones
v-vacation-days-planned = { $n ->
    [one] día de vacaciones planificado
   *[other] días de vacaciones planificados
}
v-was = fue
v-week-abbr = Sem.
v-weekend = Fin de semana
v-weekends = Fines de semana
v-weekly = Cada semana
v-year-planner = Planificador anual
v-yearly = Cada año
mon-1 = enero
mon-2 = febrero
mon-3 = marzo
mon-4 = abril
mon-5 = mayo
mon-6 = junio
mon-7 = julio
mon-8 = agosto
mon-9 = septiembre
mon-10 = octubre
mon-11 = noviembre
mon-12 = diciembre
dow-1 = lun
dow-2 = mar
dow-3 = mié
dow-4 = jue
dow-5 = vie
dow-6 = sáb
dow-7 = dom
dowl-1 = lunes
dowl-2 = martes
dowl-3 = miércoles
dowl-4 = jueves
dowl-5 = viernes
dowl-6 = sábado
dowl-7 = domingo
date-long = { $dow }, { $day } de { $month }
date-dm = { $d }/{ $m }
date-fmt = %d/%m/%Y
date-day-title = { $day } de { $month } de { $year }
date-week = Semana { $week } { $year }
date-week-short = S{ $week }
v-rr-every-days = Cada { $n } días
v-rr-every-weeks = Cada { $n } semanas
v-rr-every-months = Cada { $n } meses
v-rr-every-years = Cada { $n } años
v-rr-on-days = los { $days }
v-rr-ordinal = { $n }.º
v-rr-on-nth = el { $which } { $day }
v-rr-on-monthday = el día { $d }
v-rr-on-date = el { $d } de { $month }
v-rr-in-month = en { $month }
v-rr-count = { $n ->
    [one] { $n } vez
   *[other] { $n } veces
}
v-rr-until = hasta el { $date }
v-n-days = { $n ->
    [one] { $n } día
   *[other] { $n } días
}
v-n-hours = { $n ->
    [one] { $n } hora
   *[other] { $n } horas
}
v-n-minutes = { $n ->
    [one] { $n } minuto
   *[other] { $n } minutos
}

## app.js (shipped as JSON by layout.html; placeholders are %name, not Fluent variables)
js-yes = Sí
js-no = No
js-discard-ask = ¿Seguro que quieres cancelar y descartar los cambios?
js-close = Cerrar
js-nocal-ro = Todos tus calendarios son de solo lectura: no se pueden crear eventos nuevos en ellos. Crea tu propio calendario en los ajustes.
js-nocal-none = Todavía no tienes ningún calendario para eventos. Crea uno en los ajustes.
js-nocal-go = Crear un calendario
js-copied = Copiado.
js-copy-failed = No se pudo copiar. La contraseña se muestra ahora para copiarla a mano.
js-ok = Aceptar
js-io-pw-failed = No se pudo crear la contraseña. Inténtalo de nuevo o vuelve a escanear el código.
js-req-offline = Sin conexión con el servidor.
js-req-offline-bar = Sin conexión: ahora no se pueden guardar los cambios.
js-req-auth = La sesión ha caducado.
js-req-forbidden = No tienes permiso para hacer eso.
js-req-notfound = No encontrado: quizá se eliminó en otro lugar.
js-req-conflict = Modificado en otro lugar mientras tanto.
js-req-invalid = No se aceptó la entrada.
js-req-busy = El servidor está ocupado: inténtalo de nuevo en un momento.
js-req-server = El servidor informó de un error: inténtalo de nuevo más tarde.
js-req-conflict-ask = Esto se modificó en otro lugar mientras tanto. ¿Guardar tu versión encima o cargar la otra? (Esc: seguir editando)
js-req-mine = Guardar mi versión
js-req-theirs = Cargar la otra (descartar mis cambios)
js-req-vis-shortened = Después solo verás esto abreviado (la compartición no muestra este nivel completo). ¿Guardar de todos modos?
js-req-vis-gone = Después ya no verás esto (la compartición no muestra este nivel). ¿Guardar de todos modos?
js-req-vis-save = Guardar de todos modos
js-req-vis-back = Volver a editar
js-req-alarms = Tus recordatorios no se guardan en este calendario compartido: solo guarda los de su propietario. ¿Guardar de todos modos?
js-req-series-lost = { $n ->
    [one] Con la nueva repetición se pierde %n evento cambiado por separado. ¿Guardar de todos modos?
   *[other] Con la nueva repetición se pierden %n eventos cambiados por separado. ¿Guardar de todos modos?
}
js-req-restored = Tus cambios sin guardar de antes de iniciar sesión han vuelto: revísalos y guárdalos.
js-req-copy = No se pudo copiar al portapapeles.
js-week = Semana %w %y
js-week-short = S%w
js-cal-move-ask = ¿Mover «%t» del %a al %b?
js-cal-move-series = «%t» es un evento recurrente. ¿Moverlo del %a al %b?
js-cal-move-one = Solo este evento
js-cal-move-all = Toda la serie
js-cal-move-yes = Mover
js-cal-move-no = Cancelar
js-ed-suggNone = Sin sugerencias
js-ed-saved = guardado
js-ed-err = Error
js-ed-del = ¿Eliminar este evento?
js-ed-del-one = ¿Eliminar este evento? Los demás eventos de la serie se quedan.
js-ed-series-edit = «%t» es un evento periódico. ¿Qué quieres editar?
js-ed-series-del = «%t» es un evento periódico. ¿Qué quieres eliminar?
js-ed-series-ask = Evento periódico: al editar o eliminar eliges solo este evento, este y todos los siguientes, o toda la serie.
js-ed-occ-hint = Una repetición de una serie: los cambios solo afectan a este evento.
js-ed-scope-following = Este y todos los siguientes
js-ed-following-hint = Este evento y todos los siguientes: la serie se divide aquí; los eventos anteriores quedan como están.
js-ed-del-following = ¿Eliminar este evento y todos los siguientes? Los eventos anteriores de la serie se quedan.
js-ed-delRule = ¿Eliminar esta regla? Los eventos conservan sus valores.
js-ed-series = Es un evento periódico; se modifica toda la serie.
js-ed-newEv = Nuevo evento
js-ed-newTask = Nueva tarea
js-ed-editEv = Editar evento
js-ed-conflict = Modificado en otro lugar: vuelve a cargar.
js-ed-copied = Copiado
js-ed-delTask = ¿Eliminar esta tarea?
js-search-jump = Ir a
js-search-ev = Eventos
js-search-ct = Contactos
js-search-tk = Tareas
js-search-none = No se ha encontrado nada
js-ct-del = ¿Eliminar este contacto?
js-ct-err = Error
js-ct-phone = Teléfono
js-ct-email = Correo
js-ct-create = Crear contacto
js-ct-save = Guardar
js-ct-reset = Restablecer
js-ct-cancel = Cancelar
js-ct-delete = Eliminar
js-ctsort-given = Nombre
js-ctsort-family = Apellido
js-ctsort-bday = Cumpleaños
js-ctsort-email = Correo
js-ctsort-none = Sin dato
js-sort-due = Vencimiento
js-sort-done = Completada el
js-sort-prio = Prioridad
js-sort-pct = Progreso
js-sort-title = Título
js-sort-cal = Calendario
js-sort-created = Creada
js-set-err = Error
js-set-active = Activo en este dispositivo.
js-set-denied = Las notificaciones se han bloqueado en el navegador.
js-set-unsupported = Este navegador no admite notificaciones Push.
js-set-imported = { $n ->
    [one] %n objeto importado.
   *[other] %n objetos importados.
}
js-set-refused = { $n ->
    [one] %n elemento omitido: el compartido no lo acepta.
   *[other] %n elementos omitidos: el compartido no los acepta.
}
js-set-alarms-dropped = { $n ->
    [one] Los recordatorios de %n entrada no se adoptaron: en un calendario compartido solo valen los de su propietario.
   *[other] Los recordatorios de %n entradas no se adoptaron: en un calendario compartido solo valen los de su propietario.
}
js-set-skipped = { $n ->
    [one] %n entrada omitida: el servidor no puede leerla.
   *[other] %n entradas omitidas: el servidor no puede leerlas.
}
js-tk-open = Pendiente
js-tk-doing = En curso
js-tk-done = Completada
js-tk-cancelled = Cancelada
js-tk-nodate = Sin fecha
js-tk-overdue = Vencidas
js-tk-today = Hoy
js-tk-week = Esta semana
js-tk-later = Más adelante
js-tk-del = ¿Eliminar esta tarea?
js-tk-err = Error
js-tk-sort = Ordenar
js-tk-askDone = ¿Marcar «%t» como completada?
js-tk-yes = Sí
js-tk-no = No
js-tk-asc = Ascendente
js-tk-desc = Descendente
js-tk-done_at = completada
js-tk-due = vence
js-tk-wasdue = vencía
js-tk-empty = Aquí no hay nada.
js-tk-prio = Prioridad
js-tk-pct = % hecho
js-tk-count = de
js-tk-keys = J/K navegar · Espacio completa · E edita
js-tk-hist = más oscuro = más completadas
js-tk-histNone = Ese día no se completó nada.
js-tk-nodateBox = Sin fecha
js-tk-loading = cargando …
js-tk-start = Inicio
js-tk-cats = Categorías
js-tk-edit = Editar
js-pick-country = País
js-pick-tz = Zona horaria
js-pick-whole = Todo el país
js-pick-all = Todo %name
js-pick-default = Predeterminada (%tz)
js-pick-none = No se ha encontrado nada
js-region-remove = Quitar
js-region-first = Convertirla en tu región
js-region-own = Tuya
js-regions-none = Ninguna
js-regions-n = %n regiones
js-snp-min = %n min
js-snp-h = %n h
js-snp-d = { $n ->
    [one] %n día
   *[other] %n días
}
js-snp-w = { $n ->
    [one] %n semana
   *[other] %n semanas
}
js-snp-u-min = min
js-snp-u-h = h
js-snp-u-d = días
js-snp-u-w = semanas
js-snp-start = antes del inicio
js-snp-end = antes del final
js-snp-begin = Inicio
js-snp-finish = Final
js-snp-change = Cambiar
js-snp-remove = Quitar
js-snp-close = Cerrar
js-snp-add = Añadir %what
js-snp-amount = Cantidad
js-snp-bad = Introduce un número mayor que 0
js-snp-max = Como máximo 366 días
js-snp-dup = Este punto de ajuste ya existe
js-snp-last = Debe quedar un punto antes del inicio
js-snaps-n = { $n ->
    [one] %n punto de ajuste
   *[other] %n puntos de ajuste
}
js-imp-file = Archivo «%file»
js-imp-ev = { $n ->
    [one] %n evento
   *[other] %n eventos
}
js-imp-td = { $n ->
    [one] %n tarea
   *[other] %n tareas
}
js-imp-jr = { $n ->
    [one] %n entrada de diario
   *[other] %n entradas de diario
}
js-imp-taken = del archivo: %what
js-imp-f-name = nombre
js-imp-f-desc = descripción
js-imp-f-color = color
js-imp-f-tz = zona horaria
js-imp-empty = El archivo no contiene eventos, tareas ni entradas de diario.
js-imp-other = Elegir otro archivo …
js-imp-in-file = Incluido en el archivo
js-imp-busy = Importando …
js-imp-done = { $count ->
    [one] «%title» creado · %count entrada importada
   *[other] «%title» creado · %count entradas importadas
}
js-imp-ct = { $n ->
    [one] %n contacto
   *[other] %n contactos
}
js-imp-gr = { $n ->
    [one] %n grupo
   *[other] %n grupos
}
js-imp-ab-empty = El archivo no contiene contactos.
js-vw-rules = { $n ->
    [one] %n regla
   *[other] %n reglas
}
js-vw-days-n = { $n ->
    [one] %n día de vacaciones
   *[other] %n días de vacaciones
}
js-vw-cal-gone = El calendario ya no existe
js-vw-cat = Categoría %c
js-vw-cats = Categorías %c
js-vw-q = «%c»
js-vw-cats-none = ninguna categoría elegida
js-vw-categories = Categorías
js-vw-cat-any-short = Cualquiera
js-vw-cat-new = Otra categoría …
js-vw-cat-any = cualquier categoría
js-vw-cals-all = Todos tus calendarios propios
js-vw-cals-theirs = todos los calendarios compartidos
js-vw-cals-pick = Selección
js-vw-cals-none = ningún calendario elegido
js-vw-name = Nombre
js-vw-optional = opcional
js-vw-calendars = Calendarios
js-vw-color = Color
js-vw-color-mine = Tu color
js-vw-icon = Icono
js-vw-icon-none = Sin icono
js-vw-icon-mine = Tu icono
js-vw-invalid = Elige una categoría o al menos un calendario; si no, no se guarda.
js-vw-done = Listo
js-vw-days = Días de vacaciones al año
js-vw-own = Tus reglas
js-vw-new = Nueva regla
js-vw-up = Subir
js-vw-none = Aún no hay reglas.
js-vw-add = Añadir regla
js-vw-first-wins = Si un evento coincide con varias reglas, se aplica la de más arriba y después las adoptadas.
js-vw-share = Compartir
js-vw-share-rules = Las personas que ven tus calendarios pueden adoptar estas reglas
js-vw-share-vac = Las personas que ven tus calendarios ven tus días de vacaciones y reglas
js-vw-share-hint = Las reglas compartidas solo afectan a tus calendarios que esa persona ya ve. Puede cambiar colores e iconos para sí misma.
js-vw-share-hint-vac = La persona ve tus días de vacaciones y las vacaciones de los calendarios tuyos que ya ve.
js-vw-from-others = Compartido por otros
js-vw-others-none = Nadie comparte reglas para esto contigo.
js-vw-others-nobody = Nadie comparte calendarios contigo.
js-vw-others-hint = Las reglas adoptadas solo afectan a los calendarios de esa persona que ves. Tu elección de color e icono es solo tuya.
js-vw-others-hint-vac = Sus vacaciones aparecen en una fila propia del planificador, contadas según los eventos que ves.
js-vw-adopt = Adoptar «%what»
js-vw-del-ask = ¿Eliminar la regla «%what»?
js-vw-ico-luggage = Maleta
js-vw-ico-palm = Palmera
js-vw-ico-plane = Avión
js-vw-ico-party = Fiesta
js-vw-ico-cake = Tarta
js-vw-ico-star = Estrella
js-vw-ico-heart = Corazón
js-vw-ico-gift = Regalo
js-vw-ico-house = Casa
js-vw-ico-car = Coche
js-vw-ico-briefcase = Maletín
js-vw-ico-grad = Escuela
js-vw-ico-sun = Sol
js-vw-ico-sofa = Sofá
js-vw-ico-flag = Bandera
js-vw-ico-users = Personas
js-vw-ico-dumbbell = Deporte
js-vw-ico-music = Música
js-vw-ico-stethoscope = Médico
js-vw-ico-pin = Lugar
js-vw-ico-globe = Mundo
js-color-k-calendar = Calendario
js-color-k-addressbook = Libreta de direcciones
js-color-k-event = Evento
js-color-k-task = Tarea
js-color-k-category = Categoría
js-color-k-category-task = Categoría de tareas
js-color-k-holiday = Festivos
js-color-k-school = Vacaciones escolares
js-color-src = %kind «%name»
js-color-more = { $n ->
   *[other] + %n más
}
js-color-count = { $n ->
    [one] %n entrada
   *[other] %n entradas
}
js-color-changed = Recoloreados: %n.
js-color-recolor-event = Eventos existentes de la categoría «%cat» con el color antiguo: %n. ¿Darles el color nuevo?
js-color-recolor-task = Tareas existentes de la categoría «%cat» con el color antiguo: %n. ¿Darles el color nuevo?
js-color-recolor-yes = Recolorear
js-color-recolor-no = Solo la regla
js-color-recolored = Recoloreados: %n.
js-color-std = Predeterminado
js-color-own = Color propio
js-color-ro = suscrito, solo lectura
js-color-in-rule = Definido en la regla
js-color-current = Color actual
js-color-add = Nuevo color …
js-color-inherit-cal = Como el calendario – %cal
js-color-inherited = Heredado: %src
js-color-del = Eliminar el color propio
js-color-del-to = Eliminar el color propio – después: %src
js-color-edit = Cambiar el color
js-color-parents = color de la categoría o del calendario
js-color-del-q-event = { $n ->
    [one] ¿Eliminar el color propio de «%name»?
   *[other] ¿Eliminar el color propio de %n eventos «%name»?
}
js-color-del-q-task = { $n ->
    [one] ¿Eliminar el color propio de «%name»?
   *[other] ¿Eliminar el color propio de %n tareas «%name»?
}
js-color-del-then = Después se aplica: %src.
js-color-del-seen = Las demás personas que usan este calendario también ven el cambio.
js-color-del-yes = Eliminar
js-color-pv-allday = Todo el día
js-color-on-light = sobre claro %r : 1
js-color-on-dark = sobre oscuro %r : 1
js-color-new = Nuevo color
js-color-for = para %what
js-color-tab-fan = Muestrario
js-color-tab-field = Campo y controles
js-color-close = Cerrar
js-color-apply = Aplicar
js-color-dist = Distancia a los colores en uso
js-color-same = Casi igual que %src.
js-color-take = Usar ese
js-color-near = difícil de distinguir
js-color-similar = parecido
js-color-prev = Carta anterior
js-color-next = Carta siguiente
js-color-fan-tone = %fam · tono %n de 5
js-color-fan-near = Tono más cercano: %fam %n
js-color-text = Color como texto
js-color-dice = Color aleatorio y legible
js-color-sugg = Sugerencias
js-color-bad = No es un color – p. ej. #2f6fed, tomato o rgb(20 120 200)
js-color-m-simple = Sencillo
js-color-m-rgb = RGB
js-color-m-oklch = OKLCH
js-color-hue = Tono
js-color-sat = Saturación
js-color-light = Luminosidad
js-color-chroma = Croma
js-color-red = Rojo
js-color-green = Verde
js-color-blue = Azul
js-color-fam-red = Rojo
js-color-fam-coral = Coral
js-color-fam-orange = Naranja
js-color-fam-mustard = Mostaza
js-color-fam-lime = Lima
js-color-fam-green = Verde
js-color-fam-teal = Petróleo
js-color-fam-sky = Cielo
js-color-fam-blue = Azul
js-color-fam-indigo = Índigo
js-color-fam-violet = Violeta
js-color-fam-berry = Baya
js-color-fam-earth = Tierra
js-color-fam-slate = Pizarra
js-color-g-calendar = Calendarios
js-color-g-addressbook = Libretas de direcciones
js-color-g-holiday = Festivos y vacaciones
js-color-g-category = Categorías · eventos
js-color-g-category-task = Categorías · tareas
js-color-g-event = Eventos con color propio
js-color-g-task = Tareas con color propio
js-color-g-offer = { $n ->
    [one] En el selector · %n color
   *[other] En el selector · %n colores
}
js-cfo-block-event = Calendario y eventos
js-cfo-block-task = Tareas
js-cfo-btn = Optimizar colores
js-cfo-title = Optimizar colores
js-cfo-sub-event = Calendarios, eventos, sus categorías, festivos y vacaciones: todo lo que la vista de calendario muestra junto
js-cfo-sub-task = Tareas y sus categorías: los colores de los calendarios se quedan como están
js-cfo-scope = Alcance
js-cfo-rec = recomendado
js-cfo-l0 = Prudente
js-cfo-l0-text = Solo las entradas con el mismo título exacto y los eventos de una misma categoría reciben un color común: el más usado entre ellos. No se separa nada.
js-cfo-l1 = Ordenar
js-cfo-l1-text = También van juntos los títulos con la misma raíz («Vacación», «Vacaciones») y las abreviaturas («GD» para «Guardia»). Los colores casi iguales de cosas distintas se separan.
js-cfo-l2 = Estructurar
js-cfo-l2-text = La categoría, el calendario y los festivos marcan el color de su familia, ya no la mayoría. Se separa lo que apenas se distingue.
js-cfo-l3 = Equilibrado
js-cfo-l3-text = Como «Estructurar», pero también se separa lo que solo se parece. Menos colores y todos fáciles de distinguir.
js-cfo-l4 = A fondo
js-cfo-l4-text = También las series de títulos como «Proyecto: …» forman una familia, salvo que dos categorías lo impidan. Se separa con generosidad.
js-cfo-l5 = Paleta nueva
js-cfo-l5-text = Todo lo de «A fondo», y cada familia recibe un color nuevo de paletas profesionales (Apple, Google Calendar), lo más separados posible. Solo los calendarios, los festivos y las vacaciones conservan el suyo. Es lo que más cambia.
js-cfo-m-colors = Colores %a → %b
js-cfo-m-similar = Demasiado parecidos %a → %b
js-cfo-m-changes = Cambios: %n
js-cfo-manual = Cambiado por ti: %n
js-cfo-discard = descartar todo
js-cfo-h-now = Elementos hoy
js-cfo-h-act = Acción
js-cfo-h-after = Color después
js-cfo-help = A la izquierda, arrastra un elemento por su asa ⠿ hacia arriba o abajo: sobre otra acción = igualarlo allí, sobre un separador entre dos acciones = su propia acción «Separar». ⊘ excluye un elemento. Toca un color a la derecha para elegirlo tú. La caja del medio omite toda una acción.
js-cfo-empty = En este nivel no hay nada que mejorar.
js-cfo-empty-hint = Mueve el control a la derecha para ver más sugerencias.
js-cfo-t-unify = Igualar
js-cfo-t-separate = Separar
js-cfo-t-repaint = Color nuevo
js-cfo-tag-split = separado por ti
js-cfo-tag-moved = cambiado por ti
js-cfo-tag-pin = tu color
js-cfo-man-moved = movido
js-cfo-man-split = separado
js-cfo-on = ✓ Cambios: %n
js-cfo-none = ✓ nada que cambiar
js-cfo-off = omitida: tocar
js-cfo-off-t = Omitir esta acción
js-cfo-on-t = Volver a hacer esta acción
js-cfo-why-pin = elegido por ti
js-cfo-why-split = separado por ti
js-cfo-why-std = color predeterminado (%kind)
js-cfo-why-cal = color del calendario «%name»
js-cfo-why-cat = color de la categoría «%name»
js-cfo-why-most = color más usado (%n×)
js-cfo-why-pal = color de paleta, lejos de los demás
js-cfo-why-same = color nuevo: el anterior es el mismo que el de «%other»
js-cfo-why-near = color nuevo: el anterior apenas se distingue de «%other» (%d)
js-cfo-why-none = todo excluido
js-cfo-excl-state = excluido, se queda así
js-cfo-ro = suscrito, solo lectura
js-cfo-stay = ya tiene el color
js-cfo-grip = Arrastrar hacia arriba o abajo
js-cfo-unmove = Volver a su sitio
js-cfo-excl = No cambiar este elemento
js-cfo-incl = incluir
js-cfo-incl-t = Volver a incluir
js-cfo-entries = Entradas: %n
js-cfo-new = nuevo
js-cfo-edit = cambiar
js-cfo-unpin = Restaurar la sugerencia
js-cfo-pick = Elegir otro color
js-cfo-drop-join = Soltar: igualar aquí
js-cfo-drop-split = Soltar: su propia acción «Separar»
js-cfo-n-moved = Por tu color para «%a», «%b» recibe un color nuevo.
js-cfo-n-same = Tu color para «%a» es el mismo que el de «%b».
js-cfo-n-near = Tu color para «%a» apenas se distingue de «%b» (distancia %d).
js-cfo-n-both = Has elegido ambos colores tú.
js-cfo-n-cal = Los colores de los calendarios no ceden: elige otro color.
js-cfo-n-hol = Los colores de festivos y vacaciones se mantienen: elige otro color.
js-cfo-n-fixed = Este color se queda como está.
js-cfo-n-full = Ya no queda sitio para apartarse.
js-cfo-n-excl = (excluido)
js-cfo-n-light = Tu color para «%a» apenas se ve sobre fondo claro.
js-cfo-n-dark = Tu color para «%a» apenas se ve sobre fondo oscuro.
js-cfo-n-cats = Las categorías %list compartirán un color.
# a quoted text in this language's marks (search hits, reminder text, colour notes)
js-quoted = «%t»
js-cfo-n-cal-event = Esto también cambia el color del calendario «%a» en la página de tareas.
js-cfo-n-cal-task = Esto también cambia el color del calendario «%a» en la vista de calendario.
js-cfo-ask-level = Cambiado a mano: %n (colores elegidos, elementos movidos o excluidos). Con el alcance «%level» todo se recalcula y estos cambios se pierden.
js-cfo-ask-yes = Descartar y cambiar
js-cfo-ask-discard = ¿Descartar todos los cambios que hiciste a mano?
js-cfo-discard-yes = Descartar
js-cfo-apply = Aplicar
js-cfo-failed = Sin cambiar: %n.

# top-bar search: help, history, all results
search-help = Ayuda de búsqueda
search-help-words = Más términos acotan la búsqueda.
search-or = o
search-help-scope = Buscar solo eventos, contactos o tareas:
search-help-cat = Buscar por categoría (eventos de todos los años):
search-help-cat-space = con espacios:
search-help-cat-ex = Trabajo
search-help-cat-ex2 = Equipo Este
search-scope-ev = evento
search-scope-ct = contacto
search-scope-tk = tarea
search-help-date = Una fecha como «15/3», «marzo 2027» o «2027» salta allí.
search-help-all = La vista previa muestra solo los mejores resultados; Intro en el campo los muestra todos. Allí el periodo puede ampliarse de ±2 años a todos los años.
search-help-hist = Las búsquedas van al historial (Ajustes → Búsqueda); Tab lleva la sugerencia gris al campo.
search-key-focus = campo de búsqueda
search-key-move = elegir
search-key-open = abrir / todos
search-key-tab = ir a la sugerencia
search-key-esc = cerrar
set-search = Búsqueda
set-search-off = No guardar
set-search-forever = Ilimitado
set-search-year = 1 año
set-search-hist = Historial de búsqueda
set-search-keep = Conservar
set-search-hint = Una búsqueda entra en el historial en cuanto abres un resultado, pides todos los resultados o editas varios de ellos. Un clic en ella, o Tab, la lleva al campo de búsqueda. Las entradas más antiguas se borran tras el tiempo elegido.
set-search-entries = Entradas
set-search-clear = Borrar historial
set-search-empty = Aún no hay búsquedas guardadas.
set-search-rm = Quitar
set-search-uses = buscado { $n }×
set-search-clear-ask = ¿Borrar todo el historial de búsqueda?
js-search-all = Detalles / Todos los resultados
js-search-of = %n de %total
js-search-hist = Historial
js-search-histRm = Quitar del historial
js-search-dlg = Todos los resultados
js-search-tabAll = Todos
js-search-close = Cerrar
js-search-keys = ↑ ↓ elegir · Intro abrir · Esc cerrar
js-search-span = Periodo
js-search-span2 = ±2 años
js-search-spanAll = Todos los años
js-cat-search = Mostrar en la búsqueda
js-cat-rename = Renombrar
js-cat-rule-new = Crear regla
js-cat-rule-edit = Editar regla
js-cat-delete = Eliminar
js-cat-q-event = evento: category:%cat
js-cat-q-task = tarea: category:%cat
js-cat-rename-q = Nuevo nombre para «%cat»:
js-cat-cancel = Cancelar
js-cat-new = Crear
js-cat-new-q = Nombre de la nueva categoría:
js-cat-merge = «%to» ya existe. ¿Unir «%cat» y «%to» en una sola categoría?
js-cat-existing = existente
js-cat-create = crear «%name»
js-cat-merge-yes = Unir
js-cat-delete-q-event = { $n ->
    [one] ¿Eliminar la categoría «%cat» y quitarla de %n evento?
   *[other] ¿Eliminar la categoría «%cat» y quitarla de %n eventos?
}
js-cat-delete-q-task = { $n ->
    [one] ¿Eliminar la categoría «%cat» y quitarla de %n tarea?
   *[other] ¿Eliminar la categoría «%cat» y quitarla de %n tareas?
}
js-cat-delete-q-empty = ¿Eliminar la categoría «%cat» y su regla?
js-cat-done-event = { $n ->
    [one] %n evento cambiado. Se puede deshacer en el historial.
   *[other] %n eventos cambiados. Se puede deshacer en el historial.
}
js-cat-done-task = { $n ->
    [one] %n tarea cambiada. Se puede deshacer en el historial.
   *[other] %n tareas cambiadas. Se puede deshacer en el historial.
}
js-cat-skipped = { $n ->
    [one] %n entrada de un calendario ajeno o de solo lectura queda sin cambios.
   *[other] %n entradas de calendarios ajenos o de solo lectura quedan sin cambios.
}
js-cat-failed = { $n ->
    [one] %n entrada no se pudo cambiar.
   *[other] %n entradas no se pudieron cambiar.
}
js-cp-own = calendario propio
js-cp-group = grupo %by
js-cp-write = compartido por %by · %by ve el cambio
js-cp-read = solo lectura · queda sin cambios
js-cp-cals = Calendarios
js-cp-affects = Reglas o vistas de %names usan esta categoría y dejarán de aplicarse allí.
js-cp-affects-more = { $n ->
    [one] Pueden verse afectadas reglas o vistas de una persona más.
   *[other] Pueden verse afectadas reglas o vistas de %n personas más.
}
js-cp-noundo = Los cambios en calendarios de %names no se pueden deshacer desde tu historial.
js-cp-views = Reglas de las vistas
js-cp-view-year = Vista anual: %rule
js-cp-view-countdown = Muro de cuenta atrás: %rule
js-cp-view-vacation = Planificador de vacaciones: %rule
js-cp-view-drop = la regla se elimina
js-cp-view-keep = solo se quita «%cat», la regla sigue para: %others
js-cp-views-follow = Estas reglas de vista se adaptan: %rules.
js-cp-view-stay = la regla no cambia
js-cp-views-noundo = El cambio en las reglas de las vistas no se puede deshacer.
js-cat-gone = Categoría eliminada.
js-cat-renamed = Categoría renombrada.
js-cat-rename-where = Renombrar «%cat»: ¿en qué calendarios?
js-cat-delete-where = Quitar «%cat»: ¿de qué calendarios?
js-cat-rename-to = Nombre nuevo
js-cat-rest = { $n ->
    [one] %n entrada conserva el nombre anterior.
   *[other] %n entradas conservan el nombre anterior.
}
js-cat-sec-own = Propias
js-cat-sec-write = Compartidas (escritura)
js-cat-sec-read = Solo lectura
js-cat-conflict = Dos grafías con reglas distintas: guarda la regla para conservar una.
js-cat-others = Otra regla:
js-cat-adopt-q = ¿Adoptar la regla de %who para «%cat»?
js-cat-adopt-yes = Adoptar
js-cat-adopt-mine = Tu regla
js-cat-adopt-theirs = Regla de %who
js-cat-adopt-none = ninguna
js-cat-adopted = Regla de %who adoptada.
js-undo = Deshacer
js-rx-lock = bloqueo
js-rx-default = plantilla
js-rx-title = Título
js-rx-allday = Todo el día
js-rx-color = Color
js-rx-where = Lugar
js-rx-alarm = Recordatorio
js-rx-min = { $n ->
    [one] %n minuto antes
   *[other] %n minutos antes
}
js-rx-repeat = Repetición
js-rx-status = Estado
js-rx-transp = Mostrar como
js-rx-class = Visibilidad
js-rx-priority = Prioridad
js-rx-link = Enlace
js-ct-shared-lock = el bloqueo no se aplica aquí: calendario compartido
js-ct-lock-own = Los bloqueos se aplican en tus propios calendarios y en los de tus grupos. En los calendarios compartidos solo rellenan de antemano las entradas nuevas.
js-vw-cat-unused = Ningún evento lleva ya esta categoría.
js-search-only = Solo %what
js-search-series = %n eventos
js-search-why = Encontrado en
js-search-f-title = Título
js-search-f-location = Lugar
js-search-f-cats = Categoría
js-search-f-person = Persona
js-search-f-email = Correo
js-search-f-link = Enlace
js-search-f-note = Nota
js-search-f-related = Vinculado
js-search-f-status = Estado
js-search-f-geo = Coordenadas
js-search-f-coll = Colección
js-search-f-name = Nombre
js-search-f-org = Organización
js-search-f-job = Cargo
js-search-f-affix = Complemento del nombre
js-search-f-im = Mensajería
js-search-f-address = Dirección
js-search-f-web = Sitio web
js-search-f-rel = Relación
js-search-f-phone = Teléfono
js-search-f-bday = Cumpleaños
js-search-f-anniv = Aniversario
js-search-f-date = Fecha
js-search-f-due = Vence
js-search-f-start = Inicio
js-search-f-done = Hecho el
js-search-k-word = palabra completa
js-search-k-prefix = inicio de palabra
js-search-k-joined = escrito junto
js-search-k-chain = inicios de palabras
js-search-k-inside = dentro de una palabra
js-search-k-gaps = letras omitidas
js-search-k-typo = parecido a «%m»
js-search-k-phone = dígitos
js-search-k-date = fecha

# first start (js/onboarding/*.js): the overview and the hints that lead to each setting
js-onb-start-title = Primeros pasos
js-onb-go-settings = Antes de poder usar PractiCal faltan todavía algunos ajustes.
js-onb-go-settings-b = Pulsa en cualquier momento este engranaje para llegar a los ajustes del programa.
js-onb-back = Volver a todos los ajustes.
js-onb-back-b = Aquí no queda nada abierto. El siguiente punto está un nivel más arriba.
js-onb-tz-title = Zona horaria
js-onb-tz-row = Definir tu zona horaria local.
js-onb-tz-row-b = Así las horas de las citas del calendario se ajustan a tu hora local.
js-onb-tz-act = Propuesta: %tz
js-onb-tz-act-b = Busca tu zona en la lista, o confirma la propuesta. Después cada cita sin zona propia se calculará con ella.
js-onb-regions-title = Festivos
js-onb-regions-row = Ajustar la región de los festivos mostrados.
js-onb-regions-none = No mostrar festivos
js-onb-tz-keep = Mantener la propuesta
js-onb-regions-row-b = Elige tu región para que el calendario dibuje los festivos. Sin región no aparecen.
js-onb-regions-add = Ampliar los festivos mostrados en el calendario.
js-onb-regions-add-b = Puedes añadir varias, si quieres ver los festivos de más de una región.
js-onb-school-title = Vacaciones escolares
js-onb-school-row = Ajustar la región de las vacaciones escolares mostradas.
js-onb-school-row-b = Elige la región cuyas vacaciones quieres ver — puede ser distinta de la de los festivos. Sin región no se muestra ningún periodo de vacaciones.
js-onb-school-none = No mostrar vacaciones escolares
js-onb-done-title = Todo configurado
js-onb-done-body = Todos los ajustes básicos están hechos. Encontrarás cada uno donde te lo mostré.
js-onb-done-go = Empecemos
js-onb-school-add = Ampliar las vacaciones mostradas en el calendario.
js-onb-school-add-b = Aquí también puede ser más de una, si quieres ver las vacaciones de varias regiones.
js-onb-either = { $n ->
    [one] Un camino está marcado.
   *[other] Los %n caminos están marcados: toma el que te convenga.
}
js-onb-calendar-title = Calendario
js-onb-calendar-row = Crear o importar calendarios y libretas de direcciones.
js-onb-calendar-row-b = Todavía no hay ninguno — y sin calendario no hay donde crear una cita.
js-onb-calendar-ways = Tres caminos hacia un calendario.
js-onb-calendar-ways-b = Crear uno si empiezas de cero. Importar si dejas atrás tu antigua aplicación de calendario: los eventos se mudan una vez. Sincronizar si quieres seguir usándola en paralelo: entonces los dos lados se mantienen juntos.
js-onb-addressbook-title = Libreta de direcciones
js-onb-addressbook-row = Crear o importar calendarios y libretas de direcciones.
js-onb-addressbook-row-b = Para los contactos aún falta una libreta de direcciones — sin ella no hay donde crear un contacto.
js-onb-addressbook-ways = Tres caminos hacia una libreta de direcciones.
js-onb-addressbook-ways-b = Crear una si empiezas de cero. Importar si dejas atrás tu antigua aplicación de contactos: los contactos se mudan una vez. Sincronizar si quieres seguir usándola en paralelo.
js-onb-name = Dale un nombre.
js-onb-name-b = El nombre aparecerá en la lista y en cada dispositivo. Color y componentes vienen rellenos.
js-onb-make = Todos los campos vienen rellenos con valores por omisión.
js-onb-make-b = Puedes cambiar todo, o crearlo y ajustarlo más tarde.
js-onb-import = Elige el archivo e impórtalo.
js-onb-import-b = La colección se crea a partir del archivo; puedes renombrarla después.

## change history (/history): values and labels (domain::history_text), placeholders %name
hx-unit-min = min
hx-unit-h = h
hx-unit-d = días
hx-unit-w = semanas
hx-al-before = %n antes
hx-al-after = %n después
hx-al-at-start = al inicio
hx-al-end = respecto al final
hx-alarm = Recordatorio
hx-rr-daily = a diario
hx-rr-weekly = semanalmente
hx-rr-monthly = mensualmente
hx-rr-yearly = anualmente
hx-rr-daily-n = cada %n días
hx-rr-weekly-n = cada %n semanas
hx-rr-monthly-n = cada %n meses
hx-rr-yearly-n = cada %n años
hx-rr-until = hasta el %date
hx-prio-high = alta
hx-prio-mid = media
hx-prio-low = baja
hx-v-tentative = provisional
hx-v-confirmed = confirmado
hx-v-cancelled = cancelado
hx-v-needs-action = pendiente
hx-v-in-process = en curso
hx-v-completed = hecho
hx-v-public = público
hx-v-private = privado
hx-v-confidential = confidencial
hx-v-opaque = ocupado
hx-v-transparent = libre
hx-file = Archivo
hx-a-coll = Calendario / libreta
hx-a-override = Repetición del %date
hx-a-summary = Título
hx-a-dtstart = Inicio
hx-a-dtend = Fin
hx-a-duration = Duración
hx-a-due = Vence
hx-a-completed = Hecho el
hx-a-percent-complete = Progreso
hx-a-location = Lugar
hx-a-geo = Coordenadas
hx-a-description = Nota
hx-a-valarm = Recordatorio
hx-a-rrule = Repetición
hx-a-exdate = Excepciones
hx-a-rdate = Fechas extra
hx-a-categories = Categorías
hx-a-color = Color
hx-a-attendee = Participantes
hx-a-organizer = Organizador
hx-a-status = Estado
hx-a-class = Visibilidad
hx-a-transp = Ocupado
hx-a-priority = Prioridad
hx-a-url = Enlace
hx-a-attach = Adjunto
hx-a-conference = Conferencia
hx-a-related-to = Vinculado a
hx-a-fn = Nombre
hx-a-n = Nombre (partes)
hx-a-nickname = Apodo
hx-a-tel = Teléfono
hx-a-email = Correo
hx-a-adr = Dirección
hx-a-bday = Cumpleaños
hx-a-anniversary = Aniversario
hx-a-org = Empresa
hx-a-title = Cargo
hx-a-role = Rol
hx-a-note = Nota
hx-a-photo = Foto
hx-a-impp = Mensajería
hx-a-related = Relación
hx-a-acknowledged = Recordatorio descartado
hx-a-dtstamp = Marca de tiempo
hx-a-last-modified = Modificado
hx-a-sequence = Revisión
hx-a-created = Creado
hx-a-rev = Revisión

hx-al-to = a %who
hx-al-repeat = repetido %n×, cada %every
hx-prio-none = ninguna
hx-v-action-display = Aviso
hx-v-action-audio = Sonido
hx-v-action-email = Correo
hx-v-action-procedure = Procedimiento
hx-v-prox-arrive = al llegar
hx-v-prox-depart = al salir
hx-v-prox-connect = al conectar
hx-v-prox-disconnect = al desconectar
hx-v-accepted = aceptado
hx-v-declined = rechazado
hx-v-delegated = delegado
hx-v-chair = presidencia
hx-v-req-participant = obligatorio
hx-v-opt-participant = opcional
hx-v-non-participant = para información
hx-v-individual = persona
hx-v-group = grupo
hx-v-resource = recurso
hx-v-room = sala
hx-v-unknown = desconocido
hx-v-parent = superior
hx-v-child = subordinado
hx-v-sibling = hermano
hx-t-home = casa
hx-t-work = trabajo
hx-t-cell = móvil
hx-t-fax = fax
hx-t-pager = busca
hx-t-text = SMS
hx-t-video = vídeo
hx-t-main = principal
hx-t-iphone = iPhone
hx-t-other = otro
hx-t-pref = preferido
hx-t-spouse = cónyuge
hx-t-child = hijo
hx-t-parent = padre o madre
hx-t-sibling = hermano
hx-t-friend = amigo
hx-t-colleague = colega
hx-a-x-alt-desc = Nota (con formato, Outlook)
hx-a-styled-description = Nota (con formato)
hx-a-image = Imagen
hx-a-contact = Contacto
hx-a-resources = Recursos
hx-a-comment = Comentario
hx-a-x-abdate = Otra fecha
hx-a-x-abrelatednames = Relación
hx-a-x-socialprofile = Perfil
hx-a-gender = Género
hx-a-kind = Tipo
hx-a-member = Miembro
hx-a-source = Origen
hx-a-lang = Idioma
hx-a-tz = Zona horaria
hx-a-url-work = Enlace
hx-a-deathdate = Fecha de defunción
hx-a-logo = Logo
hx-a-label = Etiqueta de dirección
hx-a-prodid = Aplicación
hx-a-version = Versión del formato
hx-a-x-microsoft-cdo-busystatus = Ocupado (Outlook)
hx-a-x-apple-travel-advisory-behavior = Aviso de trayecto (Apple)
hx-a-x-apple-structured-location = Lugar con coordenadas (Apple)
hx-a-vlocation = Lugar (bloque)
hx-a-participant = Participante (bloque)
hx-a-vresource = Recurso (bloque)

## change history page (history.js, shipped with its data)
hxj-title = Cambios
hxj-count = { $n ->
    [one] %n cambio
   *[other] %n cambios
}
hxj-zoom = Periodo
hxj-days = %n días
hxj-q = Filtrar: título, valores, persona, dispositivo, n.º
hxj-filter = Filtro
hxj-view = Vista
hxj-v-map = Plano de líneas
hxj-v-list = Lista con detalles
hxj-today = Hoy
hxj-yesterday = Ayer
hxj-now = ahora
hxj-k-event = evento
hxj-k-task = tarea
hxj-k-contact = contacto
hxj-kp-event = eventos
hxj-kp-task = tareas
hxj-kp-contact = contactos
hxj-bulk-colors = Colores aplicados («%name»)
hxj-bulk-colors-rm = Color propio eliminado («%name»)
hxj-bulk-cat-rename = Categoría «%name» renombrada a «%to»
hxj-bulk-cat-delete = Categoría «%name» eliminada
hxj-bulk-import = Importación
hxj-bulk-import-name = Importación «%name»
hxj-src-ui = Esta app
hxj-src-dav = Dispositivo (sincronización)
hxj-src-import = Importación
hxj-src-undo = Deshacer
hxj-act-create = creado
hxj-act-update = cambiado
hxj-act-move = movido
hxj-act-delete = borrado
hxj-act-restore = restaurado
hxj-act-take = incorporado
hxj-s-undo = %who deshizo %ref
hxj-s-bulk = %who ha %act %n %kinds
hxj-s-event = %who ha %act el evento %title
hxj-s-task = %who ha %act la tarea %title
hxj-s-contact = %who ha %act el contacto %title
hxj-s-take-event = Evento %title creado, incorporado por %who
hxj-s-take-task = Tarea %title creada, incorporada por %who
hxj-s-take-contact = Contacto %title creado, incorporado por %who
hxj-undone-short = deshecho
hxj-quoted = «%t»
hxj-more = { $n ->
   *[other] y %n más
}
hxj-empty = (vacío)
hxj-coll-gone = (eliminado)
hxj-attr-occurrence = Ocurrencia de una serie
hxj-st-reverts = deshace %ref
hxj-st-undone = deshecho por %ref
hxj-st-inactive = inactivo · elemento borrado por %ref
hxj-dot-undone = deshecho
hxj-dot-inactive = inactivo
hxj-why-undone = Ya deshecho (%ref).
hxj-why-inactive = Inactivo: el elemento se quitó con %ref.
hxj-why-gone = El elemento ya no existe (%ref): deshaz primero el borrado.
hxj-why-exists = El elemento ya existe de nuevo.
hxj-why-same = El elemento ya está como antes.
hxj-why-coll = El calendario o la libreta está borrado.
hxj-why-access = Sin permiso de escritura en este calendario o libreta.
hxj-undo = Deshacer
hxj-undo-warn = Deshacer: con aviso
hxj-undo-anyway = Deshacer de todos modos
hxj-cancel = Cancelar
hxj-err = No ha funcionado.
hxj-ask = ¿Deshacer %ref?
hxj-done = %ref deshecho → nuevo cambio %id.
hxj-w-later = { $n ->
    [one] «%title» se borrará. El cambio posterior (%refs) queda inactivo.
   *[other] «%title» se borrará. Los %n cambios posteriores (%refs) quedan inactivos.
}
hxj-w-conflict = «%label» se cambió después%by. Deshacer sobrescribe «%cur» con «%old».
hxj-w-skip = Omitido: «%title»: %why
hxj-f-kinds = Tipo
hxj-f-srcs = Origen
hxj-f-who = Persona
hxj-f-acts = Acción
hxj-f-colls = Calendario / libreta
hxj-f-attrs = Atributo cambiado
hxj-f-period = Periodo
hxj-f-status = Estado
hxj-p-all = { $n ->
    [one] Todo (%n día)
   *[other] Todo (%n días)
}
hxj-p-today = Hoy
hxj-p-yesterday = Ayer
hxj-p-7 = Últimos 7 días
hxj-p-30 = Últimos 30 días
hxj-p-custom = Periodo …
hxj-fs-all = Todos
hxj-fs-active = Activos
hxj-fs-undone = Deshechos
hxj-st-only-active = solo activos
hxj-st-only-undone = solo deshechos/inactivos
hxj-only-el = Solo «%title»
hxj-only-el-tip = Mostrar solo este elemento
hxj-with-tech = con técnicos
hxj-show-tech = Mostrar cambios técnicos
hxj-reset = Restablecer filtros
hxj-lg-hollow = deshecho / inactivo
hxj-lg-arc = Deshacer salta atrás
hxj-empty-window = Ningún cambio en este periodo.
hxj-before-window = { $n ->
    [one] %n cambio que coincide es anterior:
   *[other] %n cambios que coinciden son anteriores:
}
hxj-retention = { $n ->
    [one] El historial abarca %n día (hasta el %date). Los cambios más antiguos se quitan a diario.
   *[other] El historial abarca %n días (hasta el %date). Los cambios más antiguos se quitan a diario.
}
hxj-close = Cerrar
hxj-tech = técnico
hxj-col-before = Antes
hxj-col-after = Después
hxj-col-now = Ahora
hxj-col-el = Elemento
hxj-present = presente
hxj-new = nuevo
hxj-note-create = Creado con:
hxj-note-delete = Se borró:
hxj-note-restore = Se restauró:
hxj-note-take = Se incorporó:
hxj-same-as-after = = Después
hxj-pv-no = No se puede deshacer
hxj-pv-plain = Se retira el cambio.
hxj-pv-note = Deshacer es a su vez un cambio nuevo y se puede deshacer otra vez.
hxj-see = ver %ref
hxj-pick = Elige un cambio a la izquierda.
hxj-back = Lista
hxj-hist-of = Historial de «%title»
hxj-ruler = Línea de tiempo
hxj-none = Nada encontrado.
hxj-born = Creado el %date
hxj-born-k = Creado
hxj-older = Cargar cambios anteriores

# first start (domain::onboarding): the language gate and the way back to the hints
onb-lang-title = Idioma
onb-lang-ask = PractiCal habla el idioma de tu navegador. ¿Es correcto?
onb-lang-go = Continuar
onb-lang-later = Más tarde: Ajustes › General › Idioma
onb-reopen = Primeros pasos
onb-reopen-hint = Vuelve a mostrar las indicaciones de configuración. Lo que ya confirmaste sigue confirmado.
err-onboarding-step = Paso de configuración desconocido.
err-lang = Ese idioma no existe.

# --- remote import and sync (domain::remote)
calendar-sync = Sincronizar un calendario …
addressbook-sync = Sincronizar una libreta …
set-remote-import = Importar desde Nextcloud
set-remote-sync = Sincronizar con Nextcloud
rm-server = Dirección del servidor
rm-connect = Iniciar sesión …
rm-connect-hint = El acceso se hace en Nextcloud mismo, en una ventana nueva. PractiCal nunca ve tu contraseña y solo recibe una contraseña de aplicación, que puedes revocar en Nextcloud cuando quieras.
js-rm-waiting = Esperando tu confirmación en la otra ventana …
rm-waiting = Esperando tu confirmación en la otra ventana …
rm-scope-hint = Nextcloud también da acceso a tus archivos a una contraseña de aplicación. Puedes desactivarlo para esta contraseña en «Seguridad» dentro de Nextcloud.
rm-pick = ¿Qué quieres traer?
rm-pick-hint = Varios a la vez es posible. Solo se ofrecen tus propios calendarios y libretas: Nextcloud no entrega uno compartido por completo; los eventos privados faltan y los confidenciales se reducen a «Ocupado».
rm-owner-hint = Se aplica a todas las colecciones elegidas. Si pertenecen a un grupo, todos sus miembros las ven y las editan; con una sincronización, sus cambios llegan también a tu servidor.
js-rm-nothing = Aquí no hay nada que traer.
js-rm-readonly-src = solo lectura (Nextcloud no permite escribir)
rm-import-go = Importar una vez
rm-link-go = Configurar la sincronización
rm-direction = Sentido
rm-both = Ambos sentidos
rm-pull = Solo lectura
js-rm-both-hint = Los cambios viajan en ambos sentidos. Si los dos lados cambian el mismo evento, gana Nextcloud: tu versión queda en el historial de cambios y puede recuperarse desde allí.
rm-both-hint = Los cambios viajan en ambos sentidos. Si los dos lados cambian el mismo evento, gana Nextcloud: tu versión queda en el historial de cambios y puede recuperarse desde allí.
js-rm-pull-hint = Nextcloud solo se lee. Allí no se cambia nada.
rm-every = Sincronizar cada
rm-minutes = minutos
rm-every-hint = Tus propios cambios salen de inmediato. Este intervalo sirve para preguntar a Nextcloud.
rm-links = Sincronización
rm-never = aún no se ha ejecutado
rm-now = Sincronizar ahora
rm-remove = Dejar de sincronizar
js-rm-remove-hint = La colección y sus entradas se quedan en PractiCal. Solo se corta la conexión y se borra la contraseña de aplicación en Nextcloud.
rm-remove-hint = La colección y sus entradas se quedan en PractiCal. Solo se corta la conexión y se borra la contraseña de aplicación en Nextcloud.
rm-ran = Última sincronización
rm-by = Configurada por
err-remote-kind = Tipo de colección desconocido.
err-remote-href = El servidor apuntó a una dirección externa.
err-remote-discover = No se encontró acceso a calendarios en este servidor.
err-remote-login = El acceso a Nextcloud no funcionó.
err-remote-auth = La contraseña de aplicación ya no vale. Vuelve a iniciar sesión.
err-remote-status = Nextcloud respondió { $status }.
err-remote-net = No se pudo contactar con Nextcloud ({ $what }).
err-remote-busy = Nextcloud pide una pausa de { $seconds } segundos.
err-remote-gone = Esta colección ya no existe en el servidor.
err-remote-no-key = Una sincronización duradera necesita una clave que el servidor no tiene. El import único sí funciona.
err-remote-too-many = No es posible añadir más sincronizaciones.
err-remote-wait = Se acaba de ejecutar: espera un momento.
err-remote-both-maker = Solo quien configuró esta sincronización puede dejar que escriba en el otro servidor.
err-remote-read-only = El otro servidor solo permite leer esta colección.
err-remote-not-offered = Esta colección ya no se ofrece.
hxj-src-sync = Sincronización
err-remote-skipped = Algunas entradas no se pudieron sincronizar. La próxima ronda lo intentará de nuevo.
err-remote-cut = La respuesta de Nextcloud estaba incompleta. La próxima ronda lo intentará de nuevo.
err-remote-big = La respuesta de Nextcloud era demasiado grande (límite { $limit } bytes).
err-remote-already-linked = Este calendario ya se está sincronizando.
err-remote-unreachable = No se pudo contactar con Nextcloud.
js-onb-remote = Escribe la dirección y luego inicia sesión.
js-onb-remote-b = La dirección de tu Nextcloud, p. ej. nextcloud.example.com. El acceso se hace después en Nextcloud mismo, en una ventana nueva; PractiCal nunca ve tu contraseña.
js-onb-remote-sync = Escribe la dirección y luego inicia sesión.
js-onb-remote-sync-b = Como el import, pero la conexión se queda: los cambios viajan luego en ambos sentidos. También puedes elegir «solo lectura».
js-onb-remote-pick-cal = Conectado. Elige los calendarios e inicia la importación.
js-onb-remote-pick-cal-b = Todos tus calendarios ya están marcados. Desmarca lo que deba quedarse fuera y luego haz clic en «Importar una vez».
js-onb-remote-pick-ab = Conectado. Elige las libretas e inicia la importación.
js-onb-remote-pick-ab-b = Todas tus libretas ya están marcadas. Desmarca lo que deba quedarse fuera y luego haz clic en «Importar una vez».
js-onb-remote-sync-pick-cal = Conectado. Elige los calendarios y configura la sincronización.
js-onb-remote-sync-pick-cal-b = Todos tus calendarios ya están marcados. Desmarca lo que no deba sincronizarse, revisa el sentido y la frecuencia y luego haz clic en «Configurar la sincronización».
js-onb-remote-sync-pick-ab = Conectado. Elige las libretas y configura la sincronización.
js-onb-remote-sync-pick-ab-b = Todas tus libretas ya están marcadas. Desmarca lo que no deba sincronizarse, revisa el sentido y la frecuencia y luego haz clic en «Configurar la sincronización».
src-nextcloud = Desde Nextcloud …
set-sync-calendar = Sincronizar un calendario
set-sync-addressbook = Sincronizar una libreta de direcciones
sync-hint = El calendario sigue conectado con la otra aplicación: los cambios viajan en ambos sentidos. Elige la fuente.
imp-choose-vcf = Desde un archivo .vcf …
js-onb-from = ¿De dónde deben venir las entradas?
js-onb-from-b = De un archivo que hayas exportado, o directamente de Nextcloud. En ambos casos se trae una vez y después no se recuerda nada.
js-onb-sync = ¿Con qué se debe sincronizar?
js-onb-sync-b = La conexión se queda: lo que cambies aquí aparece allí, y al revés.
rm-server-ph = nextcloud.example.com
rm-doing = Copiando …
js-rm-doing-title = Copiando …
js-rm-entry-count = { $n ->
    [one] 1 entrada
   *[other] { $n } entradas
  }
js-rm-need-server = Introduce la dirección de tu Nextcloud.
err-remote-no-server = Hace falta una dirección de servidor.
err-remote-bad-server = Esa no es una dirección de servidor. Se espera algo como nextcloud.example.com.
err-remote-bad-direction = Esa dirección no existe.
err-remote-https = La dirección tiene que ser accesible por https://; si no, la contraseña y tus eventos viajarían sin cifrar.
err-remote-private = Esa dirección no está en la internet abierta. Por seguridad el servidor solo alcanza direcciones públicas; un servidor interno lo tiene que permitir quien administra.
js-rm-need-pick = Elige al menos uno.
js-rm-doing = Trayendo %name … (%n de %of)
js-rm-took = { $n ->
    [one] %n copiado.
   *[other] %n copiados.
}
js-rm-failed = { $n ->
    [one] %n sin copiar.
   *[other] %n sin copiar.
}

# PractiCalUploader (domain::uploader; only with PRACTICAL__UPLOADER=true)
err-calendar-read-only = Este calendario es de solo lectura.
err-no-writable-calendar = No hay ningún calendario en el que se puedan crear eventos nuevos. Crea un calendario en los ajustes.
err-name-too-long = El nombre es demasiado largo (60 caracteres como máximo).
err-uploader-ics = Evento no válido en la subida: { $uid }
err-uploader-too-many = Demasiados calendarios o eventos en una subida.
hxj-src-uploader = PractiCalUploader
wiz-uploader-sub = Outlook para macOS
upl-label = Uploader
upl-title = Conectar PractiCalUploader
upl-text = Instala PractiCalUploader en el Mac donde se ejecuta Outlook. Cómo hacerlo está en
upl-device = Nombre del dispositivo
upl-owner = Los calendarios pertenecen a
upl-create = Conectar
upl-done-title = Uploader conectado
upl-done-text = Qué calendarios de Outlook se suben lo eliges en el Mac: «practicaluploader calendars».
upl-gone-text = Los datos de conexión solo se muestran una vez. Vuelve a configurar el uploader: un dispositivo que nunca se conectó se elimina solo al cabo de un día.
upl-gone-title = Datos de conexión ya no visibles
upl-config = Datos de conexión
upl-wait-3 = Con este comando el uploader se conecta por primera vez enseguida:
upl-wait-2 = Pega estos datos de conexión y termina con Ctrl-D. La contraseña que contienen solo se muestra ahora.
upl-wait-1 = Ejecuta este comando en el Mac:
upl-wait-title = Configurar el uploader
upl-wait-label = Configurar
upl-owner-foot = Los calendarios subidos te pertenecen a ti o al grupo elegido. Qué calendarios de Outlook, lo eliges después en el Mac.
err-calendar-managed = Un PractiCalUploader gestiona este calendario. Deselecciónalo allí o elimina el dispositivo en «Dispositivos conectados».
err-uploader-other-device = Otro PractiCalUploader ya gestiona el calendario { $key }.
upl-del-title = Desconectar { $name }
upl-del-calendars = Eliminar también estos calendarios
upl-del-also = Eliminar también { $name }
upl-del-hint = Los calendarios marcados van a la papelera. Los demás siguen de solo lectura; puedes eliminarlos después. Si vuelves a conectar el uploader, recupera sus calendarios.
upl-del-go = Desconectar dispositivo
upl-managed-hint = Un PractiCalUploader gestiona este calendario. Quítalo en el uploader (deselecciónalo) o junto con el dispositivo en «Dispositivos conectados».
ed-read-only = Calendario de solo lectura · solo vista
ed-al-share = Un calendario compartido solo guarda los recordatorios de su propietario: los tuyos no se guardan.

# Sharing calendars and address books (state::Collections, domain::sharing)
err-share-trash-href = El propietario tiene un elemento con este nombre en la papelera. Elige otro nombre.
err-share-foreign-uid = Este evento ya existe en el calendario con otro nombre.
err-share-uid-changed = El identificador (UID) de un elemento existente no puede cambiar.
err-share-level = Solo puedes cambiar lo que ves completo.
err-share-read-only = Esto se compartió contigo solo para lectura.
err-share-owner = No puedes compartir con el propio propietario.
err-share-owner-member = Los miembros del grupo propietario ya tienen acceso completo.
err-share-unknown = No hay ningún usuario ni grupo con este nombre o esta dirección de correo.
err-share-gone = Este compartido ya no existe.
err-share-ambiguous = Este nombre y esta dirección de correo pertenecen a usuarios distintos.
err-share-not-shareable = Los calendarios de cumpleaños y las suscripciones no se pueden compartir.
err-visibility = Los eventos confidenciales no pueden mostrar más que los privados.
err-group-busy = Hay otro cambio de este grupo en curso. Inténtalo de nuevo en un momento.
share-title = Compartir
share-shared-by = Compartido por
share-read = Solo lectura
share-write = Lectura y escritura
share-group-note = El grupo gestiona sus miembros; los miembros pueden añadir a otros.
share-members = Miembros ahora: { $list }
share-access-of = Acceso de { $name }
share-none = No se comparte con nadie.
share-end = Terminar compartido
share-end-of = Terminar el compartido con { $name }
confirm-unshare = ¿Terminar el compartido con { $name }? La colección desaparece allí.
share-with = Compartir con
share-with-ph = Nombre o dirección de correo
share-sugg = Sugerencias
privacy-title = Privacidad
privacy-sharing = Compartir
privacy-find = Localizable al compartir
privacy-find-both = Nombre y correo
privacy-find-id = Nombre
privacy-find-email = Correo
privacy-find-none = No localizable
privacy-by-id = Por nombre y nombre de usuario
privacy-by-email = Por dirección de correo
privacy-no-email = Ninguna conocida aún
privacy-find-hint = Si quieres, a otros usuarios se les puede sugerir tu nombre de usuario o tu dirección de correo al compartir calendarios y libretas. Quien conozca tu nombre de usuario o tu dirección completos puede compartir contigo sin sugerencia. Este ajuste solo decide si otros te encuentran en las sugerencias: quien comparte contigo o está en un grupo contigo ve tu nombre y tu nombre de usuario.
privacy-vis-hint = Puedes poner la visibilidad de tus eventos en «privado» o «confidencial». En el calendario decides luego cómo se muestran esos eventos en los calendarios compartidos.
share-access = Acceso
share-go = Compartir
share-uploader-hint = Comparte un calendario del uploader solo para lectura: la próxima subida sobrescribe los cambios.
share-remove = Quitar de mi lista
confirm-share-remove = ¿Quitar «{ $name }» de tu lista? El propietario conserva la colección.
confirm-share-remove-group = ¿Quitar «{ $name }» para todo el grupo «{ $group }»? Todos los miembros pierden el acceso; el propietario conserva la colección.
js-share-confirm = ¿Compartir con %name?
js-share-members = Miembros ahora: %list
vis-title = Lo que ven otros
vis-hint = Así aparecen los eventos privados y confidenciales de este calendario para todos con quienes lo compartes, en cada aplicación. Sin ajuste, ambos quedan ocultos.
vis-of = Visibilidad: { $kind }
vis-l0 = Nada
vis-l1 = Solo la hora
vis-l2 = Hora y título
vis-l3 = Hora, título y lugar
vis-l4 = Todo
vis-apps-hint = Los eventos confidenciales nunca muestran más que los privados. Los dispositivos que ya cargaron un evento lo conservan hasta su próxima sincronización.
flash-shared = Compartido.
flash-unshared = Compartidos terminados.

# one change to many entries (js/bulk.js), the search field's filters (js/search-fill.js)
err-bulk-field = Este campo no se puede cambiar en varias entradas.
err-bulk-allday = Todo el día: una hora necesita también el inicio.
err-bulk-series-zone = Esta serie está guardada en otra zona horaria. Cambia su hora por separado.
err-bulk-alarm-date = Sin fecha no es posible un aviso.
js-search-ins = Insertar un filtro de búsqueda
js-search-ins-event = Solo eventos
js-search-ins-task = Solo tareas
js-search-ins-contact = Solo contactos
js-search-ins-cat = Categoría
js-search-ins-src = Origen
js-search-ins-src-sub = Calendario o libreta de direcciones
js-search-ins-title = Título
js-search-ins-title-sub = exactamente este título
js-search-ins-color = Color
js-search-ins-color-sub = color propio
js-search-w-event = { search-scope-ev }
js-search-w-contact = { search-scope-ct }
js-search-w-task = { search-scope-tk }
js-search-v-cat = Categorías
js-search-v-cal = Calendarios
js-search-v-ab = Libretas de direcciones
js-search-v-col = Colores
js-search-v-none = Sin coincidencias
js-search-v-ro = solo lectura
js-bulk-all = Seleccionar todo
js-bulk-none = No seleccionar nada
js-bulk-edit = Editar
js-bulk-pick = Seleccionar %t
js-bulk-ro = Solo lectura: no se puede cambiar
js-bulk-keys = Clic en la fila para abrir · casilla para seleccionar · Mayús+clic selecciona hasta aquí
js-bulk-h-event = { $n ->
    [one] Editar %n evento
   *[other] Editar %n eventos
}
js-bulk-h-contact = { $n ->
    [one] Editar %n contacto
   *[other] Editar %n contactos
}
js-bulk-h-task = { $n ->
    [one] Editar %n tarea
   *[other] Editar %n tareas
}
js-bulk-hint = «varios» significa: los valores difieren y se quedan así. Lo que cambies vale para todos.
js-bulk-series = { $n ->
    [one] Una entrada es una serie: el cambio vale para toda la serie.
   *[other] %n entradas son series: el cambio vale para toda la serie.
}
js-bulk-skipped = { $n ->
    [one] Una entrada seleccionada es de solo lectura y se queda como está.
   *[other] %n entradas seleccionadas son de solo lectura y se quedan como están.
}
js-bulk-mixed = varios
js-bulk-revert = Deshacer el cambio
js-bulk-clear = Vaciar en todos
js-bulk-changes = { $n ->
    [one] %n cambio
   *[other] %n cambios
}
js-bulk-nochange = Nada cambiado aún
js-bulk-cat-add = Añadir una categoría a todos
js-bulk-cat-part = %n de %total
js-bulk-cat-new = nuevo
js-bulk-cat-give = Dar %c a todos
js-bulk-cat-rm = Quitar %c de todos
js-bulk-cat-keep = %c: deshacer el cambio
js-bulk-cat-hint = Discontinuo: solo una parte la tiene. Sin clic se queda así.
js-bulk-lock-shared = { $n ->
    [one] Tus bloqueos no se aplican en calendarios compartidos: %n entrada conserva sus valores.
   *[other] Tus bloqueos no se aplican en calendarios compartidos: %n entradas conservan sus valores.
}
js-bulk-need-from = Indica también «Desde»
js-bulk-ask-event = { $n ->
    [one] ¿Cambiar %n evento?
   *[other] ¿Cambiar %n eventos?
}
js-bulk-ask-contact = { $n ->
    [one] ¿Cambiar %n contacto?
   *[other] ¿Cambiar %n contactos?
}
js-bulk-ask-task = { $n ->
    [one] ¿Cambiar %n tarea?
   *[other] ¿Cambiar %n tareas?
}
js-bulk-ask-add = Añadir categoría
js-bulk-ask-rm = Quitar categoría
js-bulk-empty = vacío
js-bulk-save = { save }
js-bulk-yes = Cambiar
js-bulk-back = Volver
js-bulk-done-event = { $n ->
    [one] %n evento cambiado.
   *[other] %n eventos cambiados.
}
js-bulk-done-contact = { $n ->
    [one] %n contacto cambiado.
   *[other] %n contactos cambiados.
}
js-bulk-done-task = { $n ->
    [one] %n tarea cambiada.
   *[other] %n tareas cambiadas.
}
js-bulk-failed = { $n ->
    [one] %n entrada quedó sin cambios:
   *[other] %n entradas quedaron sin cambios:
}
js-bulk-share = { $n ->
    [one] %n entrada quedará en un recurso compartido donde la verás abreviada o no la verás. ¿Cambiarla igualmente?
   *[other] %n entradas quedarán en un recurso compartido donde las verás abreviadas o no las verás. ¿Cambiarlas igualmente?
}
js-bulk-share-alarm = { $n ->
    [one] %n entrada está en un recurso compartido, que solo conserva los avisos del propietario. ¿Cambiarla igualmente?
   *[other] %n entradas están en un recurso compartido, que solo conserva los avisos del propietario. ¿Cambiarlas igualmente?
}
js-bulk-del-event = { $n ->
    [one] ¿Eliminar %n evento? Una serie se elimina entera.
   *[other] ¿Eliminar %n eventos? Una serie se elimina entera.
}
js-bulk-del-contact = { $n ->
    [one] ¿Eliminar %n contacto?
   *[other] ¿Eliminar %n contactos?
}
js-bulk-del-task = { $n ->
    [one] ¿Eliminar %n tarea?
   *[other] ¿Eliminar %n tareas?
}
js-bulk-gone-event = { $n ->
    [one] %n evento eliminado.
   *[other] %n eventos eliminados.
}
js-bulk-gone-contact = { $n ->
    [one] %n contacto eliminado.
   *[other] %n contactos eliminados.
}
js-bulk-gone-task = { $n ->
    [one] %n tarea eliminada.
   *[other] %n tareas eliminadas.
}
js-bulk-undone = Deshecho.
js-bulk-undo-no = No se pudo deshacer: algo ha cambiado desde entonces, o hay entradas en un calendario compartido contigo. Compruébalo en «Cambios».
js-bulk-al-before = %t antes
js-bulk-al-own = ajuste propio
js-bulk-color-std = heredado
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
js-bulk-f-ab = Libreta de direcciones
js-bulk-f-web = Sitio web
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
js-bulk-o-allday-1 = sí
js-bulk-o-allday-0 = no, con hora
js-bulk-o-class-PUBLIC = { ed-class-public }
js-bulk-o-class-PRIVATE = { ed-class-private }
js-bulk-o-class-CONFIDENTIAL = { ed-class-confidential }
js-bulk-o-alarm-none = { ed-prio-none }
js-bulk-o-alarm-0 = { ed-reminder-0 }
search-help-src = Buscar solo en un calendario o libreta de direcciones:
search-help-ins = El botón + del campo de búsqueda inserta estos filtros y sugiere sus valores.
