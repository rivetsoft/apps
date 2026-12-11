#!/bin/sh
# Installs Rivet Greeter for everyone on this machine: the program in /usr/local/bin, where
# greetd's own user can run it, then `rivet-greeter --setup`, which makes the folder each
# person's wallpaper and look are left in and prints the lines for greetd's settings. In a
# release download it installs the program beside it; in the source code it builds it first.
#
#   ./install.sh               install (asks for your password to install)
#   ./install.sh --uninstall   take the program away again
set -e
cd "$(dirname "$0")"
TO=/usr/local/bin/rivet-greeter

# Root needs no sudo, and a minimal system may not have it.
as_root() {
    if [ "$(id -u)" = 0 ]; then "$@"; else sudo "$@"; fi
}

if [ "$1" = "--uninstall" ]; then
    if grep -qs '^[^#]*rivet-greeter' /etc/greetd/config.toml; then
        echo "install.sh: /etc/greetd/config.toml still starts rivet-greeter. Change its default_session's command to another greeter first, or nobody can sign in." >&2
        exit 1
    fi
    as_root rm -f "$TO"
    echo "Took $TO away. /var/lib/rivet-greeter, with the wallpapers left for the login screen, is still there; remove it with sudo rm -r /var/lib/rivet-greeter."
    exit
fi
[ -z "$1" ] || { sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'; exit 2; }

# Rivet Welcome before it became Rivet Manager (0.4 and older) runs an app's install.sh with no
# terminal, from its downloads folder. Rivet Greeter installs for everyone, so it stops there,
# saying how to install it instead.
case "$(pwd)" in
    */rivet-welcome/downloads/*)
        if [ ! -t 0 ]; then
            echo "Rivet Greeter installs for everyone: download it and run ./install.sh in a terminal." >&2
            exit 1
        fi
        ;;
esac

if [ -x ./rivet-greeter ] && [ ! -f Cargo.toml ]; then
    # The release download: the program is already here.
    from=./rivet-greeter
else
    command -v cargo >/dev/null || { echo "install.sh: cargo isn't installed (https://rustup.rs)" >&2; exit 1; }
    # Built as you, so the build's files stay yours; only the copying is done as root. In the
    # source code this is apps/rivet-greeter, and the workspace builds into target/ at the top.
    cargo build --release -p rivet-greeter
    from=../../target/release/rivet-greeter
fi
as_root install -D -m 755 "$from" "$TO"
as_root "$TO" --setup
