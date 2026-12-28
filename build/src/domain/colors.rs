//! Every colour the user's data carries. The colour picker offers exactly these (a circle per colour,
//! named by its sources); the settings page "Farben" lists them per element and changes them in place.
//!
//! - An entry's colour is inherited unless it has its own (`CalInfo::shown_color`): a category rule's, else the
//!   calendar's. [`Source::parent`] names what an element falls back to; the picker's bin goes there.
//! - `/api/colors` is one scan of the user's data. A colour the user picks becomes a source of its own.
//! - A category's colour is its rule's `when.color.value` ([`crate::domain::catrules`]).
//! - [`with_color`] sets COLOR on the master component only; [`category_objects`] finds what a category
//!   colours; [`apply`] writes a batch (the colour optimiser's).
//! - The optimiser itself runs in the client (js/colors/optimise.js); it never moves calendars, holidays or
//!   colours the user picked.

use crate::domain::collections::{self, CalInfo};
use crate::domain::{catrules, events, prefs};
use crate::error::{AppError, AppResult};
use crate::state::{AppState, Need};
use rustical_ical::CalendarObject;
use rustical_store::auth::Principal;

#[derive(Debug, Clone, serde::Serialize)]
pub struct Source {
    /// calendar | addressbook | event | task | category | category-task | holiday | school
    pub kind: &'static str,
    pub name: String,
    /// as stored: #rrggbb, or a CSS colour name on events and tasks (RFC 7986 COLOR);
    /// "" = the theme's colour (holiday, school)
    pub color: String,
    /// what a change addresses: principal/id (collections), principal/calendar/object (events,
    /// tasks), the category name (rules)
    pub key: String,
    /// events and tasks: their calendar, which they fall back to without a colour of their own
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cal: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cal_color: Option<String>,
    /// false for objects of a read-only calendar (`CalInfo::read_only`: a subscription's next refresh, an
    /// uploader's next upload would overwrite a change)
    pub editable: bool,
    /// what shows without a colour of its own: an entry's category rule or calendar, for a share its owner's colour
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<Parent>,
    /// events and tasks others see too (a group's calendar, or one shared with someone)
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub seen: bool,
    /// events and tasks: their CATEGORIES (the colour optimiser puts them with their category)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cats: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Parent {
    /// category | calendar | owner
    pub kind: &'static str,
    pub name: String,
    pub color: String,
}

/// A stored colour (a hex form, or a CSS name: RFC 7986 COLOR) as `#rrggbb`; None: no colour. As the client's `toHex`.
pub fn hex(c: &str) -> Option<String> {
    let c = c.trim().to_ascii_lowercase();
    let h = c.strip_prefix('#').unwrap_or(&c);
    if h.bytes().all(|b| b.is_ascii_hexdigit()) {
        match h.len() {
            // an alpha (the last digit, the last two) says nothing here
            3 | 4 => return Some(format!("#{}", h[..3].chars().flat_map(|x| [x, x]).collect::<String>())),
            6 | 8 => return Some(format!("#{}", &h[..6])),
            _ => {}
        }
    }
    CSS_NAMES.binary_search_by_key(&c.as_str(), |x| x.0).ok().map(|i| format!("#{:06x}", CSS_NAMES[i].1))
}

/// The colour an entry shows as its own: set, not hidden under a category's lock, and not just the inherited one written
/// into it (the colours page lists exactly these, js/colors/picker.js `hasOwn`).
pub fn own(cal: &CalInfo, o: &events::ObjMeta) -> Option<String> {
    let c = o.color.as_deref().filter(|c| events::valid_color(c.trim())).and_then(hex)?;
    let parent = match cal.rules.of(&o.categories, !o.event) {
        Some((_, _, true)) => return None,
        Some((_, c, _)) => c,
        None => &cal.color,
    };
    (hex(parent).as_ref() != Some(&c)).then_some(c)
}

