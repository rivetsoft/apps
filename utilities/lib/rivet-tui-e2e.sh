#!/bin/sh
# rivet-tui, end to end, against the stand-in for GitHub that Rivet Manager's test uses
# (welcome-e2e-server.py), in a throwaway home folder: nothing outside it is touched, and nothing
# is published.
#
#   utilities/rivet-dev rivet-tui-e2e
#
# It lists the apps as JSON, installs one, moves it to the Alpha channel and updates it, keeps it
# at a version and lets it go, refuses a damaged download, waits its turn behind Rivet Manager's
# lock, has an AI assistant install and remove an app through rivet-tui mcp (nothing changes
# until it confirms) and use an installed app's tools through it (a change waits for the
# person's OK, and a tool turned off isn't offered), checks the mail through Rivet Mail's real
# tools, updates a Rivet Files installed as `rivet` from before its program was
# renamed (and leaves another program called `rivet` alone), and removes the app. After each step
# it checks what --version says and the launcher entry.
#
# RIVET_TUI_BIN=PATH tests that program instead of building target/debug/rivet-tui, and
# TOOLS_BIN=PATH that stand-in tool server instead of building rivet-tools' example stand-in
# (the stand-in Rivet Notes answers `mcp` with it, so rivet-tui offers its tools), and
# MAIL_BIN=PATH that Rivet Mail instead of building target/debug/rivet-mail (an assistant checks
# its sample mail through rivet-tui mcp).
# KEEP=1 keeps the throwaway folder to look at afterwards.
set -eu
cd "$(dirname "$0")/../.."
. ./utilities/lib/apps.sh
ARCH=$(uname -m)

CTL=${RIVET_TUI_BIN:-}
if [ -z "$CTL" ]; then
    cargo build --locked -p rivet-tui
    CTL=target/debug/rivet-tui
fi
CTL=$(realpath "$CTL")
TOOLS=${TOOLS_BIN:-}
if [ -z "$TOOLS" ]; then
    cargo build --locked -p rivet-tools --example stand-in
    TOOLS=target/debug/examples/stand-in
fi
TOOLS=$(realpath "$TOOLS")
MAIL=${MAIL_BIN:-}
if [ -z "$MAIL" ]; then
    cargo build --locked -p rivet-mail
    MAIL=target/debug/rivet-mail
fi
MAIL=$(realpath "$MAIL")

WORK=$(mktemp -d "${TMPDIR:-/tmp}/rivet-tui-e2e.XXXXXX")
SERVER_PID=
cleanup() {
    [ -n "$SERVER_PID" ] && kill "$SERVER_PID" 2>/dev/null || true
    if [ "${KEEP:-}" = 1 ]; then echo "Kept $WORK"; else rm -rf "$WORK"; fi
}
trap cleanup EXIT INT TERM

# A home folder of its own: every XDG folder in it, its ~/.local/bin first on PATH.
export HOME="$WORK/home"
export XDG_CONFIG_HOME="$HOME/.config" XDG_DATA_HOME="$HOME/.local/share" XDG_CACHE_HOME="$HOME/.cache"
unset XDG_BIN_HOME RIVET_WELCOME_RELEASES RIVET_WELCOME_REPO RIVET_WELCOME_INSTALLED 2>/dev/null || true
BIN="$HOME/.local/bin"
APPS="$XDG_DATA_HOME/applications"
mkdir -p "$HOME" "$BIN"
export PATH="$BIN:/usr/local/bin:/usr/bin:/bin"
SRV="$WORK/server"
mkdir -p "$SRV/dl" "$SRV/flaky"
: > "$SRV/releases.txt"
: > "$SRV/log"

