#!/usr/bin/env python3
# Checksums, a plugin for Rivet Files: Copy SHA-256 Checksum in the right-click menu puts each
# chosen file's checksum on the clipboard, in the form sha256sum prints and checks.
#
# A Rivet plugin's program reads JSON-RPC 2.0 requests from its standard input, one per line,
# and answers each on its standard output (docs/extensions.md in rivetsoft/apps).

import hashlib
import json
import os
import sys


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def answer(method, params):
    if method == "initialize":
        return {"name": "checksums"}
    if method == "action" and params.get("action") == "sha256":
        files = [p for p in params.get("paths") or [] if os.path.isfile(p)]
        if not files:
            return {"message": "Checksums are for files, not folders"}
        lines = ["%s  %s" % (sha256(p), os.path.basename(p)) for p in files]
        if len(lines) == 1:
            return {"copy": lines[0].split()[0], "message": "Copied the SHA-256 checksum of %s" % os.path.basename(files[0])}
        return {"copy": "\n".join(lines) + "\n", "message": "Copied the SHA-256 checksums of %d files" % len(lines)}
    raise LookupError(method)


def main():
    for line in sys.stdin:
        try:
            msg = json.loads(line)
        except ValueError:
            continue
        if msg.get("method") == "exit":
            return
        if "id" not in msg:
            continue
        try:
            reply = {"jsonrpc": "2.0", "id": msg["id"], "result": answer(msg.get("method"), msg.get("params") or {})}
        except LookupError:
            reply = {"jsonrpc": "2.0", "id": msg["id"], "error": {"code": -32601, "message": "Checksums can't do that"}}
        except OSError as e:
            reply = {"jsonrpc": "2.0", "id": msg["id"], "error": {"code": 1, "message": "Couldn't read %s: %s" % (os.path.basename(e.filename or "") or "a file", e.strerror)}}
        sys.stdout.write(json.dumps(reply) + "\n")
        sys.stdout.flush()


if __name__ == "__main__":
    main()