fn src(kind: &'static str, name: &str, color: &str, key: String) -> Source {
    Source { kind, name: name.to_string(), color: color.to_string(), key, cal: None, cal_color: None, editable: true, parent: None, seen: false, cats: vec![] }
}

/// Collections, holiday colours, category rules with a colour, then every event and task with a
/// COLOR of its own that shows (one scan of all objects, like `categories::index`).
pub async fn sources(state: &AppState, user: &Principal) -> AppResult<Vec<Source>> {
    let mut out = vec![];
    let cals = collections::calendars_for(state, user, false).await?;
    let owner = |name: &Option<String>, color: Option<String>| color.filter(|c| collections::valid_color(c)).map(|color| Parent { kind: "owner", name: name.clone().unwrap_or_default(), color });
    for c in &cals {
        let parent = match c.view.is_copy() {
            true => owner(&c.shared_by, state.collections().own_calendar(&c.owner, c.auth.id(), false).await?.1.meta.color),
            false => None,
        };
        out.push(Source { parent, ..src("calendar", &c.displayname, &c.color, format!("{}/{}", c.principal, c.id)) });
    }
    for a in &collections::addressbooks_for(state, user, false).await? {
        let parent = match a.view.is_copy() {
            true => owner(&a.shared_by, collections::addressbook_color(state, &a.owner, a.auth.id()).await?),
            false => None,
        };
        out.push(Source { parent, ..src("addressbook", &a.displayname, &a.color, format!("{}/{}", a.principal, a.id)) });
    }
    let p = prefs::get(&state.db, &user.id).await?;
    out.push(src("holiday", "", p.holiday_color.as_deref().filter(|c| prefs::is_hex_color(c)).unwrap_or(""), String::new()));
    out.push(src("school", "", p.school_color.as_deref().filter(|c| prefs::is_hex_color(c)).unwrap_or(""), String::new()));
    for (scope, kind) in [("event", "category"), ("task", "category-task")] {
        for (name, rule) in catrules::all(&state.db, &user.id, scope).await? {
            if let Some(c) = rule.when.color.filter(|c| events::valid_color(&c.value)) {
                out.push(src(kind, &name, &c.value, name.clone()));
            }
        }
    }
    for cal in &cals {
        out.extend(object_sources(state, cal).await?);
    }
    Ok(out)
}

async fn object_sources(state: &AppState, cal: &CalInfo) -> AppResult<Vec<Source>> {
    let mut out = vec![];
    for o in &events::object_meta(state, cal).await?.objs {
        let Some(color) = o.color.as_deref().map(|c| c.trim().to_string()).filter(|c| events::valid_color(c)) else { continue };
        let rule = cal.rules.of(&o.categories, !o.event);
        if rule.is_some_and(|r| r.2) {
            continue; // a lock's colour shows instead: the entry's own is nowhere to be seen
        }
        let parent = match rule {
            Some((name, color, _)) => Parent { kind: "category", name: name.into(), color: color.into() },
            None => Parent { kind: "calendar", name: cal.displayname.clone(), color: cal.color.clone() },
        };
        out.push(Source {
            parent: Some(parent),
            seen: cal.is_group || cal.vis.is_some(),
            kind: if o.event { "event" } else { "task" },
            name: o.summary.clone().unwrap_or_default(),
            color,
            key: format!("{}/{}/{}", cal.principal, cal.id, o.id),
            cal: Some(cal.displayname.clone()),
            cal_color: Some(cal.color.clone()),
            // the optimiser recolours only the user's own calendars' objects, their groups' included: a share's are its owner's
            editable: !cal.read_only && !cal.view.is_copy(),
            cats: o.categories.iter().map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect(),
        });
    }
    Ok(out)
}