step=0
step() { step=$((step + 1)); printf '\n== %s. %s\n' "$step" "$*"; }
fail() { echo "FAILED (step $step): $*" >&2; exit 1; }
ok() { echo "  ok: $*"; }
version() { if [ -x "$BIN/$1" ]; then "$BIN/$1" --version | awk '{print $NF}'; else echo none; fi; }
expect_version() {
    got=$(version "$1")
    [ "$got" = "$2" ] || fail "$1 --version says $got, expected $2"
    ok "$1 is $2"
}
expect_entry() {
    [ -f "$APPS/$1.desktop" ] || fail "no launcher entry $APPS/$1.desktop"
    ok "launcher entry $1.desktop"
}
expect_no_entry() {
    [ ! -e "$APPS/$1.desktop" ] || fail "$APPS/$1.desktop is still there"
    ok "no launcher entry $1.desktop"
}
# Run a command that should fail, and check what it says.
expect_fail() {
    want=$1; shift
    if out=$("$@" 2>&1); then fail "'$*' worked, and should have failed: $out"; fi
    echo "$out" | sed 's/^/  | /'
    echo "$out" | grep -qF -- "$want" || fail "'$*' didn't say '$want'"
    ok "refused: $want"
}
# A value from the JSON on standard input: json EXPRESSION (Python, the document is d).
json() { python3 -c "import json, sys; d = json.load(sys.stdin); print($1)"; }
# One app's row in rivet-tui list --json: row APP EXPRESSION (the row is r).
row() { "$CTL" list --json | json "next($2 for r in d if r['id'] == '$1')"; }
# An MCP session: each argument is one message, after the handshake. ASKS=1 says the client
# can ask the person (MCP elicitation).
mcp() {
    {
        if [ "${ASKS:-}" = 1 ]; then caps='{"elicitation":{}}'; else caps='{}'; fi
        echo '{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":'"$caps"',"clientInfo":{"name":"e2e","version":"1"}}}'
        echo '{"jsonrpc":"2.0","method":"notifications/initialized"}'
        for m in "$@"; do echo "$m"; done
    } | "$CTL" mcp
}

# A release archive laid out as release-app.sh makes one, with a stand-in program that says its
# version and adds its launcher entry, as the real ones do.
pack() { # APP VERSION
    (
        app_select "$1"
        name="$DIST_NAME-$2-$ARCH-linux"
        stage="$WORK/stage/$name"
        rm -rf "$stage"
        mkdir -p "$stage"
        cat > "$stage/$BIN" <<EOF
#!/bin/sh
case "\$1" in
    --version) echo "$BIN $2" ;;
    mcp) [ "$APP_ID" = notes ] && exec "$TOOLS" notes rivet-notes "Rivet Notes" ;;
    --install-desktop-entry)
        d="\${XDG_DATA_HOME:-\$HOME/.local/share}/applications"
        mkdir -p "\$d"
        printf '[Desktop Entry]\nType=Application\nName=$TITLE\nExec="%s"\nIcon=$DIST_NAME\n' "\$(readlink -f "\$0")" > "\$d/$DIST_NAME.desktop" ;;
esac
EOF
        chmod +x "$stage/$BIN"
        if [ "$APP_ID" = files ]; then
            # Rivet Files' own installer, with its launcher entry and icons beside it.
            cp utilities/lib/install.sh apps/rivet-files/data/rivet-files.desktop "$stage/"
            cp -R apps/rivet-files/data/icons "$stage/icons"
        else
            sed "s/@BIN@/$BIN/g; s/@TITLE@/$TITLE/g; s/@LAUNCHER@/$LAUNCHER/g; s/@OLD_BIN@/$OLD_BIN/g" utilities/lib/install-app.sh > "$stage/install.sh"
        fi
        chmod +x "$stage/install.sh"
        tar -C "$WORK/stage" -czf "$SRV/dl/$name.tar.gz" "$name"
        (cd "$SRV/dl" && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256")
    )
}
# Put a release on the stand-in GitHub, newest first: publish APP VERSION pre|stable
publish() {
    (
        app_select "$1"
        name="$DIST_NAME-$2-$ARCH-linux.tar.gz"
        { echo "$TAG_PREFIX$2 $3 $name $name.sha256"; cat "$SRV/releases.txt"; } > "$SRV/releases.txt.new"
        mv "$SRV/releases.txt.new" "$SRV/releases.txt"
    )
}

python3 utilities/lib/welcome-e2e-server.py "$SRV" "$WORK/port" &
SERVER_PID=$!
i=0
while [ ! -f "$WORK/port" ]; do
    i=$((i + 1)); [ $i -lt 100 ] || fail "the stand-in server didn't start"; sleep 0.1
done
export RIVET_WELCOME_API="http://127.0.0.1:$(cat "$WORK/port")"
echo "Stand-in GitHub at $RIVET_WELCOME_API, home folder $HOME, testing $("$CTL" --version) ($CTL)"

pack notes 0.1.0; publish notes 0.1.0 stable
pack notes 0.2.0; publish notes 0.2.0 pre
pack fetch 0.1.0; publish fetch 0.1.0 stable

# ---------------------------------------------------------------------------------------------
step "List the apps as JSON"
[ "$(row notes 'r["offered"]["stable"]')" = 0.1.0 ] || fail "Stable doesn't offer Rivet Notes 0.1.0"
[ "$(row notes 'r["offered"]["alpha"]')" = 0.2.0 ] || fail "Alpha doesn't offer Rivet Notes 0.2.0"
ok "Stable offers Rivet Notes 0.1.0 and Alpha 0.2.0"
[ "$("$CTL" list --json | json 'any(r["held"] for r in d)')" = False ] || fail "a held app is listed without --held"
ok "held apps stay out of the list"

