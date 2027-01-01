#!/bin/sh
# lists.sh PKGDIR DIR: GNOME's and Cinnamon's list of wallpapers, and KDE Plasma's wallpaper
# packages, each pointing at the pictures in DIR (as the Fedora spec writes them).
set -eu
B=$1 DIR=$2
install -dm755 "$B/usr/share/gnome-background-properties"
{
  echo '<?xml version="1.0" encoding="UTF-8"?>'
  echo '<!DOCTYPE wallpapers SYSTEM "gnome-wp-list.dtd">'
  echo '<wallpapers>'
  for p in dusk:Dusk "rivet-dusk:Rivet at Dusk"; do
    printf '  <wallpaper deleted="false">\n    <name>%s</name>\n    <filename>%s/%s.png</filename>\n    <options>zoom</options>\n  </wallpaper>\n' "${p#*:}" "$DIR" "${p%%:*}"
  done
  echo '</wallpapers>'
} > "$B/usr/share/gnome-background-properties/rivet.xml"
for p in dusk:Rivet-Dusk:Dusk "rivet-dusk:Rivet-at-Dusk:Rivet at Dusk"; do
  file=${p%%:*}; rest=${p#*:}; id=${rest%%:*}; name=${rest#*:}
  install -dm755 "$B/usr/share/wallpapers/$id/contents/images"
  ln -s "$DIR/$file.png" "$B/usr/share/wallpapers/$id/contents/images/3840x2160.png"
  printf '{\n  "KPlugin": {\n    "Authors": [{ "Name": "Rivetsoft" }],\n    "Id": "%s",\n    "License": "MIT OR Apache-2.0",\n    "Name": "%s"\n  }\n}\n' "$id" "$name" > "$B/usr/share/wallpapers/$id/metadata.json"
done
