# The catalog of apps

Rivet Manager and rivetctl list the apps from a catalog: each app's name, words, icons, what sort
of program it is, the names of its program, downloads and tags, and whether it's held back. The
catalog is **fetched**, so a new app, a new blurb or icon, or a hold lifted reaches people at their
next check, without a release of Rivet Manager or rivetctl. Each carries a copy of its own for the
first run and for whenever the fetched one can't be used.

The catalog only describes apps. What gets installed still comes from the apps' own releases in
rivetsoft/apps, each download checked against its published sha256, exactly as before.

```mermaid
flowchart LR
    M["each app's<br/>[package.metadata.rivet]"] --> C["rivet catalog"]
    T["rivet.toml [catalog]<br/>order, min-client"] --> C
    C --> B["crates/rivet-install/catalog.json<br/>(built in)"]
    C --> P["catalog.yml on main:<br/>catalog.json + .sig + icons"]
    P --> R["rolling 'catalog' release"]
    R --> F["rivet-install's feed<br/>ETag, every 6 hours"]
    F --> K["~/.cache/rivet-manager/catalog"]
    K --> U["Rivet Manager, rivetctl"]
    B --> U
```

## Where it comes from

The one source is each app's `[package.metadata.rivet]` in its Cargo.toml ([cli.md](cli.md)) and
`[catalog]` in `rivet.toml`:

