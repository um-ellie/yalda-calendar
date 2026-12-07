//! Core library for Yalda Calendar.
//!
//! Provides pure, terminal-independent calendar date conversion,
//! validation, localization, month-grid computation, cultural/holiday
//! event loading and evaluation, and the terminal user interface.

pub mod calendar;
pub mod cli;
pub mod events;
pub mod theme;
pub mod tui;
