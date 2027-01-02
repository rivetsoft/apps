# Changelog

## 0.16.0

- **Tools for AI assistants.** An AI app can see the volume, brightness, network, battery and current track or video, and read your notifications. It can change the volume, brightness and wallpaper, control what is playing, turn Do Not Disturb, night light and keep awake on or off, and lock the screen. A change asks you first. So does reading notifications, since they can show sign-in codes. The new AI Tools page in Settings has a switch for each tool. The command is `rivet-shell mcp`.
- **One line for the AI tools in Rivetsoft's apps.** `rivet-shell mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Settings copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.
- `rivet-shell msg dnd`, `night-light` and `keep-awake` take `on` or `off` too, and so does `volume mute`.
- **Brightness works without extra tools.** The slider, the brightness keys and scrolling on the panel no longer need `brightnessctl` installed. Where a screen's brightness can't be changed, the slider is hidden instead of doing nothing.

## 0.15.1

- Settings: the sidebar's Rivet group is now called Rivetsoft.
- Zoom works on Hyprland 0.57 and later: `rivet-shell msg zoom` did nothing there. If Hyprland refuses the zoom, the command now says so.

## 0.15.0

- **Input sources on the panel.** The new Input Source item shows what the keyboard types with: fcitx5's or IBus's input method (拼, あ, 한), or the keyboard layout on Softcore. Click for the next one, right-click for the one before. It hides while there is only one.
- Settings' Keyboard page has an Input methods card: it says whether fcitx5 or IBus is installed and running, opens its setup window, and, on Softcore, starts it with the session so X11 apps can use it too.
- The on-screen keyboard no longer gets in the way of fcitx5 or IBus while one runs or is set to start: Chinese, Japanese and Korean typing keeps working, and the keyboard comes up from its panel item or Mod+Alt+K.
- **Touchscreens.** The panels, dock, launcher, quick settings, notifications, power dialog and Start Menu work by touch: tap to click, long-press for the right-click menu, drag to scroll.
- **The on-screen keyboard types with two thumbs.** Each finger gets its own key, in the order they land, so fast typing doesn't drop or swap letters. A held key still repeats.
- Swipe a notification to the side to dismiss it, on the screen or in the list. It works with the pointer too.
- Settings' Pen & Touch page sets which display the tablet covers and what the pen's buttons click as. The edge swipes are under Gestures on the Softcore page.
- Settings: a Keys row's Change, Reset and Cancel wrap onto a second line in a narrow window instead of running off the card.
- **The lock screen takes taps.** Tap the power buttons or the player, or tap another display to move the lock screen there.
- The power dialog shows the time in 12- or 24-hour format, matching your panel's clock.
- On Settings' Advanced page, volume, brightness, music and wallpaper each get their own rows under Keys, so you can give any of them keys of your own.
- In Aged Beige, what the pointer is on shows again: a tab's close button and the rows of pop-up lists and side panels were drawn in the window's own color under the pointer, so nothing stood out.
- In Aged Beige, the search field is sunk into the window like the style's other fields, where it was a flat box with a soft shadow.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- Get Plugins shows each plugin's cover beside it. Covers are kept on your computer for a week, so they still show offline.
- Settings → Plugins is calmer: each plugin's own settings fold away behind a Settings toggle on its row, Add to Panel and View Source are quieter, and Remove is a trash can that asks before it removes the plugin.
- **Even icons in Settings.** The icons for Desktop, Printers and Accessibility were drawn with a heavier line than the other pages' icons, in every style. They use the same line now, and Desktop shows the overview it sets up instead of a monitor.
- In the Modern style, Settings' sidebar shows each page's symbol in white on a small colored tile. The colors come from your accent, and pages in the same group share a hue. In the Glass style, the symbols sit in a see-through bubble, in the sidebar and on the All Settings page.
- **From Rivetsoft.** The About page in Settings now says who the app is from.
- **Aged Beige no longer forgets what year it is.** The launcher, menus, panels and lock screen show up in your style and colors from the first frame, instead of blinking dark for one frame first. Every style had the blink; light ones showed it most.
- **Asks in its own windows.** When an app needs you to pick an app to open a file, allow something, share your name and picture, or add it to your apps, Rivet Shell now asks you in its own dialog, in your style.
- **Prints for other apps too.** Apps that print through the desktop get Rivet Shell's print dialog: choose the printer, copies, pages, paper, orientation, color and two-sided printing, and the job goes to the printers on Settings' Printers page.
- **Date & Time** has its own Settings page: 24-hour or 12-hour clock, how the date shows, the time, set automatically or by hand, and the time zone, which can follow where you are.
- **Region & Language** has its own Settings page: your language and formats, and the whole computer's.
- The clock on the desktop and in the overview now follows your 24-hour or 12-hour choice.
- **Your account** on Settings' Profile page: change your name and your password.
- Administrators can add and remove users, and make other users administrators, on the same page.
- **Notifications and mail from sandboxed apps.** Notifications that apps send through the desktop show as Rivet Shell's notifications, buttons included, and an app's "send by email" opens a new message in your default mail app.
- **Passwords, kept by Rivet Lockbox.** With Rivetsoft's keyring installed, the shell asks for its password in the same dialog as an administrator's, the lock screen unlocks it with your login password, and Settings' new Passwords page shows what apps saved: search them, copy one (it leaves the clipboard after 30 seconds), delete one, change the keyring's password, and choose when it locks. Early alpha, like Rivet Lockbox itself.
- **Input has its own pages in Settings:** Keyboard, Mouse, Touchpad, and Pen & Touch. Each one shows when your desktop and your devices can use it.
- Pick keyboard layouts from a searchable list, put them in order and choose how to switch between them, instead of typing their short names.
- Caps Lock and the Compose key are plain choices, and there's a box to try out key repeat.
- The keyboard, touchpad and input method settings moved here from the Desktop page.
- **See what apps may do.** Settings' new Privacy page shows what you've let apps do, like taking screenshots or using the camera, and can make any of them ask again. It also lists the web apps and shortcuts other apps added to your launcher, so you can remove them. The Notifications page turns each app's notifications on or off, and "Open with" can make your pick the default for that kind of file.
- Settings has a Startup Apps page: see what opens when you sign in, turn entries off, add an app or a command, and remove your own.
- Settings has a Login Screen page when Rivet Greeter is installed: set it up, keep it in your wallpaper and colors, choose the desktop it offers, sign in automatically and choose who it lists.
- Settings has an Updates page when Rivet Manager is installed: system and Flatpak updates, the tray and how often it looks, and which versions of the apps you get.
- With an older Softcore, Settings no longer shows empty cards on the Mouse, Touchpad and Pen & Touch pages. A page with nothing to set is left out.
- Works in the Rivetsoft desktop's session (`XDG_CURRENT_DESKTOP=Rivetsoft:softcore`) as it does under Softcore, and the Login Screen page signs you in to Rivetsoft when you haven't picked a desktop.
- **Rivetsoft's apps.** Settings now calls the whole set of apps by that name.
- The empty Online Accounts page now reads the same wherever it shows.

## 0.14.0

A Start Menu for people who'd rather click, a power dialog with second thoughts built in, a launcher that finds your files, an on-screen keyboard and a new Accessibility page.

