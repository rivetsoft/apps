# The whole Rivetsoft desktop in one package, as packaging/arch/rivet-desktop is on Arch:
# Softcore, Rivet Shell, Rivet Greeter, Rivet Lockbox and every app that isn't held, and the
# Rivetsoft session the login screen lists. Written by hand: utilities/rivet-dev fedora-check
# checks Requires against utilities/lib/apps.sh, so when an app is released for the first time
# or held, change the list and raise Version.
# rivet-files: packaging/arch/rivet-desktop
Name:           rivetsoft-desktop
Version:        1.4.2
Release:        1%{?dist}
Summary:        The Rivetsoft desktop: Softcore, Rivet Shell, Rivet Greeter and Rivetsoft's apps
License:        MIT OR Apache-2.0
URL:            https://github.com/rivetsoft/apps
Source0:        rivetsoft.desktop
Source1:        rivetsoft-session
Source2:        rivetsoft-mimeapps.list
Source3:        xdg-terminals.list
Source4:        greetd.toml
Source5:        LICENSE-MIT
Source6:        LICENSE-APACHE
BuildArch:      noarch
# Arch's name for it.
Provides:       rivet-desktop = %{version}-%{release}

# The desktop.
Requires:       softcore
Requires:       rivet-shell
Requires:       rivet-greeter
Requires:       greetd
Requires:       rivet-wallpapers
# Saved passwords: the Secret Service, unlocked at login (docs/keyring.md).
Requires:       rivet-lockbox
# The apps.
Requires:       rivet-files
Requires:       rivet-notes
Requires:       rivet-edit
Requires:       rivet-terminal
Requires:       rivet-ftp
Requires:       rivet-snip
Requires:       rivet-vice
Requires:       rivet-calendar
Requires:       rivet-color
Requires:       rivet-fetch
Requires:       rivet-longshot
Requires:       rivet-reader
Requires:       rivet-cinema
Requires:       rivet-manager
Requires:       rivet-tui
Requires:       rivet-build
# Rivetsoft's interface font, and the portal apps open files, share screens and ask through.
# Its backends are Softcore's, Rivet Shell's and Rivet Files' (docs/portal.md).
Requires:       google-noto-sans-fonts
Requires:       xdg-desktop-portal

# What a desktop has, which dnf installs unless asked not to.
Recommends:     pipewire
Recommends:     wireplumber
Recommends:     pipewire-pulseaudio
Recommends:     pulseaudio-utils
Recommends:     xwayland-satellite
Recommends:     NetworkManager
Recommends:     bluez
Recommends:     upower
Recommends:     power-profiles-daemon
Recommends:     polkit
Recommends:     wl-clipboard
Recommends:     playerctl
Suggests:       grim
Suggests:       slurp
Suggests:       udisks2
Suggests:       cage
# openSUSE Tumbleweed's names for the rest (docs/obs.md).
%if 0%{?suse_version}
Recommends:     google-noto-coloremoji-fonts
Suggests:       ffmpeg
Suggests:       libheif1
Suggests:       libjxl-tools
%else
Recommends:     google-noto-color-emoji-fonts
Suggests:       matugen
Suggests:       ffmpeg-free
Suggests:       libheif
Suggests:       libjxl
%endif

%description
The Rivetsoft desktop in one package: Softcore, Rivet Shell, Rivet Greeter, Rivet Lockbox and
Rivetsoft's apps, and the Rivetsoft session for the login screen.

%prep
%setup -q -c -T
cp -p %{SOURCE0} %{SOURCE1} %{SOURCE2} %{SOURCE3} %{SOURCE4} %{SOURCE5} %{SOURCE6} .
# greetd runs its login screen as the greetd account on Fedora; openSUSE's is greeter, as Arch's.
%if 0%{?suse_version}
sed -i -e 's#(docs/arch.md)#(docs/obs.md)#' greetd.toml
grep -q '^user = "greeter"$' greetd.toml
%else
sed -i -e 's/^user = "greeter"$/user = "greetd"/' -e 's#(docs/arch.md)#(docs/fedora.md)#' greetd.toml
grep -q '^user = "greetd"$' greetd.toml
%endif

%install
# The Rivetsoft session: its entry on the login screen, and the launcher that starts Softcore
# as the Rivetsoft desktop (XDG_CURRENT_DESKTOP=Rivetsoft:softcore).
install -Dpm644 rivetsoft.desktop -t %{buildroot}%{_datadir}/wayland-sessions
install -Dpm755 rivetsoft-session -t %{buildroot}%{_bindir}
# Rivet's apps open what they're made for in the Rivetsoft desktop, until someone chooses
# otherwise.
install -Dpm644 rivetsoft-mimeapps.list -t %{buildroot}%{_datadir}/applications
install -Dpm644 xdg-terminals.list -t %{buildroot}%{_sysconfdir}/xdg
# greetd's settings for Rivet Greeter, as an example: /etc/greetd/config.toml is greetd's.
install -Dpm644 greetd.toml -t %{buildroot}%{_datadir}/rivetsoft-desktop

%files
%license LICENSE-MIT LICENSE-APACHE
%{_bindir}/rivetsoft-session
%dir %{_datadir}/wayland-sessions
%{_datadir}/wayland-sessions/rivetsoft.desktop
%{_datadir}/applications/rivetsoft-mimeapps.list
%config(noreplace) %{_sysconfdir}/xdg/xdg-terminals.list
%{_datadir}/rivetsoft-desktop

%changelog
* Sat Jan 02 2027 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 1.4.2-1
- Recommend pipewire-pulseaudio and pulseaudio-utils (sound devices) and upower (the battery's
  time left)

* Sat Jan 02 2027 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 1.4.1-1
- rivet-tui and rivet-build, the new names of rivetctl and rivet-cli

* Thu Dec 31 2026 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 1.4.0-1
- The Rivetsoft desktop, as packaging/arch/rivet-desktop 1.4.0
