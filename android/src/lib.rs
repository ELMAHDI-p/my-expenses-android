//! My Expenses. The Android framework enters here through a generated Activity.
mod alerts;
mod app;
mod appearance;
mod audience;
mod chart;
mod currency;
mod device;
mod download;
mod drive;
mod editor;
mod excel;
mod feedback;
mod finance;
mod guide;
mod guide_topics;
mod i18n;
mod launch;
mod modal;
mod model;
mod paint;
mod picker;
mod planner;
mod platform;
mod reports;
mod tools;
mod updates;
mod view;
mod worker;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

mod screens;
mod symbols;

mod art;
mod motion;
