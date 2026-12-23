#!/usr/bin/env python3
# Readability, a plugin for Rivet Notes: a panel in Peek with how easy the open note is to
# read (the Flesch reading ease and grade, for English), its long sentences and the words it
# leans on, and a command that copies that as text.
#
# A Rivet plugin's program reads JSON-RPC 2.0 requests from its standard input, one per line,
# and answers each on its standard output (docs/extensions.md in rivetsoft/apps).

import json
import re
import sys

LONG = 25
STOP = set("""a about above after again all also am an and any are as at be because been before
being below between both but by can could did do does doing down during each few for from further
had has have having he her here hers herself him himself his how i if in into is it its itself just
me more most my myself no nor not now of off on once only or other our ours ourselves out over own
same she should so some such than that the their theirs them themselves then there these they this
those through to too under until up very was we were what when where which while who whom why will
with would you your yours yourself yourselves""".split())


def clean(text):
    """The note's prose: no properties, code, link addresses or Markdown marks."""
    text = re.sub(r"\A---\n.*?\n---\n", "", text, flags=re.S)
    text = re.sub(r"^(```|~~~).*?^\1", "", text, flags=re.S | re.M)
    text = re.sub(r"`[^`]*`", "", text)
    text = re.sub(r"!\[[^\]]*\]\([^)]*\)", "", text)
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text)
    text = re.sub(r"\[\[([^\]|]*\|)?([^\]]*)\]\]", r"\2", text)
    text = re.sub(r"https?://\S+", "", text)
    return text


def sentences(text):
    """Sentences, with each heading, list item and table row one of its own."""
    out = []
    para = []
    for line in clean(text).split("\n"):
        s = line.strip()
        block = re.match(r"^(#{1,6}\s|[-*+]\s|\d+[.)]\s|>|\|)", s)
        s = re.sub(r"^(#{1,6}\s+|[-*+]\s+(\[.\]\s+)?|\d+[.)]\s+|>\s*)", "", s)
        s = re.sub(r"[*_~=|#]", " ", s)
        if not s or block:
            if para:
                out.append(" ".join(para))
                para = []
            if s:
                out.append(s)
            continue
        para.append(s)
    if para:
        out.append(" ".join(para))
    found = []
    for chunk in out:
        for part in re.split(r"(?<=[.!?])\s+", chunk):
            words = re.findall(r"[A-Za-z\u00C0-\u024F]+(?:['’][A-Za-z]+)?|\d+", part)
            if words:
                found.append((part.strip(), words))
    return found


def syllables(word):
    w = word.lower()
    groups = re.findall(r"[aeiouy]+", w)
    n = len(groups)
    if w.endswith("e") and not w.endswith(("le", "ee")) and n > 1:
        n -= 1
    return max(n, 1)


def measure(text):
    sents = sentences(text or "")
    words = [w for _, ws in sents for w in ws]
    if not words:
        return None
    syl = sum(syllables(w) for w in words)
    wps = len(words) / len(sents)
    spw = syl / len(words)
    ease = max(0.0, min(100.0, 206.835 - 1.015 * wps - 84.6 * spw))
    grade = max(0.0, 0.39 * wps + 11.8 * spw - 15.59)
    long = [(s, len(ws)) for s, ws in sents if len(ws) > LONG]
    counts = {}
    for w in words:
        k = w.lower()
        if len(k) > 2 and k not in STOP and not k.isdigit():
            counts[k] = counts.get(k, 0) + 1
    used = sorted(((c, k) for k, c in counts.items() if c >= 3), key=lambda x: (-x[0], x[1]))[:5]
    return {"ease": ease, "grade": grade, "wps": wps, "long": long, "used": used}


def feel(ease):
    if ease >= 80:
        return "Easy"
    if ease >= 60:
        return "Plain"
    if ease >= 40:
        return "Fairly hard"
    return "Hard"


def start_of(sentence, n=6):
    words = sentence.split()
    return " ".join(words[:n]) + ("…" if len(words) > n else "")


def rows(m):
    if m is None:
        return [{"label": "Nothing to read yet", "quiet": True}]
    out = [
        {"label": "Reading ease", "sub": "%d, %s" % (round(m["ease"]), feel(m["ease"]).lower())},
        {"label": "Grade level", "sub": "%d" % round(m["grade"])},
        {"label": "Words per sentence", "sub": "%d" % round(m["wps"])},
    ]
    if m["long"]:
        out.append({"heading": True, "label": "Long sentences"})
        for s, n in m["long"][:8]:
            out.append({"label": start_of(s), "sub": "%d words" % n, "state": "warning", "quiet": True})
    if m["used"]:
        out.append({"heading": True, "label": "Words it leans on"})
        for c, k in m["used"]:
            out.append({"label": k, "sub": "%d times" % c, "quiet": True})
    return out


def report(m):
    if m is None:
        return ""
    lines = [
        "Reading ease: %d (%s)" % (round(m["ease"]), feel(m["ease"]).lower()),
        "Grade level: %d" % round(m["grade"]),
        "Words per sentence: %d" % round(m["wps"]),
    ]
    for s, n in m["long"]:
        lines.append("Long sentence (%d words): %s" % (n, s))
    for c, k in m["used"]:
        lines.append("Leans on: %s (%d times)" % (k, c))
    return "\n".join(lines) + "\n"


def answer(method, params):
    ctx = params.get("context") or {}
    if method == "initialize":
        return {"name": "readability"}
    if method == "panel":
        return {"rows": rows(measure(ctx.get("text")))}
    if method == "command" and params.get("command") == "copy-report":
        m = measure(ctx.get("text"))
        if m is None:
            return {"message": "Nothing to measure in this note yet"}
        return {"copy": report(m), "message": "Copied the readability report"}
    raise LookupError(method)


def main():
    for line in sys.stdin:
        try:
            msg = json.loads(line)
        except ValueError:
            continue
        method = msg.get("method")
        if method == "exit":
            return
        if "id" not in msg:
            continue
        try:
            reply = {"jsonrpc": "2.0", "id": msg["id"], "result": answer(method, msg.get("params") or {})}
        except LookupError:
            reply = {"jsonrpc": "2.0", "id": msg["id"], "error": {"code": -32601, "message": "Readability can't do that"}}
        sys.stdout.write(json.dumps(reply) + "\n")
        sys.stdout.flush()


if __name__ == "__main__":
    main()
