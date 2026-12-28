app-name = PractiCal
nav-calendar = Calendar
nav-contacts = Contacts
nav-tasks = Tasks
nav-history = Changes
nav-settings = Settings
source-code = Source code (AGPL-3.0)
logout = Log out
scheme-toggle = Change colour scheme
search-placeholder = Search: events, contacts, tasks, date, …
filter = Filter
filter-calendars = Calendars
filter-addressbooks = Address books
filter-all = All
filter-pin = Quick switch next to the filter
filter-none = None
login-title = Sign in
login-with = Sign in with { $name }
login-redirecting = Redirecting to sign-in …
login-username = Username
login-password = Password
login-submit = Sign in
login-failed = Sign-in failed.
login-too-many = Too many failed attempts – please wait a minute and try again.
login-hint = Every RustiCal account can sign in. A new account is created on first sign-in at { $dav }.
login-hint-signup = Every account at the single sign-on can sign in. A new account is created here on first sign-in.
login-no-account = There is no account for this sign-in yet.
login-create-account = Create an account at RustiCal
login-id-rejected = The user name from the single sign-on cannot be an account name.
tab-account = Connected devices
tab-groups = Groups
tab-collections = Calendars & address books
tab-trash = Trash
tab-categories = Categories
cat-hint = A category can prefill settings of an event (template, editable in the event) or fix them (lock, not editable in the event). With several categories the one higher up in the event wins. Locks hold in this UI only, and in your own calendars and your groups'; in shared calendars they only prefill new events. Other calendar apps change freely.
cat-share-label = Share rules
cat-share = Share my category rules
cat-share-hint = When you share a calendar with someone, they see your rule for a category they see themselves, and can adopt it. Being in a group together is not enough. In turn, the rule of someone who shares a calendar with you shows here next to the category when it differs from yours.
cat-count = { $n ->
    [one] { $n } event
   *[other] { $n } events
}
cat-none = No categories yet.
cat-add = New category
tab-general = General
pref-sec-alarms = Reminders
groups-intro = A group belongs to its members: every member may add or remove members, create the group's calendars and address books, and delete the group.
group-name-placeholder = New group, e.g. Family
group-create = Create group
group-leave = Leave
group-delete = Delete group …
group-delete-explain = Deletes the group “{ $name }” with all its calendars and address books.
group-purge-explain = Permanently deletes the group “{ $name }” with all its calendars and address books. This cannot be undone.
confirm-type = Type to confirm:
group-delete-confirm = Move to trash
groups-none = You are not in any group.
member-remove = remove
member-pick = Pick a member …
member-add = Add
n-calendars = { $n ->
    [one] 1 calendar
   *[other] { $n } calendars
}
n-addressbooks = { $n ->
    [one] 1 address book
   *[other] { $n } address books
}
trash-retention = { $days ->
    [one] Everything in the trash stays restorable for { $days } day.
   *[other] Everything in the trash stays restorable for { $days } days.
}
calendars = Calendars
addressbooks = Address books
col-first-calendar = My calendar
col-first-addressbook = My contacts
col-name = Name
col-owner = Belongs to
col-components = Contents
col-color = Colour
col-description = Description
col-created = Created
group = Group
subscription = Subscription
timezone = Time zone
save = Save
create = Create
delete = Delete
restore = Restore
purge = Delete permanently
purge-confirm = Delete permanently
expires = expires on
deleted-by = deleted by { $name }
calendar-create = Create calendar …
calendar-import = Import calendar …
set-import-calendar = Import calendar
imp-choose = From an .ics file …
imp-hint = The source becomes a new calendar. Name, description, colour and time zone are taken over where they are given — you can change them before the import.
imp-comp-hint = What the file contains stays switched on.
imp-go = Import
addressbook-create = Create address book …
addressbook-import = Import address book …
set-import-addressbook = Import address book
imp-ab-hint = The source becomes a new address book. vCard files carry no book name: the file name is proposed — you can change it before the import.
token-new-hint = New password – copy it now, it will not be shown again:
# "add a device" (settings › connected devices, routes::connect)
connect-hero-title = Your calendars on all your devices
connect-hero-text = Events, contacts and tasks on phone, tablet and computer – always in sync with PractiCal.
connect-add = Add a device
devices-title = My connected devices
devices-since = connected since { $date }
devices-seen-hour = last connected recently
devices-seen-hours = { $n ->
    [one] last connected an hour ago
   *[other] last connected { $n } hours ago
}
devices-seen-days = { $n ->
    [one] last connected a day ago
   *[other] last connected { $n } days ago
}
devices-none = No device connected yet.
devices-foot = A disconnected device stops syncing at once. Your data stays.
device-disconnect = Disconnect
confirm-disconnect = Disconnect “{ $name }”? The device stops syncing.
wiz-step = Step { $n } of { $of }
wiz-back = Back
wiz-choose-title = What would you like to connect?
wiz-choose-text = Choose the device or the app.
wiz-android-sub = Phone or tablet
wiz-manual = Manual
wiz-manual-sub = Any other app
wiz-qr = QR code
wiz-install-text = Most stores charge a small fee for DAVx⁵; on F-Droid it is free.
wiz-fee = small fee
wiz-free = free
wiz-free-apk = APK, free
wiz-store-scan = Scan with the phone's camera to open DAVx⁵ on { $store }.
wiz-connect-title = Connect with DAVx⁵
about-label = How it works
about-title = How your calendars get onto the phone
about-d-sync = DAVx⁵ syncs
about-d-apps = your calendar and contacts apps
about-1 = To sync your calendars and contacts from PractiCal with Android, you need an app: DAVx⁵.
about-2 = DAVx⁵ is not the calendar or contacts app itself.
about-3 = You keep using any calendar and contacts app on Android – they get their content from DAVx⁵.
about-4 = After installing it, you connect DAVx⁵ to PractiCal once and set it up.
about-5 = The next pages show you how, simply and step by step.
about-go = Let's go
inst-label = Install
inst-title = Install and set up DAVx⁵
inst-skip = DAVx⁵ already set up? Connect right away ›
inst-step1 = 1 · Install
inst-step2 = 2 · Open it once and set it up
inst-step2-text = When you open DAVx⁵ for the first time, it shows a few introduction pages; set them up like this:
inst-cap-perm = Turn on every switch
inst-cap-battery = Turn the switch on, then →
dx-battery-title = Regular sync intervals
done-phone-lead = On the phone it goes on like this:
inst-cap-backup = Tick the box, then ✓
inst-cap-welcome = Done – tap nothing more here, go back to PractiCal
inst-sys-title = A switch does not turn on?
inst-sys-text = In DAVx⁵, tap “{ dx-app-settings }” and set there:
inst-sys-1 = Notifications: allow
inst-sys-2 = Permissions: allow all
inst-sys-3 = “Manage app if unused”: turn off
inst-sys-4 = Set as default: turn on “Open supported links”
inst-sys-5 = Battery: “Unrestricted”
inst-sys-note = The names can differ a little from phone to phone.
inst-next = Set up – next
wiz-missing-banner = DAVx⁵ is not installed on this device yet. Install and set it up – then carry on with “{ inst-next }”.
dx-permissions = Permissions
dx-keep-perms = Keep permissions
dx-all-below = All of the below
dx-app-settings = App settings
dx-backup-title = Backups reminder
dx-backup-accept = I already have a working backup strategy or I don't need one.
dx-welcome = Welcome to DAVx⁵!
sys-notifications = Notifications
sys-allowed = Allowed
sys-permissions = Permissions
sys-all = all allowed
sys-unused = Manage app if unused
sys-links = Open supported links
sys-battery = Battery
sys-unrestricted = Unrestricted
dx-add-account = Add account
dx-login-nc = Login with Nextcloud
dx-server = Nextcloud server address
dx-account-name = Account name
dx-group-method = Contact group method:
dx-groups-vcards = Groups are separate vCards
dx-groups-cats = Groups are per-contact categories
dx-caldav = CalDAV
dx-carddav = CardDAV
dx-sync-now = Synchronize now
wiz-scan-label = Scan with the phone
wiz-scan-title = Scan with the Android device
wiz-scan-text = Scan the code with your Android device's camera. DAVx⁵ opens and connects to PractiCal. If DAVx⁵ is missing, the app opens in the Play Store: install and set it up (as described on the previous page), then scan the code again. If the app does not open, close DAVx⁵ and the browser completely once.
wiz-scan-then = Then on the phone:
wiz-connect-lead = One tap opens DAVx⁵ with your server. Then it goes like this:
wiz-how-1 = In DAVx⁵, tap “{ wiz-scr-1 }” at the bottom left
wiz-how-2 = In the browser, tap “{ connect-ok }”
wiz-how-after = That page then shows you the last three settings in DAVx⁵.
trail-back = Back to DAVx⁵
trail-cals = Turn on calendars
next-manual = More in the DAVx⁵ manual ›
next-lead = Now three more settings in DAVx⁵:
next-1-text = Tap ✕ at the bottom left. This window closes and DAVx⁵ comes back.
next-2-title = Create the account
next-2-text = You can keep the account name. Choose “{ dx-groups-cats }” and tap “{ wiz-scr-3 }”.
next-2-rec = Recommended: this is how PractiCal groups contacts too.
next-3-text = Turn on every calendar under “{ dx-caldav }”, then every address book under “{ dx-carddav }”.
next-4-text = DAVx⁵ now syncs by itself. “{ dx-sync-now }” fetches everything at once.
connect-done-other = Tap ✕ to return to { $app } and finish the setup there.
wiz-scr-1 = Login
wiz-scr-3 = Finish
wiz-waiting = Waiting for your device …
wiz-done-title = Connected!
wiz-done-just = connected just now
wiz-new = new
wiz-another = Add another device
wiz-finish = Done
manual-title = Connect manually
manual-server = Server
manual-server-addr = Server address
manual-user = User name
manual-caldav = CalDAV (calendars, tasks)
manual-carddav = CardDAV (contacts)
manual-server-foot = Most apps only need the server address and find the rest themselves.
manual-pw-label = Password for one device
manual-pw-placeholder = Enter a name for the device…
manual-pw-create = Create password
manual-pw-foot = Sign in to the app with your user name and this password – never with your PractiCal password. Each device gets its own; it appears under “My connected devices” once the device has connected with it. A password left unused for 24 hours is deleted.
connect-page-title = Connect a device
connect-title = Connect { $app }?
connect-text = The app gets access to the calendars, contacts and tasks of { $user }.
connect-name = Device name
connect-name-hint = This is how it appears under “My connected devices”. You can disconnect it there at any time.
connect-warn = Only confirm if you just started this connection on your own device.
connect-ok = Connect
connect-done-title = Connected
connect-gone-title = This link has expired
connect-gone-text = Start the connection in the app again.
connect-name-android = Android device (DAVx⁵)
# "add a device" › iPhone/iPad (no app: a configuration profile, routes::connect apple_*)
ios-about-title = How your calendars get onto your iPhone
ios-about-apps = Calendar, Reminders and Contacts
ios-about-2 = You load a so-called profile from PractiCal onto your iPhone. It holds all the connection settings.
ios-about-3 = You install the profile in Settings. iOS calls it “{ io-not-signed }” there – that is normal for such profiles.
ios-load-label = Load the profile
ios-load-title = Load the profile onto your iPhone
ios-scan-text = On the iPhone, open { io-cc } and tap “{ io-scan }”. Point it at the code.
ios-scan-note = The code works for one device and renews itself. Show it to no one: it connects a device to your account.
ios-here-text = One tap loads the profile for this device.
ios-not-safari = Only Safari and Chrome can install profiles. Open this link in Safari:
ios-load = Load profile
ios-then = What comes next:
ios-loaded-sub = has loaded the profile
ios-inst-title = Now install the profile
ios-inst-text = Open Settings on the iPhone. Install the profile within 8 minutes – after that iOS deletes it again.
ios-trouble = Problems, or no “{ io-loaded }” in sight?
ios-trouble-1 = The loaded profile is also under { io-settings } › { io-general } › { io-vpn }.
ios-trouble-2 = After 8 minutes it has expired: go back and load it again.
ios-trouble-3 = In { io-lockdown }, profiles cannot be installed.
ios-trouble-4 = If “{ io-sdp }” asks you to wait, install the profile at a familiar place, such as at home.
ios-inst-next = Installed – next
io-page-title = Set up PractiCal on this device
io-page-text = Load the profile and install it: then this device's Calendar, Reminders and Contacts sync with PractiCal (account { $user }).
apple-profile-text = Calendars, reminders and contacts of { $user } from PractiCal.
connect-gone-apple = Start “{ connect-add }” again in PractiCal under { tab-account }.
io-cap-allow = Tap “{ io-allow }”
io-cap-close = Tap “{ io-close }”
io-cap-settings = Open { io-settings }, tap “{ io-loaded }” at the top
io-cap-install = Tap “{ io-install }”, then enter the iPhone's passcode
io-cap-warn = Tap “{ io-install }” twice more
io-cap-done = “{ io-done }” – that's it
wiz-ios-auto = automatic (recommended)
wiz-ios-manual = by hand
ios-scan-cam = No “{ io-scan }” in { io-cc }? Then open the camera, point it at the code and tap the yellow link. This only works when Safari or Chrome is your default browser.
ios-alt = Not working – does the iPhone say “{ io-blocked }” (company iPhones), or does another browser open? Then connect it by hand:
ios-alt-link = Connect an iPhone / iPad by hand
io-cap-scan = { io-cc }: tap “{ io-scan }”
io-cap-open = Open “{ io-settings }”
io-cap-down = Scroll down, tap “{ $item }”
io-cap-tap = Tap “{ $item }”
iom-open-label = Open Settings
iom-open-title = Add a CalDAV account
iom-on-phone = Scan the code with the iPhone: this guide opens in its browser, without signing in, and you copy each value with one tap. The code works briefly and for one device.
iom-open-text = On the iPhone, open { io-settings } and tap your way to “{ io-caldav }”:
iom-open-back = Once the settings page is open, come back here and tap “{ iom-next }”.
iom-next = Next
iom-values-label = Enter the values
iom-values-title = Enter the values
iom-values-text = Now copy these values into the settings page. In each field, use the button on the right to copy the value.
iom-desc-hint = If the iPhone already has an account described as “PractiCal”, change the description, e.g. to “PractiCal 2”.
iom-save-text = After you confirm your entries with “{ io-next }”, you see this page; confirm it with “{ io-save }”:
iom-more-label = Contacts
iom-more-title = Now your contacts
iom-more-text = Contacts need an account of their own: in { io-settings }, go to “{ io-add-other }” again and this time choose “{ io-carddav }”. Enter the same values:
iom-groups-title = Your groups' calendars
iom-groups-text = For each group, one more “{ io-caldav }” as before, with this user name (everything else the same):
iom-more-after = Then the Calendar, Reminders and Contacts apps show your PractiCal content.
iom-done = To disconnect: delete the accounts under { io-settings } › { io-apps } › { io-cal-app } › { io-cal-accounts } and disconnect the device here under “{ devices-title }”.
ios-alt-short = If there are problems, alternatively
ios-alt-go = continue by hand
iom-values-text-ni = Alternatively, if a little laborious, you can type the settings from here. Click the eye to show the password, and make sure nobody else sees it.
io-password-show = Show password
iom-finish-text = Done! The setup is complete – you can close this page now.
# Apple's own words, iOS 26 (applelocalization.com, support.apple.com; macros.html io_*)
io-allow-text = “{ $host }” is trying to download a configuration profile. Do you want to allow this?
io-ignore = Ignore
io-allow = Allow
io-loaded = Profile Downloaded
io-loaded-text = Review the profile in the Settings app if you want to install it.
io-close = Close
io-settings = Settings
io-general = General
io-vpn = VPN & Device Management
io-cancel = Cancel
io-install-title = Install Profile
io-install = Install
io-signed = Signed by
io-not-signed = Not Signed
io-contains = Contains
io-accounts = CalDAV and CardDAV accounts
io-warning = Warning
io-unsigned = Unsigned Profile
io-installed = Profile Installed
io-done = Done
io-lockdown = Lockdown Mode
io-sdp = Stolen Device Protection
io-blocked = Unable to Install Profile
io-cc = Control Center
io-scan = Scan Code
io-apps = Apps
io-cal-app = Calendar
io-cal-accounts = Calendar Accounts
io-add-account = Add Account
io-add-other = Add Other Account…
io-mail = Mail Account
io-caldav = CalDAV Account
io-sub = Subscribed Calendar
io-carddav = CardDAV Account
io-server = Server
io-user = User Name
io-password = Password
io-desc = Description
io-next = Next
io-save = Save
io-reminders = Reminders
copy = Copy
trash-empty = Empty.
pref-language = Language
pref-scheme = Colour scheme
scheme-auto = System
scheme-light = Light
scheme-dark = Dark
pref-snaps = Snap points of the strip
pref-snaps-hint = The strip in an event snaps to these points. Click a point to change or remove it. The ＋ between two points adds the round value in between.
pref-snaps-reset = Restore defaults
confirm-remove-member = Remove { $name } from the group?
confirm-leave = Leave the group “{ $name }”?
confirm-trash-collection = Move “{ $name }” to the trash?
confirm-purge-collection = Delete “{ $name }” permanently? This cannot be undone.
flash-forbidden = You are not allowed to do that.
flash-not-found = Not found.
flash-exists = That already exists.
flash-bad-data = The data is not valid: { $detail }
flash-failed = That did not work – the details are in the server log.
flash-busy = The server is busy right now – please try again in a moment.
err-etag-required = the version this change is based on is missing; reload and save again
err-input = invalid value in the field “{ $field }”
err-input-body = the request could not be read
err-content-type = unsupported content type
err-too-large = too large
err-window-too-large = window too large
err-too-many-changes = too many changes
err-colour-target = unknown colour target
err-task-calendar = task cannot change calendar
err-too-long = too long
err-push-disabled = push disabled
err-push-https = endpoint must be https
err-push-endpoint = not a browser push service endpoint
err-push-keys = invalid push subscription keys
err-snap-point = snap point: { $token }
err-color = color must be #rrggbb
err-color-or-empty = color must be #rrggbb or empty
err-name-required = name required
err-summary-required = summary required
err-end-before-start = end before start
err-due-before-start = due before start
err-changed-contact = the contact was changed elsewhere; reload
err-changed-event = the event was changed elsewhere; reload
err-move-uid = The target calendar already holds this event (same UID). The move was cancelled.
err-move-uid-contact = The target address book already holds this contact (same UID). The move was cancelled.
err-move-owner-trash = The owner of this calendar still has this event in their trash, and a share cannot bring it back from there. The owner can restore it under “Changes”; you can then delete your copy.
err-move-restore-failed = The move failed, and the entry could not be put back: it is now in the trash of its calendar or address book. Its owner can restore it under “Changes”.
err-contact-date = not a valid date: { $date }
err-purge-not-trashed = Only items in the trash can be deleted for good.
err-occurrence-move = A single occurrence stays in its series’ calendar.
err-changed-task = the task was changed elsewhere; reload
err-undo-nothing = the undo changed nothing
err-attach-base64 = attachment is not base64
err-attach-too-large = attachment too large: { $size } bytes (limit { $file } per file, { $total } per save)
err-too-many-presets = too many presets
err-invalid-preset = invalid preset
err-rrule-empty = empty RRULE
err-rrule-freq = RRULE must start with FREQ=
err-rrule = RRULE: { $detail }
err-latlon = lat/lon out of range
err-ics = ics: { $detail }
err-no-calendar-objects = no calendar objects found
err-vcf = vcf: { $detail }
err-no-vcards = no vCards found
err-date-range = date outside the years 1–9999
err-move-unsupported = this event cannot be moved this way; change it in the editor
err-alarm-range = reminder too far from the event (at most 400 years)
err-import-too-large = file too large: { $size } bytes (limit { $limit })
err-import-too-many = too many entries in the file: { $count } (limit { $limit })
err-subscribed-read-only = a subscribed calendar is read-only
err-no-event-or-task = no event or task in this object
err-rule-mode = unknown rule mode { $mode }
err-rule-title = invalid title
err-rule-colour = invalid colour
err-rule-entries = too many rule entries
err-rule-files = a rule cannot embed files
err-category-name = invalid category name
err-rule-scope = unknown rule scope
err-group-empty-id = group name yields an empty id
err-group-exists = group { $id } exists
err-group-individuals = only individuals can join a group
err-group-confirm = confirmation name does not match
err-group-gone = group principal no longer exists
flash-confirm-mismatch = The name you typed does not match.
flash-group-trashed = Group moved to the trash.
flash-saved = Saved.
filter-holidays = Holidays
filter-public = Public holidays
filter-school = School holidays
filter-mine = Only mine
filter-categories = Categories
pick-date = Pick a date
today = Today
nav-prev = Previous
nav-next = Next
cancel = Cancel
view-day = Day
view-week = Week
view-month = Month
view-year = Year
view-more = More
view-weekends = Free weekends
view-vacation = Vacation planner
view-countdown = Countdown wall
view-numbers = Year in numbers
ed-dayline = Toggle the day line
ed-dayline-region = Day line
ed-title = Enter a title
ed-title-label = Title
ed-note-ph = Enter a note (optional)
ed-fmt-bar = Note formatting
ed-fmt-bold = Bold
ed-fmt-italic = Italic
ed-fmt-underline = Underline
ed-fmt-strike = Strikethrough
ed-fmt-heading = Heading
ed-fmt-normal = Normal text
ed-fmt-h1 = Heading 1
ed-fmt-h2 = Heading 2
ed-fmt-h3 = Heading 3
ed-fmt-ul = Bulleted list
ed-fmt-ol = Numbered list
ed-fmt-link = Link
ed-fmt-link-ph = Address, e.g. https://…
ed-fmt-color = Text colour
ed-fmt-mark = Highlight
ed-fmt-none = No colour
ed-fmt-clear = Clear formatting
ed-location = Location
ed-calendar = Calendar
ed-date = Date
ed-from = From
ed-to = To
ed-end-date = End (date)
ed-allday = All day
ed-reminder-0 = At the start
ed-repeat-never = Never
ed-repeat-daily = Daily
ed-repeat-weekly = Weekly
ed-repeat-monthly = Monthly
ed-repeat-yearly = Yearly
ed-repeat-custom = Custom rule …
ed-card-when = When
ed-card-where = Location
ed-card-alarm = Reminder
ed-card-repeat = Repeat
ed-card-cats = Categories
ed-card-note = Notes
ed-add-card = Add card
ed-unlock = Edit
ed-close = Close
ed-cat-add = Add category …
ed-title-new = Create a new event
ed-title-new-task = Create a new task
ed-tpl-head = Copy from a past event
ed-tpl-count = { $n }×
ed-tpl-last = last { $date }
ed-series-hint = Recurring event — changes apply to the whole series.
ed-card-status = Flags
ed-status = Status
ed-st-confirmed = confirmed
ed-st-tentative = tentative
ed-st-cancelled = cancelled
ed-transp = Show as
ed-transp-opaque = busy
ed-transp-transparent = free
ed-class = Visibility
ed-class-public = public
ed-class-private = private
ed-class-confidential = confidential
ed-priority = Priority
ed-prio-high = high
ed-prio-medium = medium
ed-prio-low = low
ed-unset = not set
ed-transp-default = default: busy
ed-class-default = default: public
ed-vis-any = any
ed-vis-hint = Sharees see: { $what }
ed-prio-none = none
ed-view-opaque = shown as busy
ed-view-transparent = shown as free
ed-view-prio = priority { $n }
ed-card-links = Links & attachments
ed-link-url = Website
ed-link-attach = Attachment
ed-link-conf = Conference
ed-link-label = Label
ed-embedded = embedded
ed-lk-paste = Paste a link – its kind is detected
ed-lk-addbtn = Add
ed-lk-search = Search an event or task …
ed-lk-drop = Drop files here or click
ed-lk-drop-sub = up to 2 MB embedded, larger ones as a cloud link
ed-lk-toobig = { $name } is too large (max. 2 MB) – store it as a cloud link
ed-lk-total = embedded: { $n } of 6 MB
ed-lk-conf = Conference
ed-lk-internal = In this calendar
ed-lk-internet = On the internet
ed-lk-join = Join
ed-lk-meeting = { $provider } meeting
ed-lk-link = Link
ed-lk-id = ID
ed-lk-pwd = password in the link
ed-lk-phone = Phone
ed-lk-jitsi = Create a Jitsi room
ed-lk-edit = Edit
ed-lk-remove = Remove
ed-lk-address = Address
ed-lk-notfound = not found
ed-lk-task = Task
ed-lk-event = Event
ed-lk-done = done
ed-lk-download = Download
ed-lk-nothing = No matches
ed-nt-to-people = → People
ed-nt-to-links = → Links
ed-nt-to-cats = → Categories
ed-nt-call = call
ed-nt-mail = write
ed-nt-contact = Contact
ed-nt-cat = Category
ed-ct-n = { $n }
ed-ct-rule = Rules
ed-ct-norule = no rule
ed-ct-lock = Lock
ed-ct-default = Template
ed-ct-over = overridden by { $n }
ed-ct-up = move up
ed-ct-down = move down
ed-ct-newonly = applies to new events
ed-ct-changed = changed
ed-ct-no = no
ed-ct-fields = All day|Calendar|Colour|Location|Reminder|Repeat|Status|Show as|Visibility|Priority|Links|Title
ed-ct-any = any
ed-ct-rulemode = any (not part of the rule), template (prefilled, editable) or lock (fixed)
ed-ct-rule-title = Rule for category { $name }
ed-lk-save-first = Save first, then open
ed-color = Colour
ed-color-cal = calendar colour
ed-geo = Coordinates
ed-geo-map = Pick the position on a map
gm-title = Pick a position
gm-none = No address found
gm-world = World map: drag and zoom to the position, then apply.
gm-error = Map or search unavailable.
ed-address = Address
gm-close = Close
gm-back = Back
ed-unsaved = Really cancel and discard your changes?
ed-loc-swap = Swap address and coordinates
ed-loc-add-coords = Coordinates
ed-loc-add-addr = Address
ed-loc-rm-coords = Drop coordinates
ed-loc-rm-addr = Drop address
ed-err-coords = No coordinates found for the address
ed-err-addr = No address found at the position
ed-err-invalid = Invalid coordinates (latitude, longitude)
ed-coords-hint = latitude, longitude
gm-determine = Determine address
gm-apply = Apply
ed-card-people = People
ed-add-alarm = Reminder
ed-exdates = Exceptions
ed-rdates = Extra dates
ed-every = every
ed-unit-daily = days
ed-unit-weekly = weeks
ed-unit-monthly = months
ed-unit-yearly = years
ed-end = End
ed-end-never = never
ed-end-count = after a count
ed-end-until = on a date
ed-times = times
ed-rr-freqs = Never|Daily|Weekly|Monthly|Yearly
ed-rr-custom-short = Custom
ed-rr-custom-hint = This rule has parts the calendar cannot paint. It is kept as text.
ed-rr-each = every day|every week|every month|every year
ed-rr-in = in
ed-rr-ord = first|second|third|fourth|last
ed-rr-interval = Interval
ed-rr-no-end = no end
ed-rr-count-q = How many times in total?
ed-rr-int-q = Every how many { $u }?
ed-rr-n = every n …
ed-rr-hint-pattern = Click a day = toggle its weekday or day of month
ed-rr-hint-ex = Click an occurrence = exception · a free day = extra date
ed-rr-lg-occ = Occurrence
ed-rr-lg-ex = Exception
ed-rr-lg-rd = Extra date
ed-rr-lg-start = Start
ed-rr-lg-end = End
ed-rr-pick = Pick the end date: click the last day of the series in the calendar.
ed-rr-mode = Click in the calendar
ed-rr-mode-pattern = Pattern
ed-rr-mode-ex = Exceptions
ed-before-start = before start
ed-before-end = before end
ed-at-time = at a time
ed-act-display = Display
ed-act-audio = Sound
ed-act-email = Email
ed-role-organizer = Organizer
ed-role-req = Attendee
ed-role-opt = Optional
ed-role-chair = Chair
ed-role-non = For information
ed-status-accepted = accepted
ed-status-declined = declined
ed-status-tentative = tentative
ed-status-needs = no reply
ed-status-delegated = delegated
ed-cu-group = Group
ed-cu-room = Room
ed-cu-resource = Resource
ed-pe-org-short = org.
ed-pe-opt-short = opt.
ed-pe-book = Open in the address book
ed-pe-book-n = { $n } similar contacts
ed-pe-pick = Which contact?
ed-pe-role = Role
ed-pe-reply = Reply
ed-pe-rsvp = Reply requested
ed-pe-yes = yes
ed-pe-from = stands in for { $n }
ed-pe-to = represented by { $n }
ed-pe-known = in the address book
ed-pe-unknown = not in the address book
ed-h-count = { $n ->
    [one] once
   *[other] { $n } times
}
ed-h-until = until
ed-h-on = on
ed-h-every = every { $n }
ed-h-min = { $n } min
ed-h-before = before
ed-h-hours = { $n } h
ed-h-days = { $n ->
    [one] { $n } day
   *[other] { $n } days
}
ed-h-repeat = repeated { $n }×
ed-h-weeks = { $n ->
    [one] { $n } week
   *[other] { $n } weeks
}
ed-h-after = after start
ed-h-after-end = after end
ed-h-at-start = at the start
ed-h-at-end = at the end
ed-h-repeat-every = every
ed-h-to = to
ed-after-start = after start
ed-after-end = after end
ed-u-minutes = minutes
ed-u-hours = hours
ed-u-days = days
ed-u-weeks = weeks
ed-u-months = months
ed-al-when = When
ed-al-kind = Kind
ed-al-text = Text
ed-al-text-hint = otherwise the event's title
ed-al-subject = Subject
ed-al-body = Message
ed-al-to = To
ed-al-to-hint = email addresses, separated by commas
ed-al-sound = Sound file
ed-al-sound-hint = empty = default sound
ed-al-repeat = Repeat
ed-al-prox-arrive = on arrival
ed-al-prox-depart = on departure
ed-al-prox-connect = car connected
ed-al-prox-disconnect = car disconnected
ed-al-preset = Preset
ed-al-preset-add = Save as preset
ed-al-preset-rm = Remove preset
ed-al-preset-hint = Presets apply to all your events (without the text)
ed-al-preset-at = fixed time – cannot be a preset
ed-al-presets = Presets
ed-al-settings = Settings
ed-al-event = Event
ed-al-missing = time missing
ed-al-to-missing = recipient missing
ct-rail = Quick jump
ct-list = List
ct-table = Table
ct-columns = Columns:
ct-show = Show:
col-phone = Phone
col-email = Email
col-category = Category
col-addressbook = Address book
col-birthday = Birthday
col-address = Address
col-note = Note
col-org = Company
col-open = Open
ct-none = No contacts yet. Create an address book or import a .vcf file in the settings.
ct-new-row = New contact …
ct-given = First name
ct-family = Last name
ct-only-me = only me
tasks-open = open
push-title = Browser notifications
push-hint = Event reminders (VALARM) arrive as push notifications on this device — even with the tab closed.
push-enable = Enable on this device
push-disable = Disable on this device
push-unavailable = Push is not set up on this server (no VAPID key).
push-devices = Registered devices
ct-display-name = Display name
ct-new-title = Create new contact
ct-name-hint = The display name follows first and last name until you change it yourself
ct-nickname = Nickname
ct-prefix = Title / prefix
ct-additional = Middle names
ct-suffix = Suffix
ct-more-names = More name fields
ct-org = Organisation
ct-dept = Department
ct-title = Position
ct-pobox = PO box
ct-ext = Address supplement (building, c/o)
ct-street = Street and number
ct-code = Postal code
ct-city = City
ct-country = Country
ct-bday = Birthday
ct-anniv = Anniversary
ct-date-label = Label, e.g. name day
ct-year-optional = year optional
# the contact date fields (day · month · year, in this order) and the mark between them
ct-ph-d = DD
ct-ph-m = MM
ct-ph-y = YYYY
ct-date-sep = /
ct-card-name = Name
ct-card-tel = Phone
ct-card-email = Email
ct-card-adr = Addresses
ct-card-web = Online
ct-card-im = Messengers
ct-card-work = Work
ct-card-dates = Dates
ct-card-rel = Relationships
ct-card-cats = Categories
ct-card-note = Note
ct-add-tel = Phone
ct-add-email = Email
ct-add-adr = Address
ct-add-url = Website / profile
ct-add-im = Messenger
ct-add-date = Another date
ct-add-rel = Relationship
ct-add-card = Add card
ct-remove-card = Remove card (deletes its data)
ct-remove-card-confirm = Remove this card? Its data will be deleted.
ct-cat-add = Add category …
ct-value = Value
ct-pref = preferred
ct-remove = remove
ct-unlock = Edit
ct-read-only = Shared with you read-only · view only
ct-back = Back to new contact
ct-vcf = Download vCard
ct-days-today = today!
ct-days-in = { $n ->
    [one] in { $n } day
   *[other] in { $n } days
}
ct-turns = turns { $n }
act-call = Call
act-sms = SMS
act-wa = WhatsApp
act-copy = Copy
act-copied = copied
act-mail = Write email
act-open = Open in browser
act-chat = Open chat
act-goto = Go to contact
act-goto-missing = No contact with this name in the address book.
act-osm = OpenStreetMap
act-gmaps = Google Maps
kind-cell = Mobile
kind-home = Home
kind-work = Work
kind-fax = Fax
kind-other = Other
url-website = Website
url-mastodon = Mastodon
url-linkedin = LinkedIn
url-instagram = Instagram
url-other = Other
rel-spouse = Spouse
rel-child = Child
rel-parent = Parent
rel-sibling = Sibling
rel-friend = Friend
rel-colleague = Colleague
rel-contact = Other

