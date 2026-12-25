### Words about archives (crates/rivet-archive), shown by Rivet Files and Rivet Vice: the kinds of
### archive to make and what goes wrong running the archive tools. English is the source.

## Kinds of archive

# A short hint under the .zip choice when making an archive.
hint-zip = Opens almost anywhere, including Windows and macOS
# A short hint under the .tar.gz choice.
hint-tar-gz = The common Linux format, fast
# A short hint under the .tar.xz choice.
hint-tar-xz = Smaller files, slower to make
# A short hint under the .tar.zst choice.
hint-tar-zst = Small and very fast
# A short hint under the .7z choice. 7-Zip is a program's name.
hint-7z = Smallest files, needs 7-Zip to open
# The name a new archive gets when nothing better is known, before its ending (.zip). It's a file name.
archive-name = Archive

## Problems

# Error: no program to open a .rar file. unrar and 7-Zip are programs' names.
needs-unrar = Opening a RAR archive needs unrar or 7-Zip
# Error: no program to open a .7z file.
needs-7zip = Opening a 7z archive needs 7-Zip
# Error: no program to open this kind of archive.
no-tool = No tool to open this kind of archive is installed (try installing 7-Zip)
# Error. $error is the system's reason, in English.
tool-wont-start = Could not start the archive tool: { $error }
# Error when the archive tool fails without saying why.
tool-failed = The archive tool failed
# Error: making an archive of nothing.
nothing-to-compress = Nothing to compress
# Error: adding nothing to an archive.
nothing-to-add = Nothing to add
# Error: adding files to an archive of a kind that can't take them.
cant-add = Rivet can't add to this kind of archive yet
# Error: the file isn't an archive.
not-an-archive = This is not an archive Rivet knows
# Error making a folder to extract into. $error is the system's reason, in English.
cant-write-here = Could not write here: { $error }
# Error. $program is a program's name, such as gzip; $error the system's reason, in English.
program-wont-start = Could not start { $program }: { $error }
# Error. $program is a program's name, such as gzip.
program-cant-read = { $program } could not read the file
# Error: extracting some files from a compressed single file (such as notes.txt.gz).
single-file = This file holds one thing: extract all of it

## Asked before an archive that unpacks to a great deal is extracted, in Rivet Files and Rivet Vice.

# The question's title. $name is the archive's file name.
past-limit-title = Extract { $name } anyway?
# Under the title. $size is a size such as 10 GB, $files a number such as 100,000.
past-limit-line = It unpacks to more than { $size } or { $files } files. Check that there's room for it.
# The button that extracts it.
past-limit-yes = Extract Anyway
