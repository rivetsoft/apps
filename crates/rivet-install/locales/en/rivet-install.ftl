### Installing, updating and removing the Rivet apps (crates/rivet-install). Rivet Manager (a
### window and a tray icon) and rivet-tui (a terminal program) show these words: progress lines,
### errors, where an app came from, and the Doctor report.
###
### Many errors are clauses that follow "Couldn't install Rivet Files: " or a similar opening the
### app writes, so they start lowercase and have no period at the end. Their notes say so.
### $program is always "Rivet Manager" or "rivet-tui"; $app is an app's name, like "Rivet Files".

## Progress while installing, under the app's row. One line each.

# $got and $total are sizes already written out, like "2.5 MB".
stage-downloading-of = Downloading… { $got } of { $total }
stage-downloading = Downloading…
# The download stopped and is tried again. $attempt is this try's number, $of how many there are.
stage-retrying = The connection dropped. Trying again ({ $attempt } of { $of })…
# The download's checksum is being compared with the published one.
stage-checking = Checking the download…
stage-installing = Installing…
# The installer failed and the version that was there before is being put back.
stage-rolling-back = That didn't work. Putting the previous version back…
# A compositor (Softcore) is being added to the login screen's list of sessions; a password window opens.
stage-listing = Adding it to the login screen, which needs your password…
# $version is a version number like "0.7.0", or an edge build from version-edge.
stage-installed = Installed { $version }

## Another program has the app's lock.

# A clause after "Couldn't install Rivet Files: ". $program is another copy of this same program.
lock-busy-same = another { $program } is installing or removing it right now; try again when that's done
# A clause after "Couldn't install Rivet Files: ". $program is the other program, like "rivet-tui".
lock-busy = { $program } is installing or removing it right now; try again when that's done

## Errors while installing. Each is a clause after "Couldn't install Rivet Files: " (lowercase, no period).

# $path is a folder; $error is the system's own error text.
error-make-folder = couldn't make { $path }: { $error }
error-lock-file = couldn't make its lock file: { $error }
# The person kept (pinned) the app at $version, so an update didn't install.
error-kept-at = it's kept at { $version }, so nothing was installed
error-newer-installed = { $version } was installed in the meantime, which is newer, so nothing was installed
# $version is the oldest Rivet Manager or rivet-tui that can install $app.
error-needs-client = { $app } needs { $program } { $version } or newer to install it: update { $program } first, then try again
error-not-this-apps-release = that release isn't one of this app's
error-yanked = { $app } { $version } was withdrawn because of a problem. Pick a newer version.
# $release is a release's name, like "Rivet Notes 0.2.0"; $os and $arch are like "linux" and "x86_64".
error-no-download = { $release } has no download for this computer ({ $os } { $arch }), so nothing was installed
error-no-checksum = { $release } has no checksum to check the download against, so nothing was installed
error-no-installer = the download has no installer (install.sh) in it
# $program is a program's file name, like "softcore".
error-no-program-in-download = the download has no { $program } program in it
# $got and $want are version numbers.
error-wrong-version = it installed, but the program says it's { $got } rather than { $want }
# $path is the installed program's file.
error-doesnt-start = it installed, but { $path } doesn't start
# $libraries is a list like "libseat, libinput and libgbm" (from list-and); $count is how many there are.
error-missing-libraries = { $app } needs { $libraries }, which { $count ->
    [one] isn't
   *[other] aren't
} installed here, so nothing was installed. Install { $count ->
    [one] it
   *[other] them
} with your system's packages, then try again
error-put-program = couldn't put the program in { $path }: { $error }
# $path is ~/.local/bin or wherever programs are installed.
error-not-yours = { $path } isn't yours to change, so nothing was installed. { $program } installs apps for you alone, in a folder you own
# $need and $free are sizes already written out, like "40.0 MB".
error-no-space = there isn't enough free space in { $path }, so nothing was installed: it needs about { $need } and { $free } is free
error-keep-download = couldn't keep the download: { $error }
# $reason is why the last try stopped (retry-from-start, retry-server-answered, retry-wrong-size or a curl-* message).
error-download-kept-stopping = the download kept stopping ({ $reason }); try again later, and it carries on from where it stopped
error-disk-filled = the disk filled up while downloading, so nothing was installed: free some space in { $path } and try again
error-download-missing = the download is missing from the release, so nothing was installed
# $code is an HTTP status code, like 403.
error-server-refused = the server refused the download ({ $code }), so nothing was installed
error-bad-checksum-file = the checksum published with it isn't valid, so nothing was installed
error-run-sha256sum = couldn't run sha256sum: { $error }
error-checksum-mismatch = the download doesn't match its checksum, so nothing was installed. It may have been damaged on the way: try again
# $app is an app's title and $version its version.
error-signature-missing = { $app } { $version } isn't signed, so nothing was installed. If it only just came out, try again in a few minutes
error-signature-bad = the download's signature didn't check out, so nothing was installed
error-install = couldn't install it: { $error }
error-start-installer = couldn't start its installer: { $error }
error-installer-timeout = its installer didn't finish in 5 minutes
error-disk-full = the disk is full, so it couldn't be installed
error-installer-failed = its installer stopped with an error
# $line is the installer's last line of output, untranslated.
error-installer-failed-said = its installer stopped with an error ({ $line })
error-unpack = couldn't unpack the download
error-unpack-full = couldn't unpack the download: the disk is full
# $line is the last line the unpacking program printed, untranslated.
error-unpack-said = couldn't unpack the download: { $line }
# Softcore's own files for the login screen, put under the home folder.
error-session-files = couldn't put the session's files in place
error-session-files-full = couldn't put the session's files in place: the disk is full
error-session-files-said = couldn't put the session's files in place: { $line }
# A copy of the app's files is kept before an update, to go back to if it fails.
error-backup-file = couldn't keep a copy of { $path } to go back to, so nothing was changed: { $error }
error-backup = couldn't keep a copy: { $error }