## Task editor (shares its cards with the event editor, see templates/editor.html)
ed-card-general = General
ed-card-progress = Progress
ed-start = Start
ed-due = Due
ed-percent = Progress
ed-completed-at = Completed on
ed-tst-open = Open
ed-tst-doing = In process
ed-tst-done = Completed
ed-tst-cancelled = Cancelled
ed-view-pct = { $n } % done
ed-view-done = completed on { $at }
cat-scope-events = Events
cat-scope-tasks = Tasks

## Task views
tk-back = Show completed
tk-back-hint = How far back completed tasks are shown
tk-back-day = Today
tk-back-week = This week
tk-back-month = This month
tk-back-quarter = This quarter
tk-back-year = This year
tk-back-all = Unlimited
tk-v-groups = Groups
tk-v-table = Table
tk-v-board = Board
tk-v-timeline = Timeline
tk-v-deck = Cards
tk-v-history = History
tk-columns = Columns
tk-col-created = Created
set-views = Views
set-views-rules = { $n ->
    [one] { $n } rule
   *[other] { $n } rules
}
set-views-year = Year view
set-views-vacation = Vacation planner
set-views-countdown = Countdown wall
set-views-hint = Choose which events these views highlight. A rule is a category, calendars or both.
set-views-year-hint = Events that match a rule tint their days in the year view, with an icon if you like.
set-views-vacation-hint = Events that match a rule count as vacation. Workdays without public holidays are counted.
set-views-countdown-hint = Events that match a rule appear with their icon on the countdown wall, next to birthdays and holidays.
privacy-views = Share rules and vacation
privacy-views-hint = In Views you choose whether people who see your calendars can adopt your rules and see your vacation days.
err-views-rule = A rule needs a category or at least one calendar.
err-views-too-many = Too many rules in one view.
v-shared-vacations = Others' vacations
v-shared-vacations-hint = Counted from the events you see and the public holidays of each person's region.
set-days = { $n ->
    [one] { $n } day
   *[other] { $n } days
}
set-snaps = { $n ->
    [one] { $n } snap point
   *[other] { $n } snap points
}
set-data = Data
set-push-here = In this browser
set-export-ics = Export (.ics)
set-export-vcf = Export (.vcf)
set-import = Import …
set-new-calendar = New calendar
set-new-addressbook = New address book
set-comp-event = Events
set-comp-todo = Tasks
set-comp-journal = Journal
set-rule = Rule
cat-count-task = { $n ->
    [one] { $n } task
   *[other] { $n } tasks
}
set-region = Region
set-regions-public = Public holidays
set-regions-school = School holidays
set-region-add = Add region
set-regions-none = None
set-regions-n = { $n } regions
set-regions-public-hint = The first region is your own: vacation days and bridge days count by it. Holidays that do not apply in every region carry their regions’ codes, e.g. “Buß- und Bettag (SN)”.
set-regions-school-hint = School holidays that do not apply in every region carry their regions’ codes, e.g. “Winterferien (BY)”.
set-tz-default = Default ({ $tz })
set-colors = Colours
set-colors-hint = Every element with a colour is listed here. The colour picker offers exactly these colours, each named after its source; ＋ adds a new one. A category’s colour is changed in its rule.
set-sources = Holidays: { $public } · School holidays: { $school }
set-src-none = no source
set-pick-search = Search

