# Run by atspi-e2e.sh inside its private D-Bus session: the AT-SPI bus, a headless Softcore,
# and each app in turn, read by atspi-read.py.
set -e
"$LAUNCHER" --launch-immediately >"$T/bus.log" 2>&1 &
BUS=$!
i=0
until gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus --method org.a11y.Bus.GetAddress >/dev/null 2>&1; do
    i=$((i + 1)); [ $i -lt 100 ] || { echo "atspi-e2e: the AT-SPI bus didn't start" >&2; cat "$T/bus.log" >&2; exit 1; }
    sleep 0.1
done
# The launcher's bus may be dbus-broker, which starts the registry through systemd, and there
# is none in this session: start it on the bus ourselves.
A11Y=$(gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus --method org.a11y.Bus.GetAddress | sed "s/^('\(.*\)',)$/\1/")
REGISTRYD="$(dirname "$LAUNCHER")/at-spi2-registryd"
AT_SPI_BUS_ADDRESS="$A11Y" "$REGISTRYD" >"$T/registry.log" 2>&1 &
REG=$!
sleep 0.5
# What Orca does when it starts: tell every app a screen reader is listening.
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>' >/dev/null
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus --method org.freedesktop.DBus.Properties.Set org.a11y.Status ScreenReaderEnabled '<true>' >/dev/null 2>&1 || true
SOFTCORE_CONFIG="$T/softcore" SOFTCORE_SESSION="$T/session" "$BIN/softcore" --headless --size 1280x800 >"$T/softcore.out" 2>"$T/softcore.log" &
SC=$!
i=0
until grep -q '^WAYLAND_DISPLAY=' "$T/softcore.out" 2>/dev/null; do
    i=$((i + 1)); [ $i -lt 300 ] || { echo "atspi-e2e: Softcore didn't start" >&2; tail -20 "$T/softcore.log" >&2; exit 1; }
    sleep 0.1
done
export WAYLAND_DISPLAY="$(sed -n 's/^WAYLAND_DISPLAY=//p' "$T/softcore.out" | head -1)"
if [ -n "$ORCA" ]; then
    # Orca itself, with its words written to its debug log instead of spoken.
    $ORCA --debug-file="$T/orca.log" >"$T/orca.out" 2>&1 &
    ORCA_PID=$!
    export ORCA_LOG="$T/orca.log"
    sleep 4
fi
failed=
for app in $APPS; do
    "$BIN/$app" >"$T/$app.log" 2>&1 &
    pid=$!
    python3 -I "$REPO/utilities/lib/atspi-read.py" "$app" $pid || { failed="$failed $app"; tail -20 "$T/$app.log" >&2; }
    kill $pid 2>/dev/null || true
    wait $pid 2>/dev/null || true
done
kill ${ORCA_PID:-} $SC $REG $BUS 2>/dev/null || true
wait 2>/dev/null || true
[ -z "$failed" ] || { echo "atspi-e2e: failed:$failed" >&2; exit 1; }
echo "atspi-e2e: every app read through AT-SPI"