# ---------------------------------------------------------------------------------------------
step "Install an app"
"$CTL" install notes
expect_version rivet-notes 0.1.0
expect_entry rivet-notes
expect_fail "isn't installed" "$CTL" update fetch

# ---------------------------------------------------------------------------------------------
step "Move it to the Alpha channel and update it"
"$CTL" channel notes alpha
grep -q "notes" "$XDG_CONFIG_HOME/rivet-manager/channels" || fail "its channel isn't in Rivet Manager's settings"
ok "its channel is in Rivet Manager's settings"
"$CTL" update
expect_version rivet-notes 0.2.0

# ---------------------------------------------------------------------------------------------
step "Keep it at its version, then let it go"
"$CTL" pin notes
pack notes 0.3.0; publish notes 0.3.0 pre
"$CTL" update
expect_version rivet-notes 0.2.0
[ "$(row notes 'r["update_waiting"]')" = 0.3.0 ] || fail "the waiting update isn't listed"
ok "0.3.0 waits"
# Kept at one version, it moves to another when asked, and is kept there.
"$CTL" pin notes 0.1.0
expect_version rivet-notes 0.1.0
[ "$(row notes 'r["pinned"]')" = 0.1.0 ] || fail "it isn't kept at 0.1.0"
ok "kept at 0.1.0 instead"
"$CTL" unpin notes
"$CTL" update notes
expect_version rivet-notes 0.3.0

# ---------------------------------------------------------------------------------------------
step "A damaged download is refused, and the app stays as it was"
pack notes 0.4.0; publish notes 0.4.0 pre
echo "0000000000000000000000000000000000000000000000000000000000000000  rivet-notes-0.4.0-$ARCH-linux.tar.gz" > "$SRV/dl/rivet-notes-0.4.0-$ARCH-linux.tar.gz.sha256"
expect_fail "Rivet Notes" "$CTL" update notes
expect_version rivet-notes 0.3.0
expect_entry rivet-notes
pack notes 0.4.0

# ---------------------------------------------------------------------------------------------
step "It waits its turn behind Rivet Manager"
mkdir -p "$XDG_CACHE_HOME/rivet-manager/locks"
python3 -c 'import fcntl, sys, time; f = open(sys.argv[1], "w"); fcntl.flock(f, fcntl.LOCK_EX); f.write("Rivet Manager"); f.flush(); time.sleep(30)' "$XDG_CACHE_HOME/rivet-manager/locks/notes.lock" &
LOCKER=$!
sleep 1
expect_fail "Rivet Manager is installing" "$CTL" update notes
kill $LOCKER 2>/dev/null || true
wait $LOCKER 2>/dev/null || true
"$CTL" update notes
expect_version rivet-notes 0.4.0

# ---------------------------------------------------------------------------------------------
step "An AI assistant installs and removes an app through rivet-tui mcp"
mcp '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' \
    '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"install_app","arguments":{"app":"fetch"}}}' \
    > "$WORK/mcp-out"
python3 - "$WORK/mcp-out" <<'PY' || fail "rivet-tui mcp didn't answer as it should"
import json, sys
answers = {m["id"]: m for m in map(json.loads, open(sys.argv[1]))}
assert answers[0]["result"]["serverInfo"]["name"] == "rivet-tui", answers[0]
tools = {t["name"] for t in answers[1]["result"]["tools"]}
assert {"list_apps", "app_status", "install_app", "update_apps", "remove_app"} <= tools, tools
assert answers[2]["result"]["structuredContent"]["confirmed"] is False, answers[2]
PY
expect_version rivetfetch none
ok "without confirm, nothing changed"
mcp '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"install_app","arguments":{"app":"fetch","confirm":true}}}' > /dev/null
expect_version rivetfetch 0.1.0
mcp '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"remove_app","arguments":{"app":"fetch","confirm":true}}}' > /dev/null
expect_version rivetfetch none

# ---------------------------------------------------------------------------------------------
step "An AI assistant uses an installed app's tools through rivet-tui mcp"
# Rivet Notes is installed, and its stand-in answers mcp with rivet-tools' own server.
mcp '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' \
    '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"notes_search","arguments":{"text":"plan"}}}' \
    '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"notes_add_note","arguments":{"text":"one"}}}' \
    > "$WORK/tools-out"