- `rivet-shell msg zoom in|out|off|toggle` zooms the screen: Softcore's magnifier, or Hyprland's zoom. Other compositors have none, and nothing happens.
- With a screen reader, lists, sliders and fields in Settings read with the label beside them, and the Copy buttons next to commands read as buttons.
- With a screen reader, the previews in Settings are skipped like pictures, instead of reading as a second panel full of buttons.
- A new Accessibility page in Settings: High contrast, a text size for the Rivet apps (up to twice the size) and Reduce motion. Running apps change at once.
- With high contrast on, backgrounds are plain black or white and the accent is darkened or lightened until it reads against them, in every style.
- With a screen reader, Softcore's settings read by their names in Settings, such as Sticky keys, not by their keys, such as sticky_keys.
- Settings has a Printers page: see each printer's state and queue, pause or cancel jobs, set the default, print a test page, and add or remove printers. It works with CUPS.
- **A Start Menu**, for anyone who'd rather click than type: turn it on from Settings' Plugins page and its button goes at the start of the panel. It has a search box you type into right away, your pinned apps in a grid (drag to reorder, right-click to pin or unpin), All Apps by category or A to Z, your recent files, your name and picture, and Lock, Suspend, Log Out, Restart and Shut Down. On Softcore it can open when you tap Super on its own. It's drawn in Modern, Retro, Glass and Aged Beige, and works from the keyboard and with a screen reader.
- Plugins can do more (Shell plugin API 2): open a popup of their own at the panel's edge, put entries in app menus, the App Menu's Rivet menu and the power menu, and, with the permissions they list, ask the shell for the apps, recent files, the person's name and picture, pins, launching and power actions. Older plugins work as before, and one made for a newer shell says so in Settings instead of running. `rivet-shell msg plugin ID` opens or closes a plugin's popup.
- A plugin that never stops printing no longer fills the shell's memory: an answer or a line over 1 MB is dropped.
- A program that opens the shell's command socket and sends nothing no longer keeps `rivet-shell msg` and its key bindings waiting.
- A plugin's notification that starts with a dash is shown as written.
- **An on-screen keyboard.** Turn it on from Settings' Accessibility page. It types into whatever window has the keyboard, with the keys of your own layout (German, French, Spanish or any other), Shift and Caps Lock, a symbols page with the function keys, arrows, and Ctrl, Alt, Super and AltGr that hold for the next key. A held key repeats.
- The keyboard comes up when a text field is ready for typing, where the compositor says so, and from the new Keyboard panel item, `rivet-shell msg osk` or Mod+Alt+K on Softcore. It docks along the bottom or floats where you drag it, in five sizes.
- Dwell typing: rest the pointer on a key and it types, with no button to press.
- A screen reader reads each key by name and can press it. It works with the pointer for now; touch comes later.
- The power menu has a new dialog in the middle of the screen, with your picture and name, a line about what each action does, and a letter key for each. Every style draws its own: Aged Beige brings back the shut-down dialogs of its years.
- Restart and Shut Down count down from 30 seconds, so you can take back a slip. Log Out asks first.
- On a new setup, the power menu opens as the dialog instead of the large grid. The list and the row are still there under the Power item's settings.
- Settings' Simple view leaves out the commands to bind to keys (on Notifications, Launcher, Desktop and Idle & Lock); Advanced still has them, and search opens them there.
- Settings: the Applications page is now App Colors, and Import / Export sits with Burrow Bubble under Rivet.
- Settings: in Simple, Colors says "Make colors from the wallpaper" without naming matugen, and hides the button that adds Rivet's colors to matugen once they've been added.
- Settings: choosing the Modern style no longer shows Retro's description under it.
- Settings: at larger text sizes, the home screen's tiles grow with the text instead of running names into the symbols and headings.
- Settings: in Simple, Dynamic icons shows the shape only; finish, tile color, app icons and folders are under Advanced.
- **Login screen folder.** Rivet Shell no longer writes your wallpaper and look through a link someone else left under your name in `/var/lib/rivet-greeter`.
- Settings' Accessibility page has its icon on the home page and in the sidebar.
- In a narrow Settings window, the Text size choices go onto a second row instead of off the edge, and at a bigger text size the page title keeps to one line with Simple and Advanced above it.
- With a screen reader, the Settings window is called by its title, High contrast, Reduce motion and the other switches are one Tab stop each, and each Softcore setting's mark says which setting it goes to.
- Settings: System User is now Profile, and the Widgets page has a button that opens the weather's place there.
- Settings under Softcore: the Keys cards show the keys Softcore already has (Super+Space for the launcher) in place of commands to bind.
- Settings: App Colors keeps terminals and editors in one card, moves btop and the Discord clients to Other apps, and calls Qt apps "Apps built with Qt".
- Settings: a pinned app that isn't installed shows its name, and a Rivet app has Install in Rivet Manager beside it.
- Settings: About links to the docs and to reporting a problem, and shows Softcore's version and the system's.
- Settings: Import / Export calls what it saves a "setup", now that Profile is the page with your picture. The files are the same.
- Settings: Import / Export has a button to the Burrow Bubble page when this computer isn't paired.
- Settings: search finds Profile by "system user" and App Colors by "applications", and finds the Discord clients and btop under Other apps.
- Settings: an empty Plugins page points to Get Plugins.
- Settings, Network: Details on a wired or saved Wi-Fi connection sets IPv4 and IPv6 to automatic or manual addresses, DNS servers, the proxy, whether it connects automatically and whether it's metered.
- Settings, Network: Join Another Network joins a hidden network or a WPA2 or WPA3 Enterprise one (PEAP, TTLS, or TLS with a certificate), Share shows a saved network as a QR code for a phone, and Hotspot shares this computer's connection over Wi-Fi.
- Settings, VPN: Import a File adds a WireGuard `.conf` or, with NetworkManager's OpenVPN plugin installed, an OpenVPN `.ovpn`, and Forget removes a connection.
- Settings, Bluetooth: pairing works with devices that show a code to compare, ask for one to be typed, or have a PIN. Devices show their battery, and Details has Connect automatically, a headset's sound profile and Send a File.
- Get Plugins and `rivet-shell plugin` read the plugin list from the marketplace index, one file for Rivet Shell and the apps, and from the shell's own list when the index can't be reached.
- The Power item's settings show a small preview of each menu layout, so you can see where the dialog, the list and the row open before you pick one.
- The line under Ask before leaving wraps instead of running off the edge.
- Settings: Printers in Simple no longer shows a terminal command when CUPS is not running. Advanced still has it.
- Settings: Online Accounts shows "Your own apps" in Advanced only.
- **Lock before sleep.** On Softcore the computer waits to sleep until Softcore says the screens are locked, with your own lock program too, not for a fixed moment.
- A desktop left alone asks less of the computer: the network, Bluetooth, VPNs and the power mode are read again when something about them changes and once a minute, not every 10 seconds, so Rivet Shell starts about a sixth as many helper programs while nothing happens.
- The launcher finds files: type a few words and the files in Documents, Desktop, Downloads and your Rivet Notes vaults that have them in their name or their text show under Files, with the words around the match. Enter opens one, and Ctrl+Enter or its right-click menu shows it in the file manager.
- It reads plain text, Markdown, code, OpenDocument and Office files, and PDFs when Rivet Reader's PDF engine is installed. Hidden folders, anything a `.gitignore` leaves out, and keys, keyrings and browser profiles are never read, and nothing it reads leaves the computer.
- The index is built in the background at the lowest priority, waits while the computer runs on its battery or is busy, and stays under 256 MB. The Files card on Settings' Launcher page has the switch, folders to add or leave out, and Rebuild Index.
- **Reopen windows when you log in.** Under Softcore, the Softcore page has a Session card with the choice: ask first, always, or off.
- Settings: the Keys cards change Softcore's keys. Press Change and then the new keys; Settings says when Softcore already uses them, and Reset puts back the ones Softcore starts with.
- Dragging the floating on-screen keyboard moves it as far as the pointer moves and keeps it on the screen. A keyboard an earlier drag left off the screen comes back when it shows.
- In a narrow Settings window, the Wallpaper page puts the picture's name and buttons under it and the transition choices on a second row instead of off the edge.
- In Aged Beige and Retro, the title bar buttons light up under the pointer, maximize and minimize included.

## 0.13.0

Rivet Shell picks up FreeBSD (alpha), and an Aged Beige where you can tell what's switched on.

- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.
- In Aged Beige, Quick Settings toggles look like buttons: raised when off, held in and filled when on, instead of two shades of beige.
- What `rivet-shell plugin`, `ai`, `colors`, `palette`, `greeter` and the service commands print is now in your language. Under an English or C locale it reads as before.
- In other languages, words that were cut off or ran over each other now fit: the AI and battery pop-ups, overview tabs, weather, the Softcore pop-up, tray menus, panel item names in Settings, and several other places in Settings.
- In the Retro style, a long page description in Settings wraps onto a second line instead of running off the page's title.
- The screen no longer stays dimmed, or off, when the idle settings change while you're away.
- Softcore's choices in Settings start with a capital, like the rest.
- With Dynamic icons on, GTK windows that are already open pick up the new colors.
- **Runs on FreeBSD (alpha).** The lock screen checks your password through unix-selfauth-helper, and the battery, network, volume, brightness and power menu use FreeBSD's own tools. Controls that need Linux-only services, such as Wi-Fi and Bluetooth through NetworkManager and BlueZ, don't show.
- In a narrow window, the Panels page in Settings now fits: the panel's choices wrap, and the three item columns go one under another when their names don't fit side by side.
- Long page names on the Settings home tiles wrap onto a second line instead of running into the next tile.
- The Settings window's title is in your language.
- The panel's app menu shows the app's whole name, moving menus under » before shortening it.

## 0.12.0

Title bars, panels and docks that dress for the style you picked, and Settings you can find your way around.

