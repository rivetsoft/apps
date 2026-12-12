# A person looking through the home folder of a Rivet's computer: one folder's entries, one
# file's bytes, or one file written. The program that runs the computer starts this through the
# provider's pipe as the plain user.
#
#   python3 -I -c THIS list PATH
#   python3 -I -c THIS read PATH MOST
#   python3 -I -c THIS write PATH MOST
#
# PATH is from the home folder. It's resolved here, links followed, and anything that ends up
# outside the home folder is refused; what was opened is checked again, so a link put in the way
# meanwhile opens nothing. The first line out is JSON: "ok", or "error" with one word for why.
# A file read follows its line as bytes; a file written arrives as lines of base64 and then ".".
import base64, errno, json, os, stat, sys

MOST_ENTRIES = 2000
wrap = os.environ.pop("RIVET_COMPUTER_PIPE", "") == "base64"
HOME = os.path.realpath(os.path.expanduser("~"))


def out(data):
    if wrap:
        data = base64.b64encode(data) + b"\n"
    while data:
        data = data[os.write(1, data):]


def answer(**what):
    out(json.dumps(what).encode() + b"\n")


def fail(why, detail=""):
    answer(error=why, detail=detail)
    sys.exit(0)


def inside(path):
    return path == HOME or path.startswith(HOME + "/")


def place(rel):
    path = os.path.realpath(os.path.join(HOME, rel))
    if not inside(path):
        fail("outside")
    return path


def opened(path, flags, **more):
    fd = os.open(path, flags | os.O_NOFOLLOW | os.O_CLOEXEC, **more)
    if not inside(os.readlink("/proc/self/fd/%d" % fd)):
        fail("outside")
    return fd


def shown(path):
    rel = os.path.relpath(path, HOME)
    return "" if rel == "." else rel


def list_folder(rel):
    path = place(rel)
    fd = opened(path, os.O_RDONLY | os.O_DIRECTORY)
    entries, more = [], False
    with os.scandir(fd) as found:
        for e in found:
            try:
                e.name.encode()
                st = e.stat(follow_symlinks=False)
            except (UnicodeError, OSError):
                continue
            if e.name.startswith("."):
                continue
            if len(entries) == MOST_ENTRIES:
                more = True
                break
            kind = "link" if stat.S_ISLNK(st.st_mode) else "folder" if stat.S_ISDIR(st.st_mode) else "file" if stat.S_ISREG(st.st_mode) else "other"
            entries.append({"name": e.name, "kind": kind, "size": st.st_size if kind == "file" else 0, "changed": int(st.st_mtime)})
    entries.sort(key=lambda e: (e["kind"] != "folder", e["name"].lower(), e["name"]))
    answer(ok=True, path=shown(path), entries=entries, more=more)


def read_file(rel, most):
    path = place(rel)
    fd = opened(path, os.O_RDONLY | os.O_NONBLOCK)
    st = os.fstat(fd)
    if not stat.S_ISREG(st.st_mode):
        fail("not-a-file")
    if st.st_size > most:
        fail("too-big")
    answer(ok=True, path=shown(path), size=st.st_size, changed=int(st.st_mtime))
    left = st.st_size
    while left:
        piece = os.read(fd, min(left, 49152))
        if not piece:
            break
        out(piece)
        left -= len(piece)


def write_file(rel, most):
    if not rel or rel.endswith("/"):
        fail("not-a-file")
    path = place(rel)
    if path == HOME or os.path.isdir(path):
        fail("not-a-file")
    parent, name = os.path.split(path)
    os.makedirs(parent, exist_ok=True)
    folder = opened(parent, os.O_RDONLY | os.O_DIRECTORY)
    mode = 0o644
    try:
        mode = stat.S_IMODE(os.stat(name, dir_fd=folder, follow_symlinks=False).st_mode)
    except OSError:
        pass
    part = ".%s.part-%d" % (name[:200], os.getpid())
    fd = os.open(part, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW | os.O_CLOEXEC, mode, dir_fd=folder)
    size, done, why = 0, False, "cut-short"
    try:
        for line in sys.stdin.buffer:
            line = line.strip()
            if line == b".":
                done = True
                break
            piece = base64.b64decode(line)
            size += len(piece)
            if size > most:
                why = "too-big"
                break
            while piece:
                piece = piece[os.write(fd, piece):]
        if done:
            os.fchmod(fd, mode)
            os.rename(part, name, src_dir_fd=folder, dst_dir_fd=folder)
    finally:
        if not done:
            os.unlink(part, dir_fd=folder)
    if not done:
        fail(why)
    answer(ok=True, path=shown(path), size=size)


try:
    verb, rel = sys.argv[1], sys.argv[2]
    if verb == "list":
        list_folder(rel)
    elif verb == "read":
        read_file(rel, int(sys.argv[3]))
    elif verb == "write":
        write_file(rel, int(sys.argv[3]))
    else:
        fail("failed", "That isn't something this program does.")
except OSError as e:
    words = {errno.ENOENT: "missing", errno.ENOTDIR: "not-a-folder", errno.ELOOP: "outside", errno.EACCES: "denied", errno.EPERM: "denied", errno.ENOSPC: "full", errno.EDQUOT: "full", errno.EISDIR: "not-a-file"}
    fail(words.get(e.errno, "failed"), e.strerror or "")
except ValueError as e:
    fail("failed", str(e))