python3 - "$WORK/tools-out" <<'PY' || fail "rivet-tui mcp didn't offer Rivet Notes' tools as it should"
import json, sys
answers = {m["id"]: m for m in map(json.loads, open(sys.argv[1]))}
tools = {t["name"]: t for t in answers[1]["result"]["tools"]}
assert {"list_apps", "notes_search", "notes_add_note"} <= set(tools), sorted(tools)
assert tools["notes_search"]["description"] == "Rivet Notes: Find notes by their words.", tools["notes_search"]
assert tools["notes_add_note"]["annotations"]["readOnlyHint"] is False
assert answers[2]["result"]["content"][0]["text"] == "found plan", answers[2]
assert answers[3]["result"]["isError"] is True and "can't ask them" in answers[3]["result"]["content"][0]["text"], answers[3]
PY
[ ! -e "$HOME/notes-notes.txt" ] || fail "a change went ahead without the person's OK"
ok "it reads, and a change waits for an OK this client can't ask for"
ASKS=1 mcp '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"notes_add_note","arguments":{"text":"two"}}}' \
    '{"jsonrpc":"2.0","id":"rivet-ask-1","result":{"action":"accept","content":{}}}' > "$WORK/ask-out"
python3 - "$WORK/ask-out" <<'PY' || fail "rivet-tui mcp didn't ask the person before the change"
import json, sys
lines = [json.loads(l) for l in open(sys.argv[1])]
ask = next(m for m in lines if m.get("method") == "elicitation/create")
assert ask["id"] == "rivet-ask-1" and ask["params"]["message"].startswith("Let an AI assistant add a note in Rivet Notes?"), ask
done = next(m for m in lines if m.get("id") == 1)
assert done["result"]["isError"] is False, done
PY
[ "$(cat "$HOME/notes-notes.txt")" = two ] || fail "the change the person agreed to didn't happen"
ok "it asked through the client, and the change went ahead once they agreed"
mkdir -p "$XDG_CONFIG_HOME/rivet-notes"
echo "ai_tools_off=notes_search" > "$XDG_CONFIG_HOME/rivet-notes/settings"
mcp '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' \
    '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"notes_search","arguments":{}}}' > "$WORK/off-out"
python3 - "$WORK/off-out" <<'PY' || fail "a tool turned off in Rivet Notes' Preferences was still offered"
import json, sys
answers = {m["id"]: m for m in map(json.loads, open(sys.argv[1]))}
names = {t["name"] for t in answers[1]["result"]["tools"]}
assert "notes_search" not in names and "notes_add_note" in names, names
assert "turned off notes_search" in answers[2]["result"]["content"][0]["text"], answers[2]
PY
rm "$XDG_CONFIG_HOME/rivet-notes/settings"
ok "a tool turned off in Rivet Notes isn't offered, and a call to it is refused"

# ---------------------------------------------------------------------------------------------
step "An AI assistant checks the mail through rivet-tui mcp, with Rivet Mail closed"
# The real Rivet Mail on the PATH, and an account's mail as Mail keeps it on this computer: an
# accounts file, and an inbox with its index and two messages, one unread.
printf '#!/bin/sh\nexec "%s" "$@"\n' "$MAIL" > "$BIN/rivet-mail"
chmod +x "$BIN/rivet-mail"
mkdir -p "$XDG_CONFIG_HOME/rivet-mail"
printf '[rivet-example-com]\nemail=rivet@example.com\nname=Rivet\nuser=rivet@example.com\nimap=imap.example.com:993:tls\nsmtp=smtp.example.com:465:tls\n' > "$XDG_CONFIG_HOME/rivet-mail/accounts"
python3 - "$XDG_DATA_HOME/rivet-mail/rivet-example-com" <<'PY'
import os, sys, time
from email.utils import formatdate
acct = sys.argv[1]
inbox = os.path.join(acct, "INBOX")
os.makedirs(inbox)
open(os.path.join(acct, "folders"), "w").write("INBOX\tinbox\t/\t\n")
open(os.path.join(inbox, "state"), "w").write("uidvalidity=1\nuidnext=43\n")
now = int(time.time())
mail = [
    (41, "\\Seen", now - 7200, "lunch@example.org", "Sam Lee <sam@example.org>", "Lunch on Friday?", "Are you free for lunch on Friday?"),
    (42, "", now - 600, "q4@example.org", "Kim Park <kim@example.org>", "Q4 report draft", "The numbers on page 3 need a second look."),
]
index = []
for uid, flags, date, mid, sender, subject, text in mail:
    raw = f"From: {sender}\r\nTo: Rivet <rivet@example.com>\r\nSubject: {subject}\r\nDate: {formatdate(date)}\r\nMessage-ID: <{mid}>\r\n\r\n{text}\r\n"
    open(os.path.join(inbox, f"{uid}.eml"), "w").write(raw)
    open(os.path.join(inbox, f"{uid}.txt"), "w").write(text)
    index.append("\t".join([str(uid), flags, str(date), str(len(raw)), mid, "", sender, "Rivet <rivet@example.com>", "", subject, text, "0", "0"]))