- Settings lists the open page's sections under it in the sidebar. The one you're reading is marked as you scroll, and clicking one jumps to it. Appearance groups its cards into Style and colors, Text, Icons, Cursor, Panels and dock, Light and motion, and Windows.
- Connections moved down the sidebar, just above System.
- The Softcore panel item's Rows and Columns symbols are drawn as lightly as its Floating one.
- **Dynamic icons that you can actually tell apart.** Apps fill their tiles instead of floating in the middle, Glass shows each app's own colors on see-through tiles, and Tinted keeps enough contrast to read. App icons now come in Full color or Tinted; a saved One color, Gray or Glass choice becomes Full color.
- **Title bars, in your style.** Appearance has a Title bars section: each style carries its own bars (Retro's beveled boxes and pinstripes, Modern's flat circles, Glass's see-through pill), and you can change the button look (traffic lights and plain symbols too), which side the buttons sit on, which buttons there are, where the title goes, the height, the app icon and how other windows' bars look. Softcore's bars and Rivet apps' own follow it, and GTK and KDE apps take the button side and buttons you choose.
- **Each style shapes the panel and dock, not only their colors.** Retro sets items on stickers with an ink line and a hard shadow that they sink into while their pop-up is open, gives the launcher, tray and clock stickers of their own, and shows the workspace in view pressed down, in the accent. Aged Beige turns the panel into a late-90s taskbar: square raised buttons that press in, the focused window's button held in, the tray and clock in sunken wells, grips beside the launcher and workspaces, and in its dark version a gloss with a line of the accent. Modern keeps flat capsules with a quiet hover, a soft accent tile for the launcher and an accent tint on the item whose pop-up is open. Glass sets the workspaces, tray and clock on frosted chips with a lit edge, and the workspace in view glows in the accent when glowing buttons are on. Your panel's position, size, corners, opacity and border stay as you set them, except that Aged Beige keeps every corner square.
- Under Softcore, its settings sit beside the shell's own where they belong: window animations, spring, open and close effects and wobbly windows under Light and motion, which windows get title bars under Title bars, and how windows are placed and the keyboard and touchpad on the Desktop page. Each has Softcore's mark, which takes you to the setting on the Softcore page, and both places change the same settings file. On other compositors none of it shows.
- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent. Pick it on the Appearance page.
- Dynamic icons have a **Block** shape and a **Bevel** finish, which Aged Beige uses unless you pick others.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.
- In Aged Beige, text on a selected row or button uses the selection's own color, so it stays readable on the accent.

## 0.11.0

An overview behind the clock, icons that dress to match, and pop-ups with a choice of bounce.

- **An overview from the clock, if you want one.** Turn it on on Settings' new Desktop page, or in the clock's options. It opens on a dashboard you can arrange, with tabs for media, the calendar, quick settings, the weather and the wallpaper.
- **A wallpaper item for your panels.** Add it on Settings' Panels page. It shows the pictures in your wallpaper folder, with previous, random and next.
- **A Desktop page in Settings.** It holds the overview and the HUD, which moved there from Widgets.
- **Dynamic icons.** On the Appearance page, your apps' icons sit on matching tiles, with folders, the trash and file types drawn to match, all in your colors. They become the icon theme for GTK, Qt and Rivet apps and are drawn again when the wallpaper, accent or style changes. Pick the tile's shape, finish and color, how apps are drawn, and how folders look; each follows the style until you choose.
- **Pick your bounce.** Pop-ups set to Spring now come in Soft, Medium or Bouncy, on Settings' Appearance page under Light and motion. Medium is the new default, so Spring is bouncier than before; pick Soft for the old feel.
- The Cursor picker shows each theme's cursors at the same size, a little larger and sharp on scaled displays, and Rivet's own no longer look faded. A long theme name wraps, then shortens to fit its card, and pointing at the card shows it whole.

## 0.10.0

Pop-ups that spring, buttons that glow, and a Night Light so your eyes can clock out on schedule.

- A soft light in your accent can follow the pointer along the panels, with a slow sweep now and then. Turn it on in Settings, on the Appearance page under Light and motion.
- Pop-ups and notification cards can spring, unfold or come into focus as they open, and leave the same way.
- **Pick your pointer.** Under Softcore, Appearance has a Cursor card with a preview of each theme: Match style (the default, which switches with the style), Rivet Modern, Retro and Glass, plugin themes and the system's own. A slider sets the size. Changes show at once.
- **Night Light on a schedule.** Set the warmth and have it come on by hand, at set times or from sunset to sunrise. The shell tints the screens itself, so there's nothing else to install.
- **HDR and color profiles on Softcore.** Each screen on the Displays page gets an HDR switch, SDR white and a color profile, where your hardware can do it. HDR isn't checked on a real HDR display yet.
- **Screens off, now.** A button on the Displays page turns every screen off on Softcore and niri.
- **Variable refresh rate that sticks.** The switch on the Displays page now takes effect on Softcore, and a display set to use it in full screen only stays that way.
- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.
- Right-click an app in the launcher and choose Hide from Launcher to leave it out of the launcher's apps and search and the apps widget. The Hidden apps card on Settings' Launcher page lists what's hidden, with Show to bring each one back.
- **A wider date keeps your items.** When a panel runs out of room, its middle items move aside, then the gaps shrink, and then the clock shows just the time, so Weather and the rest stay on the panel whatever date or clock format you pick.
- The AI pop-up shows when each limit resets on its own line under the bar, so it isn't cut off.
- `rivet-shell --help` is now in Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese.
- The panel clock's long format (weekday, day and month) now follows your language's order.

## 0.9.0

Your panels, pop-ups and Settings, now in six more languages.

- **Rivet Shell speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese**, picked from the system's language: the panels, pop-ups, launcher, notifications, widgets, lock screen and Settings, whose search finds settings by their names in your language as well as in English. The first translations were drafted by machine and are waiting for native speakers to review them. Rivet Greeter's login screen stays in English for now, and so do `rivet-shell` commands, your plugins' own words, and the settings Softcore lists on Settings' Softcore page.
- In a narrow Settings window, the Simple and Advanced switch gets a row of its own, so it no longer covers the Settings heading or a page's title.
- A new wallpaper fades in with fewer dropped frames: the login screen's copy of it is made once per wallpaper instead of twice, at the lowest priority.

## 0.8.0

Settings for people who don't want every knob, a HUD that does a third of the work, and colors that fade instead of flashing.

- **Simple or Advanced Settings.** A switch at the top right of Settings picks one. Simple folds groups of fine controls into a few named choices, such as a panel's Compact, Regular or Roomy size, the window gaps' Snug, Comfy or Roomy, and Softcore's animations Off, Smooth or Snappy. Each choice sets the same settings Advanced shows one by one, and a group changed by hand in Advanced shows Custom. New setups open in Simple; an existing setup opens in Advanced, as before. Searching in Simple still finds every setting, and picking one only Advanced has switches to Advanced.
- **An anchor for the panel's center.** Pin an item there (the clock, say) in Settings, Panels, and it stays in the panel's middle while the items beside it grow out from it. The center's island or group is laid out around it, uneven when one side has more. On a side panel, it stays halfway down.
- **The HUD in columns.** Its widgets now stand in columns, each card as tall as what it shows, with the apps filling the rest of their column. On a smaller screen, a card that doesn't fit moves to a column with room, so nothing gets cut off at 1280x800.
- **A lighter HUD.** While it's open, the HUD draws again only the part of the screen that changed, such as the search box's blinking cursor or the processor reading, rather than all of it: about a third of the processor time it took. Panels, the dock and the other pop-ups draw the same way.
- When the theme or the wallpaper's colors change, the panels, the dock and the rest of the shell fade their main colors and accent instead of changing at once.
- The lock screen won't lock when the system's password check would let a wrong password through, and says so in a notification instead. It checks the PAM stack before every lock and tries a made-up password once per boot, except on systems that count failed tries or ask for a fingerprint, key or face.
- A HUD widget with nothing to show folds to one line: Nothing is playing, or the weather before it has a place. "Choose a place in Settings" and "Turn on a calendar plugin to see events here" open the right page of Settings.
- The HUD's calendar and Coming Up are one card: the month, then what's coming up, or the events of the day you pick. A HUD set up with both shows them as one.
- Every HUD card has the same small header: Now Playing, System, Coming Up.
- Tab moves from card to card on the HUD, and the arrow keys then go to the card in that direction. Enter plays or pauses, opens the next event, or opens Settings to fill an empty card. Esc goes back to the search box.
- The HUD fades in as it opens, unless reduced motion is on.
- In Retro, the HUD's cards have a hard shadow in your accent color that shows on its dark backdrop. In light themes, the System widget's bars are darker, so they show on a light card.
- The HUD's apps are the launcher's size, so they share the icons the launcher already has, and the HUD opens faster the first time.
- The desktop's widgets no longer show through the HUD's own, such as a second clock behind its clock where nothing blurs.
- The HUD's Edit button has a row of its own under the widgets, rather than sitting on the corner of one.
- The HUD's System widget shows uptime in days once it passes a day ("17 d 7 h"), as Quick Settings does.
- When an event shows in both the HUD's calendar and Coming Up, each Join button works on its own.
- The shell asks for the desktop's font again only when GTK's or dconf's settings change, rather than running `gsettings` twice every five seconds.
- An event on Google Meet, Zoom, Microsoft Teams or another meeting service has a Join button in the calendar's list of a day and in Coming Up, which opens the meeting. It needs Rivet Calendar 0.4.0 or later.
- On FreeBSD, the System widget and About This Computer show the processor's load, memory and uptime, and the computer's name, instead of 0 and blanks.
- On FreeBSD, Rivet Shell suggests wallpapers from /usr/local/share/backgrounds and /usr/local/share/wallpapers, and finds polkit's helper in /usr/local/lib, where the system puts them.
- Rivet Manager and rivetctl offer Rivet Shell on Linux only for now, since its lock screen can't check passwords on FreeBSD yet. There, it refuses to lock.

## 0.7.0

Rivet's own icons on the panel, a battery that tells the whole story, and plugins from a list someone actually checks.

- **Click the battery for the whole story.** A popup shows the charge, whether it's charging, the time until full or empty, the battery's health, your mouse's and headphones' batteries, and the power mode (Power Saver, Balanced, Performance) to switch with one click. It reads UPower and power-profiles-daemon (or tuned-ppd), and a desktop with no battery shows no battery item.
- **The panel, quick settings and power menu draw Rivet's own icons.** Wi-Fi, Ethernet, Bluetooth, the battery, notifications, Do Not Disturb, VPN, brightness, the microphone, quick settings and lock, suspend, restart and shut down now come from the same icon family as the apps, in Modern, Retro and Glass. The battery shows five levels and a bolt while it charges, and Wi-Fi in the network list shows its signal in three steps.
- **Get Plugins reads its list from [rivetsoft/plugins](https://github.com/rivetsoft/plugins)**, where plugins for the Rivet apps are now listed. To share a plugin, open a pull request there; its check reads your listing and downloads the way the shell does.
- **The official plugins moved into the plugin list.** 1Password and the plugins for Bookmarks, Calendar, Color, Contacts, Edit, FTP, Mail, Notes and Recap are in Get Plugins now, marked Official. Disk Space still comes with the shell. If you had one turned on, it keeps working: the shell keeps the copy the last version left, even offline, and swaps in the list's release once it can reach the list.
- **An app's plugin waits for its app.** Get Plugins offers an app's plugin once that app is installed. A plugin you already have says Needs Rivet Notes (or whichever app it is) in Settings, Plugins until its app is back, and doesn't run without it. Before, it could be turned on without its app and then showed nothing.
- **Every shared plugin release is pinned in the plugin list.** Get Plugins installs the newest release reviewed for your version of the shell, and updates arrive once Rivetsoft approves them.
- **A plugin release that turns out to be harmful can be revoked.** The shell turns it off and keeps it off, even offline, and Settings, Plugins says why on its row. You can still remove it, or update to a release that isn't revoked. `rivet-shell plugin list` says revoked too.
- **Settings, Plugins: a plugin's description wraps before its buttons** instead of running under Remove or Update.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels are soft round tags with no outline.
- **Secondary text is easier to read.** In Settings and Rivet Shell's other windows, hints, subtitles and other quieter text now reach 4.5 to 1 contrast (WCAG AA) on every surface in Modern and Retro, in light and dark.
- **Starts on Rivet's wallpaper.** With Rivet's wallpapers installed (the rivet-wallpapers package), a new desktop starts on Dusk instead of a plain background.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.

## 0.6.0

Glass comes to the desktop, and Settings tidies up its names.

- **Glass** on the Appearance page, beside Modern and Retro: panels, the dock and pop-ups show what's behind them, blurred, with Clarity, Blur, Tint, Edge, Sheen and Reduce transparency to adjust it for the shell and every Rivet app. A profile from Import / Export carries them.
- **The lock screen in Glass.** Its cards are see-through over the blurred wallpaper, with Glass's adjustments, and nearly solid over a sharp one.
- **Clearer names in Settings.** User is now System User and Accounts is now Online Accounts. Profiles is now Import / Export and lives in the System group, Notifications and Clipboard moved to the Desktop group, and a new Rivet group holds Burrow Bubble, Plugins and Softcore. The Burrow Bubble page has a card that opens Import / Export, for saving your setup to your server and pulling it down on another computer.
- **Colors from any wallpaper with matugen 4.** matugen 4 stops and asks which color to start from when a wallpaper has several, such as Dusk, so the desktop kept its old colors. Rivet Shell now picks the main color, as matugen 3 always did.

## 0.5.0

Pack up your desktop and take it to the next computer.

- **Profiles.** Settings has a Profiles page: export your panels, dock, widgets, launcher, look, wallpaper, lock screen, notifications and plugins to one file, and import one on another computer. You see what it changes before you apply it, and Undo puts your old setup back.
- **Profiles on Burrow Bubble.** With Burrow Bubble paired, save a profile to your server and pull one down from the list, which shows the computer and day each came from.

## 0.4.0

Settings made room for your accounts and your Burrow Bubble, and the panel learned to talk to Softcore.

- **A Softcore item for the panel**, shown only on Softcore: its popover picks columns, rows or floating windows for the workspace in view, turns Softcore's title bars off, on for floating windows or on for all, sets the gaps between windows by dragging, live, with a reset to the default, and sets the focused display's scale, resolution and refresh rate. It changes the same settings as the Softcore and Displays pages, so they always agree. `rivet-shell msg softcore` opens it.
- **Accounts in Settings.** Settings has an Accounts page under Account, beside User. It's the same page as Rivet Manager's: the accounts every Rivet app can use, adding one, and removing one for every app.
- **Burrow Bubble in Settings.** Settings has a Burrow Bubble page under Account: pair this computer with your server, see how each installed app's sync is going, and forget the server. It's the same card the apps show, on the same pairing.
- Moving the pointer over the desktop, the panel or the dock no longer redraws them when nothing under it changes, so Rivet Shell and Softcore use less of the processor (in a virtual machine, Softcore uses about a third as much).
- The lock screen tries an empty password when you press Enter with nothing typed, so an account with no password unlocks without typing anything.
- When one of matugen's templates fails, the rest are still written (matugen 3.1 or later), and the one that failed is named in Rivet Shell's log.
- On X11 without libxkbcommon-x11, the app stops at start with the command that installs it, instead of crashing.

## 0.3.0

Your panel can be an island now. Several, actually.

- **Notes, FTP, Edit and Calendar come with the shell.** An install puts their plugins where the shell looks, and a shell that was installed without them writes them the first time it starts. Ones already turned on show on the panel again. Color, Mail and Bookmarks are there too, to turn on in Settings, Plugins. A plugin you added yourself is left where it is.
- **1Password is one of the shell's own plugins.** It installs with the others. A copy already in your plugins folder under the same name doesn't show a second time.
- Rivet Recap's plugin puts a recording light on the panel, and Record under @recap.
- **Helium takes the theme's color too**, under Browser colors on the Applications page, whether it was installed as a package or as an AppImage. It changes with the wallpaper without a restart, like Chromium, Chrome, Brave and Edge. Darker leaves Helium alone, so its tabs down the side keep the color of the desktop's windows instead of turning near-black. Chromium installed beside Helium takes Helium's color too, because the two read the same policy folder.
- **Chrome and Brave are found beside Chromium on Arch.** Their commands are scripts in the same folder as Chromium's, so until now only Chromium took the theme's color.
- **Panels share a row.** Panels on the same edge that fit side by side, such as one on the left, one in the middle and one on the right, now sit in one row instead of stacking. They keep only the tallest one's room from windows, the space between them lets clicks through to the windows, and a panel that would overlap another moves to the next row. Sub panels roll out from their own panel wherever it sits. Set it up with each panel's Length and Placed.
- **The App Menu item puts the focused app's menus on the panel**, after a Rivet menu that is always there. Add it in Settings, Panels. With one menu open, pointing at another opens that one, and menus that don't fit go under ». Rivet apps leave out their own menu bars while it's on a panel. Each screen's panel shows an app's menus only while the workspace in view there holds its window, so an empty workspace shows the Rivet menu alone.
- **The Rivet menu** has About This Computer, Settings, Rivet Manager when it's installed, Force Quit for the focused app, and Lock, Suspend, Log Out, Restart and Shut Down. Its symbol is a rivet, the system's logo, or an icon or picture of your own, in the item's options.
- `rivet-shell msg app-menu` opens the first menu with the keyboard in it, for a compositor key binding. The arrow keys move through the menus and Enter chooses.
- **Clear and shorter panels.** A panel's Opacity now goes down to 0%, so its items sit right on the wallpaper. Under 30%, each item gets a soft shadow so it stays readable, the panel's shadow and outline fade out, and its popups float, solid. Panels can be as short as 5% of their edge, and the new Fit switch beside Length makes a panel as long as its items, so several short panels can share a row.
- **Panel items no longer vanish when one side of a panel grows.** On a panel with items in its center, the left or right side used to get only half of the room the center left, so a longer Workspaces item (after switching, with empty workspaces hidden) or a long clock pushed the next items, like the Clock and Weather, off the panel. Now the center moves aside as far as the other side needs, and stays in the middle whenever everything fits.
- **Islands.** A panel's Shape can now be Islands: the panel has no bar of its own, and each group, and each run of items outside a group, floats as its own pill in the panel's look. Groups that fuse make one island, and clicks between islands reach the windows under them.
- **Group sizes.** Each group has a Size: Compact draws its items smaller in a shorter pill, Large draws them larger, on the same line as the rest of the panel.
- **More colors for groups.** A group's Background and Text offer every color of the desktop's palette: primary, secondary and tertiary, their containers, the surface's levels, error and outline, laid out as a grid with each name on pointing at it. A color chosen this way follows the wallpaper as it changes. A color of your own is still below them. The panel, dock and sub panel handle colors open the same grid.
- **Group opacity.** A group's background has an Opacity, from 10% to 100%.
- **Spacers split groups.** A spacer that isn't in a group now ends the shapes on either side of it: fused groups end in their own rounded ends at a spacer, and as islands a spacer is plain room between islands instead of a small pill of its own.
- **Min width for groups.** A group can be kept at least a set width (height, on a side panel), with its items in the middle, so a group with the App Menu or a window title stops changing size, and moving the panel's center, with each app.
- **Rivet's colors in matugen** now carry the palette's containers, outline and surface levels. Appearance offers to update an older template; until then, those colors are made from the accents.
- **Align in a group with a Min width.** A group kept wider than its items can hold them at its start, in its middle or at its end (top, middle or bottom on a side panel), so an App Menu can sit left-aligned in a wide pill. The group itself stays where it is.
- **Now Playing has a new card.** The cover sits on a plate made from it (blurred, or its color in Retro), with the title, artist and album, a progress bar you can click or drag to jump, previous, play or pause and next, and shuffle, repeat and the player's volume when the player has them. A browser tab shows its site. Every player that's open is a chip at the foot, with its app's icon, to switch to, and the player's name brings its window to the front.
- **The Now Playing item shows more in less room**: the cover (or the player's icon), the title with the artist in a quieter color, and a thin progress line under it, which can be turned off. A long title runs past while you point at it, and pointing shows the whole track. Middle-click plays or pauses, right-click goes to the next player, and scrolling changes the player's volume, seeks, or changes track, as you choose in the item's options.
- The shell talks to players directly, so `playerctl` is no longer needed. Players that come and go, like a browser between videos, no longer make the item flicker, the position moves smoothly between updates, and covers load without holding up the panel.
- `rivet-shell msg media raise` brings the player shown to the front.
- **With more than one screen, the lock screen is on one of them.** The others show the wallpaper. It starts on the screen at the top left, and moves to any screen you click.
- **Settings look like every Rivet app's Preferences.** The sidebar, its search box, the cards, the switches and the two-column rows are now the same ones the apps use, and the sidebar is the apps' width. The overview's pages show line symbols in the accent instead of white symbols on filled tiles. Up and Down still move through the pages, and Ctrl+F still finds a setting.
- The search boxes in Settings, the launcher, the wallpaper picker and the dock's app list are the apps' search box. In the launcher, Esc first clears what's typed, then closes.
- The launcher's chosen row, the media, sound and quick settings symbols, and the lock screen's buttons use the symbols and the selected look every Rivet app shares. Text on the accent picks white, ink or black by contrast, as the apps do.
- Removing a plugin asks in the apps' dialog, and Return keeps the plugin.
- Settings' About page is the apps' About page.
- Settings' hints are one short line each.
- When the shell or its Settings crash, a report is kept on this computer, and Settings offers to share it the next time it opens. Nothing is sent unless you choose to.
- **A build from source leaves the launcher and the service alone.** Run from a cargo `target` folder, with `RIVET_DEV=1` or for a screenshot, `--install-desktop-entry` and `--install-service` say so instead of pointing your folders at the build. `RIVET_DEV=0` lets a build write them.
- **Modern app icons.** Every Rivet app now has a cleaner Modern icon beside its Retro one. The dock and launcher show the one for the desktop's style, and the Rivet icons installed in your icon folder change with the style, so other launchers follow too. Settings' own icon follows its style.
- **The Rivet menu's symbol is Rivetsoft's new mark**: a rivet in a thin ring, drawn pixel for pixel at 16 px in the panel's text color with the head in the accent. It's the same in the item's options and on About This Computer.
- **Clearer icons in Settings.** Displays now has the same line as the other pages. Applications is an app window with a color drop, Launcher is an app grid with a search glass, and Plugins is a full-size puzzle piece. In the Retro style, Quick Settings' Dark Style uses the half-dark circle that the Modern style shows.
- **Settings' sidebar icons are drawn whole and sharp** at every display scale, including 125% and 150%: their lines no longer break up or drop out. They're in the same color as the page names now, so Sound, Default Apps and Plugins no longer fade into the sidebar. The same fix applies to the icons in every Rivet app's Preferences, sidebars and toolbars.
- **The Softcore page has a new icon**: a column with the edges of its neighbors on either side, over the strip they scroll along. At sidebar size it no longer looks like the characters "00l".

## 0.2.0

- On the lock screen, a long song title or artist no longer runs out of the media card or under its buttons: it ends in "…" at the card's edge, and pointing at the card shows all of it. Long names, notes and messages stay inside their cards too.
- The group editor in Settings, Panels is calmer: Background and Text each have one swatch that opens the colors to pick from, Fade sits quietly beside Background, and the help is one short line.
- **Borders** in Settings, Look: switches for outlines round panels and the dock, round popups and menus, and round windows in Softcore's Retro style. Panels and the dock start with no outline, in Retro too.
- The group buttons in Settings, Panels look like the page's other buttons, with the chosen one in your accent color and readable text.
- **A search box in the HUD**: the Apps widget has a real search box with the keyboard as soon
  as the HUD opens. It has a clear button, and the arrow keys choose an app for Enter to open. Esc
  clears what you typed, then closes the HUD. In Retro it's an outlined sticker like the rest.
- **Menus inside a plugin's menu.** A row of a plugin's menu can hold rows of its own: clicking it
  shows them in the menu's place, with a row at the top to go back.
- **Clearer words in Settings**: the panel note closes with Close, the lock screen hint points at the Appearance page, the light surface choice is Gray, and About no longer names protocols. The colors can come from An Accent (was Style and Accent), the light and dark row is called Light or dark, a panel's Floating or Edge to Edge row is Shape, the workspaces item's look is Indicator and the power menu's is Menu layout. A failed unlock says "Couldn't check the password. Try again.", and on a desktop it can't run on, Rivet Shell says which desktops it works on.
- **Open windows on Sway and mango**: on Sway the panel shows the focused window's title and the
  dock marks the apps with open windows. Close on a dock icon closes the app's windows on Sway
  and mango, as it already did on niri and Hyprland.
- **The lock screen with a screen reader and the keyboard**: Orca reads the lock screen's password
  field and buttons, Tab goes through the power and player buttons with a ring round the one
  that has the keyboard, and Return or Space presses it. Typing always goes to the password.
- **Arrange screens and panel items from the keyboard**: in Settings, Alt and the arrow keys move
  the screen that has the keyboard on the Displays page (Shift for smaller steps), and move a
  panel item up and down its zone or to the zone beside it on the Panels page.
- **Hyprland 0.57**: workspace buttons, Close on a dock icon, Log Out and turning the screens
  off work on Hyprland 0.57, which no longer accepts the older commands. Older Hyprland is
  unchanged.
- **Signing in to Hyprland on Arch**: a session whose program isn't installed, such as
  Hyprland's uwsm session without uwsm, is skipped, so the login screen starts the session you
  were using instead of one that can't start.
- **Tidier system widget when made taller**: Processor, Memory and Battery stay together at the
  top of the widget instead of spreading out, and any room left over is empty at the bottom.
- **Pin apps to the dock from the launcher**: right-click an app in the launcher, or press the
  menu key or Shift+F10 on the selected one, for Pin to Dock (or Unpin from Dock). The dock
  changes at once. Add to Favorites moved into the same menu.
- **Edit Image after a screenshot**: a screenshot's notification has an Edit Image button that
  opens the picture in Rivet Snip, and so does a picture in the clipboard history. Under
  Notifications in Settings, "After a screenshot" can open the picture in Rivet Snip straight
  away instead. This works with any screenshot tool whose notification shows the picture, such
  as Softcore's, grimblast or hyprshot. Satty or Swappy is used where Rivet Snip isn't installed,
  and the button is left out when none of them is.
- **Panels and dock follow their look straight away**: changing Corners, Opacity, Outline,
  Popups, Background, Tint, Highlight or Blur on the Appearance page, or the dock's own look,
  redraws the panels and the dock at once. Before, they kept the old look until something else
  redrew them.

- **Settings' file pickers work**: choosing a wallpaper, your picture or a launcher icon opens
  the desktop's own file picker, which didn't open for pictures before. With no file picker on
  the desktop, Settings shows one of its own.
- **Default Apps**: a new page under System in Settings picks the app for each task: web
  browser, email, files, terminal, text editor, music, video, pictures, documents, archives and
  calendar. Each list shows the installed apps that can do it, and the choice holds for every app
  on the desktop. The terminal chosen is the one Rivet Files' Open in Terminal and apps that run
  in a terminal open.
- **Modern or Retro**: Settings → Appearance → Style picks the desktop's style for the shell and
  every Rivet app. Running apps change straight away, and each app can keep a style of its own in
  its Preferences. Retro draws panels, the dock, the launcher, quick settings, widgets, popups and
  buttons with square 4 px corners, quiet ink outlines and hard shadows, as on Rivet's website, with
  full ink for what you choose, press or point at. In Settings, section names sit on tags, All
  Settings and each page's title sit on halftone stickers in the wallpaper's colors, and the pages'
  symbols come from Rivet's own icon set. Retro has Calm and Loud: Loud, on the Appearance page,
  puts every outline in full ink.
- **A new lock screen**: it looks like Rivet's apps now, with the time large in the corner and
  your picture, name and password field on one card, or everything in a panel down the right
  with the Sidebar layout. With the Retro style it has three layouts of its own, in the
  website's sticker look. On the Idle & Lock page you choose the layout, whether it shows the
  date, your picture and name, the battery and what's playing (with back, play and next), how
  much it darkens the wallpaper, and a message such as who to call if the computer is found.
  Its corners follow Corners on the Look page.
- **Qt apps in the theme's colors**: with qt6ct installed, Qt apps such as Ladybird, Qt
  Designer and KDE apps take the same colors as Rivet's apps and change with the wallpaper,
  open ones within a few seconds. It's on the Applications page, on by default. If qt6ct already
  has colors of its own chosen, Use These Colors switches it to Rivet's and leaves the rest of
  its settings alone. Flatpak Qt apps keep their own colors.
- **The login screen keeps working.** `rivet-shell greeter` is still greetd's login screen, as in
  0.1.2, so greetd settings carry on after the update, and the lock screen looks as it did.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop. The panels, dock, launcher, quick settings, pop-ups,
  notifications and the Settings window all read by name.
- **Clipboard history**: add the Clipboard item to a panel to see the text and pictures you
  copied lately, and click one to copy it again. Pin the ones you want to keep, remove one or
  clear the rest. Type `@clip` in the launcher to search them, or bind a key to
  `rivet-shell msg clipboard`. Passwords your password manager marks as secret are never kept,
  and the history is forgotten when the shell ends unless you choose to keep it on the new
  Clipboard page in Settings. It needs a compositor that shares the clipboard (Softcore, niri,
  Hyprland, Sway and others; not GNOME).

- **Floating windows in quick settings**: under Softcore, the Floating Windows switch floats the
  windows of the workspace you are on or puts them back in columns, and shows which one it is
  as you move between workspaces.
- The plugin window in Settings stands out from the page behind it in every color scheme, with a raised surface, a fine edge and a soft shadow.
- The Notes plugin calls checkbox items todos in its panel menu and its settings.
- **Copy and paste in the launcher and the other pop-ups.** Ctrl+C, Ctrl+X, Ctrl+V and Shift+Insert work in their text fields, as in a window.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.

## 0.1.2

- **A sub panel's handle is easy to hit**: the whole space from the panel above it to just past
  the handle opens the sub panel, resting there opens it after a fifth of a second every time,
  and clicking the handle opens it at once. With animations turned off in your desktop's
  settings, panels and docks appear and go without sliding.
- **Less memory**: after a long session of changing wallpapers and opening popups, Rivet Shell holds
  about 46 MB instead of 108 MB, and it starts at 45 MB instead of 64 MB. Every panel and popup
  shares one copy of the interface font.

## 0.1.1

- **A quieter desktop when idle**: with Processor and Memory on a panel, only that panel redraws, and only when the numbers it shows change, and not while it is rolled up or hidden. Before, every panel redrew about once a second.
- An idle window follows desktop color changes right away.

## 0.1.0

- **A Color plugin** (Rivet Color's): the color you picked last on the panel. Click it to pick a new one or copy a recent one, or middle-click to pick straight away. In the launcher, `@color` lists your recent colors and palettes, and `@color #d53f8c` copies a color in the format you use.
- **Hermes Agent in the AI item**: when Hermes Agent is installed, the AI Usage popup shows its last 7 days: sessions, messages, tool calls, tokens, active time and cost. Turn it off on the AI item's page in Settings.
- **Discord can take the theme's colors**: with BetterDiscord or Vencord in Discord, or with Vesktop or Equibop, turn it on under Applications in Settings, then turn on the Rivet theme in Discord's own Themes settings. Discord's layout stays as it is.
- **The HUD**: a screen of widgets that opens over your windows, with a grid of apps, the calendar, the events coming up, what's playing, the weather and the system's readings. Open it with a key (`rivet-shell msg hud`) or from a corner of the screen, chosen on the Widgets page. Type to narrow the apps and press Enter to open the first.
- **Widgets you place yourself**: Edit Widgets on the Widgets page shows the desktop over your windows. Drag a widget to move it, drag its corner to resize it, add or remove one, and choose whether it is on every display or only the one you are editing. The HUD is arranged the same way, and its widgets lock to a grid as you drag them; Lock to Grid in the editor's bar turns that on or off for each. The desktop also gains Calendar, Events, Apps and Now Playing widgets.
- Widgets on the desktop no longer move when dragged outside Edit Widgets, so the ones with buttons can be clicked.
- **A new icon**: a desktop with a sun, hills, a panel and a dock, drawn in the website's colors with a plum outline and a hard shadow.
- **Drag the dock's icons into order**: press a pinned app and drag it along the dock, and the others move over to make room. The Dock page in Settings shows the new order.
- **Events on the panel's calendar**: with the Calendar plugin on (Rivet Calendar's), days with events get a dot in each calendar's color, and the chosen day's events are listed under the month. Click a day to see its events, and an event to open it in Rivet Calendar. Any plugin can give the calendar events the same way.
- **Quick settings opens with you**: your picture and name sit at its top in place of the Quick Settings title, with how long the computer has been up under them. The picture is the one the lock screen shows; without one, your initial shows on the accent.
- **Where an app comes from, in the launcher**: Flatpak, Snap and AppImage apps carry a small package on their icon in the grid, and after their name in the list; point at it to see which. Turn it off on the Launcher page.
- **A User page in Settings**: choose your picture, which shows on the lock screen, the login screen and a new User item for the panel. The weather's place and units moved here from Widgets, and the weather widget and the panel's Weather item both use them. The User item opens Lock, Log Out and the rest when clicked.
- **Settings with the keyboard**: what the keyboard is on has a ring in the accent, and the page scrolls to it. Up and Down go through the pages in the sidebar, the arrow keys move between tiles in All Settings, Ctrl+Page Down and Ctrl+Page Up open the next and previous page from anywhere, and Esc goes back to All Settings.
- **Rows and columns for the launcher**: on the Launcher page, Rows sets how many rows the launcher shows, in the grid or the list, and Columns sets how many the grid has across. Left at "From the size", Size decides as before.
- **Blur behind panels, the dock and pop-ups, in their own shapes**: when they're see-through, Rivet Shell asks the compositor to blur what's behind exactly the parts it draws, rounded corners included, rather than the whole strip a panel's surface spans. Under Softcore this works by itself; turn it off under Panels and dock on the Appearance page. Softcore's own list of surfaces to blur is now for other bars and docks.
- **Downloads and Trash on the dock**: they sit at the dock's end. Click Downloads for your newest files: click one to open it, or drag it into another app. Click Trash to open it, or right-click it to empty it. Turn them off on the Dock page.
- **Drop files on the dock**: drop files on an app to open them in it, or on the Trash to throw them away. While you drag, the apps that can't open those files fade, and a hidden dock comes out.
- **Terminals and editors in the theme's colors**: on the Applications page, turn on kitty, Ghostty, Alacritty, foot, Zed or btop and it takes the theme's colors and changes with the wallpaper. Each one installed gets a switch. Rivet keeps a color file of its own beside the program's settings and never rewrites yours: where a line has to point at it, Add the Line adds that one line.
- **Blur behind panels, picked from a list**: on the Softcore page, choose which shell surfaces to blur behind from Rivet's own (panels, dock, menus, notifications) and whatever else is on screen, such as another bar. Each one shows as a tag you can take off, and Add also takes any other name.
- **An Applications page in Settings**, under Look, for other apps that take the theme's colors. Browser colors moved there from Appearance. With Accent as the browser's color, a new Shade slider makes the accent darker or lighter; with Windows, Darker at 100% now reaches almost black and keeps the accent on the browser's buttons.
- **Browser colors can go darker**: under Browser colors on the Appearance page, Darker takes the browser's window from the color of the desktop's windows down to black.
- **Browser colors follow dark and light**: the browser now takes the color of the desktop's windows, with the accent on its buttons, so it is dark under a dark theme. Before, it took the accent for its whole window, which made it bright. Accent is still there as a choice.
- **VPNs**: a VPN page in Settings lists the VPN connections NetworkManager keeps (WireGuard, OpenVPN and others), Tailscale with its exit node, and ZeroTier's networks, which you can join by ID, leave and join again. Quick settings gets a VPN block that turns one of them on and off; the page chooses which when there are several.
- **Favorites in the launcher**: turn them on under Favorites on the Launcher page and your favorite apps sit in a row above the rest. Left and Right move along that row, Down goes to the other apps, and directions along the bottom show the keys. Add or remove an app with Ctrl+D, by right-clicking it, or by clicking its star.
- **Network, Bluetooth and Sound pages in Settings**: see each wired connection with its speed and address, and connect or disconnect it; join, leave and forget Wi-Fi networks; pair, connect and forget Bluetooth devices; choose where sound plays and records, set each one's volume, and set the volume and output of each app playing. Each page shows only when the computer has what it needs.
- **Settings opens on an overview**: every page as a symbol and its name, group by group, with search above them. Open a page and the sidebar is there as before, with All Settings at its top to go back.
- **Softcore**: under Softcore, Rivet's own compositor, the panel shows workspaces and the focused window's title, the dock shows what is open and can close it, and Log Out and turning the screens off work. Displays and the window look (gaps, borders, corners) can be set from Settings there too; Softcore applies them as you change them.
- **A Softcore page in Settings**, shown only under Softcore: its windows, columns, motion, keyboard and pointer settings, and your key bindings. Each change is one line of Softcore's settings file, so what you wrote there by hand stays, and a change made by hand shows in the window.
- **Border colors on the Softcore page**: the focused window's border and the other windows' border each take One Color or Two Colors (a gradient). Pick each color from the theme (Accent, Secondary, Tertiary), and it changes with the theme when the wallpaper does. Or choose Custom for one of your own, or leave the first on Automatic. Under Softcore, Window Look on Appearance no longer sets border colors.
- The Softcore page's cards are split into parts: the settings about one thing (borders, shadows, blur) sit together, with a line between the parts.
- **Browser colors**: Chromium, Chrome, Brave and Edge can take the theme's color and change with the wallpaper, without a restart. Turn it on under Browser colors on the Appearance page; Rivet asks for your password once. Extensions and everything else about the browser stay as they are.
- **Weather**: a desktop widget and a panel item show the sky and the temperature for a place you choose. Click the panel item for the next hours and the week. Turn the widget on under Widgets in Settings, where you also pick the place and °C or °F.
- Holding a key repeats it in the launcher and the other popups: hold Down to run through the launcher's entries, or Backspace to clear what you typed.
- Fixed a crash that could happen when a click closed a popup or a notification while other parts of the desktop were being drawn.
- A palette of Rivet's own colors: choose Rivet under A Palette on Appearance for the pink accent with its blue and yellow on a dark plum surface.
- Previews in Settings are marked: an eye and "Preview" above, and a dashed line around.
- Appearance opens with a preview of your colors: the four surfaces, from the base up to a pop-up, with text on each and a button in each color.
- Settings is easier to read: on and off are switches, choices are one kind of row, buttons carry a symbol for what they do, and long cards are split into named parts. The Panels page lines its settings up in rows, and each key command has a Copy button.
- **Sub panels**: a panel that stays rolled up under another until you ask for it, to keep the
  main panel clean. Add one with Add Sub Panel on Settings' Panels page and put any items on
  it. Open it with its button, a key (`rivet-shell msg subpanel NAME`) or by pausing the pointer
  just past the panel. It rolls back up a few seconds after you leave it, or stays
  open until you close it: right-click its button to switch. A sub panel can be attached to
  another panel, and is kept when its panel is removed. It joins its panel like a drawer pulled
  out of it, as long as the panel and filled in under its rounded corners; both can be turned off.
  While it's rolled up, a small handle past the panel shows where to pause the pointer; you
  choose its shape (a bar, a line, an arrow or dots), size, place along the panel, distance
  from it, color and opacity, or hide it.
- In the launcher, a command such as @1p or @ftp turns into a badge once its word is typed, and
  what you type next searches its entries. Backspace in the empty field takes it off.
- Right-click an open app in the dock and choose Close to close its windows, on niri and Hyprland.
- Plugins from other people: Get Plugins, on Settings' Plugins page, lists the ones that have
  been shared beside the shell's own, and installs and updates them. One you install stays off
  until you turn it on, and has Remove on the page. `rivet-shell plugin` does the same from a
  terminal.
- The lock screen can be your login screen too: a greeter for greetd that shows the wallpaper,
  colors and clock of whoever changed their wallpaper last, with Tab to pick another account.
  Run `sudo rivet-shell greeter --setup` once to set it up.
- Notifications can show in any corner, narrow, medium or wide, for as long as you choose and
  up to eight at once. They also have a look of their own (corners, opacity, background,
  highlight and outline), starting from Appearance's, under Settings → Notifications, with a
  preview that shows them as they'll appear.
- The volume and brightness pop-up can show at the top, middle or bottom of the screen, in three
  sizes, with its bar in the primary, secondary or tertiary color, for as long as you like.
  Changing one shows the pop-up so you can see it.
- Settings: text fields, slider tracks, buttons and switches now stand out from their card in
  every color scheme, and Remove Panel is an outlined button instead of bright red text.
- Lighter on the computer. The shell used to start six small programs every second to ask
  about workspaces, windows, the volume and what's playing; now it's told when one of them
  changes, so a quiet desktop costs next to nothing and a change shows sooner.
- A widget on the wallpaper changing its number no longer redraws the whole screen.
- Programs the shell started and that have since closed no longer linger in the process list.
- An Edit plugin: Rivet Edit's five most recent folders on the panel and in the launcher
  (`@edit`). Turn it on in Settings, Plugins.
- A new icon in Rivet's pink, to match the rest of the apps and the website.
- Now Playing does more. A click opens a player with the cover, the album, how far in the
  track is (click the line to jump), and previous, play and next. The item itself shows the
  cover, and its options choose the text and how wide it gets, previous and next buttons,
  hiding while paused, what a click does, and scrolling to change track.
- A visualizer: bars that move with the sound, in the player and, when turned on in Now
  Playing's options, on the panel. It listens only while something plays and needs
  `pw-record`, which comes with PipeWire.
- `rivet-shell msg media` opens the player.
- With Style and Accent, you can choose the secondary and tertiary colors yourself (a blue
  secondary beside a pink accent, say), or leave them made from the accent as before.
- The desktop widgets can be moved: drag the clock or the system widget anywhere on the
  desktop, and it keeps its place on every screen. Double-click one, or use Reset Positions on
  the Widgets page, to put it back.
- The system widget has as much room below its last row as above its first.
- The shell asks for your password when an app needs administrator rights (installing
  software, changing system settings, `pkexec`), in its own dialog, so no separate polkit
  agent has to be started. Where one is already running, the shell leaves the asking to it.
  Settings, Idle & Lock has the switch.
- `rivet-shell --install-service` starts the shell with your session as a systemd service,
  which also brings it back if it stops by accident; `--remove-service` takes it out. It
  works where the compositor starts systemd's graphical session (niri-session, uwsm).
- Tray icons stay sharp when they're shown in one color (the panel's text or highlight
  color): their details no longer turn to a gray blur.
- Settings: Appearance's "Color use" is one choice with a legend of what the accent, secondary
  and tertiary colors are on at that setting. Choices read in title case (Tonal Spot, From the
  Wallpaper, Smart Hide), and hints and tips are reworded to be plainer.
- Settings speaks plainly: descriptions say what a setting does for you, without file names,
  services or variables, and settings whose name says it all have no description. The "Shell
  running" badge, the plugin-writing notes and plugins' folder paths are gone.
- A panel's or the dock's own look is easier to read: a row you've changed gets a Reset button
  that puts it back to Appearance's value, in place of the "Appearance" chip on every row.
- Smart Hide and the dock's open-app dots say they work on mango too. The dots and open apps only
  appear where the compositor supports them.
- Commands in the launcher: `@` and a plugin's word show only that plugin's entries, and the
  words after it search them (`@ftp work`, `@notes plan`). `@` alone lists the words.
- An FTP plugin, for Rivet FTP: your saved connections in a panel item's menu, under their
  groups, and in the launcher (by name, or all of them under `@ftp`). Choosing one opens a new
  Rivet FTP window connected to it.
- The Notes plugin finds notes by name under `@notes`, and `@notes some words` makes a note.

- A plugin's panel icon shows in its own colors, or as a solid shape in the panel's text color
  or the accent, like the tray's icons (the item's options, on the Panels page).

- A Notes plugin, for Rivet Notes: the vault's open tasks and latest notes in a panel item's
  menu, a dot and a notification when something is due today, and New Note in the launcher
  (type a title, choose New Note). Its vault is chosen in Settings, Plugins.
- Plugins can do more: settings of their own, shown under them in Settings (`setting.KEY=` in
  plugin.conf: a folder, some text or a toggle); entries in the launcher; menus with headings,
  icons and tasks' boxes; and a dot on their panel item. PLUGINS.md has the whole of it.

- Settings → Panels → Groups shows one group at a time: the groups are tabs in their own
  colors, and the chosen one's settings sit under them, with colors as swatches.
- The shell uses the theme's secondary and tertiary colors, as much as Appearance's "Color
  use" says: Accent Only; Some (switches and quick settings that are on, notifications, the
  system widget's bars), the default; or A Lot (also sliders, the thing in use in a list,
  running apps' dots, what's playing).
