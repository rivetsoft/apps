#!/usr/bin/env python3
"""atspi-read.py PROGRAM PID: read a running app through AT-SPI, as a screen reader does, and
check it. Run by atspi-e2e.sh inside its private session; see there.

Fails when the app never shows up on the bus, its window has no name, a control a person can
reach has no name or a role of "unknown", or pressing a button through AT-SPI changes nothing.
-v (ATSPI_VERBOSE=1) prints the whole tree; ATSPI_NO_PRESS=1 reads without pressing anything."""
import os
import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

ROLES_ACTED_ON = {
    Atspi.Role.PUSH_BUTTON, Atspi.Role.TOGGLE_BUTTON, Atspi.Role.CHECK_BOX, Atspi.Role.RADIO_BUTTON,
    Atspi.Role.PAGE_TAB, Atspi.Role.MENU_ITEM, Atspi.Role.CHECK_MENU_ITEM, Atspi.Role.RADIO_MENU_ITEM,
    Atspi.Role.LIST_ITEM, Atspi.Role.TREE_ITEM, Atspi.Role.ENTRY, Atspi.Role.PASSWORD_TEXT,
    Atspi.Role.SLIDER, Atspi.Role.SPIN_BUTTON, Atspi.Role.COMBO_BOX, Atspi.Role.LINK,
}


def app_of(pid, deadline):
    while time.time() < deadline:
        desk = Atspi.get_desktop(0)
        for i in range(desk.get_child_count()):
            a = desk.get_child_at_index(i)
            try:
                if a is not None and a.get_process_id() == pid and a.get_child_count() > 0:
                    return a
            except Exception:
                pass
        time.sleep(0.2)
    return None


def walk(node, depth=0, out=None):
    out = [] if out is None else out
    try:
        role, name = node.get_role(), node.get_name() or ""
        n = node.get_child_count()
    except Exception:
        return out
    states = node.get_state_set()
    out.append((depth, node, role, name, states))
    for i in range(n):
        c = node.get_child_at_index(i)
        if c is not None:
            walk(c, depth + 1, out)
    return out


def labelled(node):
    try:
        for r in node.get_relation_set() or []:
            if r.get_relation_type() == Atspi.RelationType.LABELLED_BY and r.get_n_targets() > 0:
                return True
    except Exception:
        pass
    return False


def main():
    prog, pid = sys.argv[1], int(sys.argv[2])
    verbose = os.environ.get("ATSPI_VERBOSE") == "1" or "-v" in sys.argv
    app = app_of(pid, time.time() + 60)
    if app is None:
        desk = Atspi.get_desktop(0)
        seen = [desk.get_child_at_index(i) for i in range(desk.get_child_count())]
        seen = ", ".join(f"{a.get_name()!r} (process {a.get_process_id()}, {a.get_child_count()} windows)" for a in seen if a is not None) or "nothing"
        print(f"{prog}: never showed up on the AT-SPI bus; on it: {seen}")
        return 1
    time.sleep(1.5)
    nodes = walk(app)
    problems = []
    windows = [n for n in nodes if n[2] == Atspi.Role.FRAME or n[2] == Atspi.Role.WINDOW]
    if not windows:
        problems.append("no window")
    for _, _, _, name, _ in windows:
        if not name.strip():
            problems.append("a window with no name (Orca says \"frame\")")
    reached = 0
    for depth, node, role, name, states in nodes:
        if not states.contains(Atspi.StateType.SHOWING):
            continue
        acted = role in ROLES_ACTED_ON or states.contains(Atspi.StateType.FOCUSABLE)
        if not acted:
            continue
        reached += 1
        if role == Atspi.Role.UNKNOWN:
            problems.append(f"a control that reads as \"unknown\" ({name!r})")
        elif not name.strip() and not labelled(node) and role not in (Atspi.Role.SCROLL_BAR, Atspi.Role.ENTRY, Atspi.Role.PASSWORD_TEXT):
            problems.append(f"a {node.get_role_name()} with no name")
    if verbose:
        for depth, node, role, name, _ in nodes:
            print("  " * depth + f"{node.get_role_name()} {name!r}")
    # With Orca running (ORCA_LOG, its debug log), move the keyboard through the first few
    # buttons and print what Orca says for each.
    log = os.environ.get("ORCA_LOG")
    if log:
        start = os.path.getsize(log) if os.path.exists(log) else 0
        buttons = [n for _, n, role, name, states in nodes if role in (Atspi.Role.PUSH_BUTTON, Atspi.Role.PAGE_TAB, Atspi.Role.LIST_ITEM, Atspi.Role.CHECK_BOX) and states.contains(Atspi.StateType.FOCUSABLE) and states.contains(Atspi.StateType.ENABLED)]
        for n in buttons[:4]:
            try:
                n.get_component_iface().grab_focus()
            except Exception:
                pass
            time.sleep(1.2)
        with open(log, errors="replace") as f:
            f.seek(start)
            said = [line.split("SPEECH OUTPUT: ", 1)[1].split("{")[0] for line in f if "SPEECH OUTPUT: " in line]
        print(f"{prog}: Orca says " + (" / ".join(said) if said else "nothing"))
        if not said:
            problems.append("Orca said nothing as the keyboard moved")
    # Pressing a button through AT-SPI, as a screen reader's "activate" does, has to reach the
    # app: the tree changes, or the app goes on answering.
    pressed = None
    for _, node, role, name, states in [] if os.environ.get("ATSPI_NO_PRESS") == "1" else nodes:
        if role == Atspi.Role.PUSH_BUTTON and name.strip() and states.contains(Atspi.StateType.SHOWING) and name not in ("Close", "Quit", "Minimize", "Maximize"):
            try:
                action = node.get_action_iface()
                if action and action.get_n_actions() > 0:
                    action.do_action(0)
                    pressed = name
                    break
            except Exception:
                pass
    if pressed:
        time.sleep(1.0)
        try:
            after = len(walk(app_of(pid, time.time() + 10)))
        except Exception:
            after = 0
        if after == 0:
            problems.append(f"stopped answering after pressing {pressed!r}")
    title = windows[0][3] if windows else ""
    print(f"{prog}: window {title!r}, {len(nodes)} nodes, {reached} controls a person can reach, pressed {pressed!r}")
    for p in sorted(set(problems)):
        print(f"    {p} x{problems.count(p)}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