## server-rendered views (render.rs, more.rs, calendar.rs)
v-after = after
v-all-day = all day
v-at-start = at start
v-attachment = Attachment
v-before = before
v-birthdays-in-the-address-books = { $n ->
    [one] birthday in the address books
   *[other] birthdays in the address books
}
v-bridge-days = Bridge days
v-busiest-weeks = Busiest weeks
v-busy-weekend-days = { $n ->
    [one] busy weekend day
   *[other] busy weekend days
}
v-cancelled = Cancelled
v-coming-up = Coming up
v-confidential = Confidential
v-copy-address = Copy address
v-copy-coordinates = Copy coordinates
v-counting-rule = Counting rule:
v-daily = Daily
v-day-off = day off
v-days = { $n ->
    [one] day
   *[other] days
}
v-days-in-a-row = days in a row
v-density = Density
v-shown-free = Shown as free
v-entitlement-and-rule-in-the-settings = Vacation days and rules in Settings › Views.
v-evenings-booked-from-6-pm = { $n ->
    [one] evening booked (from 6 pm)
   *[other] evenings booked (from 6 pm)
}
v-n-events = { $n ->
    [one] { $n } event
   *[other] { $n } events
}
v-events-per-calendar = Events per calendar
v-events-this-year = { $n ->
    [one] event this year
   *[other] events this year
}
v-extended-by-a-holiday = { $n ->
   *[other] extended by a holiday
}
v-free = free
v-free-weekends = { $n ->
    [one] free weekend
   *[other] free weekends
}
v-high-priority = High priority
v-holidays = Holidays
v-just-passed = Just passed
v-last = last
v-load-per-week = Load per week
v-long-weekend = long weekend
v-low-priority = Low priority
v-medium-priority = Medium priority
v-monthly = Monthly
v-more = more
v-new-year = New year
v-no-bridge-days-this-year = No bridge days this year.
v-no-events = No events
v-new-event = New event
v-no-events-on-this-day = No events on this day.
v-not-congratulated-yet = not congratulated yet?
v-over = over
v-planned = { $n ->
   *[other] planned
}
v-print-ctrl-p = Print: Ctrl+P
v-private = Private
v-public-holiday = Public holiday
v-recurring = Recurring
v-remaining-of = { $n ->
   *[other] remaining of
}
v-school-holidays = School holidays
v-tentative = Tentative
v-today = Today
v-top-right-on-mondays = top right on Mondays
v-trips = { $n ->
    [one] trip
   *[other] trips
}
v-up-to-30-days = up to 30 days
v-vacation = Vacation
v-vacation-days-planned = { $n ->
    [one] vacation day planned
   *[other] vacation days planned
}
v-was = was
v-week-abbr = Wk
v-weekend = Weekend
v-weekends = Weekends
v-weekly = Weekly
v-year-planner = Year planner
v-yearly = Yearly
mon-1 = January
mon-2 = February
mon-3 = March
mon-4 = April
mon-5 = May
mon-6 = June
mon-7 = July
mon-8 = August
mon-9 = September
mon-10 = October
mon-11 = November
mon-12 = December
dow-1 = Mon
dow-2 = Tue
dow-3 = Wed
dow-4 = Thu
dow-5 = Fri
dow-6 = Sat
dow-7 = Sun
dowl-1 = Monday
dowl-2 = Tuesday
dowl-3 = Wednesday
dowl-4 = Thursday
dowl-5 = Friday
dowl-6 = Saturday
dowl-7 = Sunday
date-long = { $dow } { $day } { $month }
date-dm = { $d }/{ $m }
date-fmt = %d/%m/%Y
date-day-title = { $day } { $month } { $year }
date-week = Week { $week } { $year }
date-week-short = W{ $week }
v-rr-every-days = Every { $n } days
v-rr-every-weeks = Every { $n } weeks
v-rr-every-months = Every { $n } months
v-rr-every-years = Every { $n } years
v-rr-on-days = on { $days }
v-rr-ordinal = { $n }.
v-rr-on-nth = on the { $which } { $day }
v-rr-on-monthday = on day { $d }
v-rr-on-date = on { $d } { $month }
v-rr-in-month = in { $month }
v-rr-count = { $n ->
    [one] once
   *[other] { $n } times
}
v-rr-until = until { $date }
v-n-days = { $n ->
    [one] { $n } day
   *[other] { $n } days
}
v-n-hours = { $n ->
    [one] { $n } hour
   *[other] { $n } hours
}
v-n-minutes = { $n ->
    [one] { $n } minute
   *[other] { $n } minutes
}