| Catalog field | From |
| --- | --- |
| `id`, `title`, `bin` | `id`, `name`, `program` |
| `blurb` | `copy.short` (the package's `description` for an app with no copy) |
| `kind` | `role` (`shell`, `manager`), else `compositor`, else `command` for a `tui`, `cli` or `system` app, else `app` |
| `category` | `category` (`utility`: Rivet Manager and rivetctl list it under Utilities, apart from the apps); left out otherwise. Programs from before it pass over it |
| `dist`, `tag_prefix` | `release.dist`, `release.tag` |
| `held`, `edge_while_held`, `system` | the same in `release` |
| `was`, `bin_was` | `release.old-name`, `release.old-program` |
| `yanked` | `release.yanked`: versions pulled with `rivet yank` ([releasing.md](releasing.md#pulling-a-release)), never offered or installed. Programs from before it pass over it |
| `os` | `runs-on` (Linux and FreeBSD unless it says; Softcore is `["linux"]`) |
| `min_client` | `release.min-client`, per app; `[catalog] min-client` for the whole catalog |
| `signed_from` | `release.signed-from`: the version the app's downloads are signed from (docs/signed-downloads.md); left out until then |
| `icons` | `data/ICON.svg` (Retro) and `data/ICON-modern.svg` (Modern), each with its sha256 |
| order | `[catalog] order` |

`rivet catalog` writes the built-in copy, `crates/rivet-install/catalog.json`, and rivet-install
compiles it in with each icon it names (its `build.rs`). `rivet catalog --check` fails when the
copy isn't what the metadata says, and so does rivet-cli's test
`the_built_in_catalog_matches_the_workspace`, so CI holds them together. `rivet copy sync` keeps the
blurbs in it, and `rivet new` adds a new app to the order and the copy. Change the metadata, then
run `rivet catalog`.

## Publishing

`.github/workflows/catalog.yml` runs on every push to main that touches the apps' metadata, icons,
`rivet.toml` or the catalog code, on every published release, and by hand. It checks the built-in
copy, runs `rivet catalog --publish dist/catalog`, signs `catalog.json`, and puts it, its signature
and every icon on the **rolling `catalog` pre-release** of rivetsoft/apps (never "latest"), icons
first, then the catalog, then removing what it no longer names:

    https://github.com/rivetsoft/apps/releases/download/catalog/catalog.json
    https://github.com/rivetsoft/apps/releases/download/catalog/catalog.json.sig
    https://github.com/rivetsoft/apps/releases/download/catalog/rivet-notes.svg …

Why a release and not the website: the workflow that has the data publishes it with the
repository's own token, in the same place the downloads are, with no key for another repository
and no wait for the site's hourly build; the `arch` release is published the same way. The site
lists releases by their apps' tags, so it passes over `catalog`, as it does `arch`. If the site
should serve it later, it can copy the release's files at build time.

## Signing

`catalog.json.sig` is an Ed25519 signature of `catalog.json`'s exact bytes, in base64. CI makes it
with openssl from the repository secret **`RIVET_CATALOG_SIGNING_KEY`**, and rivet-install checks
it with the public keys in `feed::KEYS`.

Making the key, once, on a computer you trust:

```sh
openssl genpkey -algorithm ed25519 -out rivet-catalog.pem
# The secret: the whole PEM file, as RIVET_CATALOG_SIGNING_KEY in the repository's Actions secrets.
# The public key, for feed::KEYS in crates/rivet-install/src/feed.rs:
openssl pkey -in rivet-catalog.pem -pubout -outform DER | tail -c 32 | base64 -w0
```

Then add the public key to `KEYS` in a pull request. Rivet Manager and rivetctl carry one from
their first releases that fetch the catalog, so a catalog without a good signature is refused and
the last good one stays in use. (With no key in `KEYS`, the workflow would publish unsigned with a
warning and the catalog would be taken unsigned; either way it can't redirect an install, below.) To change keys, add the new public key
beside the old, release, then sign with the new key and drop the old one later. The workflow
fails if `KEYS` is set and the secret is missing or isn't one of them.

## What a fetched catalog can and can't change

A fetched catalog is held to the built-in copy (`catalog::vet`):

- An app this program knows keeps its program, downloads, tags and old names (`bin`, `dist`,
  `tag_prefix`, `was`, `bin_was`), so a catalog can never point it at another app's downloads or
  make an update take another program away. Once installed for everyone, it stays so, and only
  Rivet Manager is the manager.
- A new app can't use a name, program, download or tag another app has, has no old names, and its
  tags are `DIST-v`.
- Every name is lowercase letters, digits and dashes; one that isn't makes the whole catalog
  unusable.
- Icons are fetched only from beside the catalog, at most 512 KiB each, and kept only when they
  match their sha256 (`~/.cache/rivet-manager/catalog/icons/SHA256.svg`). Until one is here, the
  built-in icon is shown.
- What it may change: the title, the blurb, the kind, the icons, held and edge-while-held, which
  systems it runs on, and min_client; it may begin signing for an app or bring it forward
  (`signed_from`), never take it back or put it off; it may yank versions, never give back one the
  built-in copy yanks; and it may add apps. A known app it leaves out stays listed, and one that was a utility stays one.

## Fetching and caching

rivet-install's `feed` fetches it with curl, as it fetches everything, with `If-None-Match` and
`If-Modified-Since` from the last answer, so an unchanged catalog costs a 304. It asks with the
releases (`releases::check`), at most every 6 hours, or 15 minutes after a check that failed (one
made offline at sign-in, say); Rivet Manager's Check for Updates, rivetctl's
R key and `rivetctl catalog refresh` ask now. What it keeps, in `~/.cache/rivet-manager/catalog/`:
`catalog.json`, its `.sig`, `state.json` (the address, ETag, date, when it was fetched and checked,
and the last error) and `icons/`. A new catalog and its signature are both written beside their
places before either is moved in, so a disk that fills partway leaves the last pair in use.

What's used, in order: the fetched catalog kept there, when it was fetched from this address,
signed when a key is required, and readable by this version; else the built-in copy. A check that
fails (offline, a 404, a bad signature, a broken file) leaves what's kept in place and says why in
`rivetctl doctor`.

When a key is required, the kept catalog is checked against the `.sig` kept beside it every time
it's read, not only when it's fetched, so a file changed in the cache folder is never used (the
built-in copy is, until the next check fetches it whole again). And a fetched catalog whose
`generated` is before the kept one's is refused: an old catalog's signature stays good forever,
so without this, serving one again would undo every hold made or lifted since.

`RIVET_CATALOG_URL` fetches from another address (a test server), and `RIVET_CATALOG_KEY` adds a
public key. A run against a stand-in GitHub (`RIVET_WELCOME_API`) or a releases file never fetches
the published catalog unless `RIVET_CATALOG_URL` is set.

## Versions: schema and min_client

- `schema` is the format. This program reads 1 up to `catalog::SCHEMA`. A field added that older
  programs can do without doesn't raise it (they pass over fields they don't know); a change they
  would get wrong does. A catalog in a newer schema is left alone: the last good one stays.
- `min_client`, for the whole catalog: `{ "manager": "0.13.0", "rivetctl": "0.6.0" }`, the oldest
  Rivet Manager and rivetctl that read it. An older one keeps its last good catalog (or the
  built-in copy), says **Update Rivet Manager to see the latest apps** (rivetctl: **Update
  rivetctl to see the latest apps**), and offers its own update, since each is an app in the
  catalog.
- `min_client`, for one app: an app that needs a newer installer (a new kind, install step or
  layout) is listed, marked **Needs Rivet Manager 0.13.0 or newer**, and isn't installed or updated
  by an older one. An app of a kind this program doesn't know is listed that way when its
  min_client names this program, and left out when it doesn't. Rivet Manager's and rivetctl's
  own entries never name themselves there, which `rivet catalog` fails on: every copy old
  enough to need the update would refuse to install it. The catalog's own min_client is what
  makes an older one update first.
- Newer programs read older catalogs: every field but `id`, `title`, `bin`, `dist` and
  `tag_prefix` has a default.

## Where it shows

- `rivetctl catalog` says where the catalog came from; `rivetctl catalog refresh` fetches it now.
  Both take `--json`.
- `rivetctl doctor` ends with a `Catalog:` line (fetched from where, when it was made, signed or
  not, how many apps, and the last check's error), and `--json` has it as `catalog`.
- `rivetctl list` marks an app that needs a newer rivetctl, and `--json` has it as `needs`.
- Rivet Manager shows "Update Rivet Manager to see the latest apps" with its update over the list,
  and "Needs Rivet Manager VERSION or newer" on such an app's card.