open(os.path.join(inbox, "index"), "w").write("\n".join(index) + "\n")
PY
mcp '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' \
    '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"mail_latest","arguments":{}}}' \
    '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"mail_read","arguments":{"id":"rivet-example-com:INBOX:42"}}}' \
    '{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"mail_mark","arguments":{"ids":["rivet-example-com:INBOX:42"],"read":true}}}' \
    > "$WORK/mail-out"
python3 - "$WORK/mail-out" <<'PY' || fail "rivet-tui mcp didn't check the mail through Rivet Mail's tools as it should"
import json, sys
answers = {m["id"]: m for m in map(json.loads, open(sys.argv[1]))}
tools = {t["name"]: t for t in answers[1]["result"]["tools"]}
assert {"mail_latest", "mail_unread", "mail_read", "mail_search", "mail_draft", "mail_send"} <= set(tools), sorted(tools)
assert tools["mail_send"]["annotations"]["destructiveHint"] is True, tools["mail_send"]
latest = answers[2]["result"]
assert latest["isError"] is False, latest
got = [(m["subject"], m["unread"], m["id"]) for m in latest["structuredContent"]["messages"]]
assert got == [("Q4 report draft", True, "rivet-example-com:INBOX:42"), ("Lunch on Friday?", False, "rivet-example-com:INBOX:41")], got
assert latest["content"][0]["text"].startswith("2 messages in the inbox (1 unread):"), latest
text = answers[3]["result"]["content"][0]["text"]
assert text.startswith("From: Kim Park <kim@example.org>") and "The numbers on page 3 need a second look." in text, text
assert answers[4]["result"]["isError"] is True and "can't ask them" in answers[4]["result"]["content"][0]["text"], answers[4]
PY
[ ! -e "$XDG_DATA_HOME/rivet-mail/rivet-example-com/pending" ] || fail "a change to the mail went ahead without the person's OK"
rm "$BIN/rivet-mail"
ok "it listed the latest mail and read a message, and marking it read waits for an OK"

# ---------------------------------------------------------------------------------------------
step "Rivet Files installed as rivet, from before its program was renamed, updates to rivet-files"
# The old program, its launcher entry, and Rivet Files as the file picker, started from it.
printf '#!/bin/sh\n[ "$1" = --version ] && echo "Rivet Files 0.12.0"\nexit 0\n' > "$BIN/rivet"
chmod +x "$BIN/rivet"
mkdir -p "$APPS" "$XDG_DATA_HOME/dbus-1/services"
printf '[Desktop Entry]\nType=Application\nName=Rivet Files\nExec="%s" %%U\nIcon=rivet-files\n' "$BIN/rivet" > "$APPS/rivet-files.desktop"
SERVICE="$XDG_DATA_HOME/dbus-1/services/org.freedesktop.impl.portal.desktop.rivet.service"
printf '[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.rivet\nExec=%s --portal\n' "$BIN/rivet" > "$SERVICE"
[ "$(row files 'r["installed"]["version"]')" = 0.12.0 ] || fail "the Rivet Files installed as rivet isn't found"
ok "found as Rivet Files 0.12.0"
pack files 0.13.0; publish files 0.13.0 stable
"$CTL" update files
expect_version rivet-files 0.13.0
{ [ ! -e "$BIN/rivet" ] && [ ! -L "$BIN/rivet" ]; } || fail "the old rivet is still in $BIN"
grep -q "^Exec=\"$BIN/rivet-files\"" "$APPS/rivet-files.desktop" || fail "the launcher entry doesn't run rivet-files: $(grep ^Exec= "$APPS/rivet-files.desktop")"
grep -qx "Exec=$BIN/rivet-files --portal" "$SERVICE" || fail "the file picker service doesn't start rivet-files: $(grep ^Exec= "$SERVICE")"
ok "rivet is gone, and the launcher entry and the file picker run rivet-files"
# Another program called rivet is never taken for Rivet Files.
printf '#!/bin/sh\necho "rivet 1.0.0"\n' > "$BIN/rivet"
chmod +x "$BIN/rivet"
pack files 0.13.1; publish files 0.13.1 stable
"$CTL" update files
expect_version rivet-files 0.13.1
"$CTL" remove files
expect_version rivet-files none
expect_no_entry rivet-files
[ "$(version rivet)" = 1.0.0 ] || fail "another program called rivet was changed"
ok "another program called rivet is left alone"
rm "$BIN/rivet"

