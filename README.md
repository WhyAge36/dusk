# Dusk

The look that [Moth](https://github.com/WhyAge36/moth),
[Silverfish](https://github.com/WhyAge36/silverfish) and their siblings
share: near-black, quiet greys, one accent, and windows without a title
bar. Built on [iced](https://iced.rs) 0.14.

- `style`: the palette, fonts (SF Pro on macOS) and widget styles.
- `window`: window settings with no title bar; on macOS, hiding the window
  buttons once a window opens.
- `widget`: hover hints with their key, faded and clipped lines, tinted icons.
- `toast`: the floating confirmation pill.
- `list`: long lists that only build the rows in view.
- `slide`: content sliding in, and easing for motion.
- `symbol`: icons that are SF Symbols on macOS (drawn by the system at run
  time; the artwork is never shipped) and the app's own SVG elsewhere.
- `theme`: the `[theme]` table of an app's config (`#rrggbb` colours).
- `screenshot` (feature): render a window to a PNG and quit, for checking
  the look without a screen.

Apps use it as a git dependency:

```toml
dusk = { git = "https://github.com/WhyAge36/dusk" }
```

To work on Dusk and an app together, point the app at a local checkout
in the app's `.cargo/config.toml` (not committed):

```toml
[patch."https://github.com/WhyAge36/dusk"]
dusk = { path = "../Dusk" }
```

`nix develop` gives a shell with the Rust tools.

## Licence

GPL-3.0-or-later; see `LICENSE`.