## app.js (shipped as JSON by layout.html; placeholders are %name, not Fluent variables)
js-yes = Yes
js-no = No
js-discard-ask = Really cancel and discard your changes?
js-close = Close
js-nocal-ro = All your calendars are read-only: no new events can go into them. Create a calendar of your own in the settings.
js-nocal-none = You have no calendar for events yet. Create one in the settings.
js-nocal-go = Create a calendar
js-copied = Copied.
js-copy-failed = Could not copy. The password is shown now, to copy it by hand.
js-ok = OK
js-io-pw-failed = The password could not be created. Try again, or scan the code again.
js-req-offline = No connection to the server.
js-req-offline-bar = Offline – changes cannot be saved right now.
js-req-auth = The login has expired.
js-req-forbidden = You are not allowed to do that.
js-req-notfound = Not found – perhaps deleted elsewhere.
js-req-conflict = Changed elsewhere in the meantime.
js-req-invalid = The input was not accepted.
js-req-busy = The server is busy – please try again in a moment.
js-req-server = The server reported an error – please try again later.
js-req-conflict-ask = This was changed elsewhere in the meantime. Save your version over it or load the other one? (Esc: keep editing)
js-req-mine = Save my version
js-req-theirs = Load the other one (discard my changes)
js-req-vis-shortened = Afterwards you will see this only shortened (the share does not show this level in full). Save anyway?
js-req-vis-gone = Afterwards you will not see this at all (the share does not show this level). Save anyway?
js-req-vis-save = Save anyway
js-req-vis-back = Back to editing
js-req-alarms = Your reminders are not saved in this shared calendar: it keeps only its owner's. Save anyway?
js-req-series-lost = { $n ->
    [one] With the new pattern, %n event changed on its own is lost. Save anyway?
   *[other] With the new pattern, %n events changed on their own are lost. Save anyway?
}
js-req-restored = Your unsaved changes from before the login are back – please check and save them.
js-req-copy = Copying to the clipboard did not work.
js-week = Week %w %y
js-week-short = W%w
js-cal-move-ask = Move “%t” from %a to %b?
js-cal-move-series = “%t” is a recurring event. Move it from %a to %b?
js-cal-move-one = Only this event
js-cal-move-all = Whole series
js-cal-move-yes = Move
js-cal-move-no = Cancel
js-ed-suggNone = No suggestions
js-ed-saved = saved
js-ed-err = Error
js-ed-del = Delete this event?
js-ed-del-one = Delete this event? The other events of the series stay.
js-ed-series-edit = “%t” is a recurring event. What do you want to edit?
js-ed-series-del = “%t” is a recurring event. What do you want to delete?
js-ed-series-ask = Recurring event — when editing or deleting you choose: only this event, this and all following, or the whole series.
js-ed-occ-hint = One occurrence of a series — changes apply to this event only.
js-ed-scope-following = This and all following
js-ed-following-hint = This and all following events — the series splits here; earlier events stay as they are.
js-ed-del-following = Delete this and all following events? The earlier events of the series stay.
js-ed-delRule = Delete this rule? Events keep their values.
js-ed-series = This is a recurring event; the whole series is changed.
js-ed-newEv = New event
js-ed-newTask = New task
js-ed-editEv = Edit event
js-ed-conflict = Changed elsewhere — reload.
js-ed-copied = Copied
js-ed-delTask = Delete this task?
js-search-jump = Jump to
js-search-ev = Events
js-search-ct = Contacts
js-search-tk = Tasks
js-search-none = Nothing found
js-ct-del = Delete this contact?
js-ct-err = Error
js-ct-phone = Phone
js-ct-email = Email
js-ct-create = Create contact
js-ct-save = Save
js-ct-reset = Reset
js-ct-cancel = Cancel
js-ct-delete = Delete
js-ctsort-given = First name
js-ctsort-family = Last name
js-ctsort-bday = Birthday
js-ctsort-email = Email
js-ctsort-none = Not set
js-sort-due = Due
js-sort-done = Completed on
js-sort-prio = Priority
js-sort-pct = Progress
js-sort-title = Title
js-sort-cal = Calendar
js-sort-created = Created
js-set-err = Error
js-set-active = Active on this device.
js-set-denied = Notifications were denied in the browser.
js-set-unsupported = This browser does not support push notifications.
js-set-imported = { $n ->
    [one] %n object imported.
   *[other] %n objects imported.
}
js-set-refused = { $n ->
    [one] %n entry skipped: the share does not take it.
   *[other] %n entries skipped: the share does not take them.
}
js-set-alarms-dropped = { $n ->
    [one] The reminders of %n entry were not taken over: in a shared calendar only its owner's apply.
   *[other] The reminders of %n entries were not taken over: in a shared calendar only its owner's apply.
}
js-set-skipped = { $n ->
    [one] %n entry skipped: the server cannot read it.
   *[other] %n entries skipped: the server cannot read them.
}
js-tk-open = Open
js-tk-doing = In process
js-tk-done = Completed
js-tk-cancelled = Cancelled
js-tk-nodate = No date
js-tk-overdue = Overdue
js-tk-today = Today
js-tk-week = This week
js-tk-later = Later
js-tk-del = Delete this task?
js-tk-err = Error
js-tk-sort = Sort
js-tk-askDone = Mark “%t” as completed?
js-tk-yes = Yes
js-tk-no = No
js-tk-asc = Ascending
js-tk-desc = Descending
js-tk-done_at = completed
js-tk-due = due
js-tk-wasdue = was due
js-tk-empty = Nothing here.
js-tk-prio = Priority
js-tk-pct = % done
js-tk-count = of
js-tk-keys = J/K browse · Space completes · E edits
js-tk-hist = darker = more completed
js-tk-histNone = Nothing completed on that day.
js-tk-nodateBox = Without a date
js-tk-loading = loading …
js-tk-start = Start
js-tk-cats = Categories
js-tk-edit = Edit
js-pick-country = Country
js-pick-tz = Time zone
js-pick-whole = Whole country
js-pick-all = All of %name
js-pick-default = Default (%tz)
js-pick-none = Nothing found
js-region-remove = Remove
js-region-first = Make it your own region
js-region-own = Own
js-regions-none = None
js-regions-n = %n regions
js-snp-min = %n min
js-snp-h = %n h
js-snp-d = { $n ->
    [one] %n day
   *[other] %n days
}
js-snp-w = { $n ->
    [one] %n week
   *[other] %n weeks
}
js-snp-u-min = min
js-snp-u-h = h
js-snp-u-d = days
js-snp-u-w = weeks
js-snp-start = before start
js-snp-end = before end
js-snp-begin = Start
js-snp-finish = End
js-snp-change = Change
js-snp-remove = Remove
js-snp-close = Close
js-snp-add = Add %what
js-snp-amount = Amount
js-snp-bad = Enter a number above 0
js-snp-max = At most 366 days
js-snp-dup = This snap point already exists
js-snp-last = One snap point before the start has to stay
js-snaps-n = { $n ->
    [one] %n snap point
   *[other] %n snap points
}
js-imp-file = File “%file”
js-imp-ev = { $n ->
    [one] %n event
   *[other] %n events
}
js-imp-td = { $n ->
    [one] %n task
   *[other] %n tasks
}
js-imp-jr = { $n ->
    [one] %n journal entry
   *[other] %n journal entries
}
js-imp-taken = from the file: %what
js-imp-f-name = name
js-imp-f-desc = description
js-imp-f-color = colour
js-imp-f-tz = time zone
js-imp-empty = The file holds no events, tasks or journal entries.
js-imp-other = Choose another file …
js-imp-in-file = Contained in the file
js-imp-busy = Importing …
js-imp-done = { $count ->
    [one] “%title” created · %count entry imported
   *[other] “%title” created · %count entries imported
}
js-imp-ct = { $n ->
    [one] %n contact
   *[other] %n contacts
}
js-imp-gr = { $n ->
    [one] %n group
   *[other] %n groups
}
js-imp-ab-empty = The file holds no contacts.
js-vw-rules = { $n ->
    [one] %n rule
   *[other] %n rules
}
js-vw-days-n = { $n ->
    [one] %n vacation day
   *[other] %n vacation days
}
js-vw-cal-gone = Calendar no longer there
js-vw-cat = Category %c
js-vw-cats = Categories %c
js-vw-q = “%c”
js-vw-cats-none = no category chosen
js-vw-categories = Categories
js-vw-cat-any-short = Any
js-vw-cat-new = Another category …
js-vw-cat-any = any category
js-vw-cals-all = All your own calendars
js-vw-cals-theirs = all shared calendars
js-vw-cals-pick = Selection
js-vw-cals-none = no calendar chosen
js-vw-name = Label
js-vw-optional = optional
js-vw-calendars = Calendars
js-vw-color = Colour
js-vw-color-mine = Your colour
js-vw-icon = Icon
js-vw-icon-none = No icon
js-vw-icon-mine = Your icon
js-vw-invalid = Choose a category or at least one calendar, or nothing is saved.
js-vw-done = Done
js-vw-days = Vacation days per year
js-vw-own = Your rules
js-vw-new = New rule
js-vw-up = Move up
js-vw-none = No rule yet.
js-vw-add = Add rule
js-vw-first-wins = When an event matches several rules, the topmost one applies, then the adopted ones.
js-vw-share = Sharing
js-vw-share-rules = People who see your calendars can adopt these rules
js-vw-share-vac = People who see your calendars see your vacation days and rules
js-vw-share-hint = Shared rules only apply to your calendars the person sees anyway. They can change colours and icons for themselves.
js-vw-share-hint-vac = The person sees your vacation days and the vacations in those of your calendars they see anyway.
js-vw-from-others = Shared by others
js-vw-others-none = Nobody shares rules for this with you.
js-vw-others-nobody = Nobody shares calendars with you.
js-vw-others-hint = Adopted rules only apply to the calendars of that person you see. Your colour and icon choice is yours alone.
js-vw-others-hint-vac = Their vacations appear in a lane of their own in the vacation planner, counted from the events you see.
js-vw-adopt = Adopt “%what”
js-vw-del-ask = Delete the rule “%what”?
js-vw-ico-luggage = Suitcase
js-vw-ico-palm = Palm tree
js-vw-ico-plane = Plane
js-vw-ico-party = Party
js-vw-ico-cake = Cake
js-vw-ico-star = Star
js-vw-ico-heart = Heart
js-vw-ico-gift = Gift
js-vw-ico-house = House
js-vw-ico-car = Car
js-vw-ico-briefcase = Briefcase
js-vw-ico-grad = School
js-vw-ico-sun = Sun
js-vw-ico-sofa = Sofa
js-vw-ico-flag = Flag
js-vw-ico-users = People
js-vw-ico-dumbbell = Sport
js-vw-ico-music = Music
js-vw-ico-stethoscope = Doctor
js-vw-ico-pin = Place
js-vw-ico-globe = World
js-color-k-calendar = Calendar
js-color-k-addressbook = Address book
js-color-k-event = Event
js-color-k-task = Task
js-color-k-category = Category
js-color-k-category-task = Task category
js-color-k-holiday = Public holidays
js-color-k-school = School holidays
js-color-src = %kind “%name”
js-color-more = { $n ->
   *[other] + %n more
}
js-color-count = { $n ->
    [one] %n entry
   *[other] %n entries
}
js-color-changed = Recoloured: %n.
js-color-recolor-event = Existing events of the category “%cat” with the old colour: %n. Give them the new colour?
js-color-recolor-task = Existing tasks of the category “%cat” with the old colour: %n. Give them the new colour?
js-color-recolor-yes = Recolour
js-color-recolor-no = Only the rule
js-color-recolored = Recoloured: %n.
js-color-std = Default
js-color-own = Own colour
js-color-ro = subscribed, read-only
js-color-in-rule = Set in the rule
js-color-current = Current colour
js-color-add = New colour …
js-color-inherit-cal = Like the calendar – %cal
js-color-inherited = Inherited: %src
js-color-del = Delete own colour
js-color-del-to = Delete own colour – then: %src
js-color-edit = Change colour
js-color-parents = colour of the category or calendar
js-color-del-q-event = { $n ->
    [one] Delete the own colour of “%name”?
   *[other] Delete the own colour of %n events “%name”?
}
js-color-del-q-task = { $n ->
    [one] Delete the own colour of “%name”?
   *[other] Delete the own colour of %n tasks “%name”?
}
js-color-del-then = Then applies: %src.
js-color-del-seen = Everyone else who uses this calendar sees the change too.
js-color-del-yes = Delete
js-color-pv-allday = All day
js-color-on-light = on light %r : 1
js-color-on-dark = on dark %r : 1
js-color-new = New colour
js-color-for = for %what
js-color-tab-fan = Fan deck
js-color-tab-field = Field & sliders
js-color-close = Close
js-color-apply = Apply
js-color-dist = Distance to the colours in use
js-color-same = Almost the same as %src.
js-color-take = Use that one
js-color-near = hard to tell apart
js-color-similar = similar
js-color-prev = Previous card
js-color-next = Next card
js-color-fan-tone = %fam · tone %n of 5
js-color-fan-near = Nearest tone: %fam %n
js-color-text = Colour as text
js-color-dice = Random, readable colour
js-color-sugg = Suggestions
js-color-bad = Not a colour – e.g. #2f6fed, tomato or rgb(20 120 200)
js-color-m-simple = Simple
js-color-m-rgb = RGB
js-color-m-oklch = OKLCH
js-color-hue = Hue
js-color-sat = Saturation
js-color-light = Lightness
js-color-chroma = Chroma
js-color-red = Red
js-color-green = Green
js-color-blue = Blue
js-color-fam-red = Red
js-color-fam-coral = Coral
js-color-fam-orange = Orange
js-color-fam-mustard = Mustard
js-color-fam-lime = Lime
js-color-fam-green = Green
js-color-fam-teal = Teal
js-color-fam-sky = Sky
js-color-fam-blue = Blue
js-color-fam-indigo = Indigo
js-color-fam-violet = Violet
js-color-fam-berry = Berry
js-color-fam-earth = Earth
js-color-fam-slate = Slate
js-color-g-calendar = Calendars
js-color-g-addressbook = Address books
js-color-g-holiday = Holidays
js-color-g-category = Categories · events
js-color-g-category-task = Categories · tasks
js-color-g-event = Events with their own colour
js-color-g-task = Tasks with their own colour
js-color-g-offer = { $n ->
    [one] In the colour picker · %n colour
   *[other] In the colour picker · %n colours
}
js-cfo-block-event = Calendar & events
js-cfo-block-task = Tasks
js-cfo-btn = Optimise colours
js-cfo-title = Optimise colours
js-cfo-sub-event = Calendars, events, their categories, public and school holidays – everything the calendar view shows together
js-cfo-sub-task = Tasks and their categories – calendar colours stay as they are
js-cfo-scope = Scope
js-cfo-rec = recommended
js-cfo-l0 = Gentle
js-cfo-l0-text = Only entries with exactly the same title, and events of the same category, get one shared colour – the one used most among them. Nothing is pulled apart.
js-cfo-l1 = Tidy
js-cfo-l1-text = Titles with the same word stem (“Holiday”, “Holidays”) and abbreviations (“OC” for “On call”) belong together too. Nearly identical colours of different things are pulled apart.
js-cfo-l2 = Order
js-cfo-l2-text = Category, calendar and holidays set their family's colour instead of the majority. Colours that are hard to tell apart are pulled apart.
js-cfo-l3 = Balanced
js-cfo-l3-text = Like “Order”, but colours that merely look alike are pulled apart as well. Fewer colours, all easy to tell apart.
js-cfo-l4 = Thorough
js-cfo-l4-text = Title series such as “Project: …” become one family too, unless two categories say otherwise. Pulled apart generously.
js-cfo-l5 = New palette
js-cfo-l5-text = Everything from “Thorough”, and every family gets a new colour from professional palettes (Apple, Google Calendar) – as far apart as possible. Only calendars and holidays keep theirs. Changes the most.
js-cfo-m-colors = Colours %a → %b
js-cfo-m-similar = Too similar %a → %b
js-cfo-m-changes = Changes: %n
js-cfo-manual = Changed by you: %n
js-cfo-discard = discard all
js-cfo-h-now = Elements today
js-cfo-h-act = Action
js-cfo-h-after = Colour after
js-cfo-help = Drag an element on the left by its handle ⠿ up or down: onto another action = unify it there, onto a gap between two actions = an action “Separate” of its own. ⊘ leaves an element out. Tap a colour on the right = choose it yourself. The middle box leaves a whole action out.
js-cfo-empty = Nothing to improve at this level.
js-cfo-empty-hint = Move the slider to the right for more suggestions.
js-cfo-t-unify = Unify
js-cfo-t-separate = Separate
js-cfo-t-repaint = New colour
js-cfo-tag-split = separated by you
js-cfo-tag-moved = changed by you
js-cfo-tag-pin = your colour
js-cfo-man-moved = moved
js-cfo-man-split = separated
js-cfo-on = ✓ Changes: %n
js-cfo-none = ✓ nothing to change
js-cfo-off = left out – tap
js-cfo-off-t = Leave this action out
js-cfo-on-t = Do this action again
js-cfo-why-pin = chosen by you
js-cfo-why-split = separated by you
js-cfo-why-std = default colour (%kind)
js-cfo-why-cal = colour of the calendar “%name”
js-cfo-why-cat = colour of the category “%name”
js-cfo-why-most = most used colour (%n×)
js-cfo-why-pal = palette colour, far from the others
js-cfo-why-same = new colour: the old one is the same as for “%other”
js-cfo-why-near = new colour: the old one is hard to tell from “%other” (%d)
js-cfo-why-none = everything left out
js-cfo-excl-state = left out, stays as it is
js-cfo-ro = subscribed, read-only
js-cfo-stay = already has the colour
js-cfo-grip = Drag up or down
js-cfo-unmove = Back to where it was
js-cfo-excl = Do not change this element
js-cfo-incl = include
js-cfo-incl-t = Include again
js-cfo-entries = Entries: %n
js-cfo-new = new
js-cfo-edit = change
js-cfo-unpin = Restore the suggestion
js-cfo-pick = Choose another colour
js-cfo-drop-join = Drop: unify here
js-cfo-drop-split = Drop: an action “Separate” of its own
js-cfo-n-moved = Because of your colour for “%a”, “%b” gets a new colour.
js-cfo-n-same = Your colour for “%a” is the same as for “%b”.
js-cfo-n-near = Your colour for “%a” is hard to tell from “%b” (distance %d).
js-cfo-n-both = You chose both colours yourself.
js-cfo-n-cal = Calendar colours do not give way – choose another colour.
js-cfo-n-hol = Holiday colours stay – choose another colour.
js-cfo-n-fixed = This colour stays as it is.
js-cfo-n-full = There is no room left to give way.
js-cfo-n-excl = (left out)
js-cfo-n-light = Your colour for “%a” is hard to see on a light background.
js-cfo-n-dark = Your colour for “%a” is hard to see on a dark background.
js-cfo-n-cats = The categories %list will share one colour.
# a quoted text in this language's marks (search hits, reminder text, colour notes)
js-quoted = “%t”
js-cfo-n-cal-event = This also changes the colour of the calendar “%a” on the task page.
js-cfo-n-cal-task = This also changes the colour of the calendar “%a” in the calendar view.
js-cfo-ask-level = Changed by hand: %n (colours chosen, elements moved or left out). With the scope “%level” everything is recomputed and these changes are lost.
js-cfo-ask-yes = Discard and change
js-cfo-ask-discard = Discard all changes you made by hand?
js-cfo-discard-yes = Discard
js-cfo-apply = Apply
js-cfo-failed = Not changed: %n.