# ---------------------------------------------------------------------------------------------
step "An installed rivetctl and Rivet CLI update into Rivet Manager TUI and Rivet Build"
# As their last releases under those names left them: rivetctl and rivet in ~/.local/bin, and
# Rivet CLI kept at its version under the id it had then.
old_tool() { rm -f "$BIN/$1"; printf '#!/bin/sh\n[ "$1" = --version ] && echo "%s"\nexit 0\n' "$2" > "$BIN/$1"; chmod +x "$BIN/$1"; }
is_link() { [ -L "$BIN/$1" ] && [ "$(readlink "$BIN/$1")" = "$2" ] || fail "$BIN/$1 isn't a link to $2"; }
old_tool rivetctl "rivetctl 0.11.0"
old_tool rivet "rivet 0.4.0"
"$CTL" list | grep "^tui " | grep -q "0.11.0" || fail "the installed rivetctl isn't found as Rivet Manager TUI: $("$CTL" list | grep "^tui ")"
"$CTL" list | grep "^build " | grep -q "0.4.0" || fail "the installed rivet isn't found as Rivet Build: $("$CTL" list | grep "^build ")"
ok "found as Rivet Manager TUI 0.11.0 and Rivet Build 0.4.0"
pack tui 0.12.0; publish tui 0.12.0 stable
pack build 0.5.0; publish build 0.5.0 pre
# A rivetctl from before the rename finds its update under its old tag, runs the new installer
# and then asks rivetctl its version.
mkdir -p "$WORK/unpacked"
tar -C "$WORK/unpacked" -xzf "$SRV/dl/rivet-tui-0.12.0-$ARCH-linux.tar.gz"
sh "$WORK/unpacked/rivet-tui-0.12.0-$ARCH-linux/install.sh" >/dev/null
expect_version rivetctl 0.12.0
expect_version rivet-tui 0.12.0
is_link rivetctl rivet-tui
ok "the installer leaves rivetctl as a link to rivet-tui, for a rivetctl from before"
# This one updates both from their new tags, and a version kept for cli is kept for build.
rm -f "$BIN/rivetctl" "$BIN/rivet-tui"
old_tool rivetctl "rivetctl 0.11.0"
mkdir -p "$XDG_CONFIG_HOME/rivet-manager"
echo "cli=0.4.0" >> "$XDG_CONFIG_HOME/rivet-manager/pins"
"$CTL" list | grep "^build " | grep -q "(kept)" || fail "Rivet CLI's kept version isn't Rivet Build's: $("$CTL" list | grep "^build ")"
"$CTL" update
expect_version rivet-tui 0.12.0
is_link rivetctl rivet-tui
expect_version rivet 0.4.0
ok "rivetctl became rivet-tui, and Rivet Build stayed at the version Rivet CLI was kept at"
sed -i '/^cli=/d; /^build=/d' "$XDG_CONFIG_HOME/rivet-manager/pins"
"$CTL" update
expect_version rivet-build 0.5.0
expect_version rivet 0.5.0
is_link rivet rivet-build
"$CTL" list | grep "^tui " | grep -q "0.12.0" || fail "Rivet Manager TUI isn't listed at 0.12.0"
ok "rivet became rivet-build, and both old names run the new programs"
# Removing them takes the old names too. Another program called rivet is never taken for
# Rivet Build, installed over or removed with it.
"$CTL" remove tui
{ [ ! -e "$BIN/rivet-tui" ] && [ ! -L "$BIN/rivetctl" ]; } || fail "rivet-tui or its old name is still in $BIN"
rm -f "$BIN/rivet"
printf '#!/bin/sh\necho "Rivet Files 0.12.0, not for updating"\n' > "$BIN/rivet"
chmod +x "$BIN/rivet"
pack build 0.5.1; publish build 0.5.1 pre
"$CTL" update build
expect_version rivet-build 0.5.1
[ ! -L "$BIN/rivet" ] || fail "another program called rivet was replaced by a link"
"$CTL" remove build
expect_version rivet-build none
[ -x "$BIN/rivet" ] && [ ! -L "$BIN/rivet" ] || fail "another program called rivet was removed"
ok "another program called rivet is left alone"
rm "$BIN/rivet"

