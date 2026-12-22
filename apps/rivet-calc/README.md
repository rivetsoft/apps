# Rivet Calc

<!-- copy:lead -->
**Do the math. Keep the receipts.** The answer shows as you type, with exact decimals, scientific and programmer modes, and a history of your calculations to use again.
<!-- /copy:lead -->

**Early alpha**, held back from release: build it from source. Not there yet: a decimal comma
for locales that use one, unit conversion, and graphs.

![Rivet Calc in standard mode](../../docs/screenshots/rivet-calc-wide.png)

- **Type or click.** Type `2+3*4` and 14 is there before you press Enter. Brackets and the usual
  order of operations work, and so do the buttons, with a mouse or a finger.
- **Exact decimals.** 0.1+0.2 is 0.3, and 1/3×3 is 1. Trigonometry, logarithms and roots that don't
  come out whole are rounded, and shown to 12 digits.
- **Percent.** `200+10%` is 220 and `200*10%` is 20.
- **Scientific.** Trigonometry in degrees or radians, hyperbolic functions, logarithms, powers,
  roots, factorials, π and e, a memory and `ans`.
- **Programmer.** Hex, decimal, octal and binary side by side, AND, OR, XOR, NOT, NAND, NOR and
  shifts, in 8, 16, 32 or 64 bit two's complement. Here `^` is XOR.
- **History.** Out of the way until you press its button or F9. Click a calculation to put it back
  on the line; its right-click menu copies or removes it.
- **For AI assistants.** `rivet-calc mcp` serves a `calculate` tool, with no window.

| Key | What it does |
| --- | --- |
| Enter / Esc | Get the answer / clear the line |
| Ctrl+C, Ctrl+Shift+C | Copy the answer |
| Ctrl+V | Paste a calculation |
| Ctrl+1, 2, 3 | Standard, Scientific, Programmer |
| F9 | Show or hide the history |

Rivet Shell's launcher answers quick calculations on its own, so there's no Calc plugin for it.

## A small window that floats

Softcore floats Rivet Calc on its own. On niri:

```kdl
window-rule {
    match app-id="^rivet-calc$"
    open-floating true
}
```

On Hyprland:

```ini
windowrule = float on, match:class ^(rivet-calc)$
```

## Build and run

```sh
cargo run -p rivet-calc
target/debug/rivet-calc --screenshot out.png    # the window with sample data, drawn in memory
```

Its settings are in `~/.config/rivet-calc/settings`, and the history in
`~/.local/share/rivet-calc/history`.
