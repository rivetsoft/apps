# Templates

A template is a plain note. Any note in the vault's templates folder (`Templates/` unless the
Modules page of Preferences names another) is one, in subfolders too. Nothing about a template is
kept outside its file, so templates sync, move and open like any other note, and Obsidian's core
Templates plugin reads the same files.

## Using them

| What | How | What happens |
| --- | --- | --- |
| New Note from Template | Ctrl+Alt+N, File menu, Quick Actions | The quick panel lists the templates. Picking one makes a note from it in the current folder (the top of the vault while the current folder is the templates folder) and opens it with the caret at `{{cursor}}`. |
| Insert Template | Shift+Ctrl+I, Edit menu, Quick Actions | Puts the template's text into the open note at the caret, over the selection if there is one. The caret ends at `{{cursor}}`, or after the text. |
| Daily notes | Modules page, Daily notes, Template | A new daily note is made from the template. Today's note that's already there is never changed. |

Templates are left out of search, the tags list, the Todos page and its counts in Peek. They show
in the folder tree, in a folder with its own icon, and in Quick Open, so they're easy to edit.

## Placeholders

| Placeholder | Becomes | Obsidian |
| --- | --- | --- |
| `{{date}}` | Today, `YYYY-MM-DD` | Same |
| `{{time}}` | Now, `HH:mm` | Same |
| `{{date:FORMAT}}`, `{{time:FORMAT}}` | Now, in a Moment.js format | Same |
| `{{title}}` | The note's title | Same |
| `{{cursor}}` | Nothing; the caret goes here | Left as written |
| `{{NAME}}` | The note's property `NAME` | Left as written |
| `{{prop:NAME}}` | The note's property `NAME`, even when `NAME` is `date`, `time`, `title` or `cursor` | Left as written |

- Formats take Moment.js tokens: `YYYY` `YY`, `MMMM` `MMM` `MM` `M`, `DD` `D` `Do` `DDD` `DDDD`,
  `dddd` `ddd` `dd` `d`, `HH` `H` `hh` `h`, `mm` `m`, `ss` `s`, `A` `a`, `WW` `W` (ISO week),
  `GGGG`, `Q` and `X`. Text in `[brackets]` is kept as it is: `{{date:[Week] W}}`. Month and day
  names are English.
- Built-in names are lower case, as in Obsidian. `{{Title}}` is the property `Title`.
- A property that isn't there, or is empty, becomes nothing. A list becomes its items joined with
  `, `. Links and tags stay as written (`"[[Alice]]"` becomes `[[Alice]]`), and nested YAML comes
  out as written.
- A placeholder is on one line. Anything else in braces is left alone.
- Only the first `{{cursor}}` counts; the others are taken out.

### Which note's properties

- **New Note from Template** and **daily notes**: the new note's properties, which are the
  template's frontmatter with Notes' own fields added (below).
- **Insert Template**: the open note's properties, with the template's added.

## Frontmatter

The template's frontmatter is copied as written, comments and layout included, with its
placeholders filled. Notes then adds the fields it gives every new note, each only when the
template doesn't have it, after the template's own:

- New Note from Template: `title`, `created` and `tags: []`.
- Daily notes: `created` and `tags: [daily]`.

Inserting a template into a note adds the template's properties the note doesn't have, and adds
the template's items to a list or tags property both have. Properties the note already has keep
their values. When the note is saved, only those lines are written again, as with any change made
in the properties.

## Naming new notes

A note made with New Note from Template is named from its template's `title` property, with
placeholders filled: `title: "Meeting {{date}}"` makes "Meeting 2026-12-12". In that pattern,
`{{title}}` is the template's own name. A template without a `title` makes notes named after it
and the date ("Meeting 2026-12-12"). When the name is taken, a number goes after it ("Meeting
2026-12-12 2"). Characters a file name can't have become spaces in the file's name; the `title`
property keeps them.

## An example

`Templates/Meeting.md`:

```markdown
---
title: "{{title}} {{date:MMM D}}"
tags: [meeting]
project: "[[Rivet]]"
---
## {{title}}

For {{project}}, {{date:dddd}} at {{time}}.

- {{cursor}}
```

New Note from Template on Thursday, December 3, 2026, at 9:05 makes `Meeting Dec 3.md`:

```markdown
---
title: Meeting Dec 3
tags: [meeting]
project: "[[Rivet]]"
created: 2026-12-03 09:05
---
## Meeting Dec 3

For [[Rivet]], Thursday at 09:05.

- 
```

Templates can hold journal blocks, todos and anything else a note can.

## Not supported

Scripts (Templater's `<% %>`) aren't run; they stay in the text as written.
