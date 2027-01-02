# Signed downloads

An archive Rivet Manager or rivet-tui installs is checked against a `.sha256` file from the same
release. That catches a damaged download. It doesn't catch a changed one: whoever can write a
release can change the archive and its sum together. So each sum is also signed, in a job apart
from the build, and rivet-install holds a download to that signature. The catalog is signed too
(docs/catalog.md), but it only describes apps and vouches for no download.

It's built and switched off: rivet-install carries no key yet (`signed::KEYS` is empty), so
downloads are held to their sums alone, as before. [Turning it on](#turning-it-on) is done once, by hand.

## What is true once it's on

1. An archive is installed only when a signature made with a key this program carries covers its
   SHA-256. A release made or changed with a stolen `contents: write` token, outside the release
   workflows, has no such signature and is refused.
2. Programs already out keep working, and a new program still installs releases made before
   signing began.
3. The signing key is never in a job that builds code or runs a pull request's.

## How it works

**Signing** is `.github/workflows/sign-sums.yml`, called by Release and by Edge builds after
their builds. Each build job hands over its `.sha256` files as a small artifact, in a folder
named for the release they belong to. The signing job checks out nothing and runs nothing from the
repository; it holds `RIVET_RELEASE_SIGNING_KEY`, checks that each file is one line of a hash and
a file name, and writes `NAME.sha256.sig` beside it in the release: an Ed25519 signature of the
sum file's bytes in base64, the same form as `catalog.json.sig`. The AppImage's sum is signed
too, for checking by hand. A pull request and a run by hand rehearse it with a key made for the
run, and upload nothing.

Why not put the sums in the signed catalog instead: the catalog workflow runs whenever a release
is published, so it would vouch for a release someone made with a stolen token.

**Checking** is `rivet_install::signed`. After the archive matches its sum, the sum is held to
its signature:

- A signature that's there and doesn't check out is refused, whatever the version.
- The sum file names its archive (`HASH  rivet-notes-0.5.0-x86_64-linux.tar.gz`), and that name
  has to be the archive downloaded, so a good signature can't be moved to another download.
- No signature: refused when the app's catalog entry has `signed_from` and this version is that
  one or later, and for every edge build once it has one. Older releases install on their sum.
- An app no catalog names (found in the releases alone) has to be signed from its first release.

`signed_from` comes from `signed-from` in the app's `[package.metadata.rivet.release]`, through
`rivet-build catalog`, into the signed catalog and the built-in copy. A fetched catalog can begin
signing for an app or bring it forward; it can't take it back or put it off (`catalog::vet` keeps
the earlier of the fetched and built-in versions), and the catalog's own replay check covers the
rest.

A renamed app's download under its old name (Rivet Welcome's) isn't signed: only the program from
before the rename reads it, and that one checks no signature.

## Turning it on

Nothing here is done by a workflow or an agent. The private key is made on a computer you trust
and goes into the repository's secrets by hand.

1. Make the key, and print its public half:

   ```sh
   umask 077
   openssl genpkey -algorithm ed25519 -out rivet-release-key.pem
   openssl pkey -in rivet-release-key.pem -pubout -outform DER | tail -c 32 | base64 -w0; echo
   ```

2. Add the whole PEM file as the Actions secret **`RIVET_RELEASE_SIGNING_KEY`** (Settings →
   Secrets and variables → Actions, or `gh secret set RIVET_RELEASE_SIGNING_KEY < rivet-release-key.pem`).
   Keep the file somewhere safe and offline, apart from the catalog's key, then delete this copy.
   From now on every release and edge build is signed; nothing checks the signatures yet, and
   the signing job's notice prints the public key each run.
3. Put the public key (the base64 line) in `signed::KEYS` in
   `crates/rivet-install/src/signed.rs`, and release Rivet Manager and rivet-tui. Those versions
   check a signature wherever there is one. From this commit on, the signing job fails when the
   secret is missing or is another key, rather than letting a release go out unsigned.
4. App by app, with its next release: set `signed-from = "X.Y.Z"` (that release's version) in its
   `[package.metadata.rivet.release]`, run `rivet-build catalog`, and release. Check the draft has a
   `.sha256.sig` beside each `.sha256` before `rivet-build release live`. From then on that app's
   downloads are refused without a good signature.
5. Say so on the site's install page, with how to check a download by hand:

   ```sh
   base64 -d NAME.tar.gz.sha256.sig > sig
   openssl pkeyutl -verify -rawin -pubin -inkey rivet-release.pub -in NAME.tar.gz.sha256 -sigfile sig
   sha256sum -c NAME.tar.gz.sha256
   ```

To change keys: add the new public key beside the old in `signed::KEYS`, release Rivet Manager
and rivet-tui, then change the secret, and drop the old key a few releases later.

## What it doesn't cover

- **A release from before `signed_from`** still installs on its sum, so someone who keeps an app
  at an old version (`pin`) gets no more than they did. Releases already out can be signed after
  the fact by running the signing job on their sums, which only vouches for what's there that
  day; worth doing once for each app's newest release, after comparing with the run's artifacts.
- **The minutes between an edge build going up and its signature.** An edge build is published by
  its build job and signed by the next. In between, an app with `signed_from` says the build
  isn't signed and to try again in a few minutes.
- **Building from source** (`rivet-tui build`, and FreeBSD apps with no download) takes the code
  from the repository, not a release, so nothing here applies to it.
- **Who can start the workflows.** The signature says "the release workflow built this from a tag
  on main", so it's as good as the rules on who can push tags and change workflows.
