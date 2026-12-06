// SPDX-License-Identifier: GPL-3.0-only

//! netman's terminal design system, on `ratatui`: the look and the reusable pieces, taking
//! plain values (text, a percentage, a few flags). It knows nothing of networks.
//!
//! Three levels, each built from those below: [`tokens`] (the theme), [`atoms`] (the lines
//! a view is made of: key hints, field labels and values, a text field, a menu entry,
//! headings), [`molecules`] (a centred dialog, the help overlay, a menu).

pub mod atoms;
pub mod molecules;
pub mod tokens;