## Why one try at a download stopped, shown inside error-download-kept-stopping's parentheses.

retry-from-start = starting again from the beginning
# $code is an HTTP status code, like 503.
retry-server-answered = the server answered { $code }
# $got and $total are sizes already written out.
retry-wrong-size = it came to { $got } rather than { $total }

## After an install failed and the app was put back. $error is the error clause before it.

restore-nothing-left = { $error }. Nothing was left installed
# $detail is a file and the system's error.
restore-some-left = { $error }. Some of it is still there ({ $detail })
# $app is the app with the version it had, like "Rivet Files 0.7.0", or just its name.
restore-back = { $error }. { $app } is back as it was
restore-failed = { $error }. Putting { $app } back didn't work either ({ $detail }): install it again
# An install or update of $app that was cut off before it was over (the window closed by force, the power went). $version is the version that was going in.
interrupted-note = Installing { $app } { $version } didn't finish. Install it again to fix it.

## Installing a compositor (Softcore), which also goes on the login screen.

# A whole sentence's start; $reason is one of the refusal-* or session-* clauses.
error-unlisted = { $app } is installed, but it won't show at login yet: { $reason }
error-still-listed = { $app } is removed, but the login screen still lists it: { $reason }
# Clauses after "Softcore is installed, but it won't show at login yet: ".
refusal-declined = the password wasn't given
# $command is a command to type, like "sudo sh /path/to/script".
refusal-cant-ask = nothing here can ask for your password, so run { $command } in a terminal
session-write = couldn't write { $path }: { $error }
session-run = couldn't run { $program }: { $error }
session-folders = the system's folders couldn't be changed
# $detail is the system's own last line of output, untranslated.
session-folders-said = the system's folders couldn't be changed ({ $detail })
session-unchanged = the login screen's folder didn't change as it should have

## Joining names into a list: "libseat, libinput and libgbm". $rest is the names before the last, already joined with ", ".

list-and = { $rest } and { $last }

## The releases list from GitHub. Clauses after "Couldn't check for updates: ".

