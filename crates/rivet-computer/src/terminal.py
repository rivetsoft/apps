# A shell in a pseudo-terminal, for a person's terminal in a Rivet's computer. The program that
# runs the computer starts this through the provider's pipe as the plain user, and talks to it in
# lines of text, so it crosses a provider that carries only text.
#
#   python3 -I -c THIS COLS ROWS PROGRAM [ARGUMENT...]
#
# In:  "i BASE64" is typing, "r COLS ROWS" a new size, "p" says the other end is still there.
# Out: "s" once the shell is started, "o BASE64" what it printed, "x CODE" when it ended.
#
# The shell ends when this program's input closes, and when nothing is heard for QUIET seconds,
# so a server that stopped never leaves a shell running.
import base64, errno, fcntl, os, pty, select, signal, struct, sys, termios, time

QUIET = 30
wrap = os.environ.pop("RIVET_COMPUTER_PIPE", "") == "base64"


def say(line):
    data = line + b"\n"
    if wrap:
        data = base64.b64encode(data) + b"\n"
    while data:
        data = data[os.write(1, data):]


def size(fd, cols, rows):
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", max(1, min(rows, 500)), max(2, min(cols, 1000)), 0, 0))


cols, rows, shell = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3:]
master, slave = pty.openpty()
size(master, cols, rows)
pid = os.fork()
if pid == 0:
    try:
        os.close(master)
        os.setsid()
        fcntl.ioctl(slave, termios.TIOCSCTTY, 0)
        for fd in (0, 1, 2):
            os.dup2(slave, fd)
        if slave > 2:
            os.close(slave)
        os.environ.update(TERM="xterm-256color", COLORTERM="truecolor")
        os.execvp(shell[0], shell)
    finally:
        os._exit(127)
os.close(slave)
os.set_blocking(master, False)
say(b"s")
held, typed, heard, ended = b"", b"", time.monotonic(), False
while not ended:
    ready, room, _ = select.select([0, master], [master] if typed else [], [], 1.0)
    if master in ready:
        try:
            out = os.read(master, 16384)
        except BlockingIOError:
            out = None
        except OSError:
            out = b""
        if out == b"":
            ended = True
        elif out:
            say(b"o " + base64.b64encode(out))
    if master in room:
        try:
            typed = typed[os.write(master, typed):]
        except BlockingIOError:
            pass
        except OSError:
            ended = True
    if 0 in ready:
        got = os.read(0, 65536)
        if not got:
            break
        heard = time.monotonic()
        *lines, held = (held + got).split(b"\n")
        for line in lines:
            word, _, rest = line.strip().partition(b" ")
            try:
                if word == b"i":
                    typed += base64.b64decode(rest)
                elif word == b"r":
                    c, r = rest.split()
                    size(master, int(c), int(r))
            except (ValueError, OSError):
                pass
    elif time.monotonic() - heard > QUIET:
        break
if ended:
    _, status = os.waitpid(pid, 0)
    say(b"x %d" % os.waitstatus_to_exitcode(status))
else:
    # The viewer went: the shell and what runs in front in it get a hangup, as when a terminal
    # window closes, and are stopped if they stay.
    os.close(master)
    for sig in (signal.SIGHUP, signal.SIGKILL):
        try:
            os.killpg(pid, sig)
        except OSError:
            break
        for _ in range(20):
            if os.waitpid(pid, os.WNOHANG)[0]:
                break
            time.sleep(0.1)
        else:
            continue
        break