/// Events (scope "event") or tasks ("task") carrying category `name` (any case) and the colour `from` — the ones a
/// changed category colour should follow; an object someone gave another colour is left alone. Only the chosen
/// calendars (`only`, "principal/calendar id"; none: the user's own and their groups', as `categories::objects`) that
/// can be written: subscriptions and read shares never. Returns principal/calendar/object keys.
pub async fn category_objects(state: &AppState, user: &Principal, scope: &str, name: &str, from: &str, only: Option<&std::collections::HashSet<String>>) -> AppResult<Vec<String>> {
    use crate::domain::categories::{Section, key, section_of};
    let (name, from) = (key(name), from.trim().to_lowercase());
    let mut out = vec![];
    for cal in collections::calendars_for(state, user, false).await? {
        let path = format!("{}/{}", cal.principal, cal.id);
        let s = section_of(&cal);
        if s == Section::Read || !only.map_or(s == Section::Own, |o| o.contains(&path)) {
            continue;
        }
        for o in events::object_meta(state, &cal).await?.objs.iter().filter(|o| o.event == (scope == "event") && matches!(scope, "event" | "task")) {
            if o.color.as_deref().is_some_and(|c| c.trim().to_lowercase() == from) && o.categories.iter().any(|c| key(c) == name) {
                out.push(format!("{path}/{}", o.id));
            }
        }
    }
    Ok(out)
}

/// One change of the colour optimiser. `key` as in `Source`; `color` "#rrggbb", or "" where that means
/// something: an event or task inherits again (its category's rule, else its calendar), holidays/school holidays take the theme's.
#[derive(Debug, serde::Deserialize)]
pub struct Change {
    pub kind: String,
    pub key: String,
    pub color: String,
}

/// Applies `changes` one by one and returns (done, failed): a failing one (gone, read-only, invalid) does
/// not stop the others. Category rules and preferences are read once and written once.
pub async fn apply(state: &AppState, user: &Principal, changes: &[Change]) -> AppResult<(usize, usize)> {
    let (mut done, mut failed) = (0, 0);
    let mut rules: std::collections::BTreeMap<&str, std::collections::BTreeMap<String, catrules::Rule>> = Default::default();
    let mut p = None;
    for ch in changes {
        let color = ch.color.trim().to_lowercase();
        let parts: Vec<&str> = ch.key.split('/').collect();
        let ok = match (ch.kind.as_str(), parts.as_slice()) {
            ("calendar", [o, id]) => set_calendar_color(state, user, o, id, &color).await.is_ok(),
            // never an object of a share: a personal colour action changes only the user's own calendars
            ("event" | "task", [o, cal, id]) => {
                let own = collections::ensure_calendar(state, user, o, cal, Need::Read).await.is_ok_and(|a| a.is_own());
                own && set_object_color(state, user, o, cal, id, &color).await.is_ok()
            }
            ("category" | "category-task", _) if prefs::is_hex_color(&color) => {
                let scope = if ch.kind == "category" { "event" } else { "task" };
                if !rules.contains_key(scope) {
                    rules.insert(scope, catrules::all(&state.db, &user.id, scope).await?);
                }
                match rules.get_mut(scope).and_then(|r| r.get_mut(&ch.key)).and_then(|r| r.when.color.as_mut()) {
                    Some(c) => { c.value = color; true }
                    None => false,
                }
            }
            ("holiday" | "school", _) if color.is_empty() || prefs::is_hex_color(&color) => {
                if p.is_none() {
                    p = Some(prefs::get(&state.db, &user.id).await?);
                }
                let v = Some(color).filter(|c| !c.is_empty());
                let p = p.as_mut().unwrap();
                if ch.kind == "holiday" { p.holiday_color = v } else { p.school_color = v }
                true
            }
            _ => false,
        };
        if ok { done += 1 } else { failed += 1 }
    }
    for (scope, all) in &rules {
        for (name, rule) in all {
            if changes.iter().any(|c| &c.key == name && c.kind == if *scope == "event" { "category" } else { "category-task" }) {
                catrules::put(&state.db, &user.id, scope, name, rule).await?;
            }
        }
    }
    if let Some(p) = p {
        prefs::set(&state.db, &user.id, &p).await?;
    }
    Ok((done, failed))
}

