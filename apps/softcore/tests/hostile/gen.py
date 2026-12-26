#!/usr/bin/env python3
"""Makes tests/hostile/protocols.txt: every request and event of the Wayland protocols, as the
hostile client (tests/hostile.rs) needs them to write well-formed and malformed messages.

    python3 apps/softcore/tests/hostile/gen.py XML_FOLDER... > apps/softcore/tests/hostile/protocols.txt

The folders are searched for protocol XML: /usr/share/wayland (wayland.xml), and the sources of
the wayland-protocols, wayland-protocols-wlr, -misc and -experimental crates under
~/.cargo/registry/src. One line per message:

    interface version r|e opcode name since destructor? signature

where the signature is one letter per argument: i int, u uint, f fixed, s string, a array,
h fd, o object, n new id; ? before a letter says it may be null, and an object or new id is
followed by its interface in parentheses (empty when the message doesn't say).
"""
import sys, pathlib
import xml.etree.ElementTree as ET

LETTER = {"int": "i", "uint": "u", "fixed": "f", "string": "s", "array": "a", "fd": "h", "object": "o", "new_id": "n"}
seen = {}
for folder in sys.argv[1:]:
    for path in sorted(pathlib.Path(folder).rglob("*.xml")):
        try:
            root = ET.parse(path).getroot()
        except ET.ParseError:
            continue
        if root.tag != "protocol":
            continue
        for iface in root.iter("interface"):
            name, version = iface.get("name"), int(iface.get("version", "1"))
            if name in seen and seen[name][0] >= version:
                continue
            lines = []
            for kind, tag in (("r", "request"), ("e", "event")):
                for opcode, msg in enumerate(iface.findall(tag)):
                    sig = ""
                    for arg in msg.findall("arg"):
                        letter = LETTER[arg.get("type")]
                        if arg.get("allow-null") == "true":
                            sig += "?"
                        sig += letter
                        if letter in "on":
                            sig += "(" + (arg.get("interface") or "") + ")"
                    lines.append(f"{name} {version} {kind} {opcode} {msg.get('name')} {msg.get('since', '1')} {'d' if msg.get('type') == 'destructor' else '-'} {sig or '-'}")
            if not lines:
                lines.append(f"{name} {version} - 0 - 1 - -")
            seen[name] = (version, lines)
for name in sorted(seen):
    print("\n".join(seen[name][1]))
