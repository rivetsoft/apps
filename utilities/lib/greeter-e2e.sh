#!/bin/sh
# Rivet Greeter end to end, as a person installs and uses it, on a computer where you have sudo
# (CI's runner): the program installed for everyone with its own install.sh, the folder --setup
# makes, your wallpaper left there with sync, the login screen drawn, and --uninstall, which
# refuses while greetd's settings still start it. Signing in through greetd is held to greetd's
# protocol by rivet-lockscreen's tests.
#
#   sh utilities/lib/greeter-e2e.sh BIN     BIN: a built rivet-greeter
#
# It changes /usr/local/bin/rivet-greeter, /var/lib/rivet-greeter and /etc/greetd/config.toml,
# and makes a greeter account when there's none, so run it only on a computer you can throw away.
set -eu
BIN=$(realpath "${1:?usage: greeter-e2e.sh BIN}")
cd "$(dirname "$0")/../.."
fail() { echo "greeter-e2e: $*" >&2; exit 1; }
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT

# The release download: the program beside its install.sh.
mkdir "$T/dl"
cp "$BIN" "$T/dl/rivet-greeter"
cp apps/rivet-greeter/install.sh "$T/dl/"
# greetd's package makes the account greetd runs the greeter as.
id greeter >/dev/null 2>&1 || sudo useradd --system --no-create-home --shell /usr/sbin/nologin greeter
[ -e /etc/greetd/config.toml ] && fail "/etc/greetd/config.toml is already there: run this on a computer you can throw away"

(cd "$T/dl" && ./install.sh) > "$T/setup.txt"
grep -q 'command = "cage -s -- rivet-greeter"' "$T/setup.txt" || fail "--setup didn't print greetd's lines: $(cat "$T/setup.txt")"
/usr/local/bin/rivet-greeter --version | grep -q "rivet-greeter $(sed -n 's/^version = "\(.*\)"/\1/p' apps/rivet-greeter/Cargo.toml | head -1)" || fail "the installed program has another version"
[ "$(stat -c '%a %U' /var/lib/rivet-greeter)" = "1777 root" ] || fail "/var/lib/rivet-greeter is $(stat -c '%a %U' /var/lib/rivet-greeter), not 1777 root"
[ "$(stat -c '%a %U' /var/lib/rivet-greeter/.chosen)" = "755 greeter" ] || fail "its .chosen is $(stat -c '%a %U' /var/lib/rivet-greeter/.chosen), not 755 greeter"

# Your wallpaper and look, left for the login screen.
/usr/local/bin/rivet-greeter sync --wallpaper docs/screenshots/rivet-greeter-wide.png --name "Sam Rivers" --clock "%-I:%M %p" >/dev/null
me=$(id -un)
for f in look name wallpaper.png; do
    [ "$(stat -c %U "/var/lib/rivet-greeter/$me/$f" 2>/dev/null)" = "$me" ] || fail "sync left no $f of yours"
done
[ "$(cat "/var/lib/rivet-greeter/$me/name")" = "Sam Rivers" ] || fail "sync left another name"
grep -q '^clock_format=%-I:%M %p$' "/var/lib/rivet-greeter/$me/look" || fail "sync left another clock"

# The login screen, drawn over that wallpaper.
RIVET_GREETER_WALL="/var/lib/rivet-greeter/$me/wallpaper.png" /usr/local/bin/rivet-greeter --screenshot "$T/greeter.png"
[ -s "$T/greeter.png" ] || fail "--screenshot drew nothing"

# --uninstall refuses while greetd would still start it, then takes it away.
sudo mkdir -p /etc/greetd
printf '[default_session]\ncommand = "cage -s -- rivet-greeter"\nuser = "greeter"\n' | sudo tee /etc/greetd/config.toml >/dev/null
if (cd "$T/dl" && ./install.sh --uninstall) 2>/dev/null; then fail "--uninstall took it away while greetd's settings start it"; fi
[ -x /usr/local/bin/rivet-greeter ] || fail "--uninstall refused but took it away"
sudo rm /etc/greetd/config.toml
(cd "$T/dl" && ./install.sh --uninstall) >/dev/null
[ ! -e /usr/local/bin/rivet-greeter ] || fail "--uninstall left /usr/local/bin/rivet-greeter"
echo "greeter-e2e: installed, set up, synced, drawn and uninstalled"