# top-bar search: help, history, all results
search-help = Search help
search-help-words = More terms narrow the search further.
search-or = or
search-help-scope = Search only events, contacts or tasks:
search-help-cat = Search by category (events of every year):
search-help-cat-space = with spaces:
search-help-cat-ex = Work
search-help-cat-ex2 = Team East
search-scope-ev = event
search-scope-ct = contact
search-scope-tk = task
search-help-date = A date like “3/15”, “March 2027” or “2027” jumps there.
search-help-all = The preview shows only the best matches; Enter in the search field shows all. There the period can be widened from ±2 years to all years.
search-help-hist = Searches go to the history (Settings → Search); Tab takes the grey suggestion into the field.
search-key-focus = search field
search-key-move = select
search-key-open = open / all
search-key-tab = jump to suggestion
search-key-esc = close
set-search = Search
set-search-off = Do not keep
set-search-forever = Unlimited
set-search-year = 1 year
set-search-hist = Search history
set-search-keep = Keep for
set-search-hint = A search goes to the history as soon as you open a result, ask for all results or edit several of them. A click on it, or Tab, puts it into the search field. Older entries delete themselves after the chosen time.
set-search-entries = Entries
set-search-clear = Clear history
set-search-empty = No searches kept yet.
set-search-rm = Remove
set-search-uses = searched { $n }×
set-search-clear-ask = Clear the whole search history?
js-search-all = Details / All results
js-search-of = %n of %total
js-search-hist = History
js-search-histRm = Remove from history
js-search-dlg = All search results
js-search-tabAll = All
js-search-close = Close
js-search-keys = ↑ ↓ select · Enter open · Esc close
js-search-span = Period
js-search-span2 = ±2 years
js-search-spanAll = All years
js-cat-search = Show in search
js-cat-rename = Rename
js-cat-rule-new = Create rule
js-cat-rule-edit = Edit rule
js-cat-delete = Delete
js-cat-q-event = event: category:%cat
js-cat-q-task = task: category:%cat
js-cat-rename-q = New name for “%cat”:
js-cat-cancel = Cancel
js-cat-new = Create
js-cat-new-q = Name of the new category:
js-cat-merge = “%to” already exists. Merge “%cat” and “%to” into one category?
js-cat-existing = existing
js-cat-create = create “%name”
js-cat-merge-yes = Merge
js-cat-delete-q-event = { $n ->
    [one] Delete category “%cat” and remove it from %n event?
   *[other] Delete category “%cat” and remove it from %n events?
}
js-cat-delete-q-task = { $n ->
    [one] Delete category “%cat” and remove it from %n task?
   *[other] Delete category “%cat” and remove it from %n tasks?
}
js-cat-delete-q-empty = Delete category “%cat” and its rule?
js-cat-done-event = { $n ->
    [one] %n event changed. Undo in the history.
   *[other] %n events changed. Undo in the history.
}
js-cat-done-task = { $n ->
    [one] %n task changed. Undo in the history.
   *[other] %n tasks changed. Undo in the history.
}
js-cat-skipped = { $n ->
    [one] %n entry in someone else's or a read-only calendar stays unchanged.
   *[other] %n entries in other people's or read-only calendars stay unchanged.
}
js-cat-failed = { $n ->
    [one] %n entry could not be changed.
   *[other] %n entries could not be changed.
}
js-cp-own = own calendar
js-cp-group = group %by
js-cp-write = shared by %by · %by sees the change
js-cp-read = read-only · stays unchanged
js-cp-cals = Calendars
js-cp-affects = Rules or views of %names use this category and stop matching there.
js-cp-affects-more = { $n ->
    [one] Rules or views of one more person may be affected.
   *[other] Rules or views of %n more people may be affected.
}
js-cp-noundo = Changes in calendars of %names cannot be undone from your history.
js-cp-views = View rules
js-cp-view-year = Year view: %rule
js-cp-view-countdown = Countdown wall: %rule
js-cp-view-vacation = Vacation planner: %rule
js-cp-view-drop = the rule is removed
js-cp-view-keep = only “%cat” is removed, the rule stays for: %others
js-cp-views-follow = These view rules follow: %rules.
js-cp-view-stay = the rule stays as it is
js-cp-views-noundo = The change to the view rules cannot be undone.
js-cat-gone = Category deleted.
js-cat-renamed = Category renamed.
js-cat-rename-where = Rename “%cat” – in which calendars?
js-cat-delete-where = Remove “%cat” – from which calendars?
js-cat-rename-to = New name
js-cat-rest = { $n ->
    [one] %n entry keeps the old name.
   *[other] %n entries keep the old name.
}
js-cat-sec-own = Own
js-cat-sec-write = Shared (write access)
js-cat-sec-read = Read-only
js-cat-conflict = Two spellings with different rules – save the rule to keep one.
js-cat-others = Different rule:
js-cat-adopt-q = Adopt %who's rule for “%cat”?
js-cat-adopt-yes = Adopt
js-cat-adopt-mine = Your rule
js-cat-adopt-theirs = %who's rule
js-cat-adopt-none = none
js-cat-adopted = Adopted %who's rule.
js-undo = Undo
js-rx-lock = lock
js-rx-default = template
js-rx-title = Title
js-rx-allday = All day
js-rx-color = Colour
js-rx-where = Location
js-rx-alarm = Reminder
js-rx-min = { $n ->
    [one] %n minute before
   *[other] %n minutes before
}
js-rx-repeat = Repeat
js-rx-status = Status
js-rx-transp = Show time as
js-rx-class = Visibility
js-rx-priority = Priority
js-rx-link = Link
js-ct-shared-lock = lock does not hold here: shared calendar
js-ct-lock-own = Locks hold in your own calendars and your groups'. In shared calendars they only prefill new entries.
js-vw-cat-unused = No event carries this category any more.
js-search-only = Only %what
js-search-series = %n events
js-search-why = Found in
js-search-f-title = Title
js-search-f-location = Place
js-search-f-cats = Category
js-search-f-person = Person
js-search-f-email = E-mail
js-search-f-link = Link
js-search-f-note = Note
js-search-f-related = Linked
js-search-f-status = Status
js-search-f-geo = Coordinates
js-search-f-coll = Collection
js-search-f-name = Name
js-search-f-org = Organisation
js-search-f-job = Job title
js-search-f-affix = Name affix
js-search-f-im = Messenger
js-search-f-address = Address
js-search-f-web = Website
js-search-f-rel = Relation
js-search-f-phone = Phone
js-search-f-bday = Birthday
js-search-f-anniv = Anniversary
js-search-f-date = Date
js-search-f-due = Due
js-search-f-start = Start
js-search-f-done = Done on
js-search-k-word = whole word
js-search-k-prefix = word start
js-search-k-joined = written together
js-search-k-chain = word starts
js-search-k-inside = inside a word
js-search-k-gaps = letters left out
js-search-k-typo = like “%m”
js-search-k-phone = digits
js-search-k-date = date

