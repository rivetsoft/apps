# Rivet Disk Jockey

<!-- copy:lead -->
**Drop the image.** Write a disk image to a USB stick, read it back to check, and eject. It formats, mounts and names your drives too, and shows how full and how healthy they are.
<!-- /copy:lead -->

Early alpha: not released yet, built from source.

![Rivet Disk Jockey](../../docs/screenshots/rivet-diskjockey-wide.png)

## What it does

- Lists drives and partitions: model, size, filesystem, label, mount point, space used, and the
  drive's health where UDisks reports it.
- Mounts and unmounts, ejects and powers off, formats (exFAT, FAT32, ext4, and NTFS where its
  tools are installed), renames and checks.
- Writes an `.iso` or `.img` to a USB stick or memory card, unpacking `.xz`, `.zst` and `.gz` as it
  goes, checks the image against a SHA-256 checksum first if you paste one, and reads the drive
  back afterwards.

It erases only USB, removable and memory card drives, never the one your system runs from. It
needs UDisks 2; without it the drives are listed and nothing can be changed.

## What's missing

- Creating, resizing and deleting single partitions.
- Unlocking and making encrypted volumes.
- Saving a drive to an image.
- Running a SMART self-test.
- Windows installer ISOs don't boot when copied as they are.

## Build and run

```sh
cargo run -p rivet-diskjockey
target/debug/rivet-diskjockey debian.iso               # with an image ready to write
target/debug/rivet-diskjockey --screenshot out.png     # the window with sample data, drawn in memory
```

Its settings are in `~/.config/rivet-diskjockey/settings`. The design is in
[docs/disks.md](../../docs/disks.md).