# A version as a person reads it, for a build made each night from the newest code. $commit is a short commit id like "abc1234"; $day is a date like "2026-11-27".
version-edge = edge build { $commit } from { $day }
# $error is the parser's error, untranslated.
releases-garbled-why = the releases list didn't make sense ({ $error })
releases-garbled = the releases list didn't make sense
# $message is GitHub's own message, in English.
github-said = GitHub said: { $message }
# Inside github-said, when GitHub's answer had no message.
github-not-a-list = not a list
# $repo is a repository like "rivetsoft/apps".
github-no-releases = GitHub has no releases for { $repo }
# $status is an HTTP status code; $message is GitHub's own message, in English.
github-answered-said = GitHub answered { $status }: { $message }
github-answered = GitHub answered { $status }; try again in a while
# GitHub allows 60 checks an hour from one computer.
github-limit-minute = GitHub's limit on checks from this computer is used up for now; try again in a minute
github-limit-minutes = GitHub's limit on checks from this computer is used up for now; try again in { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}
github-limit-hour = GitHub's limit on checks from this computer is used up for now; try again in an hour
github-limit-hours = GitHub's limit on checks from this computer is used up for now; try again in { $count ->
    [one] { $count } hour
   *[other] { $count } hours
}
error-read-file = couldn't read { $path }: { $error }

## A server couldn't be reached. Clauses after "Couldn't check for updates: " or "Couldn't install Rivet Files: ".
## $server says which one: github (GitHub), catalog (the catalog of apps), download (the server downloads come from), or anything else, written out in $what.

curl-offline = couldn't reach { $server ->
    [github] GitHub
    [catalog] the catalog
    [download] the download server
   *[other] { $what }
}: this computer seems to be offline
curl-refused = couldn't connect to { $server ->
    [github] GitHub
    [catalog] the catalog
    [download] the download server
   *[other] { $what }
}; try again in a while
curl-slow = { $server ->
    [github] GitHub
    [catalog] the catalog
    [download] the download server
   *[other] { $what }
} took too long to answer; try again in a while
curl-insecure = couldn't make a secure connection to { $server ->
    [github] GitHub
    [catalog] the catalog
    [download] the download server
   *[other] { $what }
}
curl-failed = couldn't reach { $server ->
    [github] GitHub
    [catalog] the catalog
    [download] the download server
   *[other] { $what }
}
# $detail is curl's own error, untranslated.
curl-failed-said = couldn't reach { $server ->
    [github] GitHub
    [catalog] the catalog
    [download] the download server
   *[other] { $what }
} ({ $detail })
no-curl = curl isn't installed, and { $program } needs it to download: install curl
no-curl-run = couldn't run curl: { $error }

## How long ago the list was checked, after "Checked ".

ago-now = just now
ago-minutes = { $count ->
    [one] { $count } minute ago
   *[other] { $count } minutes ago
}
ago-hours = { $count ->
    [one] { $count } hour ago
   *[other] { $count } hours ago
}
ago-days = { $count ->
    [one] { $count } day ago
   *[other] { $count } days ago
}

## Where an app that Rivet Manager didn't install came from, and why it's left alone.

# Shown after a version, like "0.7.0 (from Flatpak: /path)"; Rivet Manager also capitalizes it at the start of a line.
origin-flatpak = from Flatpak
origin-packages = from your system's packages
# $folder is a folder like /usr/local/bin.
origin-folder = in { $folder }
# Clauses after "Rivet Manager won't update it: " or "not installed here: ".
left-alone-flatpak = it came from Flatpak, so update it there
left-alone-packages = it came from your system's packages, so update it there
left-alone-folder = it was installed in { $folder } some other way, so { $program } leaves it as it is
# A clause. $path is a program file; $app is the app that program belongs to (Rivet Files' old "rivet" program).
error-name-taken = { $path } is { $app } from before its program was renamed, so nothing was installed. Update { $app } first, then try again
# A clause after "Couldn't open Rivet Files: ".
error-start = couldn't start it: { $error }
error-remove = couldn't remove { $path }: { $error }
# Shown in an app's row: this program is too old to install the app. $version is the oldest that can.
needs-client = Needs { $program } { $version } or newer
# Shown in an app's row: the installed version, $version, was pulled after it came out.
withdrawn = { $version } was withdrawn because of a problem

## Settings files written by Rivet Manager and rivet-tui. Clauses after "Couldn't save: ".

error-write = couldn't write { $path }: { $error }
error-pin-lock = couldn't make the lock for { $path }: { $error }

