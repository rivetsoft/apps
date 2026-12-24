"""A throwaway FTP or FTPS server on 127.0.0.1 for Rivet FTP's tests (needs pyftpdlib, and
pyOpenSSL for TLS). Prints "PORT n" once it listens, and leaves when its standard input closes."""

import argparse
import logging
import os
import sys
import threading

from pyftpdlib.authorizers import DummyAuthorizer
from pyftpdlib.handlers import FTPHandler
from pyftpdlib.servers import FTPServer


def main():
    args = argparse.ArgumentParser()
    args.add_argument("root")
    args.add_argument("--tls", choices=["none", "explicit", "implicit"], default="none")
    args.add_argument("--cert")
    args.add_argument("--key")
    args.add_argument("--port", type=int, default=0)
    args.add_argument("--no-mlsd", action="store_true")
    # Offers MLST in FEAT but answers MLSD as if it didn't know it, as some servers do.
    args.add_argument("--refuse-mlsd", action="store_true")
    args = args.parse_args()

    base = FTPHandler
    if args.tls != "none":
        from pyftpdlib.handlers import TLS_FTPHandler

        base = TLS_FTPHandler

    class Handler(base):
        pass

    if args.tls != "none":
        Handler.certfile = args.cert
        Handler.keyfile = args.key
        Handler.tls_control_required = True
        Handler.tls_data_required = True
    if args.tls == "implicit":

        def handle(self):
            self.secure_connection(self.get_ssl_context())

        def handle_ssl_established(self):
            base.handle(self)

        Handler.handle = handle
        Handler.handle_ssl_established = handle_ssl_established
    if args.no_mlsd:
        Handler.proto_cmds = {k: v for k, v in base.proto_cmds.items() if k not in ("MLSD", "MLST")}

    if args.refuse_mlsd:

        def refuse(self, line):
            self.respond("500 Command not understood.")

        Handler.ftp_MLSD = refuse

    users = DummyAuthorizer()
    users.add_user("rivet", "secret pass", args.root, perm="elradfmwMT")
    users.add_anonymous(args.root)
    Handler.authorizer = users
    Handler.use_sendfile = False

    logging.basicConfig(level=logging.DEBUG if os.environ.get("FTP_SERVER_LOG") else logging.CRITICAL)
    server = FTPServer(("127.0.0.1", args.port), Handler)

    def leave():
        sys.stdin.read()
        os._exit(0)

    threading.Thread(target=leave, daemon=True).start()
    print("PORT", server.address[1], flush=True)
    server.serve_forever()


if __name__ == "__main__":
    main()
