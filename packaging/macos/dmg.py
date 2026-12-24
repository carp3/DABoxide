"""Settings for dmgbuild: a window that shows how to install the app."""

import os

app = defines["app"]  # noqa: F821 (provided by dmgbuild)
files = [app]
symlinks = {"Applications": "/Applications"}
icon = "packaging/icons/DABoxide.icns"
background = "packaging/icons/dmg.png"
window_rect = ((200, 160), (640, 400))
icon_size = 128
text_size = 13
icon_locations = {os.path.basename(app): (160, 190), "Applications": (480, 190)}
