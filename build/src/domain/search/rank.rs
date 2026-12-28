//! Tiers, floor and per-kind ranking (`search`), and the title suggestions (`suggest`).

use super::*;

/// Nearness of a day to today, 0..1: upcoming days weigh more and fade slower than past ones.
pub(super) fn near(d: NaiveDate, today: NaiveDate, future_days: f32, past_days: f32) -> f32 {
    let n = (d - today).num_days() as f32;
    if n >= 0.0 { (-n / future_days).exp() } else { 0.7 * (n / past_days).exp() }
}

/// How a document is matched: by its text, or — for a query that is a day (and month) — by its dates.
pub(super) enum Mode<'a> {
    Text(&'a Query),
    Date((Option<i32>, u32, u32)),
    /// a query of category filters only: every document passing them
    All,
}

impl Mode<'_> {
    pub(super) fn score(&self, doc: &Doc) -> Match {
        match self {
            Mode::Text(q) => score_doc(q, doc),
            Mode::Date(p) => score_dates(*p, doc),
            Mode::All => Match { score: 1.0, hits: vec![], partial: false, named: false },
        }
    }
}

/// One category's kept matches ranked (`bonus` adds the kind's own points), the first `limit` with their reasons.
pub(super) fn best<'a, D>(docs: &'a [D], kept: Vec<(usize, Match)>, doc: impl Fn(&D) -> &Doc, bonus: impl Fn(&D, &Match) -> f32, q: &Query, limit: usize) -> (usize, Vec<(&'a D, Match, Vec<Why>)>) {
    let mut v: Vec<(f32, &D, Match)> = kept.into_iter().map(|(i, m)| (100.0 * m.score + bonus(&docs[i], &m), &docs[i], m)).collect();
    let total = v.len();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    v.truncate(limit);
    (total, v.into_iter().map(|(_, d, m)| { let w = reasons(doc(d), &m, q); (d, m, w) }).collect())
}

/// What a query's filters let through.
struct Pass {
    f: Filters,
    /// key prefixes of the collections `source:` names; None: any
    within: Option<Vec<String>>,
    /// the events and tasks `title:` and `color:` name; None: any
    named: Option<std::collections::HashSet<String>>,
}

impl Pass {
    fn lets(&self, contact: bool, key: &str, d: &Doc) -> bool {
        self.f.cats.iter().all(|c| d.cats.contains(c))
            && self.within.as_ref().is_none_or(|w| w.iter().any(|p| key.starts_with(p.as_str())))
            && match &self.named {
                None => true,
                Some(_) if contact => self.f.colors.is_empty() && d.fields.first().is_some_and(|t| self.f.titles.contains(&title_key(&t.raw))),
                // the whole entry is meant, not an occurrence of it with a title of its own
                Some(k) => !d.alt && k.contains(key),
            }
    }
}

/// Every matching document of the wanted kinds the filters let through: (kind 0 events / 1 contacts / 2 tasks, index,
/// match). `evs`: the event documents searched (the index's, or those of all years).
fn gather(ix: &Index, evs: &[Arc<EvDoc>], mode: &Mode, scope: Option<&'static str>, pass: &Pass) -> Vec<(u8, usize, Match)> {
    let want = |k: &str| scope.is_none_or(|s| s == k);
    let mut out = vec![];
    let mut add = |cat: u8, docs: &mut dyn Iterator<Item = (&str, &Doc)>| {
        for (i, (key, d)) in docs.enumerate() {
            if !pass.lets(cat == 1, key, d) {
                continue;
            }
            let m = mode.score(d);
            if m.score > 0.0 {
                out.push((cat, i, m));
            }
        }
    };
    if want("event") {
        add(0, &mut evs.iter().map(|e| (e.key.as_str(), &e.doc)));
    }
    if want("contact") {
        add(1, &mut ix.contacts.iter().map(|c| (c.hit.key.as_str(), &c.doc)));
    }
    if want("task") {
        add(2, &mut ix.tasks.iter().map(|t| (t.hit.key.as_str(), &t.doc)));
    }
    out
}

/// The relevance floor, relative to the best match: clear best hits (a whole word or a word's start in
/// a title, ≥ .85) drop what is far below them; a vague best (a typo, letters left out) keeps nearly
/// everything, since that is all there is. Many clear hits raise the floor a little more. A title or name holding
/// every word as typed stays whatever its score (`Match::named`): "all results" means all.
pub(super) fn cutoff(all: &mut Vec<(u8, usize, Match)>) {
    let min = floor(&all.iter().map(|x| x.2.score).collect::<Vec<_>>());
    all.retain(|x| x.2.score >= min || x.2.named);
}

/// The lowest score `cutoff` keeps among `scores`.
pub(super) fn floor(scores: &[f32]) -> f32 {
    let top = scores.iter().copied().fold(0.0, f32::max);
    let clear = scores.iter().filter(|&&s| s >= 0.7 * top).count();
    let mut r = if top >= 0.85 { 0.5 } else if top >= 0.6 { 0.35 } else { 0.15 };
    if clear >= 10 {
        r += 0.1;
    }
    r * top
}

pub(super) fn rank(ix: &Index, evs: &[Arc<EvDoc>], all: Vec<(u8, usize, Match)>, mode: &Mode, q: &Query, today: NaiveDate, limit: usize, res: &mut SearchResult) {
    let mut by: [Vec<(usize, Match)>; 3] = Default::default();
    for (cat, i, m) in all {
        by[cat as usize].push((i, m));
    }
    let [ev_hits, cts, tks] = by;
    // the occurrence shown: the next one (a date query: the next one on that day), else the last
    let occ = |e: &EvDoc| {
        let on = |o: &&(NaiveDateTime, String)| match mode { Mode::Date(p) => DateField::of("", o.0.date(), 0.0).hits(*p), _ => true };
        e.occ.iter().filter(on).find(|o| o.0.date() >= today).or(e.occ.iter().filter(on).last()).cloned().unwrap_or_default()
    };
    let (total, hits) = best(evs, ev_hits, |e| &e.doc, |e, _| 30.0 * near(occ(e).0.date(), today, 60.0, 30.0) - if e.cancelled { 8.0 } else { 0.0 }, q, limit);
    res.totals.events = total;
    res.events = hits
        .into_iter()
        .map(|(e, _, mut why)| {
            why.iter_mut().filter(|w| w.f == "date").for_each(|w| w.shown = true); // the row shows the occurrence's day
            let (start, time) = occ(e);
            EventHit { key: e.key.clone(), uid: e.uid.clone(), summary: e.summary.clone(), date: start.date(), time, color: e.color.clone(), cal_name: e.cal_name.clone(), count: e.occ.len(), read_only: false, why }
        })
        .collect();
    let (total, hits) = best(&ix.contacts, cts, |c| &c.doc, |_, _| 0.0, q, limit);
    res.totals.contacts = total;
    res.contacts = hits.into_iter().map(|(c, _, why)| ContactHit { why, ..c.hit.clone() }).collect();
    let (total, hits) = best(&ix.tasks, tks, |k| &k.doc, |k, _| if k.open { 12.0 + k.hit.due.map_or(0.0, |d| 8.0 * near(d, today, 30.0, 30.0)) } else { 0.0 }, q, limit);
    res.totals.tasks = total;
    res.tasks = hits.into_iter().map(|(k, _, why)| TaskHit { why, ..k.hit.clone() }).collect();
}

/// `limit`: hits per kind (the drop-down asks for 5, the "all results" dialog for 200); every hit carries why it
/// was found. A query that is a day (`17.11.`, `17.11.1987`) searches the dates. Events are searched in the
/// index's window (±2 years) unless `all_years` or the query filters by category, title or colour
/// (`Filters::all_years`): a category's events are all of them, as the settings page counts them.
#[allow(clippy::too_many_arguments)]
pub async fn search(state: &AppState, user: &Principal, q: &str, today: NaiveDate, tz: chrono_tz::Tz, lang: &str, limit: usize, all_years: bool) -> AppResult<SearchResult> {
    let (scope, rest) = split_scope(q);
    let f = split_filters(rest);
    let rest = f.rest.clone();
    let rest = rest.as_str();
    let filtered = f.any();
    let jump = if scope.is_none() && !filtered { parse_date_query(rest, today) } else { None };
    let mut query = Query::new(rest);
    let mut res = SearchResult { jump, scope, events: vec![], contacts: vec![], tasks: vec![], totals: Totals::default() };
    let only_filters = filtered && query.phrase.is_empty();
    if query.phrase.chars().count() < 2 && !only_filters {
        return Ok(res);
    }
    let within = if f.sources.is_empty() { None } else { Some(in_sources(state, user, &f.sources).await?) };
    let named = if f.colors.is_empty() && f.titles.is_empty() { None } else { Some(named(state, user, &f).await?) };
    let pass = Pass { f, within, named };
    let ix = index(state, user, today, tz, lang).await?;
    let evs = if all_years || pass.f.all_years() { ix.all_years(state, user).await? } else { ix.events.clone() };
    if only_filters {
        let all = gather(&ix, &evs, &Mode::All, scope, &pass);
        rank(&ix, &evs, all, &Mode::All, &query, today, limit, &mut res);
        return Ok(res);
    }
    if let Some((y, Some(m), Some(d))) = date_parts(rest) {
        let mode = Mode::Date((y, m, d));
        let all = gather(&ix, &evs, &mode, scope, &pass);
        rank(&ix, &evs, all, &mode, &query, today, limit, &mut res);
        return Ok(res);
    }
    // loosen step by step while there is no clear hit and fewer than 3 are left above the floor
    let mut all = vec![];
    for tier in 0..=2 {
        query.tier = tier;
        all = gather(&ix, &evs, &Mode::Text(&query), scope, &pass);
        if all.iter().any(|x| !x.2.partial) {
            all.retain(|x| !x.2.partial); // documents with every word make those with half of them moot
        }
        cutoff(&mut all);
        let top = all.iter().map(|x| x.2.score).fold(0.0, f32::max);
        if all.len() >= 3 || top >= 0.85 {
            break;
        }
    }
    rank(&ix, &evs, all, &Mode::Text(&query), &query, today, limit, &mut res);
    Ok(res)
}

/// The keys of the events and tasks with one of the filter's titles and own colours: read from the objects themselves, as
/// the colours page reads them (`colors::own`; an entry without a title is `title:""`).
async fn named(state: &AppState, user: &Principal, f: &Filters) -> AppResult<std::collections::HashSet<String>> {
    let mut out = std::collections::HashSet::new();
    for cal in &events::visible_calendars(state, user, None).await? {
        let meta = events::object_meta(state, cal).await?;
        let hits = meta.objs.iter().filter(|o| (f.titles.is_empty() || f.titles.contains(&title_key(o.summary.as_deref().unwrap_or_default()))) && (f.colors.is_empty() || crate::domain::colors::own(cal, o).is_some_and(|c| f.colors.contains(&c))));
        out.extend(hits.map(|o| format!("{}/{}/{}", cal.principal, cal.id, o.id)));
    }
    Ok(out)
}

/// The collections a `source:` filter names (`Filters::sources`), as key prefixes ("home/collection/"): by name, or by
/// name and owner as the search field completes it where two have one name (`Source::full`).
async fn in_sources(state: &AppState, user: &Principal, names: &[String]) -> AppResult<Vec<String>> {
    let hit = |name: &str, label: Option<&str>| names.contains(&fold(name.trim())) || label.is_some_and(|l| names.contains(&fold(&format!("{} ({l})", name.trim()))));
    let cals = events::visible_calendars(state, user, None).await?;
    let abs = collections::addressbooks_for(state, user, false).await?;
    let c = cals.iter().filter(|c| hit(&c.displayname, c.label())).map(|c| format!("{}/{}/", c.principal, c.id));
    Ok(c.chain(abs.iter().filter(|a| hit(&a.displayname, a.label())).map(|a| format!("{}/{}/", a.principal, a.id))).collect())
}

/// Marks the hits of collections the user may only read: the "all results" dialog offers no tick box there.
pub async fn mark_read_only(state: &AppState, user: &Principal, r: &mut SearchResult) -> AppResult<()> {
    let cals = events::visible_calendars(state, user, None).await?;
    let abs = collections::addressbooks_for(state, user, false).await?;
    let ro: Vec<String> = cals.iter().filter(|c| c.read_only).map(|c| format!("{}/{}/", c.principal, c.id)).chain(abs.iter().filter(|a| a.read_only).map(|a| format!("{}/{}/", a.principal, a.id))).collect();
    if ro.is_empty() {
        return Ok(());
    }
    let is = |k: &str| ro.iter().any(|p| k.starts_with(p.as_str()));
    r.events.iter_mut().for_each(|h| h.read_only = is(&h.key));
    r.tasks.iter_mut().for_each(|h| h.read_only = is(&h.key));
    r.contacts.iter_mut().for_each(|h| h.read_only = is(&h.key));
    Ok(())
}

/// What the search field completes a filter's value with (js/search-fill.js, after `category:`, `source:`, `color:`).
#[derive(Debug, serde::Serialize)]
pub struct Values {
    pub categories: Vec<CategoryValue>,
    pub sources: Vec<Source>,
    /// the own colours of events and tasks (`colors::own`), most used first
    pub colors: Vec<ColorValue>,
}

/// A colour and how many events and tasks show it as their own.
#[derive(Debug, Default, serde::Serialize)]
pub struct ColorValue {
    pub hex: String,
    pub event: usize,
    pub task: usize,
}

/// A category and how many events, tasks and contacts carry it.
#[derive(Debug, Default, serde::Serialize)]
pub struct CategoryValue {
    pub name: String,
    pub event: usize,
    pub task: usize,
    pub contact: usize,
}

#[derive(Debug, serde::Serialize)]
pub struct Source {
    /// "home/collection": the target of a move (js/bulk.js)
    pub key: String,
    /// what a calendar takes (VEVENT, VTODO)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<String>,
    pub name: String,
    /// the group's or the sharer's name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// what the filter is written with: the name, with the label where another source has the same name
    pub full: String,
    pub color: String,
    /// someone else's, shared with the user
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub share: bool,
    pub book: bool,
    pub read_only: bool,
    pub event: usize,
    pub task: usize,
    pub contact: usize,
}

pub async fn values(state: &AppState, user: &Principal) -> AppResult<Values> {
    use crate::domain::categories::{index, key};
    let mut cats: std::collections::BTreeMap<String, CategoryValue> = Default::default();
    for scope in ["event", "task"] {
        for u in index(state, user, scope).await? {
            let c = cats.entry(key(&u.name)).or_insert_with(|| CategoryValue { name: u.name.clone(), ..Default::default() });
            *(if scope == "event" { &mut c.event } else { &mut c.task }) = u.count;
        }
    }
    let mut sources = vec![];
    let mut colors: std::collections::BTreeMap<String, ColorValue> = Default::default();
    for c in events::visible_calendars(state, user, None).await? {
        let meta = events::object_meta(state, &c).await?;
        for (o, hex) in meta.objs.iter().filter_map(|o| Some((o, crate::domain::colors::own(&c, o)?))) {
            let v = colors.entry(hex.clone()).or_insert_with(|| ColorValue { hex, ..Default::default() });
            *(if o.event { &mut v.event } else { &mut v.task }) += 1;
        }
        let event = meta.objs.iter().filter(|o| o.event).count();
        sources.push(Source { key: format!("{}/{}", c.principal, c.id), components: c.components.clone(), name: c.displayname.trim().into(), label: c.label().map(str::to_string), full: String::new(), color: c.color.clone(), share: c.view.is_copy(), book: false, read_only: c.read_only, event, task: meta.objs.len() - event, contact: 0 });
    }
    let abs = collections::addressbooks_for(state, user, false).await?;
    let people = contacts::contacts_for(state, &abs).await?;
    for a in &abs {
        sources.push(Source { key: format!("{}/{}", a.principal, a.id), components: vec![], name: a.displayname.trim().into(), label: a.label().map(str::to_string), full: String::new(), color: a.color.clone(), share: a.view.is_copy(), book: true, read_only: a.read_only, event: 0, task: 0, contact: people.iter().filter(|p| p.principal == a.principal && p.ab_id == a.id).count() });
    }
    for p in people.iter() {
        let own: std::collections::HashSet<String> = p.categories.iter().map(|c| c.trim()).filter(|c| !c.is_empty()).map(key).collect();
        for k in own {
            let c = cats.entry(k.clone()).or_insert_with(|| CategoryValue { name: p.categories.iter().find(|c| key(c) == k).map(|c| c.trim().to_string()).unwrap_or_default(), ..Default::default() });
            c.contact += 1;
        }
    }
    let mut names: HashMap<String, usize> = HashMap::new();
    for s in &sources {
        *names.entry(fold(&s.name)).or_default() += 1;
    }
    for s in &mut sources {
        s.full = match &s.label { Some(l) if names[&fold(&s.name)] > 1 => format!("{} ({l})", s.name), _ => s.name.clone() };
    }
    sources.retain(|s| !s.name.is_empty());
    let mut categories: Vec<CategoryValue> = cats.into_values().collect();
    categories.sort_by(|a, b| (b.event + b.task + b.contact).cmp(&(a.event + a.task + a.contact)).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    let mut colors: Vec<ColorValue> = colors.into_values().collect();
    colors.sort_by_key(|c| std::cmp::Reverse(c.event + c.task));
    Ok(Values { categories, sources, colors })
}

/// A past event offered as the template of a new one while its title is typed (`suggest`).
#[derive(Debug, serde::Serialize)]
pub struct Suggestion {
    /// the event whose attributes the new one takes: the title's most recent past occurrence
    pub key: String,
    pub summary: String,
    /// past occurrences of the title (every event and series with it, since 1900: `past_events`)
    pub count: usize,
    pub last: NaiveDate,
    pub time: String,
    pub color: String,
    pub cal_name: String,
}

/// Up to `limit` past events whose title matches `q`, one per title (folded words). The title match
/// only has to pass the relevance floor of `search` (`floor`: a clear match drops the typos); among
/// what passes, the title used most often ranks first, then the closer match, then the more recent.
/// Cancelled events and events without a past occurrence are no template.
pub async fn suggest(state: &AppState, user: &Principal, q: &str, now: NaiveDateTime, tz: chrono_tz::Tz, lang: &str, limit: usize) -> AppResult<Vec<Suggestion>> {
    let mut query = Query::new(q);
    if query.phrase.chars().count() < 2 {
        return Ok(vec![]);
    }
    query.tier = 1; // typos and letters left out count in a title (weight 1)
    let ix = index(state, user, now.date(), tz, lang).await?;
    let past = ix.past.get_or_try_init(|| past_events(state, user, now.date(), tz)).await?;
    Ok(suggestions(past, &query, now, limit))
}

/// Every occurrence up to tomorrow, one document per event or series with its title (its earliest occurrence's) as
/// the only field. Unlike the search corpus it reaches back to 1900: a title used a lot years ago is still a good
/// template. Occurrences before yesterday are only counted (`EvDoc::older`, the latest of them kept in `occ`): a
/// daily series since 2015 is ~4 000 of them, and `events::past` counts them without the views' cap.
async fn past_events(state: &AppState, user: &Principal, today: NaiveDate, tz: chrono_tz::Tz) -> AppResult<Vec<EvDoc>> {
    let t0 = Instant::now();
    let cals = events::visible_calendars(state, user, None).await?;
    let (from, to) = (NaiveDate::from_ymd_opt(1900, 1, 1).unwrap(), today + Duration::days(1));
    let label = |(t, all_day): (NaiveDateTime, bool)| (t, if all_day { String::new() } else { t.format("%H:%M").to_string() });
    let mut n = 0;
    let evs: Vec<EvDoc> = events::past(state, &cals, from, today - Duration::days(1), to, tz)
        .await?
        .into_iter()
        .map(|p| {
            let i = &p.first;
            n += p.older + p.recent.len();
            let doc = Doc { fields: vec![Field::new("title", &i.summary, 1.0)], ..Default::default() };
            let occ = p.latest_older.into_iter().chain(p.recent).map(label).collect();
            EvDoc { key: i.key(), uid: i.uid.clone(), summary: i.summary.to_string(), color: i.color.clone(), cal_name: i.cal_name.clone(), cancelled: i.cancelled, older: p.older.saturating_sub(1), occ, doc }
        })
        .collect();
    tracing::debug!(occurrences = n, events = evs.len(), ms = t0.elapsed().as_millis() as u64, "past events for suggestions");
    Ok(evs)
}

pub(super) fn suggestions(events: &[EvDoc], q: &Query, now: NaiveDateTime, limit: usize) -> Vec<Suggestion> {
    // folded title → (past occurrences, score, index of the event with the latest one, that occurrence)
    let mut groups: HashMap<String, (usize, f32, usize, &(NaiveDateTime, String))> = HashMap::new();
    for (i, e) in events.iter().enumerate().filter(|(_, e)| !e.cancelled) {
        let shown = e.occ.partition_point(|o| o.0 < now); // `occ` is sorted
        let (Some(last), Some(title)) = (shown.checked_sub(1).map(|p| &e.occ[p]), e.doc.fields.first()) else { continue };
        let past = e.older + shown;
        let score = field_score(q, title);
        if score == 0.0 {
            continue;
        }
        let g = groups.entry(title.words.join(" ")).or_insert((0, score, i, last));
        g.0 += past;
        g.1 = g.1.max(score); // "Zahnarzt" and "Zahnarzt!" share the group, not the phrase bonus
        if last.0 > g.3.0 {
            (g.2, g.3) = (i, last);
        }
    }
    let min = floor(&groups.values().map(|g| g.1).collect::<Vec<_>>());
    let mut v: Vec<_> = groups.into_values().filter(|g| g.1 >= min).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.total_cmp(&a.1)).then(b.3.0.cmp(&a.3.0)));
    v.into_iter()
        .take(limit)
        .map(|(count, _, i, last)| {
            let e = &events[i];
            Suggestion { key: e.key.clone(), summary: e.summary.clone(), count, last: last.0.date(), time: last.1.clone(), color: e.color.clone(), cal_name: e.cal_name.clone() }
        })
        .collect()
}