- The style, accent and surface chosen in Settings → Appearance are followed by every Rivet
  app, like a palette or the wallpaper's colors are.
- A panel group's height follows the panel, or is its own: from 12 points up to the panel's
  whole height, where the group fills the panel edge to edge (its width, on a side panel).
- The Quick Settings panel item's symbol can be sliders (as before), switches, tiles or a gear
  (its options in Settings, Panels).
- Settings → Appearance → Colors → Style and accent has a Surface row: the shell's background
  color, on a scale of contrast (Black to Soft; White to Grey in the light style) or any
  color. Dark and light keep one each (`surface_dark=`, `surface_light=`). "Tint the surface
  with the accent" makes it follow the accent (`surface_tint=`).
- Settings → Appearance → Icons: the icon themes installed on the system, to choose the one
  the dock, launcher, panels and tray take their icons from (the desktop's own by default). In
  the settings file: `icon_theme=`.
- Settings: the Theme page is now Wallpaper (the picture and its transition), and Appearance
  starts with one Colors card that asks where the colors come from: the wallpaper (matugen and
  its options), a palette, or the shell's own style and accent. Only the chosen one's settings
  show. Font and text size have a Text card of their own. matugen now runs only when the colors
  come from the wallpaper.
- Palettes, for a desktop without matugen: Settings → Appearance → Colors → A palette lists the built-in
  color schemes (the ones Rivet Edit and Rivet Terminal color code with: Nord, Dracula, Gruvbox,
  Catppuccin, Tokyo Night and the rest). The chosen one colors the shell and every Rivet app,
  in place of colors made from the wallpaper. `rivet-shell palette NAME` (or `none`) does the
  same; `rivet-shell palette` lists them. In the settings file: `palette=`.
- The shell comes back by itself after a crash: `rivet-shell` now watches the shell proper and
  starts it again (giving up after six crashes in a row soon after starting). Panics, the lock
  screen's too, are written to `~/.local/state/rivet-shell/crash.log` with where they happened.
  `RIVET_SHELL_NO_WATCH=1` runs it unwatched, for a debugger.
- A new wallpaper shows much sooner: scaling a picture to the screen is several times faster,
  and the shell takes a change made in Settings at once rather than at its next check.
- A panel's Look sets the bar's height (a side panel's width), 24 to 72 points, and the room
  between its items, 0 to 24 points (36 and 2 as before by default).
- Appearance sets the font the shell and its settings are written in (any installed family,
  with a search; the desktop's by default). A panel can have its own (its Look), which its
  popups share, and so can the launcher (the Launcher page).
- A panel's Look sets how far a floating bar sits from the screen's edge, and how much room is
  kept between the bar and windows (0 to 64 points each; 6 and 6 as before by default).
- Workspaces can show as squares: rounded squares all one size, the active one in the accent
  color (the Workspaces item's options).
- A panel's groups can fuse: two groups with backgrounds side by side join into one shape, each
  keeping its own color (Settings, Panels, Groups: "Groups that touch fuse into one shape").
- A panel group's background and text can be Surface, the theme's own surface color, beside
  Primary, Secondary and Tertiary.
- A panel group's background can be a gradient: it fades along the panel from its color to a
  darker shade made from it (Settings, Panels, Groups: "Fade to a darker shade").
- A Spacer panel item: empty room between items, 2 to 600 points, set on its row in Settings,
  Panels (drag the number, or click it to type). A panel takes as many as wanted.
- Plugins and hooks. A plugin is a folder with a `plugin.conf` and a program in any language:
  the shell runs it (every so often, or kept running), shows what it prints as a panel item
  (`plugin:NAME`: text, an icon, a tooltip, a state's color, a menu), and tells it of clicks
  and of the shell's events (lock, unlock, idle, wallpaper, colors, style, notification, Do Not
  Disturb, workspace, media). Official ones come with the shell, third-party ones go in
  `~/.local/share/rivet-shell/plugins`; each is turned on in Settings, Plugins. Hooks run your
  own command for any of those events (`hook.lock=playerctl pause`). Disk Space is the example
  plugin; PLUGINS.md has the whole of it.
- Settings has a Displays page: the screens drawn where they sit (drag one to move it; it snaps
  to the others' edges), and each one's resolution, refresh rate, scale, rotation, variable
  refresh rate and whether it's used. Apply writes them to the same overrides file as the
  window look (`rivet-shell.kdl` for niri, `rivet-shell.conf` for Hyprland's hyprland.conf),
  which the compositor's config includes, then asks whether to keep them and goes back after
  15 seconds with no answer. "Leave the Screens to niri" takes them out again.
- Settings has a Launcher page: the apps as a grid or a list, the launcher's size (small,
  medium, large), its icons' size, whether sums are answered, and whether the screen dims
  behind it.
  It opens in the middle of the screen or from a panel: the one it was opened on, or with
  a key the screen's first.
- Settings' sidebar: the pages sit in groups (Look, Desktop, System) with their own symbols,
  drawn in the accent color, and in the text's color on the chosen page. Each page has a line
  under its title saying what it's for, and "Shell running" is a small pill.
- Panel items can be grouped (Settings, Panels: point at an item and click its ring). A
  group's items that sit side by side share a background, and take the group's background
  and text colors: soft, the theme's primary, secondary or tertiary, or your own. A group
  can show only its first few items and fold the rest behind an arrow on the panel.
- Panels go on the left and right edges too. Down a side panel the items stack: a symbol sits
  over its number, the clock breaks into lines, the window's title runs downward, and popups
  open beside the panel. A panel can take part of its edge (20 to 100 percent of the screen's
  width or height, placed at the start, middle or end), and can hide like the dock: Auto-hide,
  or Smart hide while the workspace has windows (Settings, Panels: Length, Placed, Hide).
  A panel that hides keeps no room from windows.
- Notifications have their own panel, opened from the bell (`rivet-shell msg notifications`):
  grouped by app, newest first, a line or two of each, Do Not Disturb and Clear All at the top,
  and a Clear for one app's. Clicking one the app can open opens it. Quick settings no longer
  lists them, and has a little more room.
- Settings: the Wallpaper page is now Theme. The colors and the transition come first; the
  Wallpaper card shows the picture in use, and "Change…" opens the chooser (folder, recent
  folders, the pictures) in a popover.
- A Sound popup from the volume item (click; middle-click still mutes): the output's volume and
  every output to choose from (speakers, headphones, Bluetooth, screens, network speakers;
  ones with nothing plugged in are left out), the same for microphones, and each app playing
  with its own volume, mute and the output it plays on. Read with `pactl` (PipeWire or
  PulseAudio) only while it's open; `rivet-shell msg sound` opens it, and the mixer app
  (pavucontrol) when installed. Caps Lock and Num Lock show on screen as they turn on and off,
  beside volume and brightness (Settings, Notifications).
- Wallpaper: a picture per screen (Settings, Wallpaper: choose a screen, then a picture; the
  rest show the shared one), and a transition when the picture changes (fade, wipe, slide or
  grow, 0.2 to 3 seconds). The old picture stays up while the new one loads. Colors from the
  wallpaper gain a contrast setting and, with several screens, which screen's picture they're
  made from.
- The Power item has options (its gear in Settings, Panels): the menu as a list, a compact row
  of symbols, or large tiles in the middle of the screen with your name and the uptime;
  whether log out, restart and shut down ask for a second click; and which actions show. Each
  action has its own symbol.
- Idle and the lock screen. As the computer sits untouched the shell dims the screen, locks,
  turns the screens off and suspends, each after its own time (Settings, Idle & Lock), holding
  off while an app inhibits idle, Keep Awake is on, or music or a video plays. It locks before
  sleep and on `loginctl lock-session` or `rivet-shell msg lock`. The lock screen is its own
  program (`rivet-shell lock`, the session-lock protocol, the password checked with PAM): the
  blurred wallpaper, the time, your picture or initial, and suspend, restart and shut down
  (two clicks); if it stops while locked, the shell starts it again. Another locker
  (hyprlock, swaylock) can be used instead; `rivet-shell lock --preview` tries the look.
- Panel items share one spacing: the same room inside each item's ends and between a symbol
  and its text, so the battery no longer runs into its percent. The window title and the
  workspaces keep a little room around them, the System item has a symbol, items sit on whole
  pixels (sharper symbols), and muting no longer shifts the items beside the volume.
- The compositor is detected (niri, Hyprland, mango, Sway), and mango is supported like the
  others: its tags as workspaces, open apps, the window title, log out. Appearance has a Window
  Look card: gaps, border, rounded corners, unfocused opacity, shadows, and borders in the
  accent color, written to an overrides file in the compositor's own format
  (`rivet-shell.kdl`, `.conf` or `.lua`) that its config includes; one button adds the include
  line, keeping a copy of the config first.
- An AI Usage panel item: the most used limit of your AI plans in the panel, and a popup with
  each plan's limits, bars and reset times. Claude's comes from what Claude Code already keeps
  (no requests while it's fresh), with whether Claude Code is running and working; Codex and
  Grok use their own sign-ins; OpenRouter and DeepSeek take API keys from the environment or
  `~/.config/rivet-shell/ai.env`. `rivet-shell ai` prints the same; `rivet-shell msg ai`
  opens the popup.
- Pin any AI limit to the panel from its popup (several, from several providers); the AI
  item then shows each, such as "5h 34%  wk 78%".
- Search the settings from the top of the Settings window's sidebar (Ctrl+F): results show
  as you type, with where each one is; the arrow keys and Enter pick one. A result opens its
  page and outlines its card, or opens a panel item's options. Escape clears the search.
- Volume, brightness and battery have settings: show the icon and percent, just the icon or
  just the percent; scroll to change volume or brightness (on by default); hide the battery
  while it's charged.
- The items' settings cards (the gear on an item's row in Settings, Panels) are redone: a
  header with the item's symbol, choices drawn as they look in the panel, switches instead of
  checkboxes. The clock takes a custom strftime pattern too, checked as it's typed.
- The workspaces item has settings: pills, dots or numbers; names or numbers; hide empty
  workspaces; scroll to switch.
- The launcher keeps up with typing: drawing is several times faster (plain shapes take the fast
  path, see-through ones blend two channels at a time), only the changed rows go to the
  compositor, the cursor doesn't blink, and the launcher is made ready at the start.
- Quick settings in the Rivet apps' own look: a title row with toolbar buttons, folding
  sections like Rivet Files' sidebar, thin sliders, toggles that light up like a selected item,
  what's playing as a row, the notifications as a list.
- `rivet-shell msg wallpaper random` (and `next`, `previous`) picks another picture from the
  wallpaper folder.
- A clearer Panels page: a tab for each panel, a live preview of it, Position and Style
  switches, and the three zones side by side, where items are dragged to reorder them or move
  them between zones; Add Item lists what's left with a picture and a line about each.
- The dock can auto-hide or smart-hide (shown while the workspace has no windows), sliding
  away and back when the pointer reaches the bottom edge.
- Several panels, each on every screen or one, with three zones (left, center, right) of items
  chosen and ordered in Settings; a processor and memory item. The old single panel's
  settings carry over.
- Quick settings (sliders, toggles, what's playing, notification history), notifications with
  cards in the corner, an on-screen display for volume and brightness, media and brightness and
  the window title in the panel, open apps and a right-click menu (pin, unpin, move) in the dock,
  a calculator in the launcher, and more `rivet-shell msg` commands for keys.
- The launcher opens at once (its icons are kept between openings).

The first version.

- A panel (launcher, workspaces for niri / Hyprland / Sway, clock with a calendar, volume,
  network, battery, settings, power menu), floating or edge to edge, top or bottom.
- A dock of pinned apps with running dots (niri, Hyprland), and an app launcher with search.
- Desktop widgets: a large clock and date; processor, memory and battery.
- The wallpaper on every screen, with matugen run on it so the desktop's colors follow it.
- A settings window like the other Rivet apps' Preferences; changes apply at once.
- `rivet-shell msg launcher|settings|wallpaper PATH|reload|quit` for key bindings and scripts.
- Drawn in software into Wayland shared memory with Rivet's renderer (now shared in rivet-kit).
