#!/bin/sh
# Install packages on a CI runner without letting a stalled mirror hang the job:
#
#   sh utilities/lib/ci-apt.sh PACKAGE...
#
# apt-get waits for ever on a connection that goes quiet. On GitHub's runners that has left
# `apt-get update` sitting for an hour after the Azure mirror dropped out mid-list. So each try
# gives a quiet connection 20 seconds and the whole command 4 minutes, and a try that fails or is
# stopped is made once more.
set -eu
[ $# -gt 0 ] || { echo "ci-apt: name the packages to install" >&2; exit 2; }
sudo=""
[ "$(id -u)" = 0 ] || sudo=sudo
apt="apt-get -o Acquire::Retries=3 -o Acquire::http::Timeout=20 -o Acquire::https::Timeout=20 -o DPkg::Lock::Timeout=60"
for try in 1 2; do
    if $sudo timeout -k 10 240 $apt update && $sudo timeout -k 10 240 env DEBIAN_FRONTEND=noninteractive $apt install -y --no-install-recommends "$@"; then
        exit 0
    fi
    echo "ci-apt: try $try failed or timed out" >&2
done
exit 1