# first start (js/onboarding/*.js): the overview and the hints that lead to each setting
js-onb-start-title = First steps
js-onb-go-settings = Before you can use PractiCal, a few settings are still missing.
js-onb-go-settings-b = Click this gear at any time to reach the program settings.
js-onb-back = Back to all settings.
js-onb-back-b = Nothing is open here. The next point is one level up.
js-onb-tz-title = Time zone
js-onb-tz-row = Set your local time zone.
js-onb-tz-row-b = This adjusts the times in calendar events to your local clock.
js-onb-tz-act = Proposed: %tz
js-onb-tz-act-b = Find your zone in the list, or confirm the proposal. Every event without a zone of its own will then be counted in it.
js-onb-regions-title = Public holidays
js-onb-regions-row = Adjust the region of the public holidays shown.
js-onb-regions-none = Show no public holidays
js-onb-tz-keep = Keep the proposal
js-onb-regions-row-b = Pick your region so the calendar draws the public holidays. Without a region they stay out.
js-onb-regions-add = Add to the public holidays shown in the calendar.
js-onb-regions-add-b = You may add several, if you want the public holidays of more than one region shown.
js-onb-school-title = School holidays
js-onb-school-row = Adjust the region of the school holidays shown.
js-onb-school-row-b = Pick the region whose school holidays you want shown — it may differ from the one for public holidays. Without a region no holiday periods are drawn.
js-onb-school-none = Show no school holidays
js-onb-done-title = All set up
js-onb-done-body = Every basic setting is in place. You will find each of them where I showed it to you.
js-onb-done-go = Let’s go
js-onb-school-add = Add to the school holidays shown in the calendar.
js-onb-school-add-b = More than one is allowed here too, if you want the school holidays of several regions shown.
js-onb-either = { $n ->
    [one] One way is ringed.
   *[other] All %n ways are ringed — take the one that suits you.
}
js-onb-calendar-title = Calendar
js-onb-calendar-row = Create or import calendars and address books.
js-onb-calendar-row-b = None exists yet — and without a calendar there is nowhere an event can be created.
js-onb-calendar-ways = Three ways to a calendar.
js-onb-calendar-ways-b = Create one if you are starting fresh. Import if you are leaving your old calendar application behind — the events move over once. Sync if you want to keep using it alongside — then the two sides stay together.
js-onb-addressbook-title = Address book
js-onb-addressbook-row = Create or import calendars and address books.
js-onb-addressbook-row-b = Contacts still need an address book — without one there is nowhere a contact can be created.
js-onb-addressbook-ways = Three ways to an address book.
js-onb-addressbook-ways-b = Create one if you are starting fresh. Import if you are leaving your old contacts application behind — the contacts move over once. Sync if you want to keep using it alongside.
js-onb-name = Give it a name.
js-onb-name-b = The name shows in the list and on every device later. Colour and components are prefilled.
js-onb-make = Every field is prefilled with a default.
js-onb-make-b = You can change anything, or just create it and adjust later.
js-onb-import = Choose the file and import it.
js-onb-import-b = The collection is made from the file; you can rename it afterwards.

## change history (/history): values and labels (domain::history_text), placeholders %name
hx-unit-min = min
hx-unit-h = h
hx-unit-d = days
hx-unit-w = weeks
hx-al-before = %n before
hx-al-after = %n after
hx-al-at-start = at the start
hx-al-end = relative to the end
hx-alarm = Reminder
hx-rr-daily = daily
hx-rr-weekly = weekly
hx-rr-monthly = monthly
hx-rr-yearly = yearly
hx-rr-daily-n = every %n days
hx-rr-weekly-n = every %n weeks
hx-rr-monthly-n = every %n months
hx-rr-yearly-n = every %n years
hx-rr-until = until %date
hx-prio-high = high
hx-prio-mid = medium
hx-prio-low = low
hx-v-tentative = tentative
hx-v-confirmed = confirmed
hx-v-cancelled = cancelled
hx-v-needs-action = open
hx-v-in-process = in progress
hx-v-completed = done
hx-v-public = public
hx-v-private = private
hx-v-confidential = confidential
hx-v-opaque = busy
hx-v-transparent = free
hx-file = File
hx-a-coll = Calendar / address book
hx-a-override = Occurrence on %date
hx-a-summary = Title
hx-a-dtstart = Start
hx-a-dtend = End
hx-a-duration = Duration
hx-a-due = Due
hx-a-completed = Completed
hx-a-percent-complete = Progress
hx-a-location = Location
hx-a-geo = Coordinates
hx-a-description = Note
hx-a-valarm = Reminder
hx-a-rrule = Repeat
hx-a-exdate = Exceptions
hx-a-rdate = Extra dates
hx-a-categories = Categories
hx-a-color = Colour
hx-a-attendee = Attendees
hx-a-organizer = Organizer
hx-a-status = Status
hx-a-class = Visibility
hx-a-transp = Busy
hx-a-priority = Priority
hx-a-url = Link
hx-a-attach = Attachment
hx-a-conference = Conference
hx-a-related-to = Linked to
hx-a-fn = Name
hx-a-n = Name (parts)
hx-a-nickname = Nickname
hx-a-tel = Phone
hx-a-email = E-mail
hx-a-adr = Address
hx-a-bday = Birthday
hx-a-anniversary = Anniversary
hx-a-org = Company
hx-a-title = Job title
hx-a-role = Role
hx-a-note = Note
hx-a-photo = Photo
hx-a-impp = Messenger
hx-a-related = Relationship
hx-a-acknowledged = Reminder dismissed
hx-a-dtstamp = Timestamp
hx-a-last-modified = Last modified
hx-a-sequence = Revision
hx-a-created = Created
hx-a-rev = Revision

