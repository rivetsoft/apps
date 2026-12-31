"""The asking half of portal-check.sh, run on its private bus: starts xdg-desktop-portal, stands
in for the notification server, and asks each interface the way an app does."""

import os
import subprocess
import sys
import threading

from gi.repository import Gio, GLib

DESKTOP = "org.freedesktop.portal.Desktop"
PATH = "/org/freedesktop/portal/desktop"
bus = Gio.bus_get_sync(Gio.BusType.SESSION)
loop = GLib.MainLoop()
failed = []
sent = []

NOTIFY = Gio.DBusNodeInfo.new_for_xml("""<node><interface name="org.freedesktop.Notifications">
<method name="Notify"><arg type="s" direction="in"/><arg type="u" direction="in"/>
<arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="s" direction="in"/>
<arg type="as" direction="in"/><arg type="a{sv}" direction="in"/><arg type="i" direction="in"/>
<arg type="u" direction="out"/></method>
<method name="CloseNotification"><arg type="u" direction="in"/></method>
<method name="GetCapabilities"><arg type="as" direction="out"/></method>
<method name="GetServerInformation"><arg type="s" direction="out"/><arg type="s" direction="out"/>
<arg type="s" direction="out"/><arg type="s" direction="out"/></method>
<signal name="ActionInvoked"><arg type="u"/><arg type="s"/></signal>
<signal name="NotificationClosed"><arg type="u"/><arg type="u"/></signal>
</interface></node>""").interfaces[0]


def notifications(conn, sender, path, iface, method, args, inv):
    if method == "Notify":
        sent.append(args.unpack())
        inv.return_value(GLib.Variant("(u)", (len(sent),)))
    elif method == "GetCapabilities":
        inv.return_value(GLib.Variant("(as)", (["actions", "body"],)))
    elif method == "GetServerInformation":
        inv.return_value(GLib.Variant("(ssss)", ("check", "rivetsoft", "1", "1.2")))
    else:
        inv.return_value(None)


bus.register_object("/org/freedesktop/Notifications", NOTIFY, notifications, None, None)
Gio.bus_own_name_on_connection(bus, "org.freedesktop.Notifications", 0, None, None)

# --verbose: what it says shows which backend it chose for each interface, and from where.
portal = subprocess.Popen([os.environ["PORTAL"], "--replace", "--verbose"], stderr=subprocess.PIPE, text=True)
said = []
reader = threading.Thread(target=lambda: said.extend(portal.stderr), daemon=True)
reader.start()


def call(iface, method, args, signature):
    return bus.call_sync(DESKTOP, PATH, "org.freedesktop.portal." + iface, method, GLib.Variant(signature, args) if args is not None else None, None, Gio.DBusCallFlags.NONE, 30000, None)


