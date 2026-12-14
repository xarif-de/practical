//! Reminders of open tasks for the push tick: when each fires, and which fire inside a window.

use super::*;

/// When a task's reminder fires (`start`/`due`: wall clock in `tz`). A task has no duration, so the two anchors
/// RFC 5545 offers collapse: RELATED=END counts from DUE, RELATED=START from DTSTART, and each falls back to
/// the other when only one of the two is set. Without any date the reminder can never fire —
/// there is nothing to count from — unless it carries an absolute TRIGGER. Days count on the wall clock, hours
/// and minutes exactly (`events::Trigger::fire`).
pub fn reminder_at(t: &events::Trigger, start: Option<NaiveDateTime>, due: Option<NaiveDateTime>, tz: chrono_tz::Tz) -> Option<chrono::DateTime<chrono::Utc>> {
    let anchor = match *t {
        events::Trigger::Rel { end: true, .. } => due.or(start),
        _ => start.or(due),
    };
    t.fire(anchor, tz)
}

/// A reminder a task carries, resolved to the moment it fires (`at`: wall clock in the user's zone).
#[derive(Debug, Clone)]
pub struct TaskReminder {
    pub principal: String,
    pub cal_id: String,
    pub cal_name: String,
    pub object_id: String,
    pub summary: String,
    /// the moment as the user's wall clock shows it; push fires by `fires` (only the tests read this one)
    #[cfg_attr(not(test), expect(dead_code, reason = "the tests assert the wall-clock moment; push uses `fires`"))]
    pub at: NaiveDateTime,
    pub fires: chrono::DateTime<chrono::Utc>,
    pub due: Option<NaiveDateTime>,
    pub due_all_day: bool,
}

impl TaskReminder {
    pub fn key(&self) -> String {
        format!("{}/{}/{}", self.principal, self.cal_id, self.object_id)
    }
}

/// What one stored task's reminders need, read once with the task (`cal_tasks`): when each fires
/// (wall clock in the cache's zone, in VALARM order) and what the notification says. Finished and
/// cancelled tasks have none — a reminder for something already done is noise, and every client
/// stops showing it too. `None` = nothing will ever fire.
#[derive(Debug, Clone)]
pub struct Seed {
    pub(super) summary: String,
    /// (wall clock in the cache's zone, instant)
    ats: Vec<(NaiveDateTime, chrono::DateTime<chrono::Utc>)>,
    pub(super) due: Option<NaiveDateTime>,
    pub(super) due_all_day: bool,
}

pub(super) fn seed_of(raw: &events::RawMaster, tz: chrono_tz::Tz) -> Option<Seed> {
    if raw.alarms.is_empty() {
        return None;
    }
    let p = &raw.props;
    let status = status_of(p);
    let done = status == "COMPLETED" || (status.is_empty() && completed_of(p, tz).is_some());
    if done || status == "CANCELLED" {
        return None;
    }
    let (start, _) = stamp_of(p, "DTSTART", tz);
    let (due, due_all_day) = due_of(p, tz);
    let ats: Vec<_> = raw.alarms.iter().filter(|a| !events::is_placeholder(a)).filter_map(|lines| reminder_at(&events::Trigger::of_lines(lines, tz)?, start, due, tz)).map(|u| (u.with_timezone(&tz).naive_local(), u)).collect();
    (!ats.is_empty()).then(|| Seed { summary: text_of(p, "SUMMARY"), ats, due, due_all_day })
}

/// A task's reminders that fire between `from` and `to` (dates, inclusive).
pub(super) fn window(seed: &Seed, cal: &CalInfo, object_id: &str, from: NaiveDate, to: NaiveDate) -> impl Iterator<Item = TaskReminder> {
    seed.ats.iter().filter(move |(at, _)| at.date() >= from && at.date() <= to).map(move |&(at, fires)| TaskReminder {
        principal: cal.principal.clone(),
        cal_id: cal.id.clone(),
        cal_name: cal.displayname.clone(),
        object_id: object_id.to_string(),
        summary: seed.summary.clone(),
        at,
        fires,
        due: seed.due,
        due_all_day: seed.due_all_day,
    })
}

/// The reminders one stored task contributes inside the window.
#[cfg(test)]
pub(super) fn reminders_of(ics: &str, cal: &CalInfo, object_id: &str, tz: chrono_tz::Tz, from: NaiveDate, to: NaiveDate) -> Vec<TaskReminder> {
    let (raw, _) = events::split_component(ics, "VTODO");
    seed_of(&raw, tz).map(|s| window(&s, cal, object_id, from, to).collect()).unwrap_or_default()
}

/// Reminders of the *open* tasks that fire between `from` and `to`; see `reminder_at`. Read from the
/// task cache, so a minute's push round re-parses nothing that did not change.
pub async fn reminders(state: &AppState, cals: &[CalInfo], tz: chrono_tz::Tz, from: NaiveDate, to: NaiveDate) -> AppResult<Vec<TaskReminder>> {
    let mut out = vec![];
    for cal in cals {
        if !cal.components.iter().any(|c| c == "VTODO") {
            continue;
        }
        let ct = cal_tasks(state, cal, tz).await?;
        // object id order: the cache is a map, the store's order was the table's
        let mut ids: Vec<&String> = ct.seeds.keys().collect();
        ids.sort();
        for id in ids {
            out.extend(window(&ct.seeds[id], cal, id, from, to));
        }
    }
    Ok(out)
}
