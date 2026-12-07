#!/usr/bin/env python3
"""1Password for Rivet Shell: your 1Password items in the launcher.

A stream plugin (see Rivet Shell's PLUGINS.md). It starts locked, so signing in to the shell
never brings up a 1Password prompt. Choosing "Unlock 1Password" in the launcher runs
`op item list`, which asks the 1Password app to unlock; the items' names then show under @1p.
Choosing one copies its password to the clipboard and clears it again after a while.

What is kept and where:
- Only the list of names (title, username, vault) is held, in this process's memory, until
  Lock 1Password is chosen (or the screen locks, with that setting on). It is kept when
  1Password itself locks: the names aren't secret, and choosing an item then asks 1Password
  to unlock, so the list is there however short 1Password's own lock is.
- A password is fetched when it is chosen and passed to wl-copy on its input, never on a
  command line, where other programs could read it.

Python 3 standard library only. Needs the 1Password CLI (`op`) and wl-clipboard.
"""

import json
import os
import shutil
import subprocess
import sys
import threading

# The shell keeps at most 400 launcher entries from a plugin; two are ours.
MAX_ITEMS = 398

ACCOUNT = os.environ.get("RIVET_SET_ACCOUNT", "").strip()
VAULT = os.environ.get("RIVET_SET_VAULT", "").strip()
EVERYWHERE = os.environ.get("RIVET_SET_EVERYWHERE") == "true"
FORGET_ON_LOCK = os.environ.get("RIVET_SET_FORGET") == "true"
try:
    CLEAR_AFTER = max(5, int(os.environ.get("RIVET_SET_CLEAR", "").strip() or 90))
except ValueError:
    CLEAR_AFTER = 90

out_lock = threading.Lock()
state_lock = threading.Lock()
items = None  # None while locked; else the entries from `op item list`
busy = False
locks = 0  # how many times it was locked: a list fetched across a lock is dropped
pending_clears = []  # [secret, timer] for each copy not yet cleared


def say(obj):
    with out_lock:
        sys.stdout.write(json.dumps(obj) + "\n")
        sys.stdout.flush()


def find_icon():
    """1Password's own icon when its app is installed, else a generic one."""
    dirs = [os.path.expanduser("~/.local/share")]
    dirs += (os.environ.get("XDG_DATA_DIRS") or "/usr/local/share:/usr/share").split(":")
    for d in dirs:
        base = os.path.join(d, "icons", "hicolor")
        if not os.path.isdir(base):
            continue
        for size in os.listdir(base):
            for ext in ("svg", "png"):
                if os.path.isfile(os.path.join(base, size, "apps", "1password." + ext)):
                    return "1password"
    return "dialog-password"


ICON = find_icon()


def op(*args, timeout=180):
    """Run the 1Password CLI. Returns (ok, stdout, first line of stderr)."""
    cmd = ["op", *args]
    if ACCOUNT:
        cmd += ["--account", ACCOUNT]
    try:
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, stdin=subprocess.DEVNULL)
    except FileNotFoundError:
        return False, "", "missing"
    except subprocess.TimeoutExpired:
        return False, "", "1Password didn't answer in time."
    err = next((line.strip() for line in p.stderr.splitlines() if line.strip()), "")
    # op starts its errors with a timestamp: "[ERROR] 2026/01/01 12:00:00 message".
    if err.startswith("[ERROR]"):
        err = err.split(" ", 3)[-1]
    return p.returncode == 0, p.stdout, err


def show():
    """Say everything: the panel item, its menu and the launcher entries."""
    with state_lock:
        listed = items
    if not shutil.which("op"):
        say({
            "icon": ICON, "state": "warning", "tooltip": "Install the 1Password CLI to use this plugin.",
            "menu": [{"label": "Install the 1Password CLI to use this plugin.", "quiet": True}],
            "launcher": [{"id": "missing", "label": "Unlock 1Password", "sub": "Install the 1Password CLI first", "icon": ICON}],
        })
        return
    if listed is None:
        say({
            "icon": ICON, "state": "normal", "tooltip": "1Password is locked",
            "menu": [{"id": "unlock", "label": "Unlock 1Password"}],
            "launcher": [{"id": "unlock", "label": "Unlock 1Password", "sub": "Then find your items with @1p", "icon": ICON}],
        })
        return
    count = f"{len(listed)} item" + ("" if len(listed) == 1 else "s")
    entries = [dict(e, scoped=not EVERYWHERE) for e in listed]
    entries.append({"id": "lock", "label": "Lock 1Password", "sub": f"{count} under @1p", "icon": ICON})
    entries.append({"id": "refresh", "label": "Refresh 1Password", "icon": ICON, "scoped": True})
    say({
        "icon": ICON, "state": "accent", "tooltip": f"1Password: {count}",
        "menu": [{"heading": True, "label": count}, {"id": "refresh", "label": "Refresh"}, {"id": "lock", "label": "Lock 1Password"}],
        "launcher": entries,
    })


def entries_from(raw):
    data = json.loads(raw or "[]")
    data.sort(key=lambda i: i.get("updated_at", ""), reverse=True)
    vaults = {(i.get("vault") or {}).get("name", "") for i in data}
    rows = []
    for i in data[:MAX_ITEMS]:
        sub = [i.get("additional_information", "").strip()]
        if len(vaults) > 1:
            sub.append((i.get("vault") or {}).get("name", ""))
        rows.append({
            "id": "item:" + i["id"],
            "label": i.get("title") or "Untitled",
            "sub": " · ".join(s for s in sub if s),
            "icon": ICON,
        })
    rows.sort(key=lambda r: r["label"].lower())
    return rows


