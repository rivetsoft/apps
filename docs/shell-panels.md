# Rivet Shell panel lines

Each panel is one line of Rivet Shell's settings file (`~/.config/rivet-shell/settings`),
`panel.N=`, with `panel_count=` saying how many there are. The line is `key=value` parts
joined by `;`. Settings writes it; this page is for reading one or writing one by hand. The
code is `PanelCfg::parse` and `PanelCfg::text` in `apps/rivet-shell/src/panels.rs`.

A key that's missing takes its default, and a key the shell doesn't know is skipped, so a line
from an older or newer shell still reads.

```
panel.0=edge=top;floating=true;screen=;left=launcher,workspaces;center=weather,plugin:notes,clock;right=volume,power;anchor=clock
```

| Key | Value |
| --- | --- |
| `edge` | `top`, `bottom`, `left` or `right` |
| `floating` | `true`: a bar with room around it and rounded corners; `false`: edge to edge |
| `islands` | `true`: no bar, each group and each run of items outside one is its own pill |
| `screen` | An output's name, such as `DP-1`; empty: every screen |
| `left`, `center`, `right` | The zones' item ids, comma-separated, in order (top to bottom on a side panel) |
| `anchor` | One item of the center zone kept in the panel's middle (see below) |
| `length`, `along` | Percent of the edge (or `fit`), and `start`, `center` or `end` for a shorter one |
| `hide` | When it slides away, as the dock's setting |
| `look` | Its own look over Appearance's |
| `group` | One group: its items joined by `+`, then `/name:value` parts (`bg`, `fg`, `opacity`, `fade`, `h`, `size`, `min`, `align`, `show`). Once per group |
| `fuse` | `true`: groups side by side join into one shape |
| `offset`, `gap` | Room from the screen's edge and from windows, in points |
| `size`, `spacing` | The bar's thickness and the room between items, in points |
| `font` | A font family's name; empty: Appearance's |
| `sub`, `host`, `stay`, `open`, `reveal`, `linger`, `fit`, `drawer`, `handle` | A sub panel's name and how it opens |

## The center anchor

Without `anchor`, the center zone as a whole sits in the middle of the panel, so adding an item
beside the clock, or one that grows, moves the clock. With `anchor=ID`, the middle of that item
is the middle of the panel (of its height on a side panel): the items before it run out to one
side and the items after it to the other, and its group or island is as long as they make it on
each side, uneven when one side has more.

- Only an item in the center zone can be the anchor, and a panel has one. Settings drops the
  anchor when its item leaves the center zone, and doesn't write one that isn't there.
- When the anchor isn't shown (an item with nothing to show, or one folded away in its group),
  the center zone is in the middle as if there were no anchor.
- When a side zone would run into the center, the center moves over just as far as that side
  needs, as it does without an anchor, and the anchor moves with it.
- A Fit panel is as long as twice the longer half: the anchor's half with the items and the side
  zone before it, or the other.

In Settings, Panels, the pin on a center item's row makes it the anchor; the pin on another item
moves the anchor there, and the pin on the anchor takes it away.
