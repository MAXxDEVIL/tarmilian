# Palette synthesis for GNOME and KDE

## The problem

GNOME and KDE Plasma do not store a 16-colour ANSI palette. They describe a
window background, a foreground, a selection colour and an accent. An app like
Starship or Fastfetch expects `color0`…`color15` though, so tarmilian has to
produce a sensible set.

KDE is easy when Konsole is present: the active Konsole colour scheme *is* a
real ANSI palette, and tarmilian uses it. GNOME, and KDE without a Konsole
scheme, fall back to synthesis.

## Algorithm

Inputs: `background`, `foreground`, `accent`, `mode` (`dark`/`light`).

1. The six hue ramps are fixed and ordered like a terminal:
   red `2°`, green `122°`, yellow `50°`, blue `220°`, magenta `300°`,
   cyan `185°` (HSL).
2. Normal colours (`color1`–`color6`) use saturation `0.58` and lightness
   `0.62` in dark mode, or `0.62` / `0.40` in light mode.
3. Bright colours (`color9`–`color14`) use the same hues at lightness `0.74`
   (dark) or `0.30` (light).
4. `color0` is the background and `color7` the foreground.
5. `color8` is a mix of background and foreground (18 %), giving a visible
   “bright black”.
6. `color15` is the foreground lifted 12 % toward white.

The accent is not forced into a particular slot. It is stored separately as
`accent`, so templates that want the desktop accent get the real value.
`selection` falls back to the accent when the desktop does not expose one.

This intentionally favours legibility over matching a specific upstream theme:
the goal is a coherent terminal palette that looks like the desktop, not an
exact port of Adwaita or Breeze.

## Contrast guarantees

The test suite computes WCAG relative luminance and asserts:

- foreground/background contrast is at least **7:1** for the built-in dark and
  light fallbacks;
- every normal ANSI colour is at least **2:1** against the background, so
  prompt segments remain distinguishable.

If you add a synthesis profile, extend `tests/color_math.rs` rather than
relying on eyeballing a screenshot.

## Overriding

Pass an explicit palette when synthesis is not what you want:

```console
tarmilian apply --colors ~/.config/my-ansi-palette.toml
```

Or define an ANSI scheme for your terminal and point tarmilian at it. On KDE,
installing a Konsole colour scheme automatically takes precedence over
synthesis.
