# Changes from librtlsdr-rs 0.3.0

Original: https://github.com/jasonherald/librtlsdr-rs (GPL-2.0-or-later)

Version 0.3.0 detects all five tuner families but only creates a driver object for
the R82xx ones, so every other stick fails with "no supported tuner found" as soon
as it is tuned. Compared against `librtlsdr.c`, DABoxide changes the following:

* `device/mod.rs`: create the driver for E4000, FC0012, FC0013 and FC2580 sticks.
* `tuner/fc0012.rs`: select the V-band or U-band input filter with GPIO 6 when
  tuning, always use the 6 MHz tuner filter, and leave the gain mode register alone.
* `tuner/fc0013.rs`: always use the 6 MHz tuner filter.
* `tuner/fc2580.rs`: always use the 1.53 MHz filter, which also suits DAB.
* `lib.rs`: `find_known_device` is public, for setting up the Windows driver.
* `Cargo.toml`: the unused `tokio` and `smol` features are removed.

Only the FC0012 has been tested by us on real hardware.