hx-al-to = to %who
hx-al-repeat = repeated %n×, every %every
hx-prio-none = none
hx-v-action-display = Display
hx-v-action-audio = Sound
hx-v-action-email = E-mail
hx-v-action-procedure = Procedure
hx-v-prox-arrive = on arrival
hx-v-prox-depart = on leaving
hx-v-prox-connect = on connecting
hx-v-prox-disconnect = on disconnecting
hx-v-accepted = accepted
hx-v-declined = declined
hx-v-delegated = delegated
hx-v-chair = chair
hx-v-req-participant = required
hx-v-opt-participant = optional
hx-v-non-participant = for information
hx-v-individual = person
hx-v-group = group
hx-v-resource = resource
hx-v-room = room
hx-v-unknown = unknown
hx-v-parent = parent
hx-v-child = child
hx-v-sibling = sibling
hx-t-home = home
hx-t-work = work
hx-t-cell = mobile
hx-t-fax = fax
hx-t-pager = pager
hx-t-text = text
hx-t-video = video
hx-t-main = main
hx-t-iphone = iPhone
hx-t-other = other
hx-t-pref = preferred
hx-t-spouse = spouse
hx-t-child = child
hx-t-parent = parent
hx-t-sibling = sibling
hx-t-friend = friend
hx-t-colleague = colleague
hx-a-x-alt-desc = Note (formatted, Outlook)
hx-a-styled-description = Note (formatted)
hx-a-image = Image
hx-a-contact = Contact
hx-a-resources = Resources
hx-a-comment = Comment
hx-a-x-abdate = Other date
hx-a-x-abrelatednames = Relationship
hx-a-x-socialprofile = Profile
hx-a-gender = Gender
hx-a-kind = Kind
hx-a-member = Member
hx-a-source = Source
hx-a-lang = Language
hx-a-tz = Time zone
hx-a-url-work = Link
hx-a-deathdate = Date of death
hx-a-logo = Logo
hx-a-label = Address label
hx-a-prodid = Application
hx-a-version = Format version
hx-a-x-microsoft-cdo-busystatus = Busy (Outlook)
hx-a-x-apple-travel-advisory-behavior = Travel advisory (Apple)
hx-a-x-apple-structured-location = Location with coordinates (Apple)
hx-a-vlocation = Location (block)
hx-a-participant = Participant (block)
hx-a-vresource = Resource (block)

## change history page (history.js, shipped with its data)
hxj-title = Changes
hxj-count = { $n ->
    [one] %n change
   *[other] %n changes
}
hxj-zoom = Time window
hxj-days = %n days
hxj-q = Filter: title, values, person, device, #no
hxj-filter = Filter
hxj-view = View
hxj-v-map = Line map
hxj-v-list = List with details
hxj-today = Today
hxj-yesterday = Yesterday
hxj-now = now
hxj-k-event = event
hxj-k-task = task
hxj-k-contact = contact
hxj-kp-event = events
hxj-kp-task = tasks
hxj-kp-contact = contacts
hxj-bulk-colors = Colours applied (“%name”)
hxj-bulk-colors-rm = Own colour deleted (“%name”)
hxj-bulk-cat-rename = Category “%name” renamed to “%to”
hxj-bulk-cat-delete = Category “%name” deleted
hxj-bulk-import = Import
hxj-bulk-import-name = Import “%name”
hxj-src-ui = This app
hxj-src-dav = Device (sync)
hxj-src-import = Import
hxj-src-undo = Undo
hxj-act-create = created
hxj-act-update = changed
hxj-act-move = moved
hxj-act-delete = deleted
hxj-act-restore = restored
hxj-act-take = taken over
hxj-s-undo = %who undid %ref
hxj-s-bulk = %who %act %n %kinds
hxj-s-event = %who %act the event %title
hxj-s-task = %who %act the task %title
hxj-s-contact = %who %act the contact %title
hxj-s-take-event = Event %title created, taken over by %who
hxj-s-take-task = Task %title created, taken over by %who
hxj-s-take-contact = Contact %title created, taken over by %who
hxj-undone-short = undone
hxj-quoted = “%t”
hxj-more = { $n ->
   *[other] and %n more
}
hxj-empty = (empty)
hxj-coll-gone = (deleted)
hxj-attr-occurrence = Single occurrence of a series
hxj-st-reverts = undoes %ref
hxj-st-undone = undone by %ref
hxj-st-inactive = inactive · element deleted by %ref
hxj-dot-undone = undone
hxj-dot-inactive = inactive
hxj-why-undone = Already undone (%ref).
hxj-why-inactive = Inactive: the element was removed with %ref.
hxj-why-gone = The element is gone (%ref) – undo the delete first.
hxj-why-exists = The element exists again.
hxj-why-same = The element is already as it was.
hxj-why-coll = The calendar or address book is deleted.
hxj-why-access = No write access to this calendar or address book.
hxj-undo = Undo
hxj-undo-warn = Undo – with a warning
hxj-undo-anyway = Undo anyway
hxj-cancel = Cancel
hxj-err = That did not work.
hxj-ask = Undo %ref?
hxj-done = %ref undone → new change %id.
hxj-w-later = { $n ->
    [one] “%title” gets deleted. The later change (%refs) goes inactive with it.
   *[other] “%title” gets deleted. The %n later changes (%refs) go inactive with it.
}
hxj-w-conflict = “%label” was changed later%by. Undo overwrites “%cur” with “%old”.
hxj-w-skip = Skipped: “%title” – %why
hxj-f-kinds = Type
hxj-f-srcs = Source
hxj-f-who = Person
hxj-f-acts = Action
hxj-f-colls = Calendar / address book
hxj-f-attrs = Changed attribute
hxj-f-period = Period
hxj-f-status = Status
hxj-p-all = { $n ->
    [one] Everything (%n day)
   *[other] Everything (%n days)
}
hxj-p-today = Today
hxj-p-yesterday = Yesterday
hxj-p-7 = Last 7 days
hxj-p-30 = Last 30 days
hxj-p-custom = Period …
hxj-fs-all = All
hxj-fs-active = Active
hxj-fs-undone = Undone
hxj-st-only-active = active only
hxj-st-only-undone = undone/inactive only
hxj-only-el = Only “%title”
hxj-only-el-tip = Show only this element
hxj-with-tech = with technical
hxj-show-tech = Show technical changes
hxj-reset = Reset filters
hxj-lg-hollow = undone / inactive
hxj-lg-arc = Undo jumps back
hxj-empty-window = No change in this time window.
hxj-before-window = { $n ->
    [one] %n matching change lies before the window –
   *[other] %n matching changes lie before the window –
}
hxj-retention = { $n ->
    [one] The history reaches back %n day (to %date). Older changes are removed daily.
   *[other] The history reaches back %n days (to %date). Older changes are removed daily.
}
hxj-close = Close
hxj-tech = technical
hxj-col-before = Before
hxj-col-after = After
hxj-col-now = Now
hxj-col-el = Element
hxj-present = present
hxj-new = new
hxj-note-create = Created with:
hxj-note-delete = Deleted was:
hxj-note-restore = Restored was:
hxj-note-take = Taken over was:
hxj-same-as-after = = After
hxj-pv-no = Cannot be undone
hxj-pv-plain = The change is taken back.
hxj-pv-note = The undo is a new change itself and can be taken back again.
hxj-see = see %ref
hxj-pick = Pick a change on the left.
hxj-back = List
hxj-hist-of = History of “%title”
hxj-ruler = Time ruler
hxj-none = Nothing found.
hxj-born = Created %date
hxj-born-k = Created
hxj-older = Load older changes

# first start (domain::onboarding): the language gate and the way back to the hints
onb-lang-title = Language
onb-lang-ask = PractiCal speaks your browser's language. Is that right?
onb-lang-go = Continue
onb-lang-later = Later: Settings › General › Language
onb-reopen = First steps
onb-reopen-hint = Shows the setup hints again. Whatever you already confirmed stays confirmed.
err-onboarding-step = Unknown setup step.
err-lang = No such language.

# --- remote import and sync (domain::remote)
calendar-sync = Sync a calendar …
addressbook-sync = Sync an address book …
set-remote-import = Import from Nextcloud
set-remote-sync = Sync with Nextcloud
rm-server = Server address
rm-connect = Sign in …
rm-connect-hint = You sign in at Nextcloud itself, in a new browser window. PractiCal never sees your password and only gets an app password, which you can revoke in Nextcloud at any time.
js-rm-waiting = Waiting for you to confirm in the other window …
rm-waiting = Waiting for you to confirm in the other window …
rm-scope-hint = Nextcloud also lets an app password reach your files. You can switch that off for this password under “Security” in Nextcloud.
rm-pick = What would you like to take over?
rm-pick-hint = Several at once is fine. Only your own calendars and address books are offered: Nextcloud does not hand a shared one over in full — private events are missing entirely, confidential ones shrink to “Busy”.
rm-owner-hint = Applies to every collection you picked. If a group owns them, every member sees and edits them — with a sync, their changes also reach your server.
js-rm-nothing = There is nothing here to take over.
js-rm-readonly-src = read only (Nextcloud allows no writing)
rm-import-go = Import once
rm-link-go = Set up the sync
rm-direction = Direction
rm-both = Both ways
rm-pull = Read only
js-rm-both-hint = Changes travel both ways. If both sides change the same event, Nextcloud wins — your version stays in the change history and can be brought back from there.
rm-both-hint = Changes travel both ways. If both sides change the same event, Nextcloud wins — your version stays in the change history and can be brought back from there.
js-rm-pull-hint = Nextcloud is only read. Nothing there is changed.
rm-every = Sync every
rm-minutes = minutes
rm-every-hint = Your own changes go out at once. This interval is for asking Nextcloud.
rm-links = Sync
rm-never = has not run yet
rm-now = Sync now
rm-remove = Stop syncing
js-rm-remove-hint = The collection and its entries stay in PractiCal. Only the connection is dropped and the app password deleted at Nextcloud.
rm-remove-hint = The collection and its entries stay in PractiCal. Only the connection is dropped and the app password deleted at Nextcloud.
rm-ran = Last sync
rm-by = Set up by
err-remote-kind = Unknown kind of collection.
err-remote-href = The server pointed at an address outside itself.
err-remote-discover = No calendar access was found on this server.
err-remote-login = Signing in at Nextcloud did not work.
err-remote-auth = The app password is no longer valid. Please sign in again.
err-remote-status = Nextcloud answered with { $status }.
err-remote-net = Nextcloud could not be reached ({ $what }).
err-remote-busy = Nextcloud asks for a { $seconds } second pause.
err-remote-gone = This collection no longer exists on the server.
err-remote-no-key = A lasting sync needs a key the server does not have. A one-off import still works.
err-remote-too-many = No more syncs are possible.
err-remote-wait = Just ran — please wait a moment.
err-remote-both-maker = Only the person who set up this sync can let it write to the other server.
err-remote-read-only = The other server only lets this collection be read.
err-remote-not-offered = This collection is no longer offered.
hxj-src-sync = Sync
err-remote-skipped = Some entries could not be synced. The next round tries them again.
err-remote-cut = The answer from Nextcloud was incomplete. The next round tries again.
err-remote-big = The answer from Nextcloud was too large (limit { $limit } bytes).
err-remote-already-linked = This calendar is already being synced.
err-remote-unreachable = Nextcloud could not be reached.
js-onb-remote = Enter the address, then sign in.
js-onb-remote-b = The address of your Nextcloud, e.g. nextcloud.example.com. The sign-in then happens at Nextcloud itself, in a new window; PractiCal never sees your password.
js-onb-remote-sync = Enter the address, then sign in.
js-onb-remote-sync-b = Like the import, except the connection stays: changes then travel both ways. You can also choose “read only”.
js-onb-remote-pick-cal = Connected. Choose the calendars and start the import.
js-onb-remote-pick-cal-b = All your calendars are already ticked. Untick what should stay behind, then click “Import once”.
js-onb-remote-pick-ab = Connected. Choose the address books and start the import.
js-onb-remote-pick-ab-b = All your address books are already ticked. Untick what should stay behind, then click “Import once”.
js-onb-remote-sync-pick-cal = Connected. Choose the calendars and set up the sync.
js-onb-remote-sync-pick-cal-b = All your calendars are already ticked. Untick what should not be synced, check direction and interval, then click “Set up the sync”.
js-onb-remote-sync-pick-ab = Connected. Choose the address books and set up the sync.
js-onb-remote-sync-pick-ab-b = All your address books are already ticked. Untick what should not be synced, check direction and interval, then click “Set up the sync”.
src-nextcloud = From Nextcloud …
set-sync-calendar = Sync a calendar
set-sync-addressbook = Sync an address book
sync-hint = The calendar stays connected to the other application: changes travel both ways. Pick the source.
imp-choose-vcf = From a .vcf file …
js-onb-from = Where should the entries come from?
js-onb-from-b = From a file you exported, or straight from Nextcloud. Either way it is fetched once and nothing is remembered afterwards.
js-onb-sync = What should it sync with?
js-onb-sync-b = The connection stays: what you change here shows up there, and the other way round.
rm-server-ph = nextcloud.example.com
rm-doing = Taking it over …
js-rm-doing-title = Taking it over …
js-rm-entry-count = { $n ->
    [one] 1 entry
   *[other] { $n } entries
  }