def fetch_list(reopen=False, quiet=False):
    """List the items. This is what asks 1Password to unlock when it isn't."""
    global items, busy
    with state_lock:
        if busy:
            return
        busy, started = True, locks
    try:
        args = ["item", "list", "--format", "json"]
        if VAULT:
            args += ["--vault", VAULT]
        ok, raw, err = op(*args)
        if ok:
            try:
                rows = entries_from(raw)
            except (ValueError, KeyError):
                ok, err = False, "The 1Password CLI sent something this plugin can't read."
        if ok:
            with state_lock:
                if locks != started:
                    return
                items = rows
            show()
            if reopen:
                say({"run": "launcher"})
        elif not quiet:
            failed(err, "1Password stayed locked", "Unlock it in the 1Password app, then try again.")
    finally:
        with state_lock:
            busy = False


def failed(err, summary, advice):
    if err == "missing":
        say({"notify": {"summary": "The 1Password CLI isn't installed", "body": "Install it, then turn on its desktop app integration."}})
        return
    body = advice + (f" ({err})" if err else "")
    say({"notify": {"summary": summary, "body": body}})


# What to copy from an item that has no password, by its category.
KIND = {"API_CREDENTIAL": ("credential", "Credential"), "CREDIT_CARD": ("ccnum", "Card number")}


def pick(item):
    """The secret to copy and what to call it, or (None, None)."""
    fields = item.get("fields") or []
    for f in fields:
        if f.get("purpose") == "PASSWORD" and f.get("value"):
            return f["value"], "Password"
    want = KIND.get(item.get("category", ""))
    if want:
        for f in fields:
            if f.get("id") == want[0] and f.get("value"):
                return f["value"], want[1]
    for f in fields:
        if f.get("type") == "CONCEALED" and f.get("value"):
            return f["value"], f.get("label") or "Secret"
    for f in fields:
        if f.get("purpose") == "NOTES" and f.get("value"):
            return f["value"], "Note"
    return None, None


def copy_item(item_id, title):
    ok, raw, err = op("item", "get", item_id, "--format", "json", "--reveal")
    if not ok:
        failed(err, f"Couldn't copy from {title}", "Unlock 1Password, then try again.")
        return
    try:
        secret, what = pick(json.loads(raw))
    except ValueError:
        secret, what = None, None
    if secret is None:
        say({"notify": {"summary": f"Nothing to copy from {title}", "body": "It has no password or other hidden field."}})
        return
    if not shutil.which("wl-copy"):
        say({"notify": {"summary": "Couldn't copy", "body": "Install wl-clipboard to copy from 1Password."}})
        return
    if not clip(secret):
        say({"notify": {"summary": "Couldn't copy", "body": "wl-copy didn't take the text."}})
        return
    timer = threading.Timer(CLEAR_AFTER, clear, args=[secret])
    timer.daemon = True
    with state_lock:
        pending_clears.append([secret, timer])
    timer.start()
    say({"notify": {"summary": f"{what} copied", "body": f"{title}. It leaves the clipboard in {CLEAR_AFTER} seconds."}})
    # The session is open now, so this asks nothing; it picks up items added since.
    fetch_list(quiet=True)


SENSITIVE = None


def clip(text):
    global SENSITIVE
    if SENSITIVE is None:
        try:
            SENSITIVE = "--sensitive" in subprocess.run(["wl-copy", "--help"], capture_output=True, text=True).stdout
        except OSError:
            SENSITIVE = False
    cmd = ["wl-copy", "--type", "text/plain"] + (["--sensitive"] if SENSITIVE else [])
    try:
        # wl-copy stays behind to serve the clipboard: its output must not be a pipe we wait on.
        return subprocess.run(cmd, input=text, text=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=10).returncode == 0
    except (OSError, subprocess.TimeoutExpired):
        return False


def clear(secret):
    """Empty the clipboard, unless something else has been copied since."""
    with state_lock:
        pending_clears[:] = [p for p in pending_clears if p[0] is not secret]
    try:
        now = subprocess.run(["wl-paste", "--no-newline"], capture_output=True, text=True, timeout=5).stdout
    except (OSError, subprocess.TimeoutExpired):
        return
    if now == secret:
        subprocess.run(["wl-copy", "--clear"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=5)


def lock():
    global items, locks
    with state_lock:
        items, locks = None, locks + 1
    show()


def title_of(item_id):
    with state_lock:
        for e in items or []:
            if e["id"] == "item:" + item_id:
                return e["label"]
    return "the item"


def handle(ev):
    kind, eid = ev.get("event"), ev.get("id", "")
    if kind in ("launch", "menu"):
        if eid == "unlock":
            threading.Thread(target=fetch_list, kwargs={"reopen": kind == "launch"}, daemon=True).start()
        elif eid == "refresh":
            threading.Thread(target=fetch_list, daemon=True).start()
        elif eid == "lock":
            lock()
        elif eid == "missing":
            show()
        elif eid.startswith("item:"):
            iid = eid[5:]
            threading.Thread(target=copy_item, args=(iid, title_of(iid)), daemon=True).start()
    elif kind == "lock" and FORGET_ON_LOCK:
        lock()


def main():
    show()
    for line in sys.stdin:
        try:
            ev = json.loads(line)
        except ValueError:
            continue
        if isinstance(ev, dict):
            handle(ev)
    # The shell closed our input: the plugin was turned off or the shell quit. Don't leave
    # a password on the clipboard behind us.
    with state_lock:
        left = list(pending_clears)
    for secret, timer in left:
        timer.cancel()
        clear(secret)


if __name__ == "__main__":
    main()
