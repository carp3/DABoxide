# Navigation
nav-radio = Radio
nav-stations = Stations
nav-signal = Signal
nav-settings = Settings

# Player
recent-stations = Recent
your-stations = Your stations
your-stations-empty = Tap the heart on a station to keep it here.
play = Play
stop = Stop
previous-station = Previous station
next-station = Next station
favourite-add = Add to your stations
favourite-remove = Remove from your stations
volume = Volume
mute = Mute
unmute = Unmute
channel = Channel
frequency = Frequency
bitrate = Bitrate
format = Format
connecting = Connecting…
no-signal = No signal
in-browser = Playing in a web browser
in-browser-text = Press play to listen here instead.
no-station = Choose a station to listen
station-artwork = Picture sent by { $station }
picture-choose = Choose picture…
picture-remove = Remove picture

# Finding stations
scan-start = Find stations
scan-again = Search again
scan-cancel = Cancel
scan-channel = Searching channel { $channel }…
scan-found = { $count ->
    [one] { $count } station found
   *[other] { $count } stations found
}
station-count = { $count ->
    [one] { $count } station
   *[other] { $count } stations
}
search-stations = Search stations
search-empty = No station matches your search.
welcome-title = Welcome to DABoxide
welcome-text = Connect your RTL-SDR stick and its antenna, then let DABoxide find the stations near you. This takes a minute or two.

# Reception
signal-good = Good reception
signal-good-text = Everything arrives clearly.
signal-fair = Fair reception
signal-fair-text = Short dropouts are possible. Moving the antenna a little can help.
signal-poor = Poor reception
signal-poor-text = Stand the antenna upright near a window, away from the computer and other electronics.
signal-none = No reception
signal-idle-text = Play a station to see how well it arrives. Then move the antenna and watch the meter.
signal-details = Technical details
signal-snr = Signal to noise ratio
signal-intact = Sound received intact
signal-level = Input level
signal-gain = Tuner gain
signal-offset = Frequency offset
signal-tuner = Tuner
signal-multiplex = Multiplex
signal-protection = Error protection

# Receiver
receiver = Receiver
receiver-connected = RTL-SDR connected
receiver-disconnected = No receiver connected

# Settings
automatic = Automatic
settings-general = General
language = Language
appearance = Appearance
appearance-light = Light
appearance-dark = Dark
keep-playing = Keep playing when the window is closed
online-logos = Look up missing station logos online
online-logos-text = Uses RadioDNS, the broadcasters’ own directory. Everything else works without internet.
receiver-network = Network receiver
receiver-address = Address
receiver-address-hint = The address of an rtl_tcp server, such as 192.168.1.20:1234

# Web server
web-server = Web server
web-text = Listen to and control the radio in a web browser.
web-port = Port
web-access = Available on
web-access-local = This computer only
web-access-network = Home network
web-password = Password
web-password-hint = Optional
web-open = Open web page
web-running = Running at { $address }
web-port-busy = Another program is using port { $port }. Choose a different one.
web-port-reserved = Port { $port } needs administrator rights. Choose one from 1024 to 65535.
web-failed = The web server could not start.
web-open-warning = Without a password, everyone on your network can control the radio.

# Web page
web-sign-in = Sign in
web-wrong-password = That password is not right.
web-on-computer = Playing on the computer. Press play to listen here instead.
web-elsewhere = Playing in another browser. Press play to join in.
web-disconnected = Lost the connection to DABoxide. Trying again…

# About
about = About
about-text = Digital radio for your computer
about-author = by { $name }
about-version = Version { $version }
about-licence = Free and open source, under the Mozilla Public License 2.0
about-source = Source code
about-report = Report a problem
about-licences = Open source licences

# Menus and tray
menu-main = Main menu
menu-about = About DABoxide
menu-settings = Settings…
menu-show = Show DABoxide
menu-hide = Hide DABoxide
menu-hide-others = Hide Others
menu-show-all = Show All
menu-quit = Quit DABoxide
menu-edit = Edit
menu-cut = Cut
menu-copy = Copy
menu-paste = Paste
menu-select-all = Select All
menu-playback = Playback
menu-window = Window
menu-close = Close
menu-minimise = Minimise
background-title = DABoxide is still running
background-menu-bar = Click its icon in the menu bar to open it again.
background-taskbar = Click its icon in the taskbar corner to open it again.
background-desktop = Open it again from your applications.

# Problems
retry = Try again
problem-no-receiver = No radio stick found
problem-no-receiver-text = Connect an RTL-SDR stick to this computer. DABoxide continues by itself.
problem-receiver-busy = The radio stick is in use
problem-receiver-busy-text = Close other radio programs, then try again.
problem-permission = The radio stick needs permission
problem-permission-text = Linux does not let you use this stick yet. DABoxide can set that up once. Afterwards, unplug the stick and connect it again.
problem-permission-action = Allow access
problem-permission-failed = Access could not be set up
problem-permission-failed-text = Enter these commands in a terminal instead, then connect the stick again.
problem-driver-missing = The radio stick needs a driver
problem-driver-missing-text = Windows already includes a suitable one. DABoxide can set it up for this stick. Windows asks for your permission first.
problem-driver-missing-action = Set up driver
problem-unknown-tuner = This radio stick is not supported
problem-unknown-tuner-text = DABoxide does not know the tuner chip in this stick.
problem-receiver-lost = The radio stick was disconnected
problem-receiver-lost-text = Connect it again. DABoxide continues by itself.
problem-network-receiver = The network receiver does not answer
problem-network-receiver-text = Check that it is running and that its address in Settings is right.
problem-installation = DABoxide is not installed completely
problem-installation-text = A part that talks to the radio stick is missing. Please install DABoxide again.
problem-audio-output = No sound output
problem-audio-output-text = Connect speakers or headphones, or check the sound settings of this computer.
problem-nothing-found = No stations found
problem-nothing-found-text = Check that the antenna is connected, stand it upright near a window, then search again.
problem-no-signal = This station cannot be received right now
problem-no-signal-text = Try moving the antenna. DABoxide continues when the signal returns.

# Driver guide (Windows)
driver-failed = The driver could not be set up automatically
driver-step-download = Download Zadig from its website and open it.
driver-step-list = In Zadig, choose “Options” and then “List All Devices”.
driver-step-choose = Pick “Bulk-In, Interface (Interface 0)” from the list. Some sticks are listed as “RTL2832U” instead.
driver-step-install = Check that WinUSB is shown on the right, then choose “Replace Driver” or “Install Driver”.
driver-open = Open the Zadig website

# Command line
cli-no-stations = No stations yet. Search for them first with: daboxide-cli scan
cli-unknown-station = There is no station called “{ $name }”.
cli-stop-hint = Press Ctrl+C to stop.