pub async fn set_calendar_color(state: &AppState, user: &Principal, owner: &str, id: &str, color: &str) -> AppResult<()> {
    // own: the calendar's colour; a share: the sharee's own colour of it
    let cal = collections::ensure_calendar(state, user, owner, id, Need::Read).await?;
    if !prefs::is_hex_color(color) {
        return Err(AppError::bad("err-color"));
    }
    state.collections().update_calendar(&cal, None, Some(color.to_lowercase()), None).await
}

/// An event's or task's own colour: `color` "" removes it (it inherits again). Only the
/// COLOR line of the master component changes; every other line keeps its bytes.
pub async fn set_object_color(state: &AppState, user: &Principal, principal: &str, cal_id: &str, object_id: &str, color: &str) -> AppResult<()> {
    let cal = collections::ensure_calendar(state, user, principal, cal_id, Need::Read).await?;
    if !color.is_empty() && !prefs::is_hex_color(color) {
        return Err(AppError::bad("err-color-or-empty"));
    }
    collections::ensure_writable(state, &cal).await?;
    let existing = state.collections().object(&cal, object_id).await?;
    let Some(ics) = with_color(&existing.get_ics(), &color.to_lowercase()) else {
        return Err(AppError::bad("err-no-event-or-task"));
    };
    let obj = CalendarObject::import(&ics, None)?;
    // through a share the owner's alarms stay (the view has none to carry)
    state.collections().put_object(&cal, object_id, obj, true, Some(&existing.get_etag())).await?;
    Ok(())
}

/// The object text with the master VEVENT/VTODO's COLOR set to `color` ("" = removed). The master is
/// the first such component without RECURRENCE-ID; a nested VALARM is never touched. Works on
/// physical lines so every other line (folding included) stays as it was. None: no VEVENT/VTODO.
pub fn with_color(ics: &str, color: &str) -> Option<String> {
    // physical lines grouped into content lines: a line plus its folded continuations
    let mut groups: Vec<Vec<&str>> = vec![];
    for l in ics.split('\n').map(|l| l.trim_end_matches('\r')) {
        if (l.starts_with(' ') || l.starts_with('\t')) && !groups.is_empty() {
            groups.last_mut().unwrap().push(l);
        } else {
            groups.push(vec![l]);
        }
    }
    let name = |g: &Vec<&str>| events::prop_name(g[0]);
    // top-level components (depth 2, inside VCALENDAR): (begin, end, has RECURRENCE-ID)
    let (mut depth, mut comps, mut open): (usize, Vec<(usize, usize, bool)>, Option<(usize, bool)>) = (0, vec![], None);
    for (i, g) in groups.iter().enumerate() {
        let line = g[0].to_ascii_uppercase();
        if line.starts_with("BEGIN:") {
            depth += 1;
            if depth == 2 && (line == "BEGIN:VEVENT" || line == "BEGIN:VTODO") {
                open = Some((i, false));
            }
        } else if line.starts_with("END:") {
            if depth == 2
                && let Some((b, rid)) = open.take()
            {
                comps.push((b, i, rid));
            }
            depth = depth.saturating_sub(1);
        } else if depth == 2
            && let Some((_, rid)) = open.as_mut()
            && name(g) == "RECURRENCE-ID"
        {
            *rid = true;
        }
    }
    let (b, e, _) = *comps.iter().find(|c| !c.2).or(comps.first())?;
    // COLOR lines directly in the master (not in its VALARMs)
    let mut inner = 0usize;
    let mut drop: Vec<usize> = vec![];
    for (i, g) in groups.iter().enumerate().take(e).skip(b + 1) {
        let line = g[0].to_ascii_uppercase();
        if line.starts_with("BEGIN:") {
            inner += 1;
        } else if line.starts_with("END:") {
            inner = inner.saturating_sub(1);
        } else if inner == 0 && name(g) == "COLOR" {
            drop.push(i);
        }
    }
    let new_line = format!("COLOR:{color}");
    let mut out: Vec<&str> = vec![];
    for (i, g) in groups.iter().enumerate() {
        if i == e && !color.is_empty() {
            out.push(&new_line);
        }
        if !drop.contains(&i) {
            out.extend(g.iter().copied());
        }
    }
    // the input's trailing CRLF made an empty last group, which is kept, so the ending survives
    Some(out.join("\r\n"))
}

