# Rivet's wallpapers, drawn in docs/mascot/wallpaper.py. Written by hand, like packaging/arch's:
# raise Version when a picture changes, or COPR keeps the package it has.
# rivet-files: packaging/arch/rivet-wallpapers
Name:           rivet-wallpapers
Version:        1.0.0
Release:        1%{?dist}
Summary:        Rivetsoft's wallpapers: a retro dusk, with and without Rivet
License:        MIT OR Apache-2.0
URL:            https://github.com/rivetsoft/apps
Source0:        dusk.svg
Source1:        rivet-dusk.svg
Source2:        LICENSE-MIT
Source3:        LICENSE-APACHE
BuildArch:      noarch
%if 0%{?suse_version}
BuildRequires:  rsvg-convert
%else
BuildRequires:  librsvg2-tools
%endif

%description
Rivetsoft's wallpapers: a retro dusk, with and without Rivet, for Rivet Shell, Rivet Greeter,
GNOME, Cinnamon and KDE Plasma. Dusk is the one Rivet Shell and Rivet Greeter show until
another is chosen.

%prep
%setup -q -c -T
cp -p %{SOURCE0} %{SOURCE1} %{SOURCE2} %{SOURCE3} .

%build
for p in dusk rivet-dusk; do
  rsvg-convert -w 3840 -h 2160 $p.svg -o $p.png
done

%install
dir=%{_datadir}/backgrounds/rivet
install -Dpm644 dusk.png rivet-dusk.png -t %{buildroot}$dir
# GNOME's and Cinnamon's lists of wallpapers.
{
  echo '<?xml version="1.0" encoding="UTF-8"?>'
  echo '<!DOCTYPE wallpapers SYSTEM "gnome-wp-list.dtd">'
  echo '<wallpapers>'
  for p in dusk:Dusk "rivet-dusk:Rivet at Dusk"; do
    printf '  <wallpaper deleted="false">\n    <name>%%s</name>\n    <filename>%%s/%%s.png</filename>\n    <options>zoom</options>\n  </wallpaper>\n' "${p#*:}" "$dir" "${p%%%%:*}"
  done
  echo '</wallpapers>'
} > rivet.xml
install -Dpm644 rivet.xml -t %{buildroot}%{_datadir}/gnome-background-properties
# KDE Plasma's wallpaper packages, each pointing at the picture above.
for p in dusk:Rivet-Dusk:Dusk "rivet-dusk:Rivet-at-Dusk:Rivet at Dusk"; do
  file=${p%%%%:*}; rest=${p#*:}; id=${rest%%%%:*}; name=${rest#*:}
  install -dm755 %{buildroot}%{_datadir}/wallpapers/$id/contents/images
  ln -s $dir/$file.png %{buildroot}%{_datadir}/wallpapers/$id/contents/images/3840x2160.png
  printf '{\n  "KPlugin": {\n    "Authors": [{ "Name": "Rivetsoft" }],\n    "Id": "%%s",\n    "License": "MIT OR Apache-2.0",\n    "Name": "%%s"\n  }\n}\n' "$id" "$name" > %{buildroot}%{_datadir}/wallpapers/$id/metadata.json
done

%files
%license LICENSE-MIT LICENSE-APACHE
%dir %{_datadir}/backgrounds
%dir %{_datadir}/gnome-background-properties
%dir %{_datadir}/wallpapers
%{_datadir}/backgrounds/rivet
%{_datadir}/gnome-background-properties/rivet.xml
%{_datadir}/wallpapers/Rivet-Dusk
%{_datadir}/wallpapers/Rivet-at-Dusk

%changelog
* Thu Dec 31 2026 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 1.0.0-1
- Rivetsoft's wallpapers, as in packaging/arch/rivet-wallpapers