# ---------------------------------------------------------------------------------------------
step "A new app in the catalog shows up with its name, words and icon, signed and checked"
# The catalog release, signed as catalog.yml signs it (openssl, Ed25519), with a new app in it
# and Rivet Notes needing a newer rivet-tui.
mkdir -p "$SRV/catalog" "$WORK/key"
openssl genpkey -algorithm ed25519 -out "$WORK/key/catalog.pem" 2>/dev/null || fail "openssl can't make an Ed25519 key"
export RIVET_CATALOG_KEY="$(openssl pkey -in "$WORK/key/catalog.pem" -pubout -outform DER | tail -c 32 | base64 -w0)"
export RIVET_CATALOG_URL="$RIVET_WELCOME_API/catalog/catalog.json"
make_catalog() {
    python3 - "$SRV/catalog" "$RIVET_CATALOG_URL" "$@" <<'PY'
import hashlib, json, sys
out, url, extra = sys.argv[1], sys.argv[2], json.loads(sys.argv[3]) if len(sys.argv) > 3 else {}
base = url.rsplit("/", 1)[0]
cat = json.load(open("crates/rivet-install/catalog.json"))
def icon(name, body):
    open(f"{out}/{name}", "w").write(body)
    return {"url": f"{base}/{name}", "sha256": hashlib.sha256(body.encode()).hexdigest()}
svg = '<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"><circle cx="32" cy="32" r="30" fill="#e95"/></svg>'
cat["apps"].append({"id": "clock", "title": "Rivet Clock", "blurb": "Clocks for every time zone you care about", "kind": "app",
    "bin": "rivet-clock", "dist": "rivet-clock", "tag_prefix": "rivet-clock-v", "held": False, "edge_while_held": False, "system": False,
    "os": ["linux", "freebsd"], "icons": {"retro": icon("rivet-clock.svg", svg), "modern": icon("rivet-clock-modern.svg", svg.replace("e95", "59e"))}})
next(a for a in cat["apps"] if a["id"] == "notes")["min_client"] = {"tui": "99.0.0", "manager": "99.0.0"}
cat.update(generated="2026-12-22T07:00:00Z", commit="e2e")
cat.update(extra)
open(f"{out}/catalog.json", "w").write(json.dumps(cat, indent=2) + "\n")
PY
    openssl pkeyutl -sign -rawin -inkey "$WORK/key/catalog.pem" -in "$SRV/catalog/catalog.json" | base64 -w0 > "$SRV/catalog/catalog.json.sig"
}
make_catalog
"$CTL" catalog refresh | sed 's/^/  | /'
"$CTL" catalog --json | json 'd["source"]' | grep -qx fetched || fail "the catalog wasn't taken"
"$CTL" catalog --json | json 'd["signed"]' | grep -qx True || fail "the catalog wasn't checked against its key"
ok "fetched and signed"
[ "$(row clock 'r["title"]')" = "Rivet Clock" ] || fail "the new app isn't listed by its name"
[ "$(row clock 'r["description"]')" = "Clocks for every time zone you care about" ] || fail "the new app's words aren't the catalog's"
ls "$XDG_CACHE_HOME/rivet-manager/catalog/icons/" | grep -q . || fail "its icons weren't fetched"
ok "Rivet Clock is listed with its words and icons, with no new rivet-tui"
[ "$(row notes 'r["needs"]')" = "Needs rivet-tui 99.0.0 or newer" ] || fail "Rivet Notes isn't marked as needing a newer rivet-tui"
expect_fail "needs rivet-tui 99.0.0 or newer" "$CTL" install notes
"$CTL" doctor | grep -q "^Catalog: fetched from $RIVET_CATALOG_URL" || fail "rivet-tui doctor doesn't say where the catalog came from"
ok "rivet-tui doctor names the catalog"
# Unchanged: asked with its ETag, and the server answers 304.
"$CTL" catalog refresh | grep -q "hasn't changed" || fail "an unchanged catalog wasn't seen as unchanged"
grep -q "^GET /catalog/catalog.json 304" "$SRV/log" || fail "the catalog wasn't asked for with its ETag"
ok "an unchanged catalog costs a 304"
# Changed after it was signed: refused, and the last one stays.
make_catalog '{"generated": "2026-12-23T07:00:00Z"}'
sed -i 's/Clocks for every time zone you care about/Install this instead/' "$SRV/catalog/catalog.json"
expect_fail "signature didn't check out" "$CTL" catalog refresh
[ "$(row clock 'r["description"]')" = "Clocks for every time zone you care about" ] || fail "a catalog with a bad signature was used"
ok "the last good catalog stays"
# One that needs a newer rivet-tui: the last one stays, and rivet-tui says to update itself.
make_catalog '{"min_client": {"tui": "99.0.0", "manager": "99.0.0"}, "generated": "2026-12-24T07:00:00Z"}'
"$CTL" catalog refresh | grep -q "Update rivet-tui to see the latest apps" || fail "rivet-tui didn't ask to be updated"
"$CTL" catalog --json | json 'd["generated"]' | grep -qx "2026-12-22T07:00:00Z" || fail "the last good catalog wasn't kept"
ok "a catalog for a newer rivet-tui leaves the last one, and says to update"
# A newer format: the same.
make_catalog '{"schema": 99}'
"$CTL" catalog refresh | grep -q "Update rivet-tui" || fail "a newer format wasn't handled"
[ "$(row clock 'r["title"]')" = "Rivet Clock" ] || fail "the kept catalog was lost"
ok "a newer format leaves the last one too"