#[cfg(test)]
mod pinned;

#[cfg(test)]
mod tests {
    use super::*;

    const ICS: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Lang\r\n  gefaltet\r\nCOLOR:tomato\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nCOLOR:red\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID:20260101T100000Z\r\nCOLOR:blue\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    #[test]
    fn colour_changes_only_on_the_master() {
        let out = with_color(ICS, "#30b46c").unwrap();
        assert_eq!(out, ICS.replace("COLOR:tomato\r\nBEGIN:VALARM", "BEGIN:VALARM").replace("END:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT", "END:VALARM\r\nCOLOR:#30b46c\r\nEND:VEVENT\r\nBEGIN:VEVENT"));
        assert!(out.contains("COLOR:red") && out.contains("COLOR:blue") && out.contains("SUMMARY:Lang\r\n  gefaltet"));
    }

    #[test]
    fn empty_colour_removes_it_and_a_task_works_too() {
        assert_eq!(with_color(ICS, "").unwrap(), ICS.replace("COLOR:tomato\r\n", ""));
        let todo = "BEGIN:VCALENDAR\nBEGIN:VTODO\nUID:t\nEND:VTODO\nEND:VCALENDAR\n";
        assert_eq!(with_color(todo, "#0a84ff").unwrap(), "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:t\r\nCOLOR:#0a84ff\r\nEND:VTODO\r\nEND:VCALENDAR\r\n");
        assert_eq!(with_color("BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n", "#0a84ff"), None);
    }
}

