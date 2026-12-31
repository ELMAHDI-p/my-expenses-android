//! My Expenses. The Android framework enters here through a generated Activity.
mod alerts;
mod app;
mod appearance;
mod chart;
mod currency;
mod drive;
mod excel;
mod feedback;
mod launch;
mod modal;
mod model;
mod paint;
mod picker;
mod platform;
mod reports;
mod updates;
mod view;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

mod screens;
mod symbols;

mod art;
mod motion;