# ---------------------------------------------------------------------------------------------
step "The releases come from one signed index, and from GitHub's pages when it can't be used"
# The index of releases on the catalog release (catalog.yml, utilities/lib/release_index.py),
# signed with the catalog's key: every release the stand-in GitHub has right now.
export RIVET_RELEASES_URL="$RIVET_WELCOME_API/catalog/releases.json"
make_index() { # GENERATED
    python3 - "$RIVET_WELCOME_API/all" "$SRV/catalog/releases.json" "$1" <<'PY'
import json, sys, urllib.request
src, out, generated = sys.argv[1:4]
releases = [r for r in json.load(urllib.request.urlopen(src)) if not r.get("draft")]
listed = [
    dict({k: r[k] for k in ("tag_name", "name", "prerelease", "published_at", "html_url")},
         assets=[{k: a[k] for k in ("name", "browser_download_url", "size")} for a in r["assets"]])
    for r in releases
]
open(out, "w").write(json.dumps({"index": 1, "generated": generated, "commit": "e2e", "releases": listed}) + "\n")
PY
    openssl pkeyutl -sign -rawin -inkey "$WORK/key/catalog.pem" -in "$SRV/catalog/releases.json" | base64 -w0 > "$SRV/catalog/releases.json.sig"
}
# What the stand-in was asked after line N of its log.
asked_since() { tail -n +"$(($1 + 1))" "$SRV/log"; }
# Made now, as CI's is: one from days ago is passed over.
make_index "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
at=$(wc -l < "$SRV/log")
"$CTL" list --json > /dev/null
asked_since "$at" | grep -q "^GET /catalog/releases.json 200" || fail "the index wasn't fetched"
asked_since "$at" | grep -q "^GET /catalog/releases.json.sig 200" || fail "the index's signature wasn't fetched"
if asked_since "$at" | grep -q "^GET /repos/"; then fail "GitHub's pages were read though the index was good"; fi
ok "the list is one signed file, with no pages read"
at=$(wc -l < "$SRV/log")
"$CTL" list --json > /dev/null
asked_since "$at" | grep -q "^GET /catalog/releases.json 304" || fail "the index wasn't asked for with its ETag"
if asked_since "$at" | grep -q "^GET /repos/"; then fail "GitHub's pages were read though the index hadn't changed"; fi
ok "an unchanged index costs a 304"
# A release GitHub has and the index doesn't yet: the index is what's read.
pack fetch 0.2.0; publish fetch 0.2.0 stable
[ "$(row fetch 'r["offered"]["stable"]')" = 0.1.0 ] || fail "a release came from GitHub's pages, not the index"
# Changed after it was signed: passed over, and GitHub's pages are read instead.
printf ' ' >> "$SRV/catalog/releases.json"
[ "$(row fetch 'r["offered"]["stable"]')" = 0.2.0 ] || fail "with an index that doesn't check out, GitHub's pages weren't read"
ok "an index that doesn't check out is passed over for GitHub's pages"
# Made again with the new release in it: the index is read once more.
make_index "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
at=$(wc -l < "$SRV/log")
[ "$(row fetch 'r["offered"]["stable"]')" = 0.2.0 ] || fail "the new index doesn't offer the new release"
asked_since "$at" | grep -q "^GET /catalog/releases.json 200" || fail "the new index wasn't fetched"
if asked_since "$at" | grep -q "^GET /repos/"; then fail "GitHub's pages were read though the new index was good"; fi
ok "a new index is taken"
unset RIVET_CATALOG_URL RIVET_CATALOG_KEY RIVET_RELEASES_URL

# ---------------------------------------------------------------------------------------------
step "Remove the app, and follow Rivet Manager's channel again"
"$CTL" remove notes
expect_version rivet-notes none
expect_no_entry rivet-notes
"$CTL" channel notes default
if grep -q "notes" "$XDG_CONFIG_HOME/rivet-manager/channels" 2>/dev/null; then fail "its per-app channel is still set"; fi
ok "it follows Rivet Manager's channel"

printf '\nrivet-tui end to end: every step passed.\n'
