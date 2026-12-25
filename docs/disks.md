# Rivet Disk Jockey: drives, and writing images to them

`apps/rivet-diskjockey` lists the computer's drives, does the everyday things to them, and writes
disk images to USB sticks. Its name is Rivet Disk Jockey; this note is about the drive side.

## The pieces

| File | What it holds |
| --- | --- |
| `src/disks.rs` | The list: UDisks' objects (or lsblk), what the kernel says is in use, and which disks may be erased. |
| `src/ops.rs` | Every change, as a UDisks call. |
| `src/writer.rs` | Writing and verifying an image. |
| `src/app.rs` | The window. It runs each change on a thread. |

It stays inside the app until a second program needs it.

## Reading

UDisks2 over the system bus (`GetManagedObjects`), every two seconds on a thread. Without UDisks,
`lsblk` lists the drives and nothing can be changed. Health is UDisks' last SMART reading; the app
never starts a test or wakes a drive for one.

## What may be erased

A disk is offered for writing or formatting only if all of these hold:

- It is USB, a memory card, or removable media. Soldered eMMC and internal drives never are.
- Nothing on it is the running system's: nothing mounted at `/`, `/boot`, `/home`, `/var` and the
  like or above the person's home, and no swap. Volumes built on a partition (LUKS, LVM, RAID) and
  the other devices of a btrfs filesystem count, read from `/sys` and `/proc`.
- Nothing is built on it that would have to be closed first.
- It isn't an optical drive, read-only or empty.

The system disk is view only: no buttons at all. Before erasing, the disk is read again, and the
job is refused if its size, serial or name changed or it no longer qualifies. A confirmation names
the drive's model and size.

## Writing

1. With a SHA-256 given, the image file as downloaded is checked first.
2. The disk is read again, and everything on it unmounted.
3. UDisks' `Block.OpenDevice` hands over the whole device, opened with `O_EXCL`, so the kernel
   refuses while anything holds it. polkit asks for the password when the system wants one; the app
   never runs as root and never calls sudo. The file's device number and size are compared with
   the disk that was confirmed.
4. The image is streamed, through `xz`, `zstd` or `gzip` when it starts like one, with a sync every
   32 MiB so the progress is the drive's and not the page cache's.
5. To verify, the cached pages are dropped (`POSIX_FADV_DONTNEED`) and the same number of bytes
   read back and compared by SHA-256.

The progress of a packed image is measured by how much of the file has been read, since its
unpacked size isn't known. One that turns out bigger than the drive stops partway.

Images are copied byte for byte. Linux installers boot that way; Windows installer ISOs don't.

## Testing

`utilities/lib/diskjockey-loop-test.sh` makes a loop device over a scratch file, and runs the
ignored test that writes, verifies, formats, mounts and renames on it through UDisks, then removes
it. It needs sudo. The test refuses anything but a loop device over its own file.

`RIVET_DISKJOCKEY_LOOP=1` offers loop devices as targets in the window, for trying the app against
a file. They're refused otherwise.

Eject and power off need a real drive, which the test doesn't touch.

## Not there yet

Creating, resizing and deleting single partitions; unlocking and making encrypted volumes; saving a
drive to an image; SMART self-tests.