js-rm-need-server = Please enter the address of your Nextcloud.
err-remote-no-server = A server address is needed.
err-remote-bad-server = That is not a server address. Something like nextcloud.example.com is expected.
err-remote-bad-direction = That is not a direction.
err-remote-https = The address must be reachable over https:// — otherwise the password and your events would travel in the clear.
err-remote-private = That address is not on the open internet. For safety the server only reaches public addresses; an internal server has to be allowed by the operator.
js-rm-need-pick = Please pick at least one.
js-rm-doing = Fetching %name … (%n of %of)
js-rm-took = { $n ->
    [one] %n taken over.
   *[other] %n taken over.
}
js-rm-failed = { $n ->
    [one] %n not taken over.
   *[other] %n not taken over.
}

# PractiCalUploader (domain::uploader; only with PRACTICAL__UPLOADER=true)
err-calendar-read-only = this calendar is read-only
err-no-writable-calendar = There is no calendar new events can be written to. Create a calendar in the settings.
err-name-too-long = the name is too long (60 characters at most)
err-uploader-ics = invalid event in the upload: { $uid }
err-uploader-too-many = Too many calendars or events in one upload.
hxj-src-uploader = PractiCalUploader
wiz-uploader-sub = Outlook for macOS
upl-label = Uploader
upl-title = Connect PractiCalUploader
upl-text = Install PractiCalUploader on the Mac that runs Outlook. How is described at
upl-device = Device name
upl-owner = Calendars belong to
upl-create = Connect
upl-done-title = Uploader connected
upl-done-text = You choose which Outlook calendars are uploaded on the Mac: “practicaluploader calendars”.
upl-gone-text = The connection details are shown only once. Set the uploader up again: a device that never connected is removed by itself after a day.
upl-gone-title = Connection details no longer shown
upl-config = Connection details
upl-wait-3 = This command makes the uploader connect for the first time right away:
upl-wait-2 = Paste these connection details and finish with Ctrl-D. You see the password in them only now.
upl-wait-1 = Run this command on the Mac:
upl-wait-title = Set up the uploader
upl-wait-label = Set up
upl-owner-foot = The uploaded calendars belong to you or to the chosen group. Which Outlook calendars, you choose on the Mac later.
err-calendar-managed = A PractiCalUploader manages this calendar. Deselect it there, or delete the device under “Connected devices”.
err-uploader-other-device = Another PractiCalUploader already manages the calendar { $key }.
upl-del-title = Disconnect { $name }
upl-del-calendars = Also delete these calendars
upl-del-also = Also delete { $name }
upl-del-hint = Ticked calendars go to the trash. The others stay read-only; you can delete them later. If you connect the uploader again, it takes its calendars back.
upl-del-go = Disconnect device
upl-managed-hint = A PractiCalUploader manages this calendar. Remove it in the uploader (deselect it) or together with the device under “Connected devices”.
ed-read-only = Read-only calendar · view only
ed-al-share = A shared calendar keeps only its owner's reminders: yours are not saved.

# Sharing calendars and address books (state::Collections, domain::sharing)
err-share-trash-href = the owner has an entry with this name in the trash; choose another name
err-share-foreign-uid = this event already exists in the calendar under another name
err-share-uid-changed = the UID of an existing entry cannot change
err-share-level = you can only change what you see in full
err-share-read-only = this is shared with you read-only
err-share-owner = you cannot share with the owner itself
err-share-owner-member = members of the owning group already have full access
err-share-unknown = no user or group with this name or e-mail address
err-share-gone = this share does not exist any more
err-share-ambiguous = this name and this e-mail address belong to different users
err-share-not-shareable = birthday calendars and subscriptions cannot be shared
err-visibility = confidential events may not show more than private ones
err-group-busy = another change of this group is running; try again in a moment
share-title = Sharing
share-shared-by = Shared by
share-read = Read only
share-write = Read and write
share-group-note = The group manages its members itself; members can add others.
share-members = Members now: { $list }
share-access-of = Access of { $name }
share-none = Not shared with anyone.
share-end = End share
share-end-of = End the share with { $name }
confirm-unshare = End the share with { $name }? The collection disappears there.
share-with = Share with
share-with-ph = Name or e-mail address
share-sugg = Suggestions
privacy-title = Privacy
privacy-sharing = Sharing
privacy-find = Findable when sharing
privacy-find-both = Name and e-mail
privacy-find-id = Name
privacy-find-email = E-mail
privacy-find-none = Not findable
privacy-by-id = By name and user name
privacy-by-email = By e-mail address
privacy-no-email = None known yet
privacy-find-hint = If you like, other users can be offered your user name or e-mail address as a suggestion when they share calendars and address books. Anyone who knows your full user name or address can share with you without one. The setting only decides whether others find you in suggestions: people who share with you or are in a group with you see your name and user name.
privacy-vis-hint = You can set the visibility of your events to “private” or “confidential”. In the calendar you then decide how these events appear in shared calendars.
share-access = Access
share-go = Share
share-uploader-hint = Share an uploader calendar read-only: the next upload overwrites changes.
share-remove = Remove from my list
confirm-share-remove = Remove “{ $name }” from your list? The owner keeps the collection.
confirm-share-remove-group = Remove “{ $name }” for the whole group “{ $group }”? Every member loses access; the owner keeps the collection.
js-share-confirm = Share with %name?
js-share-members = Members now: %list
vis-title = What others see
vis-hint = How private and confidential events of this calendar appear to everyone you share it with, in every app. Unless set, both stay hidden.
vis-of = Visibility: { $kind }
vis-l0 = Not at all
vis-l1 = Only the time
vis-l2 = Time and title
vis-l3 = Time, title and place
vis-l4 = Everything
vis-apps-hint = Confidential events never show more than private ones. Devices that already loaded an event keep it until they sync again.
flash-shared = Shared.
flash-unshared = Shares ended.

# one change to many entries (js/bulk.js), the search field's filters (js/search-fill.js)
err-bulk-field = this field cannot be changed for several entries
err-bulk-allday = all day: a time needs its beginning too
err-bulk-series-zone = this series is stored in another time zone; please change its time on its own
err-bulk-alarm-date = no reminder without a date
js-search-ins = Insert a search filter
js-search-ins-event = Events only
js-search-ins-task = Tasks only
js-search-ins-contact = Contacts only
js-search-ins-cat = Category
js-search-ins-src = Source
js-search-ins-src-sub = Calendar or address book
js-search-ins-title = Title
js-search-ins-title-sub = exactly this title
js-search-ins-color = Colour
js-search-ins-color-sub = a colour of its own
js-search-w-event = { search-scope-ev }
js-search-w-contact = { search-scope-ct }
js-search-w-task = { search-scope-tk }
js-search-v-cat = Categories
js-search-v-cal = Calendars
js-search-v-ab = Address books
js-search-v-col = Colours
js-search-v-none = No match
js-search-v-ro = read only
js-bulk-all = Select all
js-bulk-none = Select none
js-bulk-edit = Edit
js-bulk-pick = Select %t
js-bulk-ro = Read only: cannot be changed
js-bulk-keys = Click a row to open · tick the box to select · Shift+click selects up to here
js-bulk-h-event = { $n ->
    [one] Edit %n event
   *[other] Edit %n events
}
js-bulk-h-contact = { $n ->
    [one] Edit %n contact
   *[other] Edit %n contacts
}
js-bulk-h-task = { $n ->
    [one] Edit %n task
   *[other] Edit %n tasks
}
js-bulk-hint = “various” means: the values differ and stay as they are. What you change applies to all.
js-bulk-series = { $n ->
    [one] One entry is a series: the change applies to the whole series.
   *[other] %n entries are series: the change applies to the whole series.
}
js-bulk-skipped = { $n ->
    [one] One selected entry is read-only and stays as it is.
   *[other] %n selected entries are read-only and stay as they are.
}
js-bulk-mixed = various
js-bulk-revert = Take the change back
js-bulk-clear = Empty for all
js-bulk-changes = { $n ->
    [one] %n change
   *[other] %n changes
}
js-bulk-nochange = Nothing changed yet
js-bulk-cat-add = Add a category to all
js-bulk-cat-part = %n of %total
js-bulk-cat-new = new
js-bulk-cat-give = Give %c to all
js-bulk-cat-rm = Remove %c from all
js-bulk-cat-keep = %c: take the change back
js-bulk-cat-hint = Dashed: only some have it. Without a click that stays.
js-bulk-lock-shared = { $n ->
    [one] Your locks do not hold in shared calendars: %n entry keeps its values.
   *[other] Your locks do not hold in shared calendars: %n entries keep their values.
}
js-bulk-need-from = Please give “From” too
js-bulk-ask-event = { $n ->
    [one] Change %n event?
   *[other] Change %n events?
}
js-bulk-ask-contact = { $n ->
    [one] Change %n contact?
   *[other] Change %n contacts?
}
js-bulk-ask-task = { $n ->
    [one] Change %n task?
   *[other] Change %n tasks?
}
js-bulk-ask-add = Add category
js-bulk-ask-rm = Remove category
js-bulk-empty = empty
js-bulk-save = { save }
js-bulk-yes = Change
js-bulk-back = Back
js-bulk-done-event = { $n ->
    [one] %n event changed.
   *[other] %n events changed.
}
js-bulk-done-contact = { $n ->
    [one] %n contact changed.
   *[other] %n contacts changed.
}
js-bulk-done-task = { $n ->
    [one] %n task changed.
   *[other] %n tasks changed.
}
js-bulk-failed = { $n ->
    [one] %n entry was left unchanged:
   *[other] %n entries were left unchanged:
}
js-bulk-share = { $n ->
    [one] %n entry will then be in a share where you see it shortened or not at all. Change it anyway?
   *[other] %n entries will then be in a share where you see them shortened or not at all. Change them anyway?
}
js-bulk-share-alarm = { $n ->
    [one] %n entry is in a share, which keeps only its owner’s reminders. Change it anyway?
   *[other] %n entries are in a share, which keeps only its owner’s reminders. Change them anyway?
}
js-bulk-del-event = { $n ->
    [one] Delete %n event? A series is deleted whole.
   *[other] Delete %n events? A series is deleted whole.
}
js-bulk-del-contact = { $n ->
    [one] Delete %n contact?
   *[other] Delete %n contacts?
}
js-bulk-del-task = { $n ->
    [one] Delete %n task?
   *[other] Delete %n tasks?
}
js-bulk-gone-event = { $n ->
    [one] %n event deleted.
   *[other] %n events deleted.
}
js-bulk-gone-contact = { $n ->
    [one] %n contact deleted.
   *[other] %n contacts deleted.
}
js-bulk-gone-task = { $n ->
    [one] %n task deleted.
   *[other] %n tasks deleted.
}
js-bulk-undone = Undone.
js-bulk-undo-no = Could not undo: something has changed since, or entries are in a calendar shared with you. Check it under “Changes”.
js-bulk-al-before = %t before
js-bulk-al-own = own setting
js-bulk-color-std = inherited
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
js-bulk-f-ab = Address book
js-bulk-f-web = Web site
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
js-bulk-o-allday-1 = yes
js-bulk-o-allday-0 = no, with a time
js-bulk-o-class-PUBLIC = { ed-class-public }
js-bulk-o-class-PRIVATE = { ed-class-private }
js-bulk-o-class-CONFIDENTIAL = { ed-class-confidential }
js-bulk-o-alarm-none = { ed-prio-none }
js-bulk-o-alarm-0 = { ed-reminder-0 }
search-help-src = Search in one calendar or address book only:
search-help-ins = The + button in the search field inserts these filters and suggests their values.
