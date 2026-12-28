<!-- docs-nav:top -->
<p><a href="https://xarif.gitlab.io/docker/practical/"><b>← Back to gallery and documentation</b></a></p>
<!-- /docs-nav -->

# Features

This page is a guided tour of PractiCal. It shows what each part of the app does, most of it with a screenshot.
Read it to find out whether PractiCal fits your needs, or to discover a feature you have not used yet.

PractiCal is a web app for the calendars, contacts and tasks that [RustiCal](https://github.com/lennart-k/rustical)
stores. It speaks German, English, French and Spanish. It has a light and a dark colour scheme, and it works in
desktop browsers and on phones. All screenshots show synthetic demo data.

> [!note]
> A few terms come up often on this page:
>
> - **CalDAV** and **CardDAV** are the standard protocols that calendar and contact apps use to sync. RustiCal is a
>   CalDAV/CardDAV server.
> - A **DAV client** is any app that syncs this way, for example DAVx⁵ on Android, Apple Calendar or Thunderbird.
> - **iCalendar** (`.ics`) and **vCard** (`.vcf`) are the file formats for events, tasks and contacts.

## The first start

The first time you open PractiCal, it asks one question: your language. The guess comes from your browser, so
usually you only confirm it. Clicking a language shows the question in that language straight away, so you can read
what you are choosing; only the button ends it. The answer decides every word you read afterwards, which is why it
comes first and on its own.

After that a speech bubble points at the settings button and tells you what is still missing: your time zone, the
region for public holidays, the region for school holidays, a calendar and an address book (one of a group you are
in counts too). There is nothing else —
no list to work through and no buttons in the bubble. You go where you like, in any order, and the bubble follows:
it points at the place where that setting lives and walks you there click by click — the settings button, then the
row, then the control. You end up having made the setting yourself, in the place you will find it again next time.
Walk into another unfinished setting and the bubble takes that one up instead.

A bubble has a red edge, because it is not a remark but something waiting for you. It stays until you have answered
that point, and the next one takes its place. When the last one is answered, PractiCal says so once and gets out of
the way.

Answering does not always mean changing something. Taking the time zone that is proposed to you is an answer, and
so is picking a city. For the holidays there is nothing proposed — without a region PractiCal draws no holidays at
all — so the bubble offers to show none, and that is an answer too. The first holiday region you name is copied to
the other list, because one region usually answers both; from then on the two are independent.

Creating your first calendar or address book, PractiCal suggests a name so you need not invent one; clicking the
field hands you the whole word, so typing replaces it.

To walk through the hints again later: **Settings › First steps**.

## Calendar

The calendar has four main views: **Day**, **Week**, **Month** and **Year**. The year view is a planner for the
whole year. Public and school holidays appear in every view.

<img src="images/01-day.webp" alt="The day view: today's agenda, a timeline of the day and the month at a glance." width="100%">

The day view shows today's agenda, a timeline of the day and the month at a glance.

There are three ways to create an event here. **New event** stands before the first and after the last event of the day.
A double click on a free spot between or below the events does the same. The timeline on the right holds the whole day
and scrolls: click a free time for an event of one hour, or drag over the hours it should last.

<img src="images/02-week.webp" alt="A week with work, personal, sports and family events side by side." width="100%">

The week view puts repeating events and the calendars of the whole family side by side.
An event that lasts several days shows its bar on its first day of the week; a thin line in its color runs down
through the days it lasts.

<img src="images/03-month.webp" alt="October at a glance: work, personal, sports and the shared family calendar, holidays and an all-day trip." width="100%">

The month view shows all your calendars at once, together with holidays and events that last several days. Each week's
first day carries its calendar week ("KW 46") beside the number, faint until the pointer rests on the month.

When a day has more events than fit, it says "+N more". Point at the day, move the keyboard focus to it, or tap
"+N more", and the day opens over its neighbours to show all of them. It grows downwards. Near the bottom of the month
it grows upwards too, and then lists its events from the top in order of time. Bars of events that last several days
keep their place, so they stay unbroken.

On a phone, every event of a day is a dot in its colour, over all the rows the day has; "+N" counts the ones past
them. A tap picks the day, and the list below shows all of its events. The picked day shows a + button: tap it, or
tap the day once more, to create an event there.

A click on an event's title opens it. A click on the empty space after the title picks the day, so a full day is
still easy to pick. Bars of events that last several days open wherever you click them.

<img src="images/04-year-planner.webp" alt="The whole year on one page: public and school holidays, vacations and the first event of every day." width="100%">

The year planner fits the whole year on one page. It shows public and school holidays, the events your view rules
mark (each rule with its colour and icon, see [Views](#views)) and the first event of every day. When several rules mark
a day, they share its width in the order of the rules, as icons alone.

Point at a day to see everything on it: a small window beside the day names the public holiday, every event with its
whole title and its time, and the school holidays. On a touch screen, tap the day.

### Move an event to another day

In the week and month views, drag an event to another day with the mouse. The time stays the same, only the day
changes. For an event that lasts several days, the day you hold it by goes to the day you drop it on, and the other
days move with it. While you drag, every day the event will cover is marked.

- To reach a day that is not on screen, hold the event near the top or bottom edge. The week view scrolls; the month
  view turns to the previous or next month, and keeps turning while you stay there.
- To jump further, rest on a week or month in the timeline on the right.
- Press Escape to stop dragging without moving anything.

When you drop the event, PractiCal asks before it moves it. For a repeating event, you choose whether to move only
this event or the whole series. When the whole series moves, its pattern follows: a weekly event on Wednesdays moved
by a day happens on Thursdays. A few patterns can't follow a move, such as "the last weekday of the month". PractiCal
then says so, and you change the event in the editor instead.

Dragging works with a mouse or a pen. On a touch screen, a finger scrolls the view as before.

### Move through time with a swipe

On a trackpad or a touch screen, one swipe moves one month in the month view and one year in the year view. A
sideways swipe switches to the next view, one view per swipe: the next switch waits until the swipe has come to rest.

### Extra views under "More"

The **More** menu holds four views that answer specific questions about your year.

<img src="images/05-free-weekends.webp" alt="Every weekend of the year, free or planned, with long weekends extended by a public holiday." width="100%">

**Free weekends** lists every weekend of the year and shows whether it is free or planned. A weekend that a public
holiday makes longer shows as a long weekend.

<img src="images/06-vacation-planner.webp" alt="Vacations against school and public holidays, with planned and remaining vacation days." width="100%">

The **vacation planner** counts your vacation days against your yearly entitlement. Weekends and public holidays do
not count. Which events are vacations and how many days you have is set under [Views](#views). People who share
their calendars and their vacation with you appear in lanes of their own, with their planned and remaining days.

<img src="images/07-countdown.webp" alt="Days until the next birthdays, vacations and holidays." width="100%">

The **countdown wall** shows how many days are left until the next birthdays, holidays and the events your countdown
rules pick, each with the rule's icon, up to a year ahead. The birthdays come from your contacts. A series counts
once, at its next date.

<img src="images/08-year-in-numbers.webp" alt="Statistics of the year: events per calendar, load per week, busy evenings and weekends." width="100%">

**Year in numbers** shows statistics of the year: events per calendar, the load per week, and busy evenings and
weekends.

### Show and hide calendars

The filter button at the top right shows or hides each calendar, the public holidays and the school holidays; the
contacts page does the same for address books. A blue eye means shown, a grey struck-through eye means hidden.

Star a row to get a quick switch for it: a bookmark ribbon in the row's color that hangs from the top edge, left of
the filter button. One click on it shows or hides that calendar without opening the filter; a hidden calendar's
ribbon is rolled up. Your stars are saved with your account and show up
on every device.

### Holidays

PractiCal shows public and school holidays for the regions you pick in the settings. You can pick more than one
region. The first one is your own: vacation days and bridge days count by it, even while the filter hides public
holidays. If your own region is a whole country, only its nationwide holidays count as days off.

Where the holiday data comes from, and how to turn it off, is described in
[configuration.md](configuration.md#holidays).

### Live updates

When you change something on your phone or in a desktop app, the change appears in every open PractiCal tab within
seconds. You do not need to reload the page.

## The editor for events and tasks

Events and tasks open in the same editor. It opens in **view mode**, so you cannot change anything by accident. To
edit, select **Edit**.

Every dialog has its buttons in the same places: the main action (Edit, Save, Create, Apply) on the far right, Close
or Cancel left of it, and rare or dangerous actions such as Delete on the left. Cancel asks before it drops changes; on an entry
you are editing it goes back to view mode. On a computer, Esc is Cancel, ⌘ Enter (Ctrl Enter) is the main action and
⌘ Backspace (Ctrl Backspace) is Delete, which asks first; each button shows its key.

Beside an event, the editor shows its whole day as a small metro map that you can scroll, from midnight to
midnight. It opens with the event in the middle. Each timed event of the day is a line in its calendar's colour, from
its start to its end. Events at the same time get their own lines. Each title stands at its start, in the event's
colour, and no title covers another. The event you have open is drawn bolder and follows its date and times as you
type them, a new event too; events that overlap it stand beside it. Calendars that you hide in the filter are left
out, except the calendar of the event you have open. The narrow bar between the day and the cards hides the day («)
and shows it again (»).

The title and the note share one field at the top. The first line is the title; Enter goes down into the note, and
Backspace at the start of the note goes back up. The note can be formatted as in Outlook: bold, italic, underline,
strikethrough, headings, lists, links, text colour and highlight, from the bar at the bottom of the field or with
⌘ B, ⌘ I and ⌘ U. Text you paste keeps that formatting; anything else is removed.

Other calendar apps store formatted notes in different ways, and PractiCal reads and writes all of them: Outlook
and Evolution, Thunderbird, Google, and the iCalendar standard for formatted text (RFC 9073). Every app also gets the
note as plain text, so apps without formatting (Apple, Android) show it too. If such an app changes the note, PractiCal
shows the new text and drops the old formatting the next time you save the note. A note you do not change stays
exactly as it was, even when you change something else in the event.

<img src="images/17-event-view.webp" alt="An event opened read-only: its day beside it, time, location, people, a reminder and a note." width="100%">

In view mode, the editor shows only the cards that have data. This event has a time, a location, people, a reminder
and a note.

<img src="images/18-event-edit.webp" alt="The same event in edit mode: every property as an editable card." width="100%">

In edit mode, every property is an editable card. **Add card** adds the ones that the event does not have yet. These
are the cards:

- **When**: date, time, all-day, calendar and colour.
- **Location**: an address search with suggestions, and a map.
- **People**: the organiser and the attendees.
- **Reminders**: see [Reminders](#reminders).
- **Repeat**: see [Repeating events](#repeating-events).
- **Links and attachments**: web links, video-call links and files. Files up to 2 MB are embedded. For a larger
  file, add a cloud link instead.
- **Flags**: status, free or busy, priority and visibility. Visibility is a slider with a symbol over each step:
  public, private or confidential (unset counts as public; a click on a symbol picks it too). The card shows itself
  for an event that is private or confidential. In a calendar that is shared, a line below the slider says what the
  people it is shared with see of this event. If you write through a share and would afterwards see the event only
  shortened or not at all, the editor asks before it saves. A task has the slider in its general card.

In the note, type `@` for a contact, `#` for a category and `!` for an event; PractiCal suggests them as you type.

PractiCal keeps every iCalendar property that it does not show. If another calendar app wrote extra data into an
event, that data is still there after you edit the event in PractiCal.

### Repeating events

The **Repeat** card sets how often an event comes back: daily, weekly, monthly or yearly. A series can run without
an end, or until a date.

<img src="images/29-recurrence.webp" alt="A weekly event in edit mode: the repeat card with its preview calendar, and the colour that the category rule Sports sets." width="100%">

The card has a preview calendar that marks every occurrence. You can click in it in two modes:

- **Pattern**: a click on a day switches its weekday (or its day of the month) on or off.
- **Exceptions**: a click on an occurrence skips that date. A click on a free day adds it as an extra date.

A change in this card applies to the whole series.

When you move the start date of a series, its skipped dates stay skipped. A skipped date that is still a date of the
series stays where it is, for example in a daily series, in a series on named weekdays, or after a move by whole
weeks. A skipped date that the series no longer has moves with the series, for example from Monday to Tuesday when a
weekly series moves from Monday to Tuesday. Extra dates move along in that case too. The preview calendar shows the
result before you save.

#### One event of a series

When you open an event of a series from a view and choose Edit or Delete, PractiCal asks whether you mean **only this
event**, **this and all following** or the **whole series**, as Outlook does:

- **Only this event**: you change one date of the series, for example its time, title or place. It stays part of the
  series, and the other dates stay as they are. It has no Repeat card of its own and stays in the series' calendar.
  Deleting it removes only this date.
- **This and all following**: the series splits at this date. The earlier dates stay as they are; from this date on,
  a new series continues with your change, and the dates you changed on their own move along with it. Deleting ends
  the series before this date. On the first date of a series this choice is the same as the whole series, so
  PractiCal does not offer it there.
- **Whole series**: the change applies to every date. A date that you changed on its own keeps what you changed, and
  takes everything else from the series. For example, the series moves from 10:00 to 11:00: a date with a changed
  title moves to 11:00 as well, a date that you moved to 14:00 stays at 14:00.

If a new pattern no longer has a date that you changed on its own, for example a weekly series that becomes every
second week, that change is lost. PractiCal says how many dates this affects and asks before it saves. You can undo
the save in the history.

### Reminders

The **Reminders** card shows each reminder as a pin on a time strip, for example "15 min before". You can drag a
pin along the strip, or pick one of your presets. The points that the strip snaps to are set in the settings.

PractiCal can also send reminders as browser notifications (Web Push). You switch them on per browser in the
settings. The server needs a key for this: see [configuration.md](configuration.md#web-push-reminders).

### Category rules and title templates

A **category rule** fills in fields for every event or task with a certain category. In the example below, the rule
for "Work" adds a 15-minute reminder and the office address.

<img src="images/28-category-rule.webp" alt="The rule of the category Work: every event with this category gets a 15-minute reminder and the office as its location." width="100%">

Each field in a rule has one of two modes:

- **Template**: the rule pre-fills the field. You can still change it in the event.
- **Lock**: the rule fixes the field. You cannot change it in the event.

A rule can set fields such as the colour, all-day, reminders, location and priority. There are rules for events and
rules for tasks. If an event has several categories with rules, the category that is higher up in the event wins.
You find the rules under **Settings → Categories**.

The colour works differently from the other fields: it is **inherited**, not filled in. An event without a colour of its
own shows the colour of its category's rule, or else the colour of its calendar. When you change the rule, every event of
the category shows the new colour at once, also the ones that existed before. If some events have the old colour stored
(versions before 0.41 wrote it into the event), PractiCal asks whether they should get the new one, too. An event's own colour wins over a template;
a lock wins over everything.


> [!note]
> A lock only holds inside PractiCal, in your own calendars and your groups' calendars. In a calendar someone shares
> with you, the events are that person's, so there a lock only pre-fills new events, like a template. In a group
> calendar every member's locks apply: if two members lock a category to different values, each save changes the
> event to the saver's (not the colour: each member sees their own rule's). Other calendar apps can still change any field.
>
> The inherited colour is yours alone. Other calendar apps, exported files and people you share a calendar with
> show the calendar's colour; the members of a group see the colours of their own rules.

#### Categories across shared calendars

A category is its name. "Holiday" and "holiday" are the same category, wherever it comes from.
**Settings → Categories** lists every category in the calendars you see, in up to three blocks:

| Block | A category is listed here when it is used in … |
|---|---|
| Own | one of your own calendars or your groups' calendars (or you created it, or keep a rule for it) |
| Shared (write access) | a calendar shared with you for writing, but none of your own |
| Read-only | only calendars you cannot change: read shares, subscriptions, uploaded calendars |

When you rename or delete a category, PractiCal asks in which calendars. Your own and your groups' calendars are
ticked, calendars shared with you for writing are not, and read-only calendars cannot be chosen. A category renamed
in only some calendars keeps its old name in the others, so you then have two categories. The dialog also names the
owner of a shared calendar when their rules or views use the category.

Your [view rules](#views) can use a category too. A rename changes them along with it. When you delete a category,
the dialog lists the view rules that use it, and you choose which ones lose it. A rule is ticked when it would have
nothing left to match. A rule with other categories keeps those; a rule with no other category is removed.
If the category is in none of your own or your groups' calendars, you cannot undo the change to the view rules; the
dialog says so.

You can undo a rename or delete in the
history, together with the rule and view changes it made. Changes in a calendar someone shares with you belong to
that person's history, so you cannot undo them from yours; the dialog says so when you tick such a calendar.

Your category rules are your own. By default, when you share a calendar with someone (directly, or with a group they
are in), they can see your rule for a category they see too. Being in a group together, or them sharing a calendar
with you, is not enough. In turn, when someone shares a calendar with you and their rule differs from yours, the
category shows their name: click it to compare the two rules and adopt theirs. To keep your rules to yourself, switch
off **Share my category rules** under Settings → Categories. People who can write to your calendars then only see, in
their rename and delete dialog, that the rules of one more person may be affected, never whether you have a rule for
that category.

**Title templates** need no setup. When you type the title of an earlier event, PractiCal offers that event as a
template.

## Tasks

Tasks have six views. All of them share one sort order and one time range.

<img src="images/09-tasks-list.webp" alt="Tasks grouped by due date, with progress and categories and the task editor docked beside the list." width="100%">

**Groups** sorts tasks by due date: overdue, today, this week, later and so on. The task editor opens beside the
list.

<img src="images/10-tasks-table.webp" alt="All tasks as a sortable table with configurable columns." width="100%">

**Table** shows all tasks as a sortable table. You choose the columns.

<img src="images/11-tasks-board.webp" alt="A kanban board: tasks in columns by status." width="100%">

**Board** is a kanban board with one column per status.

<img src="images/12-tasks-timeline.webp" alt="Tasks with a start and a due date as bars on a timeline." width="100%">

**Timeline** draws tasks that have a start and a due date as bars.

<img src="images/13-tasks-deck.webp" alt="One task at a time as a card deck, worked through with the keyboard." width="100%">

**Cards** shows one task at a time. You work through the deck with the keyboard.

<img src="images/14-tasks-done.webp" alt="What got done: completed tasks by day with a heat map." width="100%">

**History** shows the tasks you completed, by day, with a heat map.

A task can have a priority, progress, a start and a due date, a status, categories, a location and links. Tasks open
in the same editor as events.

<img src="images/19-task-view.webp" alt="A task opened read-only: start and due date, progress, a category and a note." width="100%">

This task is in view mode. It shows its start and due date, progress, a category and a note.

<img src="images/20-task-edit.webp" alt="The same task in edit mode." width="100%">

The same task in edit mode.

## Contacts

The address book is a list or a table. You choose which columns to show and how to sort them. Each address book has
its own colour.

<img src="images/15-contacts-list.webp" alt="The address book as a list with a letter rail, the selected contact beside it." width="100%">

The list has a letter rail for quick jumps. The selected contact opens beside it.

<img src="images/16-contacts-table.webp" alt="The address book as a table with phone, email, categories and birthdays." width="100%">

The table shows phone numbers, email addresses, categories and birthdays at a glance.

Contacts open in an editor with a view mode and an edit mode, like events. A contact can have phone numbers, email
addresses, postal addresses, dates, an organisation, messengers, relationships and notes. PractiCal keeps every
vCard property that it does not show.

<img src="images/21-contact-view.webp" alt="A contact opened read-only: phone, email, address, organisation, birthday and a note." width="100%">

<img src="images/22-contact-edit.webp" alt="The same contact in edit mode." width="100%">

## Search

One search field covers events, contacts and tasks. It understands dates, and it remembers your recent searches: a
click on one puts it back into the field.

<img src="images/25-search.webp" alt="One search box for events, contacts and tasks, with results from all three." width="100%">

The **+** button in the search field inserts a filter. You can also type them:

| Filter | Finds |
| --- | --- |
| `event:`, `contact:`, `task:` | Only this kind. It goes first |
| `category:Work` | Entries with this category, from all years. Several categories must all match |
| `source:Private` | Entries in this calendar or address book. Several sources are alternatives |
| `title:"Team lunch"` | Entries with exactly this title, from all years |
| `color:#00c7be` | Events and tasks that have this colour of their own, from all years. A colour name works, too |

After `category:`, `source:` and `color:`, the field suggests the values you have. A name with a space needs quotes, and the
suggestion adds them: `source:"Team East"`.

The drop-down shows the top 5 hits per kind. Press Enter for the full result dialog. It shows up to 200 hits per kind,
and up to 2,000 with a filter.

A search word also finds longer words that contain it: `holiday` lists "Winterholiday" too.

### Change many entries at once

In the result dialog, tick the entries you want to change. Shift+click ticks a range, and each kind has buttons to
select all or none. Then choose **Edit**.

The form shows the values that all entries share. Where they differ, it says "various", and nothing changes unless you
enter a value. What you enter applies to every ticked entry. Categories are different: you add or remove single ones, and
the others stay. The bin deletes all ticked entries.

**All day** turns events into day-long ones: their days stay, their times go. The way back needs a start time.

- PractiCal lists your changes and asks before it saves.
- The whole edit is one step in the [change history](#change-history). The message after saving offers an undo.
- A change to a series applies to the whole series.
- An entry that cannot be changed is named with the reason. The others are saved.
- Read-only entries show a lock instead of a tick box.
- Recurrence, attendees, links and files are not part of the form, nor are a contact's name, phone numbers, email
  addresses and birthday.
- A category you add brings the locks of its rule along: title, all day, place, status, show as, visibility and
  priority. The form shows them before you save. In calendars someone shares with you, they do not apply.
- A rule's templates, reminders, links and recurrence are not applied here. Its colour shows at once.

## Colours

The colour manager lists every colour in one place: calendars, categories, events, tasks, holidays and address
books.

<img src="images/23-colours.webp" alt="Every colour in use: calendars, holidays, category rules, and events and tasks with a colour of their own." width="100%">

Events and tasks are listed when they have a colour of their own, grouped by title. In each row, the magnifier searches for
exactly these entries (`title:`, `source:` and `color:`), the pencil changes their colour, and the bin deletes it: they then inherit their colour again, from
their category's rule or their calendar. You can undo each step in the [change history](#change-history).

The colour picker shows a bin, too, wherever something has a colour of its own but could inherit one: events and tasks,
holidays, calendars and address books shared with you, and view rules you took over from someone.

Over time, colours drift apart. The same kind of event ends up in three shades of blue, while two unrelated things
share almost the same green. The **colour optimiser** cleans this up.

<img src="images/24-colour-optimiser.webp" alt="Suggestions to merge near-duplicate colours and pull apart colours that look alike, as a flow from element to new colour." width="100%">

The optimiser has six levels. Each level does more than the one before it.

| Level | What it does |
| --- | --- |
| Gentle | Gives entries with exactly the same title, and events of the same category, one shared colour. Pulls nothing apart. |
| Tidy | Also groups titles with the same word stem ("Holiday", "Holidays") and abbreviations. Pulls apart nearly identical colours of different things. |
| Order | Lets the category, calendar or holidays set the colour of their group. Pulls apart colours that are hard to tell apart. |
| Balanced | Like Order, but also pulls apart colours that merely look alike. |
| Thorough | Also treats title series such as "Project: …" as one group. |
| New palette | Like Thorough, and gives every group a new colour from professional palettes. |

Before anything changes, the optimiser lists every change with its reason. You can drag an element to another
action, or leave it out. Calendars, holidays and colours that someone picked on purpose stay as they are. Entries in
calendars shared with you stay as they are too: they are their owner's. Your groups' calendars count as your own.

## Change history

The change history records every change, whether it came from the browser or from a DAV client. For each change, it
shows which device made it and what changed.

<img src="images/30-history.webp" alt="The change history as a list: an undone change with its before and after values, and the history of that event." width="100%">

You can undo any change, including a delete. Undo even works after RustiCal has purged a deleted object for good.
An undo is a new change itself, so you can undo it again.

The history has two views: a line map over time, and a list with details. By default, it keeps changes for 90 days.
The server admin can change this period.

When an import or a sync with a linked remote calendar brings in objects, each object becomes a change of its own. It is
marked **taken over** rather than new, and it is dated when the object was originally created, taken from the
object's own creation or modification date. An object created before the history's retention period gets no change,
and neither does one that carries no date at all (many contacts): it existed before, and nothing says when. Once a
calendar or address book is deleted for good (emptied from the trash), its history goes too, within the hour.
Because of this, you undo an import object by object, not as a whole. Updates and deletes from a sync stay one
change at the time of the sync.

The history is ordered by time. The page opens with the 100 newest changes. Older ones load as you need them: at the
end of the list, when the map's time window reaches further back, or when a link points to an older change.

## Settings

The settings hold your personal preferences. They are also where you manage calendars, address books and groups.

<img src="images/27-settings.webp" alt="The settings start page: language, colour scheme, holiday regions, views, reminders, calendars, categories and groups." width="100%">

The start page has four sections:

- **General**: language, colour scheme, the colour manager and the search history.
- **Region**: public holidays, school holidays and your time zone.
- **Calendars**: views and the reminder strip.
- **Data**: calendars and address books, categories, groups and the trash.

### Views

**Views** decide which events three views pick out. A **rule** names one or more categories, a choice of calendars,
or both. Without a choice of calendars, a rule covers all your own calendars, including your groups' calendars;
calendars that others share with you count only when you pick them, or through the rules those people share.
Cancelled events never count.

| View | A matching event | Extra |
|---|---|---|
| Year view | tints its days in the rule's colour, with an optional icon | — |
| Vacation planner | counts as vacation | your vacation days per year |
| Countdown wall | appears with the rule's icon | — |

The year view shows every rule that marks a day. On the countdown wall an event that matches several rules has the icon
of the topmost one. Use the arrow to move a rule up. The year view's legend lists the rules that mark at least one day of
the year.

**Sharing.** If you switch it on per view, people who see your calendars can adopt your year and countdown rules, and
see your vacation days and rules. A shared rule only ever applies to your calendars that the person already sees. In turn,
you can adopt the rules of people who share calendars with you, give them your own colour and icon (only you see that
choice), and pick whose vacations the vacation planner shows.

Your former vacation setting became one rule in each view.

### Groups

A **group** is a set of people who share calendars and address books, for example a family. A group belongs to its
members. Every member may add or remove members, create the group's calendars and address books, and delete the
group. A new member is entered by account name or e-mail address, with the same suggestions as sharing.

A group's calendars and address books are every member's own: whatever one member changes, all members have — events,
reminders (they reach every member), names and colours, category locks, shares with others, and the change history,
also from before a member joined. Only calendars that others share with you are treated differently.

<img src="images/32-groups.webp" alt="A group and its members: every member may add or remove members and manage the group's calendars." width="100%">

### Calendars and address books

Each calendar and each address book belongs to one person or one group. You can create new ones. You can also import
and export them: calendars as `.ics` files, address books as `.vcf` files.

<img src="images/33-import.webp" alt="An .ics file picked for import: name, colour and time zone come from the file and can be changed before the import." width="100%">

When you import a calendar, PractiCal takes the name, description, colour and time zone from the file, where the
file has them. You can change them before you import. The file can be an export from Google, Apple, Thunderbird or
RustiCal.

### Taking a calendar over from Nextcloud, once or for good

PractiCal can also fetch a calendar or address book straight from another server instead of from a
file. Nextcloud is what this is tested against; the protocol is the standard one, so other servers
speak it too.

You type the address of your server and sign in — in your own browser, at your own server, so a
two-factor code or a single sign-on works as usual and PractiCal never sees your password. Then you
tick the calendars and address books you want. There are two ways to take them:

- **Import** copies them once. Use this when you are leaving the other application behind.
- **Sync** keeps the connection. Changes travel in both directions, every few minutes, and you can
  also set it to only READ from the other server and never write to it.

You also choose who owns what you take over: you, or one of your groups. A group's calendar is
shared with all its members, as if it had been created there. A sync into a group calendar runs on
your sign-in, so it ends when you leave the group or the group goes to the trash. Every member of the
group sees that sync on the calendar's page, with who set it up, and may switch it to read only, run it or
end it — as they may delete the calendar itself. Only the person who set it up may let it write to the other
server again, because those writes go out under their sign-in; and only if that server lets them write there.

If both sides changed the same appointment between two rounds, the other server wins — your version
is kept in the change history, where you can bring it back.

Only your OWN calendars are offered. One that somebody shared with you is left out, because the
other server withholds the details of private appointments from anyone but their owner, and a copy
would be quietly incomplete.

### Connect your phone and other devices

Calendar apps on your phone or computer never use your login password. Each device gets its own password, made for
that device only. **Settings → Connected devices → Add a device** walks you through it:

- **Android:** the assistant recommends the app DAVx⁵ and links every place to get it: Google Play, F-Droid (free),
  Galaxy Store, AppGallery and GitHub. On the phone, one tap on **Connect with DAVx⁵** opens DAVx⁵ with this server
  filled in. You confirm in the browser, and DAVx⁵ receives its password by itself: nothing to type or copy. On a
  computer, the store links come as QR codes, one more QR code opens DAVx⁵ on the phone, and the page shows when
  the phone is connected.
- **iPhone and iPad:** no app needed. The assistant makes a configuration profile that sets up Calendar, Reminders
  and Contacts with a password of their own. On a computer, scan the QR code with the iPhone (Control Center's **Scan
  Code**); on the iPhone itself, tap **Load profile**. Then install the profile in **Settings**: the page shows every tap. iOS marks the
  profile as **Not Signed**; that is normal for such profiles. A group's calendars come as an account of their own;
  after you join another group, load the profile again: it replaces the old one on the iPhone, and you disconnect the
  older entry in PractiCal. Only Safari and Chrome can
  install profiles: the page tells you when another browser opened it.
- **iPhone and iPad by hand**, for an iPhone whose profiles are locked (a company iPhone says "Unable to Install
  Profile"): the assistant shows the way through **Settings → Apps → Calendar → Calendar Accounts → Add Account →
  Add Other Account… → CalDAV Account**, then the server, user name, a new password (shown as dots) and the
  description, each with a copy button. Contacts follow as a **CardDAV Account** with the same values; each group's
  calendars as one more CalDAV account with the user name `you$group`. Read it on the iPhone itself: on a computer
  the page shows a QR code that opens the guide on the iPhone without signing in there.
- **PractiCalUploader**, only where the server enables it (`PRACTICAL__UPLOADER`): a private companion tool that
  fills read-only calendars from another source, for example Outlook on a work computer. You name the device and
  choose who owns its calendars; the assistant shows the commands and the block for its configuration once, each
  with a copy button, and waits until the uploader has connected. Which calendars it uploads, you choose in the
  uploader; disconnecting the device asks which of them to delete. Its calendars are read-only in PractiCal: their
  entries open for reading only, and their settings offer no import. If all your calendars are read-only (or you
  have none yet), a new event asks you to create a calendar first and links to the calendar settings.
- **Manual**, for any other app: the server address, your user name, the CalDAV and CardDAV addresses, and a button
  that creates a password for one device. PractiCal shows it exactly once, so copy it into the app right away.

<img src="images/31-app-tokens.webp" alt="The account page: add a device, and every connected device with its own password." width="100%">

A device is listed under **My connected devices** once it has connected for the first time, with the time it
last connected (to the hour). A password that no device used within 24 hours is deleted again, so a setup that was
never finished leaves nothing behind. To lock out a lost device, disconnect it there.

### Sharing

You can share a calendar or an address book with another person or with a group, to **read** or to **write**. Open
the calendar or address book in the settings; its **Sharing** block has **Share with**. Enter an account name, a group (`group.<name>`) or
the e-mail address the person signs in with. From two characters on, PractiCal suggests people by name, account name
or address, but only by what each of them lets others find them by. It shows whom it found, and you confirm. Someone
found by an address who keeps their name and account name out of the suggestions is named by that address only in
this confirmation. A group's
members are shown only to members of that group. The access is a switch: the eye reads, the pencil writes. The same
block lists who has it, one line each, with that switch and a trash button that ends the share after asking.

**Settings › Privacy** says whether others find you among those suggestions by your name and account name and by your
e-mail address (both on unless you turn them off); anyone who types your whole account name or address can still share
with you. The switches decide only whether others can find you in suggestions: people who share with you or are in a
group with you see your name and user name, as in any collaboration. The page also lists what others see of each of your calendars; that is changed on the calendar itself.

A shared calendar appears for its receivers with its own name and colour, which each of them may change (a calendar
shared with a group has one name and colour for all its members); the settings show who shared it, and so do the filters and the editor, next to its name. Something shared to read opens
in view mode only, in calendars and in contacts. **Remove from my list** ends the share for them (the owner's calendar stays); for a calendar shared with a group it
ends the share for every member, and PractiCal says so before. It works in
PractiCal and in every CalDAV/CardDAV app. Phones and Apple devices see a calendar shared with a group through the
group's account, as the group's own calendars.

What others see of private and confidential events is set per calendar, in its **Sharing** block under
**What others see**, from "everything" down to "not at all"; unless set, both are hidden. Confidential never shows
more than private. Public events are always shown in full, contacts always in full. Someone who may write changes only the
events they see in full; your reminders stay yours and are never sent to them. Their own reminders are not kept in
your calendar, so the editor offers none there and asks before it saves an event that still carries some, such as
one moved into the shared calendar. A calendar that the
PractiCalUploader fills should only be shared to read: each upload overwrites what others change.

When a group goes to the trash, its shares rest, both those of its calendars and those made with it; a restore
brings them back.

The RustiCal command line can share too (`rustical share …`); it does not know the uploader's read-only flag.

### Trash

Deleted groups and calendars go to a trash first, where you can restore them. How long they stay there is set by
the server admin: see `TRASH_RETENTION_DAYS` in [configuration.md](configuration.md#practical-settings).

## Phone and dark mode

On a phone, PractiCal has a tab bar at the bottom and opens editors full screen.

<img src="images/34-phone.webp" alt="The same app on a phone: the address book, the task list and an event." width="100%">

The colour scheme follows your system by default. In the settings, you can also fix it to light or dark.

<img src="images/26-month-dark.webp" alt="The month view in dark mode." width="100%">

<!-- docs-nav:bottom -->
---

### Documentation

| Guide | What's inside |
| --- | --- |
| [Features](features.md) | everything PractiCal does, view by view |
| [Deployment](deployment.md) | production setup: image tags, pod hardening, network, backups |
| [Configuration](configuration.md) | all `PRACTICAL__*` variables, login and SSO, push, holidays, RustiCal settings |
| [Commands](commands.md) | `practical` subcommands, user and group administration with RustiCal's CLI |
| [How it works](architecture.md) | two programs on one database, the image, the RustiCal version contract |
| [Contributing](../CONTRIBUTING.md) | local development, tests and gates, CI and releases |
| [API documentation](https://xarif.gitlab.io/docker/practical/api/practical/index.html) | the Rust code: request flow, every module, invariants, caches (of the latest release) |
| [Repo overview](repo-overview.md) | how the repo is organised: everything outside the Rust API doc |
| [Performance](performance-2026-10.md) | measurements, release policy, known limits |
| [Licensing](licensing.md) | AGPL-3.0, RustiCal, third-party assets |

<p><a href="https://xarif.gitlab.io/docker/practical/"><b>← Back to gallery and documentation</b></a></p>
<!-- /docs-nav -->
