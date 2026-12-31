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

## What's listed

Drives lists internal disks, USB sticks, memory cards and optical drives. Images lists the disk
images the person attached (a loop device whose UDisks `SetupByUID` is theirs). Left out
(`Disk::hidden`):

- A snap's loop device: its file is under `/var/lib/snapd`, or it's mounted under `/snap` or
  `/var/lib/snapd/snap`.
- Any other loop device the person didn't attach, when UDisks marks it `HintIgnore` or
  `HintSystem`.
- A disk UDisks marks `HintIgnore`, and an internal disk that's swap from end to end. zram has no
  drive behind it and is never listed.

A hidden device still counts in what's in use below.

## What may be erased

A disk is offered for writing or formatting only if all of these hold:

- It is USB, a memory card, or removable media. Soldered eMMC and internal drives never are, and
  a drive on the computer's own NVMe or SATA ports stays internal even when it reports removable
  (hot-swap bays do). Where it's wired is read from its path in `/sys` (`disks::wired`), so a
  SATA or NVMe drive in a USB case still counts as USB.
- Nothing on it is the running system's: nothing mounted at `/`, `/boot`, `/home`, `/var` and the
  like or above the person's home, and no swap. Volumes built on a partition (LUKS, LVM, RAID) and
  the other devices of a btrfs filesystem count, read from `/sys` and `/proc`, and so do
  partitions the kernel has that UDisks didn't list. A filesystem on several devices that names
  them all in the mount table (bcachefs) counts for each.
- UDisks' own view counts as well as this program's: what it reports mounted, active as swap or
  unlocked. Inside a container the program's `/proc` shows the container's mounts, not the
  computer's, and UDisks still sees the computer's.
- `/etc/fstab` doesn't give it a system place or swap, mounted now or not (UDisks'
  `Configuration`): an EFI partition mounted on demand is the system's while it's idle.
- No swap file is on it, and no overlay (a live system's root) has a layer on it.
- No loop device is reading a file on it: a live system booted from the stick (Mixtape, any
  archiso) reads its image from there, so that stick is the system too. A loop device over a
  partition holds it.
- Nothing is built on it that would have to be closed first, and nothing uses it in a way no
  listed volume shows: a loop device or a holder over the whole disk, or a mounted partition
  UDisks didn't list (`Disk::busy`).
- The kernel has it as a whole disk (`/sys/block`). A block UDisks describes without a device
  path, or a partition it hasn't yet said is one, is left out of the list.
- It isn't an optical drive, read-only or empty.

The system disk is view only: no buttons at all. A confirmation names the drive's model and size.
A stick swapped for another gets the same device name and number, so "the same drive" means the
same UDisks block and drive objects (the drive's carries its model and serial), size, model,
serial and partitions with their sizes, filesystems and labels (`ops::same`); the last tells two
sticks of a kind with no serial apart. Before erasing, the disk is read again and the job refused if it isn't the
same drive or no longer qualifies.

## Writing

1. With a SHA-256 given, the image file as downloaded is checked first.
2. The disk is read again, and everything on it unmounted.
3. UDisks' `Block.OpenDevice` hands over the whole device, opened with `O_EXCL`, so the kernel
   refuses while anything holds it. polkit asks for the password when the system wants one; the app
   never runs as root and never calls sudo.
4. With the device held, the disk is read once more and must still be the same drive with
   nothing mounted, and the opened file's device number and size must be that disk's.
5. An image bigger than the drive is refused before a byte is written: a plain image by its size,
   xz and zstd by the size their headers give. A gzip, or a zstd without the size in its header,
   is found too big only when it runs past the end. An xz or zstd that can't be walked to its end
   (a download cut off, junk after it) is called damaged here too, before the drive is touched; a
   cut-off gzip only shows as it runs out.
6. The image is streamed, through `xz`, `zstd` or `gzip` when it starts like one, with a sync every
   32 MiB so the progress is the drive's and not the page cache's. The unpacker must exit cleanly
   and have read the whole file, or the image is called damaged (a cut-off file, or junk after it).
7. The image file is hashed again as it's read. With a SHA-256 given, a file that changed since it
   was checked (still downloading, say) fails the job.
8. Everything is synced (`fsync`) before verifying. To verify, the cached pages are dropped
   (`POSIX_FADV_DONTNEED`) and the bytes written read back from the drive and compared by SHA-256.

The progress of a packed image is measured by how much of the file has been read.

A drive unplugged partway fails with "gone" (`ENODEV`, `ENXIO`) or "stopped answering" (`EIO`),
and is left half written. Nothing is retried.

Images are copied byte for byte. Linux installers boot that way; Windows installer ISOs don't.

## Testing

`utilities/lib/diskjockey-loop-test.sh` makes a loop device over a scratch file, and runs the
ignored test that writes, verifies, formats, mounts and renames on it through UDisks, then removes
it. It needs sudo. The test refuses anything but a loop device over its own file.

`RIVET_DISKJOCKEY_LOOP=1` lists loop devices made with `sudo losetup` and offers loop devices as
targets in the window, for trying the app against a file. They're refused otherwise.

Eject and power off need a real drive, which the test doesn't touch. Unplugging partway isn't
simulated either; the error mapping has a unit test.

## What it can't see

Known limits, each stopped by something else or left to the person's confirmation:

- A partition mounted only in another mount namespace (a container, a service with private
  mounts) that UDisks doesn't see either. The kernel still refuses the `O_EXCL` open, so a write
  fails with "in use". Formatting has no such open of its own and leans on UDisks' tools
  refusing a busy device.
- A ZFS pool member, or a disk handed raw to a virtual machine: neither shows in `/sys` holders.
  ZFS holds its devices exclusively, so the open fails; a virtual machine's disk has no such hold.
- A locked LUKS volume, an inactive LVM or RAID member and an unmounted btrfs member look like any
  other partition, and are erased if the person confirms.
- Formatting isn't held the way writing is: between the last check and UDisks' `Format` there is
  no open device, so a stick swapped in that instant would be formatted.
- An eSATA drive counts as internal.

## Not there yet

Creating, resizing and deleting single partitions; unlocking and making encrypted volumes; saving a
drive to an image; SMART self-tests.
