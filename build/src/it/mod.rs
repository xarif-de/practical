//! Route-level tests: the real router (`build_router`) on a temporary RustiCal database
//! (`testkit::TestApp`), driven like the browser and app.js drive it.

mod api_events;
mod api_more;
mod assets;
mod bulk;
mod auth;
mod caches;
mod categories;
mod connect;
mod guards;
mod history;
mod http;
mod interop;
mod onboarding;
mod remote;
mod runtime;
mod pages;
mod poison;
pub mod seed;
mod sessions;
mod settings;
mod shares;
mod sharing;
mod sync_uid;
mod units;
mod uploader;
mod validators;
mod views;
