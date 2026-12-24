# Use a stick on a Raspberry Pi

The radio stick does not have to be plugged into your computer. Connect it to a Raspberry Pi, put
that where reception is best, such as near a window or in the attic, and listen with DABoxide on any
Windows, Mac or Linux computer in your home.

You need:

- a Raspberry Pi with Raspberry Pi OS, connected to your home network. A network cable is better than
  Wi-Fi, because the stick sends about 33 Mbit/s without a break
- an RTL-SDR stick with its antenna

It takes about 15 minutes.

## 1. Prepare the Raspberry Pi

Already have one running? Go to step 2.

1. Install [Raspberry Pi Imager](https://www.raspberrypi.com/software/) on your computer and write
   **Raspberry Pi OS Lite** to the memory card. When Imager asks for settings, choose a name for the
   Raspberry Pi, a user and a password, and turn on **SSH**.
2. Put the card into the Raspberry Pi, connect the network cable and the power, and wait a few minutes.
3. Open a terminal on your computer and sign in, with the user and the name that you chose:

   ```
   ssh user@raspberrypi.local
   ```

## 2. Install the receiver

Connect the stick to the Raspberry Pi. Then enter there:

```
sudo apt update
sudo apt install rtl-sdr
rtl_test -t
```

The last command should answer `Found 1 device(s)` and name the tuner of your stick.

## 3. Start it automatically

This makes the Raspberry Pi offer the stick to your home network, also after a restart. Copy the whole
block, paste it and press Enter:

```
sudo tee /etc/systemd/system/rtl_tcp.service > /dev/null <<'END'
[Unit]
Description=Radio stick for the home network
Wants=network-online.target
After=network-online.target
StartLimitIntervalSec=0

[Service]
ExecStart=/usr/bin/rtl_tcp -a 0.0.0.0
DynamicUser=yes
SupplementaryGroups=plugdev
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
END
sudo systemctl enable --now rtl_tcp
```

Now ask for the address of the Raspberry Pi:

```
hostname -I
```

Note the first number, such as `192.168.1.50`. Your router may give the Raspberry Pi a different one
some day. Most routers have a setting to always use the same.

> [!IMPORTANT]
> The receiver has no password. Everyone in your home network can use it, so never make its port 1234
> available from the internet.

## 4. Set up DABoxide

Do this on every computer that should use the Raspberry Pi:

1. Open the settings of DABoxide.
2. Under **Receiver**, choose **Network receiver**.
3. Enter the number from step 3 as the **Address**.
4. Go to **Stations** and press **Find stations**.

<p align="center"><img src="raspberry-pi.jpg" width="560" alt="The settings of DABoxide, with a network receiver and its address"></p>

A Mac may ask if DABoxide is allowed to find devices on your local network. It needs that to reach the
Raspberry Pi.

## Listening on several devices

**One after the other:** a stick can only serve one computer at a time. Press stop on the first one and
play on the next. It takes about 15 seconds until you hear something, because the Raspberry Pi needs a
moment to change over.

**At the same time, and on phones:** let one computer use the Raspberry Pi, and the others listen
through it.

1. On that computer, open the settings of DABoxide and turn on the **Web server**.
2. For **Available on**, choose **Home network**. It is best to set a password, too.
3. Open the address that is shown there in the web browser of the other devices.

Everyone hears the same station, because the stick can only receive one at a time.

## If it does not work

**DABoxide says “The network receiver does not answer”**

- Is another computer listening? Stop it there, then try again.
- Is DABoxide at least version 0.1.2? Older versions gave up too early.
- Is the address still right? Ask for it again with `hostname -I`.
- Is the receiver running? `systemctl status rtl_tcp` should say `active (running)`. If it does not,
  the last lines tell why. `No supported devices found` means that the stick is not connected
  properly.
- On a Mac, open *System Settings → Privacy & Security → Local Network* and allow DABoxide.

**The stick was unplugged for a moment:** restart the receiver with `sudo systemctl restart rtl_tcp`.

**The receiver says `usb_claim_interface error`:** another program is using the stick. Close it, or
restart the Raspberry Pi.

**The sound drops out:** look at the **Signal** page. With good reception, the network is probably too
slow. Use a cable instead of Wi-Fi. With poor reception, move the antenna.

**To undo it all:**

```
sudo systemctl disable --now rtl_tcp
sudo rm /etc/systemd/system/rtl_tcp.service
sudo apt remove rtl-sdr
```