## The catalog: the list of apps Rivet Manager and rivet-tui fetch. Shown by `rivet-tui catalog` and in errors.

# $url is where it came from; $made is when it was made (a time stamp like 2026-12-22T07:00:00Z); $signed is yes or no; $count is how many apps it lists.
catalog-fetched-made = fetched from { $url } (made { $made }, { $signed ->
    [yes] signed
   *[no] unsigned
}), { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
catalog-fetched = fetched from { $url } ({ $signed ->
    [yes] signed
   *[no] unsigned
}), { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
catalog-built-in = the copy built into this program, { $count ->
    [one] { $count } app
   *[other] { $count } apps
}
# Clauses after "Couldn't fetch the catalog: ".
catalog-too-big = the catalog's address sent more than a catalog
# $status is an HTTP status code.
catalog-answered = the catalog's address answered { $status }
catalog-not-text = the catalog isn't text
catalog-sig-unfetched = the catalog's signature couldn't be fetched (it answered { $status })
catalog-sig-bad = the catalog's signature didn't check out, so it wasn't used
# $made and $kept are times, like 2026-12-22T07:00:00Z.
catalog-older = the catalog on offer was made at { $made }, before the one kept here ({ $kept }), so it wasn't used
catalog-cant-keep = couldn't keep the catalog in { $path }
# $format and $reads are the catalog's format numbers.
catalog-newer = the catalog is in a newer format ({ $format }) than { $program } reads ({ $reads })
# $detail is what was wrong, untranslated.
catalog-garbled = the catalog didn't make sense ({ $detail })
# A line under the app list, when a newer catalog needs a newer Rivet Manager or rivet-tui.
catalog-update-note = Update { $program } to see the latest apps
# The description of an app the catalog doesn't describe yet, found in the releases.
catalog-new-blurb = New in Rivetsoft's apps.

## The Doctor: what the installed apps do without on this computer. Rivet Manager's Doctor page and `rivet-tui doctor`.
## Each finding has a name (a program, a library or a short label), one line on what it adds or what's wrong, and a fix.

# A system named in doctor-unknown-package, for Debian and Ubuntu, which share package names.
doctor-system-debian = Debian or Ubuntu
# Under the install command on Fedora Silverblue and Kinoite.
doctor-after-ostree = Restart the computer afterward, for the new packages to be there.
# A fix. $what is a program or library, or a list from list-and.
doctor-install-with-manager = Install { $what } with your system's package manager.
# A fix. $system is like "Fedora" or "Debian or Ubuntu"; $what is a program or library.
doctor-unknown-package = Rivet doesn't know a { $system } package for { $what }: look for it in your system's software.
# Next to curl, tar and sha256sum when one is missing.
doctor-base-about = Nothing can be downloaded and installed without it
# A finding's name. $folder is where programs are installed, like ~/.local/bin.
doctor-path-what = { $folder } on PATH
doctor-path-here = The apps start by name in a terminal
doctor-path-missing = The apps open from the launcher, but not by name in a terminal
doctor-path-fix = Add { $folder } to PATH in your shell's startup file, then open a new terminal.
# Next to a system library (libxkbcommon, OpenGL).
doctor-library-about = The apps' windows won't open without it
# A finding's name. $app is a compositor, like Softcore.
doctor-login-what = { $app } on the login screen
# A finding's name: the copy of the compositor this session started from.
doctor-running-what = The { $app } running now
doctor-sign-out = Sign out and back in.
doctor-remove-package = Remove the package that installed { $app } for everyone to sign in to this one.
doctor-login-bypassed = The login screen starts another copy of { $app }, not the one installed here
doctor-login-listed = You can choose { $app } when you sign in
doctor-login-missing = The login screen doesn't list { $app }, so you can't sign in to it
doctor-login-changed = The login screen lists { $app }, but can't start it as it is
# $program is a program's file, like ~/.local/bin/softcore; $ours is the version installed (or its file).
doctor-session-runs-other = Your { $app } session runs { $program }, not the installed { $ours }
doctor-session-runs-other-version = Your { $app } session runs { $program } { $version }, not the installed { $ours }
# $program is the program the session started from; $version and $installed are versions.
doctor-running-other = This session runs { $program } { $version }, not the installed { $installed }, until you sign in again
# A finding's name: Rivet Files as the Open and Save window every app uses.
doctor-picker-what = Rivet Files as the file picker
doctor-picker-broken = Rivet Files is set as the Open and Save window, but other apps can't reach it
doctor-picker-here = Other apps open and save files with Rivet Files
doctor-picker-fix = Install Rivet Files again, or turn its file picker off.
# A finding's name: the panel area where apps show tray icons.
doctor-tray-what = A tray
doctor-tray-here = Rivet Manager's icon shows there
doctor-tray-missing = Nothing on this desktop shows tray icons, so Rivet Manager's icon is hidden
doctor-tray-fix = Rivet Shell and KDE show tray icons; on GNOME, the AppIndicator extension does.
# A finding's name, shown when the person's language or locale is Chinese, Japanese or Korean.
doctor-cjk-what = Chinese, Japanese and Korean fonts
doctor-cjk-here = Apps show Chinese, Japanese and Korean text
doctor-cjk-missing = Without them, Chinese, Japanese and Korean text shows as empty boxes
# The heading over the findings for the computer as a whole, before each app's.
doctor-computer = This computer
# $libraries is a list of library files, like "libseat.so.1".
doctor-wont-start = { $app } won't start without it
doctor-install-package-with = Install the package that has { $libraries } with your system's package manager.
# A finding's name: whether the app is listed among the apps to open.
doctor-launcher-what = In the app launcher
doctor-launcher-about = { $app } isn't in your app launcher
# $command is a command to type, like "~/.local/bin/rivet-files --install-desktop-entry".
doctor-launcher-fix = Run { $command }, or install it again.
# A finding's name: the keyring (password store) on the desktop, which apps keep passwords in.
doctor-keyring = A keyring

## What a missing program or library adds to an app: a short phrase with no period, beside the program's name in the Doctor.
## Ids are doctor-gives-APP-PROGRAM.

# Rivet Files, with ffmpeg.
doctor-gives-files-ffmpeg = Video thumbnails and previews, and Convert for pictures, video and audio
# Rivet Files, with 7-Zip. 7z and rar are archive types.
doctor-gives-files-7-zip = Making 7z archives, and opening rar, iso and other archives
# Rivet Files, with zip.
doctor-gives-files-zip = Making zip archives
# Rivet Files, with xz.
doctor-gives-files-xz = Making tar.xz archives
# Rivet Files, with zstd.
doctor-gives-files-zstd = Making tar.zst archives
# Rivet Edit, with git.
doctor-gives-edit-git = The Git panel: changes, commits and branches
# Rivet FTP, with sftp.
doctor-gives-ftp-sftp = SFTP connections
# Rivet FTP, with secret-tool.
doctor-gives-ftp-secret-tool = Remembering connection passwords
# Rivet FTP, with a keyring.
doctor-gives-ftp-a-keyring = Remembering connection passwords
# Rivet Snip, with grim.
doctor-gives-snip-grim = Taking the screenshot itself on Sway, Hyprland, niri and Softcore
# Rivet Snip, with wl-clipboard.
doctor-gives-snip-wl-clipboard = A copied picture stays on the clipboard after the window closes
# Rivet Color, with grim. The loupe is the magnifier that follows the pointer.
doctor-gives-color-grim = Its own picker with a loupe, on Sway, Hyprland, niri and Softcore
# Rivet Color, with wl-clipboard.
doctor-gives-color-wl-clipboard = Copying colors
# Rivet Vice (the archive manager), with 7-Zip.
doctor-gives-vice-7-zip = Opening and making 7z archives, and opening rar, iso and other archives
# Rivet Vice, with zip.
doctor-gives-vice-zip = Making zip archives and adding to them
# Rivet Vice, with xz.
doctor-gives-vice-xz = Making tar.xz archives
# Rivet Vice, with zstd.
doctor-gives-vice-zstd = Making tar.zst archives
# Rivet Cinema (the video player), with libmpv.
doctor-gives-cinema-libmpv = Playing anything: Rivet Cinema plays through it
# Rivet Cinema, with ffmpeg. The seek bar is the bar for moving through a video.
doctor-gives-cinema-ffmpeg = Frames on the seek bar
# Rivet Calendar, with curl.
doctor-gives-calendar-curl = Subscribed calendars and online accounts
# Rivet Calendar, with secret-tool.
doctor-gives-calendar-secret-tool = Staying signed in to online calendars
# Rivet Calendar, with a keyring.
doctor-gives-calendar-a-keyring = Staying signed in to online calendars
# Rivet Long Shot (the picture viewer), with libheif.
doctor-gives-longshot-libheif = Opening HEIC and AVIF pictures
# Rivet Long Shot, with libjxl.
doctor-gives-longshot-libjxl = Opening JPEG XL pictures
# Rivet Long Shot, with wl-clipboard.
doctor-gives-longshot-wl-clipboard = Copying pictures
# Rivet Reader, with PDFium.
doctor-gives-reader-pdfium = Opening PDFs
# Rivet Greeter (the login screen), with greetd.
doctor-gives-greeter-greetd = Showing the login screen at all
# Rivet Greeter, with cage.
doctor-gives-greeter-cage = Something to show the login screen in: cage, Sway or Softcore
# Rivet Mail, with curl.
doctor-gives-mail-curl = Signing in to Google and Microsoft accounts
# Rivet Mail, with secret-tool.
doctor-gives-mail-secret-tool = Staying signed in to your accounts
# Rivet Mail, with a keyring.
doctor-gives-mail-a-keyring = Staying signed in to your accounts
# Riveting, with podman. A Rivet is one of Riveting's AI helpers.
doctor-gives-riveting-podman = A computer of its own for each Rivet
# Riveting, with secret-tool.
doctor-gives-riveting-secret-tool = Remembering API keys
# Riveting, with a keyring.
doctor-gives-riveting-a-keyring = Remembering API keys
# rivet-tui, with git. "rivet-tui build" is a command.
doctor-gives-tui-git = Building apps from source with rivet-tui build
# Rivet Shell, with matugen.
doctor-gives-shell-matugen = Desktop colors from your wallpaper
# Rivet Shell, with playerctl.
doctor-gives-shell-playerctl = Music controls on the panel and the lock screen
# Rivet Shell, with WirePlumber.
doctor-gives-shell-wireplumber = Volume
# Rivet Shell, with pactl. Settings is Rivet Shell's settings window.
doctor-gives-shell-pactl = Choosing sound devices in Settings
# Rivet Shell, with pw-record.
doctor-gives-shell-pw-record = The music visualizer
# Rivet Shell, with brightnessctl.
doctor-gives-shell-brightnessctl = Screen brightness
# Rivet Shell, with NetworkManager.
doctor-gives-shell-networkmanager = Wi-Fi and network settings
# Rivet Shell, with BlueZ.
doctor-gives-shell-bluez = Bluetooth
# Rivet Shell, with power-profiles-daemon.
doctor-gives-shell-power-profiles-daemon = Power modes

## A build from source (rivet-tui build) stopped because something isn't installed. $command is the install command.

build-needs-compiler-command = Building needs a C compiler: { $command }
build-needs-compiler = Building needs a C compiler. Install it from your system's packages.
# $tool is a program, like pkg-config.
build-needs-tool-command = Building needs { $tool }: { $command }
build-needs-tool = Building needs { $tool }. Install it from your system's packages.
# $library is a library's name, like xkbcommon.
build-needs-files-command = Building needs the development files for { $library }: { $command }
build-needs-files = Building needs the development files for { $library }. Install them from your system's packages.

## Building from source. Stages show on a progress bar; the errors are clauses after
## "Couldn't build Rivet Files: " (lowercase, no period).

stage-building = Building from source…
# $done and $total count crates, Rust's packages.
stage-building-of = Building… { $done } of { $total }
stage-waiting = Waiting for another build…
# Two installs run at a time (Update All starts one for every app): the others show this until one is over.
stage-queued = Waiting for its turn…
build-cancelled = the build was canceled
build-needs-git = building from source needs git: install it, then try again
build-needs-rust = building from source needs Rust's cargo: install it from rustup.rs, then try again
build-start = couldn't start the build: { $error }
# $url is where the source comes from.
build-no-source = couldn't get the source from { $url }
# $reference is a branch, tag or commit; $repo is the GitHub repository.
build-no-ref = { $reference } isn't a branch, tag or commit of { $repo }
# $commit is a short commit id.
build-failed = { $app } didn't build from { $reference } ({ $commit })
build-session-files = it built, but { $app } couldn't put the session's files in place
# Another build (Rivet Manager's or rivet-tui's) has the shared source folder.
build-busy = another build is using the source right now; try again when it's done
# In a terminal, where cargo's output is printed above this line.
build-failed-above = { $app } didn't build from { $reference } ({ $commit }); the lines above say why
build-doesnt-start = it built, but { $path } doesn't start
# $got and $want are versions, such as 0.7.0.
build-wrong-version = it built, but the program says it's { $got } rather than { $want }
build-needs-newer-rust = building from source needs Rust { $version } or newer: update it, then try again

## System updates: the computer's own packages (pacman, PackageKit, pkg) and Flatpak apps, which
## Rivet Manager and rivet-tui update on Rivet Mixtape, and elsewhere when the person turns it on.

# One line under the System view's title. $size is a size like "240 MB".
system-summary-size = { $count ->
    [one] 1 update, { $size } to download
   *[other] { $count } updates, { $size } to download
}
# The same when the package manager doesn't say sizes.
system-summary = { $count ->
    [one] 1 update
   *[other] { $count } updates
}
system-up-to-date = The system is up to date.
# Progress lines while the system updates. A keyring holds the keys packages are signed with.
system-step-keyring = Updating the keyring first…
system-step-packages = Updating the system…
system-step-flatpak = Updating Flatpak apps…
# Shown before the update, when a new kernel is among the packages.
system-reboot-ahead-kernel = This update has a new kernel. Restart when it's done.
# Shown before the update, when it changes parts everything runs on (the C library, systemd, graphics drivers).
system-reboot-ahead-core = This update changes core parts of the system. Restart when it's done.
# Shown after the update.
system-reboot-kernel = Restart to use the new kernel.
system-reboot-core = Restart to finish the update.
# $program is Snapper or Timeshift, which keep snapshots of the system to go back to.
system-snapshots = { $program } keeps snapshots here. If this update goes wrong, go back to one from before it.
# After an update. pacman leaves a package's new settings file beside one the person changed, named with .pacnew. $files is their paths, separated by commas.
system-pacnew = { $count ->
    [one] A settings file you changed has a new version beside it to merge: { $files }
   *[other] { $count } settings files you changed have new versions beside them to merge: { $files }
}
# $program is another package manager that is running now, like "pamac".
system-locked-by = { $program } is using the package manager. Try again when it's done.
# The package manager's lock file is there but nothing is using it. $command is a command to type.
system-lock-stale = A package manager left its lock behind. If nothing is installing, run { $command } in a terminal, then try again.
system-declined = The password wasn't given, so nothing was updated.
# A keyring was among the updates, so the password is asked for twice, and the second time it wasn't given. $command is a command to type, like "sudo pacman -Syu".
system-declined-partway = Only the keyring was updated, because the second password wasn't given. Run { $command } in a terminal to finish the rest.
# $program is "Rivet Manager" or "rivet-tui"; $command is a command to type, like "sudo pacman -Syu".
system-cant-ask = { $program } can't ask for your password here. Run { $command } in a terminal.
# $detail is the package manager's own last line; $command finishes the update by hand.
system-failed = The update stopped: { $detail }. Run { $command } in a terminal to finish it.
system-failed-plain = The update stopped. Run { $command } in a terminal to see why.
# The system's packages updated but Flatpak's apps didn't. $detail is Flatpak's own last line.
system-flatpak-failed = Flatpak apps didn't update: { $detail }
# $command is a command to type.
system-restart-failed = Couldn't restart from here. Run { $command } in a terminal.
# Clauses after "Couldn't look for system updates: " (lowercase, no period).
system-missing-program = { $program } isn't installed
system-no-repos = pacman lists no repositories
# $repo is a repository's name, like "extra".
system-download-failed = couldn't download the package list of { $repo }
# $program is a program's name; $error is the system's own error text.
system-run = couldn't run { $program }: { $error }
system-run-failed = { $program } didn't say why
error-no-program = couldn't find this program
