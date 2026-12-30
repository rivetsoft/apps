### Softcore, the compositor (apps/softcore). English is the source.

## The notification that asks, after a login, whether to open the windows of the session before.

# The notification's title.
session-ask = Reopen your windows?
# Under the title. $count is how many windows were open.
session-ask-windows = { $count ->
        [one] 1 window was open when you logged out.
       *[other] { $count } windows were open when you logged out.
    }
# The button that starts the apps again and puts each window back.
session-restore = Restore
# The button that leaves them closed.
session-not-now = Not Now
# The question before an app's picture becomes the wallpaper (the Wallpaper portal, with a preview).
portal-wallpaper-ask = Set “{ $name }” as your wallpaper?
portal-wallpaper-asker = { $app } wants to change your wallpaper.
portal-wallpaper-asker-unnamed = An app wants to change your wallpaper.
portal-wallpaper-set = Set Wallpaper