/// The CSS colour names (CSS Color 4), sorted: other clients write them into COLOR.
const CSS_NAMES: [(&str, u32); 148] = [
    ("aliceblue", 0xf0f8ff), ("antiquewhite", 0xfaebd7), ("aqua", 0x00ffff), ("aquamarine", 0x7fffd4), ("azure", 0xf0ffff), ("beige", 0xf5f5dc),
    ("bisque", 0xffe4c4), ("black", 0x000000), ("blanchedalmond", 0xffebcd), ("blue", 0x0000ff), ("blueviolet", 0x8a2be2), ("brown", 0xa52a2a),
    ("burlywood", 0xdeb887), ("cadetblue", 0x5f9ea0), ("chartreuse", 0x7fff00), ("chocolate", 0xd2691e), ("coral", 0xff7f50), ("cornflowerblue", 0x6495ed),
    ("cornsilk", 0xfff8dc), ("crimson", 0xdc143c), ("cyan", 0x00ffff), ("darkblue", 0x00008b), ("darkcyan", 0x008b8b), ("darkgoldenrod", 0xb8860b),
    ("darkgray", 0xa9a9a9), ("darkgreen", 0x006400), ("darkgrey", 0xa9a9a9), ("darkkhaki", 0xbdb76b), ("darkmagenta", 0x8b008b), ("darkolivegreen", 0x556b2f),
    ("darkorange", 0xff8c00), ("darkorchid", 0x9932cc), ("darkred", 0x8b0000), ("darksalmon", 0xe9967a), ("darkseagreen", 0x8fbc8f), ("darkslateblue", 0x483d8b),
    ("darkslategray", 0x2f4f4f), ("darkslategrey", 0x2f4f4f), ("darkturquoise", 0x00ced1), ("darkviolet", 0x9400d3), ("deeppink", 0xff1493), ("deepskyblue", 0x00bfff),
    ("dimgray", 0x696969), ("dimgrey", 0x696969), ("dodgerblue", 0x1e90ff), ("firebrick", 0xb22222), ("floralwhite", 0xfffaf0), ("forestgreen", 0x228b22),
    ("fuchsia", 0xff00ff), ("gainsboro", 0xdcdcdc), ("ghostwhite", 0xf8f8ff), ("gold", 0xffd700), ("goldenrod", 0xdaa520), ("gray", 0x808080),
    ("green", 0x008000), ("greenyellow", 0xadff2f), ("grey", 0x808080), ("honeydew", 0xf0fff0), ("hotpink", 0xff69b4), ("indianred", 0xcd5c5c),
    ("indigo", 0x4b0082), ("ivory", 0xfffff0), ("khaki", 0xf0e68c), ("lavender", 0xe6e6fa), ("lavenderblush", 0xfff0f5), ("lawngreen", 0x7cfc00),
    ("lemonchiffon", 0xfffacd), ("lightblue", 0xadd8e6), ("lightcoral", 0xf08080), ("lightcyan", 0xe0ffff), ("lightgoldenrodyellow", 0xfafad2), ("lightgray", 0xd3d3d3),
    ("lightgreen", 0x90ee90), ("lightgrey", 0xd3d3d3), ("lightpink", 0xffb6c1), ("lightsalmon", 0xffa07a), ("lightseagreen", 0x20b2aa), ("lightskyblue", 0x87cefa),
    ("lightslategray", 0x778899), ("lightslategrey", 0x778899), ("lightsteelblue", 0xb0c4de), ("lightyellow", 0xffffe0), ("lime", 0x00ff00), ("limegreen", 0x32cd32),
    ("linen", 0xfaf0e6), ("magenta", 0xff00ff), ("maroon", 0x800000), ("mediumaquamarine", 0x66cdaa), ("mediumblue", 0x0000cd), ("mediumorchid", 0xba55d3),
    ("mediumpurple", 0x9370db), ("mediumseagreen", 0x3cb371), ("mediumslateblue", 0x7b68ee), ("mediumspringgreen", 0x00fa9a), ("mediumturquoise", 0x48d1cc), ("mediumvioletred", 0xc71585),
    ("midnightblue", 0x191970), ("mintcream", 0xf5fffa), ("mistyrose", 0xffe4e1), ("moccasin", 0xffe4b5), ("navajowhite", 0xffdead), ("navy", 0x000080),
    ("oldlace", 0xfdf5e6), ("olive", 0x808000), ("olivedrab", 0x6b8e23), ("orange", 0xffa500), ("orangered", 0xff4500), ("orchid", 0xda70d6),
    ("palegoldenrod", 0xeee8aa), ("palegreen", 0x98fb98), ("paleturquoise", 0xafeeee), ("palevioletred", 0xdb7093), ("papayawhip", 0xffefd5), ("peachpuff", 0xffdab9),
    ("peru", 0xcd853f), ("pink", 0xffc0cb), ("plum", 0xdda0dd), ("powderblue", 0xb0e0e6), ("purple", 0x800080), ("rebeccapurple", 0x663399),
    ("red", 0xff0000), ("rosybrown", 0xbc8f8f), ("royalblue", 0x4169e1), ("saddlebrown", 0x8b4513), ("salmon", 0xfa8072), ("sandybrown", 0xf4a460),
    ("seagreen", 0x2e8b57), ("seashell", 0xfff5ee), ("sienna", 0xa0522d), ("silver", 0xc0c0c0), ("skyblue", 0x87ceeb), ("slateblue", 0x6a5acd),
    ("slategray", 0x708090), ("slategrey", 0x708090), ("snow", 0xfffafa), ("springgreen", 0x00ff7f), ("steelblue", 0x4682b4), ("tan", 0xd2b48c),
    ("teal", 0x008080), ("thistle", 0xd8bfd8), ("tomato", 0xff6347), ("turquoise", 0x40e0d0), ("violet", 0xee82ee), ("wheat", 0xf5deb3),
    ("white", 0xffffff), ("whitesmoke", 0xf5f5f5), ("yellow", 0xffff00), ("yellowgreen", 0x9acd32),
];
