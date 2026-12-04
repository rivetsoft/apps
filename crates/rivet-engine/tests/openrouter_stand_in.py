#!/usr/bin/env python3
"""A stand-in for OpenRouter on 127.0.0.1, for the checks that run the real opencode with no key
and no network. It writes what opencode sent to a log, one JSON line a request, and never the
key: only whether one came. Arguments: the port file to write, and the log.

What it answers depends on the last message: a user message with PEEK calls the computer_peek
tool with the paths after it, one with SHELL calls opencode's own shell tool, and after a tool's
result it says what the tool said. Anything else gets a greeting, in three pieces."""

import json
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

port_file, log_path = sys.argv[1], sys.argv[2]


def log(entry):
    with open(log_path, "a", encoding="utf-8") as fh:
        fh.write(json.dumps(entry) + "\n")


def words(content):
    return content if isinstance(content, str) else json.dumps(content)


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        log({"get": self.path, "key": bool(self.headers.get("Authorization"))})
        body = json.dumps({"data": []}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))))
        messages = body.get("messages") or []
        log({"post": self.path, "key": bool(self.headers.get("Authorization")), "model": body.get("model"), "tools": [t.get("function", {}).get("name") for t in body.get("tools") or []], "messages": [{"role": m.get("role"), "content": words(m.get("content"))} for m in messages]})
        last = messages[-1] if messages else {}
        said = words(last.get("content"))
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.end_headers()

        def chunk(delta, finish=None):
            event = {"id": "gen-1", "object": "chat.completion.chunk", "created": int(time.time()), "model": body.get("model"), "choices": [{"index": 0, "delta": delta, "finish_reason": finish}]}
            self.wfile.write(("data: " + json.dumps(event) + "\n\n").encode())
            self.wfile.flush()

        def call(name, arguments):
            chunk({"role": "assistant", "tool_calls": [{"index": 0, "id": "call_1", "type": "function", "function": {"name": name, "arguments": json.dumps(arguments)}}]})
            chunk({}, "tool_calls")

        if last.get("role") == "user" and "PEEK" in said:
            call("computer_peek", {"paths": said.split("PEEK", 1)[1].split()})
        elif last.get("role") == "user" and "SHELL" in said:
            call("shell", {"command": "cat /etc/hostname", "description": "Read the host's name"})
        elif last.get("role") == "tool":
            chunk({"role": "assistant", "content": "The tool said: " + said})
            chunk({}, "stop")
        else:
            for piece in ["Hello ", "from the ", "stand-in."]:
                chunk({"role": "assistant", "content": piece})
            chunk({}, "stop")
        self.wfile.write(("data: " + json.dumps({"id": "gen-1", "choices": [], "usage": {"prompt_tokens": 11, "completion_tokens": 3, "total_tokens": 14}}) + "\n\n").encode())
        self.wfile.write(b"data: [DONE]\n\n")
        self.wfile.flush()


server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
with open(port_file + ".part", "w", encoding="utf-8") as fh:
    fh.write(str(server.server_address[1]))
import os

os.rename(port_file + ".part", port_file)
server.serve_forever()
