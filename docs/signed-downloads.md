# Signed downloads (a design, not built yet)

Today an archive Rivet Manager or rivetctl installs is checked against a `.sha256` file from the
same release. That catches a damaged download. It doesn't catch a changed one: whoever can write
a release can change the archive and its sum together. The catalog is signed (docs/catalog.md),
but it only describes apps and vouches for no download. This note says how downloads get a
signature rivet-install can hold them to, and why it isn't a one-evening change.

## What has to be true

1. An archive is installed only when a signature made with a key this program carries covers its
   SHA-256. A release made or changed with a stolen `contents: write` token, outside the release
   workflow, has no such signature and is refused.
2. Programs already out keep working, and a new program still installs releases made before
   signing began.
3. The signing key is never in a job that builds code or runs a pull request's.

## Two ways, and which

**Sums in the signed catalog.** The catalog workflow already runs on every published release, so
it could read each release's `.sha256` files and put them in `catalog.json`, which is signed.
It needs no new key and no change to how a release is made. But the catalog workflow would vouch
for whatever is in a release when it runs, and anyone who can write a release can publish one,
which starts that workflow. It protects a release from being changed later (the generator can
refuse to change a sum it has given before), and nothing more. It doesn't meet 1.

**Sums signed where they're built (chosen).** The job that builds the archive from a tag on main
hands its `.sha256` files to a second, small job as an artifact. That job checks out nothing,
runs no code from the repository, holds the key, and writes `NAME.tar.gz.sha256.sig`: an Ed25519
signature of the sum file's bytes, base64, the same form as `catalog.json.sig`. The draft release
gets the signature beside the sum. Edge builds and the FreeBSD download get the same job. Only a
release that went through the workflow has signatures, which is 1, and the key sits apart from
the build, which is 3.

The sum file names its archive (`HASH  rivet-notes-0.4.2-x86_64-linux.tar.gz`), and rivet-install
checks that the name in it is the archive it downloaded, so a signature can't be moved to another
archive or another version's.

## The key

A key of its own, `RIVET_RELEASE_SIGNING_KEY`, not the catalog's: the catalog job and the release
jobs then can't sign for each other, and either key can be changed alone. Its public half goes in
`rivet-install` beside `feed::KEYS`, with the same way of changing it (add the new one, release,
sign with the new one, drop the old one later).

## The transition

- **Old programs** never look for `.sig`, so nothing changes for them.
- **New programs, old releases.** A release from before signing has no `.sig`. The signed catalog
  says when signing began, per app: `"signed_from": "0.5.0"` on an app's entry. An archive of that
  version or later without a good signature is refused; an older one installs as it does today,
  with a line in the log saying it was checked against its sum only. An edge build is always held
  to it once its app has `signed_from`. With the built-in catalog (first run, offline) the built-in
  `signed_from` applies, so it can't be skipped by keeping the catalog away.
- `signed_from` only ever goes up for an app (`vet` keeps the higher of the fetched and built-in
  values), so a catalog can't turn the check off again. The catalog's own replay check covers the
  rest.
- **Backfill.** Releases already out can be signed by a workflow run that reads their sums and
  signs them, which is the weaker promise above (it vouches for what's there that day). Worth
  doing once, by hand, for each app's newest release, after comparing the sums with the run
  artifacts kept from their builds.

## Steps, in order

1. `rivet-install`: verify `.sha256.sig` when present; refuse a bad one always; require one from
   `signed_from`. Tests against a stand-in release with good, missing, moved and foreign
   signatures. Ships first and changes nothing until 3.
2. `release.yml`, `edge.yml`: the signing job, rehearsed on a pull request with a throwaway key
   (as arch.yml does), and on one real pre-release.
3. `rivet catalog`: `signed_from` from each app's metadata, set app by app as their first signed
   release goes out.
4. `docs/catalog.md`, `docs/releasing.md`, and the site's install page, which tells people how to
   check a download by hand.

## Why not now

Step 2 changes how every release and every nightly build is made, and a mistake there either
blocks releases or, worse, signs something it shouldn't. It needs a rehearsal with a real tag and
the new secret in place, which a pull request can't do. Until then: the release workflow only
writes with a token scoped to the jobs that publish, release tags have to be on main, and the
sum still catches a damaged download.
