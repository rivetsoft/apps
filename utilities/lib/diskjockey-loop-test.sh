#!/usr/bin/env bash
# Rivet Disk Jockey, end to end: writes, verifies, formats and mounts a loop device over a
# scratch file, through UDisks. Asks sudo for the loop device and to run the test as root, and
# removes the device when it's done. No real drive is touched.
set -euo pipefail
cd "$(dirname "$0")/../.."

test=$(cargo test -p rivet-diskjockey --no-run --message-format=json | sed -n 's/.*"executable":"\([^"]*\)".*/\1/p' | tail -1)
dir=$(mktemp -d /var/tmp/diskjockey-test.XXXXXX)
device=
cleanup() {
    if [ -n "$device" ]; then
        for part in "$device" "$device"p*; do
            sudo umount "$part" 2>/dev/null || true
        done
        sudo losetup -d "$device"
    fi
    sudo rm -rf "$dir"
}
trap cleanup EXIT

truncate -s 96M "$dir/drive.bin"
device=$(sudo losetup --find --show --partscan "$dir/drive.bin")
sudo env HOME="$dir" RIVET_DISKJOCKEY_E2E_DEVICE="$device" RIVET_DISKJOCKEY_E2E_DIR="$dir" \
    "$test" end_to_end_on_a_loop_device --ignored --nocapture