def wait_for_portal():
    """Waits for this xdg-desktop-portal to own its name, without starting another one."""
    for _ in range(100):
        owned = bus.call_sync("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "NameHasOwner", GLib.Variant("(s)", (DESKTOP,)), None, Gio.DBusCallFlags.NONE, 1000, None)
        if owned.unpack()[0]:
            return
        GLib.usleep(100_000)
    raise SystemExit("portal-check: xdg-desktop-portal didn't come up")


def request(iface, method, args, signature):
    """Calls a method that answers on a Request object, and returns (response, results)."""
    got = {}
    token = "check%d" % len(failed + sent + [0])
    unique = bus.get_unique_name()[1:].replace(".", "_")
    handle = "/org/freedesktop/portal/desktop/request/%s/%s" % (unique, token)

    def on_response(conn, sender, path, iface_, signal, params):
        got["answer"] = params.unpack()
        loop.quit()

    sub = bus.signal_subscribe(DESKTOP, "org.freedesktop.portal.Request", "Response", handle, None, 0, on_response)
    options = dict(args[-1])
    options["handle_token"] = GLib.Variant("s", token)
    call(iface, method, tuple(args[:-1]) + (options,), signature)
    GLib.timeout_add_seconds(30, loop.quit)
    loop.run()
    bus.signal_unsubscribe(sub)
    if "answer" not in got:
        raise RuntimeError("no Response in 30 seconds")
    return got["answer"]


def check(name, fn):
    try:
        said = fn()
        print("ok    %s%s" % (name, (": " + said) if said else ""))
    except Exception as e:  # noqa: BLE001
        failed.append(name)
        print("FAIL  %s: %s" % (name, e))


def settings():
    v = call("Settings", "ReadOne", ("org.freedesktop.appearance", "color-scheme"), "(ss)").unpack()[0]
    keys = call("Settings", "ReadAll", (["org.gnome.desktop.interface", "org.gnome.desktop.wm.preferences"],), "(as)").unpack()[0]
    want = ["font-name", "cursor-theme", "clock-format", "icon-theme"]
    missing = [k for k in want if k not in keys.get("org.gnome.desktop.interface", {})]
    if missing:
        raise RuntimeError("no " + ", ".join(missing))
    if "button-layout" not in keys.get("org.gnome.desktop.wm.preferences", {}):
        raise RuntimeError("no button-layout")
    return "color-scheme %s, %d GNOME keys" % (v, sum(len(n) for n in keys.values()))


def account():
    code, results = request("Account", "GetUserInformation", ("", {"reason": GLib.Variant("s", "A check")}), "(sa{sv})")
    if code != 0:
        raise RuntimeError("answered %d" % code)
    # A sandboxed app gets only a picture that is a file, so there is always one.
    image = results.get("image", "")
    path = Gio.File.new_for_uri(image).get_path() if image.startswith("file://") else None
    if not path or not os.path.isfile(path):
        raise RuntimeError("image %r is not a file" % image)
    return "id %s, image %s" % (results.get("id"), os.path.basename(path))


def notification():
    before = len(sent)
    call("Notification", "AddNotification", ("check", {"title": GLib.Variant("s", "Hello"), "body": GLib.Variant("s", "From the check")}), "(sa{sv})")
    ctx = GLib.MainContext.default()
    for _ in range(100):
        if len(sent) > before:
            break
        ctx.iteration(False)
        GLib.usleep(50_000)
    if len(sent) == before:
        raise RuntimeError("never reached the notification server")
    return "shown as %r" % sent[-1][3]


def prepare_print():
    # Only the question: Print itself would send a page to a real printer.
    code, results = request("Print", "PreparePrint", ("", "A check", {}, {}, {}), "(ssa{sv}a{sv}a{sv})")
    printer = results.get("settings", {}).get("printer") if code == 0 else None
    return "answered %d, printer %s" % (code, printer or "none set up")


def launcher():
    png = GLib.base64_decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M/wHwAEBgIApD5fRAAAAABJRU5ErkJggg==")
    icon = Gio.BytesIcon.new(GLib.Bytes.new(png)).serialize()
    code, results = request("DynamicLauncher", "PrepareInstall", ("", "Check", icon, {}), "(ssva{sv})")
    if code != 0:
        raise RuntimeError("answered %d" % code)
    return "named %r" % results.get("name")


wait_for_portal()
check("Settings (softcore)", settings)
check("Account (rivet-shell)", account)
check("Notification (rivet-shell)", notification)
check("Print, the question (rivet-shell)", prepare_print)
check("DynamicLauncher (rivet-shell)", launcher)


def stop_the_rest():
    """Ends every program this bus started (the backends, the document portal), which would
    otherwise outlive the bus."""
    dbus = ("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus")
    names = bus.call_sync(*dbus, "ListNames", None, None, Gio.DBusCallFlags.NONE, 1000, None).unpack()[0]
    pids = set()
    for name in names:
        if name.startswith(":") and name != bus.get_unique_name():
            try:
                pids.add(bus.call_sync(*dbus, "GetConnectionUnixProcessID", GLib.Variant("(s)", (name,)), None, Gio.DBusCallFlags.NONE, 1000, None).unpack()[0])
            except GLib.Error:
                pass
    pids.discard(os.getpid())
    pids.discard(portal.pid)
    for pid in pids:
        try:
            os.kill(pid, 15)
        except OSError:
            pass


stop_the_rest()
portal.terminate()
try:
    portal.wait(timeout=5)
except subprocess.TimeoutExpired:
    portal.kill()
    portal.wait()
reader.join(timeout=5)
err = "".join(said)
# Every interface by Softcore's portals.conf, which the Rivetsoft desktop (Rivetsoft:softcore)
# reaches too, having no conf of its own; never by the .portal files' UseIn alone.
if "(interface specific config)" not in err or "Found 'none' in configuration for org.freedesktop.impl.portal.Background" not in err:
    print("FAIL  softcore-portals.conf wasn't read for %s" % os.environ.get("XDG_CURRENT_DESKTOP"), file=sys.stderr)
    failed.append("portals.conf")
else:
    print("ok    softcore-portals.conf routes every interface for %s" % os.environ.get("XDG_CURRENT_DESKTOP"))
if failed:
    print("\nxdg-desktop-portal said:\n" + err[-3000:], file=sys.stderr)
    sys.exit(1)
