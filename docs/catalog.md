# The catalog of apps

Rivet Manager and rivet-tui list the apps from a catalog: each app's name, words, icons, what sort
of program it is, the names of its program, downloads and tags, and whether it's held back. The
catalog is **fetched**, so a new app, a new blurb or icon, or a hold lifted reaches people at their
next check, without a release of Rivet Manager or rivet-tui. Each carries a copy of its own for the
first run and for whenever the fetched one can't be used.

The catalog only describes apps. What gets installed still comes from the apps' own releases in
rivetsoft/apps, each download checked against its published sha256, exactly as before.

```mermaid
flowchart LR
    M["each app's<br/>[package.metadata.rivet]"] --> C["rivet-build catalog"]
    T["rivet.toml [catalog]<br/>order, min-client"] --> C
    C --> B["crates/rivet-install/catalog.json<br/>(built in)"]
    C --> P["catalog.yml on main:<br/>catalog.json + .sig + icons"]
    P --> R["rolling 'catalog' release"]
    G["GitHub's releases"] --> I["catalog.yml:<br/>releases.json + .sig"]
    I --> R
    R --> F["rivet-install's feed<br/>ETag, every 6 hours"]
    F --> K["~/.cache/rivet-manager/catalog"]
    K --> U["Rivet Manager, rivet-tui"]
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
| `category` | `category` (`utility`: Rivet Manager and rivet-tui list it under Utilities, apart from the apps); left out otherwise. Programs from before it pass over it |
| `dist`, `tag_prefix` | `release.dist`, `release.tag` |
| `held`, `edge_while_held`, `system` | the same in `release` |
| `was`, `bin_was` | `release.old-name`, `release.old-program` |
| `yanked` | `release.yanked`: versions pulled with `rivet-build yank` ([releasing.md](releasing.md#pulling-a-release)), never offered or installed. Programs from before it pass over it |
| `os` | `runs-on` (Linux and FreeBSD unless it says; Softcore is `["linux"]`) |
| `min_client` | `release.min-client`, per app; `[catalog] min-client` for the whole catalog |
| `signed_from` | `release.signed-from`: the version the app's downloads are signed from (docs/signed-downloads.md); left out until then |
| `icons` | `data/ICON.svg` (Retro) and `data/ICON-modern.svg` (Modern), each with its sha256 |
| order | `[catalog] order` |

`rivet-build catalog` writes the built-in copy, `crates/rivet-install/catalog.json`, and rivet-install
compiles it in with each icon it names (its `build.rs`). `rivet-build catalog --check` fails when the
copy isn't what the metadata says, and so does rivet-build's test
`the_built_in_catalog_matches_the_workspace`, so CI holds them together. `rivet-build copy sync` keeps the
blurbs in it, and `rivet-build new` adds a new app to the order and the copy. Change the metadata, then
run `rivet-build catalog`.

## Publishing

`.github/workflows/catalog.yml` runs on every push to main that touches the apps' metadata, icons,
`rivet.toml` or the catalog code, on every published release, and by hand. It checks the built-in
copy, runs `rivet-build catalog --publish dist/catalog`, signs `catalog.json`, and puts it, its signature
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

Then add the public key to `KEYS` in a pull request. Rivet Manager and rivet-tui carry one from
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
made offline at sign-in, say); Rivet Manager's Check for Updates, rivet-tui's
R key and `rivet-tui catalog refresh` ask now. What it keeps, in `~/.cache/rivet-manager/catalog/`:
`catalog.json`, its `.sig`, `state.json` (the address, ETag, date, when it was fetched and checked,
and the last error) and `icons/`. A new catalog and its signature are both written beside their
places before either is moved in, so a disk that fills partway leaves the last pair in use.

What's used, in order: the fetched catalog kept there, when it was fetched from this address,
signed when a key is required, and readable by this version; else the built-in copy. A check that
fails (offline, a 404, a bad signature, a broken file) leaves what's kept in place and says why in
`rivet-tui doctor`.

When a key is required, the kept catalog is checked against the `.sig` kept beside it every time
it's read, not only when it's fetched, so a file changed in the cache folder is never used (the
built-in copy is, until the next check fetches it whole again). And a fetched catalog whose
`generated` is before the kept one's is refused: an old catalog's signature stays good forever,
so without this, serving one again would undo every hold made or lifted since.

`RIVET_CATALOG_URL` fetches from another address (a test server), and `RIVET_CATALOG_KEY` adds a
public key. A run against a stand-in GitHub (`RIVET_WELCOME_API`) or a releases file never fetches
the published catalog unless `RIVET_CATALOG_URL` is set.

## The index of releases

The catalog says which apps there are; the **index of releases** says what there is to install.
It's a second signed file on the same release:

    https://github.com/rivetsoft/apps/releases/download/catalog/releases.json
    https://github.com/rivetsoft/apps/releases/download/catalog/releases.json.sig

Rivet Manager and rivet-tui used to read GitHub's own list of releases, 100 a page and five pages
at most. That list holds every release ever made, so an app with no release among the newest
500 would have dropped out of it, and each check that found something new cost several of the
60 requests an hour GitHub gives a computer that isn't signed in. The index is one request that
counts against no limit, and it holds only what can be installed.

- **What's in it.** Every published release that still has downloads
  (`utilities/lib/release_index.py`): each app's releases, its edge release, and the bridge
  releases under an old name. Drafts, the `catalog` and `arch` releases, and releases whose
  downloads were pruned are left out. Of each release it keeps what the apps read: the tag, the
  name, whether it's a pre-release, when it came out, its page, and each download's name, address
  and size. Release notes aren't in it. The file is
  `{ "index": 1, "generated": "…", "commit": "…", "releases": [ … ] }`, with the releases as
  GitHub's API lists them, so the same code reads both.
- **When it's made.** The `index` job of `catalog.yml` runs when a release is published, after
  the Edge builds, Release and Prune workflows, when an edge build asks for it (each one does,
  as soon as it has replaced its build), and every hour in case one of those was missed. A run
  that finds the same releases as the published index publishes nothing, so the file changes
  when the releases do, and once a day besides.
- **Signing.** The same key as the catalog and the same check (`feed::KEYS`). The job fails
  without the key: an unsigned index is never taken.
- **Reading it.** `rivet-install`'s `index` asks for it with the last answer's ETag and date, so
  an unchanged index is a 304. A new one is taken when its signature checks out, its format is
  one this program reads, and it wasn't made before the last one taken (an old index's
  signature stays good, and serving it again would hide every release since). From the published
  index, a download that isn't in rivetsoft/apps's releases is left out. The list is kept where
  it always was, `~/.cache/rivet-manager/releases.json`, with `releases-index.json` beside it
  for the ETag and when the index was made.
- **When it can't be used.** No answer, a 404, a signature that doesn't check out, a newer
  format, an older file, or one made more than 3 days ago: GitHub's list is read page by page,
  as before, and the index is asked for whole at the next check. Nothing is said about it; the
  check just costs what it used to. The 3 days are how the apps notice that the job has stopped:
  it makes the index again each day, so an older one is missing whatever came out since.
- **The gap after an edge build.** For the minute or so between an edge build replacing the last
  one and the index naming it, the index names a download that's gone.

A fork's releases (`RIVET_WELCOME_REPO`) and a stand-in GitHub (`RIVET_WELCOME_API`) have no
index, so they're read page by page. `RIVET_RELEASES_URL` reads an index from another address
(a test server), checked with `RIVET_CATALOG_KEY` as the catalog is; the rivet-tui end-to-end run
does.

## Versions: schema and min_client

- `schema` is the format. This program reads 1 up to `catalog::SCHEMA`. A field added that older
  programs can do without doesn't raise it (they pass over fields they don't know); a change they
  would get wrong does. A catalog in a newer schema is left alone: the last good one stays.
- `min_client`, for the whole catalog: `{ "manager": "0.13.0", "tui": "0.6.0" }`, the oldest
  Rivet Manager and rivet-tui that read it (`rivet-build catalog` writes `tui` as `rivetctl` too, the
  name a rivetctl from before the rename looks itself up under). An older one keeps its last good catalog (or the
  built-in copy), says **Update Rivet Manager to see the latest apps** (rivet-tui: **Update
  rivet-tui to see the latest apps**), and offers its own update, since each is an app in the
  catalog.
- `min_client`, for one app: an app that needs a newer installer (a new kind, install step or
  layout) is listed, marked **Needs Rivet Manager 0.13.0 or newer**, and isn't installed or updated
  by an older one. An app of a kind this program doesn't know is listed that way when its
  min_client names this program, and left out when it doesn't. Rivet Manager's and rivet-tui's
  own entries never name themselves there, which `rivet-build catalog` fails on: every copy old
  enough to need the update would refuse to install it. The catalog's own min_client is what
  makes an older one update first.
- Newer programs read older catalogs: every field but `id`, `title`, `bin`, `dist` and
  `tag_prefix` has a default.

## Where it shows

- `rivet-tui catalog` says where the catalog came from; `rivet-tui catalog refresh` fetches it now.
  Both take `--json`.
- `rivet-tui doctor` ends with a `Catalog:` line (fetched from where, when it was made, signed or
  not, how many apps, and the last check's error), and `--json` has it as `catalog`.
- `rivet-tui list` marks an app that needs a newer rivet-tui, and `--json` has it as `needs`.
- Rivet Manager shows "Update Rivet Manager to see the latest apps" with its update over the list,
  and "Needs Rivet Manager VERSION or newer" on such an app's card.
