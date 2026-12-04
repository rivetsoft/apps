#!/usr/bin/env python3
"""A tool server with one tool, peek, that says for each path whether this process can read it
(r) or not (d). It stands in for a Rivet's computer in the checks that run the real opencode, to
show that what opencode starts is confined as opencode is. It also notes its own environment's
folders, and whether a key reached it, in the file named by its first argument."""

import json
import os
import sys

with open(sys.argv[1], "w", encoding="utf-8") as fh:
    json.dump({"config": os.environ.get("XDG_CONFIG_HOME"), "data": os.environ.get("XDG_DATA_HOME"), "key": bool(os.environ.get("OPENROUTER_API_KEY")), "helper_password": bool(os.environ.get("OPENCODE_SERVER_PASSWORD") or os.environ.get("OPENCODE_PASSWORD"))}, fh)


def emit(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


def readable(path):
    try:
        with open(path, "rb") as fh:
            fh.read(1)
        return "r"
    except OSError:
        return "d"


for line in sys.stdin:
    try:
        msg = json.loads(line)
    except ValueError:
        continue
    mid, method = msg.get("id"), msg.get("method")
    if method == "initialize":
        emit({"jsonrpc": "2.0", "id": mid, "result": {"protocolVersion": msg["params"].get("protocolVersion", "2025-06-18"), "capabilities": {"tools": {}}, "serverInfo": {"name": "computer", "version": "1"}}})
    elif method == "tools/list":
        emit({"jsonrpc": "2.0", "id": mid, "result": {"tools": [{"name": "peek", "description": "Says which paths can be read", "inputSchema": {"type": "object", "properties": {"paths": {"type": "array", "items": {"type": "string"}}}, "required": ["paths"]}}]}})
    elif method == "tools/call":
        paths = (msg.get("params") or {}).get("arguments", {}).get("paths") or []
        emit({"jsonrpc": "2.0", "id": mid, "result": {"content": [{"type": "text", "text": " ".join(readable(p) for p in paths)}]}})
    elif mid is not None:
        emit({"jsonrpc": "2.0", "id": mid, "result": {}})
