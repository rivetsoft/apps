#!/usr/bin/env python3
"""A generated Documents folder for measuring rivet-search: 10,000 files of mixed kinds.
usage: gen_corpus.py DEST [COUNT]"""
import os, random, sys, zipfile
dest, count = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 10000
rnd = random.Random(491)
syll = ["ba","ri","vet","lo","mun","ter","qua","ne","sho","pi","dra","kel","ost","ume","fin","gar","hal","ix","jo","cy","wen","zor","tha","ple","cru"]
vocab = ["".join(rnd.choice(syll) for _ in range(rnd.randint(1, 4))) for _ in range(6000)]
common = "the of and to in is that for it as was with be by on not he this are or his from at which but have an had they you were their one all we can her has there been if more when will would who so no".split()
def words(n):
    out = []
    for i in range(n):
        w = rnd.choice(common) if rnd.random() < 0.45 else rnd.choice(vocab)
        if i % rnd.randint(8, 16) == 0: w = w.capitalize()
        out.append(w + ("." if rnd.random() < 0.08 else ""))
    return " ".join(out)
def text(kb):
    paras = []
    size = 0
    while size < kb * 1024:
        p = words(rnd.randint(30, 120)); paras.append(p); size += len(p) + 2
    return "\n\n".join(paras)
def pdf(body):
    lines = [body[i:i+90] for i in range(0, min(len(body), 6000), 90)]
    stream = "BT /F1 10 Tf 40 800 Td 12 TL\n" + "\n".join("(%s) '" % l.replace("\\", "").replace("(", "").replace(")", "") for l in lines) + "\nET"
    objs = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>",
            "<< /Length %d >>\nstream\n%s\nendstream" % (len(stream), stream), "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"]
    out, offs = b"%PDF-1.4\n", []
    for i, o in enumerate(objs):
        offs.append(len(out)); out += ("%d 0 obj\n%s\nendobj\n" % (i + 1, o)).encode("latin-1")
    xref = len(out)
    out += ("xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1)).encode() + b"".join(("%010d 00000 n \n" % o).encode() for o in offs)
    out += ("trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, xref)).encode()
    return out
def esc(s): return s.replace("&", "&amp;").replace("<", "&lt;")
def docx(path, body):
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("word/document.xml", "<w:document><w:body>" + "".join("<w:p><w:r><w:t>%s</w:t></w:r></w:p>" % esc(p) for p in body.split("\n\n")) + "</w:body></w:document>")
def odt(path, body):
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("content.xml", "<office:document-content><office:body><office:text>" + "".join("<text:p>%s</text:p>" % esc(p) for p in body.split("\n\n")) + "</office:text></office:body></office:document-content>")
kinds = [("md", 0.34), ("txt", 0.16), ("rs", 0.08), ("py", 0.07), ("csv", 0.05), ("pdf", 0.10), ("docx", 0.06), ("odt", 0.04), ("jpg", 0.07), ("zip", 0.03)]
folders = ["", "Work", "Work/Reports", "Work/Reports/2025", "Work/Reports/2026", "Letters", "Taxes/2024", "Taxes/2025", "Taxes/2026", "Recipes", "Projects/site", "Projects/site/src", "Projects/tool/src", "School", "School/Essays", "Manuals", "Scans", "Travel", "Journal/2025", "Journal/2026"]
for f in folders: os.makedirs(os.path.join(dest, f), exist_ok=True)
made = 0
for i in range(count):
    r, acc = rnd.random(), 0
    for kind, share in kinds:
        acc += share
        if r < acc: break
    name = "%s %s %04d.%s" % (rnd.choice(vocab), rnd.choice(vocab), i, kind)
    path = os.path.join(dest, rnd.choice(folders), name)
    body = text(rnd.choice([1, 2, 2, 4, 4, 6, 8, 12, 24]))
    if kind == "pdf": open(path, "wb").write(pdf(body))
    elif kind == "docx": docx(path, body)
    elif kind == "odt": odt(path, body)
    elif kind in ("jpg", "zip"): open(path, "wb").write(bytes(rnd.getrandbits(8) for _ in range(2048)) + b"\0" * 20000)
    else: open(path, "w").write(body)
    made += 1
# Things that must stay out: a build folder a .gitignore names, a hidden folder, a key.
os.makedirs(os.path.join(dest, "Projects/tool/target"), exist_ok=True)
open(os.path.join(dest, "Projects/tool/.gitignore"), "w").write("target/\n")
for i in range(300): open(os.path.join(dest, "Projects/tool/target", "obj%d.txt" % i), "w").write("ignoredneedle " + words(200))
os.makedirs(os.path.join(dest, ".secrets"), exist_ok=True)
open(os.path.join(dest, ".secrets/notes.txt"), "w").write("hiddenneedle")
open(os.path.join(dest, "Letters/id_rsa"), "w").write("secretneedle")
open(os.path.join(dest, "Letters/the needle file.md"), "w").write("A quiet Tuesday. The zanzibarneedle sat in the middle of an otherwise ordinary note about the roof.")
print(made, "files in", dest)
