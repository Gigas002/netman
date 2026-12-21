# netman-tui-ui

netman's terminal design system, on `ratatui`: the look and the reusable pieces, taking
plain values (text, a percentage, a few flags). It knows nothing of networks; the binary
(`netman`) turns connections into these values.

May depend on: no workspace crate; restricted libraries: `ratatui`
([docs/CRATES.md](../../docs/CRATES.md)).

| Level | Module | What |
| ----- | ------ | ---- |
| Tokens | `tokens::theme` | The colors and styles: active, dim, accent, warning, the selection, a signal's color |
| Atoms | `atoms::hints` | A dialog's key hints, the bottom bar |
| Atoms | `atoms::field` | A label, a labelled value, a choice, a cycler, an error, a text field with its cursor |
| Atoms | `atoms::entry` | A menu entry |
| Atoms | `atoms::heading` | A list's group rule, a title, a section |
| Molecules | `molecules::dialog` | A centred, bordered dialog over the screen |
| Molecules | `molecules::help` | The help overlay: keys by section |
| Molecules | `molecules::menu` | A menu: a question, entries, the keys |
