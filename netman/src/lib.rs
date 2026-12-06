// SPDX-License-Identifier: GPL-3.0-only

//! Library target for `netman` — exposes internal modules for integration
//! testing and downstream tooling.

pub mod app;
pub mod cli;
pub mod config;
pub mod logger;
pub mod screens;
pub mod settings;
pub mod ui;
pub mod widgets;

#[cfg(test)]
mod testing;
